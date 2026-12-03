use std::sync::Arc;

use kernel_plan::{FusedI64PairCell, FusedI64PairRoot};
use kernel_query::{AggregateSpec, RelExpr, RelationDelta};
use kernel_types::RevisionId as KernelRevisionId;

use crate::{
    EquivalenceId, Error, ErrorKind, PrimitiveEquivalence, RelationId, RelationSemantics, Result,
    RevisionId, Row, ScalarType, Schema, Type, runtime::compile_schema,
};

fn invalid(message: impl Into<String>) -> Error {
    Error::new(ErrorKind::InvalidSchema, message)
}

fn transition_error(error: kernel_plan::PhysicalExecutionError) -> Error {
    let kind = match error {
        kernel_plan::PhysicalExecutionError::StalePreparedTransition => ErrorKind::StaleRevision,
        _ => ErrorKind::InvariantViolation,
    };
    Error::new(
        kind,
        format!("source-native compiled transition: {error:?}"),
    )
}

/// A durable-free, capability-admitted I64Exact backend with a single source-native physical owner.
#[derive(Debug)]
pub struct CompiledI64Pair {
    cell: FusedI64PairCell,
    context: kernel_schema::SemanticContext,
    registry: kernel_semantics::SemanticRegistry,
    relation_ids: [RelationId; 2],
    types: [kernel_query::RelType; 2],
    anti_type: kernel_query::RelType,
    gamma_type: kernel_query::RelType,
}

/// A stable immutable snapshot retaining exactly the physical, occurrence and Γ roots.
#[derive(Debug, Clone)]
pub struct CompiledI64PairSnapshot {
    root: Arc<FusedI64PairRoot>,
}

impl CompiledI64PairSnapshot {
    #[must_use]
    pub fn revision(&self) -> RevisionId {
        self.root.revision().into()
    }

    #[must_use]
    pub fn gamma_count(&self) -> u128 {
        self.root.gamma_count()
    }

    #[must_use]
    pub fn anti_count(&self) -> usize {
        self.root.anti_count()
    }

    pub fn anti_rows(&self) -> Result<Vec<Row>> {
        self.root
            .anti_rows()
            .map(|rows| {
                rows.into_iter()
                    .map(|r| r.into_iter().map(Into::into).collect())
                    .collect()
            })
            .map_err(transition_error)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledI64PairDelta {
    pub inserted: Vec<Row>,
    pub removed: Vec<Row>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledI64PairCommit {
    pub revision: RevisionId,
    pub anti: CompiledI64PairDelta,
    pub gamma: CompiledI64PairDelta,
}

impl CompiledI64Pair {
    /// Admits precisely two single-column I64 Bag relations with one I64Exact equivalence.
    /// Schemas requiring security, migration, model rules or other ownership are rejected.
    /// This backend is in-memory only; it is not an alias of `Database` or a durable WAL owner.
    pub fn install(
        schema: Schema,
        left: RelationId,
        right: RelationId,
        equality: EquivalenceId,
        left_rows: Vec<Row>,
        right_rows: Vec<Row>,
    ) -> Result<Self> {
        if left == right
            || schema.relations.len() != 2
            || schema.equivalences.get(&equality) != Some(&PrimitiveEquivalence::I64Exact)
            || !schema.owned_relationships.is_empty()
            || !schema.entity_fields.is_empty()
            || !schema.field_rules.is_empty()
            || !schema.relation_column_rules.is_empty()
            || !schema.entity_rules.is_empty()
            || !schema.model_rules.is_empty()
            || !schema.access_capabilities.is_empty()
            || !schema.access_roles.is_empty()
        {
            return Err(invalid(
                "compiled I64 pair does not cover this schema capability",
            ));
        }
        for id in [left, right] {
            let relation = schema
                .relations
                .get(&id)
                .ok_or_else(|| invalid("both compiled relations must exist"))?;
            if relation.columns() != [Type::Scalar(ScalarType::I64)]
                || !matches!(relation.semantics(), RelationSemantics::Bag { column_equivalences } if column_equivalences.as_slice() == [equality])
            {
                return Err(invalid("compiled relation must be one I64Exact Bag column"));
            }
        }
        let (context, registry, _) = compile_schema(schema)?;
        let l = kernel_types::SemanticId::from(left);
        let r = kernel_types::SemanticId::from(right);
        let eq = kernel_types::SemanticId::from(equality);
        let anti = RelExpr::AntiJoin {
            left: Box::new(RelExpr::Scan(l)),
            right: Box::new(RelExpr::Scan(r)),
            left_column: 0,
            right_column: 0,
            equivalence: eq,
        };
        let gamma = RelExpr::Group {
            input: Box::new(RelExpr::JoinEq {
                left: Box::new(RelExpr::Scan(l)),
                right: Box::new(RelExpr::Scan(r)),
                left_column: 0,
                right_column: 0,
                equivalence: eq,
            }),
            group_columns: vec![],
            group_equivalences: vec![],
            aggregate: AggregateSpec::Count {
                result_equivalence: eq,
            },
        };
        let typecheck = |expr: &RelExpr| {
            expr.typecheck(&context, &registry)
                .map_err(|error| invalid(format!("compiled query typecheck: {error:?}")))
        };
        let types = [typecheck(&RelExpr::Scan(l))?, typecheck(&RelExpr::Scan(r))?];
        let anti_type = typecheck(&anti)?;
        let gamma_type = typecheck(&gamma)?;
        let checked_rows = [left_rows, right_rows].map(|rows| {
            rows.into_iter()
                .map(|row| {
                    row.into_iter()
                        .map(Into::into)
                        .collect::<kernel_query::Row>()
                })
                .collect::<Vec<_>>()
        });
        let revision = KernelRevisionId::new(0);
        let root =
            FusedI64PairRoot::install(revision, [l, r], checked_rows).map_err(transition_error)?;
        Ok(Self {
            cell: FusedI64PairCell::new(root),
            context,
            registry,
            relation_ids: [left, right],
            types,
            anti_type,
            gamma_type,
        })
    }

    #[must_use]
    pub fn snapshot(&self) -> CompiledI64PairSnapshot {
        CompiledI64PairSnapshot {
            root: self.cell.snapshot(),
        }
    }

    /// Snapshot-bound public transaction. No auto-rebase, WAL or recovery is implied.
    /// The source root must be the live root at the instant of publication.
    pub fn commit_from(
        &self,
        snapshot: &CompiledI64PairSnapshot,
        relation: RelationId,
        inserted: Vec<Row>,
        removed: Vec<Row>,
    ) -> Result<CompiledI64PairCommit> {
        let side = self
            .relation_ids
            .iter()
            .position(|&id| id == relation)
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidPlan,
                    "relation not owned by compiled pair",
                )
            })?;
        let target = snapshot
            .root
            .revision()
            .raw()
            .checked_add(1)
            .ok_or_else(|| Error::new(ErrorKind::ResourceLimit, "revision identifier exhausted"))?;
        let delta = RelationDelta {
            inserted: inserted
                .into_iter()
                .map(|row| row.into_iter().map(Into::into).collect())
                .collect(),
            removed: removed
                .into_iter()
                .map(|row| row.into_iter().map(Into::into).collect())
                .collect(),
            result_type: self.types[side].clone(),
        };
        let candidate = snapshot
            .root
            .prepare(side, KernelRevisionId::new(target), &delta)
            .map_err(transition_error)?;
        let (root, outputs) = self
            .cell
            .publish_registered(candidate, self.anti_type.clone(), self.gamma_type.clone())
            .map_err(transition_error)?;
        let (anti, gamma) = outputs.ok_or_else(|| {
            Error::new(
                ErrorKind::InvariantViolation,
                "semantic commit without registered output",
            )
        })?;
        let convert = |delta: RelationDelta| CompiledI64PairDelta {
            inserted: delta
                .inserted
                .into_iter()
                .map(|r| r.into_iter().map(Into::into).collect())
                .collect(),
            removed: delta
                .removed
                .into_iter()
                .map(|r| r.into_iter().map(Into::into).collect())
                .collect(),
        };
        Ok(CompiledI64PairCommit {
            revision: root.revision().into(),
            anti: convert(anti),
            gamma: convert(gamma),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{RelationSchema, Schema};

    fn fixture() -> (CompiledI64Pair, RelationId) {
        let (l, r, eq) = (
            RelationId::new(830001),
            RelationId::new(830002),
            EquivalenceId::new(830003),
        );
        let schema = Schema::builder()
            .equivalence(eq, PrimitiveEquivalence::I64Exact)
            .relation(RelationSchema::bag(l, vec![Type::i64()], vec![eq]))
            .relation(RelationSchema::bag(r, vec![Type::i64()], vec![eq]))
            .build()
            .unwrap();
        let pair = CompiledI64Pair::install(
            schema,
            l,
            r,
            eq,
            vec![
                vec![crate::Value::I64(1)],
                vec![crate::Value::I64(1)],
                vec![crate::Value::I64(2)],
            ],
            vec![vec![crate::Value::I64(2)]],
        )
        .unwrap();
        (pair, r)
    }

    #[test]
    fn compiled_public_pair_retains_snapshots_and_emits_exact_deltas() {
        let (pair, right) = fixture();
        let old = pair.snapshot();
        assert_eq!(old.gamma_count(), 1);
        assert_eq!(old.anti_count(), 2);
        let change = pair
            .commit_from(&old, right, vec![vec![crate::Value::I64(1)]], vec![])
            .unwrap();
        assert_eq!(change.revision, RevisionId::new(1));
        assert_eq!(change.gamma.inserted, vec![vec![crate::Value::I64(3)]]);
        assert_eq!(
            change.anti.removed,
            vec![vec![crate::Value::I64(1)], vec![crate::Value::I64(1)]]
        );
        assert_eq!(old.anti_count(), 2);
        assert_eq!(old.gamma_count(), 1);
        let current = pair.snapshot();
        assert_eq!(current.gamma_count(), 3);
        assert_eq!(current.anti_count(), 0);
        let failure = pair
            .commit_from(&old, right, vec![vec![crate::Value::I64(3)]], vec![])
            .unwrap_err();
        assert_eq!(failure.kind(), ErrorKind::StaleRevision);
        assert_eq!(pair.snapshot().revision(), RevisionId::new(1));
    }

    #[test]
    fn compiled_public_pair_rejects_unauthorized_schema_capabilities() {
        let (l, r, eq) = (
            RelationId::new(830001),
            RelationId::new(830002),
            EquivalenceId::new(830003),
        );
        let schema = Schema::builder()
            .equivalence(eq, PrimitiveEquivalence::I64Exact)
            .relation(RelationSchema::bag(l, vec![Type::i64()], vec![eq]))
            .relation(RelationSchema::set(r, vec![Type::i64()], vec![eq]))
            .build()
            .unwrap();
        let error = CompiledI64Pair::install(schema, l, r, eq, vec![], vec![]).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::InvalidSchema);
    }

    #[test]
    fn compiled_public_pair_fifo_reversal_and_foreign_source_fail_closed() {
        let (pair, right) = fixture();
        let original = pair.snapshot();
        let removed = pair
            .commit_from(&original, right, vec![], vec![vec![crate::Value::I64(2)]])
            .unwrap();
        assert_eq!(removed.gamma.inserted, vec![vec![crate::Value::I64(0)]]);
        let second = pair.snapshot();
        assert_eq!(
            second.anti_rows().unwrap(),
            vec![
                vec![crate::Value::I64(1)],
                vec![crate::Value::I64(1)],
                vec![crate::Value::I64(2)],
            ]
        );
        let (foreign, _) = fixture();
        let foreign_source = foreign.snapshot();
        let err = pair
            .commit_from(
                &foreign_source,
                right,
                vec![vec![crate::Value::I64(1)]],
                vec![],
            )
            .unwrap_err();
        assert_eq!(err.kind(), ErrorKind::StaleRevision);
        let third = pair
            .commit_from(&second, right, vec![vec![crate::Value::I64(1)]], vec![])
            .unwrap();
        assert_eq!(third.anti.removed.len(), 2);
        assert_eq!(pair.snapshot().gamma_count(), 2);
        assert_eq!(original.gamma_count(), 1);
    }

    #[test]
    fn compiled_public_pair_concurrent_sibling_publishes_exactly_once() {
        let (pair, right) = fixture();
        let pair = Arc::new(pair);
        let source = pair.snapshot();
        let mut threads = Vec::new();
        for key in [1_i64, 2, 3, 4] {
            let pair = Arc::clone(&pair);
            let source = source.clone();
            threads.push(std::thread::spawn(move || {
                pair.commit_from(&source, right, vec![vec![crate::Value::I64(key)]], vec![])
            }));
        }
        let outcomes = threads
            .into_iter()
            .map(|t| t.join().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(outcomes.iter().filter(|r| r.is_ok()).count(), 1);
        assert_eq!(
            outcomes
                .iter()
                .filter(|r| matches!(r, Err(error) if error.kind() == ErrorKind::StaleRevision))
                .count(),
            3
        );
        assert_eq!(pair.snapshot().revision(), RevisionId::new(1));
        assert_eq!(source.revision(), RevisionId::new(0));
    }

    #[test]
    fn fused_exact_bag_fifo_multirevision_and_retained_snapshots() {
        let (pair, right) = fixture();
        let left = pair.relation_ids[0];
        let mut left_model = vec![1_i64, 1, 2];
        let mut right_model = vec![2_i64];
        let steps: [(RelationId, &[i64], &[i64]); 10] = [
            (right, &[1, 1], &[]),
            (left, &[2, 2, 2], &[1]),
            (right, &[], &[1, 1]),
            (left, &[1, 1], &[2, 2]),
            (right, &[2, 2], &[2]),
            (left, &[], &[1, 1, 1]),
            (right, &[], &[2, 2]),
            (left, &[7, 7, 7], &[]),
            (right, &[7], &[]),
            (right, &[], &[7]),
        ];
        let mut retained = Vec::new();
        for (relation, inserts, removes) in steps {
            let previous = pair.snapshot();
            let old_gamma = previous.gamma_count();
            let old_anti = previous.anti_rows().unwrap();
            let result = pair
                .commit_from(
                    &previous,
                    relation,
                    inserts
                        .iter()
                        .map(|v| vec![crate::Value::I64(*v)])
                        .collect(),
                    removes
                        .iter()
                        .map(|v| vec![crate::Value::I64(*v)])
                        .collect(),
                )
                .unwrap();
            let model = if relation == left {
                &mut left_model
            } else {
                &mut right_model
            };
            for removed in removes {
                let idx = model.iter().position(|v| v == removed).unwrap();
                model.remove(idx);
            }
            model.extend(inserts.iter().copied());
            let current = pair.snapshot();
            let count = left_model
                .iter()
                .map(|v| right_model.iter().filter(|r| *r == v).count() as u128)
                .sum::<u128>();
            let anti = left_model
                .iter()
                .filter(|v| !right_model.contains(v))
                .copied()
                .collect::<Vec<_>>();
            assert_eq!(current.gamma_count(), count);
            assert_eq!(
                current.anti_rows().unwrap(),
                anti.iter()
                    .map(|v| vec![crate::Value::I64(*v)])
                    .collect::<Vec<_>>()
            );
            assert_eq!(
                result.gamma.removed,
                vec![vec![crate::Value::I64(old_gamma as i64)]]
            );
            assert_eq!(
                result.gamma.inserted,
                vec![vec![crate::Value::I64(count as i64)]]
            );
            assert_eq!(previous.gamma_count(), old_gamma);
            assert_eq!(previous.anti_rows().unwrap(), old_anti);
            retained.push((previous, old_gamma, old_anti));
        }
        for (snapshot, old_gamma, old_anti) in retained {
            assert_eq!(snapshot.gamma_count(), old_gamma);
            assert_eq!(snapshot.anti_rows().unwrap(), old_anti);
        }
    }

    #[test]
    fn fused_rejects_missing_fifo_removal_atomically() {
        let (pair, right) = fixture();
        let before = pair.snapshot();
        let error = pair
            .commit_from(
                &before,
                right,
                vec![vec![crate::Value::I64(1)]],
                vec![vec![crate::Value::I64(99)]],
            )
            .unwrap_err();
        assert_eq!(error.kind(), ErrorKind::InvariantViolation);
        assert_eq!(pair.snapshot().revision(), before.revision());
        assert_eq!(pair.snapshot().gamma_count(), before.gamma_count());
    }

    #[test]
    fn fused_codec_reencoding_is_semantically_invisible_and_source_bound() {
        let (pair, _) = fixture();
        let source = pair.cell.snapshot();
        let old_rows = source.anti_rows().unwrap();
        let candidate = source
            .prepare_reencoding(0, 0, kernel_plan::DirectChunkEncoding::ColumnMajor)
            .unwrap();
        let (successor, effects) = pair
            .cell
            .publish_registered(candidate, pair.anti_type.clone(), pair.gamma_type.clone())
            .unwrap();
        assert!(effects.is_none());
        assert_eq!(successor.revision(), source.revision());
        assert_eq!(successor.gamma_count(), source.gamma_count());
        assert_eq!(successor.anti_rows().unwrap(), old_rows);
        assert_eq!(source.anti_rows().unwrap(), old_rows);
        let sibling = source
            .prepare_reencoding(1, 0, kernel_plan::DirectChunkEncoding::RowMajor)
            .unwrap();
        assert!(
            pair.cell
                .publish_registered(sibling, pair.anti_type.clone(), pair.gamma_type.clone())
                .is_err()
        );
    }

    #[test]
    fn fused_fifo_churn_keeps_live_authorities_bounded() {
        let (pair, right) = fixture();
        let initial = pair.cell.snapshot().storage_stats();
        let old = pair.snapshot();
        for i in 0..300 {
            let source = pair.snapshot();
            pair.commit_from(
                &source,
                right,
                vec![vec![crate::Value::I64(2)]],
                vec![vec![crate::Value::I64(2)]],
            )
            .unwrap();
            if i % 37 == 0 {
                assert_eq!(pair.snapshot().gamma_count(), 1);
                assert_eq!(pair.snapshot().anti_count(), 2);
            }
        }
        let final_stats = pair.cell.snapshot().storage_stats();
        assert_eq!(initial.live_handles, final_stats.live_handles);
        assert_eq!(initial.classes, final_stats.classes);
        assert!(final_stats.slots_ever_issued >= initial.slots_ever_issued + 300);
        assert!(
            final_stats.retained_bytes_estimate < initial.retained_bytes_estimate + 50_000,
            "class tombstones grew without bound: {initial:?} -> {final_stats:?}"
        );
        assert_eq!(old.gamma_count(), 1);
        assert_eq!(old.anti_count(), 2);
    }

    #[test]
    #[ignore = "CONT91 44 AB/BA public fused versus legacy kernel compiled root; pinned release CPU"]
    fn fused_vs_legacy_full_prefix_release_gate() {
        use kernel_plan::{DirectGammaPairCell, DirectGammaPairRoot, DirectRelationRoot};
        use std::time::Instant;
        for n in [1_000, 10_000, 20_000] {
            let (template, relation) = fixture_n(n);
            let fused_root = template.cell.snapshot();
            let public_source = CompiledI64PairSnapshot {
                root: Arc::clone(&fused_root),
            };
            let l = kernel_types::SemanticId::from(template.relation_ids[0]);
            let r = kernel_types::SemanticId::from(template.relation_ids[1]);
            let eq = kernel_types::SemanticId::from(EquivalenceId::new(830003));
            let anti = RelExpr::AntiJoin {
                left: Box::new(RelExpr::Scan(l)),
                right: Box::new(RelExpr::Scan(r)),
                left_column: 0,
                right_column: 0,
                equivalence: eq,
            };
            let gamma = RelExpr::Group {
                input: Box::new(RelExpr::JoinEq {
                    left: Box::new(RelExpr::Scan(l)),
                    right: Box::new(RelExpr::Scan(r)),
                    left_column: 0,
                    right_column: 0,
                    equivalence: eq,
                }),
                group_columns: vec![],
                group_equivalences: vec![],
                aggregate: AggregateSpec::Count {
                    result_equivalence: eq,
                },
            };
            let kernel_rows = |start: usize, end: usize| {
                (start..end)
                    .map(|i| vec![kernel_model::Value::I64(i as i64)])
                    .collect::<Vec<_>>()
            };
            let legacy_left = DirectRelationRoot::install(
                KernelRevisionId::new(0),
                l,
                &kernel_rows(0, n),
                template.types[0].clone(),
                &template.context,
                &template.registry,
            )
            .unwrap();
            let legacy_right = DirectRelationRoot::install(
                KernelRevisionId::new(0),
                r,
                &kernel_rows(1, n + 1),
                template.types[1].clone(),
                &template.context,
                &template.registry,
            )
            .unwrap();
            let legacy_root = DirectGammaPairRoot::register(
                legacy_left,
                legacy_right,
                &anti,
                &gamma,
                &template.context,
                &template.registry,
            )
            .unwrap();
            for round in 0..44 {
                let public = CompiledI64Pair {
                    cell: FusedI64PairCell::new(Arc::clone(&fused_root)),
                    context: template.context.clone(),
                    registry: template.registry.clone(),
                    relation_ids: template.relation_ids,
                    types: template.types.clone(),
                    anti_type: template.anti_type.clone(),
                    gamma_type: template.gamma_type.clone(),
                };
                let legacy_cell = DirectGammaPairCell::new(Arc::clone(&legacy_root));
                let new_run = || {
                    let start = Instant::now();
                    let receipt = public
                        .commit_from(
                            &public_source,
                            relation,
                            vec![vec![crate::Value::I64(0)]],
                            vec![],
                        )
                        .unwrap();
                    (start.elapsed().as_nanos(), receipt.gamma.inserted)
                };
                let old_run = || {
                    let start = Instant::now();
                    let delta = RelationDelta {
                        inserted: vec![vec![kernel_model::Value::I64(0)]],
                        removed: vec![],
                        result_type: template.types[1].clone(),
                    };
                    let candidate = legacy_root
                        .prepare(
                            1,
                            KernelRevisionId::new(1),
                            &delta,
                            &template.context,
                            &template.registry,
                        )
                        .unwrap();
                    let (_, outputs) = legacy_cell
                        .publish_registered(
                            candidate,
                            template.anti_type.clone(),
                            template.gamma_type.clone(),
                        )
                        .unwrap();
                    let gamma: Vec<Row> = outputs
                        .unwrap()
                        .1
                        .inserted
                        .into_iter()
                        .map(|row| row.into_iter().map(Into::into).collect::<Row>())
                        .collect();
                    (start.elapsed().as_nanos(), gamma)
                };
                let ((fused_ns, new_value), (legacy_ns, old_value)) = if round % 2 == 0 {
                    (new_run(), old_run())
                } else {
                    let old = old_run();
                    (new_run(), old)
                };
                assert_eq!(new_value, old_value);
                println!("CONT91_FUSED_ABBA,{n},{round},{fused_ns},{legacy_ns}");
            }
        }
    }

    fn fixture_n(n: usize) -> (CompiledI64Pair, RelationId) {
        let l = RelationId::new(830001);
        let r = RelationId::new(830002);
        let eq = EquivalenceId::new(830003);
        let schema = Schema::builder()
            .equivalence(eq, PrimitiveEquivalence::I64Exact)
            .relation(RelationSchema::bag(l, vec![Type::i64()], vec![eq]))
            .relation(RelationSchema::bag(r, vec![Type::i64()], vec![eq]))
            .build()
            .unwrap();
        let left = (0..n).map(|i| vec![crate::Value::I64(i as i64)]).collect();
        let right = (1..=n).map(|i| vec![crate::Value::I64(i as i64)]).collect();
        (
            CompiledI64Pair::install(schema, l, r, eq, left, right).unwrap(),
            r,
        )
    }

    #[test]
    #[ignore = "release AB/BA steady-state public facade versus the same native owner; use CPU affinity"]
    fn compiled_pair_public_full_prefix_release_gate() {
        use std::time::Instant;
        for n in [1_000, 10_000, 20_000] {
            let (template, relation) = fixture_n(n);
            let root = template.cell.snapshot();
            let source = CompiledI64PairSnapshot {
                root: Arc::clone(&root),
            };
            let delta = RelationDelta {
                inserted: vec![vec![kernel_model::Value::I64(0)]],
                removed: vec![],
                result_type: template.types[1].clone(),
            };
            for rep in 0..44 {
                let public = CompiledI64Pair {
                    cell: FusedI64PairCell::new(Arc::clone(&root)),
                    context: template.context.clone(),
                    registry: template.registry.clone(),
                    relation_ids: template.relation_ids,
                    types: template.types.clone(),
                    anti_type: template.anti_type.clone(),
                    gamma_type: template.gamma_type.clone(),
                };
                let native = FusedI64PairCell::new(Arc::clone(&root));
                let public_run = || {
                    let start = Instant::now();
                    let result = public
                        .commit_from(&source, relation, vec![vec![crate::Value::I64(0)]], vec![])
                        .unwrap();
                    (start.elapsed().as_nanos(), result.gamma.inserted)
                };
                let native_run = || {
                    let start = Instant::now();
                    let candidate = root.prepare(1, KernelRevisionId::new(1), &delta).unwrap();
                    let (_, deltas) = native
                        .publish_registered(
                            candidate,
                            template.anti_type.clone(),
                            template.gamma_type.clone(),
                        )
                        .unwrap();
                    (start.elapsed().as_nanos(), deltas.unwrap().1.inserted)
                };
                let (pub_ns, pub_result, nat_ns, nat_result) = if rep % 2 == 0 {
                    let (a, b) = public_run();
                    let (c, d) = native_run();
                    (a, b, c, d)
                } else {
                    let (c, d) = native_run();
                    let (a, b) = public_run();
                    (a, b, c, d)
                };
                assert_eq!(
                    pub_result,
                    nat_result
                        .into_iter()
                        .map(|row| row.into_iter().map(Into::into).collect())
                        .collect::<Vec<Row>>()
                );
                println!("CONT89_PUBLIC_ABBA,{n},{rep},{pub_ns},{nat_ns}");
            }
        }
    }
}
