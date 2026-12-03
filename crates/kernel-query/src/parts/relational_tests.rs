#[cfg(test)]
mod relational_tests {
    use kernel_model::{Carrier, CarrierSemanticCoordinate, FiniteModel, Value};
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
        TypeExpr,
    };
    use kernel_semantics::{EquivalenceModule, OrderingModule, SemanticRegistry};
    use kernel_types::{RevisionId, SchemaRevisionId, SemanticEnvId, SemanticId, StableRowHandle};
    use std::sync::Arc;
    use kernel_persistent::PersistentOrdMap;

    use super::*;

    fn setup() -> (
        SemanticContext,
        SemanticRegistry,
        SemanticId,
        SemanticId,
        SemanticId,
    ) {
        let text_eq = SemanticId::new(100);
        let i64_eq = SemanticId::new(101);
        let left = SemanticId::new(200);
        let right = SemanticId::new(201);
        let mut registry = SemanticRegistry::default();
        let text_digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let i64_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
        environment.pin_module(text_eq, text_digest);
        environment.pin_module(i64_eq, i64_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(1));
        for relation in [left, right] {
            schema
                .define_relation(RelationDef {
                    id: relation,
                    columns: vec![
                        TypeExpr::Scalar(ScalarType::Text),
                        TypeExpr::Scalar(ScalarType::I64),
                    ],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![text_eq, i64_eq],
                    },
                })
                .unwrap();
        }
        let context = SemanticContext {
            schema,
            environment,
        };
        (context, registry, text_eq, left, right)
    }

    #[test]
    fn prepared_occurrence_certificate_reuses_source_schema_authority() {
        let (context, registry, text_eq, relation, _) = setup();
        let binding =
            kernel_semantics::SchemaBinding::certify_source_or_new(None, &context, &registry)
                .unwrap();
        let prepared = RelExpr::Distinct {
            input: Box::new(RelExpr::Scan(relation)),
            column_equivalences: vec![text_eq, SemanticId::new(101)],
        }
        .prepare_bound(&binding, &registry)
        .unwrap();
        let mut model = FiniteModel::default();
        model.relations.insert(
            relation,
            vec![vec![Value::Text("Alpha".into()), Value::I64(1)]],
        );
        let (value, certificate) = prepared
            .evaluate_with_occurrence_certificate(&model, &context, &registry)
            .unwrap();
        assert_eq!(value.into_rows().len(), 1);
        assert!(certificate.schema_binding().same_authority(&binding));
        assert!(
            certificate
                .clone()
                .schema_binding()
                .same_authority(&binding)
        );
        let mut incompatible = context.clone();
        incompatible
            .schema
            .define_relation(RelationDef {
                id: SemanticId::new(990_001),
                columns: vec![TypeExpr::Scalar(ScalarType::Text)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![text_eq],
                },
            })
            .unwrap();
        let foreign =
            kernel_semantics::SchemaBinding::certify_source_or_new(None, &incompatible, &registry)
                .unwrap();
        assert!(!certificate.schema_binding().same_authority(&foreign));
        assert!(matches!(
            prepared.evaluate_with_occurrence_certificate(&model, &incompatible, &registry),
            Err(RelQueryError::SemanticRevisionMismatch)
        ));
    }

    #[test]
    fn carrier_owned_relation_root_matches_legacy_query_semantics() {
        let (context, registry, text_eq, relation, _) = setup();
        let rows = vec![
            vec![Value::Text("Alpha".into()), Value::I64(1)],
            vec![Value::Text("beta".into()), Value::I64(2)],
            vec![Value::Text("ALPHA".into()), Value::I64(3)],
        ];
        let mut legacy = FiniteModel::default();
        legacy.relations.insert(relation, rows.clone());

        let carriers = rows
            .iter()
            .enumerate()
            .map(|(slot, row)| {
                Arc::new(Carrier::new_relation_occurrence(
                    relation,
                    Arc::new(row.clone()),
                    RevisionId::new(7),
                    StableRowHandle {
                        slot,
                        generation: 0,
                    },
                    Arc::<[CarrierSemanticCoordinate]>::from([]),
                ))
            })
            .collect();
        let mut carrier_model = FiniteModel::default();
        assert!(carrier_model.relations.insert_carriers(relation, carriers));
        assert!(carrier_model.relations[&relation].is_carrier_owned());

        let queries = [
            RelExpr::Scan(relation),
            RelExpr::FilterEqConst {
                input: Box::new(RelExpr::Scan(relation)),
                column: 0,
                value: Value::Text("alpha".into()),
                equivalence: text_eq,
            },
            RelExpr::Project {
                input: Box::new(RelExpr::FilterEqConst {
                    input: Box::new(RelExpr::Scan(relation)),
                    column: 0,
                    value: Value::Text("alpha".into()),
                    equivalence: text_eq,
                }),
                columns: vec![1],
            },
        ];
        for query in queries {
            assert_eq!(
                query.evaluate(&carrier_model, &context, &registry).unwrap(),
                query.evaluate(&legacy, &context, &registry).unwrap(),
            );
        }
    }

    #[test]
    fn compiled_linear_island_matches_maintained_chain_and_uses_source_coordinates() {
        let (context, registry, text_eq, relation, _) = setup();
        let query = RelExpr::FilterEqConst {
            input: Box::new(RelExpr::Project {
                input: Box::new(RelExpr::FilterEqConst {
                    input: Box::new(RelExpr::Scan(relation)),
                    column: 0,
                    value: Value::Text("alpha".into()),
                    equivalence: text_eq,
                }),
                columns: vec![1, 0],
            }),
            column: 1,
            value: Value::Text("ALPHA".into()),
            equivalence: text_eq,
        };
        let differential = RelDifferentialProgram::compile(&query, &context, &registry).unwrap();
        let islands = differential.physical_program().linear_islands();
        assert_eq!(islands.len(), 1);
        assert_eq!(islands[0].input_width(), 2);
        assert_eq!(islands[0].projection(), &[1, 0]);
        assert_eq!(islands[0].predicates().len(), 2);
        assert!(islands[0].predicates().iter().all(|predicate| matches!(
            predicate,
            LinearIslandPredicate::EqConst {
                source_column: 0,
                ..
            }
        )));

        let source_delta = RelationDelta {
            inserted: vec![
                vec![Value::Text("Alpha".into()), Value::I64(1)],
                vec![Value::Text("beta".into()), Value::I64(2)],
                vec![Value::Text("ALPHA".into()), Value::I64(3)],
            ],
            removed: Vec::new(),
            result_type: RelExpr::Scan(relation)
                .typecheck(&context, &registry)
                .unwrap(),
        };
        let fused = islands[0]
            .execute(&source_delta.as_delta_view(), &context, &registry)
            .unwrap();
        let mut fused_rows = Vec::new();
        fused.visit(|weight, row| fused_rows.push((weight, row.clone())));

        let model = FiniteModel::default();
        let mut maintained =
            MaterializedRelPlanState::build(&query, &model, &context, &registry).unwrap();
        let output = maintained
            .apply_relation_deltas(
                &BTreeMap::from([(relation, source_delta)]),
                &context,
                &registry,
            )
            .unwrap();
        let expected = output
            .inserted
            .into_iter()
            .map(|row| (1, row))
            .chain(output.removed.into_iter().map(|row| (-1, row)))
            .collect::<Vec<_>>();
        assert_eq!(fused_rows, expected);
    }

    #[test]
    fn compiled_delta_program_records_every_non_linear_barrier_class() {
        let (mut context, mut registry, text_eq, left, right) = setup();
        let i64_eq = SemanticId::new(101);
        let i64_order = SemanticId::new(102);
        let order_digest = registry.install_ordering(OrderingModule::I64Ascending);
        context.environment.pin_module(i64_order, order_digest);

        let unary = RelExpr::TopKWithTies {
            input: Box::new(RelExpr::Group {
                input: Box::new(RelExpr::Project {
                    input: Box::new(RelExpr::Distinct {
                        input: Box::new(RelExpr::Scan(left)),
                        column_equivalences: vec![text_eq, i64_eq],
                    }),
                    columns: vec![0],
                }),
                group_columns: vec![0],
                group_equivalences: vec![text_eq],
                aggregate: AggregateSpec::Count {
                    result_equivalence: i64_eq,
                },
            }),
            column: 1,
            ordering: i64_order,
            direction: OrderDirection::Descending,
            k: 3,
        };
        let unary_program = RelDifferentialProgram::compile(&unary, &context, &registry).unwrap();
        assert_eq!(
            unary_program.physical_program().barriers(),
            &[
                BarrierKernelClass::ZeroCrossing,
                BarrierKernelClass::ZeroCrossing,
                BarrierKernelClass::Annotation,
                BarrierKernelClass::OrderedBoundary,
            ]
        );

        let join = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(right)),
            left_column: 0,
            right_column: 0,
            equivalence: text_eq,
        };
        assert_eq!(
            RelDifferentialProgram::compile(&join, &context, &registry)
                .unwrap()
                .physical_program()
                .barriers(),
            &[BarrierKernelClass::BilinearPullback]
        );

        let blocker = RelExpr::Difference {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(right)),
        };
        assert_eq!(
            RelDifferentialProgram::compile(&blocker, &context, &registry)
                .unwrap()
                .physical_program()
                .barriers(),
            &[BarrierKernelClass::BlockerZeroCrossing]
        );
    }

    #[test]
    fn blocker_difference_plans_weighted_zero_crossing_without_mutation() {
        let (context, registry, _, left_id, right_id) = setup();
        let left_type = RelExpr::Scan(left_id)
            .typecheck(&context, &registry)
            .unwrap();
        let right_type = RelExpr::Scan(right_id)
            .typecheck(&context, &registry)
            .unwrap();
        let result_type = left_type.clone();
        let alpha = vec![Value::Text("Alpha".into()), Value::I64(1)];
        let left = RelationValue::Bag(vec![alpha.clone(), alpha.clone(), alpha.clone()]);
        let right = RelationValue::Bag(vec![alpha.clone()]);
        let kind = FactorBlockerKind::Difference;
        let mut state = PersistentFactorBlockerProjection::build(
            &left,
            &right,
            FactorBlockerProjectionBuildSpec {
                kind: &kind,
                left_type,
                right_type,
                result_type,
                context: &context,
                registry: &registry,
                source_binding: None,
            },
        )
        .unwrap();

        let before = state.clone();
        let left_delta = AdaptiveDelta::<Row, 4>::default();
        let mut right_delta = AdaptiveDelta::<Row, 4>::default();
        right_delta.push_weighted(2, alpha.clone());
        let planned = state
            .plan_delta_views(&left_delta, &right_delta, &context, &registry)
            .unwrap();
        let mut effect = Vec::new();
        planned
            .effect
            .visit(|weight, row| effect.push((weight, row.clone())));
        assert_eq!(effect, vec![(-2, alpha.clone())]);
        assert_eq!(state, before);
        state.commit_patch(planned.patch);
        assert!(state.output_value().unwrap().rows().is_empty());

        let before_invalid = state.clone();
        let mut invalid = AdaptiveDelta::<Row, 4>::default();
        invalid.push_weighted(-4, alpha);
        assert!(matches!(
            state.plan_delta_views(
                &AdaptiveDelta::<Row, 4>::default(),
                &invalid,
                &context,
                &registry,
            ),
            Err(RelQueryError::InconsistentIncrementalDelta)
        ));
        assert_eq!(state, before_invalid);
    }

    #[test]
    fn blocker_projection_resurrects_hidden_left_witnesses_on_right_zero_crossing() {
        let (context, registry, text_eq, left_id, right_id) = setup();
        let left_type = RelExpr::Scan(left_id)
            .typecheck(&context, &registry)
            .unwrap();
        let right_type = RelExpr::Scan(right_id)
            .typecheck(&context, &registry)
            .unwrap();
        let first = vec![Value::Text("Alpha".into()), Value::I64(1)];
        let second = vec![Value::Text("alpha".into()), Value::I64(2)];
        let blocker = vec![Value::Text("ALPHA".into()), Value::I64(99)];
        let kind = FactorBlockerKind::AntiJoin {
            left_column: 0,
            right_column: 0,
            equivalence: text_eq,
        };
        let state = PersistentFactorBlockerProjection::build(
            &RelationValue::Bag(vec![first.clone(), second.clone()]),
            &RelationValue::Bag(vec![blocker.clone()]),
            FactorBlockerProjectionBuildSpec {
                kind: &kind,
                left_type,
                right_type,
                result_type: RelExpr::Scan(left_id)
                    .typecheck(&context, &registry)
                    .unwrap(),
                context: &context,
                registry: &registry,
                source_binding: None,
            },
        )
        .unwrap();
        assert!(state.output_value().unwrap().rows().is_empty());
        assert_eq!(state.retained_left_row_witnesses(), Some(2));

        let mut right_delta = AdaptiveDelta::<Row, 4>::default();
        right_delta.push_weighted(-1, blocker);
        let planned = state
            .plan_delta_views(
                &AdaptiveDelta::<Row, 4>::default(),
                &right_delta,
                &context,
                &registry,
            )
            .unwrap();
        let mut effect = Vec::new();
        planned
            .effect
            .visit(|weight, row| effect.push((weight, row.clone())));
        assert_eq!(effect.len(), 2);
        assert!(effect.iter().all(|(weight, _)| *weight == 1));
        assert!(effect.iter().any(|(_, row)| row == &first));
        assert!(effect.iter().any(|(_, row)| row == &second));
        assert_eq!(state.retained_left_row_witnesses(), Some(2));
    }

    #[test]
    fn blocker_difference_keeps_max_weight_compact() {
        let (context, registry, _, left_id, right_id) = setup();
        let left_type = RelExpr::Scan(left_id)
            .typecheck(&context, &registry)
            .unwrap();
        let right_type = RelExpr::Scan(right_id)
            .typecheck(&context, &registry)
            .unwrap();
        let alpha = vec![Value::Text("Alpha".into()), Value::I64(1)];
        let kind = FactorBlockerKind::Difference;
        let state = PersistentFactorBlockerProjection::build(
            &RelationValue::Bag(Vec::new()),
            &RelationValue::Bag(Vec::new()),
            FactorBlockerProjectionBuildSpec {
                kind: &kind,
                left_type: left_type.clone(),
                right_type,
                result_type: left_type,
                context: &context,
                registry: &registry,
                source_binding: None,
            },
        )
        .unwrap();
        let magnitude = kernel_exact::ExactNatural::from_u128(u128::from(i64::MAX as u64) + 7);
        let mut left_delta = ExactDelta::<Row>::default();
        left_delta.push_exact(
            kernel_exact::ExactInteger::from_parts(false, magnitude.clone()),
            alpha.clone(),
        );
        let planned = state
            .plan_exact_delta_views(
                &left_delta,
                &ExactDelta::<Row>::default(),
                &context,
                &registry,
            )
            .unwrap();
        let mut effect = Vec::new();
        planned
            .effect
            .visit_exact(|weight, row| effect.push((weight.clone(), row.clone())));
        assert_eq!(effect.len(), 1);
        assert_eq!(effect[0].0.magnitude(), &magnitude);
        assert_eq!(effect[0].1, alpha);
        let (left_count, right_count) = planned
            .patch
            .test_first_difference_counts()
            .expect("expected Difference patch");
        assert_eq!(left_count, magnitude);
        assert!(right_count.is_zero());
    }

    #[test]
    fn blocker_antijoin_preserves_same_key_left_replacement_and_zero_crossing() {
        let (context, registry, text_eq, left_id, right_id) = setup();
        let left_type = RelExpr::Scan(left_id)
            .typecheck(&context, &registry)
            .unwrap();
        let right_type = RelExpr::Scan(right_id)
            .typecheck(&context, &registry)
            .unwrap();
        let first = vec![Value::Text("Alpha".into()), Value::I64(1)];
        let second = vec![Value::Text("alpha".into()), Value::I64(2)];
        let replacement = vec![Value::Text("ALPHA".into()), Value::I64(3)];
        let blocker = vec![Value::Text("aLpHa".into()), Value::I64(99)];
        let kind = FactorBlockerKind::AntiJoin {
            left_column: 0,
            right_column: 0,
            equivalence: text_eq,
        };
        let mut state = PersistentFactorBlockerProjection::build(
            &RelationValue::Bag(vec![first.clone(), second.clone()]),
            &RelationValue::Bag(Vec::new()),
            FactorBlockerProjectionBuildSpec {
                kind: &kind,
                left_type,
                right_type,
                result_type: RelExpr::Scan(left_id)
                    .typecheck(&context, &registry)
                    .unwrap(),
                context: &context,
                registry: &registry,
                source_binding: None,
            },
        )
        .unwrap();
        assert_eq!(state.retained_left_row_witnesses(), Some(2));
        assert!(state.retained_units() >= 6);

        let mut left_delta = AdaptiveDelta::<Row, 4>::default();
        left_delta.push_weighted(-1, first.clone());
        left_delta.push_weighted(1, replacement.clone());
        let planned = state
            .plan_delta_views(
                &left_delta,
                &AdaptiveDelta::<Row, 4>::default(),
                &context,
                &registry,
            )
            .unwrap();
        let mut replacement_effect = Vec::new();
        planned
            .effect
            .visit(|weight, row| replacement_effect.push((weight, row.clone())));
        assert_eq!(
            replacement_effect,
            vec![(-1, first), (1, replacement.clone())]
        );
        state.commit_patch(planned.patch);

        let before_crossing = state.clone();
        let mut right_delta = AdaptiveDelta::<Row, 4>::default();
        right_delta.push_weighted(2, blocker.clone());
        let crossing = state
            .plan_delta_views(
                &AdaptiveDelta::<Row, 4>::default(),
                &right_delta,
                &context,
                &registry,
            )
            .unwrap();
        let mut crossing_effect = Vec::new();
        crossing
            .effect
            .visit(|weight, row| crossing_effect.push((weight, row.clone())));
        assert_eq!(crossing_effect.len(), 2);
        assert!(crossing_effect.iter().all(|(weight, _)| *weight == -1));
        assert!(crossing_effect.iter().any(|(_, row)| row == &second));
        assert!(crossing_effect.iter().any(|(_, row)| row == &replacement));
        assert_eq!(state, before_crossing);
        state.commit_patch(crossing.patch);
        assert!(state.output_value().unwrap().rows().is_empty());

        let before_invalid = state.clone();
        let mut invalid = AdaptiveDelta::<Row, 4>::default();
        invalid.push_weighted(-3, blocker);
        assert!(matches!(
            state.plan_delta_views(
                &AdaptiveDelta::<Row, 4>::default(),
                &invalid,
                &context,
                &registry,
            ),
            Err(RelQueryError::InconsistentIncrementalDelta)
        ));
        assert_eq!(state, before_invalid);
    }

    #[test]
    fn recursive_difference_matches_recompute_for_two_sided_transition() {
        let (context, registry, _, left_id, right_id) = setup();
        let left_type = RelExpr::Scan(left_id)
            .typecheck(&context, &registry)
            .unwrap();
        let right_type = RelExpr::Scan(right_id)
            .typecheck(&context, &registry)
            .unwrap();
        let alpha1 = vec![Value::Text("Alpha".into()), Value::I64(1)];
        let alpha1_alt = vec![Value::Text("ALPHA".into()), Value::I64(1)];
        let beta2 = vec![Value::Text("Beta".into()), Value::I64(2)];
        let gamma3 = vec![Value::Text("Gamma".into()), Value::I64(3)];
        let query = RelExpr::Difference {
            left: Box::new(RelExpr::Scan(left_id)),
            right: Box::new(RelExpr::Scan(right_id)),
        };
        let mut old = FiniteModel::default();
        old.relations
            .insert(left_id, vec![alpha1.clone(), alpha1.clone(), beta2.clone()]);
        old.relations.insert(right_id, vec![alpha1_alt.clone()]);
        let mut state = MaterializedRelPlanState::build(&query, &old, &context, &registry).unwrap();
        let left_delta = RelationDelta {
            inserted: vec![gamma3.clone()],
            removed: vec![beta2],
            result_type: left_type,
        };
        let right_delta = RelationDelta {
            inserted: vec![alpha1_alt.clone()],
            removed: Vec::new(),
            result_type: right_type,
        };
        let mut next = old.clone();
        next.relations
            .insert(left_id, vec![alpha1.clone(), alpha1, gamma3]);
        next.relations
            .insert(right_id, vec![alpha1_alt.clone(), alpha1_alt]);
        let oracle = rel_delta_by_recompute(
            &query,
            &old,
            &Change::Replace(next.clone()),
            &context,
            &registry,
        )
        .unwrap();
        let actual = state
            .apply_relation_deltas(
                &BTreeMap::from([(left_id, left_delta), (right_id, right_delta)]),
                &context,
                &registry,
            )
            .unwrap();
        assert!(
            relation_deltas_semantically_equivalent(&actual, &oracle, &context, &registry).unwrap()
        );
        assert_eq!(
            state.output_value(&context, &registry).unwrap(),
            query.evaluate(&next, &context, &registry).unwrap()
        );
    }

    #[test]
    fn recursive_antijoin_matches_recompute_and_invalid_blocker_is_atomic() {
        let (context, registry, text_eq, left_id, right_id) = setup();
        let left_type = RelExpr::Scan(left_id)
            .typecheck(&context, &registry)
            .unwrap();
        let right_type = RelExpr::Scan(right_id)
            .typecheck(&context, &registry)
            .unwrap();
        let alpha1 = vec![Value::Text("Alpha".into()), Value::I64(1)];
        let alpha3 = vec![Value::Text("alpha".into()), Value::I64(3)];
        let beta2 = vec![Value::Text("Beta".into()), Value::I64(2)];
        let blocker = vec![Value::Text("aLpHa".into()), Value::I64(99)];
        let query = RelExpr::AntiJoin {
            left: Box::new(RelExpr::Scan(left_id)),
            right: Box::new(RelExpr::Scan(right_id)),
            left_column: 0,
            right_column: 0,
            equivalence: text_eq,
        };
        let mut old = FiniteModel::default();
        old.relations
            .insert(left_id, vec![alpha1.clone(), beta2.clone()]);
        old.relations.insert(right_id, vec![blocker.clone()]);
        let mut state = MaterializedRelPlanState::build(&query, &old, &context, &registry).unwrap();
        let left_delta = RelationDelta {
            inserted: vec![alpha3.clone()],
            removed: vec![beta2],
            result_type: left_type,
        };
        let right_delta = RelationDelta {
            inserted: Vec::new(),
            removed: vec![blocker.clone()],
            result_type: right_type.clone(),
        };
        let mut next = old.clone();
        next.relations.insert(left_id, vec![alpha1, alpha3]);
        next.relations.insert(right_id, Vec::new());
        let oracle = rel_delta_by_recompute(
            &query,
            &old,
            &Change::Replace(next.clone()),
            &context,
            &registry,
        )
        .unwrap();
        let actual = state
            .apply_relation_deltas(
                &BTreeMap::from([(left_id, left_delta), (right_id, right_delta)]),
                &context,
                &registry,
            )
            .unwrap();
        assert!(
            relation_deltas_semantically_equivalent(&actual, &oracle, &context, &registry).unwrap()
        );
        assert_eq!(
            state.output_value(&context, &registry).unwrap(),
            query.evaluate(&next, &context, &registry).unwrap()
        );
        let before_invalid = state.clone();
        let invalid = RelationDelta {
            inserted: Vec::new(),
            removed: vec![blocker],
            result_type: right_type,
        };
        assert_eq!(
            state.apply_relation_deltas(
                &BTreeMap::from([(right_id, invalid)]),
                &context,
                &registry,
            ),
            Err(RelQueryError::InconsistentIncrementalDelta)
        );
        assert_eq!(state, before_invalid);
    }

    #[test]
    fn validated_frames_keep_same_relation_self_join_leaves_disjoint() {
        let (context, registry, text_eq, relation, _) = setup();
        let query = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(relation)),
            right: Box::new(RelExpr::Scan(relation)),
            left_column: 0,
            right_column: 0,
            equivalence: text_eq,
        };
        let first = vec![Value::Text("Alpha".into()), Value::I64(1)];
        let second = vec![Value::Text("ALPHA".into()), Value::I64(2)];
        let mut old = FiniteModel::default();
        old.relations.insert(relation, vec![first.clone()]);
        let mut maintained =
            MaterializedRelPlanState::build(&query, &old, &context, &registry).unwrap();
        let scan_type = RelExpr::Scan(relation)
            .typecheck(&context, &registry)
            .unwrap();
        maintained
            .apply_relation_deltas(
                &BTreeMap::from([(
                    relation,
                    RelationDelta {
                        inserted: vec![second.clone()],
                        removed: Vec::new(),
                        result_type: scan_type,
                    },
                )]),
                &context,
                &registry,
            )
            .unwrap();

        let mut new = old;
        new.relations.get_mut(&relation).unwrap().push(second);
        assert_eq!(
            maintained.output_value(&context, &registry).unwrap(),
            query.evaluate(&new, &context, &registry).unwrap()
        );
    }

    #[test]
    fn rnd89_canonical_action_stream_preserves_gamma_and_action_folding() {
        fn reference_action(semantics: &RelationSemantics, present: bool) -> RewriteActionLaw {
            match semantics {
                RelationSemantics::Bag { .. } => RewriteActionLaw::Opaque,
                RelationSemantics::Set { .. } if present => RewriteActionLaw::EnsurePresent,
                RelationSemantics::Set { .. } => RewriteActionLaw::EnsureAbsent,
            }
        }
        fn reference_record(
            result: &mut RewriteFootprint, relation: SemanticId,
            key: &CanonicalRowKey, action: RewriteActionLaw,
        ) {
            let coordinate = SemanticWriteCoordinate::RelationClass {
                relation,
                canonical_key: kernel_semantics::encode_canonical_eq_key_tuple(key).into_boxed_slice(),
            };
            use std::collections::btree_map::Entry;
            match result.writes.entry(coordinate) {
                Entry::Vacant(entry) => { entry.insert(action); },
                Entry::Occupied(mut entry) if entry.get() != &action => {
                    entry.insert(RewriteActionLaw::Opaque);
                },
                Entry::Occupied(_) => {},
            }
        }
        let (context, registry, _, relation, _) = setup();
        let source_type = RelExpr::Scan(relation)
            .typecheck(&context, &registry)
            .unwrap();
        let removed = vec![
            vec![Value::Text("Alpha".into()), Value::I64(7)],
            vec![Value::Text("ALPHA".into()), Value::I64(7)],
        ];
        let inserted = vec![
            vec![Value::Text("alpha".into()), Value::I64(7)],
            vec![Value::Text("Beta".into()), Value::I64(8)],
        ];
        for semantics in [
            source_type.semantics.clone(),
            RelationSemantics::Set {
                column_equivalences: vec![SemanticId::new(100), SemanticId::new(101)],
            },
        ] {
            let mut result_type = source_type.clone();
            result_type.semantics = semantics;
            let actual = RelationDelta::rewrite_footprint_borrowed(
                relation, &removed, &inserted, &result_type, &context, &registry,
            ).unwrap();
            let mut expected = RewriteFootprint::default();
            let equivalences = relation_column_equivalences(&result_type);
            for row in &removed {
                let key = canonical_row_key(row, equivalences, &context, &registry).unwrap();
                reference_record(
                    &mut expected, relation, &key,
                    reference_action(&result_type.semantics, false),
                );
            }
            for row in &inserted {
                let key = canonical_row_key(row, equivalences, &context, &registry).unwrap();
                reference_record(
                    &mut expected, relation, &key,
                    reference_action(&result_type.semantics, true),
                );
            }
            assert_eq!(actual, expected);
            assert_eq!(actual.writes.len(), 2);
            let action = actual.writes.iter().find_map(|(coordinate, action)| {
                let SemanticWriteCoordinate::RelationClass { canonical_key, .. } = coordinate else { return None; };
                let original = canonical_row_key(&removed[0], equivalences, &context, &registry).unwrap();
                (canonical_key.as_ref() == kernel_semantics::encode_canonical_eq_key_tuple(&original).as_slice())
                    .then_some(action)
            }).unwrap();
            assert_eq!(action, &RewriteActionLaw::Opaque);
        }
    }

    #[test]
    fn relation_delta_prepares_intent_bearing_gamma_rewrite_from_exact_endpoint() {
        let (context, registry, _, relation, _) = setup();
        let query = RelExpr::Scan(relation);
        let old = RelationValue::Bag(vec![vec![Value::Text("Alpha".into()), Value::I64(1)]]);
        let delta = RelationDelta {
            inserted: vec![vec![Value::Text("Beta".into()), Value::I64(2)]],
            removed: vec![vec![Value::Text("alpha".into()), Value::I64(1)]],
            result_type: query.typecheck(&context, &registry).unwrap(),
        };
        let spec = RewriteSpec {
            id: kernel_change::RewriteSpecId(SemanticId::new(7000)),
            law_set: kernel_change::RewriteLawSetId(SemanticId::new(7001)),
            footprint: delta
                .rewrite_footprint(relation, &context, &registry)
                .unwrap(),
        };
        let prepared = delta
            .prepare_relation_rewrite(
                relation,
                &old,
                &context,
                &registry,
                &spec,
                vec![SemanticId::new(7002)],
            )
            .unwrap();
        assert_eq!(prepared.rewrite().spec(), spec.id);
        assert_eq!(prepared.rewrite().law_set(), spec.law_set);
        assert_eq!(
            prepared.rewrite().explicit_inputs(),
            vec![SemanticId::new(7002)]
        );
        assert_eq!(prepared.delta(), &delta);
        assert_eq!(
            prepared.apply_structural(&old, &registry).unwrap(),
            RelationValue::Bag(vec![vec![Value::Text("Beta".into()), Value::I64(2)]])
        );
    }

    #[test]
    fn structural_relation_rewrite_binds_gamma_base_not_host_representation() {
        let (context, registry, _, relation, _) = setup();
        let query = RelExpr::Scan(relation);
        let old = RelationValue::Bag(vec![vec![Value::Text("Alpha".into()), Value::I64(1)]]);
        let delta = RelationDelta {
            inserted: vec![vec![Value::Text("Beta".into()), Value::I64(2)]],
            removed: vec![vec![Value::Text("alpha".into()), Value::I64(1)]],
            result_type: query.typecheck(&context, &registry).unwrap(),
        };
        let spec = RewriteSpec {
            id: kernel_change::RewriteSpecId(SemanticId::new(7005)),
            law_set: kernel_change::RewriteLawSetId(SemanticId::new(7006)),
            footprint: delta
                .rewrite_footprint(relation, &context, &registry)
                .unwrap(),
        };
        let prepared = delta
            .prepare_relation_rewrite(
                relation,
                &old,
                &context,
                &registry,
                &spec,
                Vec::<SemanticId>::new(),
            )
            .unwrap();

        let equivalent_base =
            RelationValue::Bag(vec![vec![Value::Text("ALPHA".into()), Value::I64(1)]]);
        assert_eq!(
            prepared
                .apply_structural(&equivalent_base, &registry)
                .unwrap(),
            RelationValue::Bag(vec![vec![Value::Text("Beta".into()), Value::I64(2)]])
        );

        let unrelated_base =
            RelationValue::Bag(vec![vec![Value::Text("Gamma".into()), Value::I64(1)]]);
        assert_eq!(
            prepared.apply_structural(&unrelated_base, &registry),
            Err(RelQueryError::StructuralRewriteBaseMismatch)
        );
    }

    #[test]
    fn relation_delta_preparation_rejects_underdeclared_dynamic_footprint() {
        let (context, registry, _, relation, _) = setup();
        let query = RelExpr::Scan(relation);
        let old = RelationValue::Bag(Vec::new());
        let delta = RelationDelta {
            inserted: vec![vec![Value::Text("Alpha".into()), Value::I64(1)]],
            removed: Vec::new(),
            result_type: query.typecheck(&context, &registry).unwrap(),
        };
        let spec = RewriteSpec {
            id: kernel_change::RewriteSpecId(SemanticId::new(7010)),
            law_set: kernel_change::RewriteLawSetId(SemanticId::new(7011)),
            footprint: kernel_change::RewriteFootprint::default(),
        };
        assert_eq!(
            delta.prepare_relation_rewrite(
                relation,
                &old,
                &context,
                &registry,
                &spec,
                Vec::<SemanticId>::new(),
            ),
            Err(RelQueryError::RewriteFootprintMismatch)
        );
    }

    #[test]
    fn gamma_equal_relation_classes_require_generic_coordination() {
        let (context, registry, _, relation, _) = setup();
        let query = RelExpr::Scan(relation);
        let old = RelationValue::Bag(Vec::new());
        let result_type = query.typecheck(&context, &registry).unwrap();
        let left_delta = RelationDelta {
            inserted: vec![vec![Value::Text("Alpha".into()), Value::I64(1)]],
            removed: Vec::new(),
            result_type: result_type.clone(),
        };
        let right_delta = RelationDelta {
            inserted: vec![vec![Value::Text("alpha".into()), Value::I64(1)]],
            removed: Vec::new(),
            result_type,
        };
        let left_spec = RewriteSpec {
            id: kernel_change::RewriteSpecId(SemanticId::new(7020)),
            law_set: kernel_change::RewriteLawSetId(SemanticId::new(7021)),
            footprint: left_delta
                .rewrite_footprint(relation, &context, &registry)
                .unwrap(),
        };
        let right_spec = RewriteSpec {
            id: kernel_change::RewriteSpecId(SemanticId::new(7022)),
            law_set: kernel_change::RewriteLawSetId(SemanticId::new(7023)),
            footprint: right_delta
                .rewrite_footprint(relation, &context, &registry)
                .unwrap(),
        };
        assert_eq!(left_spec.footprint, right_spec.footprint);
        let left = left_delta
            .prepare_relation_rewrite(
                relation,
                &old,
                &context,
                &registry,
                &left_spec,
                Vec::<SemanticId>::new(),
            )
            .unwrap();
        let right = right_delta
            .prepare_relation_rewrite(
                relation,
                &old,
                &context,
                &registry,
                &right_spec,
                Vec::<SemanticId>::new(),
            )
            .unwrap();
        let mut coordination = kernel_change::RewriteCoordinationRegistry::default();
        coordination.register(&left_spec).unwrap();
        coordination.register(&right_spec).unwrap();
        let graph = coordination
            .compile([(0_u8, left.rewrite()), (1_u8, right.rewrite())])
            .unwrap();
        assert_eq!(
            graph.decision(0, 1),
            kernel_change::PairCoordinationDecision::RequiresCoordination
        );
    }

    #[test]
    fn filter_and_distinct_use_semantic_equality_not_rust_equality() {
        let (context, registry, text_eq, relation, _) = setup();
        let mut model = FiniteModel::default();
        model.relations.insert(
            relation,
            vec![
                vec![Value::Text("Alpha".into()), Value::I64(1)],
                vec![Value::Text("alpha".into()), Value::I64(2)],
                vec![Value::Text("Beta".into()), Value::I64(3)],
            ],
        );
        let query = RelExpr::Distinct {
            input: Box::new(RelExpr::Project {
                input: Box::new(RelExpr::FilterEqConst {
                    input: Box::new(RelExpr::Scan(relation)),
                    column: 0,
                    value: Value::Text("ALPHA".into()),
                    equivalence: text_eq,
                }),
                columns: vec![0],
            }),
            column_equivalences: vec![text_eq],
        };
        assert_eq!(
            query.evaluate(&model, &context, &registry),
            Ok(RelationValue::Set {
                rows: vec![vec![Value::Text("Alpha".into())]],
                column_equivalences: vec![text_eq],
            })
        );
    }

    #[test]
    fn differential_program_classifies_state_and_matches_recompute_oracle() {
        let (context, registry, text_eq, relation, _) = setup();
        let query = RelExpr::Distinct {
            input: Box::new(RelExpr::Project {
                input: Box::new(RelExpr::FilterEqConst {
                    input: Box::new(RelExpr::Scan(relation)),
                    column: 0,
                    value: Value::Text("ALPHA".into()),
                    equivalence: text_eq,
                }),
                columns: vec![0],
            }),
            column_equivalences: vec![text_eq],
        };
        let program = RelDifferentialProgram::compile(&query, &context, &registry).unwrap();
        assert_eq!(program.root_class(), RelDifferentialClass::ZeroCrossing);
        assert_eq!(
            program.state_requirements(),
            BTreeSet::from([RelDifferentialStateRequirement::SetSupport])
        );

        let mut old = FiniteModel::default();
        old.relations.insert(
            relation,
            vec![
                vec![Value::Text("Alpha".into()), Value::I64(1)],
                vec![Value::Text("Beta".into()), Value::I64(2)],
            ],
        );
        let mut next = old.clone();
        next.relations.get_mut(&relation).unwrap().extend([
            vec![Value::Text("alpha".into()), Value::I64(3)],
            vec![Value::Text("Gamma".into()), Value::I64(4)],
        ]);
        let change = Change::Replace(next);
        let exact = program.apply(&old, &change, &context, &registry).unwrap();
        let oracle = rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
        assert_eq!(exact, oracle);
    }

    #[test]
    fn differential_program_rejects_semantic_context_drift() {
        let (context, registry, _, relation, _) = setup();
        let program =
            RelDifferentialProgram::compile(&RelExpr::Scan(relation), &context, &registry).unwrap();
        let mut drifted = context.clone();
        drifted.environment = SemanticEnvironment::new(SemanticEnvId::new(999));
        assert_eq!(
            program.apply(
                &FiniteModel::default(),
                &Change::NoChange,
                &drifted,
                &registry
            ),
            Err(RelQueryError::SemanticRevisionMismatch)
        );
    }

    #[test]
    fn observation_guard_uses_dtc_for_exact_fiber_impact_and_keeps_oracle_parity() {
        let (context, registry, text_eq, left, right) = setup();
        let query = RelExpr::Distinct {
            input: Box::new(RelExpr::Project {
                input: Box::new(RelExpr::FilterEqConst {
                    input: Box::new(RelExpr::Scan(left)),
                    column: 0,
                    value: Value::Text("alpha".into()),
                    equivalence: text_eq,
                }),
                columns: vec![0],
            }),
            column_equivalences: vec![text_eq],
        };
        let mut old = FiniteModel::default();
        old.relations
            .insert(left, vec![vec![Value::Text("Alpha".into()), Value::I64(1)]]);
        old.relations.insert(
            right,
            vec![vec![Value::Text("Other".into()), Value::I64(9)]],
        );
        let guard = RelObservationGuard::observe(&query, &old, &context, &registry).unwrap();
        assert_eq!(guard.source_relations(), &BTreeSet::from([left]));
        assert_eq!(guard.observed_key().distinct_row_classes(), 1);
        assert_eq!(guard.observed_key().row_multiplicity(), 1);

        let mut unrelated = old.clone();
        unrelated
            .relations
            .get_mut(&right)
            .unwrap()
            .push(vec![Value::Text("Else".into()), Value::I64(10)]);
        let change = Change::Replace(unrelated);
        assert_eq!(
            guard.impact(&old, &change, &context, &registry).unwrap(),
            Impact::Unaffected
        );
        assert_eq!(
            guard.impact_by_recompute_oracle(&old, &change, &context, &registry),
            Impact::Unaffected
        );

        // The source relation changes, but the Distinct observation remains in
        // the same semantic fiber because "Alpha" ==Γ "alpha".
        let mut duplicate = old.clone();
        duplicate
            .relations
            .get_mut(&left)
            .unwrap()
            .push(vec![Value::Text("alpha".into()), Value::I64(2)]);
        let change = Change::Replace(duplicate);
        assert_eq!(
            guard.impact(&old, &change, &context, &registry).unwrap(),
            Impact::Unaffected
        );
        assert_eq!(
            guard.impact_by_recompute_oracle(&old, &change, &context, &registry),
            Impact::Unaffected
        );
    }

    #[test]
    fn bidirectional_gamma_difference_preserves_exact_first_unused_occurrences() {
        let (context, registry, text_eq, _, _) = setup();
        let equivalences = [text_eq];
        let alphabet = ["A", "a", "B", "b"];
        let mut sequences = vec![Vec::new()];
        let mut frontier = vec![Vec::new()];
        for _ in 0..3 {
            let mut next_frontier = Vec::new();
            for sequence in frontier {
                for symbol in alphabet {
                    let mut extended = sequence.clone();
                    extended.push(vec![Value::Text(symbol.into())]);
                    next_frontier.push(extended);
                }
            }
            sequences.extend(next_frontier.iter().cloned());
            frontier = next_frontier;
        }
        for old in &sequences {
            for next in &sequences {
                let (inserted, removed) = bidirectional_unmatched_semantic_rows(
                    old.iter(),
                    next.iter(),
                    &equivalences,
                    &context,
                    &registry,
                )
                .unwrap();
                assert_eq!(
                    inserted,
                    unmatched_semantic_rows(next, old, &equivalences, &context, &registry).unwrap()
                );
                assert_eq!(
                    removed,
                    unmatched_semantic_rows(old, next, &equivalences, &context, &registry).unwrap()
                );
            }
        }
    }

    #[test]
    fn persistent_relation_row_iterators_have_exact_bidirectional_bag_lineage() {
        let (context, registry, text_eq, _, _) = setup();
        let result_type = RelType {
            columns: vec![TypeExpr::Scalar(ScalarType::Text)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![text_eq],
            },
        };
        let source = kernel_model::SharedRelationRows::from(vec![
            vec![Value::Text("A".into())],
            vec![Value::Text("a".into())],
            vec![Value::Text("B".into())],
            vec![Value::Text("b".into())],
        ]);
        let target = source
            .patch_persistent(
                &[0, 2],
                vec![vec![Value::Text("A".into())], vec![Value::Text("C".into())]],
            )
            .unwrap();
        assert!(!target.has_materialized_projection());
        let direct = RelationDelta::between_rows(
            source.iter(),
            target.iter(),
            result_type.clone(),
            &context,
            &registry,
        )
        .unwrap();
        let legacy = RelationDelta::between_values(
            &RelationValue::Bag(source.materialize_owned()),
            &RelationValue::Bag(target.materialize_owned()),
            result_type,
            &context,
            &registry,
        )
        .unwrap();
        assert_eq!(direct, legacy);
        assert_eq!(direct.inserted, vec![vec![Value::Text("C".into())]]);
        assert_eq!(direct.removed, vec![vec![Value::Text("b".into())]]);
        assert_eq!(
            direct.inserted,
            unmatched_semantic_rows(
                &target.materialize_owned(),
                &source.materialize_owned(),
                &[text_eq],
                &context,
                &registry,
            )
            .unwrap()
        );
    }

    #[test]
    fn canonical_relation_multiset_matches_reference_for_structural_composite_rows() {
        let text_eq = SemanticId::new(98_300);
        let set_eq = SemanticId::new(98_301);
        let i64_eq = SemanticId::new(98_302);
        let mut registry = SemanticRegistry::default();
        let text_digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let i64_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(98_300));
        environment.pin_module(text_eq, text_digest);
        environment.pin_module(i64_eq, i64_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(98_300));
        schema
            .define_structural_equivalence(
                set_eq,
                kernel_schema::StructuralEquivalenceDef::Set { element: text_eq },
            )
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let set = |values: &[&str]| Value::Set {
            equivalence: text_eq,
            elements: values
                .iter()
                .map(|value| Value::Text((*value).into()))
                .collect(),
        };
        let equivalences = [set_eq, i64_eq];
        let source = vec![
            vec![set(&["A", "B"]), Value::I64(1)],
            vec![set(&["b", "a"]), Value::I64(1)],
            vec![set(&["C"]), Value::I64(2)],
            vec![set(&["D"]), Value::I64(3)],
        ];
        let target = vec![
            vec![set(&["B", "A"]), Value::I64(1)],
            vec![set(&["c"]), Value::I64(2)],
            vec![set(&["X"]), Value::I64(9)],
        ];

        let canonical =
            unmatched_semantic_rows(&source, &target, &equivalences, &context, &registry).unwrap();
        let reference = unmatched_semantic_rows_by_matching(
            &source,
            &target,
            &equivalences,
            &context,
            &registry,
        )
        .unwrap();
        assert_eq!(canonical, reference);
        assert_eq!(
            canonical,
            vec![
                vec![set(&["b", "a"]), Value::I64(1)],
                vec![set(&["D"]), Value::I64(3)],
            ]
        );

        let equivalent = vec![
            vec![set(&["d"]), Value::I64(3)],
            vec![set(&["C"]), Value::I64(2)],
            vec![set(&["A", "B"]), Value::I64(1)],
            vec![set(&["B", "a"]), Value::I64(1)],
        ];
        assert_eq!(
            rows_as_multisets_equivalent(&source, &equivalent, &equivalences, &context, &registry),
            rows_as_multisets_equivalent_by_matching(
                &source,
                &equivalent,
                &equivalences,
                &context,
                &registry,
            )
        );
        assert!(
            rows_as_multisets_equivalent(&source, &equivalent, &equivalences, &context, &registry,)
                .unwrap()
        );

        let fewer = equivalent[..3].to_vec();
        assert!(
            !rows_as_multisets_equivalent(&source, &fewer, &equivalences, &context, &registry,)
                .unwrap()
        );
    }

    #[test]
    #[ignore = "diagnostic benchmark; run explicitly in release mode"]
    fn pass55_canonical_relation_multiset_benchmark() {
        use std::time::Instant;

        let (context, registry, text_eq, _, _) = setup();
        let equivalences = [text_eq];
        let source = (0..4_000)
            .map(|value| vec![Value::Text(format!("Key-{value:05}").into())])
            .collect::<Vec<_>>();
        let mut target = source.clone();
        target.reverse();

        let baseline_start = Instant::now();
        let baseline = unmatched_semantic_rows_by_matching(
            &source,
            &target,
            &equivalences,
            &context,
            &registry,
        )
        .unwrap();
        let baseline_elapsed = baseline_start.elapsed();

        let canonical_start = Instant::now();
        let canonical =
            unmatched_semantic_rows(&source, &target, &equivalences, &context, &registry).unwrap();
        let canonical_elapsed = canonical_start.elapsed();

        assert_eq!(canonical, baseline);
        println!(
            "PASS55_RELATION_MULTISET baseline_ns={} canonical_ns={} ratio_milli={}",
            baseline_elapsed.as_nanos(),
            canonical_elapsed.as_nanos(),
            baseline_elapsed
                .as_nanos()
                .saturating_mul(1_000)
                .checked_div(canonical_elapsed.as_nanos())
                .unwrap_or(u128::MAX)
        );
    }

    #[test]
    fn join_preserves_bag_multiplicity_and_uses_pinned_equality() {
        let (context, registry, text_eq, left, right) = setup();
        let mut model = FiniteModel::default();
        model.relations.insert(
            left,
            vec![
                vec![Value::Text("A".into()), Value::I64(1)],
                vec![Value::Text("a".into()), Value::I64(2)],
            ],
        );
        model
            .relations
            .insert(right, vec![vec![Value::Text("a".into()), Value::I64(10)]]);
        let query = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(right)),
            left_column: 0,
            right_column: 0,
            equivalence: text_eq,
        };
        let result = query.evaluate(&model, &context, &registry).unwrap();
        assert_eq!(result.rows().len(), 2);
        assert_eq!(result.rows()[0][1], Value::I64(1));
        assert_eq!(result.rows()[1][1], Value::I64(2));
    }

    #[test]
    fn top_k_with_ties_is_exact_without_observing_physical_row_order() {
        let relation = SemanticId::new(220);
        let i64_eq = SemanticId::new(221);
        let i64_order = SemanticId::new(222);
        let mut registry = SemanticRegistry::default();
        let eq_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let order_digest = registry.install_ordering(OrderingModule::I64Ascending);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(220));
        environment.pin_module(i64_eq, eq_digest);
        environment.pin_module(i64_order, order_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(220));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![i64_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let mut model = FiniteModel::default();
        model.relations.insert(
            relation,
            vec![
                vec![Value::I64(2)],
                vec![Value::I64(3)],
                vec![Value::I64(1)],
                vec![Value::I64(2)],
            ],
        );

        let ascending = RelExpr::TopKWithTies {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            ordering: i64_order,
            direction: OrderDirection::Ascending,
            k: 2,
        };
        assert_eq!(
            ascending.evaluate(&model, &context, &registry),
            Ok(RelationValue::Bag(vec![
                vec![Value::I64(1)],
                vec![Value::I64(2)],
                vec![Value::I64(2)],
            ]))
        );

        let descending = RelExpr::TopKWithTies {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            ordering: i64_order,
            direction: OrderDirection::Descending,
            k: 2,
        };
        assert_eq!(
            descending.evaluate(&model, &context, &registry),
            Ok(RelationValue::Bag(vec![
                vec![Value::I64(3)],
                vec![Value::I64(2)],
                vec![Value::I64(2)],
            ]))
        );
    }

    #[test]
    fn prepared_top_k_keeps_bound_ordering_execution_after_registry_replacement() {
        let relation = SemanticId::new(225);
        let i64_eq = SemanticId::new(226);
        let i64_order = SemanticId::new(227);
        let mut registry = SemanticRegistry::default();
        let eq_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let order_digest = registry.install_ordering(OrderingModule::I64Ascending);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(225));
        environment.pin_module(i64_eq, eq_digest);
        environment.pin_module(i64_order, order_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(225));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![i64_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::TopKWithTies {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            ordering: i64_order,
            direction: OrderDirection::Ascending,
            k: 1,
        };
        let prepared = query.prepare(&context, &registry).unwrap();
        let mut model = FiniteModel::default();
        model.relations.insert(
            relation,
            vec![
                vec![Value::I64(3)],
                vec![Value::I64(1)],
                vec![Value::I64(1)],
            ],
        );

        let replacement_registry = SemanticRegistry::default();
        assert_eq!(
            prepared.evaluate(&model, &context, &replacement_registry),
            Ok(RelationValue::Bag(vec![
                vec![Value::I64(1)],
                vec![Value::I64(1)],
            ]))
        );
    }

    #[test]
    fn top_k_rejects_ordering_with_wrong_semantic_domain_before_execution() {
        let relation = SemanticId::new(230);
        let i64_eq = SemanticId::new(231);
        let text_order = SemanticId::new(232);
        let mut registry = SemanticRegistry::default();
        let eq_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let order_digest = registry.install_ordering(OrderingModule::TextBinary);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(230));
        environment.pin_module(i64_eq, eq_digest);
        environment.pin_module(text_order, order_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(230));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![i64_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::TopKWithTies {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            ordering: text_order,
            direction: OrderDirection::Ascending,
            k: 1,
        };
        assert_eq!(
            query.prepare(&context, &registry),
            Err(RelQueryError::TypeMismatch)
        );
    }

    #[test]
    fn top_k_requires_ordering_congruent_with_relation_equality() {
        let relation = SemanticId::new(240);
        let text_eq = SemanticId::new(241);
        let binary_order = SemanticId::new(242);
        let ci_order = SemanticId::new(243);
        let mut registry = SemanticRegistry::default();
        let eq_digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let binary_digest = registry.install_ordering(OrderingModule::TextBinary);
        let ci_digest = registry.install_ordering(OrderingModule::TextAsciiCaseInsensitive);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(240));
        environment.pin_module(text_eq, eq_digest);
        environment.pin_module(binary_order, binary_digest);
        environment.pin_module(ci_order, ci_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(240));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::Text)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![text_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };

        let incompatible = RelExpr::TopKWithTies {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            ordering: binary_order,
            direction: OrderDirection::Ascending,
            k: 1,
        };
        assert_eq!(
            incompatible.prepare(&context, &registry),
            Err(RelQueryError::OrderingNotCongruentWithEquality)
        );

        let mut model = FiniteModel::default();
        model.relations.insert(
            relation,
            vec![
                vec![Value::Text("b".into())],
                vec![Value::Text("A".into())],
                vec![Value::Text("a".into())],
            ],
        );
        let compatible = RelExpr::TopKWithTies {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            ordering: ci_order,
            direction: OrderDirection::Ascending,
            k: 1,
        };
        assert_eq!(
            compatible.evaluate(&model, &context, &registry),
            Ok(RelationValue::Bag(vec![
                vec![Value::Text("A".into())],
                vec![Value::Text("a".into())],
            ]))
        );
    }

    #[test]
    fn filter_rejects_equality_that_can_observe_relation_representatives() {
        let relation = SemanticId::new(245);
        let relation_eq = SemanticId::new(246);
        let exact_eq = SemanticId::new(247);
        let mut registry = SemanticRegistry::default();
        let relation_digest =
            registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let exact_digest = registry.install_equivalence(EquivalenceModule::TextExact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(245));
        environment.pin_module(relation_eq, relation_digest);
        environment.pin_module(exact_eq, exact_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(245));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::Text)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![relation_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };

        let query = RelExpr::FilterEqConst {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            value: Value::Text("A".into()),
            equivalence: exact_eq,
        };
        assert_eq!(
            query.prepare(&context, &registry),
            Err(RelQueryError::EquivalenceNotCongruentWithInputEquality)
        );
    }

    #[test]
    fn coarser_query_equality_is_safe_over_finer_relation_equality() {
        let relation = SemanticId::new(248);
        let exact_eq = SemanticId::new(249);
        let ci_eq = SemanticId::new(2500);
        let mut registry = SemanticRegistry::default();
        let exact_digest = registry.install_equivalence(EquivalenceModule::TextExact);
        let ci_digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(248));
        environment.pin_module(exact_eq, exact_digest);
        environment.pin_module(ci_eq, ci_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(248));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::Text)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![exact_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::FilterEqConst {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            value: Value::Text("A".into()),
            equivalence: ci_eq,
        };
        assert!(query.prepare(&context, &registry).is_ok());
    }

    #[test]
    fn equality_operators_reject_representative_observing_refinements() {
        let left = SemanticId::new(2510);
        let right = SemanticId::new(2511);
        let ci_eq = SemanticId::new(2512);
        let exact_eq = SemanticId::new(2513);
        let i64_eq = SemanticId::new(2514);
        let mut registry = SemanticRegistry::default();
        let ci_digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let exact_digest = registry.install_equivalence(EquivalenceModule::TextExact);
        let i64_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(2510));
        environment.pin_module(ci_eq, ci_digest);
        environment.pin_module(exact_eq, exact_digest);
        environment.pin_module(i64_eq, i64_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(2510));
        for relation in [left, right] {
            schema
                .define_relation(RelationDef {
                    id: relation,
                    columns: vec![
                        TypeExpr::Scalar(ScalarType::Text),
                        TypeExpr::Scalar(ScalarType::I64),
                    ],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![ci_eq, i64_eq],
                    },
                })
                .unwrap();
        }
        let context = SemanticContext {
            schema,
            environment,
        };

        let join = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(right)),
            left_column: 0,
            right_column: 0,
            equivalence: exact_eq,
        };
        assert_eq!(
            join.prepare(&context, &registry),
            Err(RelQueryError::EquivalenceNotCongruentWithInputEquality)
        );

        let distinct = RelExpr::Distinct {
            input: Box::new(RelExpr::Scan(left)),
            column_equivalences: vec![exact_eq, i64_eq],
        };
        assert_eq!(
            distinct.prepare(&context, &registry),
            Err(RelQueryError::EquivalenceNotCongruentWithInputEquality)
        );

        let group = RelExpr::Group {
            input: Box::new(RelExpr::Scan(left)),
            group_columns: vec![0],
            group_equivalences: vec![exact_eq],
            aggregate: AggregateSpec::Count {
                result_equivalence: i64_eq,
            },
        };
        assert_eq!(
            group.prepare(&context, &registry),
            Err(RelQueryError::EquivalenceNotCongruentWithInputEquality)
        );
    }

    #[test]
    fn relational_impact_uses_bag_semantics_not_rust_row_representation() {
        let relation = SemanticId::new(250);
        let text_eq = SemanticId::new(251);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(250));
        environment.pin_module(text_eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(250));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::Text)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![text_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let mut old = FiniteModel::default();
        old.relations
            .insert(relation, vec![vec![Value::Text("A".into())]]);
        let mut next = FiniteModel::default();
        next.relations
            .insert(relation, vec![vec![Value::Text("a".into())]]);
        assert_eq!(
            rel_impact_by_recompute(
                &RelExpr::Scan(relation),
                &old,
                &Change::Replace(next.clone()),
                &context,
                &registry,
            ),
            Impact::Unaffected
        );
        assert_eq!(
            rel_derivative_by_recompute(
                &RelExpr::Scan(relation),
                &old,
                &Change::Replace({
                    let mut changed = FiniteModel::default();
                    changed
                        .relations
                        .insert(relation, vec![vec![Value::Text("a".into())]]);
                    changed
                }),
                &context,
                &registry,
            ),
            Change::NoChange
        );
        let delta = rel_delta_by_recompute(
            &RelExpr::Scan(relation),
            &old,
            &Change::Replace(next.clone()),
            &context,
            &registry,
        )
        .unwrap();
        assert!(delta.is_empty());
        assert_eq!(
            delta.result_type,
            RelExpr::Scan(relation)
                .typecheck(&context, &registry)
                .unwrap()
        );
    }
    #[test]
    fn relational_bag_impact_ignores_physical_row_order() {
        let (context, registry, _, relation, _) = setup();
        let mut old = FiniteModel::default();
        old.relations.insert(
            relation,
            vec![
                vec![Value::Text("A".into()), Value::I64(1)],
                vec![Value::Text("B".into()), Value::I64(2)],
            ],
        );
        let mut next = FiniteModel::default();
        next.relations.insert(
            relation,
            vec![
                vec![Value::Text("B".into()), Value::I64(2)],
                vec![Value::Text("A".into()), Value::I64(1)],
            ],
        );
        assert_eq!(
            rel_impact_by_recompute(
                &RelExpr::Scan(relation),
                &old,
                &Change::Replace(next.clone()),
                &context,
                &registry,
            ),
            Impact::Unaffected
        );
    }

    #[test]
    fn relational_bag_impact_detects_multiplicity_change() {
        let (context, registry, _, relation, _) = setup();
        let mut old = FiniteModel::default();
        old.relations
            .insert(relation, vec![vec![Value::Text("A".into()), Value::I64(1)]]);
        let mut next = FiniteModel::default();
        next.relations.insert(
            relation,
            vec![
                vec![Value::Text("A".into()), Value::I64(1)],
                vec![Value::Text("a".into()), Value::I64(1)],
            ],
        );
        assert_eq!(
            rel_impact_by_recompute(
                &RelExpr::Scan(relation),
                &old,
                &Change::Replace(next.clone()),
                &context,
                &registry,
            ),
            Impact::Changed
        );
        let delta = rel_delta_by_recompute(
            &RelExpr::Scan(relation),
            &old,
            &Change::Replace(next),
            &context,
            &registry,
        )
        .unwrap();
        assert!(delta.removed.is_empty());
        assert_eq!(delta.inserted.len(), 1);
        assert!(matches!(&delta.inserted[0][0], Value::Text(_)));
    }

    #[test]
    fn optimized_scan_filter_project_delta_matches_recompute_oracle() {
        let (context, registry, text_eq, relation, _) = setup();
        let query = RelExpr::Project {
            input: Box::new(RelExpr::FilterEqConst {
                input: Box::new(RelExpr::Scan(relation)),
                column: 0,
                value: Value::Text("ALPHA".into()),
                equivalence: text_eq,
            }),
            columns: vec![0],
        };
        let mut old = FiniteModel::default();
        old.relations.insert(
            relation,
            vec![
                vec![Value::Text("Alpha".into()), Value::I64(1)],
                vec![Value::Text("Beta".into()), Value::I64(2)],
            ],
        );
        let mut next = old.clone();
        next.relations
            .get_mut(&relation)
            .unwrap()
            .push(vec![Value::Text("alpha".into()), Value::I64(3)]);
        let change = Change::Replace(next);

        let oracle = rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
        let optimized = rel_delta_optimized(&query, &old, &change, &context, &registry)
            .unwrap()
            .expect("scan/filter/bag-project path is supported");
        assert!(
            relation_deltas_semantically_equivalent(&optimized, &oracle, &context, &registry)
                .unwrap()
        );
        assert_eq!(optimized.inserted.len(), 1);
        assert!(optimized.removed.is_empty());
    }

    #[test]
    fn optimized_bag_project_cancels_projected_replacement_pairs() {
        let (context, registry, text_eq, relation, _) = setup();
        let query = RelExpr::Project {
            input: Box::new(RelExpr::FilterEqConst {
                input: Box::new(RelExpr::Scan(relation)),
                column: 0,
                value: Value::Text("ALPHA".into()),
                equivalence: text_eq,
            }),
            columns: vec![0],
        };
        let mut old = FiniteModel::default();
        old.relations.insert(
            relation,
            vec![vec![Value::Text("Alpha".into()), Value::I64(1)]],
        );
        let mut next = FiniteModel::default();
        next.relations.insert(
            relation,
            vec![vec![Value::Text("alpha".into()), Value::I64(2)]],
        );
        let change = Change::Replace(next);

        let oracle = rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
        let optimized = rel_delta_optimized(&query, &old, &change, &context, &registry)
            .unwrap()
            .expect("scan/filter/bag-project path is supported");
        assert!(oracle.is_empty());
        assert!(
            relation_deltas_semantically_equivalent(&optimized, &oracle, &context, &registry)
                .unwrap()
        );
    }

    #[test]
    fn optimized_delta_matches_oracle_over_small_hostile_bag_state_space() {
        let (context, registry, text_eq, relation, _) = setup();
        let query = RelExpr::Project {
            input: Box::new(RelExpr::FilterEqConst {
                input: Box::new(RelExpr::Scan(relation)),
                column: 0,
                value: Value::Text("A".into()),
                equivalence: text_eq,
            }),
            columns: vec![0],
        };
        let rows = [
            vec![Value::Text("A".into()), Value::I64(1)],
            vec![Value::Text("a".into()), Value::I64(2)],
            vec![Value::Text("B".into()), Value::I64(3)],
        ];

        for old_mask in 0_u8..8 {
            for next_mask in 0_u8..8 {
                let model_for = |mask: u8| {
                    let mut model = FiniteModel::default();
                    model.relations.insert(
                        relation,
                        rows.iter()
                            .enumerate()
                            .filter(|(index, _)| mask & (1 << index) != 0)
                            .map(|(_, row)| row.clone())
                            .collect(),
                    );
                    model
                };
                let old = model_for(old_mask);
                let change = Change::Replace(model_for(next_mask));
                let oracle =
                    rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
                let optimized = rel_delta_optimized(&query, &old, &change, &context, &registry)
                    .unwrap()
                    .expect("scan/filter/bag-project path is supported");
                assert!(
                    relation_deltas_semantically_equivalent(
                        &optimized, &oracle, &context, &registry,
                    )
                    .unwrap(),
                    "old={old_mask:03b}, next={next_mask:03b}, optimized={optimized:?}, oracle={oracle:?}"
                );
            }
        }
    }

    #[test]
    fn materialized_set_support_state_updates_without_rebuilding_old_rows() {
        let (context, registry, text_eq, _, _) = setup();
        let result_type = RelType {
            columns: vec![TypeExpr::Scalar(ScalarType::Text)],
            semantics: RelationSemantics::Set {
                column_equivalences: vec![text_eq],
            },
        };
        let row_upper = vec![Value::Text("A".into())];
        let row_lower = vec![Value::Text("a".into())];
        let mut state = MaterializedSetSupportState::build(
            &[row_upper.clone(), row_lower.clone()],
            result_type,
            &context,
            &registry,
        )
        .unwrap();
        assert_eq!(
            state
                .support_count(&row_upper, &context, &registry)
                .unwrap(),
            2
        );

        let first = state
            .apply_rows_delta(Vec::new(), vec![row_upper.clone()], &context, &registry)
            .unwrap();
        assert!(first.is_empty());
        assert_eq!(
            state
                .support_count(&row_lower, &context, &registry)
                .unwrap(),
            1
        );

        let second = state
            .apply_rows_delta(Vec::new(), vec![row_lower.clone()], &context, &registry)
            .unwrap();
        assert!(second.inserted.is_empty());
        assert_eq!(second.removed.len(), 1);
        assert_eq!(
            state
                .support_count(&row_upper, &context, &registry)
                .unwrap(),
            0
        );

        let third = state
            .apply_rows_delta(vec![row_lower.clone()], Vec::new(), &context, &registry)
            .unwrap();
        assert_eq!(third.inserted.len(), 1);
        assert!(third.removed.is_empty());
        assert_eq!(
            state
                .support_count(&row_upper, &context, &registry)
                .unwrap(),
            1
        );
    }

    #[test]
    fn materialized_set_support_state_is_context_bound_and_atomic_on_error() {
        let (context, registry, text_eq, _, _) = setup();
        let result_type = RelType {
            columns: vec![TypeExpr::Scalar(ScalarType::Text)],
            semantics: RelationSemantics::Set {
                column_equivalences: vec![text_eq],
            },
        };
        let row = vec![Value::Text("A".into())];
        let mut state = MaterializedSetSupportState::build(
            std::slice::from_ref(&row),
            result_type,
            &context,
            &registry,
        )
        .unwrap();
        let before = state.clone();
        assert_eq!(
            state.apply_rows_delta(vec![vec![Value::I64(7)]], Vec::new(), &context, &registry,),
            Err(RelQueryError::TypeMismatch)
        );
        assert_eq!(state, before);
        assert_eq!(
            state.apply_rows_delta(Vec::new(), vec![row.clone(), row], &context, &registry),
            Err(RelQueryError::InconsistentIncrementalDelta)
        );
        assert_eq!(state, before);

        let mut other_context = context.clone();
        other_context.environment = SemanticEnvironment::new(SemanticEnvId::new(9999));
        assert_eq!(
            state.support_count(&vec![Value::Text("A".into())], &other_context, &registry),
            Err(RelQueryError::SemanticRevisionMismatch)
        );
    }

    #[test]
    fn zero_crossing_kernel_plans_without_mutating_and_commits_once() {
        let (context, registry, text_eq, _, _) = setup();
        let result_type = RelType {
            columns: vec![TypeExpr::Scalar(ScalarType::Text)],
            semantics: RelationSemantics::Set {
                column_equivalences: vec![text_eq],
            },
        };
        let upper = vec![Value::Text("A".into())];
        let lower = vec![Value::Text("a".into())];
        let mut state = MaterializedSetSupportState::build(
            &[upper.clone(), lower.clone()],
            result_type,
            &context,
            &registry,
        )
        .unwrap();

        let remove_both = CompactDelta::Two(
            Weighted {
                weight: -1,
                row: upper.clone(),
            },
            Weighted {
                weight: -1,
                row: lower.clone(),
            },
        );
        let planned = state
            .plan_delta_view(&remove_both, &context, &registry)
            .unwrap();
        assert_eq!(state.support_count(&upper, &context, &registry).unwrap(), 2);
        assert_eq!(planned.effect.support_len(), 1);
        state.commit_support_patch(planned.patch);
        assert_eq!(state.support_count(&upper, &context, &registry).unwrap(), 0);

        let invalid = CompactDelta::one(-1, upper.clone());
        let before = state.clone();
        assert_eq!(
            state.plan_delta_view(&invalid, &context, &registry),
            Err(RelQueryError::InconsistentIncrementalDelta)
        );
        assert_eq!(state, before);
    }

    #[test]
    fn project_bag_keeps_max_weight_compact_and_cancels_semantically() {
        let (context, registry, _, relation, _) = setup();
        let query = RelExpr::Project {
            input: Box::new(RelExpr::Scan(relation)),
            columns: vec![0],
        };
        let result_type = query.typecheck(&context, &registry).unwrap();
        let positive = vec![Value::Text("Alpha".into()), Value::I64(1)];
        let negative = vec![Value::Text("alpha".into()), Value::I64(2)];
        let cancel = CompactDelta::Two(
            Weighted {
                weight: i64::MAX,
                row: positive.clone(),
            },
            Weighted {
                weight: -i64::MAX,
                row: negative,
            },
        );
        let cancelled =
            project_bag_delta_view(&cancel, &[0], &result_type, &context, &registry).unwrap();
        assert_eq!(cancelled.support_len(), 0);

        let one = CompactDelta::one(i64::MAX, positive);
        let projected =
            project_bag_delta_view(&one, &[0], &result_type, &context, &registry).unwrap();
        let mut effect = Vec::new();
        projected.visit_exact(|weight, row| {
            effect.push((
                MaterializedJoinDeltaState::exact_integer_to_i64(weight).unwrap(),
                row.clone(),
            ));
        });
        assert_eq!(effect, vec![(i64::MAX, vec![Value::Text("Alpha".into())])]);
    }

    #[test]
    fn project_bag_keeps_exact_coefficient_beyond_i64_as_one_atom() {
        let (context, registry, _, relation, _) = setup();
        let query = RelExpr::Project {
            input: Box::new(RelExpr::Scan(relation)),
            columns: vec![0],
        };
        let result_type = query.typecheck(&context, &registry).unwrap();
        let row = vec![Value::Text("Alpha".into()), Value::I64(1)];
        let coefficient = kernel_exact::ExactInteger::from_i64(i64::MAX)
            .scale_by_natural(&kernel_exact::ExactNatural::from_u64(2));
        let mut input = ExactDelta::default();
        input.push_exact(coefficient.clone(), row);

        let projected =
            project_bag_delta_view(&input, &[0], &result_type, &context, &registry).unwrap();
        assert_eq!(projected.support_len(), 1);
        projected.visit_exact(|weight, row| {
            assert_eq!(weight, &coefficient);
            assert_eq!(row, &vec![Value::Text("Alpha".into())]);
        });
    }

    #[test]
    fn set_support_tracks_exact_multiplicity_beyond_i64_without_expansion() {
        let (context, registry, text_eq, _, _) = setup();
        let result_type = RelType {
            semantics: RelationSemantics::Set {
                column_equivalences: vec![text_eq],
            },
            columns: vec![kernel_schema::TypeExpr::Scalar(
                kernel_schema::ScalarType::Text,
            )],
        };
        let row = vec![Value::Text("Alpha".into())];
        let mut state =
            MaterializedSetSupportState::build(&[], result_type, &context, &registry).unwrap();
        let magnitude = kernel_exact::ExactNatural::from_u128(u128::from(i64::MAX as u64) + 7);
        let mut inserted = ExactDelta::default();
        inserted.push_exact(
            kernel_exact::ExactInteger::from_parts(false, magnitude.clone()),
            row.clone(),
        );
        let planned = state
            .plan_delta_view(&inserted, &context, &registry)
            .unwrap();
        assert_eq!(planned.effect.support_len(), 1);
        state.commit_support_patch(planned.patch);
        assert_eq!(state.test_support_count_exact_at(0), Some(&magnitude));

        let mut removed = ExactDelta::default();
        removed.push_exact(kernel_exact::ExactInteger::from_parts(true, magnitude), row);
        let planned = state
            .plan_delta_view(&removed, &context, &registry)
            .unwrap();
        assert_eq!(planned.effect.support_len(), 1);
        state.commit_support_patch(planned.patch);
        assert!(
            state
                .test_support_count_exact_at(0)
                .is_some_and(kernel_exact::ExactNatural::is_zero)
        );
    }

    #[test]
    fn exact_quotient_materialization_cancels_beyond_i64_before_observation() {
        let (context, registry, text_eq, _, _) = setup();
        let result_type = RelType {
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![text_eq],
            },
            columns: vec![TypeExpr::Scalar(ScalarType::Text)],
        };
        let magnitude = kernel_exact::ExactNatural::from_u128(u128::from(i64::MAX as u64) + 17);
        let mut delta = ExactDelta::default();
        delta.push_exact(
            kernel_exact::ExactInteger::from_parts(false, magnitude.clone()),
            vec![Value::Text("Alpha".into())],
        );
        delta.push_exact(
            kernel_exact::ExactInteger::from_parts(true, magnitude),
            vec![Value::Text("alpha".into())],
        );
        delta.push_exact(
            kernel_exact::ExactInteger::from_i64(1),
            vec![Value::Text("ALPHA".into())],
        );

        let materialized =
            materialize_exact_quotient_delta_view(&delta, result_type.clone(), &context, &registry)
                .unwrap();
        assert_eq!(materialized.result_type, result_type);
        assert_eq!(materialized.removed, Vec::<Row>::new());
        assert_eq!(materialized.inserted.len(), 1);
        assert!(
            registry
                .equivalent(
                    &context,
                    text_eq,
                    &materialized.inserted[0][0],
                    &Value::Text("alpha".into()),
                )
                .unwrap()
        );
    }

    #[test]
    fn relation_delta_indexed_apply_preserves_first_representative_and_row_order() {
        let (context, registry, text_eq, _, _) = setup();
        let result_type = RelType {
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![text_eq],
            },
            columns: vec![TypeExpr::Scalar(ScalarType::Text)],
        };
        let old = RelationValue::Bag(vec![
            vec![Value::Text("Alpha".into())],
            vec![Value::Text("aLPHa".into())],
            vec![Value::Text("Beta".into())],
        ]);
        let delta = RelationDelta {
            removed: vec![vec![Value::Text("ALPHA".into())]],
            inserted: vec![vec![Value::Text("Gamma".into())]],
            result_type,
        };

        assert_eq!(
            delta.apply_to_value(old, &context, &registry).unwrap(),
            RelationValue::Bag(vec![
                vec![Value::Text("aLPHa".into())],
                vec![Value::Text("Beta".into())],
                vec![Value::Text("Gamma".into())],
            ])
        );
    }

    #[test]
    fn materialized_group_applies_max_weight_without_expanding_multiplicity() {
        let (context, registry, text_eq, relation, _) = setup();
        let query = RelExpr::Group {
            input: Box::new(RelExpr::Scan(relation)),
            group_columns: vec![0],
            group_equivalences: vec![text_eq],
            aggregate: AggregateSpec::Count {
                result_equivalence: SemanticId::new(101),
            },
        };
        let mut model = FiniteModel::default();
        model.relations.insert(relation, Vec::new());
        let state = MaterializedGroupDeltaState::build(&query, &model, &context, &registry)
            .unwrap()
            .unwrap();
        let row = vec![Value::Text("A".into()), Value::I64(1)];
        let delta = CompactDelta::one(i64::MAX, row);
        let planned_effect = state
            .test_plan_legacy_effect(&delta, &context, &registry)
            .unwrap();
        let mut effect = Vec::new();
        planned_effect.visit(|weight, row| effect.push((weight, row.clone())));
        assert_eq!(
            effect,
            vec![(1, vec![Value::Text("A".into()), Value::I64(i64::MAX)],)]
        );
    }

    #[test]
    fn materialized_group_count_state_matches_recompute_across_sequential_changes() {
        let (context, registry, text_eq, relation, _) = setup();
        let count_eq = SemanticId::new(101);
        let query = RelExpr::Group {
            input: Box::new(RelExpr::Scan(relation)),
            group_columns: vec![0],
            group_equivalences: vec![text_eq],
            aggregate: AggregateSpec::Count {
                result_equivalence: count_eq,
            },
        };
        let rows = [
            vec![Value::Text("A".into()), Value::I64(1)],
            vec![Value::Text("a".into()), Value::I64(2)],
            vec![Value::Text("B".into()), Value::I64(3)],
        ];
        let model_for = |mask: u8| {
            let mut model = FiniteModel::default();
            model.relations.insert(
                relation,
                rows.iter()
                    .enumerate()
                    .filter(|(index, _)| mask & (1 << index) != 0)
                    .map(|(_, row)| row.clone())
                    .collect(),
            );
            model
        };
        let sequence = [0_u8, 3, 2, 6, 7, 4, 5, 1, 0];
        let mut old = model_for(sequence[0]);
        let mut state = MaterializedGroupDeltaState::build(&query, &old, &context, &registry)
            .unwrap()
            .expect("group state is supported");
        assert!(state.test_has_semantic_lookup());
        assert!(state.test_group_encoder_count().is_some());
        for &mask in &sequence[1..] {
            let next = model_for(mask);
            let change = Change::Replace(next.clone());
            let oracle =
                rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
            let maintained = state
                .apply_model_change(&old, &change, &context, &registry)
                .unwrap();
            assert!(
                relation_deltas_semantically_equivalent(&maintained, &oracle, &context, &registry,)
                    .unwrap(),
                "next mask {mask:03b}: maintained={maintained:?} oracle={oracle:?}"
            );
            old = next;
        }
        assert_eq!(state.group_count(), 0);
    }

    #[test]
    fn materialized_exact_f64_group_state_matches_recompute_with_deletions() {
        let relation = SemanticId::new(2580);
        let text_eq = SemanticId::new(2581);
        let f64_eq = SemanticId::new(2582);
        let mut registry = SemanticRegistry::default();
        let text_digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let f64_digest = registry.install_equivalence(EquivalenceModule::F64Bitwise);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(2580));
        environment.pin_module(text_eq, text_digest);
        environment.pin_module(f64_eq, f64_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(2580));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::Text),
                    TypeExpr::Scalar(ScalarType::F64),
                ],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![text_eq, f64_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::Group {
            input: Box::new(RelExpr::Scan(relation)),
            group_columns: vec![0],
            group_equivalences: vec![text_eq],
            aggregate: AggregateSpec::ExactF64Sum {
                value_column: 1,
                result_equivalence: f64_eq,
            },
        };
        let rows = [
            vec![Value::Text("A".into()), Value::F64Bits(0.1_f64.to_bits())],
            vec![Value::Text("a".into()), Value::F64Bits(0.2_f64.to_bits())],
            vec![
                Value::Text("B".into()),
                Value::F64Bits((-3.5_f64).to_bits()),
            ],
        ];
        let model_for = |mask: u8| {
            let mut model = FiniteModel::default();
            model.relations.insert(
                relation,
                rows.iter()
                    .enumerate()
                    .filter(|(index, _)| mask & (1 << index) != 0)
                    .map(|(_, row)| row.clone())
                    .collect(),
            );
            model
        };
        let sequence = [0_u8, 7, 6, 2, 3, 1, 5, 4, 0];
        let mut old = model_for(sequence[0]);
        let mut state = MaterializedGroupDeltaState::build(&query, &old, &context, &registry)
            .unwrap()
            .expect("exact group state is supported");
        for &mask in &sequence[1..] {
            let next = model_for(mask);
            let change = Change::Replace(next.clone());
            let oracle =
                rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
            let maintained = state
                .apply_model_change(&old, &change, &context, &registry)
                .unwrap();
            assert!(
                relation_deltas_semantically_equivalent(&maintained, &oracle, &context, &registry,)
                    .unwrap(),
                "next mask {mask:03b}: maintained={maintained:?} oracle={oracle:?}"
            );
            old = next;
        }
        assert_eq!(state.group_count(), 0);
    }

    #[test]
    fn materialized_global_group_count_preserves_empty_identity_row() {
        let (context, registry, _, relation, _) = setup();
        let count_eq = SemanticId::new(101);
        let query = RelExpr::Group {
            input: Box::new(RelExpr::Scan(relation)),
            group_columns: vec![],
            group_equivalences: vec![],
            aggregate: AggregateSpec::Count {
                result_equivalence: count_eq,
            },
        };
        let mut empty = FiniteModel::default();
        empty.relations.insert(relation, Vec::new());
        let mut one = FiniteModel::default();
        one.relations
            .insert(relation, vec![vec![Value::Text("A".into()), Value::I64(1)]]);
        let mut state = MaterializedGroupDeltaState::build(&query, &empty, &context, &registry)
            .unwrap()
            .unwrap();
        for (old, next) in [
            (&empty, &one),
            (&one, &empty),
            (&empty, &one),
            (&one, &empty),
        ] {
            let change = Change::Replace(next.clone());
            let oracle = rel_delta_by_recompute(&query, old, &change, &context, &registry).unwrap();
            let maintained = state
                .apply_model_change(old, &change, &context, &registry)
                .unwrap();
            assert!(
                relation_deltas_semantically_equivalent(&maintained, &oracle, &context, &registry,)
                    .unwrap()
            );
        }
        assert_eq!(state.group_count(), 1);
    }

    #[test]
    fn materialized_group_input_delta_rejects_malformed_or_underflowing_change_atomically() {
        let (context, registry, text_eq, relation, _) = setup();
        let query = RelExpr::Group {
            input: Box::new(RelExpr::Scan(relation)),
            group_columns: vec![0],
            group_equivalences: vec![text_eq],
            aggregate: AggregateSpec::Count {
                result_equivalence: SemanticId::new(101),
            },
        };
        let mut model = FiniteModel::default();
        let row = vec![Value::Text("A".into()), Value::I64(1)];
        model.relations.insert(relation, vec![row.clone()]);
        let mut state = MaterializedGroupDeltaState::build(&query, &model, &context, &registry)
            .unwrap()
            .unwrap();
        let before = state.clone();
        let input_type = RelExpr::Scan(relation)
            .typecheck(&context, &registry)
            .unwrap();
        let malformed = RelationDelta {
            inserted: vec![vec![Value::Text("B".into()), Value::Text("wrong".into())]],
            removed: Vec::new(),
            result_type: input_type.clone(),
        };
        assert_eq!(
            state.apply_input_delta(&malformed, &context, &registry),
            Err(RelQueryError::TypeMismatch)
        );
        assert_eq!(state, before);

        let underflow = RelationDelta {
            inserted: Vec::new(),
            removed: vec![row.clone(), row],
            result_type: input_type,
        };
        assert_eq!(
            state.apply_input_delta(&underflow, &context, &registry),
            Err(RelQueryError::Aggregate(
                kernel_aggregate::AggregateError::CountUnderflow
            ))
        );
        assert_eq!(state, before);
    }

    #[test]
    fn materialized_i64_count_fast_path_matches_recompute_sequentially() {
        let relation = SemanticId::new(2590);
        let i64_eq = SemanticId::new(2591);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(2590));
        environment.pin_module(i64_eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(2590));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![i64_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::Group {
            input: Box::new(RelExpr::Scan(relation)),
            group_columns: vec![0],
            group_equivalences: vec![i64_eq],
            aggregate: AggregateSpec::Count {
                result_equivalence: i64_eq,
            },
        };
        let model_for = |values: &[i64]| {
            let mut model = FiniteModel::default();
            model.relations.insert(
                relation,
                values
                    .iter()
                    .map(|value| vec![Value::I64(*value)])
                    .collect(),
            );
            model
        };
        let states = [
            vec![1, 1, 2],
            vec![1, 2, 3],
            vec![3, 3],
            vec![],
            vec![2, 2, 2],
        ];
        let mut old = model_for(&states[0]);
        let mut state = MaterializedGroupDeltaState::build(&query, &old, &context, &registry)
            .unwrap()
            .unwrap();
        for values in &states[1..] {
            let next = model_for(values);
            let change = Change::Replace(next.clone());
            let oracle =
                rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
            let maintained = state
                .apply_model_change(&old, &change, &context, &registry)
                .unwrap();
            assert!(
                relation_deltas_semantically_equivalent(&maintained, &oracle, &context, &registry,)
                    .unwrap()
            );
            old = next;
        }
    }

    #[test]
    fn dense_i64_group_plans_without_mutating_and_matches_recompute() {
        let relation = SemanticId::new(2592);
        let i64_eq = SemanticId::new(2593);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(2592));
        environment.pin_module(i64_eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(2592));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![i64_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::Group {
            input: Box::new(RelExpr::Scan(relation)),
            group_columns: vec![0],
            group_equivalences: vec![i64_eq],
            aggregate: AggregateSpec::Count {
                result_equivalence: i64_eq,
            },
        };
        let mut old = FiniteModel::default();
        old.relations.insert(
            relation,
            vec![
                vec![Value::I64(0)],
                vec![Value::I64(1)],
                vec![Value::I64(2)],
            ],
        );
        let mut next = old.clone();
        next.relations.insert(
            relation,
            vec![
                vec![Value::I64(1)],
                vec![Value::I64(2)],
                vec![Value::I64(3)],
            ],
        );
        let mut state = MaterializedGroupDeltaState::build(&query, &old, &context, &registry)
            .unwrap()
            .unwrap();
        assert!(state.test_dense_i64_count_enabled());

        let carrier = CompactDelta::replace(vec![Value::I64(0)], vec![Value::I64(3)]);
        let observation = state.test_plan_commit_i64_count(&carrier).unwrap();
        assert!(observation.retain_dense);
        assert_eq!(observation.dense_move, Some((0, 3)));
        assert!(observation.unchanged_before_commit);

        let change = Change::Replace(next);
        let oracle = rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
        let maintained =
            materialize_delta_view(&observation.effect, state.result_type().clone()).unwrap();
        assert!(
            relation_deltas_semantically_equivalent(&maintained, &oracle, &context, &registry,)
                .unwrap()
        );
        assert!(state.test_dense_i64_count_enabled());
    }

    #[test]
    fn dense_i64_group_outlier_falls_back_before_commit_without_semantic_error() {
        let relation = SemanticId::new(2594);
        let i64_eq = SemanticId::new(2595);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(2594));
        environment.pin_module(i64_eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(2594));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![i64_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::Group {
            input: Box::new(RelExpr::Scan(relation)),
            group_columns: vec![0],
            group_equivalences: vec![i64_eq],
            aggregate: AggregateSpec::Count {
                result_equivalence: i64_eq,
            },
        };
        let mut old = FiniteModel::default();
        old.relations
            .insert(relation, vec![vec![Value::I64(0)], vec![Value::I64(1)]]);
        let mut next = FiniteModel::default();
        next.relations.insert(
            relation,
            vec![vec![Value::I64(1)], vec![Value::I64(10_000)]],
        );
        let mut state = MaterializedGroupDeltaState::build(&query, &old, &context, &registry)
            .unwrap()
            .unwrap();
        assert!(state.test_dense_i64_count_enabled());

        let carrier = CompactDelta::replace(vec![Value::I64(0)], vec![Value::I64(10_000)]);
        let observation = state.test_plan_commit_i64_count(&carrier).unwrap();
        assert!(!observation.retain_dense);
        assert!(observation.unchanged_before_commit);
        assert!(!state.test_dense_i64_count_enabled());

        let change = Change::Replace(next);
        let oracle = rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
        let maintained =
            materialize_delta_view(&observation.effect, state.result_type().clone()).unwrap();
        assert!(
            relation_deltas_semantically_equivalent(&maintained, &oracle, &context, &registry,)
                .unwrap()
        );
    }

    #[test]
    fn optimized_set_project_uses_support_counts_when_projection_hides_a_removal() {
        let relation = SemanticId::new(2520);
        let text_eq = SemanticId::new(2521);
        let i64_eq = SemanticId::new(2522);
        let mut registry = SemanticRegistry::default();
        let text_digest = registry.install_equivalence(EquivalenceModule::TextExact);
        let i64_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(2520));
        environment.pin_module(text_eq, text_digest);
        environment.pin_module(i64_eq, i64_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(2520));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::Text),
                    TypeExpr::Scalar(ScalarType::I64),
                ],
                semantics: RelationSemantics::Set {
                    column_equivalences: vec![text_eq, i64_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::Project {
            input: Box::new(RelExpr::Scan(relation)),
            columns: vec![0],
        };
        let mut old = FiniteModel::default();
        old.relations.insert(
            relation,
            vec![
                vec![Value::Text("A".into()), Value::I64(1)],
                vec![Value::Text("A".into()), Value::I64(2)],
            ],
        );
        let mut next = FiniteModel::default();
        next.relations
            .insert(relation, vec![vec![Value::Text("A".into()), Value::I64(2)]]);
        let change = Change::Replace(next);

        assert!(
            rel_delta_by_recompute(&query, &old, &change, &context, &registry)
                .unwrap()
                .is_empty()
        );
        let optimized = rel_delta_optimized(&query, &old, &change, &context, &registry)
            .unwrap()
            .expect("set projection support-count path is supported");
        assert!(optimized.is_empty());
    }

    #[test]
    fn materialized_support_state_matches_set_projection_oracle_over_all_small_transitions() {
        let relation = SemanticId::new(2525);
        let text_eq = SemanticId::new(2526);
        let i64_eq = SemanticId::new(2527);
        let mut registry = SemanticRegistry::default();
        let text_digest = registry.install_equivalence(EquivalenceModule::TextExact);
        let i64_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(2525));
        environment.pin_module(text_eq, text_digest);
        environment.pin_module(i64_eq, i64_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(2525));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::Text),
                    TypeExpr::Scalar(ScalarType::I64),
                ],
                semantics: RelationSemantics::Set {
                    column_equivalences: vec![text_eq, i64_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::Project {
            input: Box::new(RelExpr::Scan(relation)),
            columns: vec![0],
        };
        let result_type = query.typecheck(&context, &registry).unwrap();
        let rows = [
            vec![Value::Text("A".into()), Value::I64(1)],
            vec![Value::Text("A".into()), Value::I64(2)],
            vec![Value::Text("B".into()), Value::I64(1)],
        ];
        let model_for = |mask: u8| {
            let mut model = FiniteModel::default();
            model.relations.insert(
                relation,
                rows.iter()
                    .enumerate()
                    .filter(|(index, _)| mask & (1 << index) != 0)
                    .map(|(_, row)| row.clone())
                    .collect(),
            );
            model
        };

        for old_mask in 0_u8..8 {
            for next_mask in 0_u8..8 {
                let old = model_for(old_mask);
                let change = Change::Replace(model_for(next_mask));
                let old_projected = project_rows(
                    old.relations
                        .materialize_owned(&relation)
                        .unwrap_or_default(),
                    &[0],
                )
                .unwrap();
                let mut state = MaterializedSetSupportState::build(
                    &old_projected,
                    result_type.clone(),
                    &context,
                    &registry,
                )
                .unwrap();
                let scan_delta = rel_delta_optimized(
                    &RelExpr::Scan(relation),
                    &old,
                    &change,
                    &context,
                    &registry,
                )
                .unwrap()
                .expect("scan delta is supported");
                let maintained = state
                    .apply_rows_delta(
                        project_rows(scan_delta.inserted, &[0]).unwrap(),
                        project_rows(scan_delta.removed, &[0]).unwrap(),
                        &context,
                        &registry,
                    )
                    .unwrap();
                let oracle =
                    rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
                assert!(
                    relation_deltas_semantically_equivalent(
                        &maintained,
                        &oracle,
                        &context,
                        &registry,
                    )
                    .unwrap(),
                    "old={old_mask:03b}, next={next_mask:03b}, maintained={maintained:?}, oracle={oracle:?}"
                );
            }
        }
    }

    #[test]
    fn long_lived_materialized_project_state_survives_sequential_model_changes() {
        let relation = SemanticId::new(2528);
        let text_eq = SemanticId::new(2529);
        let i64_eq = SemanticId::new(2539);
        let mut registry = SemanticRegistry::default();
        let text_digest = registry.install_equivalence(EquivalenceModule::TextExact);
        let i64_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(2528));
        environment.pin_module(text_eq, text_digest);
        environment.pin_module(i64_eq, i64_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(2528));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::Text),
                    TypeExpr::Scalar(ScalarType::I64),
                ],
                semantics: RelationSemantics::Set {
                    column_equivalences: vec![text_eq, i64_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::Project {
            input: Box::new(RelExpr::Scan(relation)),
            columns: vec![0],
        };
        let rows = [
            vec![Value::Text("A".into()), Value::I64(1)],
            vec![Value::Text("A".into()), Value::I64(2)],
            vec![Value::Text("B".into()), Value::I64(1)],
        ];
        let model_for = |mask: u8| {
            let mut model = FiniteModel::default();
            model.relations.insert(
                relation,
                rows.iter()
                    .enumerate()
                    .filter(|(index, _)| mask & (1 << index) != 0)
                    .map(|(_, row)| row.clone())
                    .collect(),
            );
            model
        };

        let mut old = model_for(0);
        let mut state = MaterializedRelDeltaState::build(&query, &old, &context, &registry)
            .unwrap()
            .expect("set projection has materialized state");
        for next_mask in [3_u8, 2, 6, 0, 5, 1, 7, 4] {
            let next = model_for(next_mask);
            let change = Change::Replace(next.clone());
            let oracle =
                rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
            let maintained = state
                .apply_model_change(&old, &change, &context, &registry)
                .unwrap();
            assert!(
                relation_deltas_semantically_equivalent(&maintained, &oracle, &context, &registry,)
                    .unwrap(),
                "next={next_mask:03b}, maintained={maintained:?}, oracle={oracle:?}"
            );
            old = next;
        }
    }

    #[test]
    fn long_lived_materialized_distinct_state_survives_sequential_model_changes() {
        let (context, registry, text_eq, relation, _) = setup();
        let query = RelExpr::Distinct {
            input: Box::new(RelExpr::Project {
                input: Box::new(RelExpr::Scan(relation)),
                columns: vec![0],
            }),
            column_equivalences: vec![text_eq],
        };
        let rows = [
            vec![Value::Text("A".into()), Value::I64(1)],
            vec![Value::Text("a".into()), Value::I64(2)],
            vec![Value::Text("B".into()), Value::I64(3)],
        ];
        let model_for = |mask: u8| {
            let mut model = FiniteModel::default();
            model.relations.insert(
                relation,
                rows.iter()
                    .enumerate()
                    .filter(|(index, _)| mask & (1 << index) != 0)
                    .map(|(_, row)| row.clone())
                    .collect(),
            );
            model
        };

        let mut old = model_for(0);
        let mut state = MaterializedRelDeltaState::build(&query, &old, &context, &registry)
            .unwrap()
            .expect("distinct has materialized state");
        for next_mask in [3_u8, 2, 6, 0, 5, 1, 7, 4] {
            let next = model_for(next_mask);
            let change = Change::Replace(next.clone());
            let oracle =
                rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
            let maintained = state
                .apply_model_change(&old, &change, &context, &registry)
                .unwrap();
            assert!(
                relation_deltas_semantically_equivalent(&maintained, &oracle, &context, &registry,)
                    .unwrap(),
                "next={next_mask:03b}, maintained={maintained:?}, oracle={oracle:?}"
            );
            old = next;
        }
    }

    #[test]
    fn optimized_set_project_matches_oracle_over_small_support_state_space() {
        let relation = SemanticId::new(2530);
        let text_eq = SemanticId::new(2531);
        let i64_eq = SemanticId::new(2532);
        let mut registry = SemanticRegistry::default();
        let text_digest = registry.install_equivalence(EquivalenceModule::TextExact);
        let i64_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(2530));
        environment.pin_module(text_eq, text_digest);
        environment.pin_module(i64_eq, i64_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(2530));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::Text),
                    TypeExpr::Scalar(ScalarType::I64),
                ],
                semantics: RelationSemantics::Set {
                    column_equivalences: vec![text_eq, i64_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::Project {
            input: Box::new(RelExpr::Scan(relation)),
            columns: vec![0],
        };
        let rows = [
            vec![Value::Text("A".into()), Value::I64(1)],
            vec![Value::Text("A".into()), Value::I64(2)],
            vec![Value::Text("B".into()), Value::I64(1)],
        ];

        for old_mask in 0_u8..8 {
            for next_mask in 0_u8..8 {
                let model_for = |mask: u8| {
                    let mut model = FiniteModel::default();
                    model.relations.insert(
                        relation,
                        rows.iter()
                            .enumerate()
                            .filter(|(index, _)| mask & (1 << index) != 0)
                            .map(|(_, row)| row.clone())
                            .collect(),
                    );
                    model
                };
                let old = model_for(old_mask);
                let change = Change::Replace(model_for(next_mask));
                let oracle =
                    rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
                let optimized = rel_delta_optimized(&query, &old, &change, &context, &registry)
                    .unwrap()
                    .expect("set projection support-count path is supported");
                assert!(
                    relation_deltas_semantically_equivalent(
                        &optimized, &oracle, &context, &registry,
                    )
                    .unwrap(),
                    "old={old_mask:03b}, next={next_mask:03b}, optimized={optimized:?}, oracle={oracle:?}"
                );
            }
        }
    }

    #[test]
    fn materialized_support_state_matches_distinct_oracle_over_all_small_transitions() {
        let (context, registry, text_eq, relation, _) = setup();
        let child = RelExpr::Project {
            input: Box::new(RelExpr::Scan(relation)),
            columns: vec![0],
        };
        let query = RelExpr::Distinct {
            input: Box::new(child.clone()),
            column_equivalences: vec![text_eq],
        };
        let result_type = query.typecheck(&context, &registry).unwrap();
        let rows = [
            vec![Value::Text("A".into()), Value::I64(1)],
            vec![Value::Text("a".into()), Value::I64(2)],
            vec![Value::Text("B".into()), Value::I64(3)],
        ];
        let model_for = |mask: u8| {
            let mut model = FiniteModel::default();
            model.relations.insert(
                relation,
                rows.iter()
                    .enumerate()
                    .filter(|(index, _)| mask & (1 << index) != 0)
                    .map(|(_, row)| row.clone())
                    .collect(),
            );
            model
        };

        for old_mask in 0_u8..8 {
            for next_mask in 0_u8..8 {
                let old = model_for(old_mask);
                let next = model_for(next_mask);
                let change = Change::Replace(next);
                let old_child = child
                    .evaluate(&old, &context, &registry)
                    .unwrap()
                    .into_rows();
                let mut state = MaterializedSetSupportState::build(
                    &old_child,
                    result_type.clone(),
                    &context,
                    &registry,
                )
                .unwrap();
                let child_delta = rel_delta_optimized(&child, &old, &change, &context, &registry)
                    .unwrap()
                    .expect("bag project child delta is supported");
                let maintained = state
                    .apply_rows_delta(
                        child_delta.inserted,
                        child_delta.removed,
                        &context,
                        &registry,
                    )
                    .unwrap();
                let oracle =
                    rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
                assert!(
                    relation_deltas_semantically_equivalent(
                        &maintained,
                        &oracle,
                        &context,
                        &registry,
                    )
                    .unwrap(),
                    "old={old_mask:03b}, next={next_mask:03b}, maintained={maintained:?}, oracle={oracle:?}"
                );
            }
        }
    }

    #[test]
    fn optimized_distinct_support_counts_survive_duplicate_removal() {
        let (context, registry, text_eq, relation, _) = setup();
        let query = RelExpr::Distinct {
            input: Box::new(RelExpr::Project {
                input: Box::new(RelExpr::Scan(relation)),
                columns: vec![0],
            }),
            column_equivalences: vec![text_eq],
        };
        let mut old = FiniteModel::default();
        old.relations.insert(
            relation,
            vec![
                vec![Value::Text("A".into()), Value::I64(1)],
                vec![Value::Text("a".into()), Value::I64(2)],
            ],
        );
        let mut next = FiniteModel::default();
        next.relations
            .insert(relation, vec![vec![Value::Text("a".into()), Value::I64(2)]]);
        let change = Change::Replace(next);

        let oracle = rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
        let optimized = rel_delta_optimized(&query, &old, &change, &context, &registry)
            .unwrap()
            .expect("distinct support-count path is supported");
        assert!(oracle.is_empty());
        assert!(
            relation_deltas_semantically_equivalent(&optimized, &oracle, &context, &registry)
                .unwrap()
        );
    }

    #[test]
    fn optimized_distinct_matches_oracle_over_small_hostile_state_space() {
        let (context, registry, text_eq, relation, _) = setup();
        let query = RelExpr::Distinct {
            input: Box::new(RelExpr::Project {
                input: Box::new(RelExpr::Scan(relation)),
                columns: vec![0],
            }),
            column_equivalences: vec![text_eq],
        };
        let rows = [
            vec![Value::Text("A".into()), Value::I64(1)],
            vec![Value::Text("a".into()), Value::I64(2)],
            vec![Value::Text("B".into()), Value::I64(3)],
        ];

        for old_mask in 0_u8..8 {
            for next_mask in 0_u8..8 {
                let model_for = |mask: u8| {
                    let mut model = FiniteModel::default();
                    model.relations.insert(
                        relation,
                        rows.iter()
                            .enumerate()
                            .filter(|(index, _)| mask & (1 << index) != 0)
                            .map(|(_, row)| row.clone())
                            .collect(),
                    );
                    model
                };
                let old = model_for(old_mask);
                let change = Change::Replace(model_for(next_mask));
                let oracle =
                    rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
                let optimized = rel_delta_optimized(&query, &old, &change, &context, &registry)
                    .unwrap()
                    .expect("bag project + distinct support-count path is supported");
                assert!(
                    relation_deltas_semantically_equivalent(
                        &optimized, &oracle, &context, &registry,
                    )
                    .unwrap(),
                    "old={old_mask:03b}, next={next_mask:03b}, optimized={optimized:?}, oracle={oracle:?}"
                );
            }
        }
    }

    #[test]
    fn optimized_promote_to_bag_transports_input_delta() {
        let (context, registry, _, relation, _) = setup();
        let query = RelExpr::PromoteToBag(Box::new(RelExpr::Scan(relation)));
        let mut old = FiniteModel::default();
        old.relations
            .insert(relation, vec![vec![Value::Text("A".into()), Value::I64(1)]]);
        let mut next = old.clone();
        next.relations
            .get_mut(&relation)
            .unwrap()
            .push(vec![Value::Text("B".into()), Value::I64(2)]);
        let change = Change::Replace(next);

        let oracle = rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
        let optimized = rel_delta_optimized(&query, &old, &change, &context, &registry)
            .unwrap()
            .expect("promote-to-bag path is supported");
        assert!(
            relation_deltas_semantically_equivalent(&optimized, &oracle, &context, &registry)
                .unwrap()
        );
    }

    #[test]
    fn optimized_join_local_replay_matches_oracle_over_two_sided_state_space() {
        let (context, registry, text_eq, left, right) = setup();
        let query = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(right)),
            left_column: 0,
            right_column: 0,
            equivalence: text_eq,
        };
        let left_rows = [
            vec![Value::Text("A".into()), Value::I64(1)],
            vec![Value::Text("B".into()), Value::I64(2)],
        ];
        let right_rows = [
            vec![Value::Text("a".into()), Value::I64(10)],
            vec![Value::Text("B".into()), Value::I64(20)],
        ];

        let model_for = |state: u8| {
            let left_mask = state & 0b0011;
            let right_mask = (state >> 2) & 0b0011;
            let mut model = FiniteModel::default();
            model.relations.insert(
                left,
                left_rows
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| left_mask & (1 << index) != 0)
                    .map(|(_, row)| row.clone())
                    .collect(),
            );
            model.relations.insert(
                right,
                right_rows
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| right_mask & (1 << index) != 0)
                    .map(|(_, row)| row.clone())
                    .collect(),
            );
            model
        };

        for old_state in 0_u8..16 {
            for next_state in 0_u8..16 {
                let old = model_for(old_state);
                let change = Change::Replace(model_for(next_state));
                let oracle =
                    rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
                let optimized = rel_delta_optimized(&query, &old, &change, &context, &registry)
                    .unwrap()
                    .expect("join local-replay path is supported");
                assert!(
                    relation_deltas_semantically_equivalent(
                        &optimized, &oracle, &context, &registry,
                    )
                    .unwrap(),
                    "old={old_state:04b}, next={next_state:04b}, optimized={optimized:?}, oracle={oracle:?}"
                );
            }
        }
    }

    #[test]
    fn optimized_top_k_local_replay_matches_oracle_across_threshold_changes() {
        let relation = SemanticId::new(2540);
        let i64_eq = SemanticId::new(2541);
        let i64_order = SemanticId::new(2542);
        let mut registry = SemanticRegistry::default();
        let eq_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let order_digest = registry.install_ordering(OrderingModule::I64Ascending);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(2540));
        environment.pin_module(i64_eq, eq_digest);
        environment.pin_module(i64_order, order_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(2540));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![i64_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::TopKWithTies {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            ordering: i64_order,
            direction: OrderDirection::Ascending,
            k: 1,
        };
        let rows = [
            vec![Value::I64(1)],
            vec![Value::I64(2)],
            vec![Value::I64(2)],
        ];
        let model_for = |mask: u8| {
            let mut model = FiniteModel::default();
            model.relations.insert(
                relation,
                rows.iter()
                    .enumerate()
                    .filter(|(index, _)| mask & (1 << index) != 0)
                    .map(|(_, row)| row.clone())
                    .collect(),
            );
            model
        };

        for old_mask in 0_u8..8 {
            for next_mask in 0_u8..8 {
                let old = model_for(old_mask);
                let change = Change::Replace(model_for(next_mask));
                let oracle =
                    rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
                let optimized = rel_delta_optimized(&query, &old, &change, &context, &registry)
                    .unwrap()
                    .expect("top-k local-replay path is supported");
                assert!(
                    relation_deltas_semantically_equivalent(
                        &optimized, &oracle, &context, &registry,
                    )
                    .unwrap(),
                    "old={old_mask:03b}, next={next_mask:03b}, optimized={optimized:?}, oracle={oracle:?}"
                );
            }
        }
    }

    #[test]
    fn optimized_group_count_local_replay_matches_oracle_across_group_birth_and_death() {
        let (context, registry, text_eq, relation, _) = setup();
        let count_eq = SemanticId::new(101);
        let query = RelExpr::Group {
            input: Box::new(RelExpr::Scan(relation)),
            group_columns: vec![0],
            group_equivalences: vec![text_eq],
            aggregate: AggregateSpec::Count {
                result_equivalence: count_eq,
            },
        };
        let rows = [
            vec![Value::Text("A".into()), Value::I64(1)],
            vec![Value::Text("a".into()), Value::I64(2)],
            vec![Value::Text("B".into()), Value::I64(3)],
        ];
        let model_for = |mask: u8| {
            let mut model = FiniteModel::default();
            model.relations.insert(
                relation,
                rows.iter()
                    .enumerate()
                    .filter(|(index, _)| mask & (1 << index) != 0)
                    .map(|(_, row)| row.clone())
                    .collect(),
            );
            model
        };

        for old_mask in 0_u8..8 {
            for next_mask in 0_u8..8 {
                let old = model_for(old_mask);
                let change = Change::Replace(model_for(next_mask));
                let oracle =
                    rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
                let optimized = rel_delta_optimized(&query, &old, &change, &context, &registry)
                    .unwrap()
                    .expect("group local-replay path is supported");
                assert!(
                    relation_deltas_semantically_equivalent(
                        &optimized, &oracle, &context, &registry,
                    )
                    .unwrap(),
                    "old={old_mask:03b}, next={next_mask:03b}, optimized={optimized:?}, oracle={oracle:?}"
                );
            }
        }
    }

    #[test]
    fn optimized_global_group_count_handles_empty_identity_transitions() {
        let (context, registry, _, relation, _) = setup();
        let count_eq = SemanticId::new(101);
        let query = RelExpr::Group {
            input: Box::new(RelExpr::Scan(relation)),
            group_columns: vec![],
            group_equivalences: vec![],
            aggregate: AggregateSpec::Count {
                result_equivalence: count_eq,
            },
        };
        let rows = [
            vec![Value::Text("A".into()), Value::I64(1)],
            vec![Value::Text("B".into()), Value::I64(2)],
        ];
        let model_for = |mask: u8| {
            let mut model = FiniteModel::default();
            model.relations.insert(
                relation,
                rows.iter()
                    .enumerate()
                    .filter(|(index, _)| mask & (1 << index) != 0)
                    .map(|(_, row)| row.clone())
                    .collect(),
            );
            model
        };

        for old_mask in 0_u8..4 {
            for next_mask in 0_u8..4 {
                let old = model_for(old_mask);
                let change = Change::Replace(model_for(next_mask));
                let oracle =
                    rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
                let optimized = rel_delta_optimized(&query, &old, &change, &context, &registry)
                    .unwrap()
                    .expect("global group local-replay path is supported");
                assert!(
                    relation_deltas_semantically_equivalent(
                        &optimized, &oracle, &context, &registry,
                    )
                    .unwrap(),
                    "old={old_mask:02b}, next={next_mask:02b}, optimized={optimized:?}, oracle={oracle:?}"
                );
            }
        }
    }

    #[test]
    fn optimized_exact_f64_group_local_replay_matches_oracle() {
        let relation = SemanticId::new(2550);
        let text_eq = SemanticId::new(2551);
        let f64_eq = SemanticId::new(2552);
        let mut registry = SemanticRegistry::default();
        let text_digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let f64_digest = registry.install_equivalence(EquivalenceModule::F64Bitwise);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(2550));
        environment.pin_module(text_eq, text_digest);
        environment.pin_module(f64_eq, f64_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(2550));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::Text),
                    TypeExpr::Scalar(ScalarType::F64),
                ],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![text_eq, f64_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::Group {
            input: Box::new(RelExpr::Scan(relation)),
            group_columns: vec![0],
            group_equivalences: vec![text_eq],
            aggregate: AggregateSpec::ExactF64Sum {
                value_column: 1,
                result_equivalence: f64_eq,
            },
        };
        let rows = [
            vec![Value::Text("A".into()), Value::F64Bits(1.0_f64.to_bits())],
            vec![Value::Text("a".into()), Value::F64Bits(2.0_f64.to_bits())],
            vec![Value::Text("B".into()), Value::F64Bits(4.0_f64.to_bits())],
        ];
        let model_for = |mask: u8| {
            let mut model = FiniteModel::default();
            model.relations.insert(
                relation,
                rows.iter()
                    .enumerate()
                    .filter(|(index, _)| mask & (1 << index) != 0)
                    .map(|(_, row)| row.clone())
                    .collect(),
            );
            model
        };

        for old_mask in 0_u8..8 {
            for next_mask in 0_u8..8 {
                let old = model_for(old_mask);
                let change = Change::Replace(model_for(next_mask));
                let oracle =
                    rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
                let optimized = rel_delta_optimized(&query, &old, &change, &context, &registry)
                    .unwrap()
                    .expect("exact-sum group local-replay path is supported");
                assert!(
                    relation_deltas_semantically_equivalent(
                        &optimized, &oracle, &context, &registry,
                    )
                    .unwrap(),
                    "old={old_mask:03b}, next={next_mask:03b}, optimized={optimized:?}, oracle={oracle:?}"
                );
            }
        }
    }

    #[test]
    fn optimized_composed_set_distinct_join_promote_pipeline_matches_oracle() {
        let (context, registry, text_eq, left, right) = setup();
        let distinct_text = |relation| RelExpr::Distinct {
            input: Box::new(RelExpr::Project {
                input: Box::new(RelExpr::Scan(relation)),
                columns: vec![0],
            }),
            column_equivalences: vec![text_eq],
        };
        let query = RelExpr::PromoteToBag(Box::new(RelExpr::JoinEq {
            left: Box::new(distinct_text(left)),
            right: Box::new(distinct_text(right)),
            left_column: 0,
            right_column: 0,
            equivalence: text_eq,
        }));
        let left_rows = [
            vec![Value::Text("A".into()), Value::I64(1)],
            vec![Value::Text("a".into()), Value::I64(2)],
        ];
        let right_rows = [
            vec![Value::Text("A".into()), Value::I64(10)],
            vec![Value::Text("B".into()), Value::I64(20)],
        ];
        let model_for = |state: u8| {
            let left_mask = state & 0b0011;
            let right_mask = (state >> 2) & 0b0011;
            let mut model = FiniteModel::default();
            model.relations.insert(
                left,
                left_rows
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| left_mask & (1 << index) != 0)
                    .map(|(_, row)| row.clone())
                    .collect(),
            );
            model.relations.insert(
                right,
                right_rows
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| right_mask & (1 << index) != 0)
                    .map(|(_, row)| row.clone())
                    .collect(),
            );
            model
        };

        for old_state in 0_u8..16 {
            for next_state in 0_u8..16 {
                let old = model_for(old_state);
                let change = Change::Replace(model_for(next_state));
                let oracle =
                    rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
                let optimized = rel_delta_optimized(&query, &old, &change, &context, &registry)
                    .unwrap()
                    .expect("composed incremental pipeline is supported");
                assert!(
                    relation_deltas_semantically_equivalent(
                        &optimized, &oracle, &context, &registry,
                    )
                    .unwrap(),
                    "old={old_state:04b}, next={next_state:04b}, optimized={optimized:?}, oracle={oracle:?}"
                );
            }
        }
    }

    #[test]
    fn scan_preserves_set_semantics_from_schema() {
        let relation = SemanticId::new(300);
        let text_eq = SemanticId::new(301);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::TextExact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
        environment.pin_module(text_eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(1));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::Text)],
                semantics: RelationSemantics::Set {
                    column_equivalences: vec![text_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let mut model = FiniteModel::default();
        model
            .relations
            .insert(relation, vec![vec![Value::Text("x".into())]]);
        assert_eq!(
            RelExpr::Scan(relation).evaluate(&model, &context, &registry),
            Ok(RelationValue::Set {
                rows: vec![vec![Value::Text("x".into())]],
                column_equivalences: vec![text_eq],
            })
        );
    }
    #[test]
    fn typecheck_rejects_wrong_equality_even_for_empty_relation() {
        let relation = SemanticId::new(400);
        let wrong_eq = SemanticId::new(401);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
        environment.pin_module(wrong_eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(1));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::Text)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![wrong_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::Distinct {
            input: Box::new(RelExpr::Scan(relation)),
            column_equivalences: vec![wrong_eq],
        };
        assert!(matches!(
            query.prepare(&context, &registry),
            Err(RelQueryError::Semantic(
                kernel_semantics::SemanticError::EquivalenceDomainMismatch { .. }
            ))
        ));
    }
    #[test]
    fn typecheck_rejects_wrong_constant_type_on_empty_relation() {
        let relation = SemanticId::new(500);
        let text_eq = SemanticId::new(501);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::TextExact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
        environment.pin_module(text_eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(1));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::Text)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![text_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::FilterEqConst {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            value: Value::I64(7),
            equivalence: text_eq,
        };
        assert_eq!(
            query.prepare(&context, &registry),
            Err(RelQueryError::TypeMismatch)
        );
    }

    #[test]
    fn join_rejects_unrelated_entity_reference_types() {
        let left_relation = SemanticId::new(510);
        let right_relation = SemanticId::new(511);
        let person = SemanticId::new(512);
        let order = SemanticId::new(513);
        let entity_eq = SemanticId::new(514);
        let order_eq = SemanticId::new(515);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::LiveEntityIdExact(person));
        let order_digest =
            registry.install_equivalence(EquivalenceModule::LiveEntityIdExact(order));
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
        environment.pin_module(entity_eq, digest);
        environment.pin_module(order_eq, order_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(1));
        schema
            .define_relation(RelationDef {
                id: left_relation,
                columns: vec![TypeExpr::Scalar(ScalarType::LiveEntityRef(person))],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![entity_eq],
                },
            })
            .unwrap();
        schema
            .define_relation(RelationDef {
                id: right_relation,
                columns: vec![TypeExpr::Scalar(ScalarType::LiveEntityRef(order))],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![order_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(left_relation)),
            right: Box::new(RelExpr::Scan(right_relation)),
            left_column: 0,
            right_column: 0,
            equivalence: entity_eq,
        };
        assert_eq!(
            query.prepare(&context, &registry),
            Err(RelQueryError::TypeMismatch)
        );
    }
    #[test]
    fn prepared_query_pins_full_semantic_context_not_only_revision_numbers() {
        let relation = SemanticId::new(600);
        let text_eq = SemanticId::new(601);
        let i64_eq = SemanticId::new(602);
        let mut registry = SemanticRegistry::default();
        let text_digest = registry.install_equivalence(EquivalenceModule::TextExact);
        let i64_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut base_environment = SemanticEnvironment::new(SemanticEnvId::new(1));
        base_environment.pin_module(text_eq, text_digest);
        base_environment.pin_module(i64_eq, i64_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(1));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::Text)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![text_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment: base_environment.clone(),
        };
        let prepared = RelExpr::Scan(relation)
            .prepare(&context, &registry)
            .unwrap();

        let mut changed_schema = Schema::new(SchemaRevisionId::new(1));
        changed_schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![i64_eq],
                },
            })
            .unwrap();
        let changed_context = SemanticContext {
            schema: changed_schema,
            environment: base_environment,
        };
        assert_eq!(
            prepared.evaluate(&FiniteModel::default(), &changed_context, &registry),
            Err(RelQueryError::SemanticRevisionMismatch)
        );
    }

    #[test]
    fn prepared_semantic_query_can_rebind_across_same_contract_implementation_upgrade() {
        let relation = SemanticId::new(650);
        let text_eq = SemanticId::new(651);
        let mut registry = SemanticRegistry::default();
        let old = registry.install_equivalence_revision(EquivalenceModule::TextExact, 1);
        let new = registry.install_equivalence_revision(EquivalenceModule::TextExact, 2);
        let changed = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let mut schema = Schema::new(SchemaRevisionId::new(1));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::Text)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![text_eq],
                },
            })
            .unwrap();
        let make_context = |revision, digest| {
            let mut environment = SemanticEnvironment::new(SemanticEnvId::new(revision));
            environment.pin_module(text_eq, digest);
            SemanticContext {
                schema: schema.clone(),
                environment,
            }
        };
        let source = make_context(1, old);
        let target = make_context(2, new);
        let changed_law = make_context(3, changed);
        let prepared = RelExpr::FilterEqConst {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            value: Value::Text("x".into()),
            equivalence: text_eq,
        }
        .prepare(&source, &registry)
        .unwrap();

        let rebound = prepared
            .rebind_preserving_semantics(&target, &registry)
            .unwrap();
        assert_eq!(rebound.result_type(), prepared.result_type());
        assert_eq!(
            prepared.rebind_preserving_semantics(&changed_law, &registry),
            Err(RelQueryError::SemanticRevisionMismatch)
        );
    }
    #[test]
    fn exact_f64_group_sum_is_reproducible_and_semantically_typed() {
        let relation = SemanticId::new(800);
        let text_eq = SemanticId::new(801);
        let f64_eq = SemanticId::new(802);
        let mut registry = SemanticRegistry::default();
        let text_digest = registry.install_equivalence(EquivalenceModule::TextExact);
        let f64_digest = registry.install_equivalence(EquivalenceModule::F64Bitwise);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
        environment.pin_module(text_eq, text_digest);
        environment.pin_module(f64_eq, f64_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(1));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::Text),
                    TypeExpr::Scalar(ScalarType::F64),
                ],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![text_eq, f64_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let mut model = FiniteModel::default();
        model.relations.insert(
            relation,
            vec![
                vec![Value::Text("x".into()), Value::F64Bits(1e16_f64.to_bits())],
                vec![Value::Text("x".into()), Value::F64Bits(1.0_f64.to_bits())],
                vec![
                    Value::Text("x".into()),
                    Value::F64Bits((-1e16_f64).to_bits()),
                ],
                vec![Value::Text("y".into()), Value::F64Bits(2.0_f64.to_bits())],
            ],
        );
        let query = RelExpr::Group {
            input: Box::new(RelExpr::Scan(relation)),
            group_columns: vec![0],
            group_equivalences: vec![text_eq],
            aggregate: AggregateSpec::ExactF64Sum {
                value_column: 1,
                result_equivalence: f64_eq,
            },
        };
        let prepared = query.prepare(&context, &registry).unwrap();
        assert_eq!(
            prepared.result_type(),
            &RelType {
                columns: vec![
                    TypeExpr::Scalar(ScalarType::Text),
                    TypeExpr::Scalar(ScalarType::F64),
                ],
                semantics: RelationSemantics::Set {
                    column_equivalences: vec![text_eq, f64_eq],
                },
            }
        );
        assert_eq!(
            prepared.evaluate(&model, &context, &registry).unwrap(),
            RelationValue::Set {
                rows: vec![
                    vec![Value::Text("x".into()), Value::F64Bits(1.0_f64.to_bits())],
                    vec![Value::Text("y".into()), Value::F64Bits(2.0_f64.to_bits())],
                ],
                column_equivalences: vec![text_eq, f64_eq],
            }
        );
    }

    #[test]
    fn exact_f64_group_sum_rejects_non_finite_input_explicitly() {
        let relation = SemanticId::new(810);
        let text_eq = SemanticId::new(811);
        let f64_eq = SemanticId::new(812);
        let mut registry = SemanticRegistry::default();
        let text_digest = registry.install_equivalence(EquivalenceModule::TextExact);
        let f64_digest = registry.install_equivalence(EquivalenceModule::F64Bitwise);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
        environment.pin_module(text_eq, text_digest);
        environment.pin_module(f64_eq, f64_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(1));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::Text),
                    TypeExpr::Scalar(ScalarType::F64),
                ],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![text_eq, f64_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let mut model = FiniteModel::default();
        model.relations.insert(
            relation,
            vec![vec![
                Value::Text("x".into()),
                Value::F64Bits(f64::NAN.to_bits()),
            ]],
        );
        let query = RelExpr::Group {
            input: Box::new(RelExpr::Scan(relation)),
            group_columns: vec![0],
            group_equivalences: vec![text_eq],
            aggregate: AggregateSpec::ExactF64Sum {
                value_column: 1,
                result_equivalence: f64_eq,
            },
        };
        assert_eq!(
            query.evaluate(&model, &context, &registry),
            Err(RelQueryError::Aggregate(
                kernel_aggregate::AggregateError::NonFiniteInput
            ))
        );
    }
    #[test]
    fn filter_rejects_reference_literal_with_wrong_nominal_type_before_execution() {
        let relation = SemanticId::new(820);
        let person = SemanticId::new(821);
        let order = SemanticId::new(822);
        let entity_eq = SemanticId::new(823);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::LiveEntityIdExact(person));
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
        environment.pin_module(entity_eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(1));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::LiveEntityRef(person))],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![entity_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::FilterEqConst {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            value: Value::LiveEntityRef {
                entity_type: order,
                id: kernel_types::EntityId::new(1),
            },
            equivalence: entity_eq,
        };
        assert_eq!(
            query.prepare(&context, &registry),
            Err(RelQueryError::TypeMismatch)
        );
    }
    #[test]
    fn distinct_supports_schema_derived_structural_product_equality() {
        let relation = SemanticId::new(830);
        let product_eq = SemanticId::new(831);
        let text_eq = SemanticId::new(832);
        let i64_eq = SemanticId::new(833);
        let name = SemanticId::new(834);
        let age = SemanticId::new(835);
        let product_type = TypeExpr::Product(std::collections::BTreeMap::from([
            (name, TypeExpr::Scalar(ScalarType::Text)),
            (age, TypeExpr::Scalar(ScalarType::I64)),
        ]));
        let mut registry = SemanticRegistry::default();
        let text_digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let i64_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
        environment.pin_module(text_eq, text_digest);
        environment.pin_module(i64_eq, i64_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(1));
        schema
            .define_structural_equivalence(
                product_eq,
                kernel_schema::StructuralEquivalenceDef::Product {
                    fields: std::collections::BTreeMap::from([(name, text_eq), (age, i64_eq)]),
                },
            )
            .unwrap();
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![product_type],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![product_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let row = |label: &str| {
            vec![Value::Product(std::collections::BTreeMap::from([
                (name, Value::Text(label.into())),
                (age, Value::I64(30)),
            ]).into())]
        };
        let mut model = FiniteModel::default();
        model
            .relations
            .insert(relation, vec![row("ALICE"), row("alice")]);
        let query = RelExpr::Distinct {
            input: Box::new(RelExpr::Scan(relation)),
            column_equivalences: vec![product_eq],
        };
        let result = query.evaluate(&model, &context, &registry).unwrap();
        assert_eq!(result.rows().len(), 1);

        let state = MaterializedSetSupportState::build(
            &[row("ALICE"), row("alice")],
            RelType {
                columns: vec![TypeExpr::Product(std::collections::BTreeMap::from([
                    (name, TypeExpr::Scalar(ScalarType::Text)),
                    (age, TypeExpr::Scalar(ScalarType::I64)),
                ]))],
                semantics: RelationSemantics::Set {
                    column_equivalences: vec![product_eq],
                },
            },
            &context,
            &registry,
        )
        .unwrap();
        assert_eq!(state.test_support_class_count(), 1);
        assert_eq!(
            state.support_count(&row("aLiCe"), &context, &registry),
            Ok(2)
        );
    }
    #[test]
    fn filter_accepts_structural_option_literal_with_derived_equivalence() {
        let relation = SemanticId::new(900);
        let text_eq = SemanticId::new(901);
        let option_eq = SemanticId::new(902);
        let mut registry = SemanticRegistry::default();
        let text_digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
        environment.pin_module(text_eq, text_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(1));
        schema
            .define_structural_equivalence(
                option_eq,
                kernel_schema::StructuralEquivalenceDef::Option { inner: text_eq },
            )
            .unwrap();
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Option(Box::new(TypeExpr::Scalar(
                    ScalarType::Text,
                )))],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![option_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let mut model = FiniteModel::default();
        model.relations.insert(
            relation,
            vec![
                vec![Value::Option(Some(kernel_model::PayloadBox::new(Value::Text("ALPHA".into()))))],
                vec![Value::Option(Some(kernel_model::PayloadBox::new(Value::Text("beta".into()))))],
                vec![Value::Option(None)],
            ],
        );
        let query = RelExpr::FilterEqConst {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            value: Value::Option(Some(kernel_model::PayloadBox::new(Value::Text("alpha".into())))),
            equivalence: option_eq,
        };
        let result = query.evaluate(&model, &context, &registry).unwrap();
        assert_eq!(result.rows().len(), 1);
        assert_eq!(
            result.rows()[0][0],
            Value::Option(Some(kernel_model::PayloadBox::new(Value::Text("ALPHA".into()))))
        );
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn filter_accepts_guarded_recursive_literal_with_recursive_equivalence() {
        let relation = SemanticId::new(905);
        let root_eq = SemanticId::new(906);
        let sum_eq = SemanticId::new(907);
        let product_eq = SemanticId::new(908);
        let var_eq = SemanticId::new(909);
        let unit_eq = SemanticId::new(910);
        let text_eq = SemanticId::new(911);
        let nil_tag = SemanticId::new(912);
        let cons_tag = SemanticId::new(913);
        let head_field = SemanticId::new(914);
        let tail_field = SemanticId::new(915);

        let mut registry = SemanticRegistry::default();
        let unit_digest = registry.install_equivalence(EquivalenceModule::UnitExact);
        let text_digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(905));
        environment.pin_module(unit_eq, unit_digest);
        environment.pin_module(text_eq, text_digest);
        let x = kernel_schema::TypeVar(0);
        let recursive_type = TypeExpr::Mu {
            binder: x,
            body: Box::new(TypeExpr::Sum(std::collections::BTreeMap::from([
                (nil_tag, TypeExpr::Scalar(ScalarType::Unit)),
                (
                    cons_tag,
                    TypeExpr::Product(std::collections::BTreeMap::from([
                        (head_field, TypeExpr::Scalar(ScalarType::Text)),
                        (tail_field, TypeExpr::Var(x)),
                    ])),
                ),
            ]))),
        };
        let mut schema = Schema::new(SchemaRevisionId::new(905));
        schema
            .define_structural_equivalence(
                root_eq,
                kernel_schema::StructuralEquivalenceDef::Mu { body: sum_eq },
            )
            .unwrap();
        schema
            .define_structural_equivalence(
                sum_eq,
                kernel_schema::StructuralEquivalenceDef::Sum {
                    variants: std::collections::BTreeMap::from([
                        (nil_tag, unit_eq),
                        (cons_tag, product_eq),
                    ]),
                },
            )
            .unwrap();
        schema
            .define_structural_equivalence(
                product_eq,
                kernel_schema::StructuralEquivalenceDef::Product {
                    fields: std::collections::BTreeMap::from([
                        (head_field, text_eq),
                        (tail_field, var_eq),
                    ]),
                },
            )
            .unwrap();
        schema
            .define_structural_equivalence(
                var_eq,
                kernel_schema::StructuralEquivalenceDef::Var { binder: root_eq },
            )
            .unwrap();
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![recursive_type],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![root_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        registry.validate_context(&context).unwrap();

        let nil = || Value::Variant {
            tag: nil_tag,
            value: kernel_model::PayloadBox::new(Value::Unit),
        };
        let cons = |head: &str, tail: Value| Value::Variant {
            tag: cons_tag,
            value: kernel_model::PayloadBox::new(Value::Product(std::collections::BTreeMap::from([
                (head_field, Value::Text(head.into())),
                (tail_field, tail),
            ]).into())),
        };
        let stored = cons("ALPHA", cons("Beta", nil()));
        let literal = cons("alpha", cons("beta", nil()));
        let other = cons("gamma", nil());
        let mut model = FiniteModel::default();
        model
            .relations
            .insert(relation, vec![vec![stored.clone()], vec![other]]);
        let query = RelExpr::FilterEqConst {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            value: literal,
            equivalence: root_eq,
        };
        let result = query.evaluate(&model, &context, &registry).unwrap();
        assert_eq!(result.rows(), &[vec![stored]]);
    }

    #[test]
    fn exact_query_typecheck_rejects_ambiguous_untyped_constant_but_accepts_annotated_one() {
        let option_type = TypeExpr::Option(Box::new(TypeExpr::Scalar(ScalarType::Text)));
        let untyped = ExactQuery::new(Expr::Const(Value::Option(None)));
        assert_eq!(
            untyped.typecheck(&TypeExpr::Scalar(ScalarType::Unit)),
            Err(QueryTypeError::AmbiguousConstantType)
        );
        let typed = ExactQuery::new(Expr::TypedConst {
            value: Value::Option(None),
            ty: option_type.clone(),
        });
        assert_eq!(
            typed.typecheck(&TypeExpr::Scalar(ScalarType::Unit)),
            Ok(option_type)
        );
    }
    #[test]
    fn generic_group_count_uses_monoid_identity_for_empty_global_group() {
        let relation = SemanticId::new(910);
        let i64_eq = SemanticId::new(911);
        let text_eq = SemanticId::new(912);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let text_digest = registry.install_equivalence(EquivalenceModule::TextExact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
        environment.pin_module(i64_eq, digest);
        environment.pin_module(text_eq, text_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(1));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::Text)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![text_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::Group {
            input: Box::new(RelExpr::Scan(relation)),
            group_columns: vec![],
            group_equivalences: vec![],
            aggregate: AggregateSpec::Count {
                result_equivalence: i64_eq,
            },
        };
        assert_eq!(
            query
                .evaluate(&FiniteModel::default(), &context, &registry)
                .unwrap(),
            RelationValue::Set {
                rows: vec![vec![Value::I64(0)]],
                column_equivalences: vec![i64_eq],
            }
        );
    }

    #[test]
    fn generic_group_count_respects_semantic_group_equality() {
        let relation = SemanticId::new(920);
        let text_eq = SemanticId::new(921);
        let count_eq = SemanticId::new(922);
        let mut registry = SemanticRegistry::default();
        let text_digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let count_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
        environment.pin_module(text_eq, text_digest);
        environment.pin_module(count_eq, count_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(1));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::Text)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![text_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let mut model = FiniteModel::default();
        model.relations.insert(
            relation,
            vec![
                vec![Value::Text("A".into())],
                vec![Value::Text("a".into())],
                vec![Value::Text("B".into())],
            ],
        );
        let query = RelExpr::Group {
            input: Box::new(RelExpr::Scan(relation)),
            group_columns: vec![0],
            group_equivalences: vec![text_eq],
            aggregate: AggregateSpec::Count {
                result_equivalence: count_eq,
            },
        };
        assert_eq!(
            query.evaluate(&model, &context, &registry).unwrap(),
            RelationValue::Set {
                rows: vec![
                    vec![Value::Text("A".into()), Value::I64(2)],
                    vec![Value::Text("B".into()), Value::I64(1)],
                ],
                column_equivalences: vec![text_eq, count_eq],
            }
        );
    }

    #[test]
    fn materialized_i64_top_k_matches_recompute_across_threshold_and_tie_changes() {
        let relation = SemanticId::new(9600);
        let i64_eq = SemanticId::new(9601);
        let i64_order = SemanticId::new(9602);
        let mut registry = kernel_semantics::SemanticRegistry::default();
        let eq_digest = registry.install_equivalence(kernel_semantics::EquivalenceModule::I64Exact);
        let order_digest =
            registry.install_ordering(kernel_semantics::OrderingModule::I64Ascending);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(9600));
        environment.pin_module(i64_eq, eq_digest);
        environment.pin_module(i64_order, order_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(9600));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![i64_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let model_for = |values: &[i64]| {
            let mut model = FiniteModel::default();
            model.relations.insert(
                relation,
                values
                    .iter()
                    .map(|value| vec![Value::I64(*value)])
                    .collect(),
            );
            model
        };
        let states = [
            vec![1, 2, 2, 3, 4],
            vec![0, 2, 2, 3, 4],
            vec![0, 1, 2, 3, 4],
            vec![3, 3, 3, 4],
            vec![5, 5, 1, 1, 1],
            vec![],
            vec![7, 7, 7, 6],
        ];
        for direction in [OrderDirection::Ascending, OrderDirection::Descending] {
            let query = RelExpr::TopKWithTies {
                input: Box::new(RelExpr::Scan(relation)),
                column: 0,
                ordering: i64_order,
                direction,
                k: 2,
            };
            let mut old = model_for(&states[0]);
            let mut state = MaterializedTopKDeltaState::build(&query, &old, &context, &registry)
                .unwrap()
                .expect("top-k state is supported");
            assert!(state.test_storage_is_counted());
            for values in &states[1..] {
                let next = model_for(values);
                let change = Change::Replace(next.clone());
                let oracle =
                    rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
                let maintained = state
                    .apply_model_change(&old, &change, &context, &registry)
                    .unwrap();
                assert!(
                    relation_deltas_semantically_equivalent(
                        &maintained,
                        &oracle,
                        &context,
                        &registry,
                    )
                    .unwrap(),
                    "direction={direction:?} values={values:?}: maintained={maintained:?} oracle={oracle:?}"
                );
                assert_eq!(state.row_count(), values.len());
                old = next;
            }
        }
    }

    #[test]
    fn materialized_top_k_cached_boundary_matches_recompute_over_hostile_transitions() {
        let relation = SemanticId::new(9605);
        let i64_eq = SemanticId::new(9606);
        let i64_order = SemanticId::new(9607);
        let mut registry = kernel_semantics::SemanticRegistry::default();
        let eq_digest = registry.install_equivalence(kernel_semantics::EquivalenceModule::I64Exact);
        let order_digest =
            registry.install_ordering(kernel_semantics::OrderingModule::I64Ascending);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(9605));
        environment.pin_module(i64_eq, eq_digest);
        environment.pin_module(i64_order, order_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(9605));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![i64_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
        let mut make_model = || {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let len = usize::try_from(seed % 19).unwrap();
            let mut rows = Vec::with_capacity(len);
            for _ in 0..len {
                seed = seed
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                let value = i64::try_from((seed >> 32) % 9).unwrap() - 4;
                rows.push(vec![Value::I64(value)]);
            }
            let mut model = FiniteModel::default();
            model.relations.insert(relation, rows);
            model
        };

        for direction in [OrderDirection::Ascending, OrderDirection::Descending] {
            let query = RelExpr::TopKWithTies {
                input: Box::new(RelExpr::Scan(relation)),
                column: 0,
                ordering: i64_order,
                direction,
                k: 5,
            };
            let mut old = make_model();
            let mut state = MaterializedTopKDeltaState::build(&query, &old, &context, &registry)
                .unwrap()
                .unwrap();
            state.test_assert_internal_consistency();
            for _ in 0..160 {
                let next = make_model();
                let change = Change::Replace(next.clone());
                let oracle_delta =
                    rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
                let maintained = state
                    .apply_model_change(&old, &change, &context, &registry)
                    .unwrap();
                assert!(
                    relation_deltas_semantically_equivalent(
                        &maintained,
                        &oracle_delta,
                        &context,
                        &registry,
                    )
                    .unwrap(),
                    "direction={direction:?} old={old:?} next={next:?}"
                );
                let maintained_output = state.output_value().unwrap();
                let oracle_output = query.evaluate(&next, &context, &registry).unwrap();
                assert!(
                    relation_values_semantically_equivalent(
                        &maintained_output,
                        &oracle_output,
                        state.result_type(),
                        &context,
                        &registry,
                    )
                    .unwrap(),
                    "direction={direction:?} next={next:?}"
                );
                state.test_assert_internal_consistency();
                old = next;
            }
        }
    }

    #[test]
    fn materialized_top_k_generic_text_ordering_preserves_semantic_ties() {
        let relation = SemanticId::new(9610);
        let text_eq = SemanticId::new(9611);
        let text_order = SemanticId::new(9612);
        let mut registry = kernel_semantics::SemanticRegistry::default();
        let eq_digest = registry
            .install_equivalence(kernel_semantics::EquivalenceModule::TextAsciiCaseInsensitive);
        let order_digest =
            registry.install_ordering(kernel_semantics::OrderingModule::TextAsciiCaseInsensitive);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(9610));
        environment.pin_module(text_eq, eq_digest);
        environment.pin_module(text_order, order_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(9610));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::Text)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![text_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::TopKWithTies {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            ordering: text_order,
            direction: OrderDirection::Ascending,
            k: 1,
        };
        let model_for = |values: &[&str]| {
            let mut model = FiniteModel::default();
            model.relations.insert(
                relation,
                values
                    .iter()
                    .map(|value| vec![Value::Text((*value).into())])
                    .collect(),
            );
            model
        };
        let states = [
            vec!["A", "a", "B"],
            vec!["a", "B", "c"],
            vec!["Z", "z", "a"],
        ];
        let mut old = model_for(&states[0]);
        let mut state = MaterializedTopKDeltaState::build(&query, &old, &context, &registry)
            .unwrap()
            .unwrap();
        assert!(state.test_storage_is_counted());
        for values in &states[1..] {
            let next = model_for(values);
            let change = Change::Replace(next.clone());
            let oracle =
                rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
            let maintained = state
                .apply_model_change(&old, &change, &context, &registry)
                .unwrap();
            assert!(
                relation_deltas_semantically_equivalent(&maintained, &oracle, &context, &registry)
                    .unwrap()
            );
            old = next;
        }
    }

    #[test]
    fn materialized_top_k_semantic_duplicate_order_bucket_resolves_stable_row_id() {
        let relation = SemanticId::new(9_645);
        let order_eq = SemanticId::new(9_646);
        let payload_eq = SemanticId::new(9_647);
        let text_order = SemanticId::new(9_648);
        let mut registry = SemanticRegistry::default();
        let order_eq_digest =
            registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let payload_eq_digest = registry.install_equivalence(EquivalenceModule::TextExact);
        let order_digest = registry.install_ordering(OrderingModule::TextAsciiCaseInsensitive);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(9_645));
        environment.pin_module(order_eq, order_eq_digest);
        environment.pin_module(payload_eq, payload_eq_digest);
        environment.pin_module(text_order, order_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(9_645));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::Text),
                    TypeExpr::Scalar(ScalarType::Text),
                ],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![order_eq, payload_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::TopKWithTies {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            ordering: text_order,
            direction: OrderDirection::Ascending,
            k: 1,
        };
        let rows = (0..2_048)
            .map(|index| {
                vec![
                    Value::Text("same".into()),
                    Value::Text(format!("payload-{index}").into()),
                ]
            })
            .collect::<Vec<_>>();
        let mut model = FiniteModel::default();
        model.relations.insert(relation, rows.clone());
        let mut state = MaterializedTopKDeltaState::build(&query, &model, &context, &registry)
            .unwrap()
            .unwrap();
        let snapshot = state.clone();
        assert!(state.test_shares_storage_with(&snapshot));
        let (total_rows, _, first_bucket_len) = state.test_stats();
        assert_eq!(total_rows, kernel_exact::ExactNatural::from_u64(2_048));
        assert_eq!(first_bucket_len, 2_048);

        let delta = RelationDelta {
            inserted: vec![],
            removed: vec![rows[2_047].clone()],
            result_type: RelExpr::Scan(relation)
                .typecheck(&context, &registry)
                .unwrap(),
        };
        let planned = state
            .plan_delta_view(&delta.as_delta_view(), &context, &registry)
            .unwrap();
        let (planned_total, _, planned_first_bucket_len) = planned.patch.test_stats();
        assert_eq!(planned_total, kernel_exact::ExactNatural::from_u64(2_047));
        assert_eq!(planned_first_bucket_len, 2_047);

        state
            .apply_input_delta(&delta, &context, &registry)
            .unwrap();
        assert!(!state.test_shares_storage_with(&snapshot));
        let (snapshot_total, _, _) = snapshot.test_stats();
        let (after_total, _, _) = state.test_stats();
        assert_eq!(snapshot_total, kernel_exact::ExactNatural::from_u64(2_048));
        assert_eq!(after_total, kernel_exact::ExactNatural::from_u64(2_047));
    }

    #[test]
    fn top_k_exact_ordered_measure_keeps_weight_beyond_i64_compact() {
        let relation = SemanticId::new(97_210);
        let i64_eq = SemanticId::new(97_211);
        let i64_order = SemanticId::new(97_212);
        let mut registry = SemanticRegistry::default();
        let eq_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let order_digest = registry.install_ordering(OrderingModule::I64Ascending);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(97_210));
        environment.pin_module(i64_eq, eq_digest);
        environment.pin_module(i64_order, order_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(97_210));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![i64_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::TopKWithTies {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            ordering: i64_order,
            direction: OrderDirection::Ascending,
            k: 1,
        };
        let mut model = FiniteModel::default();
        model.relations.insert(relation, Vec::new());
        let state = MaterializedTopKDeltaState::build(&query, &model, &context, &registry)
            .unwrap()
            .unwrap();
        let magnitude = kernel_exact::ExactNatural::from_u128(u128::from(i64::MAX as u64) + 7);
        let row = vec![Value::I64(1)];
        let mut delta = ExactDelta::<Row>::default();
        delta.push_exact(
            kernel_exact::ExactInteger::from_parts(false, magnitude.clone()),
            row.clone(),
        );
        let planned = state
            .plan_exact_delta_view(&delta, &context, &registry)
            .unwrap();
        assert_eq!(planned.effect.support_len(), 1);
        planned.effect.visit_exact(|weight, actual| {
            assert_eq!(actual, &row);
            assert_eq!(weight.magnitude(), &magnitude);
            assert!(!weight.is_negative());
        });
        let (next_total, next_buckets, next_first_bucket_len) = planned.patch.test_stats();
        assert_eq!(next_total, magnitude);
        assert_eq!(next_buckets, 1);
        assert_eq!(next_first_bucket_len, 1);
    }

    #[test]
    fn materialized_top_k_i64_rows_uses_universal_plan_commit_and_is_atomic() {
        let relation = SemanticId::new(9615);
        let i64_eq = SemanticId::new(9616);
        let text_eq = SemanticId::new(9617);
        let i64_order = SemanticId::new(9618);
        let mut registry = SemanticRegistry::default();
        let i64_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let text_digest = registry.install_equivalence(EquivalenceModule::TextExact);
        let order_digest = registry.install_ordering(OrderingModule::I64Ascending);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(9615));
        environment.pin_module(i64_eq, i64_digest);
        environment.pin_module(text_eq, text_digest);
        environment.pin_module(i64_order, order_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(9615));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::I64),
                    TypeExpr::Scalar(ScalarType::Text),
                ],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![i64_eq, text_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::TopKWithTies {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            ordering: i64_order,
            direction: OrderDirection::Ascending,
            k: 2,
        };
        let row = |key, text: &str| vec![Value::I64(key), Value::Text(text.into())];
        let mut old = FiniteModel::default();
        old.relations.insert(
            relation,
            vec![row(1, "a"), row(2, "b"), row(2, "c"), row(4, "d")],
        );
        let mut state = MaterializedTopKDeltaState::build(&query, &old, &context, &registry)
            .unwrap()
            .unwrap();
        assert!(state.test_storage_is_counted());

        let mut next = FiniteModel::default();
        next.relations.insert(
            relation,
            vec![row(0, "z"), row(2, "c"), row(3, "x"), row(4, "d")],
        );
        let change = Change::Replace(next.clone());
        let oracle = rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
        let maintained = state
            .apply_model_change(&old, &change, &context, &registry)
            .unwrap();
        assert!(
            relation_deltas_semantically_equivalent(&maintained, &oracle, &context, &registry,)
                .unwrap()
        );
        old = next;

        let before = state.clone();
        let malformed = RelationDelta {
            inserted: vec![],
            removed: vec![row(99, "missing")],
            result_type: RelExpr::Scan(relation)
                .typecheck(&context, &registry)
                .unwrap(),
        };
        assert_eq!(
            state.apply_input_delta(&malformed, &context, &registry),
            Err(RelQueryError::InconsistentIncrementalDelta)
        );
        assert_eq!(state, before);
        assert_eq!(state.row_count(), old.relations[&relation].len());
    }

    #[test]
    fn materialized_top_k_i64_duplicate_bucket_resolves_stable_row_id() {
        let relation = SemanticId::new(9_635);
        let i64_eq = SemanticId::new(9_636);
        let text_eq = SemanticId::new(9_637);
        let i64_order = SemanticId::new(9_638);
        let mut registry = SemanticRegistry::default();
        let i64_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let text_digest = registry.install_equivalence(EquivalenceModule::TextExact);
        let order_digest = registry.install_ordering(OrderingModule::I64Ascending);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(9_635));
        environment.pin_module(i64_eq, i64_digest);
        environment.pin_module(text_eq, text_digest);
        environment.pin_module(i64_order, order_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(9_635));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::I64),
                    TypeExpr::Scalar(ScalarType::Text),
                ],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![i64_eq, text_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::TopKWithTies {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            ordering: i64_order,
            direction: OrderDirection::Ascending,
            k: 1,
        };
        let rows = (0..2_048)
            .map(|index| vec![Value::I64(7), Value::Text(format!("row-{index}").into())])
            .collect::<Vec<_>>();
        let mut model = FiniteModel::default();
        model.relations.insert(relation, rows.clone());
        let state = MaterializedTopKDeltaState::build(&query, &model, &context, &registry)
            .unwrap()
            .unwrap();
        let (total_rows, _, first_bucket_len) = state.test_stats();
        assert_eq!(total_rows, kernel_exact::ExactNatural::from_u64(2_048));
        assert_eq!(first_bucket_len, 2_048);

        let delta = RelationDelta {
            inserted: vec![],
            removed: vec![rows[2_047].clone()],
            result_type: RelExpr::Scan(relation)
                .typecheck(&context, &registry)
                .unwrap(),
        };
        let planned = state
            .plan_delta_view(&delta.as_delta_view(), &context, &registry)
            .unwrap();
        let (planned_total, _, planned_first_bucket_len) = planned.patch.test_stats();
        assert_eq!(planned_total, kernel_exact::ExactNatural::from_u64(2_047));
        assert_eq!(planned_first_bucket_len, 2_047);
        let mut next = state.clone();
        next.commit_topk_patch(planned.patch);
        let (_, _, before_first_bucket_len) = state.test_stats();
        let (_, _, after_first_bucket_len) = next.test_stats();
        assert_eq!(before_first_bucket_len, 2_048);
        assert_eq!(after_first_bucket_len, 2_047);
        assert!(!state.test_shares_storage_with(&next));
    }

    #[test]
    fn materialized_top_k_semantic_ordered_plan_failure_is_atomic() {
        let relation = SemanticId::new(9619);
        let text_eq = SemanticId::new(9623);
        let text_order = SemanticId::new(9624);
        let mut registry = SemanticRegistry::default();
        let eq_digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let order_digest = registry.install_ordering(OrderingModule::TextAsciiCaseInsensitive);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(9619));
        environment.pin_module(text_eq, eq_digest);
        environment.pin_module(text_order, order_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(9619));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::Text)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![text_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::TopKWithTies {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            ordering: text_order,
            direction: OrderDirection::Ascending,
            k: 1,
        };
        let mut model = FiniteModel::default();
        model.relations.insert(
            relation,
            vec![vec![Value::Text("A".into())], vec![Value::Text("b".into())]],
        );
        let mut state = MaterializedTopKDeltaState::build(&query, &model, &context, &registry)
            .unwrap()
            .unwrap();
        assert!(state.test_storage_is_counted());
        let before = state.clone();
        let malformed = RelationDelta {
            inserted: vec![vec![Value::Text("c".into())]],
            removed: vec![vec![Value::Text("missing".into())]],
            result_type: RelExpr::Scan(relation)
                .typecheck(&context, &registry)
                .unwrap(),
        };
        assert_eq!(
            state.apply_input_delta(&malformed, &context, &registry),
            Err(RelQueryError::InconsistentIncrementalDelta)
        );
        assert_eq!(state, before);
    }

    #[test]
    fn materialized_top_k_rejects_missing_removal_atomically() {
        let relation = SemanticId::new(9620);
        let i64_eq = SemanticId::new(9621);
        let i64_order = SemanticId::new(9622);
        let mut registry = kernel_semantics::SemanticRegistry::default();
        let eq_digest = registry.install_equivalence(kernel_semantics::EquivalenceModule::I64Exact);
        let order_digest =
            registry.install_ordering(kernel_semantics::OrderingModule::I64Ascending);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(9620));
        environment.pin_module(i64_eq, eq_digest);
        environment.pin_module(i64_order, order_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(9620));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![i64_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::TopKWithTies {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            ordering: i64_order,
            direction: OrderDirection::Ascending,
            k: 1,
        };
        let mut model = FiniteModel::default();
        model.relations.insert(relation, vec![vec![Value::I64(1)]]);
        let mut state = MaterializedTopKDeltaState::build(&query, &model, &context, &registry)
            .unwrap()
            .unwrap();
        let before = state.clone();
        let delta = RelationDelta {
            inserted: Vec::new(),
            removed: vec![vec![Value::I64(2)]],
            result_type: RelExpr::Scan(relation)
                .typecheck(&context, &registry)
                .unwrap(),
        };
        assert_eq!(
            state.apply_input_delta(&delta, &context, &registry),
            Err(RelQueryError::InconsistentIncrementalDelta)
        );
        assert_eq!(state, before);
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn materialized_join_i64_two_sided_delta_matches_recompute_and_is_atomic() {
        let left = SemanticId::new(9700);
        let right = SemanticId::new(9701);
        let i64_eq = SemanticId::new(9702);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(9700));
        environment.pin_module(i64_eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(9700));
        for relation in [left, right] {
            schema
                .define_relation(RelationDef {
                    id: relation,
                    columns: vec![
                        TypeExpr::Scalar(ScalarType::I64),
                        TypeExpr::Scalar(ScalarType::I64),
                    ],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![i64_eq, i64_eq],
                    },
                })
                .unwrap();
        }
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(right)),
            left_column: 0,
            right_column: 0,
            equivalence: i64_eq,
        };
        let mut old = FiniteModel::default();
        old.relations.insert(
            left,
            vec![
                vec![Value::I64(1), Value::I64(10)],
                vec![Value::I64(2), Value::I64(20)],
            ],
        );
        old.relations.insert(
            right,
            vec![
                vec![Value::I64(1), Value::I64(100)],
                vec![Value::I64(2), Value::I64(200)],
            ],
        );
        let mut state = MaterializedJoinDeltaState::build(&query, &old, &context, &registry)
            .unwrap()
            .unwrap();
        let left_type = RelExpr::Scan(left).typecheck(&context, &registry).unwrap();
        let right_type = RelExpr::Scan(right).typecheck(&context, &registry).unwrap();
        let left_delta = RelationDelta {
            inserted: vec![vec![Value::I64(1), Value::I64(11)]],
            removed: vec![vec![Value::I64(2), Value::I64(20)]],
            result_type: left_type.clone(),
        };
        let right_delta = RelationDelta {
            inserted: vec![vec![Value::I64(1), Value::I64(101)]],
            removed: Vec::new(),
            result_type: right_type.clone(),
        };
        let mut next = old.clone();
        next.relations.insert(
            left,
            vec![
                vec![Value::I64(1), Value::I64(10)],
                vec![Value::I64(1), Value::I64(11)],
            ],
        );
        next.relations.insert(
            right,
            vec![
                vec![Value::I64(1), Value::I64(100)],
                vec![Value::I64(2), Value::I64(200)],
                vec![Value::I64(1), Value::I64(101)],
            ],
        );
        let oracle =
            rel_delta_by_recompute(&query, &old, &Change::Replace(next), &context, &registry)
                .unwrap();
        let maintained = state
            .apply_input_deltas(&left_delta, &right_delta, &context, &registry)
            .unwrap();
        assert!(
            relation_deltas_semantically_equivalent(&maintained, &oracle, &context, &registry,)
                .unwrap()
        );

        let before = state.clone();
        let missing = RelationDelta {
            inserted: Vec::new(),
            removed: vec![vec![Value::I64(9), Value::I64(9)]],
            result_type: left_type,
        };
        let empty_right = RelationDelta {
            inserted: Vec::new(),
            removed: Vec::new(),
            result_type: right_type,
        };
        assert_eq!(
            state.apply_input_deltas(&missing, &empty_right, &context, &registry),
            Err(RelQueryError::InconsistentIncrementalDelta)
        );
        assert_eq!(state, before);
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn materialized_join_i64_delta_view_preserves_weighted_bilinear_cross_term() {
        let left = SemanticId::new(97_100);
        let right = SemanticId::new(97_101);
        let i64_eq = SemanticId::new(97_102);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(97_100));
        environment.pin_module(i64_eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(97_100));
        for relation in [left, right] {
            schema
                .define_relation(RelationDef {
                    id: relation,
                    columns: vec![
                        TypeExpr::Scalar(ScalarType::I64),
                        TypeExpr::Scalar(ScalarType::I64),
                    ],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![i64_eq, i64_eq],
                    },
                })
                .unwrap();
        }
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(right)),
            left_column: 0,
            right_column: 0,
            equivalence: i64_eq,
        };
        let mut old = FiniteModel::default();
        old.relations
            .insert(left, vec![vec![Value::I64(1), Value::I64(10)]]);
        old.relations
            .insert(right, vec![vec![Value::I64(1), Value::I64(100)]]);
        let mut state = MaterializedJoinDeltaState::build(&query, &old, &context, &registry)
            .unwrap()
            .unwrap();
        let before_state = state.clone();

        let mut left_delta = AdaptiveDelta::<Row, 2>::default();
        left_delta.push_weighted(2, vec![Value::I64(1), Value::I64(11)]);
        let mut right_delta = AdaptiveDelta::<Row, 2>::default();
        right_delta.push_weighted(1, vec![Value::I64(1), Value::I64(101)]);

        let planned = state
            .plan_delta_views(&left_delta, &right_delta, &context, &registry)
            .unwrap();
        assert_eq!(state, before_state);
        let maintained =
            materialize_delta_view(&planned.effect, state.result_type().clone()).unwrap();

        let mut next = old.clone();
        next.relations
            .get_mut(&left)
            .unwrap()
            .extend(std::iter::repeat_n(vec![Value::I64(1), Value::I64(11)], 2));
        next.relations
            .get_mut(&right)
            .unwrap()
            .push(vec![Value::I64(1), Value::I64(101)]);
        let oracle = rel_delta_by_recompute(
            &query,
            &old,
            &Change::Replace(next.clone()),
            &context,
            &registry,
        )
        .unwrap();
        assert!(
            relation_deltas_semantically_equivalent(&maintained, &oracle, &context, &registry)
                .unwrap()
        );

        state.commit_join_patch(planned.patch);
        let maintained_output = state.output_value(&context, &registry).unwrap();
        let oracle_output = query.evaluate(&next, &context, &registry).unwrap();
        assert!(
            relation_values_semantically_equivalent(
                &maintained_output,
                &oracle_output,
                state.result_type(),
                &context,
                &registry,
            )
            .unwrap()
        );

        let before_invalid = state.clone();
        let mut valid_left = AdaptiveDelta::<Row, 2>::default();
        valid_left.push_weighted(1, vec![Value::I64(1), Value::I64(12)]);
        let mut invalid_right = AdaptiveDelta::<Row, 2>::default();
        invalid_right.push_weighted(-1, vec![Value::I64(9), Value::I64(999)]);
        assert!(matches!(
            state.plan_delta_views(&valid_left, &invalid_right, &context, &registry),
            Err(RelQueryError::InconsistentIncrementalDelta)
        ));
        assert_eq!(state, before_invalid);
    }

    #[test]
    fn counted_join_exact_effect_does_not_expand_large_bilinear_coefficient() {
        let left = SemanticId::new(97_140);
        let right = SemanticId::new(97_141);
        let i64_eq = SemanticId::new(97_142);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(97_140));
        environment.pin_module(i64_eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(97_140));
        for relation in [left, right] {
            schema
                .define_relation(RelationDef {
                    id: relation,
                    columns: vec![
                        TypeExpr::Scalar(ScalarType::I64),
                        TypeExpr::Scalar(ScalarType::I64),
                    ],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![i64_eq, i64_eq],
                    },
                })
                .unwrap();
        }
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(right)),
            left_column: 0,
            right_column: 0,
            equivalence: i64_eq,
        };
        let mut model = FiniteModel::default();
        model.relations.insert(left, Vec::new());
        model.relations.insert(
            right,
            vec![
                vec![Value::I64(1), Value::I64(100)],
                vec![Value::I64(1), Value::I64(100)],
            ],
        );
        let state = MaterializedJoinDeltaState::build(&query, &model, &context, &registry)
            .unwrap()
            .unwrap();
        assert_eq!(state.test_first_right_multiplicity_u64(), Some(2));

        let mut left_delta = AdaptiveDelta::<Row, 1>::default();
        left_delta.push_weighted(i64::MAX, vec![Value::I64(1), Value::I64(7)]);
        let right_delta = AdaptiveDelta::<Row, 1>::default();
        let planned = state
            .plan_exact_delta_views(&left_delta, &right_delta, &context, &registry)
            .unwrap();
        assert_eq!(planned.effect.support_len(), 1);
        planned.effect.visit_exact(|weight, row| {
            assert_eq!(
                row,
                &vec![Value::I64(1), Value::I64(7), Value::I64(1), Value::I64(100)]
            );
            assert_eq!(
                weight.magnitude().to_decimal_string(),
                "18446744073709551614"
            );
            assert!(!weight.is_negative());
            assert!(weight.magnitude() > &kernel_exact::ExactNatural::from_u64(i64::MAX as u64));
        });
        assert!(matches!(
            state.plan_delta_views(&left_delta, &right_delta, &context, &registry),
            Err(RelQueryError::DerivedIdentityExhausted)
        ));
    }

    #[test]
    fn materialized_join_i64_duplicate_bucket_uses_stable_row_class_ids() {
        let left = SemanticId::new(97_150);
        let right = SemanticId::new(97_151);
        let i64_eq = SemanticId::new(97_152);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(97_150));
        environment.pin_module(i64_eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(97_150));
        for relation in [left, right] {
            schema
                .define_relation(RelationDef {
                    id: relation,
                    columns: vec![
                        TypeExpr::Scalar(ScalarType::I64),
                        TypeExpr::Scalar(ScalarType::I64),
                    ],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![i64_eq, i64_eq],
                    },
                })
                .unwrap();
        }
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(right)),
            left_column: 0,
            right_column: 0,
            equivalence: i64_eq,
        };
        let left_rows = (0..2_048)
            .map(|payload| vec![Value::I64(1), Value::I64(payload)])
            .collect::<Vec<_>>();
        let mut model = FiniteModel::default();
        model.relations.insert(left, left_rows);
        model
            .relations
            .insert(right, vec![vec![Value::I64(1), Value::I64(10_000)]]);

        let state = MaterializedJoinDeltaState::build(&query, &model, &context, &registry)
            .unwrap()
            .unwrap();
        assert_eq!(state.test_left_bucket_stats(), (1, 2_048));

        let left_type = RelExpr::Scan(left).typecheck(&context, &registry).unwrap();
        let delta = RelationDelta {
            inserted: Vec::new(),
            removed: vec![vec![Value::I64(1), Value::I64(2_047)]],
            result_type: left_type.clone(),
        };
        let (delta_len, first_negative, next_first_bucket_len) = state
            .test_plan_left_mutation_stats(&delta, 0, i64_eq, &left_type, &context, &registry)
            .unwrap();
        assert_eq!(delta_len, 1);
        assert!(first_negative);
        assert_eq!(next_first_bucket_len, 2_047);
    }

    #[test]
    fn materialized_join_generic_preserves_ascii_ci_semantics() {
        let (context, registry, text_eq, left, right) = setup();
        let query = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(right)),
            left_column: 0,
            right_column: 0,
            equivalence: text_eq,
        };
        let mut old = FiniteModel::default();
        old.relations
            .insert(left, vec![vec![Value::Text("A".into()), Value::I64(1)]]);
        old.relations
            .insert(right, vec![vec![Value::Text("a".into()), Value::I64(10)]]);
        let mut state = MaterializedJoinDeltaState::build(&query, &old, &context, &registry)
            .unwrap()
            .unwrap();
        let snapshot = state.clone();
        assert_eq!(snapshot.test_shares_storage_with(&state), (true, true));
        let left_type = RelExpr::Scan(left).typecheck(&context, &registry).unwrap();
        let right_type = RelExpr::Scan(right).typecheck(&context, &registry).unwrap();
        let left_delta = RelationDelta {
            inserted: vec![vec![Value::Text("ALPHA".into()), Value::I64(2)]],
            removed: Vec::new(),
            result_type: left_type.clone(),
        };
        let right_delta = RelationDelta {
            inserted: vec![vec![Value::Text("alpha".into()), Value::I64(20)]],
            removed: Vec::new(),
            result_type: right_type.clone(),
        };
        let mut next = old.clone();
        next.relations
            .get_mut(&left)
            .unwrap()
            .push(vec![Value::Text("ALPHA".into()), Value::I64(2)]);
        next.relations
            .get_mut(&right)
            .unwrap()
            .push(vec![Value::Text("alpha".into()), Value::I64(20)]);
        let oracle = rel_delta_by_recompute(
            &query,
            &old,
            &Change::Replace(next.clone()),
            &context,
            &registry,
        )
        .unwrap();
        let maintained = state
            .apply_input_deltas(&left_delta, &right_delta, &context, &registry)
            .unwrap();
        assert_eq!(snapshot.test_shares_storage_with(&state), (false, false));
        assert!(
            relation_deltas_semantically_equivalent(&maintained, &oracle, &context, &registry,)
                .unwrap()
        );

        old = next;
        let left_delta = RelationDelta {
            inserted: Vec::new(),
            removed: vec![vec![Value::Text("alpha".into()), Value::I64(2)]],
            result_type: left_type,
        };
        let right_delta = RelationDelta {
            inserted: Vec::new(),
            removed: vec![vec![Value::Text("A".into()), Value::I64(10)]],
            result_type: right_type,
        };
        let mut next = old.clone();
        next.relations.get_mut(&left).unwrap().remove(1);
        next.relations.get_mut(&right).unwrap().remove(0);
        let oracle =
            rel_delta_by_recompute(&query, &old, &Change::Replace(next), &context, &registry)
                .unwrap();
        let maintained = state
            .apply_input_deltas(&left_delta, &right_delta, &context, &registry)
            .unwrap();
        assert!(
            relation_deltas_semantically_equivalent(&maintained, &oracle, &context, &registry,)
                .unwrap()
        );
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn owned_join_group_top_k_tree_matches_recompute_across_leaf_deltas() {
        let left = SemanticId::new(9720);
        let right = SemanticId::new(9721);
        let i64_eq = SemanticId::new(9722);
        let i64_order = SemanticId::new(9723);
        let mut registry = SemanticRegistry::default();
        let eq_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let order_digest = registry.install_ordering(OrderingModule::I64Ascending);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(9720));
        environment.pin_module(i64_eq, eq_digest);
        environment.pin_module(i64_order, order_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(9720));
        for relation in [left, right] {
            schema
                .define_relation(RelationDef {
                    id: relation,
                    columns: vec![
                        TypeExpr::Scalar(ScalarType::I64),
                        TypeExpr::Scalar(ScalarType::I64),
                    ],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![i64_eq, i64_eq],
                    },
                })
                .unwrap();
        }
        let context = SemanticContext {
            schema,
            environment,
        };
        let join = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(right)),
            left_column: 0,
            right_column: 0,
            equivalence: i64_eq,
        };
        let group = RelExpr::Group {
            input: Box::new(join),
            group_columns: vec![0],
            group_equivalences: vec![i64_eq],
            aggregate: AggregateSpec::Count {
                result_equivalence: i64_eq,
            },
        };
        let query = RelExpr::TopKWithTies {
            input: Box::new(group),
            column: 1,
            ordering: i64_order,
            direction: OrderDirection::Descending,
            k: 1,
        };
        let model_for = |left_rows: Vec<Row>, right_rows: Vec<Row>| {
            let mut model = FiniteModel::default();
            model.relations.insert(left, left_rows);
            model.relations.insert(right, right_rows);
            model
        };
        let mut old = model_for(
            vec![
                vec![Value::I64(1), Value::I64(10)],
                vec![Value::I64(2), Value::I64(20)],
            ],
            vec![
                vec![Value::I64(1), Value::I64(100)],
                vec![Value::I64(2), Value::I64(200)],
            ],
        );
        let left_type = RelExpr::Scan(left).typecheck(&context, &registry).unwrap();
        let right_type = RelExpr::Scan(right).typecheck(&context, &registry).unwrap();
        let mut state = MaterializedJoinGroupTopKState::build(&query, &old, &context, &registry)
            .unwrap()
            .unwrap();
        let group_query = match &query {
            RelExpr::TopKWithTies { input, .. } => input.as_ref(),
            _ => unreachable!(),
        };
        let join_query = match group_query {
            RelExpr::Group { input, .. } => input.as_ref(),
            _ => unreachable!(),
        };
        let (join_state, group_state, top_k_state) = state.test_states();
        assert_eq!(
            join_state,
            &MaterializedJoinDeltaState::build(join_query, &old, &context, &registry)
                .unwrap()
                .unwrap()
        );
        assert_eq!(
            group_state,
            &MaterializedGroupDeltaState::build(group_query, &old, &context, &registry)
                .unwrap()
                .unwrap()
        );
        assert_eq!(
            top_k_state,
            &MaterializedTopKDeltaState::build(&query, &old, &context, &registry)
                .unwrap()
                .unwrap()
        );
        let steps = [
            (
                RelationDelta {
                    inserted: vec![vec![Value::I64(1), Value::I64(11)]],
                    removed: Vec::new(),
                    result_type: left_type.clone(),
                },
                RelationDelta {
                    inserted: Vec::new(),
                    removed: Vec::new(),
                    result_type: right_type.clone(),
                },
            ),
            (
                RelationDelta {
                    inserted: Vec::new(),
                    removed: Vec::new(),
                    result_type: left_type.clone(),
                },
                RelationDelta {
                    inserted: vec![vec![Value::I64(1), Value::I64(101)]],
                    removed: vec![vec![Value::I64(2), Value::I64(200)]],
                    result_type: right_type.clone(),
                },
            ),
            (
                RelationDelta {
                    inserted: Vec::new(),
                    removed: vec![vec![Value::I64(1), Value::I64(10)]],
                    result_type: left_type.clone(),
                },
                RelationDelta {
                    inserted: vec![vec![Value::I64(2), Value::I64(201)]],
                    removed: Vec::new(),
                    result_type: right_type.clone(),
                },
            ),
        ];
        for (left_delta, right_delta) in steps {
            let old_left =
                RelationValue::Bag(old.relations.materialize_owned(&left).unwrap_or_default());
            let old_right =
                RelationValue::Bag(old.relations.materialize_owned(&right).unwrap_or_default());
            let next_left =
                apply_relation_delta_to_value(old_left, &left_delta, &context, &registry).unwrap();
            let next_right =
                apply_relation_delta_to_value(old_right, &right_delta, &context, &registry)
                    .unwrap();
            let next = model_for(next_left.into_rows(), next_right.into_rows());
            let oracle = rel_delta_by_recompute(
                &query,
                &old,
                &Change::Replace(next.clone()),
                &context,
                &registry,
            )
            .unwrap();
            let maintained = state
                .apply_join_input_deltas(&left_delta, &right_delta, &context, &registry)
                .unwrap();
            assert!(
                relation_deltas_semantically_equivalent(&maintained, &oracle, &context, &registry,)
                    .unwrap()
            );
            old = next;
        }
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn recursive_maintained_plan_owns_nontrivial_join_group_top_k_tree() {
        let left = SemanticId::new(9730);
        let right = SemanticId::new(9731);
        let i64_eq = SemanticId::new(9732);
        let i64_order = SemanticId::new(9733);
        let mut registry = SemanticRegistry::default();
        let eq_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let order_digest = registry.install_ordering(OrderingModule::I64Ascending);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(9730));
        environment.pin_module(i64_eq, eq_digest);
        environment.pin_module(i64_order, order_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(9730));
        for relation in [left, right] {
            schema
                .define_relation(RelationDef {
                    id: relation,
                    columns: vec![
                        TypeExpr::Scalar(ScalarType::I64),
                        TypeExpr::Scalar(ScalarType::I64),
                    ],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![i64_eq, i64_eq],
                    },
                })
                .unwrap();
        }
        let context = SemanticContext {
            schema,
            environment,
        };
        let left_filtered = RelExpr::FilterEqConst {
            input: Box::new(RelExpr::Scan(left)),
            column: 1,
            value: Value::I64(1),
            equivalence: i64_eq,
        };
        let right_projected = RelExpr::Project {
            input: Box::new(RelExpr::Scan(right)),
            columns: vec![0],
        };
        let joined = RelExpr::JoinEq {
            left: Box::new(left_filtered),
            right: Box::new(right_projected),
            left_column: 0,
            right_column: 0,
            equivalence: i64_eq,
        };
        let projected = RelExpr::Project {
            input: Box::new(joined),
            columns: vec![0],
        };
        let grouped = RelExpr::Group {
            input: Box::new(projected),
            group_columns: vec![0],
            group_equivalences: vec![i64_eq],
            aggregate: AggregateSpec::Count {
                result_equivalence: i64_eq,
            },
        };
        let query = RelExpr::TopKWithTies {
            input: Box::new(grouped),
            column: 1,
            ordering: i64_order,
            direction: OrderDirection::Descending,
            k: 1,
        };
        let model_for = |left_rows: Vec<Row>, right_rows: Vec<Row>| {
            let mut model = FiniteModel::default();
            model.relations.insert(left, left_rows);
            model.relations.insert(right, right_rows);
            model
        };
        let mut old = model_for(
            vec![
                vec![Value::I64(1), Value::I64(1)],
                vec![Value::I64(2), Value::I64(1)],
                vec![Value::I64(3), Value::I64(0)],
            ],
            vec![
                vec![Value::I64(1), Value::I64(10)],
                vec![Value::I64(2), Value::I64(20)],
            ],
        );
        let mut state = MaterializedRelPlanState::build(&query, &old, &context, &registry).unwrap();
        assert_eq!(
            state.output_value(&context, &registry).unwrap(),
            query.evaluate(&old, &context, &registry).unwrap()
        );
        let left_type = RelExpr::Scan(left).typecheck(&context, &registry).unwrap();
        let right_type = RelExpr::Scan(right).typecheck(&context, &registry).unwrap();

        let mut resolved_state = state.clone();
        let left_bindings = old.relations[&left]
            .iter()
            .cloned()
            .enumerate()
            .map(|(slot, row)| {
                (
                    kernel_types::StableRowHandle {
                        slot,
                        generation: 0,
                    },
                    row,
                )
            })
            .collect::<Vec<_>>();
        resolved_state
            .attach_storage_rows(left, &left_bindings)
            .unwrap();
        let right_bindings = old.relations[&right]
            .iter()
            .cloned()
            .enumerate()
            .map(|(slot, row)| {
                (
                    kernel_types::StableRowHandle {
                        slot,
                        generation: 0,
                    },
                    row,
                )
            })
            .collect::<Vec<_>>();
        resolved_state
            .attach_storage_rows(right, &right_bindings)
            .unwrap();
        let resolved_delta = RelationDelta {
            inserted: vec![vec![Value::I64(1), Value::I64(1)]],
            removed: vec![vec![Value::I64(2), Value::I64(1)]],
            result_type: left_type.clone(),
        };
        let resolved = StorageResolvedRelationDelta::from_parts(
            left,
            resolved_delta.clone(),
            vec![kernel_types::StableRowHandle {
                slot: 1,
                generation: 0,
            }],
            vec![kernel_types::StableRowHandle {
                slot: 1,
                generation: 1,
            }],
            &context,
            &registry,
        )
        .unwrap();
        let mut resolved_next = old.clone();
        resolved_next.relations.get_mut(&left).unwrap().remove(1);
        resolved_next
            .relations
            .get_mut(&left)
            .unwrap()
            .push(vec![Value::I64(1), Value::I64(1)]);
        let resolved_oracle = rel_delta_by_recompute(
            &query,
            &old,
            &Change::Replace(resolved_next.clone()),
            &context,
            &registry,
        )
        .unwrap();
        let mut resolved_map = BTreeMap::new();
        resolved_map.insert(left, resolved);
        resolved_state
            .bind_revision(RevisionId::new(9_001))
            .unwrap();
        reset_relation_delta_materialization_count();
        let (next_resolved_state, resolved_output) = resolved_state
            .candidate_from_storage_resolved_deltas_for_revision(
                RevisionId::new(9_002),
                &resolved_map,
                &context,
                &registry,
            )
            .unwrap();
        resolved_state = next_resolved_state;
        assert_eq!(relation_delta_materialization_count(), 1);
        assert!(
            relation_deltas_semantically_equivalent(
                &resolved_output,
                &resolved_oracle,
                &context,
                &registry,
            )
            .unwrap()
        );
        assert_eq!(
            resolved_state.output_value(&context, &registry).unwrap(),
            query.evaluate(&resolved_next, &context, &registry).unwrap()
        );

        let steps = [
            (
                left,
                RelationDelta {
                    inserted: vec![vec![Value::I64(1), Value::I64(1)]],
                    removed: Vec::new(),
                    result_type: left_type.clone(),
                },
            ),
            (
                right,
                RelationDelta {
                    inserted: vec![vec![Value::I64(1), Value::I64(11)]],
                    removed: Vec::new(),
                    result_type: right_type.clone(),
                },
            ),
            (
                left,
                RelationDelta {
                    inserted: Vec::new(),
                    removed: vec![vec![Value::I64(2), Value::I64(1)]],
                    result_type: left_type.clone(),
                },
            ),
        ];
        for (relation, delta) in steps {
            let mut deltas = BTreeMap::new();
            deltas.insert(relation, delta.clone());
            let mut next = old.clone();
            let old_value = RelationValue::Bag(
                next.relations
                    .materialize_owned(&relation)
                    .unwrap_or_default(),
            );
            next.relations.insert(
                relation,
                apply_relation_delta_to_value(old_value, &delta, &context, &registry)
                    .unwrap()
                    .into_rows(),
            );
            let oracle = rel_delta_by_recompute(
                &query,
                &old,
                &Change::Replace(next.clone()),
                &context,
                &registry,
            )
            .unwrap();
            reset_relation_delta_materialization_count();
            let maintained = state
                .apply_relation_deltas(&deltas, &context, &registry)
                .unwrap();
            assert_eq!(relation_delta_materialization_count(), 1);
            assert!(
                relation_deltas_semantically_equivalent(&maintained, &oracle, &context, &registry,)
                    .unwrap()
            );
            assert_eq!(
                state.output_value(&context, &registry).unwrap(),
                query.evaluate(&next, &context, &registry).unwrap()
            );
            old = next;
        }

        let before = state.clone();
        let mut invalid = BTreeMap::new();
        invalid.insert(
            left,
            RelationDelta {
                inserted: Vec::new(),
                removed: vec![vec![Value::I64(999), Value::I64(1)]],
                result_type: left_type,
            },
        );
        reset_relation_delta_materialization_count();
        assert_eq!(
            state.apply_relation_deltas(&invalid, &context, &registry),
            Err(RelQueryError::InconsistentIncrementalDelta)
        );
        assert_eq!(relation_delta_materialization_count(), 0);
        assert_eq!(state, before);
    }

    #[test]
    fn recursive_maintained_plan_supports_distinct_and_promote_to_bag() {
        let relation = SemanticId::new(9740);
        let i64_eq = SemanticId::new(9741);
        let mut registry = SemanticRegistry::default();
        let eq_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(9740));
        environment.pin_module(i64_eq, eq_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(9740));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::I64),
                    TypeExpr::Scalar(ScalarType::I64),
                ],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![i64_eq, i64_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::PromoteToBag(Box::new(RelExpr::Distinct {
            input: Box::new(RelExpr::Project {
                input: Box::new(RelExpr::FilterEqConst {
                    input: Box::new(RelExpr::Scan(relation)),
                    column: 1,
                    value: Value::I64(1),
                    equivalence: i64_eq,
                }),
                columns: vec![0],
            }),
            column_equivalences: vec![i64_eq],
        }));
        let mut old = FiniteModel::default();
        old.relations.insert(
            relation,
            vec![
                vec![Value::I64(1), Value::I64(1)],
                vec![Value::I64(1), Value::I64(1)],
                vec![Value::I64(2), Value::I64(0)],
            ],
        );
        let relation_type = RelExpr::Scan(relation)
            .typecheck(&context, &registry)
            .unwrap();
        let mut state = MaterializedRelPlanState::build(&query, &old, &context, &registry).unwrap();
        let deltas = [
            RelationDelta {
                inserted: vec![vec![Value::I64(1), Value::I64(1)]],
                removed: Vec::new(),
                result_type: relation_type.clone(),
            },
            RelationDelta {
                inserted: Vec::new(),
                removed: vec![vec![Value::I64(1), Value::I64(1)]],
                result_type: relation_type.clone(),
            },
            RelationDelta {
                inserted: Vec::new(),
                removed: vec![vec![Value::I64(1), Value::I64(1)]],
                result_type: relation_type,
            },
        ];
        for delta in deltas {
            let mut leaf = BTreeMap::new();
            leaf.insert(relation, delta.clone());
            let old_value = RelationValue::Bag(
                old.relations
                    .materialize_owned(&relation)
                    .unwrap_or_default(),
            );
            let next_value =
                apply_relation_delta_to_value(old_value, &delta, &context, &registry).unwrap();
            let mut next = old.clone();
            next.relations.insert(relation, next_value.into_rows());
            let oracle = rel_delta_by_recompute(
                &query,
                &old,
                &Change::Replace(next.clone()),
                &context,
                &registry,
            )
            .unwrap();
            let maintained = state
                .apply_relation_deltas(&leaf, &context, &registry)
                .unwrap();
            assert!(
                relation_deltas_semantically_equivalent(&maintained, &oracle, &context, &registry,)
                    .unwrap()
            );
            assert_eq!(
                state.output_value(&context, &registry).unwrap(),
                query.evaluate(&next, &context, &registry).unwrap()
            );
            old = next;
        }
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    fn maintained_scan_shares_factorized_relation_occurrence_witness_without_recanonicalization() {
        let (context, registry, _, relation, _) = setup();
        let rows = vec![
            vec![Value::Text("Alpha".into()), Value::I64(1)],
            vec![Value::Text("Beta".into()), Value::I64(2)],
            vec![Value::Text("Gamma".into()), Value::I64(3)],
        ];
        let mut model = FiniteModel::default();
        model.relations.insert(relation, rows.clone());
        let query = RelExpr::Scan(relation);
        let result_type = query.typecheck(&context, &registry).unwrap();
        let witness = RelationBaseWitness::build(
            RevisionId::new(0),
            relation,
            &rows,
            result_type,
            &context,
            &registry,
        )
        .unwrap();
        let storage_rows = rows
            .iter()
            .cloned()
            .enumerate()
            .map(|(slot, row)| {
                (
                    kernel_types::StableRowHandle {
                        slot,
                        generation: 0,
                    },
                    row,
                )
            })
            .collect::<Vec<_>>();
        let mut state =
            MaterializedRelPlanState::build(&query, &model, &context, &registry).unwrap();
        state
            .attach_storage_rows_with_base_witness(relation, &storage_rows, &witness)
            .unwrap();
        let shared = state
            .storage_relation_base_witness(relation)
            .unwrap()
            .unwrap();
        assert!(witness.certifies_same_base(&shared));
        assert!(witness.shares_occurrence_root_with(&shared));

        let delta = RelationDelta {
            inserted: vec![vec![Value::Text("Delta".into()), Value::I64(4)]],
            removed: vec![rows[1].clone()],
            result_type: query.typecheck(&context, &registry).unwrap(),
        };
        let resolved = StorageResolvedRelationDelta::from_parts(
            relation,
            delta.clone(),
            vec![kernel_types::StableRowHandle {
                slot: 1,
                generation: 0,
            }],
            vec![kernel_types::StableRowHandle {
                slot: 3,
                generation: 0,
            }],
            &context,
            &registry,
        )
        .unwrap();
        state.bind_revision(RevisionId::new(90)).unwrap();
        let (next_state, _) = state
            .candidate_from_storage_resolved_deltas_for_revision(
                RevisionId::new(91),
                &BTreeMap::from([(relation, resolved)]),
                &context,
                &registry,
            )
            .unwrap();
        let shared_after = next_state
            .storage_relation_base_witness(relation)
            .unwrap()
            .unwrap();
        let expected_after = witness
            .advance(RevisionId::new(0), &delta, &registry)
            .unwrap();
        assert!(expected_after.certifies_same_base(&shared_after));
        assert!(!witness.shares_occurrence_root_with(&shared_after));

        let forged_handles = storage_rows
            .iter()
            .enumerate()
            .map(|(slot, (_, row))| {
                (
                    kernel_types::StableRowHandle {
                        slot: slot + 10,
                        generation: 7,
                    },
                    row.clone(),
                )
            })
            .collect::<Vec<_>>();
        let mut rejected =
            MaterializedRelPlanState::build(&query, &model, &context, &registry).unwrap();
        assert_eq!(
            rejected.attach_storage_rows_with_base_witness(relation, &forged_handles, &witness,),
            Err(RelQueryError::StructuralRewriteBaseMismatch)
        );
    }

    #[test]
    fn storage_resolved_delta_keeps_source_binding_and_rejects_unrelated_context() {
        let (context, registry, _, left, _) = setup();
        let binding = kernel_semantics::SchemaAuthority::certify(&context, &registry).unwrap();
        let delta = RelationDelta {
            inserted: vec![vec![Value::Text("Alpha".into()), Value::I64(17)]],
            removed: vec![],
            result_type: RelExpr::Scan(left).typecheck(&context, &registry).unwrap(),
        };
        let handles = vec![StableRowHandle { slot: 0, generation: 0 }];
        let resolved = StorageResolvedRelationDelta::from_parts_with_schema_binding(
            left, delta.clone(), vec![], handles.clone(), &context, &registry, Some(&binding),
        ).unwrap();
        assert!(resolved.schema_binding().same_authority(&binding));
        assert_eq!(resolved.semantic_context(), &context);
        assert_eq!(resolved.inserted_keys().len(), 1);

        let mut unrelated = context.clone();
        unrelated.schema = Schema::new(SchemaRevisionId::new(2));
        assert!(StorageResolvedRelationDelta::from_parts_with_schema_binding(
            left, delta, vec![], handles, &unrelated, &registry, Some(&binding),
        ).is_err());
    }

    #[test]
    fn storage_resolved_removal_rejects_handle_payload_mismatch() {
        let (context, registry, text_eq, relation, _) = setup();
        let i64_eq = SemanticId::new(101);
        let mut model = FiniteModel::default();
        let alpha = vec![Value::Text("Alpha".into()), Value::I64(1)];
        let beta = vec![Value::Text("Beta".into()), Value::I64(2)];
        model
            .relations
            .insert(relation, vec![alpha.clone(), beta.clone()]);

        let query = RelExpr::Distinct {
            input: Box::new(RelExpr::Scan(relation)),
            column_equivalences: vec![text_eq, i64_eq],
        };
        let mut state =
            MaterializedRelPlanState::build(&query, &model, &context, &registry).unwrap();
        let alpha_handle = kernel_types::StableRowHandle {
            slot: 0,
            generation: 0,
        };
        let beta_handle = kernel_types::StableRowHandle {
            slot: 1,
            generation: 0,
        };
        state
            .attach_storage_rows(
                relation,
                &[(alpha_handle, alpha.clone()), (beta_handle, beta.clone())],
            )
            .unwrap();

        let delta = RelationDelta {
            inserted: Vec::new(),
            removed: vec![beta],
            result_type: RelExpr::Scan(relation)
                .typecheck(&context, &registry)
                .unwrap(),
        };
        let forged = StorageResolvedRelationDelta::from_parts(
            relation,
            delta,
            vec![alpha_handle],
            Vec::new(),
            &context,
            &registry,
        )
        .unwrap();
        let map = BTreeMap::from([(relation, forged)]);
        state.bind_revision(RevisionId::new(9_101)).unwrap();

        assert_eq!(
            state.candidate_from_storage_resolved_deltas_for_revision(
                RevisionId::new(9_102),
                &map,
                &context,
                &registry,
            ),
            Err(RelQueryError::InconsistentIncrementalDelta)
        );
    }

    #[test]
    fn composite_primitive_group_uses_semantic_index_and_matches_recompute() {
        let (context, registry, text_eq, relation, _) = setup();
        let i64_eq = SemanticId::new(101);
        let query = RelExpr::Group {
            input: Box::new(RelExpr::Scan(relation)),
            group_columns: vec![0, 1],
            group_equivalences: vec![text_eq, i64_eq],
            aggregate: AggregateSpec::Count {
                result_equivalence: i64_eq,
            },
        };
        let mut old = FiniteModel::default();
        old.relations.insert(
            relation,
            vec![
                vec![Value::Text("A".into()), Value::I64(1)],
                vec![Value::Text("a".into()), Value::I64(1)],
                vec![Value::Text("B".into()), Value::I64(2)],
            ],
        );
        let mut state = MaterializedGroupDeltaState::build(&query, &old, &context, &registry)
            .unwrap()
            .unwrap();
        assert!(state.test_has_semantic_lookup());
        assert_eq!(state.test_group_encoder_count(), Some(2));
        assert_eq!(state.group_count(), 2);

        let mut next = old.clone();
        next.relations.insert(
            relation,
            vec![
                vec![Value::Text("A".into()), Value::I64(1)],
                vec![Value::Text("b".into()), Value::I64(2)],
                vec![Value::Text("C".into()), Value::I64(3)],
            ],
        );
        let change = Change::Replace(next.clone());
        let oracle = rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
        let maintained = state
            .apply_model_change(&old, &change, &context, &registry)
            .unwrap();
        assert!(
            relation_deltas_semantically_equivalent(&maintained, &oracle, &context, &registry)
                .unwrap()
        );
        assert_eq!(state.group_count(), 3);
    }

    #[test]
    fn structural_and_primitive_group_uses_canonical_lookup_and_matches_recompute() {
        let relation = SemanticId::new(98_150);
        let text_eq = SemanticId::new(98_151);
        let set_eq = SemanticId::new(98_152);
        let i64_eq = SemanticId::new(98_153);
        let mut registry = SemanticRegistry::default();
        let text_digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let i64_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(98_150));
        environment.pin_module(text_eq, text_digest);
        environment.pin_module(i64_eq, i64_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(98_150));
        schema
            .define_structural_equivalence(
                set_eq,
                kernel_schema::StructuralEquivalenceDef::Set { element: text_eq },
            )
            .unwrap();
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![
                    TypeExpr::Set {
                        element: Box::new(TypeExpr::Scalar(ScalarType::Text)),
                        equivalence: text_eq,
                    },
                    TypeExpr::Scalar(ScalarType::I64),
                ],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![set_eq, i64_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let set = |values: &[&str]| Value::Set {
            equivalence: text_eq,
            elements: values
                .iter()
                .map(|value| Value::Text((*value).into()))
                .collect(),
        };
        let query = RelExpr::Group {
            input: Box::new(RelExpr::Scan(relation)),
            group_columns: vec![0, 1],
            group_equivalences: vec![set_eq, i64_eq],
            aggregate: AggregateSpec::Count {
                result_equivalence: i64_eq,
            },
        };
        let mut old = FiniteModel::default();
        old.relations.insert(
            relation,
            vec![
                vec![set(&["A", "B"]), Value::I64(1)],
                vec![set(&["b", "a"]), Value::I64(1)],
                vec![set(&["C"]), Value::I64(3)],
            ],
        );
        let mut state = MaterializedGroupDeltaState::build(&query, &old, &context, &registry)
            .unwrap()
            .unwrap();
        assert!(state.test_has_semantic_lookup());
        assert_eq!(state.test_group_encoder_count(), None);
        assert!(state.test_has_semantic_lookup());
        assert_eq!(state.group_count(), 2);

        let mut next = FiniteModel::default();
        next.relations.insert(
            relation,
            vec![
                vec![set(&["B", "A"]), Value::I64(1)],
                vec![set(&["c"]), Value::I64(3)],
                vec![set(&["D", "E"]), Value::I64(4)],
            ],
        );
        let change = Change::Replace(next.clone());
        let oracle = rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
        let maintained = state
            .apply_model_change(&old, &change, &context, &registry)
            .unwrap();
        assert!(
            relation_deltas_semantically_equivalent(&maintained, &oracle, &context, &registry)
                .unwrap()
        );
        assert_eq!(state.group_count(), 3);
    }

    #[test]
    fn materialized_f64_total_top_k_uses_order_index_across_hostile_values() {
        let relation = SemanticId::new(98_100);
        let f64_eq = SemanticId::new(98_101);
        let f64_order = SemanticId::new(98_102);
        let mut registry = SemanticRegistry::default();
        let eq_digest = registry.install_equivalence(EquivalenceModule::F64Bitwise);
        let order_digest = registry.install_ordering(OrderingModule::F64Total);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(98_100));
        environment.pin_module(f64_eq, eq_digest);
        environment.pin_module(f64_order, order_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(98_100));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::F64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![f64_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::TopKWithTies {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            ordering: f64_order,
            direction: OrderDirection::Ascending,
            k: 3,
        };
        let model_for = |bits: &[u64]| {
            let mut model = FiniteModel::default();
            model.relations.insert(
                relation,
                bits.iter()
                    .copied()
                    .map(|bits| vec![Value::F64Bits(bits)])
                    .collect(),
            );
            model
        };
        let states = [
            vec![
                f64::NEG_INFINITY.to_bits(),
                (-0.0_f64).to_bits(),
                0.0_f64.to_bits(),
                1.0_f64.to_bits(),
                0x7ff8_0000_0000_0001,
                0xfff8_0000_0000_0001,
            ],
            vec![
                0xfff8_0000_0000_0002,
                (-1.0_f64).to_bits(),
                (-0.0_f64).to_bits(),
                0.0_f64.to_bits(),
                f64::INFINITY.to_bits(),
                0x7ff8_0000_0000_0002,
            ],
            vec![
                f64::NEG_INFINITY.to_bits(),
                f64::INFINITY.to_bits(),
                5e-324_f64.to_bits(),
                (-5e-324_f64).to_bits(),
            ],
        ];
        let mut old = model_for(&states[0]);
        let mut state = MaterializedTopKDeltaState::build(&query, &old, &context, &registry)
            .unwrap()
            .unwrap();
        assert!(state.test_storage_is_counted());
        for values in &states[1..] {
            let next = model_for(values);
            let change = Change::Replace(next.clone());
            let oracle =
                rel_delta_by_recompute(&query, &old, &change, &context, &registry).unwrap();
            let maintained = state
                .apply_model_change(&old, &change, &context, &registry)
                .unwrap();
            assert!(
                relation_deltas_semantically_equivalent(&maintained, &oracle, &context, &registry)
                    .unwrap()
            );
            old = next;
        }
    }

    #[test]
    fn semantic_indexed_join_accepts_same_call_remove_insert_replacement() {
        let (context, registry, text_eq, left_relation, right_relation) = setup();
        let query = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(left_relation)),
            right: Box::new(RelExpr::Scan(right_relation)),
            left_column: 0,
            right_column: 0,
            equivalence: text_eq,
        };
        let mut model = FiniteModel::default();
        model.relations.insert(
            left_relation,
            vec![vec![Value::Text("key-0".into()), Value::I64(0)]],
        );
        model.relations.insert(
            right_relation,
            (0..1000)
                .map(|i| vec![Value::Text(format!("KEY-{i}").into()), Value::I64(i)])
                .collect(),
        );
        let mut state = MaterializedJoinDeltaState::build(&query, &model, &context, &registry)
            .unwrap()
            .unwrap();
        let left_type = RelExpr::Scan(left_relation)
            .typecheck(&context, &registry)
            .unwrap();
        let right_type = RelExpr::Scan(right_relation)
            .typecheck(&context, &registry)
            .unwrap();
        let left_delta = RelationDelta {
            removed: vec![vec![Value::Text("key-0".into()), Value::I64(0)]],
            inserted: vec![vec![Value::Text("KEY-0".into()), Value::I64(1)]],
            result_type: left_type,
        };
        let right_delta = RelationDelta {
            removed: Vec::new(),
            inserted: Vec::new(),
            result_type: right_type,
        };
        assert!(
            state
                .apply_input_deltas(&left_delta, &right_delta, &context, &registry)
                .is_ok()
        );
    }

    #[test]
    fn structural_join_equivalence_uses_canonical_index_and_delta_matches_oracle() {
        let left = SemanticId::new(98_200);
        let right = SemanticId::new(98_201);
        let product_eq = SemanticId::new(98_202);
        let text_eq = SemanticId::new(98_203);
        let i64_eq = SemanticId::new(98_204);
        let field = SemanticId::new(98_205);
        let mut registry = SemanticRegistry::default();
        let text_digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let i64_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(98_200));
        environment.pin_module(text_eq, text_digest);
        environment.pin_module(i64_eq, i64_digest);
        let product_type = TypeExpr::Product(BTreeMap::from([(
            field,
            TypeExpr::Scalar(ScalarType::Text),
        )]));
        let mut schema = Schema::new(SchemaRevisionId::new(98_200));
        schema
            .define_structural_equivalence(
                product_eq,
                kernel_schema::StructuralEquivalenceDef::Product {
                    fields: BTreeMap::from([(field, text_eq)]),
                },
            )
            .unwrap();
        for relation in [left, right] {
            schema
                .define_relation(RelationDef {
                    id: relation,
                    columns: vec![product_type.clone(), TypeExpr::Scalar(ScalarType::I64)],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![product_eq, i64_eq],
                    },
                })
                .unwrap();
        }
        let context = SemanticContext {
            schema,
            environment,
        };
        let product =
            |label: &str| Value::Product(BTreeMap::from([(field, Value::Text(label.into()))]).into());
        let mut model = FiniteModel::default();
        model
            .relations
            .insert(left, vec![vec![product("Alpha"), Value::I64(1)]]);
        model
            .relations
            .insert(right, vec![vec![product("alpha"), Value::I64(2)]]);
        let query = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(right)),
            left_column: 0,
            right_column: 0,
            equivalence: product_eq,
        };
        let state = MaterializedJoinDeltaState::build(&query, &model, &context, &registry)
            .unwrap()
            .unwrap();
        assert!(state.test_storage_is_counted());
        let mut state = state;
        let left_type = RelExpr::Scan(left).typecheck(&context, &registry).unwrap();
        let right_type = RelExpr::Scan(right).typecheck(&context, &registry).unwrap();
        let left_delta = RelationDelta {
            inserted: vec![vec![product("BETA"), Value::I64(3)]],
            removed: Vec::new(),
            result_type: left_type,
        };
        let right_delta = RelationDelta {
            inserted: vec![
                vec![product("beta"), Value::I64(4)],
                vec![product("ALPHA"), Value::I64(5)],
            ],
            removed: Vec::new(),
            result_type: right_type,
        };
        let maintained = state
            .apply_input_deltas(&left_delta, &right_delta, &context, &registry)
            .unwrap();

        let mut next = model.clone();
        next.relations
            .get_mut(&left)
            .unwrap()
            .push(vec![product("BETA"), Value::I64(3)]);
        next.relations.get_mut(&right).unwrap().extend([
            vec![product("beta"), Value::I64(4)],
            vec![product("ALPHA"), Value::I64(5)],
        ]);
        let oracle =
            rel_delta_by_recompute(&query, &model, &Change::Replace(next), &context, &registry)
                .unwrap();
        assert!(
            relation_deltas_semantically_equivalent(&maintained, &oracle, &context, &registry)
                .unwrap()
        );
    }

    #[test]
    fn p484_observed_ofc_key_and_relation_envelope_do_not_replace_hidden_dtc_state() {
        let (context, registry, text_eq, left, right) = setup();
        let query = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(right)),
            left_column: 0,
            right_column: 0,
            equivalence: text_eq,
        };
        let matching_left = vec![Value::Text("alpha".into()), Value::I64(1)];
        let inserted_right = vec![Value::Text("ALPHA".into()), Value::I64(2)];

        let mut hidden_match = FiniteModel::default();
        hidden_match.relations.insert(left, vec![matching_left]);
        hidden_match.relations.insert(right, Vec::new());
        let mut no_hidden_match = FiniteModel::default();
        no_hidden_match.relations.insert(left, Vec::new());
        no_hidden_match.relations.insert(right, Vec::new());

        let guard_with_hidden_match =
            RelObservationGuard::observe(&query, &hidden_match, &context, &registry).unwrap();
        let guard_without_hidden_match =
            RelObservationGuard::observe(&query, &no_hidden_match, &context, &registry).unwrap();
        assert_eq!(
            guard_with_hidden_match.observed_key(),
            guard_without_hidden_match.observed_key()
        );
        assert_eq!(
            guard_with_hidden_match.source_relations(),
            guard_without_hidden_match.source_relations()
        );

        let mut changed_hidden_match = hidden_match.clone();
        changed_hidden_match
            .relations
            .get_mut(&right)
            .unwrap()
            .push(inserted_right.clone());
        let mut changed_no_hidden_match = no_hidden_match.clone();
        changed_no_hidden_match
            .relations
            .get_mut(&right)
            .unwrap()
            .push(inserted_right);

        assert_eq!(
            guard_with_hidden_match
                .impact_between(&hidden_match, &changed_hidden_match, &context, &registry)
                .unwrap(),
            Impact::Changed
        );
        assert_eq!(
            guard_without_hidden_match
                .impact_between(
                    &no_hidden_match,
                    &changed_no_hidden_match,
                    &context,
                    &registry
                )
                .unwrap(),
            Impact::Unaffected
        );
    }

    #[test]
    fn p485_causal_capsule_reconstructs_hidden_join_state_without_query_replay() {
        let (context, registry, text_eq, left, right) = setup();
        let query = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(right)),
            left_column: 0,
            right_column: 0,
            equivalence: text_eq,
        };
        let matching_left = vec![Value::Text("alpha".into()), Value::I64(1)];
        let inserted_right = vec![Value::Text("ALPHA".into()), Value::I64(2)];

        let mut head = FiniteModel::default();
        head.relations.insert(left, vec![matching_left]);
        head.relations.insert(right, vec![inserted_right.clone()]);
        let mut maintained =
            MaterializedRelPlanState::build(&query, &head, &context, &registry).unwrap();
        maintained
            .bind_revision(kernel_types::RevisionId::new(2))
            .unwrap();
        let head_capsule = RelCausalCapsule::capture(&maintained).unwrap();

        let right_type = RelExpr::Scan(right).typecheck(&context, &registry).unwrap();
        let forward = BTreeMap::from([(
            right,
            RelationDelta {
                inserted: vec![inserted_right.clone()],
                removed: Vec::new(),
                result_type: right_type.clone(),
            },
        )]);
        let observed_capsule = head_capsule
            .rewind_forward_deltas(
                kernel_types::RevisionId::new(1),
                &forward,
                &context,
                &registry,
            )
            .unwrap();
        let proposed = BTreeMap::from([(
            right,
            RelationDelta {
                inserted: vec![inserted_right],
                removed: Vec::new(),
                result_type: right_type,
            },
        )]);
        assert_eq!(
            observed_capsule
                .impact_relation_deltas(&proposed, &context, &registry)
                .unwrap(),
            Impact::Changed
        );

        let mut no_hidden_head = FiniteModel::default();
        no_hidden_head.relations.insert(left, Vec::new());
        no_hidden_head
            .relations
            .insert(right, vec![proposed[&right].inserted[0].clone()]);
        let mut no_hidden_maintained =
            MaterializedRelPlanState::build(&query, &no_hidden_head, &context, &registry).unwrap();
        no_hidden_maintained
            .bind_revision(kernel_types::RevisionId::new(2))
            .unwrap();
        let no_hidden_observed = RelCausalCapsule::capture(&no_hidden_maintained)
            .unwrap()
            .rewind_forward_deltas(
                kernel_types::RevisionId::new(1),
                &forward,
                &context,
                &registry,
            )
            .unwrap();
        assert_eq!(
            no_hidden_observed
                .impact_relation_deltas(&proposed, &context, &registry)
                .unwrap(),
            Impact::Unaffected
        );
    }

    #[test]
    fn p485_causal_capsule_keeps_one_payload_for_unrelated_revision_churn() {
        let (context, registry, _, left, _) = setup();
        let query = RelExpr::Scan(left);
        let mut model = FiniteModel::default();
        model.relations.insert(left, Vec::new());
        let mut maintained =
            MaterializedRelPlanState::build(&query, &model, &context, &registry).unwrap();
        maintained
            .bind_revision(kernel_types::RevisionId::new(7))
            .unwrap();
        let capsule = RelCausalCapsule::capture(&maintained).unwrap();

        let unrelated = BTreeMap::new();
        let next = capsule
            .advance(
                kernel_types::RevisionId::new(8),
                &unrelated,
                &context,
                &registry,
            )
            .unwrap();
        assert!(capsule.shares_payload_with(&next));
        assert_eq!(next.revision(), kernel_types::RevisionId::new(7));
    }

    #[test]
    fn p489_identical_relational_semantics_form_one_shareable_maintained_state_class() {
        let (context, registry, text_eq, left, _) = setup();
        let query = RelExpr::FilterEqConst {
            input: Box::new(RelExpr::Scan(left)),
            column: 0,
            value: Value::Text("alpha".into()),
            equivalence: text_eq,
        };
        let row = vec![Value::Text("ALPHA".into()), Value::I64(1)];
        let mut model = FiniteModel::default();
        model.relations.insert(left, vec![row.clone()]);

        let mut first =
            MaterializedRelPlanState::build(&query, &model, &context, &registry).unwrap();
        let mut second =
            MaterializedRelPlanState::build(&query, &model, &context, &registry).unwrap();
        first.bind_revision(RevisionId::new(2)).unwrap();
        second.bind_revision(RevisionId::new(2)).unwrap();
        let first = RelCausalCapsule::capture(&first).unwrap();
        let second = RelCausalCapsule::capture(&second).unwrap();
        assert_eq!(first, second);

        let scan_type = RelExpr::Scan(left).typecheck(&context, &registry).unwrap();
        let forward = BTreeMap::from([(
            left,
            RelationDelta {
                inserted: vec![row],
                removed: Vec::new(),
                result_type: scan_type,
            },
        )]);
        let first = first
            .rewind_forward_deltas(RevisionId::new(1), &forward, &context, &registry)
            .unwrap();
        let second = second
            .rewind_forward_deltas(RevisionId::new(1), &forward, &context, &registry)
            .unwrap();
        assert_eq!(first, second);
    }

    #[test]
    fn p489_source_relation_and_revision_do_not_define_a_shareable_causal_state_class() {
        let (context, registry, text_eq, left, _) = setup();
        let alpha = RelExpr::FilterEqConst {
            input: Box::new(RelExpr::Scan(left)),
            column: 0,
            value: Value::Text("alpha".into()),
            equivalence: text_eq,
        };
        let beta = RelExpr::FilterEqConst {
            input: Box::new(RelExpr::Scan(left)),
            column: 0,
            value: Value::Text("beta".into()),
            equivalence: text_eq,
        };
        let mut model = FiniteModel::default();
        model.relations.insert(left, Vec::new());

        let mut alpha_state =
            MaterializedRelPlanState::build(&alpha, &model, &context, &registry).unwrap();
        let mut beta_state =
            MaterializedRelPlanState::build(&beta, &model, &context, &registry).unwrap();
        alpha_state.bind_revision(RevisionId::new(1)).unwrap();
        beta_state.bind_revision(RevisionId::new(1)).unwrap();
        let alpha_capsule = RelCausalCapsule::capture(&alpha_state).unwrap();
        let beta_capsule = RelCausalCapsule::capture(&beta_state).unwrap();

        assert_eq!(alpha_capsule.revision(), beta_capsule.revision());
        assert_eq!(
            alpha_capsule.source_relations(),
            beta_capsule.source_relations()
        );
        assert_ne!(alpha_capsule.query(), beta_capsule.query());

        let scan_type = RelExpr::Scan(left).typecheck(&context, &registry).unwrap();
        let proposed = BTreeMap::from([(
            left,
            RelationDelta {
                inserted: vec![vec![Value::Text("ALPHA".into()), Value::I64(7)]],
                removed: Vec::new(),
                result_type: scan_type,
            },
        )]);
        assert_eq!(
            alpha_capsule
                .impact_relation_deltas(&proposed, &context, &registry)
                .unwrap(),
            Impact::Changed
        );
        assert_eq!(
            beta_capsule
                .impact_relation_deltas(&proposed, &context, &registry)
                .unwrap(),
            Impact::Unaffected
        );
    }

    #[test]
    fn p485_causal_capsule_exposes_compact_source_occurrence_routing() {
        let (context, registry, text_eq, left, _) = setup();
        let query = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(left)),
            left_column: 0,
            right_column: 0,
            equivalence: text_eq,
        };
        let mut model = FiniteModel::default();
        model.relations.insert(left, Vec::new());
        let mut maintained =
            MaterializedRelPlanState::build(&query, &model, &context, &registry).unwrap();
        maintained
            .bind_revision(kernel_types::RevisionId::new(9))
            .unwrap();
        let capsule = RelCausalCapsule::capture(&maintained).unwrap();
        assert_eq!(
            capsule.source_occurrence_counts(),
            BTreeMap::from([(left, 2)])
        );
    }
    #[test]
    fn cont653_maintained_mixed_exact_handles_keep_update_identity_and_issue_one_birth() {
        let (context, registry, _, relation, _) = setup();
        let alpha = vec![Value::Text("Alpha".into()), Value::I64(1)];
        let beta = vec![Value::Text("Beta".into()), Value::I64(2)];
        let gamma = vec![Value::Text("Gamma".into()), Value::I64(3)];
        let delta = vec![Value::Text("Delta".into()), Value::I64(4)];
        let rows = vec![alpha.clone(), beta.clone(), beta.clone()];
        let query = RelExpr::Scan(relation);
        let mut model = FiniteModel::default();
        model.relations.insert(relation, rows.clone());
        let handles = (0..3).map(|slot| StableRowHandle {slot, generation: 0})
            .collect::<Vec<_>>();
        let storage = handles.iter().copied().zip(rows.iter().cloned()).collect::<Vec<_>>();
        let witness = RelationBaseWitness::build(
            RevisionId::new(0), relation, &rows,
            query.typecheck(&context, &registry).unwrap(), &context, &registry,
        ).unwrap();
        let mut state = MaterializedRelPlanState::build(
            &query, &model, &context, &registry,
        ).unwrap();
        state.attach_storage_rows_with_base_witness(relation, &storage, &witness).unwrap();
        state.bind_revision(RevisionId::new(5)).unwrap();
        let removed = vec![(handles[2], beta.clone())];
        let updated = vec![(handles[1], beta.clone(), gamma.clone())];
        let created = vec![delta.clone()];
        let issued = witness.advance_exact_source_mixed652(
            RevisionId::new(6), &removed, &updated, &created, &registry,
        ).unwrap();
        let new_handle = issued.created_handles()[0];
        let resolved = StorageResolvedRelationDelta::from_source_mixed_advance653(
            relation, &witness, RevisionId::new(6), &issued,
            &context, &registry, None,
        ).unwrap();
        assert_eq!(resolved.removed_handles(), &[handles[2], handles[1]]);
        assert_eq!(resolved.inserted_handles(), &[handles[1], new_handle]);
        let (next, signed) = state.candidate_from_storage_resolved_deltas_for_revision(
            RevisionId::new(6), &BTreeMap::from([(relation, resolved)]),
            &context, &registry,
        ).unwrap();
        assert_eq!(signed.removed.len(), 2);
        assert_eq!(signed.inserted.len(), 2);
        let b1 = next.storage_relation_base_witness(relation).unwrap().unwrap();
        assert_eq!(b1.logical_position_of_handle(handles[0]), Some(0));
        assert_eq!(b1.logical_position_of_handle(handles[1]), Some(1));
        assert_eq!(b1.logical_position_of_handle(handles[2]), None);
        assert_eq!(b1.logical_position_of_handle(new_handle), Some(2));
        assert_eq!(b1.next_occurrence_slot(), witness.next_occurrence_slot() + 1);
        assert_eq!(next.output_value(&context, &registry).unwrap(),
            RelationValue::Bag(vec![alpha, gamma, delta]));
        let unrelated = RelationBaseWitness::build(
            RevisionId::new(0), relation, &rows,
            query.typecheck(&context, &registry).unwrap(), &context, &registry,
        ).unwrap();
        assert_eq!(
            StorageResolvedRelationDelta::from_source_mixed_advance653(
                relation, &unrelated, RevisionId::new(6), &issued,
                &context, &registry, None,
            ),
            Err(RelQueryError::StructuralRewriteBaseMismatch),
        );
    }

    #[test]
    fn cont648_storage_resolved_update_keeps_scan_and_b1_handle_without_rebirth() {
        let (context, registry, _, relation, _) = setup();
        let alpha = vec![Value::Text("Alpha".into()), Value::I64(1)];
        let beta = vec![Value::Text("Beta".into()), Value::I64(2)];
        let gamma = vec![Value::Text("Gamma".into()), Value::I64(3)];
        let rows = vec![alpha.clone(), beta.clone(), beta.clone()];
        let query = RelExpr::Scan(relation);
        let mut model = FiniteModel::default();
        model.relations.insert(relation, rows.clone());
        let witness = RelationBaseWitness::build(
            RevisionId::new(0), relation, &rows,
            query.typecheck(&context, &registry).unwrap(), &context, &registry,
        ).unwrap();
        let storage_rows = rows.iter().cloned().enumerate().map(|(slot, row)| (
            StableRowHandle { slot, generation: 0 }, row,
        )).collect::<Vec<_>>();
        let second = storage_rows[2].0;
        let first = storage_rows[1].0;
        let mut state = MaterializedRelPlanState::build(
            &query, &model, &context, &registry,
        ).unwrap();
        state.attach_storage_rows_with_base_witness(
            relation, &storage_rows, &witness,
        ).unwrap();
        state.bind_revision(RevisionId::new(5)).unwrap();
        let update = |old: Row, new: Row, id: StableRowHandle| {
            StorageResolvedRelationDelta::from_parts(
                relation,
                RelationDelta {
                    removed: vec![old], inserted: vec![new],
                    result_type: query.typecheck(&context, &registry).unwrap(),
                },
                vec![id], vec![id], &context, &registry,
            ).unwrap()
        };
        let mixed = StorageResolvedRelationDelta::from_parts(
            relation,
            RelationDelta {
                removed: vec![beta.clone(), beta.clone()],
                inserted: vec![gamma.clone(), alpha.clone()],
                result_type: query.typecheck(&context, &registry).unwrap(),
            },
            vec![second, first],
            vec![second, StableRowHandle { slot: 9, generation: 0 }],
            &context, &registry,
        ).unwrap();
        assert_eq!(
            state.candidate_from_storage_resolved_deltas_for_revision(
                RevisionId::new(6), &BTreeMap::from([(relation, mixed)]),
                &context, &registry,
            ),
            Err(RelQueryError::InconsistentIncrementalDelta),
        );
        let fake = update(alpha.clone(), gamma.clone(), second);
        assert_eq!(
            state.candidate_from_storage_resolved_deltas_for_revision(
                RevisionId::new(6), &BTreeMap::from([(relation, fake)]),
                &context, &registry,
            ),
            Err(RelQueryError::InconsistentIncrementalDelta),
        );
        let issued = witness.advance_exact_source_updates644(
            RevisionId::new(6), &[(second, beta.clone(), gamma.clone())], &registry,
        ).unwrap();
        let independently_rebuilt = RelationBaseWitness::build(
            RevisionId::new(0), relation, &rows,
            query.typecheck(&context, &registry).unwrap(), &context, &registry,
        ).unwrap();
        assert_eq!(
            StorageResolvedRelationDelta::from_source_update_advance648(
                relation, &independently_rebuilt, RevisionId::new(6),
                &issued, &context, &registry, None,
            ),
            Err(RelQueryError::StructuralRewriteBaseMismatch),
        );
        let certified = StorageResolvedRelationDelta::from_source_update_advance648(
            relation, &witness, RevisionId::new(6), &issued,
            &context, &registry, None,
        ).unwrap();
        assert_eq!(certified.removed_handles(), &[second]);
        assert_eq!(certified.inserted_handles(), &[second]);
        let (next, delta) = state.candidate_from_storage_resolved_deltas_for_revision(
            RevisionId::new(6),
            &BTreeMap::from([(relation, certified)]),
            &context, &registry,
        ).unwrap();
        assert_eq!(delta.removed, vec![beta.clone()]);
        assert_eq!(delta.inserted, vec![gamma.clone()]);
        let after = next.storage_relation_base_witness(relation).unwrap().unwrap();
        assert_eq!(after.occurrence_count(), 3);
        assert_eq!(after.revision(), RevisionId::new(6));
        assert_eq!(after.logical_position_of_handle(first), Some(1));
        assert_eq!(after.logical_position_of_handle(second), Some(2));
        assert_eq!(after.next_occurrence_slot(), witness.next_occurrence_slot());
        assert_eq!(
            next.output_value(&context, &registry).unwrap(),
            RelationValue::Bag(vec![alpha, beta, gamma]),
        );
        assert!(witness.logical_position_of_handle(second).is_some());
        let (again, _) = next.candidate_from_storage_resolved_deltas_for_revision(
            RevisionId::new(7),
            &BTreeMap::from([(relation, update(
                vec![Value::Text("Gamma".into()), Value::I64(3)],
                vec![Value::Text("Alpha".into()), Value::I64(1)], second,
            ))]),
            &context, &registry,
        ).unwrap();
        let final_witness = again.storage_relation_base_witness(relation).unwrap().unwrap();
        assert_eq!(final_witness.revision(), RevisionId::new(7));
        assert_eq!(final_witness.occurrence_count(), 3);
        assert_eq!(final_witness.logical_position_of_handle(second), Some(2));
        assert_eq!(final_witness.next_occurrence_slot(), witness.next_occurrence_slot());
    }

    #[test]
    fn cont648_source_update_preserves_distinct_aggregate_and_handle() {
        let (context, registry, text_eq, relation, _) = setup();
        let alpha = vec![Value::Text("Alpha".into()), Value::I64(1)];
        let beta = vec![Value::Text("Beta".into()), Value::I64(2)];
        let rows = vec![alpha.clone(), beta.clone(), beta.clone()];
        let query = RelExpr::Distinct {
            input: Box::new(RelExpr::Scan(relation)),
            column_equivalences: vec![text_eq, SemanticId::new(101)],
        };
        let mut model = FiniteModel::default();
        model.relations.insert(relation, rows.clone());
        let witness = RelationBaseWitness::build(
            RevisionId::new(200), relation, &rows,
            RelExpr::Scan(relation).typecheck(&context, &registry).unwrap(),
            &context, &registry,
        ).unwrap();
        let storage_rows = rows.iter().cloned().enumerate().map(|(slot, row)| (
            StableRowHandle { slot, generation: 0 }, row,
        )).collect::<Vec<_>>();
        let retained = storage_rows[1].0;
        let updated = storage_rows[2].0;
        let mut state = MaterializedRelPlanState::build(
            &query, &model, &context, &registry,
        ).unwrap();
        state.attach_storage_rows_with_base_witness(relation, &storage_rows, &witness).unwrap();
        state.bind_revision(RevisionId::new(200)).unwrap();
        let issued = witness.advance_exact_source_updates644(
            RevisionId::new(201), &[(updated, beta.clone(), alpha.clone())], &registry,
        ).unwrap();
        let signed = StorageResolvedRelationDelta::from_source_update_advance648(
            relation, &witness, RevisionId::new(201), &issued,
            &context, &registry, None,
        ).unwrap();
        let (next, delta) = state.candidate_from_storage_resolved_deltas_for_revision(
            RevisionId::new(201), &BTreeMap::from([(relation, signed)]),
            &context, &registry,
        ).unwrap();
        let mut expected = model.clone();
        expected.relations.insert(relation, vec![alpha.clone(), beta.clone(), alpha]);
        assert_eq!(next.output_value(&context, &registry).unwrap(),
            query.evaluate(&expected, &context, &registry).unwrap());
        assert!(delta.removed.is_empty() && delta.inserted.is_empty());
        let after = next.storage_relation_base_witness(relation).unwrap().unwrap();
        assert_eq!(after.revision(), RevisionId::new(201));
        assert_eq!(after.logical_position_of_handle(retained), Some(1));
        assert_eq!(after.logical_position_of_handle(updated), Some(2));
        assert_eq!(after.next_occurrence_slot(), witness.next_occurrence_slot());
    }

    #[test]
    fn cont1105_ordered_graph_all_operator_compositions() {
        let (mut context,mut registry, text_eq,left,right)=setup();
        let i64_eq=SemanticId::new(101);let ordering=SemanticId::new(102);
        context.environment.pin_module(ordering,registry.install_ordering(OrderingModule::I64Ascending));
        let scan=|id|Box::new(RelExpr::Scan(id));
        let union=RelExpr::Union{left:scan(left),right:scan(right)};
        let join=RelExpr::JoinEq{left:scan(left),right:scan(right),left_column:0,right_column:0,equivalence:text_eq};
        let diff=RelExpr::Difference{left:scan(left),right:scan(right)};
        let anti=RelExpr::AntiJoin{left:scan(left),right:scan(right),left_column:0,right_column:0,equivalence:text_eq};
        let distinct=RelExpr::Distinct{input:Box::new(union.clone()),column_equivalences:vec![text_eq,i64_eq]};
        let group=|input:RelExpr,cols:Vec<usize>,eqs:Vec<SemanticId>|RelExpr::Group{input:Box::new(input),group_columns:cols,group_equivalences:eqs,aggregate:AggregateSpec::Count{result_equivalence:i64_eq}};
        let top=|input:RelExpr,direction,k|RelExpr::TopKWithTies{input:Box::new(input),column:1,ordering,direction,k};
        let projected=RelExpr::Project{input:Box::new(distinct.clone()),columns:vec![0]};
        let queries=[union.clone(),join.clone(),diff.clone(),anti.clone(),distinct.clone(),projected.clone(),group(union.clone(),vec![0],vec![text_eq]),group(join.clone(),vec![],vec![]),group(join.clone(),vec![0],vec![text_eq]),group(join.clone(),vec![1],vec![i64_eq]),group(join.clone(),vec![2],vec![text_eq]),group(join.clone(),vec![3,2],vec![i64_eq,text_eq]),group(join.clone(),vec![3,1],vec![i64_eq,i64_eq]),group(join.clone(),vec![2,1,0],vec![text_eq,i64_eq,text_eq]),group(RelExpr::Project{input:Box::new(join.clone()),columns:vec![3,0,1]},vec![2,0],vec![i64_eq,i64_eq]),group(RelExpr::Project{input:Box::new(join.clone()),columns:vec![1]},vec![],vec![]),group(RelExpr::Distinct{input:Box::new(RelExpr::Project{input:Box::new(join.clone()),columns:vec![1]}),column_equivalences:vec![i64_eq]},vec![],vec![]),top(group(join.clone(),vec![3],vec![i64_eq]),OrderDirection::Descending,2),top(union.clone(),OrderDirection::Descending,3),top(diff.clone(),OrderDirection::Ascending,1),top(anti.clone(),OrderDirection::Ascending,0),RelExpr::PromoteToBag(Box::new(projected.clone())),RelExpr::Project{input:Box::new(RelExpr::FilterEqColumns{input:Box::new(join.clone()),left_column:1,right_column:3,equivalence:i64_eq}),columns:vec![0,3]},RelExpr::Union{left:Box::new(projected.clone()),right:Box::new(projected.clone())},RelExpr::Difference{left:Box::new(distinct.clone()),right:Box::new(RelExpr::Distinct{input:scan(right),column_equivalences:vec![text_eq,i64_eq]})},top(group(union.clone(),vec![0],vec![text_eq]),OrderDirection::Descending,2),RelExpr::FilterEqConst{input:Box::new(union.clone()),column:0,value:Value::Text("A".into()),equivalence:text_eq},RelExpr::FilterOrderConst{input:Box::new(join),column:3,value:Value::I64(2),ordering,comparison:OrderComparison::LessOrEqual}];
        let row=|v:&str,n|vec![Value::Text(v.into()),Value::I64(n)];let handle=|slot|StableRowHandle{slot,generation:0};
        let mut inputs=BTreeMap::from([(left,vec![(handle(0),row("A",1)),(handle(2),row("a",1)),(handle(5),row("B",2)),(handle(8),row("c",3))]),(right,vec![(handle(1),row("a",1)),(handle(4),row("C",2)),(handle(7),row("c",3))])]);
        let plans=queries.iter().map(|expr|OccurrenceAdmissionPlan1107::compile(&RelDifferentialProgram::compile(expr,&context,&registry).unwrap()).unwrap().unwrap()).collect::<Vec<_>>();
        let mut graphs=queries.iter().map(|expr|OrderedOccurrenceGraph1105::build(Arc::new(RelDifferentialProgram::compile(expr,&context,&registry).unwrap()),&inputs,&registry,&mut OccurrenceWork1105::new(100_000)).unwrap().unwrap()).collect::<Vec<_>>();
        let oracle=|graphs:&[OrderedOccurrenceGraph1105],inputs:&BTreeMap<SemanticId,Vec<(StableRowHandle,Row)>>|{let mut model=FiniteModel::default();for (rel,rows) in inputs{model.relations.insert(*rel,rows.iter().map(|(_,r)|r.clone()).collect::<Vec<_>>());}for (i,(expr,g)) in queries.iter().zip(graphs).enumerate(){let expected=expr.evaluate(&model,&context,&registry).unwrap().into_rows();if let RelExpr::Group{input,group_columns,group_equivalences,aggregate}=expr{let raw=input.evaluate(&model,&context,&registry).unwrap();assert_eq!(group_relation_value(raw,group_columns,group_equivalences,aggregate,&context,&registry).unwrap().into_rows(),expected,"cold factorization {i}");}let actual=g.occurrences().map(|e|e.row.as_ref().clone()).collect::<Vec<_>>();assert_eq!(actual,expected,"operator {i} {expr:?}");let mut ids=BTreeSet::new();for (rank,(h,e)) in g.placed_occurrences1106().enumerate(){assert_eq!(g.rank(&e.identity),Some(rank));assert!(h.slot<g.placement_frontier1106()&&ids.insert(h));}}};
        oracle(&graphs,&inputs);
        let mut boot=OrderedOccurrenceForest1232::bootstrap(&context,&registry);let mut initial=OccurrenceWork1105::new(100_000);
        for (&rel,rows) in &inputs{boot.add_initial_rows(rel,rows.clone(),&mut initial).unwrap();}
        let mut forest_graphs=queries.iter().map(|expr|boot.build(Arc::new(RelDifferentialProgram::compile(expr,&context,&registry).unwrap()),&mut initial).unwrap().unwrap()).collect::<Vec<_>>();drop(boot);
        let mut seed=103u64;let mut frontier=20;
        for _ in 0..70{let old=graphs.clone();let old_inputs=inputs.clone();let mut changes=PersistentOrdMap::default();for rel in [left,right]{let entries=inputs.get_mut(&rel).unwrap();seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);let action=seed%3;let next=row(["a","A","b","B","c","C"][(seed>>12) as usize%6],((seed>>20)%4)as i64);let ch=if entries.is_empty()||action==0{let h=handle(frontier);frontier+=1;entries.push((h,next.clone()));ScanOccurrenceChange1105{handle:h,before:None,after:Some(next)}}else{let index=(seed>>8)as usize%entries.len();let(h,before)=entries[index].clone();if action==1{entries.remove(index);ScanOccurrenceChange1105{handle:h,before:Some(before),after:None}}else{entries[index].1=next.clone();ScanOccurrenceChange1105{handle:h,before:Some(before),after:Some(next)}}};changes.insert(rel,vec![ch]);}
            let counts=old_inputs.iter().map(|(&rel,rows)|(rel,rows.len().max(inputs[&rel].len()))).collect::<BTreeMap<_,_>>();
            let change_counts=changes.iter().map(|(&rel,edits)|(rel,edits.len())).collect::<BTreeMap<_,_>>();
            for (g,plan) in graphs.iter_mut().zip(&plans){let bound=plan.bound(&counts,&change_counts).unwrap();let mut work=OccurrenceWork1105::new(100_000);let (next,delta)=g.advance(&changes,&registry,&mut work).unwrap();assert!(work.used()<=bound.work,"work {} > {:?}",work.used(),bound);assert!(delta.len()<=bound.output,"delta {} > {:?}",delta.len(),bound);let old_frontier=g.placement_frontier1106();for (h,e) in next.placed_occurrences1106(){if let Some(before)=g.placed_handle1106(&e.identity){assert_eq!(h,before);}else{assert!(h.slot>=old_frontier);}}let mut reconstructed=g.occurrences().map(|e|(e.identity.clone(),e.clone())).collect::<BTreeMap<_,_>>();for d in delta{if let Some(before)=d.before{assert_eq!(reconstructed.remove(&before.identity),Some(before));}if let Some(after)=d.after{assert!(reconstructed.insert(after.identity.clone(),after).is_none());}}assert_eq!(reconstructed.len(),next.len());assert!(next.occurrences().all(|e|reconstructed.get(&e.identity)==Some(e)));*g=next;}
            let budget=plans.iter().enumerate().fold(0usize,|sum,(i,p)|sum.saturating_add(p.forest_bound1234(&counts,&change_counts,i).unwrap().work));
            let mut work=OccurrenceWork1105::new(budget);for ch in changes.values().flatten(){for row in ch.before.iter().chain(ch.after.iter()){work.measure_payload_row(row);}}
            let mut forest=OrderedOccurrenceForest1232::transition(&context,&registry,changes.clone());
            for g in &mut forest_graphs{*g=forest.advance(g,&mut work).unwrap().0;}
            assert!(work.used()<=budget);oracle(&forest_graphs,&inputs);
            oracle(&graphs,&inputs);oracle(&old,&old_inputs);
        }
        println!("CONT1105_ORDERED_GRAPH,28 expressions,70 two-source transitions,PASS");
    }

    #[test]
    fn cont1108_count_join_factorized_work() {
        let (context,registry,eq,left,right)=setup();
        let count_eq=SemanticId::new(101);
        let join=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(left)),right:Box::new(RelExpr::Scan(right)),left_column:0,right_column:0,equivalence:eq};
        let expr=RelExpr::Group{input:Box::new(join),group_columns:vec![],group_equivalences:vec![],aggregate:AggregateSpec::Count{result_equivalence:count_eq}};
        let program=Arc::new(RelDifferentialProgram::compile(&expr,&context,&registry).unwrap());
        let n=4096usize;
        let h=|slot|StableRowHandle{slot,generation:0};
        let row=|s:&str|vec![Value::Text(s.into()),Value::I64(7)];
        let inputs=BTreeMap::from([(left,(0..n).map(|i|(h(i),row("A"))).collect()),(right,(0..n).map(|i|(h(i),row("a"))).collect())]);
        let counts=BTreeMap::from([(left,n),(right,n)]);
        let bound=OrderedOccurrenceGraph1105::initial_work_bound(&program,&counts).unwrap().unwrap();
        assert!(bound<200_000);
        let mut initial=OccurrenceWork1105::new(bound);
        let graph=OrderedOccurrenceGraph1105::build(program.clone(),&inputs,&registry,&mut initial).unwrap().unwrap();
        let total=|g:&OrderedOccurrenceGraph1105|g.occurrences().next().unwrap().row[0].clone();
        assert_eq!(graph.len(),1);assert_eq!(total(&graph),Value::I64((n*n) as i64));
        let handle=graph.placed_occurrences1106().next().unwrap().0;
        let edits=PersistentOrdMap::from_iter([(left,vec![ScanOccurrenceChange1105{handle:h(0),before:Some(row("A")),after:Some(row("b"))}]),(right,vec![ScanOccurrenceChange1105{handle:h(n),before:None,after:Some(row("B"))}])]);
        let plan=OccurrenceAdmissionPlan1107::compile(&program).unwrap().unwrap();
        let bound=plan.bound(&BTreeMap::from([(left,n),(right,n+1)]),&BTreeMap::from([(left,1),(right,1)])).unwrap();
        let mut work=OccurrenceWork1105::new(bound.work);
        let (next,delta)=graph.advance(&edits,&registry,&mut work).unwrap();
        assert_eq!(total(&next),Value::I64(((n-1)*n+1) as i64));assert_eq!(delta.len(),1);
        assert_eq!(next.placed_occurrences1106().next().unwrap().0,handle);
        assert_eq!(total(&graph),Value::I64((n*n) as i64));
        assert!(work.used()<32);
        let mut empty=OccurrenceWork1105::new(16);
        let empty=OrderedOccurrenceGraph1105::build(program,&BTreeMap::from([(left,vec![]),(right,vec![])]),&registry,&mut empty).unwrap().unwrap();
        assert_eq!(total(&empty),Value::I64(0));
        println!("CONT1108_COUNT_JOIN,{n},pairs={},bootstrap_units={},edit_units={},bound={},PASS",n*n,initial.used(),work.used(),bound.work);
    }

    #[test]
    fn cont1111_group_join_factorized_work() {
        let (context,registry,eq,left,right)=setup();
        let i64_eq=SemanticId::new(101);
        let n=4096usize;
        let h=|slot|StableRowHandle{slot,generation:0};
        let row=|s:&str,i:usize|vec![Value::Text(s.into()),Value::I64((i%16) as i64)];
        for grouped_left in [true,false] {
            let (grouped,opposite)=if grouped_left{(left,right)}else{(right,left)};
            let join=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(left)),right:Box::new(RelExpr::Scan(right)),left_column:0,right_column:0,equivalence:eq};
            let expr=RelExpr::Group{input:Box::new(join),group_columns:vec![if grouped_left{1}else{3}],group_equivalences:vec![i64_eq],aggregate:AggregateSpec::Count{result_equivalence:i64_eq}};
            let program=Arc::new(RelDifferentialProgram::compile(&expr,&context,&registry).unwrap());
            let inputs=BTreeMap::from([(left,(0..n).map(|i|(h(i),row("A",i))).collect()),(right,(0..n).map(|i|(h(i),row("a",i))).collect())]);
            let counts=BTreeMap::from([(left,n),(right,n)]);
            let bound=OrderedOccurrenceGraph1105::initial_work_bound(&program,&counts).unwrap().unwrap();
            assert!(bound<400_000);
            let mut initial=OccurrenceWork1105::new(bound);
            let graph=OrderedOccurrenceGraph1105::build(program.clone(),&inputs,&registry,&mut initial).unwrap().unwrap();
            let rows=|g:&OrderedOccurrenceGraph1105|g.occurrences().map(|e|e.row.as_ref().clone()).collect::<Vec<_>>();
            let expected=(0..16).map(|i|vec![Value::I64(i),Value::I64((n*n/16) as i64)]).collect::<Vec<_>>();
            assert_eq!(rows(&graph),expected);
            let plan=OccurrenceAdmissionPlan1107::compile(&program).unwrap().unwrap();
            let edits=PersistentOrdMap::from_iter([(grouped,vec![ScanOccurrenceChange1105{handle:h(0),before:Some(row(if grouped_left{"A"}else{"a"},0)),after:None}]),(opposite,vec![ScanOccurrenceChange1105{handle:h(n),before:None,after:Some(row("A",0))}])]);
            let bound=plan.bound(&BTreeMap::from([(grouped,n),(opposite,n+1)]),&BTreeMap::from([(grouped,1),(opposite,1)])).unwrap();
            let mut work=OccurrenceWork1105::new(bound.work);
            let (next,delta)=graph.advance(&edits,&registry,&mut work).unwrap();
            let expected2=(1..=16).map(|i|vec![Value::I64((i%16) as i64),Value::I64(((n/16-usize::from(i==16))*(n+1)) as i64)]).collect::<Vec<_>>();
            assert_eq!(rows(&next),expected2);
            assert_eq!(rows(&graph),expected);
            assert_eq!(delta.len(),16);assert!(work.used()<256);
            for (handle,entry) in next.placed_occurrences1106(){assert_eq!(graph.placed_handle1106(&entry.identity),Some(handle));}
            println!("CONT1111_GROUP_JOIN,side={grouped_left},pairs={},groups=16,bootstrap_units={},edit_units={},bound={},PASS",n*n,initial.used(),work.used(),bound.work);
        }
    }

    #[test]
    fn cont1111_two_sided_projected_group_join() {
        let (context,registry,eq,left,right)=setup();let i64_eq=SemanticId::new(101);
        let n=4096usize;let h=|slot|StableRowHandle{slot,generation:0};
        let row=|s:&str,i:usize|vec![Value::Text(s.into()),Value::I64((i%16) as i64)];
        let join=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(left)),right:Box::new(RelExpr::Scan(right)),left_column:0,right_column:0,equivalence:eq};
        let expr=RelExpr::Group{input:Box::new(RelExpr::Project{input:Box::new(join),columns:vec![3,1]}),group_columns:vec![0,1],group_equivalences:vec![i64_eq,i64_eq],aggregate:AggregateSpec::Count{result_equivalence:i64_eq}};
        let program=Arc::new(RelDifferentialProgram::compile(&expr,&context,&registry).unwrap());
        let inputs=BTreeMap::from([(left,(0..n).map(|i|(h(i),row("A",i))).collect()),(right,(0..n).map(|i|(h(i),row("a",i))).collect())]);
        let mut initial=OccurrenceWork1105::new(100_000);
        let graph=OrderedOccurrenceGraph1105::build(program.clone(),&inputs,&registry,&mut initial).unwrap().unwrap();
        let expected=|updated:bool|(0..16).flat_map(|l|(0..16).map(move |r|vec![Value::I64(r as i64),Value::I64(l as i64),Value::I64(((n/16+usize::from(updated&&l==0))*(n/16)) as i64)])).collect::<Vec<_>>();
        let rows=|g:&OrderedOccurrenceGraph1105|g.occurrences().map(|e|e.row.as_ref().clone()).collect::<Vec<_>>();
        assert_eq!(rows(&graph),expected(false));
        let mut model=FiniteModel::default();
        for (relation,rows) in &inputs {model.relations.insert(*relation,rows.iter().map(|(_,row)|row.clone()).collect::<Vec<_>>());}
        assert_eq!(expr.evaluate(&model,&context,&registry).unwrap().into_rows(),expected(false));
        let mut work=OccurrenceWork1105::new(1024);
        let (next,delta)=graph.advance(&PersistentOrdMap::from_iter([(left,vec![ScanOccurrenceChange1105{handle:h(n),before:None,after:Some(row("a",0))}])]),&registry,&mut work).unwrap();
        assert_eq!(rows(&next),expected(true));assert_eq!(delta.len(),16);assert!(work.used()<256);
        assert_eq!(rows(&graph),expected(false));
        for (handle,entry) in next.placed_occurrences1106(){assert_eq!(graph.placed_handle1106(&entry.identity),Some(handle));}
        println!("CONT1111_TWO_SIDED_GROUP,pairs={},groups=256,bootstrap_units={},edit_units={},PASS",n*n,initial.used(),work.used());
    }

    #[test]
    fn cont1212_weighted_sum_join_n4096(){
        let (mut context,mut registry,eq,left,right)=setup();let float=SemanticId::new(121200);
        context.environment.pin_module(float,registry.install_equivalence(EquivalenceModule::F64Bitwise));
        let mut schema=Schema::new(context.schema.revision);
        for id in [left,right]{schema.define_relation(RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::Text),TypeExpr::Scalar(ScalarType::F64)],semantics:RelationSemantics::Bag{column_equivalences:vec![eq,float]}}).unwrap();}context.schema=schema;
        let h=|slot|StableRowHandle{slot,generation:0};let row=|key:&str,v:f64|vec![Value::Text(key.into()),Value::F64Bits(v.to_bits())];
        let n=4096usize;let join=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(left)),right:Box::new(RelExpr::Scan(right)),left_column:0,right_column:0,equivalence:eq};
        let queries=[RelExpr::Group{input:Box::new(join.clone()),group_columns:vec![0],group_equivalences:vec![eq],aggregate:AggregateSpec::ExactF64Sum{value_column:1,result_equivalence:float}},RelExpr::Group{input:Box::new(RelExpr::Project{input:Box::new(join),columns:vec![3,0]}),group_columns:vec![],group_equivalences:vec![],aggregate:AggregateSpec::ExactF64Sum{value_column:0,result_equivalence:float}}];
        let inputs=BTreeMap::from([(left,(0..n).map(|i|(h(i),if i==n-1{row("left-only",f64::NAN)}else{row(if i==0{"A"}else{"a"},[1e16,1.,-1e16,2.][i%4])})).collect::<Vec<_>>()),(right,(0..n).map(|i|(h(i),if i==n-1{row("right-only",f64::INFINITY)}else{row("a",[1e16,1.,-1e16,2.][i%4])})).collect())]);
        let mut model=FiniteModel::default();for (&r,rows) in &inputs{model.relations.insert(r,rows.iter().map(|(_,r)|r.clone()).collect::<Vec<_>>());}
        let rows=|g:&OrderedOccurrenceGraph1105|g.occurrences().map(|e|e.row.as_ref().clone()).collect::<Vec<_>>();
        let expected=|i:usize,edited:bool|{let v=if !edited{3070.*4095.}else if i==0{3074.*4096.}else{3077.*4095.};if i==0{vec![row("A",v)]}else{vec![vec![Value::F64Bits(f64::to_bits(v))]]}};
        let edits=PersistentOrdMap::from_iter([(left,vec![ScanOccurrenceChange1105{handle:h(1),before:Some(row("a",1.)),after:Some(row("a",5.))}]),(right,vec![ScanOccurrenceChange1105{handle:h(n),before:None,after:Some(row("a",7.))}])]);
        let mut edited=model.clone();edited.relations.get_mut(&left).unwrap()[1]=row("a",5.);edited.relations.get_mut(&right).unwrap().push(row("a",7.));
        for (i,q) in queries.iter().enumerate(){
            let program=Arc::new(RelDifferentialProgram::compile(q,&context,&registry).unwrap());let mut bootstrap=OccurrenceWork1105::new(400_000);let graph=OrderedOccurrenceGraph1105::build(program.clone(),&inputs,&registry,&mut bootstrap).unwrap().unwrap();
            assert_eq!(rows(&graph),expected(i,false));assert_eq!(q.evaluate(&model,&context,&registry).unwrap().into_rows(),expected(i,false));
            let mut work=OccurrenceWork1105::new(128);let (next,delta)=graph.advance(&edits,&registry,&mut work).unwrap();assert_eq!(delta.len(),1);assert_eq!(rows(&next),expected(i,true));assert_eq!(q.evaluate(&edited,&context,&registry).unwrap().into_rows(),expected(i,true));assert_eq!(rows(&graph),expected(i,false));
            if i==0{let bad=PersistentOrdMap::from_iter([(right,vec![ScanOccurrenceChange1105{handle:h(n),before:None,after:Some(row("left-only",0.))}])]);assert!(matches!(graph.advance(&bad,&registry,&mut OccurrenceWork1105::new(128)),Err(RelQueryError::Aggregate(kernel_aggregate::AggregateError::NonFiniteInput))));}
            else{let empty=OrderedOccurrenceGraph1105::build(program,&BTreeMap::from([(left,vec![]),(right,vec![])]),&registry,&mut OccurrenceWork1105::new(32)).unwrap().unwrap();assert_eq!(rows(&empty),vec![vec![Value::F64Bits(0)]]);}
            println!("CONT1212_WEIGHTED_SUM side={i} pairs={} bootstrap={} edit={} PASS",4095usize.pow(2),bootstrap.used(),work.used());
        }
    }

    #[test]
    fn cont1213_multiway_global_oracle(){
        let (mut context,mut registry,eq,left,right)=setup();let third=SemanticId::new(121301);let float=SemanticId::new(121302);let int=SemanticId::new(101);
        context.environment.pin_module(float,registry.install_equivalence(EquivalenceModule::F64Bitwise));
        let mut schema=Schema::new(context.schema.revision);
        let relations=[left,right,third];for id in relations{schema.define_relation(RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::Text),TypeExpr::Scalar(ScalarType::F64)],semantics:RelationSemantics::Bag{column_equivalences:vec![eq,float]}}).unwrap();}context.schema=schema;
        let h=|slot|StableRowHandle{slot,generation:0};let row=|key:&str,v:f64|vec![Value::Text(key.into()),Value::F64Bits(v.to_bits())];
        let join=|l,r,lc,rc|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:eq};
        let mut checked=0;
        for tree in [join(join(RelExpr::Scan(left),RelExpr::Scan(right),0,0),RelExpr::Scan(third),2,0),join(RelExpr::Scan(left),join(RelExpr::Scan(right),RelExpr::Scan(third),0,0),0,2)]{
            for measure in [None,Some(0),Some(1),Some(2)]{
                let q=RelExpr::Group{input:Box::new(tree.clone()),group_columns:vec![],group_equivalences:vec![],aggregate:match measure{None=>AggregateSpec::Count{result_equivalence:int},Some(i)=>AggregateSpec::ExactF64Sum{value_column:2*i+1,result_equivalence:float}}};
                let plan=Arc::new(RelDifferentialProgram::compile(&q,&context,&registry).unwrap());
                let build=|inputs:&BTreeMap<SemanticId,Vec<(StableRowHandle,Row)>>|{let counts=inputs.iter().map(|(&r,v)|(r,v.len())).collect();let cap=OrderedOccurrenceGraph1105::initial_work_bound(&plan,&counts).unwrap().unwrap();let mut work=OccurrenceWork1105::new(cap);let graph=OrderedOccurrenceGraph1105::build(plan.clone(),inputs,&registry,&mut work).unwrap().unwrap();(graph,work.used())};
                for seed in 0..64usize{
                    let rows=std::array::from_fn::<_,3,_>(|r|(0..(seed+r*3)%5).map(|i|row(if (seed+i+r)%3==0{"B"}else if i%2==0{"A"}else{"a"},[1e16,1.,-1e16,2.][(seed+i+r)%4])).collect::<Vec<_>>());
                    let inputs=relations.into_iter().zip(rows.iter().map(|v|v.iter().cloned().enumerate().map(|(i,r)|(h(i),r)).collect())).collect::<BTreeMap<_,_>>();
                    let key=|r:&Row|match &r[0]{Value::Text(s)=>s.to_ascii_lowercase(),_=>panic!()};let mut count=0i64;let mut sum=kernel_aggregate::ExactF64Sum::default();
                    for a in &rows[0]{for b in &rows[1]{for c in &rows[2]{if key(a)==key(b)&&key(a)==key(c){count+=1;if let Some(i)=measure{let Value::F64Bits(bits)=[a,b,c][i][1]else{panic!()};sum.add(f64::from_bits(bits)).unwrap();}}}}}
                    let expected=if measure.is_some(){Value::F64Bits(sum.finish().to_bits())}else{Value::I64(count)};let (g,_)=build(&inputs);assert_eq!(g.occurrences().next().unwrap().row[0],expected);
                    let mut model=FiniteModel::default();for (&r,rows) in &inputs{model.relations.insert(r,rows.iter().map(|(_,r)|r.clone()).collect::<Vec<_>>());}assert_eq!(q.evaluate(&model,&context,&registry).unwrap().into_rows(),vec![vec![expected]]);checked+=1;
                }
                let n=4096usize;let inputs=relations.into_iter().map(|r|(r,(0..n).map(|i|(h(i),row("a",1.))).collect())).collect();let (g,bootstrap)=build(&inputs);
                let value=|m:usize|if measure.is_some(){Value::F64Bits((m as f64).to_bits())}else{Value::I64(m as i64)};
                assert_eq!(g.occurrences().next().unwrap().row[0],value(n.pow(3)));
                let counts=BTreeMap::from([(left,n+1),(right,n),(third,n)]);let changes=BTreeMap::from([(left,1)]);let cap=OccurrenceAdmissionPlan1107::compile(&plan).unwrap().unwrap().bound(&counts,&changes).unwrap().work;
                let mut work=OccurrenceWork1105::new(cap);let (next,d)=g.advance(&PersistentOrdMap::from_iter([(left,vec![ScanOccurrenceChange1105{handle:h(n),before:None,after:Some(row("A",1.))}])]),&registry,&mut work).unwrap();assert_eq!(d.len(),1);assert_eq!(next.occurrences().next().unwrap().row[0],value((n+1)*n*n));assert_eq!(g.occurrences().next().unwrap().row[0],value(n.pow(3)));assert!(work.used()<32);
                println!("CONT1213_MULTIWAY_ORACLE measure={measure:?} mass={} bootstrap={bootstrap} edit={} cap={cap} PASS",n.pow(3),work.used());
            }
        }
        println!("CONT1213_MULTIWAY_ORACLE finite={checked} PASS");
    }

    #[test]
    fn cont1214_tree_global_oracle(){
        let (mut context,mut registry,eq,left,right)=setup();let third=SemanticId::new(121401);let float=SemanticId::new(121402);let int=SemanticId::new(101);
        context.environment.pin_module(float,registry.install_equivalence(EquivalenceModule::F64Bitwise));
        let mut schema=Schema::new(context.schema.revision);let relations=[left,right,third];
        for id in relations{schema.define_relation(RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::Text),TypeExpr::Scalar(ScalarType::I64),TypeExpr::Scalar(ScalarType::F64)],semantics:RelationSemantics::Bag{column_equivalences:vec![eq,int,float]}}).unwrap();}context.schema=schema;
        let h=|slot|StableRowHandle{slot,generation:0};let row=|key:&str,k:i64,v:f64|vec![Value::Text(key.into()),Value::I64(k),Value::F64Bits(v.to_bits())];
        let join=|l,r,lc,rc,e|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:e};
        let mut checked=0;let mut edits=0;
        for tree in [join(join(RelExpr::Scan(left),RelExpr::Scan(right),0,0,eq),RelExpr::Scan(third),4,1,int),join(RelExpr::Scan(left),join(RelExpr::Scan(right),RelExpr::Scan(third),1,1,int),0,0,eq)]{
            for measure in [None,Some(0),Some(1),Some(2)]{
                let q=RelExpr::Group{input:Box::new(tree.clone()),group_columns:vec![],group_equivalences:vec![],aggregate:match measure{None=>AggregateSpec::Count{result_equivalence:int},Some(i)=>AggregateSpec::ExactF64Sum{value_column:3*i+2,result_equivalence:float}}};
                let plan=Arc::new(RelDifferentialProgram::compile(&q,&context,&registry).unwrap());let admission=OccurrenceAdmissionPlan1107::compile(&plan).unwrap().unwrap();
                let build=|inputs:&BTreeMap<SemanticId,Vec<(StableRowHandle,Row)>>|{let counts=inputs.iter().map(|(&r,v)|(r,v.len())).collect();let cap=OrderedOccurrenceGraph1105::initial_work_bound(&plan,&counts).unwrap().unwrap();let mut work=OccurrenceWork1105::new(cap);let graph=OrderedOccurrenceGraph1105::build(plan.clone(),inputs,&registry,&mut work).unwrap().unwrap();(graph,work.used())};
                let oracle=|rows:&[Vec<Row>;3]|{
                    let key=|r:&Row|match &r[0]{Value::Text(s)=>s.to_ascii_lowercase(),_=>panic!()};let mut count=0i64;let mut sum=kernel_aggregate::ExactF64Sum::default();
                    for a in &rows[0]{for b in &rows[1]{for c in &rows[2]{if key(a)==key(b)&&b[1]==c[1]{count+=1;if let Some(i)=measure{let Value::F64Bits(bits)=[a,b,c][i][2]else{panic!()};sum.add(f64::from_bits(bits)).unwrap();}}}}}
                    if measure.is_some(){Value::F64Bits(sum.finish().to_bits())}else{Value::I64(count)}
                };
                let cold=|rows:&[Vec<Row>;3]|{let mut model=FiniteModel::default();for (&r,rows) in relations.iter().zip(rows){model.relations.insert(r,rows.clone());}q.evaluate(&model,&context,&registry).unwrap().into_rows()};
                for seed in 0..64usize{
                    let mut rows=std::array::from_fn::<_,3,_>(|r|(0..(seed+r*3)%5).map(|i|row(if (seed+i+r)%3==0{"B"}else if i%2==0{"A"}else{"a"},((seed+i*3+r*5)%4) as i64,[1e16,1.,-1e16,2.][(seed+i+r)%4])).collect::<Vec<_>>());
                    let inputs=relations.into_iter().zip(rows.iter().map(|v|v.iter().cloned().enumerate().map(|(i,r)|(h(i),r)).collect())).collect::<BTreeMap<_,_>>();
                    let (g,_)=build(&inputs);let expected=oracle(&rows);assert_eq!(g.occurrences().next().unwrap().row[0],expected);assert_eq!(cold(&rows),vec![vec![expected.clone()]]);checked+=1;
                    let mut changes=PersistentOrdMap::default();let mut counts=BTreeMap::new();let mut sizes=BTreeMap::new();
                    for (i,&r) in relations.iter().enumerate(){let n=rows[i].len();let before=rows[i].first().cloned();let after=if n!=0&&(seed+i)%3==0{None}else{Some(row("a",(seed%4) as i64,3.))};
                        match (&before,&after){(Some(_),Some(v))=>rows[i][0]=v.clone(),(Some(_),None)=>{rows[i].remove(0);},(None,Some(v))=>rows[i].push(v.clone()),_=>unreachable!()}
                        counts.insert(r,n.max(rows[i].len()));sizes.insert(r,1);changes.insert(r,vec![ScanOccurrenceChange1105{handle:h(0),before,after}]);
                    }
                    let cap=admission.bound(&counts,&sizes).unwrap();let mut work=OccurrenceWork1105::new(cap.work);let (next,d)=g.advance(&changes,&registry,&mut work).unwrap();assert!(d.len()<=cap.output);let next_expected=oracle(&rows);assert_eq!(next.occurrences().next().unwrap().row[0],next_expected);assert_eq!(cold(&rows),vec![vec![next_expected]]);assert_eq!(g.occurrences().next().unwrap().row[0],expected);edits+=1;
                }
                let n=4096usize;let inputs=relations.into_iter().map(|r|(r,(0..n).map(|i|(h(i),row("a",1,1.))).collect())).collect();let (g,bootstrap)=build(&inputs);
                let value=|m:usize|if measure.is_some(){Value::F64Bits((m as f64).to_bits())}else{Value::I64(m as i64)};
                assert_eq!(g.occurrences().next().unwrap().row[0],value(n.pow(3)));
                let counts=BTreeMap::from([(left,n+1),(right,n),(third,n)]);let changes=BTreeMap::from([(left,1)]);let cap=admission.bound(&counts,&changes).unwrap().work;
                let mut work=OccurrenceWork1105::new(cap);let (next,d)=g.advance(&PersistentOrdMap::from_iter([(left,vec![ScanOccurrenceChange1105{handle:h(n),before:None,after:Some(row("A",1,1.))}])]),&registry,&mut work).unwrap();assert_eq!(d.len(),1);assert_eq!(next.occurrences().next().unwrap().row[0],value((n+1)*n*n));assert_eq!(g.occurrences().next().unwrap().row[0],value(n.pow(3)));assert!(work.used()<128);
                println!("CONT1214_TREE_ORACLE measure={measure:?} mass={} bootstrap={bootstrap} edit={} cap={cap} PASS",n.pow(3),work.used());
            }
        }
        println!("CONT1214_TREE_ORACLE finite={checked} signed={edits} PASS");
    }


    #[test]
    fn cont1216_tree_group_oracle(){
        let (mut context,mut registry,eq,left,right)=setup();let third=SemanticId::new(121601);let float=SemanticId::new(121602);let int=SemanticId::new(101);
        context.environment.pin_module(float,registry.install_equivalence(EquivalenceModule::F64Bitwise));
        let mut schema=Schema::new(context.schema.revision);let relations=[left,right,third];
        for id in relations{schema.define_relation(RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::Text),TypeExpr::Scalar(ScalarType::I64),TypeExpr::Scalar(ScalarType::F64)],semantics:RelationSemantics::Bag{column_equivalences:vec![eq,int,float]}}).unwrap();}context.schema=schema;
        let h=|slot|StableRowHandle{slot,generation:0};let row=|key:&str,k:i64,v:f64|vec![Value::Text(key.into()),Value::I64(k),Value::F64Bits(v.to_bits())];
        let join=|l,r,lc,rc,e|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:e};
        let actual=|g:&OrderedOccurrenceGraph1105|g.occurrences().map(|e|e.row.as_ref().clone()).collect::<Vec<_>>();
        let mut checked=0;let mut edits=0;
        for tree in [join(join(RelExpr::Scan(left),RelExpr::Scan(right),0,0,eq),RelExpr::Scan(third),4,1,int),join(RelExpr::Scan(left),join(RelExpr::Scan(right),RelExpr::Scan(third),1,1,int),0,0,eq)]{
            for (columns,eqs) in [(vec![0],vec![eq]),(vec![6,0,4],vec![eq,eq,int]),(vec![3,1,6,3],vec![eq,int,eq,eq]),(vec![7,1],vec![int,int])]{
                for measure in [None,Some(0),Some(1),Some(2)]{
                    let q=RelExpr::Group{input:Box::new(tree.clone()),group_columns:columns.clone(),group_equivalences:eqs.clone(),aggregate:match measure{None=>AggregateSpec::Count{result_equivalence:int},Some(i)=>AggregateSpec::ExactF64Sum{value_column:3*i+2,result_equivalence:float}}};
                    let plan=Arc::new(RelDifferentialProgram::compile(&q,&context,&registry).unwrap());let admission=OccurrenceAdmissionPlan1107::compile(&plan).unwrap().unwrap();
                    let build=|inputs:&BTreeMap<SemanticId,Vec<(StableRowHandle,Row)>>|{let counts=inputs.iter().map(|(&r,v)|(r,v.len())).collect();let cap=OrderedOccurrenceGraph1105::initial_work_bound(&plan,&counts).unwrap().unwrap();let mut work=OccurrenceWork1105::new(cap.min(1_048_576));let graph=OrderedOccurrenceGraph1105::build(plan.clone(),inputs,&registry,&mut work).unwrap().unwrap();(graph,work.used())};
                    let oracle=|rows:&[Vec<Row>;3]|{let mut model=FiniteModel::default();for (&r,rows) in relations.iter().zip(rows){model.relations.insert(r,rows.clone());}let RelExpr::Group{aggregate,..}=&q else{unreachable!()};let expected=crate::group_relation_value(tree.evaluate(&model,&context,&registry).unwrap(),&columns,&eqs,aggregate,&context,&registry).unwrap().into_rows();assert_eq!(q.evaluate(&model,&context,&registry).unwrap().into_rows(),expected);expected};
                    for seed in 0..64usize{
                        let mut rows=std::array::from_fn::<_,3,_>(|r|(0..(seed+r*3)%5).map(|i|row(if (seed+i+r)%3==0{"B"}else if i%2==0{"A"}else{"a"},((seed+i*3+r*5)%4) as i64,[1e16,1.,-1e16,2.][(seed+i+r)%4])).collect::<Vec<_>>());
                        let inputs=relations.into_iter().zip(rows.iter().map(|v|v.iter().cloned().enumerate().map(|(i,r)|(h(i),r)).collect())).collect::<BTreeMap<_,_>>();
                        let (g,_)=build(&inputs);let expected=oracle(&rows);assert_eq!(actual(&g),expected,"bootstrap seed={seed} columns={columns:?} measure={measure:?}");checked+=1;
                        let mut changes=PersistentOrdMap::default();let mut counts=BTreeMap::new();let mut sizes=BTreeMap::new();
                        for (i,&r) in relations.iter().enumerate(){let n=rows[i].len();let before=rows[i].first().cloned();let after=if n!=0&&(seed+i)%3==0{None}else{Some(row("a",(seed%4) as i64,3.))};
                            match (&before,&after){(Some(_),Some(v))=>rows[i][0]=v.clone(),(Some(_),None)=>{rows[i].remove(0);},(None,Some(v))=>rows[i].push(v.clone()),_=>unreachable!()}
                            counts.insert(r,n.max(rows[i].len()));sizes.insert(r,1);changes.insert(r,vec![ScanOccurrenceChange1105{handle:h(0),before,after}]);
                        }
                        let cap=admission.bound(&counts,&sizes).unwrap();let mut work=OccurrenceWork1105::new(cap.work);let (next,d)=g.advance(&changes,&registry,&mut work).unwrap();assert!(d.len()<=cap.output);assert_eq!(actual(&next),oracle(&rows),"edit seed={seed} columns={columns:?} measure={measure:?}");assert_eq!(actual(&g),expected);edits+=1;
                    }
                    let n=4096usize;let inputs=relations.into_iter().map(|r|(r,(0..n).map(|i|(h(i),row(if i==0{"A"}else{"a"},1,1.))).collect())).collect();let (g,bootstrap)=build(&inputs);
                    let expected=|m:usize|if measure.is_some(){Value::F64Bits((m as f64).to_bits())}else{Value::I64(m as i64)};
                    assert_eq!(g.len(),1);assert_eq!(g.occurrences().next().unwrap().row.last(),Some(&expected(n.pow(3))));let mut model=FiniteModel::default();for (&rel,rows) in &inputs{model.relations.insert(rel,rows.iter().map(|(_,r)|r.clone()).collect());}assert_eq!(q.evaluate(&model,&context,&registry).unwrap().into_rows(),actual(&g));
                    let mut work=OccurrenceWork1105::new(65_536);let (next,d)=g.advance(&PersistentOrdMap::from_iter([(left,vec![ScanOccurrenceChange1105{handle:h(n),before:None,after:Some(row("a",1,1.))}])]),&registry,&mut work).unwrap();assert_eq!(d.len(),1);assert_eq!(next.occurrences().next().unwrap().row.last(),Some(&expected((n+1)*n*n)));assert_eq!(g.occurrences().next().unwrap().row.last(),Some(&expected(n.pow(3))));assert!(work.used()<128);
                    let mut work2=OccurrenceWork1105::new(65_536);let (next2,_)=next.advance(&PersistentOrdMap::from_iter([(left,vec![ScanOccurrenceChange1105{handle:h(0),before:Some(row("A",1,1.)),after:None}])]),&registry,&mut work2).unwrap();assert_eq!(next2.occurrences().next().unwrap().row.last(),Some(&expected(n.pow(3))));for (i,&col) in columns.iter().enumerate(){if col==0{assert_eq!(next2.occurrences().next().unwrap().row[i],Value::Text("a".into()));}}
                    println!("CONT1216_TREE_GROUP columns={columns:?} measure={measure:?} mass={} bootstrap={bootstrap} edit={} representative_delete={} PASS",n.pow(3),work.used(),work2.used());
                }
            }
        }
        println!("CONT1216_TREE_GROUP finite={checked} signed={edits} PASS");
    }


    #[test]
    fn cont1228_typed_crossing_tree_oracle() {
        use kernel_schema::StructuralEquivalenceDef as E;
        let (mut context,registry,text,left,right)=setup();let third=SemanticId::new(122800);let int=SemanticId::new(101);
        let opt=SemanticId::new(122801);let seq=SemanticId::new(122802);let ids=[left,right,third];
        let mut schema=Schema::new(context.schema.revision);
        schema.define_structural_equivalence(opt,E::Option{inner:text}).unwrap();
        schema.define_structural_equivalence(seq,E::Seq{element:opt}).unwrap();
        for id in ids{schema.define_relation(RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::I64),TypeExpr::Seq(Box::new(TypeExpr::Option(Box::new(TypeExpr::Scalar(ScalarType::Text)))))],semantics:RelationSemantics::Bag{column_equivalences:vec![int,seq]}}).unwrap();}
        context.schema=schema;
        let h=|slot|StableRowHandle{slot,generation:0};
        let row=|i:usize,tag:usize|vec![Value::I64((i%3) as i64),Value::Seq(match tag%4{0=>vec![],1=>vec![Value::Option(None)],2=>vec![Value::Option(Some(kernel_model::PayloadBox::new(Value::Text("A".into()))))],_=>vec![Value::Option(Some(kernel_model::PayloadBox::new(Value::Text("a".into()))))]}.into())];
        let join=|l,r,lc,rc|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:int};
        let joined=join(join(RelExpr::Scan(left),RelExpr::Scan(right),0,0),RelExpr::Scan(third),2,0);
        let filtered=RelExpr::FilterEqColumns{input:Box::new(joined),left_column:1,right_column:5,equivalence:seq};
        let queries=[RelExpr::Group{input:Box::new(filtered.clone()),group_columns:vec![1,3],group_equivalences:vec![seq,seq],aggregate:AggregateSpec::Count{result_equivalence:int}},RelExpr::Distinct{input:Box::new(RelExpr::Project{input:Box::new(filtered),columns:vec![1,5,3]}),column_equivalences:vec![seq,seq,seq]}];
        let actual=|g:&OrderedOccurrenceGraph1105|g.occurrences().map(|e|e.row.as_ref().clone()).collect::<Vec<_>>();
        let mut comparisons=0;
        for query in queries{
            let program=Arc::new(RelDifferentialProgram::compile(&query,&context,&registry).unwrap());assert!(OrderedOccurrenceGraph1105::projected_tree_bootstrap1216(&program).unwrap());
            let oracle=|data:&[Vec<Row>;3]|{
                let mut joined=Vec::new();for a in &data[0]{for b in &data[1]{for c in &data[2]{if a[0]==b[0]&&b[0]==c[0]&&registry.equivalent(&context,seq,&a[1],&c[1]).unwrap(){joined.push(a.iter().chain(b).chain(c).cloned().collect::<Row>());}}}}
                match &query{RelExpr::Group{group_columns,group_equivalences,aggregate,..}=>crate::group_relation_value(RelationValue::Bag(joined),group_columns,group_equivalences,aggregate,&context,&registry).unwrap().into_rows(),RelExpr::Distinct{input,column_equivalences}=>{let RelExpr::Project{columns,..}=input.as_ref()else{unreachable!()};crate::distinct_rows(joined.into_iter().map(|r|columns.iter().map(|&i|r[i].clone()).collect()).collect(),column_equivalences,&context,&registry).unwrap()},_=>unreachable!()}
            };
            let model=|data:&[Vec<Row>;3]|{let mut m=FiniteModel::default();for (&id,rows) in ids.iter().zip(data){m.relations.insert(id,rows.clone());}m};
            for seed in 0..128usize{
                let mut data=std::array::from_fn::<_,3,_>(|r|(0..(seed+r*3)%7).map(|i|row(i+seed+r,i+seed*(r+1))).collect::<Vec<_>>());
                let inputs=ids.into_iter().zip(data.iter().map(|v|v.iter().cloned().enumerate().map(|(i,r)|(h(i),r)).collect())).collect::<BTreeMap<_,_>>();
                let g=OrderedOccurrenceGraph1105::build(program.clone(),&inputs,&registry,&mut OccurrenceWork1105::new(1_048_576)).unwrap().unwrap();let expected=oracle(&data);assert_eq!(actual(&g),expected);assert_eq!(query.evaluate(&model(&data),&context,&registry).unwrap().into_rows(),expected);comparisons+=1;
                let mut changes=PersistentOrdMap::default();for (i,&id) in ids.iter().enumerate(){let before=data[i].first().cloned();let after=if before.is_some()&&(seed+i)%3==0{None}else{Some(row(seed+i+1,seed+2*i+1))};match (&before,&after){(Some(_),Some(v))=>data[i][0]=v.clone(),(Some(_),None)=>{data[i].remove(0);},(None,Some(v))=>data[i].push(v.clone()),_=>unreachable!()};changes.insert(id,vec![ScanOccurrenceChange1105{handle:h(0),before,after}]);}
                let (next,_)=g.advance(&changes,&registry,&mut OccurrenceWork1105::new(1_048_576)).unwrap();let expected_next=oracle(&data);assert_eq!(actual(&next),expected_next);assert_eq!(query.evaluate(&model(&data),&context,&registry).unwrap().into_rows(),expected_next);assert_eq!(actual(&g),expected);comparisons+=1;
            }
        }
        println!("CONT1228_TYPED_CROSSING comparisons={comparisons} PASS");
    }

    #[test]
    fn cont1229_typed_local_tree_oracle() {
        use kernel_schema::StructuralEquivalenceDef as E;
        let (mut context,mut registry,text,left,right)=setup();let third=SemanticId::new(122900);let int=SemanticId::new(101);
        let opt=SemanticId::new(122901);let seq=SemanticId::new(122902);let ids=[left,right,third];
        let mut schema=Schema::new(context.schema.revision);
        let text_order=SemanticId::new(122903);let opt_order=SemanticId::new(122904);let seq_order=SemanticId::new(122905);
        context.environment.pin_module(text_order,registry.install_ordering(OrderingModule::TextAsciiCaseInsensitive));
        schema.define_structural_ordering(opt_order,kernel_schema::StructuralOrderingDef::Option{inner:text_order,none_first:true}).unwrap();
        schema.define_structural_ordering(seq_order,kernel_schema::StructuralOrderingDef::Seq{element:opt_order}).unwrap();
        schema.define_structural_equivalence(opt,E::Option{inner:text}).unwrap();
        schema.define_structural_equivalence(seq,E::Seq{element:opt}).unwrap();
        for id in ids{schema.define_relation(RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::I64),TypeExpr::Seq(Box::new(TypeExpr::Option(Box::new(TypeExpr::Scalar(ScalarType::Text)))))],semantics:RelationSemantics::Bag{column_equivalences:vec![int,seq]}}).unwrap();}
        context.schema=schema;
        let h=|slot|StableRowHandle{slot,generation:0};
        let row=|i:usize,tag:usize|vec![Value::I64((i%3) as i64),Value::Seq(match tag%4{0=>vec![],1=>vec![Value::Option(None)],2=>vec![Value::Option(Some(kernel_model::PayloadBox::new(Value::Text("A".into()))))],_=>vec![Value::Option(Some(kernel_model::PayloadBox::new(Value::Text("a".into()))))]}.into())];
        let join=|l,r,lc,rc|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:int};
        let joined=join(join(RelExpr::Scan(left),RelExpr::Scan(right),0,0),RelExpr::Scan(third),2,0);
        let filtered=RelExpr::FilterEqColumns{input:Box::new(joined),left_column:1,right_column:5,equivalence:seq};
        let constant=row(0,2)[1].clone();
        let filtered=RelExpr::FilterEqConst{input:Box::new(filtered),column:1,value:constant.clone(),equivalence:seq};
        let filtered=RelExpr::FilterOrderConst{input:Box::new(filtered),column:3,value:constant.clone(),ordering:seq_order,comparison:OrderComparison::GreaterOrEqual};
        let queries=[RelExpr::Group{input:Box::new(filtered.clone()),group_columns:vec![1,3],group_equivalences:vec![seq,seq],aggregate:AggregateSpec::Count{result_equivalence:int}},RelExpr::Distinct{input:Box::new(RelExpr::Project{input:Box::new(filtered),columns:vec![1,5,3]}),column_equivalences:vec![seq,seq,seq]}];
        let actual=|g:&OrderedOccurrenceGraph1105|g.occurrences().map(|e|e.row.as_ref().clone()).collect::<Vec<_>>();
        let mut comparisons=0;
        for query in queries{
            let program=Arc::new(RelDifferentialProgram::compile(&query,&context,&registry).unwrap());assert!(OrderedOccurrenceGraph1105::projected_tree_bootstrap1216(&program).unwrap());
            let oracle=|data:&[Vec<Row>;3]|{
                let mut joined=Vec::new();for a in &data[0]{for b in &data[1]{for c in &data[2]{if a[0]==b[0]&&b[0]==c[0]&&registry.equivalent(&context,seq,&a[1],&c[1]).unwrap()&&registry.equivalent(&context,seq,&a[1],&constant).unwrap()&&registry.compare(&context,seq_order,&b[1],&constant).unwrap().is_ge(){joined.push(a.iter().chain(b).chain(c).cloned().collect::<Row>());}}}}
                match &query{RelExpr::Group{group_columns,group_equivalences,aggregate,..}=>crate::group_relation_value(RelationValue::Bag(joined),group_columns,group_equivalences,aggregate,&context,&registry).unwrap().into_rows(),RelExpr::Distinct{input,column_equivalences}=>{let RelExpr::Project{columns,..}=input.as_ref()else{unreachable!()};crate::distinct_rows(joined.into_iter().map(|r|columns.iter().map(|&i|r[i].clone()).collect()).collect(),column_equivalences,&context,&registry).unwrap()},_=>unreachable!()}
            };
            let model=|data:&[Vec<Row>;3]|{let mut m=FiniteModel::default();for (&id,rows) in ids.iter().zip(data){m.relations.insert(id,rows.clone());}m};
            for seed in 0..128usize{
                let mut data=std::array::from_fn::<_,3,_>(|r|(0..(seed+r*3)%7).map(|i|row(i+seed+r,i+seed*(r+1))).collect::<Vec<_>>());
                let inputs=ids.into_iter().zip(data.iter().map(|v|v.iter().cloned().enumerate().map(|(i,r)|(h(i),r)).collect())).collect::<BTreeMap<_,_>>();
                let g=OrderedOccurrenceGraph1105::build(program.clone(),&inputs,&registry,&mut OccurrenceWork1105::new(1_048_576)).unwrap().unwrap();let expected=oracle(&data);assert_eq!(actual(&g),expected);assert_eq!(query.evaluate(&model(&data),&context,&registry).unwrap().into_rows(),expected);comparisons+=1;
                let mut changes=PersistentOrdMap::default();for (i,&id) in ids.iter().enumerate(){let before=data[i].first().cloned();let after=if before.is_some()&&(seed+i)%3==0{None}else{Some(row(seed+i+1,seed+2*i+1))};match (&before,&after){(Some(_),Some(v))=>data[i][0]=v.clone(),(Some(_),None)=>{data[i].remove(0);},(None,Some(v))=>data[i].push(v.clone()),_=>unreachable!()};changes.insert(id,vec![ScanOccurrenceChange1105{handle:h(0),before,after}]);}
                let (next,_)=g.advance(&changes,&registry,&mut OccurrenceWork1105::new(1_048_576)).unwrap();let expected_next=oracle(&data);assert_eq!(actual(&next),expected_next);assert_eq!(query.evaluate(&model(&data),&context,&registry).unwrap().into_rows(),expected_next);assert_eq!(actual(&g),expected);comparisons+=1;
            }
        }
        println!("CONT1229_TYPED_LOCAL comparisons={comparisons} PASS");
    }

    #[test]
    fn cont1218_conditioned_tree_oracle(){
        let (mut context,mut registry,text,left,right)=setup();let third=SemanticId::new(121803);let int=SemanticId::new(101);let float=SemanticId::new(121804);let order=SemanticId::new(121805);
        context.environment.pin_module(float,registry.install_equivalence(EquivalenceModule::F64Bitwise));context.environment.pin_module(order,registry.install_ordering(OrderingModule::I64Ascending));
        let relations=[left,right,third];let mut schema=Schema::new(context.schema.revision);
        for id in relations{schema.define_relation(RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::Text),TypeExpr::Scalar(ScalarType::I64),TypeExpr::Scalar(ScalarType::I64),TypeExpr::Scalar(ScalarType::F64)],semantics:RelationSemantics::Bag{column_equivalences:vec![text,int,int,float]}}).unwrap();}context.schema=schema;
        let h=|slot|StableRowHandle{slot,generation:0};let row=|s:&str,j:i64,k:i64,v:f64|vec![Value::Text(s.into()),Value::I64(j),Value::I64(k),Value::F64Bits(v.to_bits())];
        let join=|l,r,lc,rc,e|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:e};
        let equality=|input,l,r,e|RelExpr::FilterEqColumns{input:Box::new(input),left_column:l,right_column:r,equivalence:e};
        let actual=|g:&OrderedOccurrenceGraph1105|g.occurrences().map(|e|e.row.as_ref().clone()).collect::<Vec<_>>();
        let project=vec![8,2,10,5,6,0,3,7,11,1,4,9];
        let make_tree=|association:bool,extra_crossing:bool|{
            let inner=if association{join(RelExpr::Scan(left),join(RelExpr::Scan(right),RelExpr::Scan(third),1,1,int),0,0,text)}else{
                let a=join(RelExpr::Scan(left),RelExpr::Scan(right),0,0,text);
                let a=RelExpr::Project{input:Box::new(a),columns:vec![4,1,2,3,0,5,6,7]};
                // Restore original column layout after testing an interior projection.
                let a=RelExpr::Project{input:Box::new(a),columns:vec![4,1,2,3,0,5,6,7]};
                join(a,RelExpr::Scan(third),5,1,int)
            };
            let inner=RelExpr::Project{input:Box::new(inner),columns:project.clone()};
            let filtered=RelExpr::FilterEqConst{input:Box::new(inner),column:5,value:Value::Text("a".into()),equivalence:text};
            let filtered=equality(filtered,3,4,int);
            let filtered=RelExpr::FilterOrderConst{input:Box::new(filtered),column:1,value:Value::I64(0),ordering:order,comparison:OrderComparison::GreaterOrEqual};
            let filtered=equality(filtered,1,2,int);
            if extra_crossing{equality(filtered,9,11,int)}else{filtered}
        };
        let explicit=|data:&[Vec<Row>;3],extra:bool|{
            let mut rows=Vec::new();
            for a in &data[0]{for b in &data[1]{for c in &data[2]{
                let ta=match &a[0]{Value::Text(s)=>s.to_ascii_lowercase(),_=>unreachable!()};let tb=match &b[0]{Value::Text(s)=>s.to_ascii_lowercase(),_=>unreachable!()};
                let Value::I64(ak)=a[2]else{unreachable!()};
                if ta!="a"||ta!=tb||b[1]!=c[1]||b[1]!=b[2]||ak<0||a[2]!=c[2]||extra&&a[1]!=c[1]{continue;}
                let joined=a.iter().chain(b).chain(c).cloned().collect::<Vec<_>>();rows.push(project.iter().map(|&i|joined[i].clone()).collect::<Row>());
            }}}rows
        };
        let mut comparisons=0;
        for association in [false,true]{for extra in [false,true]{
            let tree=make_tree(association,extra);
            let mut cases=Vec::new();for columns in [vec![],vec![5,0,1],vec![0,5,0]]{
                let eqs=columns.iter().map(|&i|if i==1{int}else{text}).collect::<Vec<_>>();
                for measure in [None,Some(6),Some(7),Some(8)]{
                    cases.push(RelExpr::Group{input:Box::new(tree.clone()),group_columns:columns.clone(),group_equivalences:eqs.clone(),aggregate:measure.map_or(AggregateSpec::Count{result_equivalence:int},|value_column|AggregateSpec::ExactF64Sum{value_column,result_equivalence:float})});
                }
                cases.push(RelExpr::Distinct{input:Box::new(RelExpr::Project{input:Box::new(tree.clone()),columns:columns.clone()}),column_equivalences:eqs});
            }
            for query in cases{
                let oracle=|data:&[Vec<Row>;3]|{
                    let input=explicit(data,extra);
                    match &query{
                        RelExpr::Group{group_columns,group_equivalences,aggregate,..}=>crate::group_relation_value(RelationValue::Bag(input),group_columns,group_equivalences,aggregate,&context,&registry).unwrap().into_rows(),
                        RelExpr::Distinct{input:projection,column_equivalences}=>{let RelExpr::Project{columns,..}=projection.as_ref()else{unreachable!()};crate::distinct_rows(input.into_iter().map(|r|columns.iter().map(|&i|r[i].clone()).collect()).collect(),column_equivalences,&context,&registry).unwrap()},
                        _=>unreachable!(),
                    }
                };
                let program=Arc::new(RelDifferentialProgram::compile(&query,&context,&registry).unwrap());assert!(OrderedOccurrenceGraph1105::projected_tree_bootstrap1216(&program).unwrap());let admission=OccurrenceAdmissionPlan1107::compile(&program).unwrap().unwrap();
                for seed in 0..32usize{
                    let mut data=std::array::from_fn::<_,3,_>(|r|(0..(seed+r*3)%6).map(|i|row(if (seed+i+r)%4==0{"B"}else if i%2==0{"A"}else{"a"},((seed+i+r)%3)as i64,((seed+i*3+r)%4)as i64-1,[1e16,1.,-1e16,2.][(seed+i+r)%4])).collect::<Vec<_>>());
                    let make_model=|data:&[Vec<Row>;3]|{let mut model=FiniteModel::default();for (&r,rows) in relations.iter().zip(data){model.relations.insert(r,rows.clone());}model};
                    let inputs=relations.into_iter().zip(data.iter().map(|v|v.iter().cloned().enumerate().map(|(i,r)|(h(i),r)).collect())).collect::<BTreeMap<_,_>>();
                    let graph=OrderedOccurrenceGraph1105::build(program.clone(),&inputs,&registry,&mut OccurrenceWork1105::new(1_048_576)).unwrap().unwrap();
                    let expected=oracle(&data);assert_eq!(actual(&graph),expected,"bootstrap {query:?} seed={seed}");assert_eq!(query.evaluate(&make_model(&data),&context,&registry).unwrap().into_rows(),expected);comparisons+=1;
                    let mut changes=PersistentOrdMap::default();let mut counts=BTreeMap::new();let mut sizes=BTreeMap::new();
                    for (i,&r) in relations.iter().enumerate(){let n=data[i].len();let before=data[i].first().cloned();let after=if n!=0&&(seed+i)%3==0{None}else{Some(row("a",1,(seed%3)as i64,3.))};
                        match (&before,&after){(Some(_),Some(v))=>data[i][0]=v.clone(),(Some(_),None)=>{data[i].remove(0);},(None,Some(v))=>data[i].push(v.clone()),_=>unreachable!()}
                        counts.insert(r,n.max(data[i].len()));sizes.insert(r,1);changes.insert(r,vec![ScanOccurrenceChange1105{handle:h(0),before,after}]);
                    }
                    let cap=admission.bound(&counts,&sizes).unwrap();let mut work=OccurrenceWork1105::new(cap.work);let (next,d)=graph.advance(&changes,&registry,&mut work).unwrap();let expected_next=oracle(&data);assert!(d.len()<=cap.output);assert_eq!(actual(&next),expected_next,"signed {query:?} seed={seed}");assert_eq!(query.evaluate(&make_model(&data),&context,&registry).unwrap().into_rows(),expected_next);assert_eq!(actual(&graph),expected);comparisons+=1;
                }
            }
        }}
        let n=4096usize;let tree=make_tree(false,false);let query=RelExpr::Group{input:Box::new(tree),group_columns:vec![],group_equivalences:vec![],aggregate:AggregateSpec::Count{result_equivalence:int}};
        let program=Arc::new(RelDifferentialProgram::compile(&query,&context,&registry).unwrap());assert!(OrderedOccurrenceGraph1105::projected_tree_bootstrap1216(&program).unwrap());
        let inputs=relations.into_iter().enumerate().map(|(r,id)|(id,(0..n).map(|i|(h(i),row(if i==0{"A"}else{"a"},1,if r==1{1}else{i as i64},1.))).collect::<Vec<_>>())).collect::<BTreeMap<_,_>>();
        let mut work=OccurrenceWork1105::new(1_048_576);let graph=OrderedOccurrenceGraph1105::build(program,&inputs,&registry,&mut work).unwrap().unwrap();let bootstrap=work.used();assert_eq!(actual(&graph),vec![vec![Value::I64((n*n)as i64)]]);
        let mut model=FiniteModel::default();for (&r,rows) in &inputs{model.relations.insert(r,rows.iter().map(|(_,r)|r.clone()).collect());}assert_eq!(query.evaluate(&model,&context,&registry).unwrap().into_rows(),actual(&graph));
        let mut work=OccurrenceWork1105::new(128);let (next,d)=graph.advance(&PersistentOrdMap::from_iter([(left,vec![ScanOccurrenceChange1105{handle:h(n),before:None,after:Some(row("a",1,17,1.))}])]),&registry,&mut work).unwrap();assert_eq!(d.len(),1);assert_eq!(actual(&next),vec![vec![Value::I64(((n+1)*n)as i64)]]);assert_eq!(actual(&graph),vec![vec![Value::I64((n*n)as i64)]]);
        let sum_query=RelExpr::Group{input:Box::new(make_tree(false,false)),group_columns:vec![],group_equivalences:vec![],aggregate:AggregateSpec::ExactF64Sum{value_column:6,result_equivalence:float}};
        let plan=Arc::new(RelDifferentialProgram::compile(&sum_query,&context,&registry).unwrap());
        let dormant=[vec![row("A",1,0,2.),row("a",1,99,f64::INFINITY)],vec![row("A",1,1,1.)],vec![row("a",1,0,3.)]];
        let inputs=relations.into_iter().zip(dormant.iter().map(|rows|rows.iter().cloned().enumerate().map(|(i,r)|(h(i),r)).collect())).collect::<BTreeMap<_,_>>();
        let g=OrderedOccurrenceGraph1105::build(plan,&inputs,&registry,&mut OccurrenceWork1105::new(1_048_576)).unwrap().unwrap();
        let mut model=FiniteModel::default();for (&r,rows) in &inputs{model.relations.insert(r,rows.iter().map(|(_,r)|r.clone()).collect());}
        let expected=vec![vec![Value::F64Bits(2f64.to_bits())]];assert_eq!(actual(&g),expected);assert_eq!(sum_query.evaluate(&model,&context,&registry).unwrap().into_rows(),expected);
        let activates=row("a",1,99,1.);let change=PersistentOrdMap::from_iter([(third,vec![ScanOccurrenceChange1105{handle:h(1),before:None,after:Some(activates.clone())}])]);
        assert!(matches!(g.advance(&change,&registry,&mut OccurrenceWork1105::new(1_048_576)),Err(RelQueryError::Aggregate(kernel_aggregate::AggregateError::NonFiniteInput))));
        model.relations.get_mut(&third).unwrap().push(activates);assert!(matches!(sum_query.evaluate(&model,&context,&registry),Err(RelQueryError::Aggregate(kernel_aggregate::AggregateError::NonFiniteInput))));assert_eq!(actual(&g),expected);
        println!("CONT1218_DORMANT_NONFINITE exact_crossing_activation=true pinned=true PASS");
        println!("CONT1218_CONDITIONED_TREE finite_signed={comparisons} prefilter_mass={} accepted_mass={} bootstrap={bootstrap} edit={} PASS",n.pow(3),n*n,work.used());
    }

    #[test]
    fn cont1217_tree_quotient_oracle(){
        let (mut context,registry,eq,left,right)=setup();let third=SemanticId::new(121703);let int=SemanticId::new(101);
        let relations=[left,right,third];let h=|slot|StableRowHandle{slot,generation:0};
        let row=|s:&str,i:i64|vec![Value::Text(s.into()),Value::I64(i)];
        let join=|l,r,lc,rc,e|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:e};
        let actual=|g:&OrderedOccurrenceGraph1105|g.occurrences().map(|e|e.row.as_ref().clone()).collect::<Vec<_>>();
        let mut comparisons=0;
        for set in [false,true]{
            let mut schema=Schema::new(context.schema.revision);
            for id in relations{let eqs=vec![eq,int];schema.define_relation(RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::Text),TypeExpr::Scalar(ScalarType::I64)],semantics:if set{RelationSemantics::Set{column_equivalences:eqs}}else{RelationSemantics::Bag{column_equivalences:eqs}}}).unwrap();}context.schema=schema;
            let trees=[join(join(RelExpr::Scan(left),RelExpr::Scan(right),0,0,eq),RelExpr::Scan(third),3,1,int),join(RelExpr::Scan(left),join(RelExpr::Scan(right),RelExpr::Scan(third),1,1,int),0,0,eq)];
            for tree in trees{for columns in [vec![],vec![0],vec![4,1,2,4],vec![0,1,2,3,4,5]]{
                let eqs=columns.iter().map(|c|if c%2==0{eq}else{int}).collect::<Vec<_>>();
                let project=RelExpr::Project{input:Box::new(tree.clone()),columns:columns.clone()};
                let q=if set{project}else{RelExpr::Distinct{input:Box::new(project),column_equivalences:eqs.clone()}};
                let plan=Arc::new(RelDifferentialProgram::compile(&q,&context,&registry).unwrap());assert!(OrderedOccurrenceGraph1105::projected_tree_bootstrap1216(&plan).unwrap());
                let admission=OccurrenceAdmissionPlan1107::compile(&plan).unwrap().unwrap();
                let oracle=|rows:&[Vec<Row>;3]|{
                    let mut model=FiniteModel::default();for (&r,rows) in relations.iter().zip(rows){model.relations.insert(r,rows.clone());}
                    let joined=tree.evaluate(&model,&context,&registry).unwrap().into_rows();
                    let projected=joined.iter().map(|r|crate::project_row(r,&columns).unwrap()).collect();
                    let expected=crate::distinct_rows(projected,&eqs,&context,&registry).unwrap();
                    assert_eq!(q.evaluate(&model,&context,&registry).unwrap().into_rows(),expected);expected
                };
                for seed in 0..64usize{
                    let mut rows=std::array::from_fn::<_,3,_>(|r|(0..(seed+r*3)%5).map(|i|row(if (seed+i+r)%3==0{"B"}else if i%2==0{"A"}else{"a"},if set{i as i64}else{((seed+i*3+r*5)%4) as i64})).collect::<Vec<_>>());
                    let inputs=relations.into_iter().zip(rows.iter().map(|v|v.iter().cloned().enumerate().map(|(i,r)|(h(i),r)).collect())).collect::<BTreeMap<_,_>>();
                    let g=OrderedOccurrenceGraph1105::build(plan.clone(),&inputs,&registry,&mut OccurrenceWork1105::new(1_048_576)).unwrap().unwrap();let expected=oracle(&rows);assert_eq!(actual(&g),expected);comparisons+=1;
                    let mut changes=PersistentOrdMap::default();let mut counts=BTreeMap::new();let mut sizes=BTreeMap::new();
                    for (i,&r) in relations.iter().enumerate(){let n=rows[i].len();let before=rows[i].first().cloned();let after=if n!=0&&(seed+i)%3==0{None}else{Some(row("a",0))};
                        match (&before,&after){(Some(_),Some(v))=>rows[i][0]=v.clone(),(Some(_),None)=>{rows[i].remove(0);},(None,Some(v))=>rows[i].push(v.clone()),_=>unreachable!()}
                        counts.insert(r,n.max(rows[i].len()));sizes.insert(r,1);changes.insert(r,vec![ScanOccurrenceChange1105{handle:h(0),before,after}]);
                    }
                    let cap=admission.bound(&counts,&sizes).unwrap();let mut work=OccurrenceWork1105::new(cap.work);let (next,d)=g.advance(&changes,&registry,&mut work).unwrap();assert!(d.len()<=cap.output);assert_eq!(actual(&next),oracle(&rows));assert_eq!(actual(&g),expected);comparisons+=1;
                }
            }}
        }
        // 4096^6 > i64::MAX. No Count is evaluated for the existential quotient.
        let mut schema=Schema::new(context.schema.revision);for id in relations{schema.define_relation(RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::Text),TypeExpr::Scalar(ScalarType::I64)],semantics:RelationSemantics::Bag{column_equivalences:vec![eq,int]}}).unwrap();}context.schema=schema;
        let n=4096usize;let mut tree=RelExpr::Scan(left);for r in [right,third,left,right,third]{tree=join(tree,RelExpr::Scan(r),0,0,eq);}
        let q=RelExpr::Distinct{input:Box::new(RelExpr::Project{input:Box::new(tree),columns:vec![0,10]}),column_equivalences:vec![eq,eq]};
        let plan=Arc::new(RelDifferentialProgram::compile(&q,&context,&registry).unwrap());assert!(OrderedOccurrenceGraph1105::projected_tree_bootstrap1216(&plan).unwrap());
        let inputs=relations.into_iter().map(|r|(r,(0..n).map(|i|(h(i),row(if i==0{"A"}else{"a"},1))).collect::<Vec<_>>())).collect::<BTreeMap<_,_>>();
        let mut work=OccurrenceWork1105::new(1_048_576);let g=OrderedOccurrenceGraph1105::build(plan,&inputs,&registry,&mut work).unwrap().unwrap();let bootstrap=work.used();
        let mut model=FiniteModel::default();for (&r,rows) in &inputs{model.relations.insert(r,rows.iter().map(|(_,r)|r.clone()).collect());}
        let expected=vec![vec![Value::Text("A".into()),Value::Text("A".into())]];assert_eq!(actual(&g),expected);assert_eq!(q.evaluate(&model,&context,&registry).unwrap().into_rows(),expected);
        let mut work=OccurrenceWork1105::new(1024);let (next,d)=g.advance(&PersistentOrdMap::from_iter([(left,vec![ScanOccurrenceChange1105{handle:h(n),before:None,after:Some(row("a",1))}])]),&registry,&mut work).unwrap();assert!(d.is_empty());assert_eq!(actual(&next),expected);let insert=work.used();
        let mut work=OccurrenceWork1105::new(1024);let (next,d)=next.advance(&PersistentOrdMap::from_iter([(left,vec![ScanOccurrenceChange1105{handle:h(0),before:Some(row("A",1)),after:None}])]),&registry,&mut work).unwrap();assert_eq!(d.len(),1);assert_eq!(actual(&next),vec![vec![Value::Text("a".into()),Value::Text("A".into())]]);assert_eq!(actual(&g),expected);
        println!("CONT1217_QUOTIENT finite_signed={comparisons} logical_mass={} bootstrap={bootstrap} duplicate_insert={insert} first_delete={} PASS",(n as u128).pow(6),work.used());
    }

    #[test]
    fn cont1220_anti_projected_support_oracle(){
        let (mut context,registry,eq,left,a)=setup();let b=SemanticId::new(122003);let gate=SemanticId::new(122004);let other=SemanticId::new(122005);let int=SemanticId::new(101);
        let relations=[left,a,b,gate,other];let mut schema=Schema::new(context.schema.revision);
        for id in relations{schema.define_relation(RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::Text),TypeExpr::Scalar(ScalarType::I64)],semantics:RelationSemantics::Bag{column_equivalences:vec![eq,int]}}).unwrap();}context.schema=schema;
        let join=|l,r,lc,rc|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:eq};
        let project=|input,columns|RelExpr::Project{input:Box::new(input),columns};
        let branch=project(join(join(join(RelExpr::Scan(a),RelExpr::Scan(b),0,0),RelExpr::Scan(a),2,0),RelExpr::Scan(gate),4,0),vec![7,6]);
        let union=RelExpr::Union{left:Box::new(branch.clone()),right:Box::new(project(RelExpr::Scan(other),vec![1,0]))};
        let anti=|l,r,c|RelExpr::AntiJoin{left:Box::new(l),right:Box::new(r),left_column:0,right_column:c,equivalence:eq};
        let set=RelExpr::Distinct{input:Box::new(RelExpr::Scan(left)),column_equivalences:vec![eq,int]};
        let queries=[anti(RelExpr::Scan(left),branch.clone(),1),anti(RelExpr::Scan(left),project(union.clone(),vec![1,0]),0),anti(set,project(union,vec![1,0]),0)];
        let plans=queries.iter().map(|q|Arc::new(RelDifferentialProgram::compile(q,&context,&registry).unwrap())).collect::<Vec<_>>();
        for p in &plans{assert!(OrderedOccurrenceGraph1105::projected_tree_bootstrap1216(p).unwrap());}
        let h=|i|StableRowHandle{slot:i,generation:0};let row=|s:&str,i|vec![Value::Text(s.into()),Value::I64(i)];
        let key=|r:&Row|match &r[0]{Value::Text(s)=>s.to_ascii_lowercase(),_=>panic!("fixture")};
        let actual=|g:&OrderedOccurrenceGraph1105|g.occurrences().map(|e|e.row.as_ref().clone()).collect::<Vec<_>>();
        let expected=|data:&[Vec<(StableRowHandle,Row)>;5],variant:usize|{
            let mut blocked=BTreeSet::new();for (_,r) in &data[3]{let k=key(r);if data[1].iter().any(|(_,v)|key(v)==k)&&data[2].iter().any(|(_,v)|key(v)==k){blocked.insert(k);}}
            if variant!=0{blocked.extend(data[4].iter().map(|(_,r)|key(r)));}
            let mut seen=BTreeSet::new();data[0].iter().filter(|(_,r)|!blocked.contains(&key(r))&&(variant!=2||seen.insert((key(r),match r[1]{Value::I64(i)=>i,_=>panic!("fixture")})))).map(|(_,r)|r.clone()).collect::<Vec<_>>()
        };
        let model=|data:&[Vec<(StableRowHandle,Row)>;5]|{let mut model=FiniteModel::default();for (&r,rows) in relations.iter().zip(data){model.relations.insert(r,rows.iter().map(|(_,r)|r.clone()).collect());}model};
        let inputs=|data:&[Vec<(StableRowHandle,Row)>;5]|relations.into_iter().zip(data.iter().cloned()).collect::<BTreeMap<_,_>>();
        let check=|data:&[Vec<(StableRowHandle,Row)>;5],graphs:&[OrderedOccurrenceGraph1105]|{
            let model=model(data);for (i,(q,g)) in queries.iter().zip(graphs).enumerate(){let want=expected(data,i);assert_eq!(actual(g),want);assert_eq!(q.evaluate(&model,&context,&registry).unwrap().into_rows(),want);if i==2{let (value,_)=q.prepare(&context,&registry).unwrap().evaluate_with_occurrence_certificate(&model,&context,&registry).unwrap();let RelExpr::AntiJoin{left,..}=q else{panic!("fixture")};let (left,_)=left.prepare(&context,&registry).unwrap().evaluate_with_occurrence_certificate(&model,&context,&registry).unwrap();let wanted_keys=want.iter().map(|r|canonical_row_key(r,&[eq,int],&context,&registry).unwrap()).collect::<BTreeSet<_>>();let certified=left.into_rows().into_iter().filter(|r|wanted_keys.contains(&canonical_row_key(r,&[eq,int],&context,&registry).unwrap())).collect::<Vec<_>>();assert_eq!(value.into_rows(),certified);}}
        };
        let mut comparisons=0;for seed in 0..96usize{
            let mut data:[Vec<_>;5]=std::array::from_fn(|r|(0..(seed>>(r%4))%4).map(|i|(h(i),row(["A","a","B","C"][(seed*3+r+i)%4],((seed+i)%2) as i64))).collect());
            let mut graphs=plans.iter().map(|p|OrderedOccurrenceGraph1105::build(p.clone(),&inputs(&data),&registry,&mut OccurrenceWork1105::new(65536)).unwrap().unwrap()).collect::<Vec<_>>();check(&data,&graphs);comparisons+=3;
            for step in 0..6{let role=(seed+step)%5;let change=if (seed+step)%3==0&&!data[role].is_empty(){let (handle,before)=data[role].remove(0);ScanOccurrenceChange1105{handle,before:Some(before),after:None}}else if (seed+step)%3==1&&!data[role].is_empty(){let (handle,old)=&mut data[role][0];let before=old.clone();*old=row(["a","B","C"][(seed+step)%3],step as i64);ScanOccurrenceChange1105{handle:*handle,before:Some(before),after:Some(old.clone())}}else{let handle=h(10+step);let after=row(["A","b","c"][(seed+step)%3],step as i64);data[role].push((handle,after.clone()));ScanOccurrenceChange1105{handle,before:None,after:Some(after)}};
                let changes=PersistentOrdMap::from_iter([(relations[role],vec![change])]);for g in &mut graphs{*g=g.advance(&changes,&registry,&mut OccurrenceWork1105::new(65536)).unwrap().0;}check(&data,&graphs);comparisons+=3;
            }
        }
        let n=4096usize;let mut data=[vec![(h(0),row("A",1)),(h(1),row("a",1)),(h(2),row("B",2)),(h(3),row("C",3))],(0..n).map(|i|(h(i),row(if i==0{"A"}else{"a"},1))).collect(),(0..n).map(|i|(h(i),row("a",2))).collect(),vec![(h(0),row("a",3))],vec![(h(0),row("A",4))]];
        let mut work=OccurrenceWork1105::new(1_048_576);let graph=OrderedOccurrenceGraph1105::build(plans[1].clone(),&inputs(&data),&registry,&mut work).unwrap().unwrap();let bootstrap=work.used();assert_eq!(actual(&graph),expected(&data,1));assert_eq!(queries[1].evaluate(&model(&data),&context,&registry).unwrap().into_rows(),expected(&data,1));
        let pinned=graph.occurrences().cloned().collect::<Vec<_>>();let (handle,before)=data[3].remove(0);let mut work=OccurrenceWork1105::new(65536);let (next,d)=graph.advance(&PersistentOrdMap::from_iter([(gate,vec![ScanOccurrenceChange1105{handle,before:Some(before),after:None}])]),&registry,&mut work).unwrap();assert!(d.is_empty());let first=work.used();assert_eq!(actual(&next),expected(&data,1));
        let (handle,before)=data[4].remove(0);let mut work=OccurrenceWork1105::new(1024);let (next,d)=next.advance(&PersistentOrdMap::from_iter([(other,vec![ScanOccurrenceChange1105{handle,before:Some(before),after:None}])]),&registry,&mut work).unwrap();assert_eq!(d.len(),2);assert_eq!(actual(&next),expected(&data,1));assert_eq!(queries[1].evaluate(&model(&data),&context,&registry).unwrap().into_rows(),expected(&data,1));assert_eq!(graph.occurrences().cloned().collect::<Vec<_>>(),pinned);
        println!("CONT1220_ANTI_SUPPORT finite_signed={comparisons} logical_mass={} bootstrap={bootstrap} nonlast_gate_remove={first} last_union_witness_remove={} PASS",n.pow(3),work.used());
    }

    #[test]
    fn cont1220_projected_debt_oracle(){
        let (mut context,registry,eq,left,a)=setup();let b=SemanticId::new(122013);let gate=SemanticId::new(122014);let int=SemanticId::new(101);
        let relations=[left,a,b,gate];let mut schema=Schema::new(context.schema.revision);
        for id in relations{schema.define_relation(RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::Text),TypeExpr::Scalar(ScalarType::I64)],semantics:RelationSemantics::Bag{column_equivalences:vec![eq,int]}}).unwrap();}context.schema=schema;
        let join=|l,r|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:0,right_column:0,equivalence:eq};
        let project=|input,columns|RelExpr::Project{input:Box::new(input),columns};
        let mut tree=RelExpr::Scan(a);for r in [b,a,b,a,b,gate]{tree=join(tree,RelExpr::Scan(r));}
        let queries=[RelExpr::Difference{left:Box::new(RelExpr::Scan(left)),right:Box::new(project(tree.clone(),vec![0,1]))},RelExpr::Difference{left:Box::new(project(RelExpr::Scan(left),vec![])),right:Box::new(project(tree,vec![]))}];
        let plans=queries.iter().map(|q|Arc::new(RelDifferentialProgram::compile(q,&context,&registry).unwrap())).collect::<Vec<_>>();
        for p in &plans{assert!(OrderedOccurrenceGraph1105::projected_tree_bootstrap1216(p).unwrap());}
        let h=|i|StableRowHandle{slot:i,generation:0};let row=|s:&str,i|vec![Value::Text(s.into()),Value::I64(i)];
        let key=|r:&Row|match &r[0]{Value::Text(s)=>s.to_ascii_lowercase(),_=>panic!("fixture")};let value=|r:&Row|match r[1]{Value::I64(i)=>i,_=>panic!("fixture")};
        let actual=|g:&OrderedOccurrenceGraph1105|g.occurrences().map(|e|e.row.as_ref().clone()).collect::<Vec<_>>();
        // Independent formula counts each ordered first-role occurrence and
        // multiplies the remaining five roles and gate by matching key.
        let expected=|data:&[Vec<(StableRowHandle,Row)>;4],empty:bool|{
            let mut debt=BTreeMap::<(String,i64),u128>::new();let mut total=0u128;
            for (_,r) in &data[1]{let k=key(r);let ac=data[1].iter().filter(|(_,r)|key(r)==k).count() as u128;let bc=data[2].iter().filter(|(_,r)|key(r)==k).count() as u128;let gc=data[3].iter().filter(|(_,r)|key(r)==k).count() as u128;let count=ac.pow(2)*bc.pow(3)*gc;*debt.entry((k,value(r))).or_default()+=count;total+=count;}
            data[0].iter().filter_map(|(_,r)|if empty{if total>0{total-=1;None}else{Some(vec![])}}else{let c=debt.entry((key(r),value(r))).or_default();if *c>0{*c-=1;None}else{Some(r.clone())}}).collect::<Vec<_>>()
        };
        let model=|data:&[Vec<(StableRowHandle,Row)>;4]|{let mut model=FiniteModel::default();for (&r,rows) in relations.iter().zip(data){model.relations.insert(r,rows.iter().map(|(_,r)|r.clone()).collect());}model};
        let inputs=|data:&[Vec<(StableRowHandle,Row)>;4]|relations.into_iter().zip(data.iter().cloned()).collect::<BTreeMap<_,_>>();
        let check=|data:&[Vec<(StableRowHandle,Row)>;4],graphs:&[OrderedOccurrenceGraph1105]|{let model=model(data);for (i,(q,g)) in queries.iter().zip(graphs).enumerate(){let want=expected(data,i!=0);assert_eq!(actual(g),want);assert_eq!(q.evaluate(&model,&context,&registry).unwrap().into_rows(),want);}};
        let mut comparisons=0;for seed in 0..96usize{
            let mut data:[Vec<_>;4]=std::array::from_fn(|r|(0..(seed>>(r%4))%4).map(|i|(h(i),row(["A","a","B","C"][(seed*3+r+i)%4],((seed+i)%2) as i64))).collect());
            let mut graphs=plans.iter().map(|p|OrderedOccurrenceGraph1105::build(p.clone(),&inputs(&data),&registry,&mut OccurrenceWork1105::new(65536)).unwrap().unwrap()).collect::<Vec<_>>();check(&data,&graphs);comparisons+=2;
            for step in 0..6{let role=(seed+step)%4;let change=if (seed+step)%3==0&&!data[role].is_empty(){let (handle,before)=data[role].remove(0);ScanOccurrenceChange1105{handle,before:Some(before),after:None}}else if (seed+step)%3==1&&!data[role].is_empty(){let (handle,old)=&mut data[role][0];let before=old.clone();*old=row(["a","B","C"][(seed+step)%3],step as i64);ScanOccurrenceChange1105{handle:*handle,before:Some(before),after:Some(old.clone())}}else{let handle=h(10+step);let after=row(["A","b","c"][(seed+step)%3],step as i64);data[role].push((handle,after.clone()));ScanOccurrenceChange1105{handle,before:None,after:Some(after)}};
                let changes=PersistentOrdMap::from_iter([(relations[role],vec![change])]);for g in &mut graphs{*g=g.advance(&changes,&registry,&mut OccurrenceWork1105::new(65536)).unwrap().0;}check(&data,&graphs);comparisons+=2;
            }
        }
        let n=4096usize;let mut data=[vec![(h(0),row("A",1)),(h(1),row("a",1)),(h(2),row("B",2)),(h(3),row("b",2)),(h(4),row("B",2)),(h(5),row("C",3))],(0..n).map(|i|(h(i),row(if i==0{"A"}else{"a"},1))).collect(),(0..n).map(|i|(h(i),row("a",2))).collect(),vec![(h(0),row("a",3)),(h(1),row("b",4))]];
        data[1].push((h(n),row("B",2)));data[2].push((h(n),row("b",5)));
        let mut work=OccurrenceWork1105::new(1_048_576);let mut graphs=plans.iter().map(|p|OrderedOccurrenceGraph1105::build(p.clone(),&inputs(&data),&registry,&mut work).unwrap().unwrap()).collect::<Vec<_>>();let bootstrap=work.used();check(&data,&graphs);
        let pinned=graphs.clone();let original=graphs.iter().map(actual).collect::<Vec<_>>();let mut edit_work=Vec::new();
        for step in 0..4{let (role,change)=match step{
            0=>{let after=row("B",2);data[3].push((h(2),after.clone()));(3,ScanOccurrenceChange1105{handle:h(2),before:None,after:Some(after)})},
            1=>{let (handle,before)=data[3].remove(0);(3,ScanOccurrenceChange1105{handle,before:Some(before),after:None})},
            2=>{let after=row("B",2);data[0].push((h(6),after.clone()));(0,ScanOccurrenceChange1105{handle:h(6),before:None,after:Some(after)})},
            _=>{let (handle,before)=data[3].remove(0);(3,ScanOccurrenceChange1105{handle,before:Some(before),after:None})},
        };let mut work=OccurrenceWork1105::new(65536);let changes=PersistentOrdMap::from_iter([(relations[role],vec![change])]);for g in &mut graphs{*g=g.advance(&changes,&registry,&mut work).unwrap().0;}check(&data,&graphs);edit_work.push(work.used());}
        assert_eq!(pinned.iter().map(actual).collect::<Vec<_>>(),original);
        println!("CONT1220_PROJECTED_DEBT finite_signed={comparisons} logical_mass={} bootstrap={bootstrap} edits={edit_work:?} PASS",(n as u128).pow(6));
    }

    #[test]
    fn cont1221_composed_debt_oracle(){
        let (mut context,registry,eq,left,a)=setup();let b=SemanticId::new(122113);let g=SemanticId::new(122114);let h=SemanticId::new(122115);let extra=SemanticId::new(122116);let int=SemanticId::new(101);
        let relations=[left,a,b,g,h,extra];let mut schema=Schema::new(context.schema.revision);
        for id in relations{schema.define_relation(RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::Text),TypeExpr::Scalar(ScalarType::I64)],semantics:RelationSemantics::Bag{column_equivalences:vec![eq,int]}}).unwrap();}context.schema=schema;
        let join=|l,r|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:0,right_column:0,equivalence:eq};
        let project=|input,columns|RelExpr::Project{input:Box::new(input),columns};
        let union=|l,r|RelExpr::Union{left:Box::new(l),right:Box::new(r)};
        let diff=|l,r|RelExpr::Difference{left:Box::new(l),right:Box::new(r)};
        let huge=|gate|{let mut tree=RelExpr::Scan(a);for r in [b,a,b,a,b,gate]{tree=join(tree,RelExpr::Scan(r));}project(tree,vec![0,1])};
        let residual=diff(union(huge(g),RelExpr::Scan(extra)),huge(h));
        let shared=diff(union(huge(g),RelExpr::Scan(extra)),huge(g));
        let repeated=diff(union(huge(g),huge(g)),huge(g));
        let queries=[diff(RelExpr::Scan(left),residual.clone()),diff(project(RelExpr::Scan(left),vec![0]),project(residual.clone(),vec![0])),diff(project(RelExpr::Scan(left),vec![]),project(residual,vec![])),diff(RelExpr::Scan(left),shared),diff(RelExpr::Scan(left),repeated)];
        let plans=queries.iter().map(|q|Arc::new(RelDifferentialProgram::compile(q,&context,&registry).unwrap())).collect::<Vec<_>>();
        for plan in &plans{assert!(OrderedOccurrenceGraph1105::projected_tree_bootstrap1216(plan).unwrap());}
        let handle=|slot|StableRowHandle{slot,generation:0};let row=|s:&str,i|vec![Value::Text(s.into()),Value::I64(i)];
        let text=|r:&Row|match &r[0]{Value::Text(s)=>s.to_ascii_lowercase(),_=>panic!("fixture")};let value=|r:&Row|match r[1]{Value::I64(i)=>i,_=>panic!("fixture")};
        let actual=|g:&OrderedOccurrenceGraph1105|g.occurrences().map(|e|e.row.as_ref().clone()).collect::<Vec<_>>();
        // Independent formula in u128 on this fixture: each first role row
        // contributes the product of the other five same-key roles and gate.
        let expected=|data:&[Vec<(StableRowHandle,Row)>;6],projection:usize|{
            let mut l=BTreeMap::<(String,i64),u128>::new();let mut r=BTreeMap::<(String,i64),u128>::new();
            let counts=|rows:&[(StableRowHandle,Row)]|{let mut result=BTreeMap::<String,u128>::new();for (_,r) in rows{*result.entry(text(r)).or_default()+=1;}result};
            let counts=[counts(&data[1]),counts(&data[2]),counts(&data[3]),counts(&data[4])];
            for (_,v) in &data[1]{let k=text(v);let c=|i:usize|counts[i].get(&k).copied().unwrap_or(0);let mass=c(0).pow(2)*c(1).pow(3);*l.entry((k.clone(),value(v))).or_default()+=mass*c(2)*if projection==4{2}else{1};*r.entry((k.clone(),value(v))).or_default()+=mass*c(if projection>=3{2}else{3});}
            if projection!=4{for (_,v) in &data[5]{*l.entry((text(v),value(v))).or_default()+=1;}}
            let mut debt=BTreeMap::<(String,i64),u128>::new();let key=|s:String,i:i64|match projection{0|3|4=>(s,i),1=>(s,0),_=>(String::new(),0)};
            for ((s,i),m) in l{let residual=m.saturating_sub(r.get(&(s.clone(),i)).copied().unwrap_or(0));*debt.entry(key(s,i)).or_default()+=residual;}
            data[0].iter().filter_map(|(_,v)|{let debt=debt.entry(key(text(v),value(v))).or_default();if *debt>0{*debt-=1;None}else{Some(match projection{0|3|4=>v.clone(),1=>vec![v[0].clone()],_=>vec![]})}}).collect::<Vec<_>>()
        };
        let inputs=|data:&[Vec<(StableRowHandle,Row)>;6]|relations.into_iter().zip(data.iter().cloned()).collect::<BTreeMap<_,_>>();
        let check=|data:&[Vec<(StableRowHandle,Row)>;6],graphs:&[OrderedOccurrenceGraph1105]|{let mut model=FiniteModel::default();for (&r,rows) in relations.iter().zip(data){model.relations.insert(r,rows.iter().map(|(_,r)|r.clone()).collect());}for (i,(q,g)) in queries.iter().zip(graphs).enumerate(){let want=expected(data,i);assert_eq!(actual(g),want,"signed {i}");assert_eq!(q.evaluate(&model,&context,&registry).unwrap().into_rows(),want,"cold {i}");}};
        let mut comparisons=0;for seed in 0..96usize{
            let mut data:[Vec<_>;6]=std::array::from_fn(|r|(0..(seed>>(r%4))%4).map(|i|(handle(i),row(["A","a","B","C"][(seed*3+r+i)%4],((seed+i)%2) as i64))).collect());
            let mut graphs=plans.iter().map(|p|OrderedOccurrenceGraph1105::build(p.clone(),&inputs(&data),&registry,&mut OccurrenceWork1105::new(65536)).unwrap().unwrap()).collect::<Vec<_>>();check(&data,&graphs);comparisons+=queries.len();
            for step in 0..6{let role=(seed+step)%6;let change=if (seed+step)%3==0&&!data[role].is_empty(){let (handle,before)=data[role].remove(0);ScanOccurrenceChange1105{handle,before:Some(before),after:None}}else if (seed+step)%3==1&&!data[role].is_empty(){let (handle,old)=&mut data[role][0];let before=old.clone();*old=row(["a","B","C"][(seed+step)%3],step as i64);ScanOccurrenceChange1105{handle:*handle,before:Some(before),after:Some(old.clone())}}else{let handle=handle(10+step);let after=row(["A","b","c"][(seed+step)%3],step as i64);data[role].push((handle,after.clone()));ScanOccurrenceChange1105{handle,before:None,after:Some(after)}};
                let changes=PersistentOrdMap::from_iter([(relations[role],vec![change])]);for graph in &mut graphs{let mut work=OccurrenceWork1105::new(65536);*graph=graph.advance(&changes,&registry,&mut work).unwrap().0;}check(&data,&graphs);comparisons+=queries.len();
            }
        }
        let n=4096usize;let mut data=[vec![(handle(0),row("A",1)),(handle(1),row("a",1)),(handle(2),row("A",2)),(handle(3),row("a",2)),(handle(4),row("B",2)),(handle(5),row("C",3))],(0..n).map(|i|(handle(i),row(if i==0{"A"}else{"a"},if i==0{2}else{1}))).collect(),(0..n).map(|i|(handle(i),row("a",2))).collect(),vec![(handle(0),row("a",3))],vec![(handle(0),row("A",4))],vec![(handle(0),row("a",1)),(handle(1),row("A",2)),(handle(2),row("b",2))]];
        let mut graphs=Vec::new();let mut boot=Vec::new();for plan in &plans{let mut work=OccurrenceWork1105::new(1_048_576);graphs.push(OrderedOccurrenceGraph1105::build(plan.clone(),&inputs(&data),&registry,&mut work).unwrap().unwrap());boot.push(work.used());}
        check(&data,&graphs);assert_eq!(actual(&graphs[0]),vec![row("a",1),row("a",2),row("C",3)]);
        let owners=graphs.iter().map(|g|g.test_debt_tree_owners1221()).collect::<Vec<_>>();assert_eq!(owners,[2,2,2,1,1]);assert!(boot[3]*3<boot[0]*2 && boot[4]*3<boot[0]*2);
        let pinned=graphs.clone();let original=graphs.iter().map(actual).collect::<Vec<_>>();let mut edits=Vec::new();
        // Same enormous mass on both branches, excess right mass, excess left
        // mass, then simultaneous edits restoring exact cancellation.
        for step in 0..5{let changes=match step{
            0=>{let v=row("a",5);data[4].push((handle(1),v.clone()));PersistentOrdMap::from_iter([(h,vec![ScanOccurrenceChange1105{handle:handle(1),before:None,after:Some(v)}])])},
            1=>{let (handle,before)=data[4].remove(1);PersistentOrdMap::from_iter([(h,vec![ScanOccurrenceChange1105{handle,before:Some(before),after:None}])])},
            2=>{let v=row("A",7);data[3].push((handle(1),v.clone()));PersistentOrdMap::from_iter([(g,vec![ScanOccurrenceChange1105{handle:handle(1),before:None,after:Some(v)}])])},
            3=>{let (handle,before)=data[3].remove(1);PersistentOrdMap::from_iter([(g,vec![ScanOccurrenceChange1105{handle,before:Some(before),after:None}])])},
            _=>{let (old_handle,before)=data[5].remove(0);let v=row("a",2);data[5].push((handle(9),v.clone()));PersistentOrdMap::from_iter([(extra,vec![ScanOccurrenceChange1105{handle:old_handle,before:Some(before),after:None},ScanOccurrenceChange1105{handle:handle(9),before:None,after:Some(v)}])])},
        };let mut used=Vec::new();for graph in &mut graphs{let mut work=OccurrenceWork1105::new(65536);*graph=graph.advance(&changes,&registry,&mut work).unwrap().0;used.push(work.used());}check(&data,&graphs);edits.push(used);}
        assert_eq!(pinned.iter().map(actual).collect::<Vec<_>>(),original);
        println!("CONT1221_COMPOSED_DEBT comparisons={comparisons} logical_mass={} bootstrap={boot:?} owners={owners:?} edits={edits:?} PASS",(n as u128).pow(6));
    }

    #[test]
    fn cont1230_rank_suffix_oracle(){
        let (mut context,registry,eq,a,b)=setup();let c=SemanticId::new(1230001);let d=SemanticId::new(1230002);let int=SemanticId::new(101);
        let relations=[a,b,c,d];let mut schema=Schema::new(context.schema.revision);
        for id in relations{schema.define_relation(RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::Text),TypeExpr::Scalar(ScalarType::I64)],semantics:RelationSemantics::Bag{column_equivalences:vec![eq,int]}}).unwrap();}context.schema=schema;
        let pair=|a,b|RelExpr::Project{input:Box::new(RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:0,right_column:0,equivalence:eq}),columns:vec![0,1]};
        let query=RelExpr::Difference{left:Box::new(pair(a,b)),right:Box::new(pair(c,d))};let plan=Arc::new(RelDifferentialProgram::compile(&query,&context,&registry).unwrap());
        let h=|slot|StableRowHandle{slot,generation:0};let row=|s:&str,i|vec![Value::Text(s.into()),Value::I64(i)];
        let text=|r:&Row|match &r[0]{Value::Text(s)=>s.to_ascii_lowercase(),_=>panic!("fixture")};let value=|r:&Row|match r[1]{Value::I64(i)=>i,_=>panic!("fixture")};
        let expected=|data:&[Vec<(StableRowHandle,Row)>;4]|{
            let mut debt=BTreeMap::<(String,i64),usize>::new();for (_,r) in &data[2]{for (_,s) in &data[3]{if text(r)==text(s){*debt.entry((text(r),value(r))).or_default()+=1;}}}
            let mut out=Vec::new();for (h,r) in &data[0]{for (k,s) in &data[1]{if text(r)!=text(s){continue;}let debt=debt.entry((text(r),value(r))).or_default();if *debt>0{*debt-=1;}else{out.push((*h,*k,r.clone()));}}}out
        };
        let check=|data:&[Vec<(StableRowHandle,Row)>;4],g:&OrderedOccurrenceGraph1105|{let want=expected(data);let raw=want.iter().map(|(_,_,r)|r.clone()).collect::<Vec<_>>();assert_eq!(g.occurrences().map(|e|e.row.as_ref().clone()).collect::<Vec<_>>(),raw);let mut model=FiniteModel::default();for (&r,rows) in relations.iter().zip(data){model.relations.insert(r,rows.iter().map(|(_,r)|r.clone()).collect());}assert_eq!(query.evaluate(&model,&context,&registry).unwrap().into_rows(),raw);};
        let mut comparisons=0;for seed in 0..64usize{
            let mut data:[Vec<_>;4]=std::array::from_fn(|r|(0..(seed>>(r%4))%4).map(|i|(h(i),row(["A","a","B","b"][(seed*3+r+i)%4],((seed+i)%2) as i64))).collect());
            let mut g=OrderedOccurrenceGraph1105::build(plan.clone(),&relations.into_iter().zip(data.iter().cloned()).collect(),&registry,&mut OccurrenceWork1105::new(65536)).unwrap().unwrap();check(&data,&g);comparisons+=1;
            for step in 0..5{let role=(seed+step)%4;let change=if (seed+step)%3==0&&!data[role].is_empty(){let (handle,before)=data[role].remove(0);ScanOccurrenceChange1105{handle,before:Some(before),after:None}}else if (seed+step)%3==1&&!data[role].is_empty(){let (handle,old)=&mut data[role][0];let before=old.clone();*old=row(["a","B","b"][(seed+step)%3],step as i64);ScanOccurrenceChange1105{handle:*handle,before:Some(before),after:Some(old.clone())}}else{let handle=h(10+step);let after=row(["A","b","a"][(seed+step)%3],step as i64);data[role].push((handle,after.clone()));ScanOccurrenceChange1105{handle,before:None,after:Some(after)}};g=g.advance(&PersistentOrdMap::from_iter([(relations[role],vec![change])]),&registry,&mut OccurrenceWork1105::new(65536)).unwrap().0;check(&data,&g);comparisons+=1;}
        }
        println!("CONT1230_RANK_SUFFIX finite_signed={comparisons} PASS");
    }

    #[test]
    fn cont1242_nested_normalization_admission(){
        let (mut context,registry,text,_,_)=setup();
        let set=SemanticId::new(1242001);let bag=SemanticId::new(1242002);let relation=SemanticId::new(1242003);let int=SemanticId::new(101);
        context.schema.define_structural_equivalence(set,kernel_schema::StructuralEquivalenceDef::Set{element:text}).unwrap();
        context.schema.define_structural_equivalence(bag,kernel_schema::StructuralEquivalenceDef::Bag{element:set}).unwrap();
        context.schema.define_relation(RelationDef{id:relation,columns:vec![TypeExpr::Bag{element:Box::new(TypeExpr::Set{element:Box::new(TypeExpr::Scalar(ScalarType::Text)),equivalence:text}),equivalence:set}],semantics:RelationSemantics::Bag{column_equivalences:vec![bag]}}).unwrap();
        let value=|reverse:bool| Value::Bag{equivalence:set,entries:(0..3).map(|i|{
            let index=if reverse{2-i}else{i};
            (Value::Set{equivalence:text,elements:(0..17).map(|j|{
                let j=if reverse{16-j}else{j};Value::Text(format!("{}-{index}-{j}",if reverse{"a"}else{"A"}).into())
            }).collect()},(index+1) as u64)
        }).collect()};
        let before=vec![value(false)];let after=vec![value(true)];
        assert!(registry.equivalent(&context,bag,&before[0],&after[0]).unwrap());
        let scratch=kernel_semantics::canonical_normalization_scratch_bound1242(&before[0]).unwrap();assert!(scratch>0);
        let query=RelExpr::Group{input:Box::new(RelExpr::Scan(relation)),group_columns:vec![0],group_equivalences:vec![bag],aggregate:AggregateSpec::Count{result_equivalence:int}};
        let plan=Arc::new(RelDifferentialProgram::compile(&query,&context,&registry).unwrap());
        let h=|slot|StableRowHandle{slot,generation:0};
        let capture=std::mem::size_of::<ScanOccurrenceChange1105>()+std::mem::size_of::<Value>();
        let boot=|cap| -> Result<_,RelQueryError>{
            let mut work=OccurrenceWork1105::new(65536).with_covered_scratch_limit1241(cap);
            let mut forest=OrderedOccurrenceForest1232::bootstrap(&context,&registry);
            forest.capture_initial_rows1241(relation,1,&mut work,|visit|visit(h(0),&before))?;
            let graph=forest.build(plan.clone(),&mut work)?.unwrap();
            assert_eq!(work.normalization_peak1242(),scratch);
            let backing=kernel_semantics::canonical_key_backing_bound1243(&before[0]).unwrap()+CanonicalRowKey::requested_layout_bytes(1).unwrap();
            assert_eq!(work.key_backing_reserved1243(),backing);
            assert!(work.covered_scratch_peak1241()>=capture+scratch+backing);
            assert!(work.covered_scratch_peak1241()<=capture+scratch+backing+work.message_peak1244());
            Ok((graph,work.covered_scratch_peak1241()))
        };
        let (_,cap)=boot(usize::MAX).unwrap();
        assert!(matches!(boot(cap-1),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)));
        let (original,actual)=boot(cap).unwrap();assert_eq!(cap,actual);
        let original_rows=original.occurrences().map(|e|e.row.as_ref().clone()).collect::<Vec<_>>();
        assert_eq!(original_rows,vec![vec![before[0].clone(),Value::I64(1)]]);
        let signed=|work:&mut OccurrenceWork1105|work.with_capture_scope1241(|work| -> Result<_,RelQueryError>{
            let mut edits=work.capture_changes1241(1)?;
            edits.push(ScanOccurrenceChange1105{handle:h(1),before:None,after:Some(work.capture_row1241(&after)?)});
            let mut forest=OrderedOccurrenceForest1232::transition(&context,&registry,PersistentOrdMap::from_iter([(relation,edits)]));
            forest.advance(&original,work)
        });
        let mut measurement=OccurrenceWork1105::new(65536);signed(&mut measurement).unwrap();let signed_cap=measurement.covered_scratch_peak1241();
        for _ in 0..2{let mut short=OccurrenceWork1105::new(65536).with_covered_scratch_limit1241(signed_cap-1);assert!(matches!(signed(&mut short),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)));}
        for _ in 0..2{
            let mut exact=OccurrenceWork1105::new(65536).with_covered_scratch_limit1241(signed_cap);
            let (next,delta)=signed(&mut exact).unwrap();assert!(!delta.is_empty());
            let rows=next.occurrences().map(|e|e.row.as_ref().clone()).collect::<Vec<_>>();
            assert_eq!(rows,vec![vec![before[0].clone(),Value::I64(2)]]);
            let mut model=FiniteModel::default();model.relations.insert(relation,vec![before.clone(),after.clone()]);
            assert_eq!(rows,query.evaluate(&model,&context,&registry).unwrap().into_rows());
            assert_eq!(exact.normalization_peak1242(),scratch);assert_eq!(exact.covered_scratch_peak1241(),signed_cap);
        }
        assert_eq!(original.occurrences().map(|e|e.row.as_ref().clone()).collect::<Vec<_>>(),original_rows);
        println!("CONT1242_NORMALIZATION capture={capture} nested_sort={scratch} combined={cap} signed_combined={signed_cap} exact=true one_short=true signed_retry=true pinned_unchanged=true PASS");
    }

    #[test]
    fn cont1249_group_join_exact_admission(){
        let (mut context,mut registry,eq,a,b)=setup();let float=SemanticId::new(1249001);let int=SemanticId::new(101);
        context.environment.pin_module(float,registry.install_equivalence(EquivalenceModule::F64Bitwise));
        let mut schema=Schema::new(context.schema.revision);
        for id in [a,b]{schema.define_relation(RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::Text),TypeExpr::Scalar(ScalarType::I64),TypeExpr::Scalar(ScalarType::F64)],semantics:RelationSemantics::Bag{column_equivalences:vec![eq,int,float]}}).unwrap();}context.schema=schema;
        let h=|slot|StableRowHandle{slot,generation:0};let row=|i:usize,j:usize,v:f64|vec![Value::Text(if j==0{format!("C{i:03}")}else{format!("c{i:03}")}.into()),Value::I64((i%8) as i64),Value::F64Bits(v.to_bits())];
        let initial=[a,b].into_iter().map(|r|(r,(0..32usize).flat_map(|i|(0..3).map(move |j|(h(i*3+j),row(i,j,[1e300,1.,-1e300][j])))).collect::<Vec<_>>())).collect::<BTreeMap<_,_>>();
        let edit=PersistentOrdMap::from_iter([(b,vec![ScanOccurrenceChange1105{handle:h(0),before:Some(row(0,0,1e300)),after:None},ScanOccurrenceChange1105{handle:h(1),before:Some(row(0,1,1.)),after:None},ScanOccurrenceChange1105{handle:h(2),before:Some(row(0,2,-1e300)),after:None},ScanOccurrenceChange1105{handle:h(3),before:Some(row(1,0,1e300)),after:Some(row(1,0,-1e200))},ScanOccurrenceChange1105{handle:h(96),before:None,after:Some(row(32,0,7.))}]),(a,vec![ScanOccurrenceChange1105{handle:h(96),before:None,after:Some(row(32,1,11.))}])]);
        let mut changed=initial.clone();let rows=changed.get_mut(&b).unwrap();rows.retain(|(h,_)|h.slot>=3);rows[0].1=row(1,0,-1e200);rows.push((h(96),row(32,0,7.)));changed.get_mut(&a).unwrap().push((h(96),row(32,1,11.)));
        let actual=|g:&OrderedOccurrenceGraph1105|g.occurrences().map(|e|e.row.as_ref().clone()).collect::<Vec<_>>();
        for columns in [vec![],vec![0],vec![4,1],vec![3,0,3]]{for measure in [None,Some(2),Some(5)]{
            let group_equivalences=columns.iter().map(|c|if c%3==0{eq}else{int}).collect();
            let query=RelExpr::Group{input:Box::new(RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:0,right_column:0,equivalence:eq}),group_columns:columns.clone(),group_equivalences,aggregate:if let Some(value_column)=measure{AggregateSpec::ExactF64Sum{value_column,result_equivalence:float}}else{AggregateSpec::Count{result_equivalence:int}}};
            let plan=Arc::new(RelDifferentialProgram::compile(&query,&context,&registry).unwrap());
            let oracle=|data:&BTreeMap<SemanticId,Vec<(StableRowHandle,Row)>>|{
                let mut joined=Vec::new();for (_,l) in &data[&a]{for (_,r) in &data[&b]{let (Value::Text(lkey),Value::Text(rkey))=(&l[0],&r[0])else{panic!("fixture")};if lkey.eq_ignore_ascii_case(rkey){let mut row=l.clone();row.extend_from_slice(r);joined.push(row);}}}
                let RelExpr::Group{group_columns,group_equivalences,aggregate,..}=&query else{unreachable!()};
                crate::relational_operators::group_relation_value(RelationValue::Bag(joined),group_columns,group_equivalences,aggregate,&context,&registry).unwrap().into_rows()
            };
            let boot=|limit|->Result<_,RelQueryError>{let mut work=OccurrenceWork1105::new(65536).with_covered_scratch_limit1241(limit);let graph=OrderedOccurrenceGraph1105::build(plan.clone(),&initial,&registry,&mut work)?.unwrap();Ok((graph,work.covered_scratch_peak1241()))};
            let (pinned,cap)=boot(usize::MAX).unwrap();let original=actual(&pinned);assert_eq!(original,oracle(&initial));assert_eq!(actual(&boot(cap).unwrap().0),original);assert!(matches!(boot(cap-1),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)));
            let mut work=OccurrenceWork1105::new(65536);let (next,delta)=pinned.advance(&edit,&registry,&mut work).unwrap();let signed=work.covered_scratch_peak1241();assert_eq!(actual(&next),oracle(&changed));
            let mut short=OccurrenceWork1105::new(usize::MAX).with_covered_scratch_limit1241(signed-1);
            assert!(matches!(pinned.advance(&edit,&registry,&mut short),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)));short.reserve_message1244(signed-1).unwrap();short.release_message1244(signed-1);
            let mut exact=OccurrenceWork1105::new(65536).with_covered_scratch_limit1241(signed);let (retry,changes)=pinned.advance(&edit,&registry,&mut exact).unwrap();assert_eq!(actual(&retry),actual(&next));assert_eq!(changes,delta);assert_eq!(actual(&pinned),original);
            let prepared=query.prepare(&context,&registry).unwrap();let mut cold_peaks=Vec::new();
            for data in [&initial,&changed]{
                let mut model=FiniteModel::default();for (&r,values) in data{model.relations.insert(r,values.iter().map(|(_,v)|v.clone()).collect());}
                let want=oracle(data);let run=|work:&std::cell::RefCell<OccurrenceWork1105>|prepared.evaluate_with_work1244(&model,&context,&registry,work);
                let unlimited=std::cell::RefCell::new(OccurrenceWork1105::new(usize::MAX));assert_eq!(run(&unlimited).unwrap().rows(),want);let cold=unlimited.borrow().covered_scratch_peak1241();assert!(cold>0);cold_peaks.push(cold);
                let exact=std::cell::RefCell::new(OccurrenceWork1105::new(usize::MAX).with_covered_scratch_limit1241(cold));let short=std::cell::RefCell::new(OccurrenceWork1105::new(usize::MAX).with_covered_scratch_limit1241(cold-1));
                for _ in 0..2{assert_eq!(run(&short),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105));short.borrow_mut().reserve_message1244(cold-1).unwrap();short.borrow_mut().release_message1244(cold-1);assert_eq!(run(&exact).unwrap().rows(),want);exact.borrow_mut().reserve_message1244(cold).unwrap();exact.borrow_mut().release_message1244(cold);}
            }
            println!("CONT1249_GROUP_JOIN columns={columns:?} measure={measure:?} classes=32 bootstrap={cap} signed={signed} cold={cold_peaks:?} exact=true one_short=true pinned=true PASS");
        }}
    }

    #[test]
    fn cont1248_nonprojected_aggregate_exact_admission(){
        let (mut context,mut registry,eq,a,b)=setup();let c=SemanticId::new(1248001);let float=SemanticId::new(1248002);let int=SemanticId::new(101);
        context.environment.pin_module(float,registry.install_equivalence(EquivalenceModule::F64Bitwise));
        let relations=[a,b,c];let mut schema=Schema::new(context.schema.revision);
        for id in relations{schema.define_relation(RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::Text),TypeExpr::Scalar(ScalarType::I64),TypeExpr::Scalar(ScalarType::F64)],semantics:RelationSemantics::Bag{column_equivalences:vec![eq,int,float]}}).unwrap();}context.schema=schema;
        let h=|slot|StableRowHandle{slot,generation:0};let row=|i:usize,j:usize,v:f64|vec![Value::Text(if j==0{format!("C{i:03}")}else{format!("c{i:03}")}.into()),Value::I64(i as i64),Value::F64Bits(v.to_bits())];
        let initial=relations.into_iter().map(|r|(r,(0..32usize).flat_map(|i|(0..3).map(move |j|(h(i*3+j),row(i,j,[1e300,1.,-1e300][j])))).collect::<Vec<_>>())).collect::<BTreeMap<_,_>>();
        let join=|l,r,lc,rc,e|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:e};
        let edit=PersistentOrdMap::from_iter([(b,vec![ScanOccurrenceChange1105{handle:h(0),before:Some(row(0,0,1e300)),after:None},ScanOccurrenceChange1105{handle:h(1),before:Some(row(0,1,1.)),after:None},ScanOccurrenceChange1105{handle:h(2),before:Some(row(0,2,-1e300)),after:None},ScanOccurrenceChange1105{handle:h(3),before:Some(row(1,0,1e300)),after:Some(row(1,0,-1e200))}])]);
        let mut changed=initial.clone();let rows=changed.get_mut(&b).unwrap();rows.retain(|(h,_)|h.slot>=3);rows[0].1=row(1,0,-1e200);
        let actual=|g:&OrderedOccurrenceGraph1105|g.occurrences().map(|e|e.row.as_ref().clone()).collect::<Vec<_>>();
        for chain in [false,true]{for sum in [false,true]{
            let query=RelExpr::Group{input:Box::new(join(join(RelExpr::Scan(a),RelExpr::Scan(b),0,0,eq),RelExpr::Scan(c),if chain{4}else{3},if chain{1}else{0},if chain{int}else{eq})),group_columns:vec![],group_equivalences:vec![],aggregate:if sum{AggregateSpec::ExactF64Sum{value_column:5,result_equivalence:float}}else{AggregateSpec::Count{result_equivalence:int}}};
            let plan=Arc::new(RelDifferentialProgram::compile(&query,&context,&registry).unwrap());
            let oracle=|data:&BTreeMap<SemanticId,Vec<(StableRowHandle,Row)>>|{let mut model=FiniteModel::default();for (&r,values) in data{model.relations.insert(r,values.iter().map(|(_,v)|v.clone()).collect());}query.evaluate(&model,&context,&registry).unwrap().into_rows()};
            let boot=|limit|->Result<_,RelQueryError>{let mut work=OccurrenceWork1105::new(65536).with_covered_scratch_limit1241(limit);let graph=OrderedOccurrenceGraph1105::build(plan.clone(),&initial,&registry,&mut work)?.unwrap();Ok((graph,work.covered_scratch_peak1241()))};
            let (pinned,cap)=boot(usize::MAX).unwrap();let original=actual(&pinned);assert_eq!(original,oracle(&initial));assert_eq!(actual(&boot(cap).unwrap().0),original);assert!(matches!(boot(cap-1),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)));
            let mut work=OccurrenceWork1105::new(65536);let (next,delta)=pinned.advance(&edit,&registry,&mut work).unwrap();let signed=work.covered_scratch_peak1241();assert_eq!(actual(&next),oracle(&changed));
            let mut short=OccurrenceWork1105::new(usize::MAX).with_covered_scratch_limit1241(signed-1);
            assert!(matches!(pinned.advance(&edit,&registry,&mut short),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)));short.reserve_message1244(signed-1).unwrap();short.release_message1244(signed-1);
            let mut exact=OccurrenceWork1105::new(65536).with_covered_scratch_limit1241(signed);let (retry,changes)=pinned.advance(&edit,&registry,&mut exact).unwrap();assert_eq!(actual(&retry),actual(&next));assert_eq!(changes,delta);assert_eq!(actual(&pinned),original);
            println!("CONT1248_AGGREGATE chain={chain} sum={sum} classes=32 bootstrap={cap} signed={signed} exact=true one_short=true pinned=true PASS");
        }}
    }

    #[test]
    fn cont1247_generic_output_fibers_exact_admission(){
        let (mut context,mut registry,eq,a,b)=setup();let int=SemanticId::new(101);let ord=SemanticId::new(1247001);
        context.environment.pin_module(ord,registry.install_ordering(OrderingModule::I64Ascending));
        let query=RelExpr::TopKWithTies{input:Box::new(RelExpr::Group{input:Box::new(RelExpr::Union{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b))}),group_columns:vec![0],group_equivalences:vec![eq],aggregate:AggregateSpec::Count{result_equivalence:int}}),column:1,ordering:ord,direction:OrderDirection::Ascending,k:16};
        let plan=Arc::new(RelDifferentialProgram::compile(&query,&context,&registry).unwrap());
        let handle=|slot|StableRowHandle{slot,generation:0};
        let row=|i:usize,upper:bool|vec![Value::Text(if upper{format!("C{i:03}")}else{format!("c{i:03}")}.into()),Value::I64(i as i64)];
        let data=BTreeMap::from([(a,(0..32).map(|i|(handle(i),row(i,true))).collect::<Vec<_>>()),(b,(0..32).map(|i|(handle(i),row(i,false))).collect::<Vec<_>>())]);
        let rows=|g:&OrderedOccurrenceGraph1105|g.occurrences().map(|e|e.row.as_ref().clone()).collect::<Vec<_>>();
        let oracle=|data:&BTreeMap<SemanticId,Vec<(StableRowHandle,Row)>>|{let mut model=FiniteModel::default();for (&r,values) in data{model.relations.insert(r,values.iter().map(|(_,v)|v.clone()).collect());}query.evaluate(&model,&context,&registry).unwrap().into_rows()};
        let boot=|limit|->Result<_,RelQueryError>{let mut work=OccurrenceWork1105::new(65536).with_covered_scratch_limit1241(limit);let graph=OrderedOccurrenceGraph1105::build(plan.clone(),&data,&registry,&mut work)?.unwrap();Ok((graph,work.covered_scratch_peak1241()))};
        let (pinned,cap)=boot(usize::MAX).unwrap();let original=rows(&pinned);assert_eq!(original,oracle(&data));assert_eq!(rows(&boot(cap).unwrap().0),original);assert!(matches!(boot(cap-1),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)));
        let edits=PersistentOrdMap::from_iter([(a,vec![ScanOccurrenceChange1105{handle:handle(0),before:Some(row(0,true)),after:None},ScanOccurrenceChange1105{handle:handle(1),before:Some(row(1,true)),after:Some(row(2,true))}]),(b,vec![ScanOccurrenceChange1105{handle:handle(32),before:None,after:Some(row(32,false))}])]);
        let mut changed=data.clone();for (&r,es) in &edits{let values=changed.get_mut(&r).unwrap();for e in es{match (&e.before,&e.after){(Some(_),Some(after))=>values.iter_mut().find(|(h,_)|*h==e.handle).unwrap().1=after.clone(),(Some(_),None)=>values.retain(|(h,_)|*h!=e.handle),(None,Some(after))=>values.push((e.handle,after.clone())),_=>unreachable!()}}}
        let mut work=OccurrenceWork1105::new(65536);let (next,delta)=pinned.advance(&edits,&registry,&mut work).unwrap();let signed=work.covered_scratch_peak1241();assert!(!delta.is_empty());assert_eq!(rows(&next),oracle(&changed));
        for entry in next.occurrences(){if let Some(old)=pinned.placed_handle1106(&entry.identity){assert_eq!(next.placed_handle1106(&entry.identity),Some(old));}}
        let mut short=OccurrenceWork1105::new(usize::MAX).with_covered_scratch_limit1241(signed-1);
        for _ in 0..2{assert!(matches!(pinned.advance(&edits,&registry,&mut short),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)));short.reserve_message1244(signed-1).unwrap();short.release_message1244(signed-1);assert_eq!(rows(&pinned),original);let mut exact=OccurrenceWork1105::new(65536).with_covered_scratch_limit1241(signed);let (retry,changes)=pinned.advance(&edits,&registry,&mut exact).unwrap();assert_eq!(rows(&retry),rows(&next));assert_eq!(changes,delta);assert_eq!(exact.covered_scratch_peak1241(),signed);}
        println!("CONT1247_GENERIC_OUTPUT classes=32 bootstrap={cap} signed={signed} exact=true one_short=true same_ledger_retry=true placement=true PASS");
    }

    #[test]
    fn cont1246_compound_debt_exact_admission(){
        let (mut context,registry,eq,a,b)=setup();let c=SemanticId::new(1246001);let d=SemanticId::new(1246002);let int=SemanticId::new(101);
        for id in [c,d]{context.schema.define_relation(RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::Text),TypeExpr::Scalar(ScalarType::I64)],semantics:RelationSemantics::Bag{column_equivalences:vec![eq,int]}}).unwrap();}
        let pair=|a,b|RelExpr::Project{input:Box::new(RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:0,right_column:0,equivalence:eq}),columns:vec![0,1]};
        let project=|x|RelExpr::Project{input:Box::new(x),columns:vec![0]};
        let query=RelExpr::Difference{left:Box::new(project(RelExpr::Union{left:Box::new(pair(a,b)),right:Box::new(RelExpr::Scan(a))})),right:Box::new(project(pair(c,d)))};
        let prepared=query.prepare(&context,&registry).unwrap();let plan=Arc::new(RelDifferentialProgram::compile(&query,&context,&registry).unwrap());
        let h=|slot|StableRowHandle{slot,generation:0};let row=|i:usize,j:usize|vec![Value::Text(if j==0{format!("K{i:03}")}else{format!("k{i:03}")}.into()),Value::I64(j as i64)];
        let mut data=BTreeMap::new();for (rel,width) in [(a,2),(b,2),(c,1),(d,1)]{data.insert(rel,(0..12usize).flat_map(|i|(0..width).map(move |j|(h(i*4+j),row(i,j)))).collect::<Vec<_>>());}
        let oracle=|data:&BTreeMap<SemanticId,Vec<(StableRowHandle,Row)>>|{
            let key=|r:&Row|{let Value::Text(t)=&r[0]else{panic!("fixture")};t.to_ascii_lowercase()};
            let mut rows=Vec::new();for (_,l) in &data[&a]{for (_,r) in &data[&b]{if key(l)==key(r){rows.push(vec![l[0].clone()]);}}}
            rows.extend(data[&a].iter().map(|(_,r)|vec![r[0].clone()]));
            let mut debt=BTreeMap::<String,usize>::new();for (_,l) in &data[&c]{for (_,r) in &data[&d]{if key(l)==key(r){*debt.entry(key(l)).or_default()+=1;}}}
            rows.into_iter().filter(|r|{let n=debt.entry(key(r)).or_default();if *n==0{true}else{*n-=1;false}}).collect::<Vec<_>>()
        };
        let rows=|g:&OrderedOccurrenceGraph1105|g.occurrences().map(|e|e.row.as_ref().clone()).collect::<Vec<_>>();
        let boot=|limit|->Result<_,RelQueryError>{let mut work=OccurrenceWork1105::new(1_048_576).with_covered_scratch_limit1241(limit);let g=OrderedOccurrenceGraph1105::build(plan.clone(),&data,&registry,&mut work)?.unwrap();Ok((g,work.covered_scratch_peak1241(),work.message_peak1244()))};
        let (pinned,hot,hot_message)=boot(usize::MAX).unwrap();assert!(pinned.test_rank_project_owners1233()>0);assert!(hot_message>0);let want=oracle(&data);assert_eq!(rows(&pinned),want);assert_eq!(rows(&boot(hot).unwrap().0),want);assert!(matches!(boot(hot-1),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)));
        let edit=PersistentOrdMap::from_iter([(a,vec![ScanOccurrenceChange1105{handle:h(0),before:Some(row(0,0)),after:None}])]);
        let mut changed=data.clone();for (&rel,edits) in &edit{let v=changed.get_mut(&rel).unwrap();for e in edits{if e.before.is_some(){v.retain(|(h,_)|*h!=e.handle);}if let Some(row)=&e.after{v.push((e.handle,row.clone()));}}}
        let want_after=oracle(&changed);
        let advance=|limit|->Result<_,RelQueryError>{let mut work=OccurrenceWork1105::new(65_536).with_covered_scratch_limit1241(limit);let result=pinned.advance(&edit,&registry,&mut work);if result.is_err()&&limit==usize::MAX{eprintln!("signed fixture used={} remaining={}",work.used(),work.remaining());}let (g,_)=result?;Ok((g,work.covered_scratch_peak1241(),work.message_peak1244()))};
        let (next,signed,signed_message)=advance(usize::MAX).unwrap();assert!(signed_message>0);assert_eq!(rows(&next),want_after);
        for _ in 0..2{assert!(matches!(advance(signed-1),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)));assert_eq!(rows(&pinned),want);assert_eq!(rows(&advance(signed).unwrap().0),want_after);}
        let mut cold_peaks=Vec::new();for (source,expected) in [(&data,&want),(&changed,&want_after)]{
            let mut model=FiniteModel::default();for (&r,values) in source{model.relations.insert(r,values.iter().map(|(_,v)|v.clone()).collect());}
            let run=|work:&std::cell::RefCell<OccurrenceWork1105>|prepared.evaluate_with_work1244(&model,&context,&registry,work);
            let measure=std::cell::RefCell::new(OccurrenceWork1105::new(usize::MAX));assert_eq!(run(&measure).unwrap().rows(),expected);let cap=measure.borrow().covered_scratch_peak1241();assert!(cap>0);cold_peaks.push(cap);
            let exact=std::cell::RefCell::new(OccurrenceWork1105::new(usize::MAX).with_covered_scratch_limit1241(cap));let short=std::cell::RefCell::new(OccurrenceWork1105::new(usize::MAX).with_covered_scratch_limit1241(cap-1));
            for _ in 0..2{assert_eq!(run(&short),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105));short.borrow_mut().reserve_message1244(cap-1).unwrap();short.borrow_mut().release_message1244(cap-1);assert_eq!(run(&exact).unwrap().rows(),expected);exact.borrow_mut().reserve_message1244(cap).unwrap();exact.borrow_mut().release_message1244(cap);}
        }
        println!("CONT1246_COMPOUND_DEBT classes=12 hot={hot} hot_message={hot_message} signed={signed} signed_message={signed_message} cold={:?} exact=true one_short=true pinned_retry=true PASS",cold_peaks);
    }

    #[test]
    fn cont1245_hot_message_forest_exact_admission(){
        let (mut context,mut registry,eq,a,b)=setup();let c=SemanticId::new(1245001);let float=SemanticId::new(1245002);let int=SemanticId::new(101);
        context.environment.pin_module(float,registry.install_equivalence(EquivalenceModule::F64Bitwise));
        let relations=[a,b,c];let mut schema=Schema::new(context.schema.revision);
        for id in relations{schema.define_relation(RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::Text),TypeExpr::Scalar(ScalarType::I64),TypeExpr::Scalar(ScalarType::F64)],semantics:RelationSemantics::Bag{column_equivalences:vec![eq,int,float]}}).unwrap();}context.schema=schema;
        let join=|l,r,lc,rc,e|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:e};
        let tree=join(join(RelExpr::Scan(a),RelExpr::Scan(b),0,0,eq),RelExpr::Scan(c),4,1,int);
        let queries=[AggregateSpec::Count{result_equivalence:int},AggregateSpec::ExactF64Sum{value_column:2,result_equivalence:float}].map(|aggregate|RelExpr::Group{input:Box::new(tree.clone()),group_columns:vec![0],group_equivalences:vec![eq],aggregate});
        let plans=queries.iter().map(|q|Arc::new(RelDifferentialProgram::compile(q,&context,&registry).unwrap())).collect::<Vec<_>>();
        assert!(plans.iter().all(|p|OrderedOccurrenceGraph1105::projected_tree_bootstrap1216(p).unwrap()));
        let h=|slot|StableRowHandle{slot,generation:0};
        let row=|i:usize,j:usize,value:f64|vec![Value::Text(if j==0{format!("K{i:03}")}else{format!("k{i:03}")}.into()),Value::I64(i as i64),Value::F64Bits(value.to_bits())];
        let initial=relations.into_iter().enumerate().map(|(r,id)|(id,(0..64usize).flat_map(|i|(0..(2+r%2)).map(move |j|(h(i*4+j),row(i,j,[1e16,-1e16,1.][j])))).collect::<Vec<_>>())).collect::<BTreeMap<_,_>>();
        let rows=|g:&OrderedOccurrenceGraph1105|g.occurrences().map(|e|e.row.as_ref().clone()).collect::<Vec<_>>();
        let oracle=|data:&BTreeMap<SemanticId,Vec<(StableRowHandle,Row)>>,graphs:&[OrderedOccurrenceGraph1105]|{
            let mut model=FiniteModel::default();for (&r,values) in data{model.relations.insert(r,values.iter().map(|(_,v)|v.clone()).collect());}
            let eager=tree.evaluate(&model,&context,&registry).unwrap();
            for (q,g) in queries.iter().zip(graphs){let RelExpr::Group{group_columns,group_equivalences,aggregate,..}=q else{unreachable!()};let expected=crate::group_relation_value(eager.clone(),group_columns,group_equivalences,aggregate,&context,&registry).unwrap().into_rows();assert_eq!(rows(g),expected);assert_eq!(q.evaluate(&model,&context,&registry).unwrap().into_rows(),expected);}
        };
        let boot=|cap| -> Result<_,RelQueryError>{
            let mut work=OccurrenceWork1105::new(1_048_576).with_covered_scratch_limit1241(cap);
            let mut forest=OrderedOccurrenceForest1232::bootstrap(&context,&registry);
            for (&r,values) in &initial{forest.capture_initial_rows1241(r,values.len(),&mut work,|visit|{for (h,row) in values{visit(*h,row)?;}Ok(())})?;}
            let graphs=plans.iter().map(|p|Ok(forest.build(p.clone(),&mut work)?.unwrap())).collect::<Result<Vec<_>,RelQueryError>>()?;
            Ok((graphs,work.covered_scratch_peak1241(),work.message_peak1244(),work.used()))
        };
        let (original,cap,message,visits)=boot(usize::MAX).unwrap();assert!(message>0);oracle(&initial,&original);
        assert_eq!(boot(cap).unwrap().1,cap);assert!(matches!(boot(cap-1),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)));
        let old=original.iter().map(rows).collect::<Vec<_>>();
        let edits=PersistentOrdMap::from_iter([(a,vec![ScanOccurrenceChange1105{handle:h(0),before:Some(row(0,0,1e16)),after:None},ScanOccurrenceChange1105{handle:h(4),before:Some(row(1,0,1e16)),after:Some(row(1,0,-1e30))}]),(b,vec![ScanOccurrenceChange1105{handle:h(8),before:Some(row(2,0,1e16)),after:None},ScanOccurrenceChange1105{handle:h(9),before:Some(row(2,1,-1e16)),after:None},ScanOccurrenceChange1105{handle:h(10),before:Some(row(2,2,1.)),after:None}]),(c,vec![ScanOccurrenceChange1105{handle:h(256),before:None,after:Some(row(63,1,1.))}])]);
        let mut changed=initial.clone();for (&r,es) in &edits{let values=changed.get_mut(&r).unwrap();for e in es{if e.before.is_some(){values.retain(|(h,_)|*h!=e.handle);}if let Some(row)=&e.after{values.push((e.handle,row.clone()));}}values.sort_by_key(|(h,_)|*h);}
        let advance=|cap| -> Result<_,RelQueryError>{
            let mut work=OccurrenceWork1105::new(65_536).with_covered_scratch_limit1241(cap);
            let graphs=work.with_capture_scope1241(|work| -> Result<_,RelQueryError>{
                let mut captured=PersistentOrdMap::default();for (&r,es) in &edits{let mut v=work.capture_changes1241(es.len())?;for e in es{v.push(ScanOccurrenceChange1105{handle:e.handle,before:e.before.as_ref().map(|row|work.capture_row1241(row)).transpose()?,after:e.after.as_ref().map(|row|work.capture_row1241(row)).transpose()?});}captured.insert(r,v);}
                let mut forest=OrderedOccurrenceForest1232::transition(&context,&registry,captured);
                original.iter().map(|g|Ok(forest.advance(g,work)?.0)).collect::<Result<Vec<_>,RelQueryError>>()
            })?;
            Ok((graphs,work.covered_scratch_peak1241(),work.message_peak1244(),work.used()))
        };
        let (next,signed,signed_message,signed_visits)=advance(usize::MAX).unwrap();assert!(signed_message>0);oracle(&changed,&next);
        for _ in 0..2{assert!(matches!(advance(signed-1),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)));let (retry,peak,_,_)=advance(signed).unwrap();assert_eq!(peak,signed);assert_eq!(retry.iter().map(rows).collect::<Vec<_>>(),next.iter().map(rows).collect::<Vec<_>>());assert_eq!(original.iter().map(rows).collect::<Vec<_>>(),old);}
        println!("CONT1245_HOT_MESSAGE_FOREST roots=2 classes=64 bootstrap={cap} message={message} visits={visits} signed={signed} signed_message={signed_message} signed_visits={signed_visits} exact=true one_short=true pinned_retry=true PASS");
    }

    #[test]
    fn cont1244_cold_contraction_exact_admission(){
        let (context,registry,eq,a,b)=setup();let int=SemanticId::new(101);
        let pair=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:0,right_column:0,equivalence:eq};
        let query=RelExpr::Group{input:Box::new(RelExpr::Project{input:Box::new(pair),columns:vec![0]}),group_columns:vec![0],group_equivalences:vec![eq],aggregate:AggregateSpec::Count{result_equivalence:int}};
        let prepared=query.prepare(&context,&registry).unwrap();
        let left=(0..64).flat_map(|i|[vec![Value::Text(format!("K{i:03}").into()),Value::I64(i)],vec![Value::Text(format!("k{i:03}").into()),Value::I64(i+1)]]).collect::<Vec<_>>();
        let right=(0..64).flat_map(|i|[vec![Value::Text(format!("k{i:03}").into()),Value::I64(i)],vec![Value::Text(format!("K{i:03}").into()),Value::I64(i+1)],vec![Value::Text(format!("k{i:03}").into()),Value::I64(i+2)]]).collect::<Vec<_>>();
        let expected=(0..64).map(|i|vec![Value::Text(format!("K{i:03}").into()),Value::I64(6)]).collect::<Vec<_>>();
        let mut model=FiniteModel::default();model.relations.insert(a,left);model.relations.insert(b,right);
        let work=std::cell::RefCell::new(OccurrenceWork1105::new(usize::MAX));
        let first=prepared.evaluate_with_work1244(&model,&context,&registry,&work).unwrap();assert_eq!(first.rows(),expected.as_slice());
        let cap=work.borrow().covered_scratch_peak1241();assert!(cap>0);assert_eq!(cap,work.borrow().message_peak1244());
        let exact=std::cell::RefCell::new(OccurrenceWork1105::new(usize::MAX).with_covered_scratch_limit1241(cap));
        let short=std::cell::RefCell::new(OccurrenceWork1105::new(usize::MAX).with_covered_scratch_limit1241(cap-1));
        for _ in 0..2{
            assert_eq!(prepared.evaluate_with_work1244(&model,&context,&registry,&short),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105));
            // Every failed contraction must release its whole reservation.
            short.borrow_mut().reserve_message1244(cap-1).unwrap();short.borrow_mut().release_message1244(cap-1);
            assert_eq!(prepared.evaluate_with_work1244(&model,&context,&registry,&exact).unwrap(),first);
            exact.borrow_mut().reserve_message1244(cap).unwrap();exact.borrow_mut().release_message1244(cap);
        }
        println!("CONT1244_COLD_CONTRACTION classes=64 peak={cap} visits={} exact=true one_short=true retry=true PASS",work.borrow().used());
    }

    #[test]
    fn cont1240_rank_scratch_exact_admission(){
        let (mut context,registry,eq,a,b)=setup();let c=SemanticId::new(1240001);let d=SemanticId::new(1240002);let int=SemanticId::new(101);
        for id in [c,d]{context.schema.define_relation(RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::Text),TypeExpr::Scalar(ScalarType::I64)],semantics:RelationSemantics::Bag{column_equivalences:vec![eq,int]}}).unwrap();}
        let pair=|a,b|RelExpr::Project{input:Box::new(RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:0,right_column:0,equivalence:eq}),columns:vec![0,1]};
        let query=RelExpr::Difference{left:Box::new(pair(a,b)),right:Box::new(pair(c,d))};
        let plan=Arc::new(RelDifferentialProgram::compile(&query,&context,&registry).unwrap());
        let h=|slot|StableRowHandle{slot,generation:0};let row=|i:usize|vec![Value::Text(format!("K{i:03}").into()),Value::I64(i as i64)];
        // Each source key has two right occurrences; the blocker consumes
        // one. Nonempty distinct keys force the temporary separator map to split.
        let rows=(0..48usize).map(|i|(h(i),row(i))).collect::<Vec<_>>();
        let doubles=(0..96usize).map(|i|(h(i),row(i/2))).collect::<Vec<_>>();
        let inputs=BTreeMap::from([(a,rows.clone()),(b,doubles),(c,rows.clone()),(d,rows.clone())]);
        let mut work=OccurrenceWork1105::new(1_048_576);
        let original=OrderedOccurrenceGraph1105::build(plan.clone(),&inputs,&registry,&mut work).unwrap().unwrap();
        let peak=work.rank_scratch_peak_bytes1235();assert!(peak>0);assert!(work.rank_scratch_requested_bytes1235()>=peak);
        let expected=original.occurrences().cloned().collect::<Vec<_>>();assert_eq!(expected.len(),48);
        let mut exact=OccurrenceWork1105::new(1_048_576).with_rank_scratch_limit1240(peak);
        assert_eq!(OrderedOccurrenceGraph1105::build(plan.clone(),&inputs,&registry,&mut exact).unwrap().unwrap().occurrences().cloned().collect::<Vec<_>>(),expected);
        let mut short=OccurrenceWork1105::new(1_048_576).with_rank_scratch_limit1240(peak-1);
        assert!(matches!(OrderedOccurrenceGraph1105::build(plan.clone(),&inputs,&registry,&mut short),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)));
        let edits=PersistentOrdMap::from_iter([(c,vec![ScanOccurrenceChange1105{handle:h(0),before:Some(row(0)),after:None}])]);
        let mut signed=OccurrenceWork1105::new(65_536);
        let (next,delta)=original.advance(&edits,&registry,&mut signed).unwrap();assert_eq!(next.occurrences().count(),49);assert!(!delta.is_empty());
        let signed_peak=signed.rank_scratch_peak_bytes1235();assert!(signed_peak>0);
        let mut short=OccurrenceWork1105::new(65_536).with_rank_scratch_limit1240(signed_peak-1);
        assert!(matches!(original.advance(&edits,&registry,&mut short),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)));
        assert_eq!(original.occurrences().cloned().collect::<Vec<_>>(),expected);
        let mut retry=OccurrenceWork1105::new(65_536).with_rank_scratch_limit1240(signed_peak);
        let (retried,retry_delta)=original.advance(&edits,&registry,&mut retry).unwrap();assert_eq!(delta,retry_delta);assert_eq!(retried.occurrences().cloned().collect::<Vec<_>>(),next.occurrences().cloned().collect::<Vec<_>>());
        println!("CONT1240_RANK_SCRATCH bootstrap_peak={peak} bootstrap_requested={} signed_peak={signed_peak} signed_requested={} exact=true one_byte_short_rejected=true pinned_unchanged=true PASS",work.rank_scratch_requested_bytes1235(),signed.rank_scratch_requested_bytes1235());

        // The real forest captures descriptors and row arrays before the
        // Rank probe. All captures coexist across roots; sharing payloads
        // must not debit their nested backing again.
        let captured=inputs.values().flatten().map(|(_,r)|std::mem::size_of::<ScanOccurrenceChange1105>()+r.len()*std::mem::size_of::<Value>()).sum::<usize>();
        let bootstrap=|cap| -> Result<_,RelQueryError> {
            let mut work=OccurrenceWork1105::new(1_048_576).with_covered_scratch_limit1241(cap);
            let mut forest=OrderedOccurrenceForest1232::bootstrap(&context,&registry);
            for (&relation,rows) in &inputs {
                forest.capture_initial_rows1241(relation,rows.len(),&mut work,|visit|{
                    for (handle,row) in rows{visit(*handle,row)?;}Ok(())
                })?;
            }
            let graph=forest.build(plan.clone(),&mut work)?.unwrap();
            // Rebuilding a second root shares the input capture and memo.
            let graph2=forest.build(plan.clone(),&mut work)?.unwrap();
            assert_eq!(graph.occurrences().cloned().collect::<Vec<_>>(),graph2.occurrences().cloned().collect::<Vec<_>>());
            assert_eq!(graph.occurrences().cloned().collect::<Vec<_>>(),expected);
            assert!(work.covered_scratch_peak1241()>=captured+work.rank_scratch_peak_bytes1235());
            assert!(work.covered_scratch_peak1241()<=captured+work.rank_scratch_peak_bytes1235()+work.key_backing_reserved1243()+work.message_peak1244());
            Ok(work.covered_scratch_peak1241())
        };
        let covered=bootstrap(usize::MAX).unwrap();assert!(covered>captured);
        assert_eq!(bootstrap(covered).unwrap(),covered);
        assert!(matches!(bootstrap(covered-1),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)));
        let mut work=OccurrenceWork1105::new(65_536).with_covered_scratch_limit1241(covered);
        let mut failed=OrderedOccurrenceForest1232::bootstrap(&context,&registry);
        let mut small=OccurrenceWork1105::new(100).with_covered_scratch_limit1241(std::mem::size_of::<ScanOccurrenceChange1105>());
        let failure=failed.capture_initial_rows1241(a,1,&mut small,|visit|visit(h(0),&row(0)));
        assert!(matches!(failure,Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)));
        assert!(!failed.contains_initial_rows(a));
        // A failed capture dropped its vector and returned its byte reserve.
        let _empty=small.capture_changes1241(1).unwrap();
        for _ in 0..2 {
            let (retry_graph,retry_delta)=work.with_capture_scope1241(|work| -> Result<_,RelQueryError> {
                let mut changes=work.capture_changes1241(1)?;
                changes.push(ScanOccurrenceChange1105{handle:h(0),before:Some(work.capture_row1241(&row(0))?),after:None});
                let mut forest=OrderedOccurrenceForest1232::transition(&context,&registry,PersistentOrdMap::from_iter([(c,changes)]));
                forest.advance(&original,work)
            }).unwrap();
            assert_eq!(retry_delta,delta);assert_eq!(retry_graph.occurrences().cloned().collect::<Vec<_>>(),next.occurrences().cloned().collect::<Vec<_>>());
        }
        let edit_bytes=std::mem::size_of::<ScanOccurrenceChange1105>()+row(0).len()*std::mem::size_of::<Value>();
        assert!(work.covered_scratch_peak1241()>=edit_bytes+work.rank_scratch_peak_bytes1235());
        assert!(work.covered_scratch_peak1241()<=edit_bytes+work.rank_scratch_peak_bytes1235()+work.key_backing_reserved1243()+work.message_peak1244());
        assert_eq!(original.occurrences().cloned().collect::<Vec<_>>(),expected);
        println!("CONT1241_COVERED_SCRATCH capture={captured} bootstrap_peak={covered} signed_peak={} exact=true one_byte_short_rejected=true rollback=true repeat=true PASS",work.covered_scratch_peak1241());

    }

    #[test]
    fn cont1231_compound_left_fifo_oracle(){
        let (mut context,registry,eq,a,b)=setup();let c=SemanticId::new(1231001);let d=SemanticId::new(1231002);let int=SemanticId::new(101);
        let relations=[a,b,c,d];let mut schema=Schema::new(context.schema.revision);
        for id in relations{schema.define_relation(RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::Text),TypeExpr::Scalar(ScalarType::I64)],semantics:RelationSemantics::Bag{column_equivalences:vec![eq,int]}}).unwrap();}context.schema=schema;
        let pair=|a,b|RelExpr::Project{input:Box::new(RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:0,right_column:0,equivalence:eq}),columns:vec![0,1]};
        let union=|l,r|RelExpr::Union{left:Box::new(l),right:Box::new(r)};
        let diff=|l,r|RelExpr::Difference{left:Box::new(l),right:Box::new(r)};
        let queries=[diff(union(pair(a,b),pair(c,d)),pair(c,d)),diff(diff(union(pair(a,b),pair(c,d)),RelExpr::Scan(a)),pair(c,d)),diff(union(pair(a,b),RelExpr::Scan(a)),pair(c,d)),diff(union(RelExpr::Scan(a),pair(a,b)),pair(c,d)),diff(diff(union(pair(a,b),pair(a,b)),pair(c,d)),pair(c,d))];
        let plans=queries.iter().map(|q|Arc::new(RelDifferentialProgram::compile(q,&context,&registry).unwrap())).collect::<Vec<_>>();
        let h=|slot|StableRowHandle{slot,generation:0};let row=|s:&str,i|vec![Value::Text(s.into()),Value::I64(i)];
        let key=|r:&Row|{let Value::Text(s)=&r[0]else{panic!("fixture")};let Value::I64(v)=r[1]else{panic!("fixture")};(s.to_ascii_lowercase(),v)};
        let explicit_pair=|l:&[Row],r:&[Row]|{let mut out=Vec::new();for a in l{for b in r{if key(a).0==key(b).0{out.push(a.clone());}}}out};
        let subtract=|l:Vec<Row>,r:&[Row]|{let mut debt=BTreeMap::<(String,i64),usize>::new();for row in r{*debt.entry(key(row)).or_default()+=1;}l.into_iter().filter(|row|{let n=debt.entry(key(row)).or_default();if *n==0{true}else{*n-=1;false}}).collect::<Vec<_>>()};
        let concat=|l:&[Row],r:&[Row]|l.iter().chain(r).cloned().collect::<Vec<_>>();
        let check=|data:&[Vec<(StableRowHandle,Row)>;4],graphs:&[OrderedOccurrenceGraph1105]|{
            let raw=data.iter().map(|v|v.iter().map(|(_,r)|r.clone()).collect::<Vec<_>>()).collect::<Vec<_>>();
            let l=explicit_pair(&raw[0],&raw[1]);let r=explicit_pair(&raw[2],&raw[3]);let both=concat(&l,&r);
            let want=[subtract(both.clone(),&r),subtract(subtract(both,&raw[0]),&r),subtract(concat(&l,&raw[0]),&r),subtract(concat(&raw[0],&l),&r),subtract(subtract(concat(&l,&l),&r),&r)];
            let mut model=FiniteModel::default();for (&rel,rows) in relations.iter().zip(raw){model.relations.insert(rel,rows);}
            for (i,(q,g)) in queries.iter().zip(graphs).enumerate(){assert_eq!(g.occurrences().map(|e|e.row.as_ref().clone()).collect::<Vec<_>>(),want[i],"hot {i}");assert_eq!(q.evaluate(&model,&context,&registry).unwrap().into_rows(),want[i],"cold {i}");}
        };
        let mut comparisons=0;for seed in 0..64usize{
            let mut data:[Vec<_>;4]=std::array::from_fn(|r|(0..(seed>>(r%4))%4).map(|i|(h(i),row(["A","a","B","b"][(seed*3+r+i)%4],((seed+i)%2) as i64))).collect());
            let mut graphs=plans.iter().map(|p|OrderedOccurrenceGraph1105::build(p.clone(),&relations.into_iter().zip(data.iter().cloned()).collect(),&registry,&mut OccurrenceWork1105::new(65536)).unwrap().unwrap()).collect::<Vec<_>>();
            assert_eq!(graphs.iter().map(|g|g.test_debt_tree_owners1221()).collect::<Vec<_>>(),[0,0,1,1,1]);
            check(&data,&graphs);comparisons+=queries.len();
            for step in 0..5{let role=(seed+step)%4;let change=if (seed+step)%3==0&&!data[role].is_empty(){let (handle,before)=data[role].remove(0);ScanOccurrenceChange1105{handle,before:Some(before),after:None}}else if (seed+step)%3==1&&!data[role].is_empty(){let (handle,old)=&mut data[role][0];let before=old.clone();*old=row(["a","B","b"][(seed+step)%3],step as i64);ScanOccurrenceChange1105{handle:*handle,before:Some(before),after:Some(old.clone())}}else{let handle=h(10+step);let after=row(["A","b","a"][(seed+step)%3],step as i64);data[role].push((handle,after.clone()));ScanOccurrenceChange1105{handle,before:None,after:Some(after)}};
                let edits=PersistentOrdMap::from_iter([(relations[role],vec![change])]);for graph in &mut graphs{let pinned=graph.clone();let original=pinned.occurrences().cloned().collect::<Vec<_>>();*graph=graph.advance(&edits,&registry,&mut OccurrenceWork1105::new(65536)).unwrap().0;assert_eq!(pinned.occurrences().cloned().collect::<Vec<_>>(),original);}check(&data,&graphs);comparisons+=queries.len();}
        }
        println!("CONT1231_COMPOUND_LEFT finite_signed={comparisons} PASS");
    }

    #[test]
    fn cont1232_compound_anti_fifo_oracle(){
        let (mut context,registry,eq,a,b)=setup();let c=SemanticId::new(1231001);let d=SemanticId::new(1231002);let int=SemanticId::new(101);
        let relations=[a,b,c,d];let mut schema=Schema::new(context.schema.revision);
        for id in relations{schema.define_relation(RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::Text),TypeExpr::Scalar(ScalarType::I64)],semantics:RelationSemantics::Bag{column_equivalences:vec![eq,int]}}).unwrap();}context.schema=schema;
        let pair=|a,b|RelExpr::Project{input:Box::new(RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:0,right_column:0,equivalence:eq}),columns:vec![0,1]};
        let union=|l,r|RelExpr::Union{left:Box::new(l),right:Box::new(r)};
        let diff=|l,r|RelExpr::Difference{left:Box::new(l),right:Box::new(r)};
        let anti=|l,r|RelExpr::AntiJoin{left:Box::new(l),right:Box::new(r),left_column:0,right_column:0,equivalence:eq};
        let queries=[diff(anti(pair(a,b),RelExpr::Scan(c)),pair(c,d)),diff(pair(a,b),anti(pair(c,d),RelExpr::Scan(b))),diff(union(anti(pair(a,b),RelExpr::Scan(c)),pair(c,d)),pair(c,d)),diff(anti(diff(union(pair(a,b),pair(c,d)),pair(c,d)),RelExpr::Scan(b)),pair(c,d)),diff(anti(pair(a,b),pair(c,d)),anti(pair(c,d),RelExpr::Scan(b)))];
        let plans=queries.iter().map(|q|Arc::new(RelDifferentialProgram::compile(q,&context,&registry).unwrap())).collect::<Vec<_>>();
        let h=|slot|StableRowHandle{slot,generation:0};let row=|s:&str,i|vec![Value::Text(s.into()),Value::I64(i)];
        let key=|r:&Row|{let Value::Text(s)=&r[0]else{panic!("fixture")};let Value::I64(v)=r[1]else{panic!("fixture")};(s.to_ascii_lowercase(),v)};
        let explicit_pair=|l:&[Row],r:&[Row]|{let mut out=Vec::new();for a in l{for b in r{if key(a).0==key(b).0{out.push(a.clone());}}}out};
        let subtract=|l:Vec<Row>,r:&[Row]|{let mut debt=BTreeMap::<(String,i64),usize>::new();for row in r{*debt.entry(key(row)).or_default()+=1;}l.into_iter().filter(|row|{let n=debt.entry(key(row)).or_default();if *n==0{true}else{*n-=1;false}}).collect::<Vec<_>>()};
        let concat=|l:&[Row],r:&[Row]|l.iter().chain(r).cloned().collect::<Vec<_>>();
        let check=|data:&[Vec<(StableRowHandle,Row)>;4],graphs:&[OrderedOccurrenceGraph1105]|{
            let raw=data.iter().map(|v|v.iter().map(|(_,r)|r.clone()).collect::<Vec<_>>()).collect::<Vec<_>>();
            let l=explicit_pair(&raw[0],&raw[1]);let r=explicit_pair(&raw[2],&raw[3]);let both=concat(&l,&r);
            let anti_rows=|l:Vec<Row>,r:&[Row]|l.into_iter().filter(|row|!r.iter().any(|blocker|key(row).0==key(blocker).0)).collect::<Vec<_>>();
            let want=[subtract(anti_rows(l.clone(),&raw[2]),&r),subtract(l.clone(),&anti_rows(r.clone(),&raw[1])),subtract(concat(&anti_rows(l.clone(),&raw[2]),&r),&r),subtract(anti_rows(subtract(both,&r),&raw[1]),&r),subtract(anti_rows(l,&r),&anti_rows(r.clone(),&raw[1]))];
            let mut model=FiniteModel::default();for (&rel,rows) in relations.iter().zip(raw){model.relations.insert(rel,rows);}
            for (i,(q,g)) in queries.iter().zip(graphs).enumerate(){assert_eq!(g.occurrences().map(|e|e.row.as_ref().clone()).collect::<Vec<_>>(),want[i],"hot {i}");assert_eq!(q.evaluate(&model,&context,&registry).unwrap().into_rows(),want[i],"cold {i}");}
        };
        let mut comparisons=0;for seed in 0..64usize{
            let mut data:[Vec<_>;4]=std::array::from_fn(|r|(0..(seed>>(r%4))%4).map(|i|(h(i),row(["A","a","B","b"][(seed*3+r+i)%4],((seed+i)%2) as i64))).collect());
            let mut graphs=plans.iter().map(|p|OrderedOccurrenceGraph1105::build(p.clone(),&relations.into_iter().zip(data.iter().cloned()).collect(),&registry,&mut OccurrenceWork1105::new(65536)).unwrap().unwrap()).collect::<Vec<_>>();
            check(&data,&graphs);comparisons+=queries.len();
            for step in 0..5{let role=(seed+step)%4;let change=if (seed+step)%3==0&&!data[role].is_empty(){let (handle,before)=data[role].remove(0);ScanOccurrenceChange1105{handle,before:Some(before),after:None}}else if (seed+step)%3==1&&!data[role].is_empty(){let (handle,old)=&mut data[role][0];let before=old.clone();*old=row(["a","B","b"][(seed+step)%3],step as i64);ScanOccurrenceChange1105{handle:*handle,before:Some(before),after:Some(old.clone())}}else{let handle=h(10+step);let after=row(["A","b","a"][(seed+step)%3],step as i64);data[role].push((handle,after.clone()));ScanOccurrenceChange1105{handle,before:None,after:Some(after)}};
                let edits=PersistentOrdMap::from_iter([(relations[role],vec![change])]);for graph in &mut graphs{let pinned=graph.clone();let original=pinned.occurrences().cloned().collect::<Vec<_>>();*graph=graph.advance(&edits,&registry,&mut OccurrenceWork1105::new(65536)).unwrap().0;assert_eq!(pinned.occurrences().cloned().collect::<Vec<_>>(),original);}check(&data,&graphs);comparisons+=queries.len();}
        }
        println!("CONT1232_COMPOUND_ANTI finite_signed={comparisons} PASS");
    }

    #[test]
    fn cont1233_compound_project_fifo_oracle(){
        let (mut context,registry,eq,a,b)=setup();let c=SemanticId::new(1231001);let d=SemanticId::new(1231002);let int=SemanticId::new(101);
        let relations=[a,b,c,d];let mut schema=Schema::new(context.schema.revision);
        for id in relations{schema.define_relation(RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::Text),TypeExpr::Scalar(ScalarType::I64)],semantics:RelationSemantics::Bag{column_equivalences:vec![eq,int]}}).unwrap();}context.schema=schema;
        let pair=|a,b|RelExpr::Project{input:Box::new(RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:0,right_column:0,equivalence:eq}),columns:vec![0,1]};
        let union=|l,r|RelExpr::Union{left:Box::new(l),right:Box::new(r)};
        let diff=|l,r|RelExpr::Difference{left:Box::new(l),right:Box::new(r)};
        let anti=|l,r|RelExpr::AntiJoin{left:Box::new(l),right:Box::new(r),left_column:0,right_column:0,equivalence:eq};
        let project=|l,columns|RelExpr::Project{input:Box::new(l),columns};
        let both=||union(pair(a,b),pair(c,d));
        let queries=[diff(project(both(),vec![0]),project(pair(c,d),vec![0])),diff(project(diff(both(),pair(c,d)),vec![0]),project(pair(c,d),vec![0])),diff(project(anti(both(),RelExpr::Scan(b)),vec![0]),project(pair(c,d),vec![0])),diff(project(diff(both(),RelExpr::Scan(a)),vec![1]),project(pair(c,d),vec![1])),diff(project(project(diff(both(),pair(c,d)),vec![0,1]),vec![]),project(pair(c,d),vec![]))];
        let plans=queries.iter().map(|q|Arc::new(RelDifferentialProgram::compile(q,&context,&registry).unwrap())).collect::<Vec<_>>();
        let h=|slot|StableRowHandle{slot,generation:0};let row=|s:&str,i|vec![Value::Text(s.into()),Value::I64(i)];
        let key=|r:&Row|r.iter().map(|v|match v{Value::Text(s)=>Value::Text(s.to_ascii_lowercase().into()),v=>v.clone()}).collect::<Row>();
        let explicit_pair=|l:&[Row],r:&[Row]|{let mut out=Vec::new();for a in l{for b in r{if key(a)[0]==key(b)[0]{out.push(a.clone());}}}out};
        let subtract=|l:Vec<Row>,r:&[Row]|{let mut debt=Vec::<Row>::new();for row in r{debt.push(key(row));}l.into_iter().filter(|row|{if let Some(i)=debt.iter().position(|k|k==&key(row)){debt.remove(i);false}else{true}}).collect::<Vec<_>>()};
        let select=|l:&[Row],cols:&[usize]|l.iter().map(|r|cols.iter().map(|&c|r[c].clone()).collect::<Row>()).collect::<Vec<_>>();
        let concat=|l:&[Row],r:&[Row]|l.iter().chain(r).cloned().collect::<Vec<_>>();
        let check=|data:&[Vec<(StableRowHandle,Row)>;4],graphs:&[OrderedOccurrenceGraph1105]|{
            let raw=data.iter().map(|v|v.iter().map(|(_,r)|r.clone()).collect::<Vec<_>>()).collect::<Vec<_>>();
            let l=explicit_pair(&raw[0],&raw[1]);let r=explicit_pair(&raw[2],&raw[3]);let both=concat(&l,&r);
            let anti_rows=both.iter().filter(|row|!raw[1].iter().any(|blocker|key(row)[0]==key(blocker)[0])).cloned().collect::<Vec<_>>();
            let want=[subtract(select(&both,&[0]),&select(&r,&[0])),subtract(select(&subtract(both.clone(),&r),&[0]),&select(&r,&[0])),subtract(select(&anti_rows,&[0]),&select(&r,&[0])),subtract(select(&subtract(both.clone(),&raw[0]),&[1]),&select(&r,&[1])),subtract(select(&subtract(both,&r),&[]),&select(&r,&[]))];
            let mut model=FiniteModel::default();for (&rel,rows) in relations.iter().zip(raw){model.relations.insert(rel,rows);}
            for (i,(q,g)) in queries.iter().zip(graphs).enumerate(){assert_eq!(g.occurrences().map(|e|e.row.as_ref().clone()).collect::<Vec<_>>(),want[i],"hot {i}");assert_eq!(q.evaluate(&model,&context,&registry).unwrap().into_rows(),want[i],"cold {i}");}
        };
        let mut comparisons=0;let mut scratch_peak=0;let mut scratch_requested=0;for seed in 0..64usize{
            let mut data:[Vec<_>;4]=std::array::from_fn(|r|(0..(seed>>(r%4))%4).map(|i|(h(i),row(["A","a","B","b"][(seed*3+r+i)%4],((seed+i)%2) as i64))).collect());
            let mut graphs=plans.iter().map(|p|{let mut work=OccurrenceWork1105::new(65536);let graph=OrderedOccurrenceGraph1105::build(p.clone(),&relations.into_iter().zip(data.iter().cloned()).collect(),&registry,&mut work).unwrap().unwrap();scratch_peak=scratch_peak.max(work.rank_scratch_peak_bytes1235());scratch_requested+=work.rank_scratch_requested_bytes1235();graph}).collect::<Vec<_>>();
            assert!(graphs.iter().all(|g|g.test_rank_project_owners1233()>0));
            check(&data,&graphs);comparisons+=queries.len();
            for step in 0..5{let role=(seed+step)%4;let change=if (seed+step)%3==0&&!data[role].is_empty(){let (handle,before)=data[role].remove(0);ScanOccurrenceChange1105{handle,before:Some(before),after:None}}else if (seed+step)%3==1&&!data[role].is_empty(){let (handle,old)=&mut data[role][0];let before=old.clone();*old=row(["a","B","b"][(seed+step)%3],step as i64);ScanOccurrenceChange1105{handle:*handle,before:Some(before),after:Some(old.clone())}}else{let handle=h(10+step);let after=row(["A","b","a"][(seed+step)%3],step as i64);data[role].push((handle,after.clone()));ScanOccurrenceChange1105{handle,before:None,after:Some(after)}};
                let edits=PersistentOrdMap::from_iter([(relations[role],vec![change])]);for graph in &mut graphs{let pinned=graph.clone();let original=pinned.occurrences().cloned().collect::<Vec<_>>();let mut work=OccurrenceWork1105::new(65536);*graph=graph.advance(&edits,&registry,&mut work).unwrap().0;scratch_peak=scratch_peak.max(work.rank_scratch_peak_bytes1235());scratch_requested+=work.rank_scratch_requested_bytes1235();assert_eq!(pinned.occurrences().cloned().collect::<Vec<_>>(),original);}check(&data,&graphs);comparisons+=queries.len();}
        }
        assert!(scratch_peak>0&&scratch_requested>=scratch_peak);println!("CONT1233_COMPOUND_PROJECT finite_signed={comparisons} rank_scratch_peak_bound={scratch_peak} rank_scratch_requested_bound={scratch_requested} PASS");
    }

    #[test]
    fn cont1233_merged_rank_oracle(){
        use kernel_exact::ExactNatural as N;
        use crate::conditioned_projection1218::select_merged_rank1233;
        let mut comparisons=0;
        for seed in 0..128usize{
            let mut streams=vec![Vec::<usize>::new();1+seed%9];let count=streams.len();
            for i in 0..1+seed%47{streams[(i*13+seed*i*i+seed)%count].push(i);}
            let masses=streams.iter().map(|s|N::from_u64(s.len() as u64)).collect::<Vec<_>>();
            for rank in 0..1+seed%47{let (k,v)=select_merged_rank1233(&masses,N::from_u64(rank as u64),|i,r|{let v=streams[i][r.to_u64().unwrap() as usize];Ok((v,v))}).unwrap();assert_eq!((k,v),(rank,rank));comparisons+=1;}
        }
        let n=N::from_shifted_u64(1,72);
        for offset in [0u64,1,7,255]{let mut rank=N::from_shifted_u64(1,70);rank.add_assign(&N::from_u64(offset));
            let (order,(i,local))=select_merged_rank1233(&[n.clone(),n.clone()],rank.clone(),|i,r|{let mut order=r.clone();order.multiply_u64_assign(2);order.add_assign(&N::from_u64(i as u64));Ok((order,(i,r.clone())))}).unwrap();
            let mut want=rank.clone();let rem=want.div_rem_u64_assign(2).unwrap();assert_eq!(order,rank);assert_eq!((i,local),(rem as usize,want));comparisons+=1;}
        println!("CONT1233_MERGED_RANK comparisons={comparisons} wide=true PASS");
    }

    #[test]
    fn cont1235_rank_workspace_bound() {
        use kernel_exact::ExactNatural as N;
        use crate::conditioned_projection1218::{select_merged_rank1233,RankMergeLayout1235};
        let n=N::from_shifted_u64(1,1024);
        let empty=N::zero();
        let masses=[&n,&empty,&n,&empty,&n];
        let plan=RankMergeLayout1235::new(&masses).unwrap();
        let bound=std::mem::size_of::<N>()*3*masses.len()+(3*masses.len()+10)*17*8;
        assert_eq!(plan.bytes,bound);
        let mut rank=n.clone();rank.add_assign(&N::from_u64(13));
        let (actual,(stream,local))=select_merged_rank1233(&masses,rank.clone(),|i,r|{
            assert!(i%2==0&&r<&n);let mut order=r.clone();order.multiply_u64_assign(3);order.add_assign(&N::from_u64((i/2) as u64));Ok((order,(i,r.clone())))
        }).unwrap();
        let mut expected=rank.clone();let rem=expected.div_rem_u64_assign(3).unwrap();
        assert_eq!(actual,rank);assert_eq!((stream,local),(rem as usize*2,expected));
        let mut invalid_rank=n.clone();invalid_rank.multiply_u64_assign(3);
        let invalid=select_merged_rank1233(&masses,invalid_rank,|_,_|->Result<(usize,()),RelQueryError>{panic!("invalid rank must not probe")});
        assert_eq!(invalid,Err(RelQueryError::InconsistentIncrementalDelta));
        let mut scratch=N::try_with_limb_capacity(17).unwrap();let cap=scratch.limb_capacity();
        for _ in 0..32{scratch.clone_from(&n);scratch.multiply_u64_assign(3);scratch.checked_sub_assign(&n);scratch.clear();assert_eq!(scratch.limb_capacity(),cap);}
        assert!(N::try_with_limb_capacity(usize::MAX).is_err());
        println!("CONT1235_RANK_SCRATCH streams={} limb_capacity={} workspace_bound={} PASS",masses.len(),cap,plan.bytes);
    }

    #[test]
    fn cont1232_nonidentical_forest_exact_transitions(){
        let (ctx,reg,eq,a,b)=setup();
        let q=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:0,right_column:0,equivalence:eq};
        let queries=[q.clone(),RelExpr::Project{input:Box::new(q.clone()),columns:vec![0,1]},RelExpr::FilterEqConst{input:Box::new(q),column:0,value:Value::Text("a".into()),equivalence:eq},RelExpr::Scan(b)];
        let plans=queries.iter().map(|q|Arc::new(RelDifferentialProgram::compile(q,&ctx,&reg).unwrap())).collect::<Vec<_>>();
        let h=|slot|StableRowHandle{slot,generation:0};let row=|s:&str,i|vec![Value::Text(s.into()),Value::I64(i)];
        let inputs=BTreeMap::from([(a,vec![(h(0),row("A",1)),(h(1),row("b",2))]),(b,vec![(h(0),row("a",3)),(h(1),row("b",4))])]);
        let mut work=OccurrenceWork1105::new(65536);let mut forest=OrderedOccurrenceForest1232::bootstrap(&ctx,&reg);
        for (&r,rows) in &inputs{forest.add_initial_rows(r,rows.clone(),&mut work).unwrap();}
        let mut shared=plans.iter().map(|p|forest.build(p.clone(),&mut work).unwrap().unwrap()).collect::<Vec<_>>();
        let mut separate=plans.iter().map(|p|OrderedOccurrenceGraph1105::build(p.clone(),&inputs,&reg,&mut OccurrenceWork1105::new(65536)).unwrap().unwrap()).collect::<Vec<_>>();
        let eq_graph=|a:&OrderedOccurrenceGraph1105,b:&OrderedOccurrenceGraph1105|assert_eq!(a.placed_occurrences1106().map(|(h,e)|(h,e.clone())).collect::<Vec<_>>(),b.placed_occurrences1106().map(|(h,e)|(h,e.clone())).collect::<Vec<_>>());
        assert!(forest.reused_nodes()>0);let bootstrap_reuse=forest.reused_nodes();drop(forest);
        for (a,b) in shared.iter().zip(&separate){eq_graph(a,b);}
        let mut total=0;
        for changes in [PersistentOrdMap::from_iter([(a,vec![ScanOccurrenceChange1105{handle:h(2),before:None,after:Some(row("a",9))}])]),PersistentOrdMap::from_iter([(b,vec![ScanOccurrenceChange1105{handle:h(0),before:Some(row("a",3)),after:Some(row("B",5))}])]),PersistentOrdMap::from_iter([(a,vec![ScanOccurrenceChange1105{handle:h(2),before:Some(row("a",9)),after:None}])])]{
            let pinned=shared.clone();let originals=pinned.iter().map(|g|g.occurrences().cloned().collect::<Vec<_>>()).collect::<Vec<_>>();
            let mut forest=OrderedOccurrenceForest1232::transition(&ctx,&reg,changes.clone());let mut work=OccurrenceWork1105::new(65536);
            for i in 0..shared.len(){let (s,sd)=forest.advance(&shared[i],&mut work).unwrap();let (u,ud)=separate[i].advance(&changes,&reg,&mut OccurrenceWork1105::new(65536)).unwrap();assert_eq!(sd,ud);eq_graph(&s,&u);shared[i]=s;separate[i]=u;}
            assert!(forest.reused_nodes()>0);total+=forest.reused_nodes();for (g,w) in pinned.iter().zip(originals){assert_eq!(g.occurrences().cloned().collect::<Vec<_>>(),w);}
        }
        let mut insufficient=OccurrenceWork1105::new(1);let mut forest=OrderedOccurrenceForest1232::bootstrap(&ctx,&reg);
        assert!(matches!(forest.add_initial_rows(a,inputs[&a].clone(),&mut insufficient),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)));
        println!("CONT1232_FOREST bootstrap_reuse={bootstrap_reuse} signed_reuse={total} placements_exact=true pinned=true PASS");
    }

    #[test]
    fn cont1234_source_payload_forest_budget(){
        let (ctx,reg,_,a,b)=setup();
        let union=RelExpr::Union{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b))};
        let queries=[union.clone(),RelExpr::Project{input:Box::new(union),columns:vec![0]}];
        let plans=queries.iter().map(|q|Arc::new(RelDifferentialProgram::compile(q,&ctx,&reg).unwrap())).collect::<Vec<_>>();
        let h=|slot|StableRowHandle{slot,generation:0};
        let row=|s:&str,i|vec![Value::Text(s.into()),Value::I64(i)];
        let inputs=BTreeMap::from([(a,vec![(h(0),row("a",1))]),(b,vec![(h(0),row("b",2))])]);
        let mut boot=OrderedOccurrenceForest1232::bootstrap(&ctx,&reg);let mut initial=OccurrenceWork1105::new(65536);
        for (&r,rows) in &inputs{boot.add_initial_rows(r,rows.clone(),&mut initial).unwrap();}
        let graphs=plans.iter().map(|p|boot.build(p.clone(),&mut initial).unwrap().unwrap()).collect::<Vec<_>>();
        assert!(boot.reused_nodes()>0);drop(boot);
        let pinned=graphs.iter().map(|g|g.occurrences().cloned().collect::<Vec<_>>()).collect::<Vec<_>>();
        let long=row(&"z".repeat(4096),3);
        let changes=PersistentOrdMap::from_iter([(a,vec![ScanOccurrenceChange1105{handle:h(1),before:None,after:Some(long.clone())}])]);
        let counts=BTreeMap::from([(a,2),(b,1)]);let changed=BTreeMap::from([(a,1)]);
        let bound=plans.iter().enumerate().map(|(i,p)|OccurrenceAdmissionPlan1107::compile(p).unwrap().unwrap().forest_bound1234(&counts,&changed,i).unwrap().work).sum::<usize>();
        let run=|limit|{
            let mut work=OccurrenceWork1105::new(limit);
            work.measure_payload_row(&long);
            let mut forest=OrderedOccurrenceForest1232::transition(&ctx,&reg,changes.clone());
            for g in &graphs{
                let (next,delta)=forest.advance(g,&mut work)?;
                let (independent,exact)=g.advance(&changes,&reg,&mut OccurrenceWork1105::new(65536))?;
                assert_eq!(delta,exact);
                assert_eq!(next.occurrences().cloned().collect::<Vec<_>>(),independent.occurrences().cloned().collect::<Vec<_>>());
            }
            Ok::<_,RelQueryError>((work.used(),work.payload_used(),forest.reused_nodes()))
        };
        let (actual,payload_used,reuse)=run(bound).unwrap();assert!(actual<=bound&&payload_used>=8192&&reuse>0);
        assert!(matches!(run(actual-1),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)));
        assert!(matches!(run(0),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)));
        for (g,old) in graphs.iter().zip(pinned){assert_eq!(g.occurrences().cloned().collect::<Vec<_>>(),old);}
        println!("CONT1234_PAYLOAD bound={bound} actual={actual} payload={payload_used} reuse={reuse} aggregate_rejection=true pinned=true PASS");
    }

    #[test]
    fn cont1216_tree_group_output_budget(){
        let (mut context,registry,eq,left,right)=setup();let third=SemanticId::new(121603);let int=SemanticId::new(101);
        let relations=[left,right,third];let mut schema=Schema::new(context.schema.revision);
        for id in relations{schema.define_relation(RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::Text),TypeExpr::Scalar(ScalarType::I64)],semantics:RelationSemantics::Bag{column_equivalences:vec![eq,int]}}).unwrap();}context.schema=schema;
        let join=|l,r,lc,rc|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:eq};
        let q=RelExpr::Group{input:Box::new(join(join(RelExpr::Scan(left),RelExpr::Scan(right),0,0),RelExpr::Scan(third),2,0)),group_columns:vec![1,3,5],group_equivalences:vec![int;3],aggregate:AggregateSpec::Count{result_equivalence:int}};
        let plan=Arc::new(RelDifferentialProgram::compile(&q,&context,&registry).unwrap());assert!(OrderedOccurrenceGraph1105::projected_tree_bootstrap1216(&plan).unwrap());
        let h=|i|StableRowHandle{slot:i,generation:0};let row=|i|vec![Value::Text("A".into()),Value::I64(i as i64)];
        let inputs=|n|relations.into_iter().map(|r|(r,(0..n).map(|i|(h(i),row(i))).collect::<Vec<_>>())).collect::<BTreeMap<_,_>>();
        let limit=8192;let mut capped=OccurrenceWork1105::new(limit);
        assert!(matches!(OrderedOccurrenceGraph1105::build(plan.clone(),&inputs(64),&registry,&mut capped),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)));assert!(capped.used()<=limit);
        let graph=OrderedOccurrenceGraph1105::build(plan,&inputs(2),&registry,&mut OccurrenceWork1105::new(limit)).unwrap().unwrap();
        let original=graph.occurrences().cloned().collect::<Vec<_>>();assert_eq!(original.len(),8);
        let changes=relations.into_iter().map(|r|(r,(2..64).map(|i|ScanOccurrenceChange1105{handle:h(i),before:None,after:Some(row(i))}).collect::<Vec<_>>())).collect::<PersistentOrdMap<_,_>>();
        let mut capped=OccurrenceWork1105::new(limit);assert!(matches!(graph.advance(&changes,&registry,&mut capped),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)));assert!(capped.used()<=limit);assert_eq!(graph.occurrences().cloned().collect::<Vec<_>>(),original);
        let changes=PersistentOrdMap::from_iter([(left,vec![ScanOccurrenceChange1105{handle:h(2),before:None,after:Some(row(2))}])]);let (next,delta)=graph.advance(&changes,&registry,&mut OccurrenceWork1105::new(limit)).unwrap();assert_eq!(next.len(),12);assert_eq!(delta.len(),4);assert_eq!(graph.occurrences().cloned().collect::<Vec<_>>(),original);
        println!("CONT1216_PROJECTED_BUDGET groups={} limit={limit} rejected_bootstrap_and_patch=true pinned_retry=true PASS",64usize.pow(3));
    }

    #[test]
    fn cont1105_group_sum_empty_representative_and_generation() {
        let (mut ctx,mut reg,text_eq,rel,_)=setup();let eq=SemanticId::new(6500);
        ctx.environment.pin_module(eq,reg.install_equivalence(EquivalenceModule::F64Bitwise));
        let mut schema=Schema::new(ctx.schema.revision);
        schema.define_relation(RelationDef{id:rel,columns:vec![TypeExpr::Scalar(ScalarType::Text),TypeExpr::Scalar(ScalarType::F64)],semantics:RelationSemantics::Bag{column_equivalences:vec![text_eq,eq]}}).unwrap();ctx.schema=schema;
        let expressions=[RelExpr::Group{input:Box::new(RelExpr::Scan(rel)),group_columns:vec![],group_equivalences:vec![],aggregate:AggregateSpec::ExactF64Sum{value_column:1,result_equivalence:eq}},RelExpr::Group{input:Box::new(RelExpr::Scan(rel)),group_columns:vec![0],group_equivalences:vec![text_eq],aggregate:AggregateSpec::ExactF64Sum{value_column:1,result_equivalence:eq}}];
        let mut inputs=Vec::<(StableRowHandle,Row)>::new();let h=|slot,generation|StableRowHandle{slot,generation};let row=|key:&str,value:f64|vec![Value::Text(key.into()),Value::F64Bits(value.to_bits())];
        let mut graphs=expressions.iter().map(|e|OrderedOccurrenceGraph1105::build(Arc::new(RelDifferentialProgram::compile(e,&ctx,&reg).unwrap()),&BTreeMap::from([(rel,vec![])]),&reg,&mut OccurrenceWork1105::new(1000)).unwrap().unwrap()).collect::<Vec<_>>();
        let oracle=|graphs:&[OrderedOccurrenceGraph1105],inputs:&[(StableRowHandle,Row)]|{let mut model=FiniteModel::default();model.relations.insert(rel,inputs.iter().map(|(_,r)|r.clone()).collect::<Vec<_>>());for (expr,g) in expressions.iter().zip(graphs){assert_eq!(g.occurrences().map(|e|e.row.as_ref().clone()).collect::<Vec<_>>(),expr.evaluate(&model,&ctx,&reg).unwrap().into_rows());}};
        oracle(&graphs,&inputs);
        let mut apply=|changes:Vec<ScanOccurrenceChange1105>|{for ch in &changes{if ch.before.is_some(){inputs.retain(|(handle,_)|*handle!=ch.handle);}if let Some(row)=&ch.after{inputs.push((ch.handle,row.clone()));}}inputs.sort_by_key(|(h,_)|*h);let changes=PersistentOrdMap::from_iter([(rel,changes)]);for g in &mut graphs{*g=g.advance(&changes,&reg,&mut OccurrenceWork1105::new(1000)).unwrap().0;}oracle(&graphs,&inputs);};
        apply(vec![ScanOccurrenceChange1105{handle:h(0,0),before:None,after:Some(row("A",1e30))},ScanOccurrenceChange1105{handle:h(3,0),before:None,after:Some(row("a",0.125))},ScanOccurrenceChange1105{handle:h(6,0),before:None,after:Some(row("a",-1e30))}]);
        apply(vec![ScanOccurrenceChange1105{handle:h(0,0),before:Some(row("A",1e30)),after:None},ScanOccurrenceChange1105{handle:h(6,0),before:Some(row("a",-1e30)),after:None}]);
        apply(vec![ScanOccurrenceChange1105{handle:h(3,0),before:Some(row("a",0.125)),after:None}]);
        apply(vec![ScanOccurrenceChange1105{handle:h(0,1),before:None,after:Some(row("a",-0.5))}]);
        assert!(matches!(graphs[0].advance(&PersistentOrdMap::from_iter([(rel,vec![ScanOccurrenceChange1105{handle:h(0,0),before:Some(row("a",-0.5)),after:None}])]),&reg,&mut OccurrenceWork1105::new(1000)),Err(RelQueryError::InconsistentIncrementalDelta)));
        println!("CONT1105_SUM,global_and_keyed,empty_and_generation,PASS");
    }

    #[test]
    fn cont1105_join_fanout_budget_and_fixed_suffix() {
        let (context,registry,eq,left,right)=setup();let expr=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(left)),right:Box::new(RelExpr::Scan(right)),left_column:0,right_column:0,equivalence:eq};let program=Arc::new(RelDifferentialProgram::compile(&expr,&context,&registry).unwrap());
        let h=|slot|StableRowHandle{slot,generation:0};let row=|s:&str,v|vec![Value::Text(s.into()),Value::I64(v)];
        let mut measured=Vec::new();for n in [4096,32768]{let inputs=BTreeMap::from([(left,vec![(h(0),row("cold",1))]),(right,(0..n).map(|i|(h(i),row(if i==0{"cold"}else{"hot"},i as i64))).collect())]);let graph=OrderedOccurrenceGraph1105::build(program.clone(),&inputs,&registry,&mut OccurrenceWork1105::new(n*30)).unwrap().unwrap();assert_eq!(graph.len(),1);
            let changes=PersistentOrdMap::from_iter([(left,vec![ScanOccurrenceChange1105{handle:h(0),before:Some(row("cold",1)),after:Some(row("cold",2))}])]);let mut work=OccurrenceWork1105::new(50);let phase=cfmd_allocator::AllocationPhase::start("cont1105_fixed_join_suffix");let (next,delta)=graph.advance(&changes,&registry,&mut work).unwrap();drop(phase);assert_eq!(delta.len(),1);assert_eq!(next.len(),1);measured.push(work.used());
            let hot=PersistentOrdMap::from_iter([(left,vec![ScanOccurrenceChange1105{handle:h(1),before:None,after:Some(row("HOT",3))}])]);assert!(matches!(graph.advance(&hot,&registry,&mut OccurrenceWork1105::new(100)),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)));assert_eq!(graph.len(),1);println!("CONT1105_FANOUT,{n},fixed_work={},oversized_rejected,PASS",work.used());}
        assert_eq!(measured[0],measured[1]);
    }

}

#[cfg(test)]
mod positive_recursive_query_tests {
    use super::*;
    use kernel_model::FiniteModel;
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
        TypeExpr,
    };
    use kernel_semantics::{EquivalenceModule, SemanticRegistry};
    use kernel_types::{RevisionId, SchemaRevisionId, SemanticEnvId, SemanticId};

    fn bag_type() -> RelType {
        RelType {
            columns: vec![kernel_schema::TypeExpr::Scalar(
                kernel_schema::ScalarType::I64,
            )],
            semantics: kernel_schema::RelationSemantics::Bag {
                column_equivalences: vec![],
            },
        }
    }

    fn empty_context() -> (
        kernel_schema::SemanticContext,
        kernel_semantics::SemanticRegistry,
    ) {
        (
            kernel_schema::SemanticContext {
                schema: kernel_schema::Schema::new(kernel_types::SchemaRevisionId::new(1)),
                environment: kernel_schema::SemanticEnvironment::new(
                    kernel_types::SemanticEnvId::new(1),
                ),
            },
            kernel_semantics::SemanticRegistry::default(),
        )
    }

    #[test]
    fn fixpoint_call_returns_compact_exact_finite_bag_weights() {
        let call = FixpointCall {
            result_type: bag_type(),
            atoms: vec![
                PositiveRecursiveRowAtom {
                    row: vec![Value::I64(1)],
                    seed_multiplicity: 2,
                },
                PositiveRecursiveRowAtom {
                    row: vec![Value::I64(2)],
                    seed_multiplicity: 0,
                },
            ],
            rules: vec![PositiveRecursiveRowRule {
                body: vec![0, 0],
                head: 1,
                coefficient: 3,
            }],
        };
        let (context, registry) = empty_context();
        let result = call.evaluate_compact(&context, &registry).unwrap();
        assert_eq!(result.entries().len(), 2);
        assert_eq!(
            result.entries()[1].1,
            kernel_fixpoint::NaturalInfinity::finite_u64(12)
        );
        assert!(result.require_finite().is_ok());
    }

    #[test]
    fn fixpoint_call_reports_nonfinite_without_expanding_rows() {
        let call = FixpointCall {
            result_type: bag_type(),
            atoms: vec![PositiveRecursiveRowAtom {
                row: vec![Value::I64(1)],
                seed_multiplicity: 1,
            }],
            rules: vec![PositiveRecursiveRowRule {
                body: vec![0],
                head: 0,
                coefficient: 1,
            }],
        };
        let (context, registry) = empty_context();
        let result = call.evaluate_compact(&context, &registry).unwrap();
        assert_eq!(result.entries().len(), 1);
        assert!(result.entries()[0].1.is_infinite());
        assert_eq!(
            result.require_finite(),
            Err(RelQueryError::NonFiniteRecursiveMultiplicity)
        );
    }

    #[test]
    fn hostile_fixpoint_call_rejects_atom_outside_finite_carrier() {
        let call = FixpointCall {
            result_type: bag_type(),
            atoms: vec![PositiveRecursiveRowAtom {
                row: vec![Value::I64(1)],
                seed_multiplicity: 1,
            }],
            rules: vec![PositiveRecursiveRowRule {
                body: vec![7],
                head: 0,
                coefficient: 1,
            }],
        };
        let (context, registry) = empty_context();
        assert_eq!(
            call.evaluate_compact(&context, &registry),
            Err(RelQueryError::RecursiveAtomOutsideCarrier)
        );
    }

    #[test]
    fn set_union_and_difference_execution_certificates_reuse_gamma_support_as_relation_witness() {
        let eq = SemanticId::new(91_000);
        let left = SemanticId::new(91_001);
        let right = SemanticId::new(91_002);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(910));
        environment.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(910));
        for relation in [left, right] {
            schema
                .define_relation(RelationDef {
                    id: relation,
                    columns: vec![TypeExpr::Scalar(ScalarType::Text)],
                    semantics: RelationSemantics::Set {
                        column_equivalences: vec![eq],
                    },
                })
                .unwrap();
        }
        let context = SemanticContext {
            schema,
            environment,
        };
        let mut model = FiniteModel::default();
        model.relations.insert(
            left,
            vec![
                vec![Value::Text("Alpha".into())],
                vec![Value::Text("beta".into())],
            ],
        );
        model.relations.insert(
            right,
            vec![
                vec![Value::Text("ALPHA".into())],
                vec![Value::Text("Gamma".into())],
            ],
        );
        let query = RelExpr::Union {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(right)),
        };
        let (value, certificate) = query
            .evaluate_with_occurrence_certificate(&model, &context, &registry)
            .unwrap();
        assert_eq!(value.rows().len(), 3);
        assert_eq!(certificate.row_count(), 3);
        let witness = RelationBaseWitness::from_occurrence_certificate(
            RevisionId::new(0),
            SemanticId::new(91_003),
            certificate.clone(),
            query.typecheck(&context, &registry).unwrap(),
            &context,
            &registry,
        )
        .unwrap();
        assert!(certificate.shares_occurrence_root_with(&witness));

        let difference = RelExpr::Difference {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(right)),
        }
        .prepare(&context, &registry)
        .unwrap();
        assert!(difference.emits_occurrence_certificate());
        let (value, certificate) = difference
            .evaluate_with_occurrence_certificate(&model, &context, &registry)
            .unwrap();
        assert_eq!(value.rows(), &[vec![Value::Text("beta".into())]]);
        let witness = RelationBaseWitness::from_occurrence_certificate(
            RevisionId::new(0),
            SemanticId::new(91_004),
            certificate.clone(),
            difference.result_type().clone(),
            &context,
            &registry,
        )
        .unwrap();
        assert!(certificate.shares_occurrence_root_with(&witness));
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    fn quotient_operators_emit_exact_occurrence_certificate_without_second_gamma_pass() {
        let text_eq = SemanticId::new(91_020);
        let i64_eq = SemanticId::new(91_021);
        let set_relation = SemanticId::new(91_022);
        let bag_relation = SemanticId::new(91_023);
        let target = SemanticId::new(91_024);
        let mut registry = SemanticRegistry::default();
        let text_digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let i64_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(912));
        environment.pin_module(text_eq, text_digest);
        environment.pin_module(i64_eq, i64_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(912));
        schema
            .define_relation(RelationDef {
                id: set_relation,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::Text),
                    TypeExpr::Scalar(ScalarType::I64),
                ],
                semantics: RelationSemantics::Set {
                    column_equivalences: vec![text_eq, i64_eq],
                },
            })
            .unwrap();
        schema
            .define_relation(RelationDef {
                id: bag_relation,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::Text),
                    TypeExpr::Scalar(ScalarType::I64),
                ],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![text_eq, i64_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let mut model = FiniteModel::default();
        let rows = vec![
            vec![Value::Text("Alpha".into()), Value::I64(1)],
            vec![Value::Text("ALPHA".into()), Value::I64(2)],
            vec![Value::Text("Beta".into()), Value::I64(3)],
        ];
        model.relations.insert(set_relation, rows.clone());
        model.relations.insert(bag_relation, rows);

        let queries = [
            RelExpr::Project {
                input: Box::new(RelExpr::Scan(set_relation)),
                columns: vec![0],
            },
            RelExpr::Distinct {
                input: Box::new(RelExpr::Project {
                    input: Box::new(RelExpr::Scan(bag_relation)),
                    columns: vec![0],
                }),
                column_equivalences: vec![text_eq],
            },
        ];

        for query in queries {
            let prepared = query.prepare(&context, &registry).unwrap();
            assert!(prepared.emits_occurrence_certificate());
            let (value, certificate) = prepared
                .evaluate_with_occurrence_certificate(&model, &context, &registry)
                .unwrap();
            assert_eq!(value.rows().len(), 2);
            assert_eq!(certificate.row_count(), 2);
            let witness = RelationBaseWitness::from_occurrence_certificate(
                RevisionId::new(0),
                target,
                certificate.clone(),
                prepared.result_type().clone(),
                &context,
                &registry,
            )
            .unwrap();
            assert!(certificate.shares_occurrence_root_with(&witness));
        }

        let bag_projection = RelExpr::Project {
            input: Box::new(RelExpr::Scan(bag_relation)),
            columns: vec![0],
        }
        .prepare(&context, &registry)
        .unwrap();
        assert!(!bag_projection.emits_occurrence_certificate());
        assert_eq!(
            bag_projection
                .evaluate_with_occurrence_certificate(&model, &context, &registry)
                .unwrap_err(),
            RelQueryError::CanonicalObservationUnavailable
        );

        let group = RelExpr::Group {
            input: Box::new(RelExpr::Scan(bag_relation)),
            group_columns: vec![0],
            group_equivalences: vec![text_eq],
            aggregate: AggregateSpec::Count {
                result_equivalence: i64_eq,
            },
        }
        .prepare(&context, &registry)
        .unwrap();
        assert!(!group.emits_occurrence_certificate());
        assert_eq!(
            group
                .evaluate_with_occurrence_certificate(&model, &context, &registry)
                .unwrap_err(),
            RelQueryError::CanonicalObservationUnavailable
        );
    }

    #[test]
    fn set_join_composes_child_full_row_certificates_without_output_recanonicalization() {
        let text_eq = SemanticId::new(91_080);
        let i64_eq = SemanticId::new(91_081);
        let left = SemanticId::new(91_082);
        let right = SemanticId::new(91_083);
        let target = SemanticId::new(91_084);
        let mut registry = SemanticRegistry::default();
        let text_digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let i64_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(916));
        environment.pin_module(text_eq, text_digest);
        environment.pin_module(i64_eq, i64_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(916));
        for relation in [left, right] {
            schema
                .define_relation(RelationDef {
                    id: relation,
                    columns: vec![
                        TypeExpr::Scalar(ScalarType::Text),
                        TypeExpr::Scalar(ScalarType::I64),
                    ],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![text_eq, i64_eq],
                    },
                })
                .unwrap();
        }
        let context = SemanticContext {
            schema,
            environment,
        };
        let mut model = FiniteModel::default();
        model.relations.insert(
            left,
            vec![
                vec![Value::Text("Alpha".into()), Value::I64(1)],
                vec![Value::Text("Beta".into()), Value::I64(2)],
            ],
        );
        model.relations.insert(
            right,
            vec![
                vec![Value::Text("ALPHA".into()), Value::I64(10)],
                vec![Value::Text("alpha".into()), Value::I64(11)],
                vec![Value::Text("Gamma".into()), Value::I64(12)],
            ],
        );

        let distinct = |relation| RelExpr::Distinct {
            input: Box::new(RelExpr::Scan(relation)),
            column_equivalences: vec![text_eq, i64_eq],
        };
        let query = RelExpr::JoinEq {
            left: Box::new(distinct(left)),
            right: Box::new(distinct(right)),
            left_column: 0,
            right_column: 0,
            equivalence: text_eq,
        };
        let prepared = query.prepare(&context, &registry).unwrap();
        assert!(prepared.emits_occurrence_certificate());
        let (value, certificate) = prepared
            .evaluate_with_occurrence_certificate(&model, &context, &registry)
            .unwrap();
        assert_eq!(value.rows().len(), 2);
        assert!(value.rows().iter().all(|row| {
            matches!(&row[0], Value::Text(value) if value.eq_ignore_ascii_case("alpha"))
                && matches!(&row[2], Value::Text(value) if value.eq_ignore_ascii_case("alpha"))
        }));
        assert_eq!(certificate.row_count(), 2);
        let witness = RelationBaseWitness::from_occurrence_certificate(
            RevisionId::new(0),
            target,
            certificate.clone(),
            prepared.result_type().clone(),
            &context,
            &registry,
        )
        .unwrap();
        assert!(certificate.shares_occurrence_root_with(&witness));

        let unsupported = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(distinct(right)),
            left_column: 0,
            right_column: 0,
            equivalence: text_eq,
        }
        .prepare(&context, &registry)
        .unwrap();
        assert!(!unsupported.emits_occurrence_certificate());
        assert_eq!(
            unsupported
                .evaluate_with_occurrence_certificate(&model, &context, &registry)
                .unwrap_err(),
            RelQueryError::CanonicalObservationUnavailable
        );
    }

    #[test]
    #[ignore = "manual release-mode compositional Set Join occurrence certificate benchmark"]
    fn set_join_compositional_occurrence_certificate_scale_benchmark() {
        use std::hint::black_box;
        use std::time::Instant;

        let i64_eq = SemanticId::new(91_090);
        let left = SemanticId::new(91_091);
        let right = SemanticId::new(91_092);
        let target = SemanticId::new(91_093);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(917));
        environment.pin_module(i64_eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(917));
        for relation in [left, right] {
            schema
                .define_relation(RelationDef {
                    id: relation,
                    columns: vec![
                        TypeExpr::Scalar(ScalarType::I64),
                        TypeExpr::Scalar(ScalarType::I64),
                    ],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![i64_eq, i64_eq],
                    },
                })
                .unwrap();
        }
        let context = SemanticContext {
            schema,
            environment,
        };
        let rows = 100_000usize;
        let mut model = FiniteModel::default();
        model.relations.insert(
            left,
            (0..rows)
                .map(|index| {
                    vec![
                        Value::I64(i64::try_from(index).expect("fixture value fits i64")),
                        Value::I64(i64::try_from(index).expect("fixture value fits i64")),
                    ]
                })
                .collect(),
        );
        model.relations.insert(
            right,
            (0..rows)
                .map(|index| {
                    vec![
                        Value::I64(i64::try_from(index).expect("fixture value fits i64")),
                        Value::I64(
                            i64::try_from(index)
                                .expect("fixture index fits i64")
                                .wrapping_mul(3),
                        ),
                    ]
                })
                .collect(),
        );
        let distinct = |relation| RelExpr::Distinct {
            input: Box::new(RelExpr::Scan(relation)),
            column_equivalences: vec![i64_eq, i64_eq],
        };
        let prepared = RelExpr::JoinEq {
            left: Box::new(distinct(left)),
            right: Box::new(distinct(right)),
            left_column: 0,
            right_column: 0,
            equivalence: i64_eq,
        }
        .prepare(&context, &registry)
        .unwrap();
        assert!(prepared.emits_occurrence_certificate());

        for run in 1..=3 {
            let baseline_start = Instant::now();
            let value = prepared.evaluate(&model, &context, &registry).unwrap();
            let witness = RelationBaseWitness::build(
                RevisionId::new(0),
                target,
                value.rows(),
                prepared.result_type().clone(),
                &context,
                &registry,
            )
            .unwrap();
            let baseline = baseline_start.elapsed();
            drop(witness);

            let certified_start = Instant::now();
            let (value, certificate) = prepared
                .evaluate_with_occurrence_certificate(&model, &context, &registry)
                .unwrap();
            let witness = RelationBaseWitness::from_occurrence_certificate(
                RevisionId::new(0),
                target,
                certificate,
                prepared.result_type().clone(),
                &context,
                &registry,
            )
            .unwrap();
            let certified = certified_start.elapsed();
            black_box((value, witness));

            eprintln!(
                "SET_JOIN_COMPOSED_OCC_CERT_PERF run={run} rows={rows} baseline_ms={:.3} certified_ms={:.3} ratio={:.3}x",
                baseline.as_secs_f64() * 1_000.0,
                certified.as_secs_f64() * 1_000.0,
                certified.as_secs_f64() / baseline.as_secs_f64(),
            );
        }
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    fn anti_join_composes_left_occurrence_certificate_without_full_row_recanonicalization() {
        let text_eq = SemanticId::new(91_060);
        let i64_eq = SemanticId::new(91_061);
        let source_bag = SemanticId::new(91_062);
        let direct_set = SemanticId::new(91_063);
        let blockers = SemanticId::new(91_064);
        let blockers_second = SemanticId::new(91_065);
        let target = SemanticId::new(91_066);
        let mut registry = SemanticRegistry::default();
        let text_digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let i64_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(914));
        environment.pin_module(text_eq, text_digest);
        environment.pin_module(i64_eq, i64_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(914));
        schema
            .define_relation(RelationDef {
                id: source_bag,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::Text),
                    TypeExpr::Scalar(ScalarType::I64),
                ],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![text_eq, i64_eq],
                },
            })
            .unwrap();
        schema
            .define_relation(RelationDef {
                id: direct_set,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::Text),
                    TypeExpr::Scalar(ScalarType::I64),
                ],
                semantics: RelationSemantics::Set {
                    column_equivalences: vec![text_eq, i64_eq],
                },
            })
            .unwrap();
        for relation in [blockers, blockers_second] {
            schema
                .define_relation(RelationDef {
                    id: relation,
                    columns: vec![TypeExpr::Scalar(ScalarType::Text)],
                    semantics: RelationSemantics::Set {
                        column_equivalences: vec![text_eq],
                    },
                })
                .unwrap();
        }
        let context = SemanticContext {
            schema,
            environment,
        };
        let mut model = FiniteModel::default();
        let source_rows = vec![
            vec![Value::Text("Alpha".into()), Value::I64(1)],
            vec![Value::Text("ALPHA".into()), Value::I64(2)],
            vec![Value::Text("Beta".into()), Value::I64(3)],
            vec![Value::Text("Gamma".into()), Value::I64(4)],
        ];
        model.relations.insert(source_bag, source_rows.clone());
        model.relations.insert(direct_set, source_rows);
        model
            .relations
            .insert(blockers, vec![vec![Value::Text("alpha".into())]]);
        model
            .relations
            .insert(blockers_second, vec![vec![Value::Text("GAMMA".into())]]);

        let left = RelExpr::Distinct {
            input: Box::new(RelExpr::Scan(source_bag)),
            column_equivalences: vec![text_eq, i64_eq],
        };
        let first = RelExpr::AntiJoin {
            left: Box::new(left),
            right: Box::new(RelExpr::Scan(blockers)),
            left_column: 0,
            right_column: 0,
            equivalence: text_eq,
        };
        let prepared = first.prepare(&context, &registry).unwrap();
        assert!(prepared.emits_occurrence_certificate());
        let baseline = prepared.evaluate(&model, &context, &registry).unwrap();
        let (certified, certificate) = prepared
            .evaluate_with_occurrence_certificate(&model, &context, &registry)
            .unwrap();
        assert_eq!(certified, baseline);
        assert_eq!(
            certified.rows(),
            &[
                vec![Value::Text("Beta".into()), Value::I64(3)],
                vec![Value::Text("Gamma".into()), Value::I64(4)],
            ]
        );
        let witness = RelationBaseWitness::from_occurrence_certificate(
            RevisionId::new(0),
            target,
            certificate.clone(),
            prepared.result_type().clone(),
            &context,
            &registry,
        )
        .unwrap();
        assert!(certificate.shares_occurrence_root_with(&witness));

        let nested = RelExpr::AntiJoin {
            left: Box::new(first),
            right: Box::new(RelExpr::Scan(blockers_second)),
            left_column: 0,
            right_column: 0,
            equivalence: text_eq,
        }
        .prepare(&context, &registry)
        .unwrap();
        assert!(nested.emits_occurrence_certificate());
        let (nested_value, nested_certificate) = nested
            .evaluate_with_occurrence_certificate(&model, &context, &registry)
            .unwrap();
        assert_eq!(
            nested_value.rows(),
            &[vec![Value::Text("Beta".into()), Value::I64(3)]]
        );
        assert_eq!(nested_certificate.row_count(), 1);

        let unsupported_direct_scan = RelExpr::AntiJoin {
            left: Box::new(RelExpr::Scan(direct_set)),
            right: Box::new(RelExpr::Scan(blockers)),
            left_column: 0,
            right_column: 0,
            equivalence: text_eq,
        }
        .prepare(&context, &registry)
        .unwrap();
        assert!(!unsupported_direct_scan.emits_occurrence_certificate());
        assert_eq!(
            unsupported_direct_scan
                .evaluate_with_occurrence_certificate(&model, &context, &registry)
                .unwrap_err(),
            RelQueryError::CanonicalObservationUnavailable
        );
    }

    #[test]
    fn physical_scan_witness_seeds_compositional_join_and_antijoin_without_recanonicalization() {
        let text_eq = SemanticId::new(91_067);
        let i64_eq = SemanticId::new(91_068);
        let source = SemanticId::new(91_069);
        let blockers = SemanticId::new(910_691);
        let mut registry = SemanticRegistry::default();
        let text_digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let i64_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(915));
        environment.pin_module(text_eq, text_digest);
        environment.pin_module(i64_eq, i64_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(915));
        schema
            .define_relation(RelationDef {
                id: source,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::Text),
                    TypeExpr::Scalar(ScalarType::I64),
                ],
                semantics: RelationSemantics::Set {
                    column_equivalences: vec![text_eq, i64_eq],
                },
            })
            .unwrap();
        schema
            .define_relation(RelationDef {
                id: blockers,
                columns: vec![TypeExpr::Scalar(ScalarType::Text)],
                semantics: RelationSemantics::Set {
                    column_equivalences: vec![text_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let source_rows = vec![
            vec![Value::Text("Alpha".into()), Value::I64(1)],
            vec![Value::Text("Beta".into()), Value::I64(2)],
            vec![Value::Text("Gamma".into()), Value::I64(3)],
        ];
        let mut model = FiniteModel::default();
        model.relations.insert(source, source_rows.clone());
        model
            .relations
            .insert(blockers, vec![vec![Value::Text("ALPHA".into())]]);
        let source_type = RelExpr::Scan(source)
            .typecheck(&context, &registry)
            .unwrap();
        let witness = RelationBaseWitness::build(
            RevisionId::new(0),
            source,
            &source_rows,
            source_type,
            &context,
            &registry,
        )
        .unwrap();
        let handles = (0..source_rows.len())
            .map(|slot| kernel_types::StableRowHandle {
                slot,
                generation: 0,
            })
            .collect::<Vec<_>>();
        let seed = witness.scan_occurrence_seed(&handles).unwrap();
        let scan_seeds = BTreeMap::from([(source, seed)]);
        let seeded_relations = BTreeSet::from([source]);

        let anti = RelExpr::AntiJoin {
            left: Box::new(RelExpr::Scan(source)),
            right: Box::new(RelExpr::Scan(blockers)),
            left_column: 0,
            right_column: 0,
            equivalence: text_eq,
        }
        .prepare(&context, &registry)
        .unwrap();
        assert!(!anti.emits_occurrence_certificate());
        assert!(anti.emits_occurrence_certificate_with_scan_seeds(&seeded_relations));
        let baseline = anti.evaluate(&model, &context, &registry).unwrap();
        let (certified, cert) = anti
            .evaluate_with_occurrence_certificate_seeded(&model, &context, &registry, &scan_seeds)
            .unwrap();
        assert_eq!(certified, baseline);
        assert_eq!(cert.row_count(), 2);

        let join = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(source)),
            right: Box::new(RelExpr::Scan(source)),
            left_column: 0,
            right_column: 0,
            equivalence: text_eq,
        }
        .prepare(&context, &registry)
        .unwrap();
        assert!(!join.emits_occurrence_certificate());
        assert!(join.emits_occurrence_certificate_with_scan_seeds(&seeded_relations));
        let baseline = join.evaluate(&model, &context, &registry).unwrap();
        let (certified, cert) = join
            .evaluate_with_occurrence_certificate_seeded(&model, &context, &registry, &scan_seeds)
            .unwrap();
        assert_eq!(certified, baseline);
        assert_eq!(cert.row_count(), 3);
    }

    #[test]
    fn scan_occurrence_seed_advances_in_logical_survivor_order_without_recanonicalizing_base() {
        let text_eq = SemanticId::new(9_106_910);
        let source = SemanticId::new(9_106_911);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(9_161));
        environment.pin_module(text_eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(9_161));
        schema
            .define_relation(RelationDef {
                id: source,
                columns: vec![TypeExpr::Scalar(ScalarType::Text)],
                semantics: RelationSemantics::Set {
                    column_equivalences: vec![text_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let rows = vec![
            vec![Value::Text("Alpha".into())],
            vec![Value::Text("Beta".into())],
            vec![Value::Text("Gamma".into())],
        ];
        let ty = RelExpr::Scan(source)
            .typecheck(&context, &registry)
            .unwrap();
        let witness = RelationBaseWitness::build(
            RevisionId::new(0),
            source,
            &rows,
            ty.clone(),
            &context,
            &registry,
        )
        .unwrap();
        let handles = (0..rows.len())
            .map(|slot| kernel_types::StableRowHandle {
                slot,
                generation: 0,
            })
            .collect::<Vec<_>>();
        let seed = witness.scan_occurrence_seed(&handles).unwrap();
        let delta = RelationDelta {
            removed: vec![vec![Value::Text("BETA".into())]],
            inserted: vec![vec![Value::Text("Delta".into())]],
            result_type: ty,
        };
        let next = seed
            .advance_logical_delta(&delta, &context, &registry)
            .unwrap();

        let mut model = FiniteModel::default();
        model.relations.insert(
            source,
            vec![rows[0].clone(), rows[2].clone(), delta.inserted[0].clone()],
        );
        let prepared = RelExpr::Distinct {
            input: Box::new(RelExpr::Scan(source)),
            column_equivalences: vec![text_eq],
        }
        .prepare(&context, &registry)
        .unwrap();
        let seeded = BTreeMap::from([(source, next)]);
        let value = prepared
            .evaluate_seeded(&model, &context, &registry, &seeded)
            .unwrap();
        assert_eq!(value.rows(), model.relations[&source].to_vec().as_slice());
    }

    #[test]
    fn bag_base_witness_fifo_occurrences_match_logical_survivor_order() {
        let text_eq = SemanticId::new(91_069_120);
        let source = SemanticId::new(91_069_121);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(91_631));
        environment.pin_module(text_eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(91_631));
        schema
            .define_relation(RelationDef {
                id: source,
                columns: vec![TypeExpr::Scalar(ScalarType::Text)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![text_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let rows = vec![
            vec![Value::Text("Alpha".into())],
            vec![Value::Text("Beta".into())],
            vec![Value::Text("ALPHA".into())],
            vec![Value::Text("Gamma".into())],
        ];
        let ty = RelExpr::Scan(source)
            .typecheck(&context, &registry)
            .unwrap();
        let witness = RelationBaseWitness::build(
            RevisionId::new(0),
            source,
            &rows,
            ty.clone(),
            &context,
            &registry,
        )
        .unwrap();
        let delta = RelationDelta {
            removed: vec![vec![Value::Text("alpha".into())]],
            inserted: vec![vec![Value::Text("Delta".into())]],
            result_type: ty,
        };
        let next_witness = witness
            .advance(RevisionId::new(1), &delta, &registry)
            .unwrap();
        let seed = next_witness.logical_scan_occurrence_seed().unwrap();
        let expected_rows = [
            rows[1].clone(),
            rows[2].clone(),
            rows[3].clone(),
            delta.inserted[0].clone(),
        ];
        let expected = expected_rows
            .iter()
            .map(|row| canonical_row_key(row, &[text_eq], &context, &registry).unwrap())
            .collect::<Vec<_>>();
        let actual = seed
            .canonical_keys_by_row()
            .iter()
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(actual, expected);
    }

    #[test]
    fn bag_fifo_occurrence_bucket_survives_head_compaction() {
        let eq = SemanticId::new(91_069_122);
        let source = SemanticId::new(91_069_123);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(91_632));
        environment.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(91_632));
        schema
            .define_relation(RelationDef {
                id: source,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let rows = (0..192)
            .flat_map(|i| [vec![Value::I64(0)], vec![Value::I64(i + 1)]])
            .collect::<Vec<_>>();
        let ty = RelExpr::Scan(source)
            .typecheck(&context, &registry)
            .unwrap();
        let witness = RelationBaseWitness::build(
            RevisionId::new(0),
            source,
            &rows,
            ty.clone(),
            &context,
            &registry,
        )
        .unwrap();
        let delta = RelationDelta {
            removed: (0..128).map(|_| vec![Value::I64(0)]).collect(),
            inserted: vec![vec![Value::I64(10_000)]],
            result_type: ty,
        };
        let next = witness
            .advance(RevisionId::new(1), &delta, &registry)
            .unwrap();
        let seed = next.logical_scan_occurrence_seed().unwrap();
        let mut removals = 128usize;
        let mut expected_rows = Vec::new();
        for row in &rows {
            if row == &vec![Value::I64(0)] && removals != 0 {
                removals -= 1;
            } else {
                expected_rows.push(row.clone());
            }
        }
        expected_rows.push(vec![Value::I64(10_000)]);
        let expected = expected_rows
            .iter()
            .map(|row| canonical_row_key(row, &[eq], &context, &registry).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            seed.canonical_keys_by_row()
                .iter()
                .cloned()
                .collect::<Vec<_>>(),
            expected
        );
    }

    #[test]
    #[ignore = "manual release-mode Bag witness-owned Scan evidence publication benchmark"]
    fn bag_runtime_scan_seed_publication_benchmark() {
        use std::hint::black_box;
        use std::time::Instant;
        let eq = SemanticId::new(91_069_124);
        let source = SemanticId::new(91_069_125);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(91_633));
        environment.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(91_633));
        schema
            .define_relation(RelationDef {
                id: source,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let rows = (0..100_000usize)
            .map(|i| {
                vec![Value::I64(
                    i64::try_from(i % 1024).expect("fixture value fits i64"),
                )]
            })
            .collect::<Vec<_>>();
        let ty = RelExpr::Scan(source)
            .typecheck(&context, &registry)
            .unwrap();
        let witness = RelationBaseWitness::build(
            RevisionId::new(0),
            source,
            &rows,
            ty.clone(),
            &context,
            &registry,
        )
        .unwrap();
        let handles = (0..rows.len())
            .map(|slot| kernel_types::StableRowHandle {
                slot,
                generation: 0,
            })
            .collect::<Vec<_>>();
        let dense = witness.scan_occurrence_seed(&handles).unwrap();
        let delta = RelationDelta {
            removed: vec![vec![Value::I64(7)]],
            inserted: vec![vec![Value::I64(2048)]],
            result_type: ty,
        };
        for run in 0..5 {
            let started = Instant::now();
            let next = black_box(&dense)
                .advance_logical_delta(black_box(&delta), &context, &registry)
                .unwrap();
            eprintln!(
                "bag_dense_seed_publish run={run} ms={:.3} rows={}",
                started.elapsed().as_secs_f64() * 1e3,
                next.row_count()
            );
        }
        for run in 0..5 {
            let started = Instant::now();
            let next = black_box(&witness)
                .advance(RevisionId::new(1), black_box(&delta), &registry)
                .unwrap();
            let seed = next.logical_scan_occurrence_seed().unwrap();
            eprintln!(
                "bag_witness_seed_publish run={run} ms={:.3} rows={}",
                started.elapsed().as_secs_f64() * 1e3,
                seed.row_count()
            );
        }
    }

    #[test]
    fn bag_seed_group_churn_keeps_witness_maintained_and_exact_views_coherent() {
        let text_eq = SemanticId::new(91_069_126);
        let i64_eq = SemanticId::new(91_069_127);
        let source = SemanticId::new(91_069_128);
        let mut registry = SemanticRegistry::default();
        let text_digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let i64_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(91_634));
        environment.pin_module(text_eq, text_digest);
        environment.pin_module(i64_eq, i64_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(91_634));
        schema
            .define_relation(RelationDef {
                id: source,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::Text),
                    TypeExpr::Scalar(ScalarType::I64),
                ],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![text_eq, i64_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = RelExpr::Group {
            input: Box::new(RelExpr::Scan(source)),
            group_columns: vec![0],
            group_equivalences: vec![text_eq],
            aggregate: AggregateSpec::Count {
                result_equivalence: i64_eq,
            },
        };
        let output_ty = query.typecheck(&context, &registry).unwrap();
        let mut model = FiniteModel::default();
        model.relations.insert(
            source,
            (0..192usize)
                .map(|i| {
                    let name = match i % 3 {
                        0 => "Alpha",
                        1 => "BETA",
                        _ => "gamma",
                    };
                    vec![
                        Value::Text(name.into()),
                        Value::I64(i64::try_from(i).expect("fixture value fits i64")),
                    ]
                })
                .collect(),
        );
        let ty = RelExpr::Scan(source)
            .typecheck(&context, &registry)
            .unwrap();
        let source_rows = model.relations[&source].to_vec();
        let mut witness = RelationBaseWitness::build(
            RevisionId::new(0),
            source,
            &source_rows,
            ty.clone(),
            &context,
            &registry,
        )
        .unwrap();
        let seeds = BTreeMap::from([(source, witness.logical_scan_occurrence_seed().unwrap())]);
        let mut maintained = MaterializedRelPlanState::build_with_scan_seeds(
            &query, &model, &context, &registry, &seeds,
        )
        .unwrap();

        for step in 0..128usize {
            let removed = model.relations.get_mut(&source).unwrap().remove(0);
            let name = match step % 3 {
                0 => "ALPHA",
                1 => "beta",
                _ => "Gamma",
            };
            let inserted = vec![
                Value::Text(name.into()),
                Value::I64(i64::try_from(10_000 + step).expect("fixture value fits i64")),
            ];
            model
                .relations
                .get_mut(&source)
                .unwrap()
                .push(inserted.clone());
            let delta = RelationDelta {
                removed: vec![removed],
                inserted: vec![inserted],
                result_type: ty.clone(),
            };
            witness = witness
                .advance(RevisionId::new((step + 1) as u64), &delta, &registry)
                .unwrap();
            maintained
                .apply_relation_deltas(&BTreeMap::from([(source, delta)]), &context, &registry)
                .unwrap();
            let maintained_value = maintained.output_value(&context, &registry).unwrap();
            let exact_value = query.evaluate(&model, &context, &registry).unwrap();
            assert!(
                relation_values_semantically_equivalent(
                    &maintained_value,
                    &exact_value,
                    &output_ty,
                    &context,
                    &registry,
                )
                .unwrap()
            );
        }

        let seed = witness.logical_scan_occurrence_seed().unwrap();
        let expected = model.relations[&source]
            .iter()
            .map(|row| canonical_row_key(row, &[text_eq, i64_eq], &context, &registry).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            seed.canonical_keys_by_row()
                .iter()
                .cloned()
                .collect::<Vec<_>>(),
            expected
        );
    }

    #[test]
    fn set_base_witness_owns_logical_scan_evidence_across_bounded_delta() {
        let text_eq = SemanticId::new(9_106_912);
        let source = SemanticId::new(9_106_913);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(9_163));
        environment.pin_module(text_eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(9_163));
        schema
            .define_relation(RelationDef {
                id: source,
                columns: vec![TypeExpr::Scalar(ScalarType::Text)],
                semantics: RelationSemantics::Set {
                    column_equivalences: vec![text_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let rows = vec![
            vec![Value::Text("Alpha".into())],
            vec![Value::Text("Beta".into())],
            vec![Value::Text("Gamma".into())],
        ];
        let ty = RelExpr::Scan(source)
            .typecheck(&context, &registry)
            .unwrap();
        let witness = RelationBaseWitness::build(
            RevisionId::new(0),
            source,
            &rows,
            ty.clone(),
            &context,
            &registry,
        )
        .unwrap();
        let delta = RelationDelta {
            removed: vec![vec![Value::Text("BETA".into())]],
            inserted: vec![vec![Value::Text("Delta".into())]],
            result_type: ty,
        };
        let next_witness = witness
            .advance(RevisionId::new(1), &delta, &registry)
            .unwrap();
        let seed = next_witness.logical_scan_occurrence_seed().unwrap();

        let mut model = FiniteModel::default();
        model.relations.insert(
            source,
            vec![rows[0].clone(), rows[2].clone(), delta.inserted[0].clone()],
        );
        let prepared = RelExpr::Distinct {
            input: Box::new(RelExpr::Scan(source)),
            column_equivalences: vec![text_eq],
        }
        .prepare(&context, &registry)
        .unwrap();
        let seeded = BTreeMap::from([(source, seed)]);
        let value = prepared
            .evaluate_seeded(&model, &context, &registry, &seeded)
            .unwrap();
        assert_eq!(value.rows(), model.relations[&source].to_vec().as_slice());
    }

    #[test]
    #[ignore = "manual release-mode seeded physical Scan certificate benchmark"]
    fn seeded_physical_scan_join_occurrence_certificate_scale_benchmark() {
        use std::hint::black_box;
        use std::time::Instant;

        let eq = SemanticId::new(910_692);
        let source = SemanticId::new(910_693);
        let target = SemanticId::new(910_694);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(916));
        environment.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(916));
        schema
            .define_relation(RelationDef {
                id: source,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Set {
                    column_equivalences: vec![eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let rows = (0..100_000)
            .map(|raw| vec![Value::I64(raw)])
            .collect::<Vec<_>>();
        let mut model = FiniteModel::default();
        model.relations.insert(source, rows.clone());
        let source_type = RelExpr::Scan(source)
            .typecheck(&context, &registry)
            .unwrap();
        let source_witness = RelationBaseWitness::build(
            RevisionId::new(0),
            source,
            &rows,
            source_type,
            &context,
            &registry,
        )
        .unwrap();
        let handles = (0..rows.len())
            .map(|slot| kernel_types::StableRowHandle {
                slot,
                generation: 0,
            })
            .collect::<Vec<_>>();
        let query = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(source)),
            right: Box::new(RelExpr::Scan(source)),
            left_column: 0,
            right_column: 0,
            equivalence: eq,
        }
        .prepare(&context, &registry)
        .unwrap();
        let target_type = query.result_type().clone();
        let seeded_relations = BTreeSet::from([source]);
        assert!(query.emits_occurrence_certificate_with_scan_seeds(&seeded_relations));
        let shared_seed = source_witness.scan_occurrence_seed(&handles).unwrap();

        for run in 0..4 {
            let started = Instant::now();
            let baseline_value = query
                .evaluate(black_box(&model), &context, &registry)
                .unwrap();
            let baseline_rows = baseline_value.into_rows();
            let _baseline_witness = RelationBaseWitness::build(
                RevisionId::new(0),
                target,
                &baseline_rows,
                target_type.clone(),
                &context,
                &registry,
            )
            .unwrap();
            let baseline = started.elapsed();

            let started = Instant::now();
            let seed = source_witness
                .scan_occurrence_seed(black_box(&handles))
                .unwrap();
            let seed_cost = started.elapsed();
            let scan_seeds = BTreeMap::from([(source, seed)]);
            let eval_started = Instant::now();
            let (_certified_value, certificate) = query
                .evaluate_with_occurrence_certificate_seeded(
                    black_box(&model),
                    &context,
                    &registry,
                    &scan_seeds,
                )
                .unwrap();
            let _eval_cost = eval_started.elapsed();
            let adopt_started = Instant::now();
            let _certified_witness = RelationBaseWitness::from_occurrence_certificate(
                RevisionId::new(0),
                target,
                certificate,
                target_type.clone(),
                &context,
                &registry,
            )
            .unwrap();
            let _adopt_cost = adopt_started.elapsed();
            let certified = started.elapsed();

            let shared_started = Instant::now();
            let shared_scan_seeds = BTreeMap::from([(source, shared_seed.clone())]);
            let shared_clone_cost = shared_started.elapsed();
            let shared_eval_started = Instant::now();
            let (_shared_value, shared_certificate) = query
                .evaluate_with_occurrence_certificate_seeded(
                    black_box(&model),
                    &context,
                    &registry,
                    &shared_scan_seeds,
                )
                .unwrap();
            let shared_eval_cost = shared_eval_started.elapsed();
            let shared_adopt_started = Instant::now();
            let _shared_witness = RelationBaseWitness::from_occurrence_certificate(
                RevisionId::new(0),
                target,
                shared_certificate,
                target_type.clone(),
                &context,
                &registry,
            )
            .unwrap();
            let shared_adopt_cost = shared_adopt_started.elapsed();
            let shared_total = shared_started.elapsed();
            eprintln!(
                "seeded_scan_join run={run} baseline_ms={:.3} rebuilt_seed_ms={:.3} rebuilt_total_ms={:.3} rebuilt_ratio={:.3} shared_clone_ms={:.3} shared_eval_ms={:.3} shared_adopt_ms={:.3} shared_total_ms={:.3} shared_ratio={:.3}",
                baseline.as_secs_f64() * 1e3,
                seed_cost.as_secs_f64() * 1e3,
                certified.as_secs_f64() * 1e3,
                certified.as_secs_f64() / baseline.as_secs_f64(),
                shared_clone_cost.as_secs_f64() * 1e3,
                shared_eval_cost.as_secs_f64() * 1e3,
                shared_adopt_cost.as_secs_f64() * 1e3,
                shared_total.as_secs_f64() * 1e3,
                shared_total.as_secs_f64() / baseline.as_secs_f64(),
            );
        }
    }

    #[test]
    #[ignore = "manual release-mode runtime Scan seed publication benchmark"]
    fn runtime_scan_seed_logical_delta_publication_benchmark() {
        use std::hint::black_box;
        use std::time::Instant;

        let eq = SemanticId::new(9_106_920);
        let source = SemanticId::new(9_106_921);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(9_162));
        environment.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(9_162));
        schema
            .define_relation(RelationDef {
                id: source,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Set {
                    column_equivalences: vec![eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let rows = (0..100_000)
            .map(|raw| vec![Value::I64(raw)])
            .collect::<Vec<_>>();
        let ty = RelExpr::Scan(source)
            .typecheck(&context, &registry)
            .unwrap();
        let witness = RelationBaseWitness::build(
            RevisionId::new(0),
            source,
            &rows,
            ty.clone(),
            &context,
            &registry,
        )
        .unwrap();
        let handles = (0..rows.len())
            .map(|slot| kernel_types::StableRowHandle {
                slot,
                generation: 0,
            })
            .collect::<Vec<_>>();
        let seed = witness.scan_occurrence_seed(&handles).unwrap();
        let delta = RelationDelta {
            removed: vec![vec![Value::I64(7)]],
            inserted: vec![vec![Value::I64(100_001)]],
            result_type: ty,
        };
        for run in 0..5 {
            let started = Instant::now();
            let next = black_box(&seed)
                .advance_logical_delta(black_box(&delta), &context, &registry)
                .unwrap();
            eprintln!(
                "runtime_scan_seed_publish run={run} ms={:.3} rows={}",
                started.elapsed().as_secs_f64() * 1e3,
                next.row_count(),
            );
        }

        for run in 0..5 {
            let started = Instant::now();
            let next_witness = black_box(&witness)
                .advance(RevisionId::new(1), black_box(&delta), &registry)
                .unwrap();
            let seed = next_witness.logical_scan_occurrence_seed().unwrap();
            eprintln!(
                "runtime_witness_owned_seed_publish run={run} ms={:.3} rows={}",
                started.elapsed().as_secs_f64() * 1e3,
                seed.row_count(),
            );
        }
    }

    #[test]
    #[ignore = "manual release-mode compositional AntiJoin occurrence certificate benchmark"]
    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    fn anti_join_compositional_occurrence_certificate_scale_benchmark() {
        use std::hint::black_box;
        use std::time::Instant;

        let text_eq = SemanticId::new(91_070);
        let i64_eq = SemanticId::new(91_071);
        let source = SemanticId::new(91_072);
        let blockers = SemanticId::new(91_073);
        let target = SemanticId::new(91_074);
        let mut registry = SemanticRegistry::default();
        let text_digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let i64_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(915));
        environment.pin_module(text_eq, text_digest);
        environment.pin_module(i64_eq, i64_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(915));
        schema
            .define_relation(RelationDef {
                id: source,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::Text),
                    TypeExpr::Scalar(ScalarType::I64),
                ],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![text_eq, i64_eq],
                },
            })
            .unwrap();
        schema
            .define_relation(RelationDef {
                id: blockers,
                columns: vec![TypeExpr::Scalar(ScalarType::Text)],
                semantics: RelationSemantics::Set {
                    column_equivalences: vec![text_eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let rows = 100_000usize;
        let mut model = FiniteModel::default();
        model.relations.insert(
            source,
            (0..rows)
                .map(|index| {
                    vec![
                        Value::Text(format!("Key{index}").into()),
                        Value::I64(i64::try_from(index).expect("fixture value fits i64")),
                    ]
                })
                .collect(),
        );
        model.relations.insert(
            blockers,
            (0..rows)
                .step_by(10)
                .map(|index| vec![Value::Text(format!("KEY{index}").into())])
                .collect(),
        );

        let query = RelExpr::AntiJoin {
            left: Box::new(RelExpr::Distinct {
                input: Box::new(RelExpr::Scan(source)),
                column_equivalences: vec![text_eq, i64_eq],
            }),
            right: Box::new(RelExpr::Scan(blockers)),
            left_column: 0,
            right_column: 0,
            equivalence: text_eq,
        };
        let prepared = query.prepare(&context, &registry).unwrap();
        assert!(prepared.emits_occurrence_certificate());

        for run in 1..=3 {
            let baseline_start = Instant::now();
            let value = prepared.evaluate(&model, &context, &registry).unwrap();
            let witness = RelationBaseWitness::build(
                RevisionId::new(0),
                target,
                value.rows(),
                prepared.result_type().clone(),
                &context,
                &registry,
            )
            .unwrap();
            let baseline = baseline_start.elapsed();
            drop(witness);

            let certified_start = Instant::now();
            let (value, certificate) = prepared
                .evaluate_with_occurrence_certificate(&model, &context, &registry)
                .unwrap();
            let witness = RelationBaseWitness::from_occurrence_certificate(
                RevisionId::new(0),
                target,
                certificate,
                prepared.result_type().clone(),
                &context,
                &registry,
            )
            .unwrap();
            let certified = certified_start.elapsed();
            black_box((value, witness));

            eprintln!(
                "ANTI_JOIN_COMPOSED_OCC_CERT_PERF run={run} rows={rows} baseline_ms={:.3} certified_ms={:.3} ratio={:.3}x",
                baseline.as_secs_f64() * 1_000.0,
                certified.as_secs_f64() * 1_000.0,
                certified.as_secs_f64() / baseline.as_secs_f64(),
            );
        }
    }

    #[test]
    #[ignore = "manual release-mode quotient occurrence certificate benchmark"]
    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    fn quotient_operator_occurrence_certificate_scale_benchmark() {
        use std::hint::black_box;
        use std::time::Instant;

        let eq = SemanticId::new(91_040);
        let set_relation = SemanticId::new(91_041);
        let bag_relation = SemanticId::new(91_042);
        let target = SemanticId::new(91_043);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(913));
        environment.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(913));
        schema
            .define_relation(RelationDef {
                id: set_relation,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::I64),
                    TypeExpr::Scalar(ScalarType::I64),
                ],
                semantics: RelationSemantics::Set {
                    column_equivalences: vec![eq, eq],
                },
            })
            .unwrap();
        schema
            .define_relation(RelationDef {
                id: bag_relation,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::I64),
                    TypeExpr::Scalar(ScalarType::I64),
                ],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![eq, eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let rows = 100_000usize;
        let values = (0..rows)
            .map(|index| {
                vec![
                    Value::I64(i64::try_from(index % 50_000).expect("fixture value fits i64")),
                    Value::I64(i64::try_from(index).expect("fixture value fits i64")),
                ]
            })
            .collect::<Vec<_>>();
        let mut model = FiniteModel::default();
        model.relations.insert(set_relation, values.clone());
        model.relations.insert(bag_relation, values);

        let queries = [
            (
                "project_set",
                RelExpr::Project {
                    input: Box::new(RelExpr::Scan(set_relation)),
                    columns: vec![0],
                },
            ),
            (
                "distinct",
                RelExpr::Distinct {
                    input: Box::new(RelExpr::Project {
                        input: Box::new(RelExpr::Scan(bag_relation)),
                        columns: vec![0],
                    }),
                    column_equivalences: vec![eq],
                },
            ),
            (
                "difference_set",
                RelExpr::Difference {
                    left: Box::new(RelExpr::Scan(set_relation)),
                    right: Box::new(RelExpr::FilterEqConst {
                        input: Box::new(RelExpr::Scan(set_relation)),
                        column: 0,
                        value: Value::I64(0),
                        equivalence: eq,
                    }),
                },
            ),
        ];

        for (label, query) in queries {
            let result_type = query.typecheck(&context, &registry).unwrap();
            for run in 1..=3 {
                let baseline_start = Instant::now();
                let value = query.evaluate(&model, &context, &registry).unwrap();
                let witness = RelationBaseWitness::build(
                    RevisionId::new(0),
                    target,
                    value.rows(),
                    result_type.clone(),
                    &context,
                    &registry,
                )
                .unwrap();
                let baseline = baseline_start.elapsed();
                drop(witness);

                let certified_start = Instant::now();
                let (value, certificate) = query
                    .evaluate_with_occurrence_certificate(&model, &context, &registry)
                    .unwrap();
                let witness = RelationBaseWitness::from_occurrence_certificate(
                    RevisionId::new(0),
                    target,
                    certificate,
                    result_type.clone(),
                    &context,
                    &registry,
                )
                .unwrap();
                let certified = certified_start.elapsed();
                black_box((value, witness));

                eprintln!(
                    "QUOTIENT_OCC_CERT_PERF op={label} run={run} rows={rows} baseline_ms={:.3} certified_ms={:.3} ratio={:.3}x",
                    baseline.as_secs_f64() * 1_000.0,
                    certified.as_secs_f64() * 1_000.0,
                    certified.as_secs_f64() / baseline.as_secs_f64(),
                );
            }
        }
    }

    #[test]
    #[ignore = "manual release-mode execution occurrence certificate benchmark"]
    fn union_set_execution_certificate_scale_benchmark() {
        use std::hint::black_box;
        use std::time::Instant;

        let eq = SemanticId::new(91_100);
        let left = SemanticId::new(91_101);
        let right = SemanticId::new(91_102);
        let target = SemanticId::new(91_103);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(911));
        environment.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(911));
        for relation in [left, right] {
            schema
                .define_relation(RelationDef {
                    id: relation,
                    columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                    semantics: RelationSemantics::Set {
                        column_equivalences: vec![eq],
                    },
                })
                .unwrap();
        }
        let context = SemanticContext {
            schema,
            environment,
        };
        let mut model = FiniteModel::default();
        let side = 50_000usize;
        model.relations.insert(
            left,
            (0..side)
                .map(|v| {
                    vec![Value::I64(
                        i64::try_from(v).expect("fixture value fits i64"),
                    )]
                })
                .collect(),
        );
        model.relations.insert(
            right,
            (side..side * 2)
                .map(|v| {
                    vec![Value::I64(
                        i64::try_from(v).expect("fixture value fits i64"),
                    )]
                })
                .collect(),
        );
        let query = RelExpr::Union {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(right)),
        };
        let result_type = query.typecheck(&context, &registry).unwrap();

        let baseline_start = Instant::now();
        let baseline_value = query.evaluate(&model, &context, &registry).unwrap();
        let baseline_witness = RelationBaseWitness::build(
            RevisionId::new(0),
            target,
            baseline_value.rows(),
            result_type.clone(),
            &context,
            &registry,
        )
        .unwrap();
        let baseline = baseline_start.elapsed();
        black_box(baseline_witness);

        let certified_start = Instant::now();
        let (certified_value, certificate) = query
            .evaluate_with_occurrence_certificate(&model, &context, &registry)
            .unwrap();
        let certified_witness = RelationBaseWitness::from_occurrence_certificate(
            RevisionId::new(0),
            target,
            certificate,
            result_type,
            &context,
            &registry,
        )
        .unwrap();
        let certified = certified_start.elapsed();
        black_box((certified_value, certified_witness));

        eprintln!(
            "UNION_SET_OCC_CERT_PERF rows={} baseline_ms={:.3} certified_ms={:.3} ratio={:.3}x",
            side * 2,
            baseline.as_secs_f64() * 1_000.0,
            certified.as_secs_f64() * 1_000.0,
            certified.as_secs_f64() / baseline.as_secs_f64(),
        );
    }

    #[test]
    fn nested_set_tree_reuses_scan_and_child_gamma_evidence_without_recanonicalization() {
        let eq = SemanticId::new(91_080);
        let left = SemanticId::new(91_081);
        let right = SemanticId::new(91_082);
        let blockers = SemanticId::new(91_083);
        let target = SemanticId::new(91_084);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(918));
        environment.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(918));
        for relation in [left, right, blockers] {
            schema
                .define_relation(RelationDef {
                    id: relation,
                    columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                    semantics: RelationSemantics::Set {
                        column_equivalences: vec![eq],
                    },
                })
                .unwrap();
        }
        let context = SemanticContext {
            schema,
            environment,
        };
        let left_rows = vec![
            vec![Value::I64(1)],
            vec![Value::I64(2)],
            vec![Value::I64(3)],
        ];
        let right_rows = vec![
            vec![Value::I64(3)],
            vec![Value::I64(4)],
            vec![Value::I64(5)],
        ];
        let blocker_rows = vec![vec![Value::I64(2)], vec![Value::I64(5)]];
        let mut model = FiniteModel::default();
        model.relations.insert(left, left_rows.clone());
        model.relations.insert(right, right_rows.clone());
        model.relations.insert(blockers, blocker_rows.clone());

        let one_col_type = RelExpr::Scan(left).typecheck(&context, &registry).unwrap();
        let seed_for = |relation, rows: &[Row]| {
            let witness = RelationBaseWitness::build(
                RevisionId::new(0),
                relation,
                rows,
                one_col_type.clone(),
                &context,
                &registry,
            )
            .unwrap();
            let handles = (0..rows.len())
                .map(|slot| kernel_types::StableRowHandle {
                    slot,
                    generation: 0,
                })
                .collect::<Vec<_>>();
            witness.scan_occurrence_seed(&handles).unwrap()
        };
        let scan_seeds = BTreeMap::from([
            (left, seed_for(left, &left_rows)),
            (right, seed_for(right, &right_rows)),
            (blockers, seed_for(blockers, &blocker_rows)),
        ]);
        let seeded_relations = BTreeSet::from([left, right, blockers]);

        let joined_left = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(left)),
            left_column: 0,
            right_column: 0,
            equivalence: eq,
        };
        let projected_left = RelExpr::Project {
            input: Box::new(joined_left),
            columns: vec![0],
        };
        let filtered_right = RelExpr::AntiJoin {
            left: Box::new(RelExpr::Scan(right)),
            right: Box::new(RelExpr::Scan(blockers)),
            left_column: 0,
            right_column: 0,
            equivalence: eq,
        };
        let union = RelExpr::Union {
            left: Box::new(projected_left),
            right: Box::new(filtered_right),
        };
        let difference = RelExpr::Difference {
            left: Box::new(union),
            right: Box::new(RelExpr::Scan(blockers)),
        };
        let query = RelExpr::Distinct {
            input: Box::new(RelExpr::Project {
                input: Box::new(difference),
                columns: vec![0],
            }),
            column_equivalences: vec![eq],
        }
        .prepare(&context, &registry)
        .unwrap();

        assert!(query.emits_occurrence_certificate_with_scan_seeds(&seeded_relations));
        let baseline = query.evaluate(&model, &context, &registry).unwrap();
        let (certified, certificate) = query
            .evaluate_with_occurrence_certificate_seeded(&model, &context, &registry, &scan_seeds)
            .unwrap();
        assert_eq!(certified, baseline);
        assert_eq!(certificate.row_count(), certified.rows().len());
        let witness = RelationBaseWitness::from_occurrence_certificate(
            RevisionId::new(0),
            target,
            certificate,
            query.result_type().clone(),
            &context,
            &registry,
        )
        .unwrap();
        drop(witness);
    }

    #[test]
    #[ignore = "manual release-mode nested compositional occurrence certificate benchmark"]
    fn nested_set_tree_occurrence_certificate_scale_benchmark() {
        use std::hint::black_box;
        use std::time::Instant;

        let eq = SemanticId::new(91_085);
        let left = SemanticId::new(91_086);
        let right = SemanticId::new(91_087);
        let blockers = SemanticId::new(91_088);
        let target = SemanticId::new(91_089);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(919));
        environment.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(919));
        for relation in [left, right, blockers] {
            schema
                .define_relation(RelationDef {
                    id: relation,
                    columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                    semantics: RelationSemantics::Set {
                        column_equivalences: vec![eq],
                    },
                })
                .unwrap();
        }
        let context = SemanticContext {
            schema,
            environment,
        };
        let n = 100_000usize;
        let left_rows = (0..n)
            .map(|v| {
                vec![Value::I64(
                    i64::try_from(v).expect("fixture value fits i64"),
                )]
            })
            .collect::<Vec<_>>();
        let right_rows = (n / 2..n + n / 2)
            .map(|v| {
                vec![Value::I64(
                    i64::try_from(v).expect("fixture value fits i64"),
                )]
            })
            .collect::<Vec<_>>();
        let blocker_rows = (0..n)
            .step_by(8)
            .map(|v| {
                vec![Value::I64(
                    i64::try_from(v).expect("fixture value fits i64"),
                )]
            })
            .collect::<Vec<_>>();
        let mut model = FiniteModel::default();
        model.relations.insert(left, left_rows.clone());
        model.relations.insert(right, right_rows.clone());
        model.relations.insert(blockers, blocker_rows.clone());
        let one_col_type = RelExpr::Scan(left).typecheck(&context, &registry).unwrap();
        let seed_for = |relation, rows: &[Row]| {
            let witness = RelationBaseWitness::build(
                RevisionId::new(0),
                relation,
                rows,
                one_col_type.clone(),
                &context,
                &registry,
            )
            .unwrap();
            let handles = (0..rows.len())
                .map(|slot| kernel_types::StableRowHandle {
                    slot,
                    generation: 0,
                })
                .collect::<Vec<_>>();
            witness.scan_occurrence_seed(&handles).unwrap()
        };
        let scan_seeds = BTreeMap::from([
            (left, seed_for(left, &left_rows)),
            (right, seed_for(right, &right_rows)),
            (blockers, seed_for(blockers, &blocker_rows)),
        ]);
        let query = RelExpr::Distinct {
            input: Box::new(RelExpr::Project {
                input: Box::new(RelExpr::Difference {
                    left: Box::new(RelExpr::Union {
                        left: Box::new(RelExpr::Project {
                            input: Box::new(RelExpr::JoinEq {
                                left: Box::new(RelExpr::Scan(left)),
                                right: Box::new(RelExpr::Scan(left)),
                                left_column: 0,
                                right_column: 0,
                                equivalence: eq,
                            }),
                            columns: vec![0],
                        }),
                        right: Box::new(RelExpr::AntiJoin {
                            left: Box::new(RelExpr::Scan(right)),
                            right: Box::new(RelExpr::Scan(blockers)),
                            left_column: 0,
                            right_column: 0,
                            equivalence: eq,
                        }),
                    }),
                    right: Box::new(RelExpr::Scan(blockers)),
                }),
                columns: vec![0],
            }),
            column_equivalences: vec![eq],
        }
        .prepare(&context, &registry)
        .unwrap();
        let target_type = query.result_type().clone();

        for run in 0..4 {
            let baseline_started = Instant::now();
            let baseline_value = query
                .evaluate(black_box(&model), &context, &registry)
                .unwrap();
            let baseline_witness = RelationBaseWitness::build(
                RevisionId::new(0),
                target,
                baseline_value.rows(),
                target_type.clone(),
                &context,
                &registry,
            )
            .unwrap();
            black_box(baseline_witness);
            let baseline = baseline_started.elapsed();

            let certified_started = Instant::now();
            let (certified_value, certificate) = query
                .evaluate_with_occurrence_certificate_seeded(
                    black_box(&model),
                    &context,
                    &registry,
                    black_box(&scan_seeds),
                )
                .unwrap();
            let certified_witness = RelationBaseWitness::from_occurrence_certificate(
                RevisionId::new(0),
                target,
                certificate,
                target_type.clone(),
                &context,
                &registry,
            )
            .unwrap();
            black_box((certified_value, certified_witness));
            let certified = certified_started.elapsed();
            eprintln!(
                "nested_occ_cert run={run} baseline_ms={:.3} certified_ms={:.3} ratio={:.3}",
                baseline.as_secs_f64() * 1e3,
                certified.as_secs_f64() * 1e3,
                certified.as_secs_f64() / baseline.as_secs_f64(),
            );
        }
    }
}

#[cfg(test)]
mod p420_retention_tests {
    use super::*;
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
        TypeExpr,
    };
    use kernel_semantics::{EquivalenceModule, SemanticRegistry};
    use kernel_types::{RevisionId, SchemaRevisionId, SemanticEnvId, SemanticId};

    #[test]
    #[allow(
        clippy::cast_precision_loss,
        reason = "This operation explicitly requests IEEE-754 rounding or a diagnostic ratio."
    )]
    fn pinned_set_witness_lineage_retains_path_copy_nodes_and_reclaims_old_unique_nodes() {
        let eq = SemanticId::new(91_070_420);
        let source = SemanticId::new(91_070_421);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(917_420));
        environment.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(917_420));
        schema
            .define_relation(RelationDef {
                id: source,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Set {
                    column_equivalences: vec![eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let mut rows = (0..4_096_i64)
            .map(|value| vec![Value::I64(value)])
            .collect::<Vec<_>>();
        let ty = RelExpr::Scan(source)
            .typecheck(&context, &registry)
            .unwrap();
        let mut lineage = vec![
            RelationBaseWitness::build(
                RevisionId::new(0),
                source,
                &rows,
                ty.clone(),
                &context,
                &registry,
            )
            .unwrap(),
        ];

        for step in 0..64_usize {
            let removed = rows.remove(0);
            let inserted = vec![Value::I64(
                10_000 + i64::try_from(step).expect("fixture value fits i64"),
            )];
            rows.push(inserted.clone());
            let next = lineage
                .last()
                .unwrap()
                .advance(
                    RevisionId::new((step + 1) as u64),
                    &RelationDelta {
                        inserted: vec![inserted],
                        removed: vec![removed],
                        result_type: ty.clone(),
                    },
                    &registry,
                )
                .unwrap();
            lineage.push(next);
        }

        let baseline = lineage[0].storage_stats().total_nodes();
        let newly_retained = lineage
            .windows(2)
            .map(|pair| pair[1].structural_nodes_new_since(&pair[0]))
            .sum::<usize>();
        let retained_union = baseline + newly_retained;
        let naive_full_copy = baseline * lineage.len();
        eprintln!(
            "P420_SET_RETENTION baseline_nodes={baseline} snapshots={} newly_retained_nodes={newly_retained} retained_union_nodes={retained_union} naive_full_copy_nodes={naive_full_copy} union_to_naive={:.6}",
            lineage.len(),
            retained_union as f64 / naive_full_copy as f64,
        );
        assert!(
            baseline > 100,
            "fixture must exercise the full canonical-class tree"
        );
        assert!(
            retained_union * 4 < naive_full_copy,
            "pinned snapshots retained too much structural storage: union={retained_union} naive={naive_full_copy}"
        );

        let probe = lineage[0].unique_storage_probe_against(&lineage[1]);
        assert!(probe.total_nodes() > 0);
        assert_eq!(probe.live_nodes(), probe.total_nodes());
        let oldest = lineage.remove(0);
        drop(oldest);
        assert!(
            probe.is_fully_reclaimed(),
            "nodes unique to the dropped oldest witness remained retained"
        );
    }

    #[test]
    #[allow(
        clippy::cast_precision_loss,
        reason = "This operation explicitly requests IEEE-754 rounding or a diagnostic ratio."
    )]
    fn pinned_bag_fifo_witness_lineage_retains_path_copy_nodes_and_reclaims_old_unique_nodes() {
        let eq = SemanticId::new(91_070_422);
        let source = SemanticId::new(91_070_423);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(917_421));
        environment.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(917_421));
        schema
            .define_relation(RelationDef {
                id: source,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let rows = (0..4_096_i64)
            .map(|value| vec![Value::I64(value % 64)])
            .collect::<Vec<_>>();
        let ty = RelExpr::Scan(source)
            .typecheck(&context, &registry)
            .unwrap();
        let mut lineage = vec![
            RelationBaseWitness::build(
                RevisionId::new(0),
                source,
                &rows,
                ty.clone(),
                &context,
                &registry,
            )
            .unwrap(),
        ];

        for step in 0..64_usize {
            let value = i64::try_from(step % 64).expect("fixture value fits i64");
            let row = vec![Value::I64(value)];
            let next = lineage
                .last()
                .unwrap()
                .advance(
                    RevisionId::new((step + 1) as u64),
                    &RelationDelta {
                        inserted: vec![row.clone()],
                        removed: vec![row],
                        result_type: ty.clone(),
                    },
                    &registry,
                )
                .unwrap();
            lineage.push(next);
        }

        let baseline = lineage[0].storage_stats().total_nodes();
        let newly_retained = lineage
            .windows(2)
            .map(|pair| pair[1].structural_nodes_new_since(&pair[0]))
            .sum::<usize>();
        let retained_union = baseline + newly_retained;
        let naive_full_copy = baseline * lineage.len();
        eprintln!(
            "P420_BAG_RETENTION baseline_nodes={baseline} snapshots={} newly_retained_nodes={newly_retained} retained_union_nodes={retained_union} naive_full_copy_nodes={naive_full_copy} union_to_naive={:.6}",
            lineage.len(),
            retained_union as f64 / naive_full_copy as f64,
        );
        assert!(
            retained_union * 8 < naive_full_copy,
            "FIFO bag churn retained too much structural storage: union={retained_union} naive={naive_full_copy}"
        );

        let probe = lineage[0].unique_storage_probe_against(&lineage[1]);
        assert!(probe.total_nodes() > 0);
        let oldest = lineage.remove(0);
        drop(oldest);
        assert!(probe.is_fully_reclaimed());
    }

}
