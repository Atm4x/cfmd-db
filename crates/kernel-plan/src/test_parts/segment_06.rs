
#[test]
fn cont891_large_registered_semantic_batch_cold_open_preserves_handles() {
    let dir = durable_test_dir("cont891-registered-semantic-batch");
    let relation = sid(89_101);
    let equivalence = sid(89_102);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(89_103));
    environment.pin_module(equivalence, digest);
    let mut schema = Schema::new(SchemaRevisionId::new(89_103));
    schema.define_relation(RelationDef {
        id: relation,
        columns: vec![TypeExpr::Scalar(ScalarType::I64)],
        semantics: RelationSemantics::Bag { column_equivalences: vec![equivalence] },
    }).unwrap();
    let context = SemanticContext { schema, environment };
    let binding = LayoutBinding { id: LayoutId(89_104), family: LayoutFamily::Columnar };
    let values = (0..8192_i64).collect::<Vec<_>>();
    let rows = values.iter().map(|&v| vec![Value::I64(v)]).collect::<Vec<_>>();
    let mut model = kernel_model::FiniteModel::default();
    model.relations.insert(relation, rows);
    let mut store = PhysicalStore::default();
    store.install(relation, binding, NativeRelation::typed_columnar(vec![
        NativeColumn::I64(values.into()),
    ]).unwrap()).unwrap();
    store.cont169_install_native_encoded_for_test(
        &SemanticIndexBinding::single(relation, binding, 0, equivalence),
        &context, &registry,
    ).unwrap();
    let revision = kernel_revision::Revision::build(
        RevisionId::new(89_105), &context, &registry,
        kernel_model::DatabaseState { model, ..Default::default() },
    ).unwrap();
    let root = RuntimeRevisionBundle::build(
        revision, store, BTreeMap::from([(relation, binding)]),
        &[RuntimeMaterializationSpec { id: test_materialization_id(), query: RelExpr::Scan(relation) }],
        &registry,
    ).unwrap();
    let runtime = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &dir, &registry,
    ).unwrap();
    let original = runtime.snapshot().unwrap();
    let original_handles = original.physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order();
    let delta = RelationDelta {
        removed: (7168..8192_i64).rev().map(|i| vec![Value::I64(i)]).collect(),
        inserted: Vec::new(),
        result_type: RelExpr::Scan(relation).typecheck(&context, &registry).unwrap(),
    };
    runtime.commit_relation_data(
        ClientTransactionId::new(89_106),
        &[RevisionRelationMutation {
            relation, delta: &delta, object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }],
        RevisionId::new(89_106),
    ).unwrap();
    let after = runtime.snapshot().unwrap();
    let expected_handles = original_handles[..7168].to_vec();
    let expected_rows = after.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
    assert_eq!(after.physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order(), expected_handles);
    assert_eq!(original.physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order(), original_handles);
    drop(after);
    drop(original);
    runtime.checkpoint_rowless458().unwrap();
    drop(runtime);
    let cold = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&dir).unwrap();
    assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order(), expected_handles);
    assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(relation).unwrap()
        .ordered().unwrap(), expected_rows);
    cold.checkpoint_rowless458().unwrap();
    drop(cold);
    let rotated = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&dir).unwrap();
    assert_eq!(rotated.snapshot().unwrap().physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order(), expected_handles);
    drop(rotated);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont894_full_registered_observable_checkpoint_cold_open_preserves_handles() {
    let dir = durable_test_dir("cont894-full-registered-atom-batch");
    let relation = sid(89_101);
    let equivalence = sid(89_102);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(89_103));
    environment.pin_module(equivalence, digest);
    let mut schema = Schema::new(SchemaRevisionId::new(89_103));
    schema.define_relation(RelationDef {
        id: relation,
        columns: vec![TypeExpr::Scalar(ScalarType::I64)],
        semantics: RelationSemantics::Bag { column_equivalences: vec![equivalence] },
    }).unwrap();
    let context = SemanticContext { schema, environment };
    let binding = LayoutBinding { id: LayoutId(89_104), family: LayoutFamily::Columnar };
    let values = (0..8192_i64).collect::<Vec<_>>();
    let rows = values.iter().map(|&v| vec![Value::I64(v)]).collect::<Vec<_>>();
    let mut model = kernel_model::FiniteModel::default();
    model.relations.insert(relation, rows);
    let mut store = PhysicalStore::default();
    store.install(relation, binding, NativeRelation::typed_columnar(vec![
        NativeColumn::I64(values.into()),
    ]).unwrap()).unwrap();
    store.cont169_install_native_encoded_for_test(
        &SemanticIndexBinding::single(relation, binding, 0, equivalence),
        &context, &registry,
    ).unwrap();
    store.install_observable_atom_state(
        SemanticIndexBinding::single(relation, binding, 0, equivalence),
        &context, &registry,
    ).unwrap();
    let revision = kernel_revision::Revision::build(
        RevisionId::new(89_105), &context, &registry,
        kernel_model::DatabaseState { model, ..Default::default() },
    ).unwrap();
    let root = RuntimeRevisionBundle::build(
        revision, store, BTreeMap::from([(relation, binding)]),
        &[RuntimeMaterializationSpec { id: test_materialization_id(), query: RelExpr::Scan(relation) }],
        &registry,
    ).unwrap();
    let runtime = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &dir, &registry,
    ).unwrap();
    let original = runtime.snapshot().unwrap();
    let original_handles = original.physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order();
    let delta = RelationDelta {
        removed: (7168..8192_i64).rev().map(|i| vec![Value::I64(i)]).collect(),
        inserted: Vec::new(),
        result_type: RelExpr::Scan(relation).typecheck(&context, &registry).unwrap(),
    };
    runtime.commit_relation_data(
        ClientTransactionId::new(89_106),
        &[RevisionRelationMutation {
            relation, delta: &delta, object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }],
        RevisionId::new(89_106),
    ).unwrap();
    let after = runtime.snapshot().unwrap();
    let expected_handles = original_handles[..7168].to_vec();
    let expected_rows = after.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
    assert_eq!(after.physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order(), expected_handles);
    assert_eq!(original.physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order(), original_handles);
    drop(after);
    drop(original);
    runtime.checkpoint_rowless458().unwrap();
    drop(runtime);
    let cold = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&dir).unwrap();
    assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order(), expected_handles);
    assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(relation).unwrap()
        .ordered().unwrap(), expected_rows);
    cold.checkpoint_rowless458().unwrap();
    drop(cold);
    let rotated = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&dir).unwrap();
    assert_eq!(rotated.snapshot().unwrap().physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order(), expected_handles);
    drop(rotated);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont887_nonprefix_text_bag_checkpoint_cold_open_preserves_physical_handles() {
    let dir = durable_test_dir("cont887-middle-text-rowless-cold-open");
    let relation = sid(88_701);
    let equivalence = sid(88_702);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::TextExact);
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(88_703));
    environment.pin_module(equivalence, digest);
    let mut schema = Schema::new(SchemaRevisionId::new(88_703));
    schema.define_relation(RelationDef {
        id: relation,
        columns: vec![TypeExpr::Scalar(ScalarType::Text)],
        semantics: RelationSemantics::Bag {
            column_equivalences: vec![equivalence],
        },
    }).unwrap();
    let context = SemanticContext { schema, environment };
    let binding = LayoutBinding { id: LayoutId(88_704), family: LayoutFamily::Columnar };
    let text = (0..8192).map(|i| format!("entry-{i:08}-{}", "λ".repeat(4)))
        .collect::<Vec<_>>();
    let rows = text.iter().cloned().map(|value| vec![Value::Text(value.into())]).collect::<Vec<_>>();
    let mut model = kernel_model::FiniteModel::default();
    model.relations.insert(relation, rows);
    let mut store = PhysicalStore::default();
    store.install(relation, binding, NativeRelation::typed_columnar(vec![
        NativeColumn::Text(text.clone().into_iter().map(kernel_model::PayloadText::from).collect::<Vec<_>>().into()),
    ]).unwrap()).unwrap();
    let revision = kernel_revision::Revision::build(
        RevisionId::new(88_705), &context, &registry,
        kernel_model::DatabaseState { model, ..Default::default() },
    ).unwrap();
    let root = RuntimeRevisionBundle::build(
        revision, store, BTreeMap::from([(relation, binding)]),
        &[RuntimeMaterializationSpec { id: test_materialization_id(), query: RelExpr::Scan(relation) }],
        &registry,
    ).unwrap();
    let runtime = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &dir, &registry,
    ).unwrap();
    let before = runtime.snapshot().unwrap();
    let original_handles = before.physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order();
    let removed_rows = (4096..5120).rev()
        .map(|i| vec![Value::Text(text[i].clone().into())]).collect::<Vec<_>>();
    let delta = RelationDelta {
        inserted: Vec::new(), removed: removed_rows,
        result_type: RelExpr::Scan(relation).typecheck(&context, &registry).unwrap(),
    };
    runtime.commit_relation_data(
        ClientTransactionId::new(88_706),
        &[RevisionRelationMutation {
            relation, delta: &delta, object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }],
        RevisionId::new(88_706),
    ).unwrap();
    let after = runtime.snapshot().unwrap();
    let expected_handles = original_handles.iter().enumerate()
        .filter(|(index,_)| !(4096..5120).contains(index))
        .map(|(_,handle)| *handle).collect::<Vec<_>>();
    let retained_rows = after.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
    assert_eq!(after.physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order(), expected_handles);
    assert_eq!(before.physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order(), original_handles);
    drop(before);
    drop(after);
    runtime.checkpoint_rowless458().unwrap();
    drop(runtime);
    let cold = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&dir).unwrap();
    assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order(), expected_handles);
    assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(relation).unwrap()
        .ordered().unwrap(), retained_rows);
    cold.checkpoint_rowless458().unwrap();
    drop(cold);
    let rotated = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&dir).unwrap();
    assert_eq!(rotated.snapshot().unwrap().physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order(), expected_handles);
    drop(rotated);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn typed_stateful_group_count_consumes_filtered_projected_batch_selection() {
    let relation = sid(402);
    let equivalence = sid(403);
    let (context, registry) = two_i64_column_context(relation, equivalence, 51);
    let logical = RelExpr::Group {
        input: Box::new(RelExpr::Project {
            input: Box::new(RelExpr::FilterEqConst {
                input: Box::new(RelExpr::Scan(relation)),
                column: 0,
                value: Value::I64(1),
                equivalence,
            }),
            columns: vec![1],
        }),
        group_columns: vec![0],
        group_equivalences: vec![equivalence],
        aggregate: AggregateSpec::Count {
            result_equivalence: equivalence,
        },
    };
    let binding = LayoutBinding {
        id: LayoutId(971),
        family: LayoutFamily::Columnar,
    };
    let mut catalog = PhysicalCatalog::default();
    catalog.bind_relation(relation, binding);
    let prepared = prepare_with_catalog(logical.clone(), &context, &registry, &catalog).unwrap();
    let source = [(1_i64, 10_i64), (1, 10), (1, 20), (2, 10)];
    let mut store = PhysicalStore::default();
    store
        .install(
            relation,
            binding,
            NativeRelation::typed_columnar(vec![
                NativeColumn::I64(source.iter().map(|row| row.0).collect()),
                NativeColumn::I64(source.iter().map(|row| row.1).collect()),
            ])
            .unwrap(),
        )
        .unwrap();
    let (native, stats) = prepared.execute_native_pinned(&store, &registry).unwrap();
    let mut model = kernel_model::FiniteModel::default();
    model.relations.insert(
        relation,
        source
            .iter()
            .map(|(key, payload)| vec![Value::I64(*key), Value::I64(*payload)])
            .collect(),
    );
    let reference = logical.evaluate(&model, &context, &registry).unwrap();
    assert_eq!(native, reference);
    assert_eq!(
        native.rows(),
        &[
            vec![Value::I64(10), Value::I64(2)],
            vec![Value::I64(20), Value::I64(1)]
        ]
    );
    assert_eq!(stats.typed_batch_chain_hits, 1);
    assert_eq!(stats.typed_stateful_batch_hits, 1);
}

#[test]
fn typed_stateful_group_exact_f64_sum_reads_only_group_key_and_aggregate_column() {
    let relation = sid(404);
    let i64_eq = sid(405);
    let f64_eq = sid(406);
    let mut registry = SemanticRegistry::default();
    let i64_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
    let f64_digest = registry.install_equivalence(EquivalenceModule::F64Bitwise);
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(52));
    environment.pin_module(i64_eq, i64_digest);
    environment.pin_module(f64_eq, f64_digest);
    let mut schema = Schema::new(SchemaRevisionId::new(52));
    schema
        .define_relation(RelationDef {
            id: relation,
            columns: vec![
                TypeExpr::Scalar(ScalarType::I64),
                TypeExpr::Scalar(ScalarType::F64),
            ],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![i64_eq, f64_eq],
            },
        })
        .unwrap();
    let context = SemanticContext {
        schema,
        environment,
    };
    let logical = RelExpr::Group {
        input: Box::new(RelExpr::Scan(relation)),
        group_columns: vec![0],
        group_equivalences: vec![i64_eq],
        aggregate: AggregateSpec::ExactF64Sum {
            value_column: 1,
            result_equivalence: f64_eq,
        },
    };
    let binding = LayoutBinding {
        id: LayoutId(972),
        family: LayoutFamily::Columnar,
    };
    let mut catalog = PhysicalCatalog::default();
    catalog.bind_relation(relation, binding);
    let prepared = prepare_with_catalog(logical.clone(), &context, &registry, &catalog).unwrap();
    let source = [(1_i64, 1.5_f64), (1, 2.25), (2, -0.75)];
    let mut store = PhysicalStore::default();
    store
        .install(
            relation,
            binding,
            NativeRelation::typed_columnar(vec![
                NativeColumn::I64(source.iter().map(|row| row.0).collect()),
                NativeColumn::F64Bits(source.iter().map(|row| row.1.to_bits()).collect()),
            ])
            .unwrap(),
        )
        .unwrap();
    let (native, stats) = prepared.execute_native_pinned(&store, &registry).unwrap();
    let mut model = kernel_model::FiniteModel::default();
    model.relations.insert(
        relation,
        source
            .iter()
            .map(|(key, value)| vec![Value::I64(*key), Value::F64Bits(value.to_bits())])
            .collect(),
    );
    let reference = logical.evaluate(&model, &context, &registry).unwrap();
    assert_eq!(native, reference);
    assert_eq!(stats.typed_stateful_batch_hits, 1);
}

#[test]
fn typed_stateful_top_k_with_ties_sorts_positions_before_materializing_rows() {
    let relation = sid(407);
    let equivalence = sid(408);
    let (mut context, mut registry) = two_i64_column_context(relation, equivalence, 53);
    let ordering = sid(409);
    let ordering_digest = registry.install_ordering(kernel_semantics::OrderingModule::I64Ascending);
    context.environment.pin_module(ordering, ordering_digest);
    let logical = RelExpr::TopKWithTies {
        input: Box::new(RelExpr::Project {
            input: Box::new(RelExpr::FilterEqConst {
                input: Box::new(RelExpr::Scan(relation)),
                column: 0,
                value: Value::I64(1),
                equivalence,
            }),
            columns: vec![1],
        }),
        column: 0,
        ordering,
        direction: OrderDirection::Ascending,
        k: 2,
    };
    let binding = LayoutBinding {
        id: LayoutId(973),
        family: LayoutFamily::Columnar,
    };
    let mut catalog = PhysicalCatalog::default();
    catalog.bind_relation(relation, binding);
    let prepared = prepare_with_catalog(logical.clone(), &context, &registry, &catalog).unwrap();
    let source = [(1_i64, 30_i64), (1, 20), (1, 20), (1, 10), (2, 0)];
    let mut store = PhysicalStore::default();
    store
        .install(
            relation,
            binding,
            NativeRelation::typed_columnar(vec![
                NativeColumn::I64(source.iter().map(|row| row.0).collect()),
                NativeColumn::I64(source.iter().map(|row| row.1).collect()),
            ])
            .unwrap(),
        )
        .unwrap();
    let (native, stats) = prepared.execute_native_pinned(&store, &registry).unwrap();
    let mut model = kernel_model::FiniteModel::default();
    model.relations.insert(
        relation,
        source
            .iter()
            .map(|(key, payload)| vec![Value::I64(*key), Value::I64(*payload)])
            .collect(),
    );
    let reference = logical.evaluate(&model, &context, &registry).unwrap();
    assert_eq!(native, reference);
    assert_eq!(
        native.rows(),
        &[
            vec![Value::I64(10)],
            vec![Value::I64(20)],
            vec![Value::I64(20)]
        ]
    );
    assert_eq!(stats.typed_batch_chain_hits, 1);
    assert_eq!(stats.typed_stateful_batch_hits, 1);
}

#[test]
fn typed_group_top_k_producer_chain_stays_columnar_until_final_output() {
    let relation = sid(420);
    let equivalence = sid(421);
    let (mut context, mut registry) = two_i64_column_context(relation, equivalence, 55);
    let ordering = sid(422);
    let ordering_digest = registry.install_ordering(kernel_semantics::OrderingModule::I64Ascending);
    context.environment.pin_module(ordering, ordering_digest);
    let group = RelExpr::Group {
        input: Box::new(RelExpr::Scan(relation)),
        group_columns: vec![1],
        group_equivalences: vec![equivalence],
        aggregate: AggregateSpec::Count {
            result_equivalence: equivalence,
        },
    };
    let top_k = RelExpr::TopKWithTies {
        input: Box::new(group),
        column: 1,
        ordering,
        direction: OrderDirection::Ascending,
        k: 1,
    };
    let filtered = RelExpr::FilterEqConst {
        input: Box::new(top_k),
        column: 1,
        value: Value::I64(1),
        equivalence,
    };
    let logical = RelExpr::Project {
        input: Box::new(filtered),
        columns: vec![0],
    };
    let binding = LayoutBinding {
        id: LayoutId(975),
        family: LayoutFamily::Columnar,
    };
    let mut catalog = PhysicalCatalog::default();
    catalog.bind_relation(relation, binding);
    let prepared = prepare_with_catalog(logical.clone(), &context, &registry, &catalog).unwrap();
    let source = [(0_i64, 10_i64), (0, 10), (0, 20), (0, 30), (0, 30)];
    let mut store = PhysicalStore::default();
    store
        .install(
            relation,
            binding,
            NativeRelation::typed_columnar(vec![
                NativeColumn::I64(source.iter().map(|row| row.0).collect()),
                NativeColumn::I64(source.iter().map(|row| row.1).collect()),
            ])
            .unwrap(),
        )
        .unwrap();
    let (native, stats) = prepared.execute_native_pinned(&store, &registry).unwrap();
    let mut model = kernel_model::FiniteModel::default();
    model.relations.insert(
        relation,
        source
            .iter()
            .map(|(left, right)| vec![Value::I64(*left), Value::I64(*right)])
            .collect(),
    );
    assert_eq!(
        native,
        logical.evaluate(&model, &context, &registry).unwrap()
    );
    assert_eq!(native.rows(), &[vec![Value::I64(20)]]);
    assert_eq!(stats.typed_stateful_producer_hits, 1);
    assert_eq!(stats.typed_stateful_batch_hits, 0);
}

#[test]
fn typed_text_group_producer_uses_primitive_canonical_keys() {
    let relation = sid(423);
    let text_equivalence = sid(424);
    let count_equivalence = sid(425);
    let mut registry = SemanticRegistry::default();
    let text_digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
    let count_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(56));
    environment.pin_module(text_equivalence, text_digest);
    environment.pin_module(count_equivalence, count_digest);
    let mut schema = Schema::new(SchemaRevisionId::new(56));
    schema
        .define_relation(RelationDef {
            id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::Text)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![text_equivalence],
            },
        })
        .unwrap();
    let context = SemanticContext {
        schema,
        environment,
    };
    let logical = RelExpr::Project {
        input: Box::new(RelExpr::Group {
            input: Box::new(RelExpr::Scan(relation)),
            group_columns: vec![0],
            group_equivalences: vec![text_equivalence],
            aggregate: AggregateSpec::Count {
                result_equivalence: count_equivalence,
            },
        }),
        columns: vec![0],
    };
    let binding = LayoutBinding {
        id: LayoutId(976),
        family: LayoutFamily::Columnar,
    };
    let mut catalog = PhysicalCatalog::default();
    catalog.bind_relation(relation, binding);
    let prepared = prepare_with_catalog(logical.clone(), &context, &registry, &catalog).unwrap();
    let values = vec!["A".to_owned(), "a".to_owned(), "B".to_owned()];
    let mut store = PhysicalStore::default();
    store
        .install(
            relation,
            binding,
            NativeRelation::typed_columnar(vec![NativeColumn::Text(values.clone().into_iter().map(kernel_model::PayloadText::from).collect::<Vec<_>>().into())])
                .unwrap(),
        )
        .unwrap();
    let (native, stats) = prepared.execute_native_pinned(&store, &registry).unwrap();
    let mut model = kernel_model::FiniteModel::default();
    model.relations.insert(
        relation,
        values
            .into_iter()
            .map(|value| vec![Value::Text(value.into())])
            .collect(),
    );
    assert_eq!(
        native,
        logical.evaluate(&model, &context, &registry).unwrap()
    );
    assert_eq!(stats.typed_stateful_producer_hits, 1);
}

#[test]
fn typed_f64_top_k_producer_stays_columnar_until_project_boundary() {
    let relation = sid(426);
    let equivalence = sid(427);
    let ordering = sid(428);
    let mut registry = SemanticRegistry::default();
    let equivalence_digest = registry.install_equivalence(EquivalenceModule::F64Bitwise);
    let ordering_digest = registry.install_ordering(kernel_semantics::OrderingModule::F64Total);
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(57));
    environment.pin_module(equivalence, equivalence_digest);
    environment.pin_module(ordering, ordering_digest);
    let mut schema = Schema::new(SchemaRevisionId::new(57));
    schema
        .define_relation(RelationDef {
            id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::F64)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![equivalence],
            },
        })
        .unwrap();
    let context = SemanticContext {
        schema,
        environment,
    };
    let logical = RelExpr::Project {
        input: Box::new(RelExpr::TopKWithTies {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            ordering,
            direction: OrderDirection::Ascending,
            k: 2,
        }),
        columns: vec![0],
    };
    let binding = LayoutBinding {
        id: LayoutId(977),
        family: LayoutFamily::Columnar,
    };
    let mut catalog = PhysicalCatalog::default();
    catalog.bind_relation(relation, binding);
    let prepared = prepare_with_catalog(logical.clone(), &context, &registry, &catalog).unwrap();
    let values = [-0.0_f64, 1.0, -1.0, 0.0];
    let mut store = PhysicalStore::default();
    store
        .install(
            relation,
            binding,
            NativeRelation::typed_columnar(vec![NativeColumn::F64Bits(
                values.iter().map(|value| value.to_bits()).collect(),
            )])
            .unwrap(),
        )
        .unwrap();
    let (native, stats) = prepared.execute_native_pinned(&store, &registry).unwrap();
    let mut model = kernel_model::FiniteModel::default();
    model.relations.insert(
        relation,
        values
            .into_iter()
            .map(|value| vec![Value::F64Bits(value.to_bits())])
            .collect(),
    );
    assert_eq!(
        native,
        logical.evaluate(&model, &context, &registry).unwrap()
    );
    assert_eq!(stats.typed_stateful_producer_hits, 1);
}

#[test]
fn typed_top_k_can_feed_group_without_row_materialization() {
    let relation = sid(429);
    let equivalence = sid(430);
    let (mut context, mut registry) = two_i64_column_context(relation, equivalence, 58);
    let ordering = sid(431);
    let ordering_digest = registry.install_ordering(kernel_semantics::OrderingModule::I64Ascending);
    context.environment.pin_module(ordering, ordering_digest);
    let top_k = RelExpr::TopKWithTies {
        input: Box::new(RelExpr::Scan(relation)),
        column: 1,
        ordering,
        direction: OrderDirection::Descending,
        k: 2,
    };
    let group = RelExpr::Group {
        input: Box::new(top_k),
        group_columns: vec![0],
        group_equivalences: vec![equivalence],
        aggregate: AggregateSpec::Count {
            result_equivalence: equivalence,
        },
    };
    let logical = RelExpr::Project {
        input: Box::new(group),
        columns: vec![0, 1],
    };
    let binding = LayoutBinding {
        id: LayoutId(978),
        family: LayoutFamily::Columnar,
    };
    let mut catalog = PhysicalCatalog::default();
    catalog.bind_relation(relation, binding);
    let prepared = prepare_with_catalog(logical.clone(), &context, &registry, &catalog).unwrap();
    let source = [(1_i64, 10_i64), (1, 20), (2, 30), (2, 40)];
    let mut store = PhysicalStore::default();
    store
        .install(
            relation,
            binding,
            NativeRelation::typed_columnar(vec![
                NativeColumn::I64(source.iter().map(|row| row.0).collect()),
                NativeColumn::I64(source.iter().map(|row| row.1).collect()),
            ])
            .unwrap(),
        )
        .unwrap();
    let (native, stats) = prepared.execute_native_pinned(&store, &registry).unwrap();
    let mut model = kernel_model::FiniteModel::default();
    model.relations.insert(
        relation,
        source
            .iter()
            .map(|(key, value)| vec![Value::I64(*key), Value::I64(*value)])
            .collect(),
    );
    assert_eq!(
        native,
        logical.evaluate(&model, &context, &registry).unwrap()
    );
    assert_eq!(native.rows(), &[vec![Value::I64(2), Value::I64(2)]]);
    assert_eq!(stats.typed_stateful_producer_hits, 1);
}

#[test]
fn typed_i64_top_k_descending_selects_high_threshold_with_ties() {
    let mut positions = vec![0, 1, 2, 3, 4];
    let values = [1_i64, 9, 8, 8, 2];
    let mut stats = ExecutionStats::default();
    select_top_k_i64_positions_for_test(
        &mut positions,
        &values,
        OrderDirection::Descending,
        2,
        &mut stats,
    );
    assert_eq!(
        positions
            .iter()
            .map(|&position| values[position])
            .collect::<Vec<_>>(),
        vec![9, 8, 8]
    );
}

#[test]
fn typed_f64_top_k_uses_bounded_semantic_frontier() {
    let ordering = sid(9_771);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_ordering(OrderingModule::F64Total);
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(9_771));
    environment.pin_module(ordering, digest);
    let context = SemanticContext {
        schema: Schema::new(SchemaRevisionId::new(9_771)),
        environment,
    };
    let values = (0..1_000)
        .rev()
        .map(|value| f64::from(value).to_bits())
        .collect::<Vec<_>>();
    let column = NativeColumn::F64Bits(values.clone().into());
    let mut positions = (0..values.len()).collect::<Vec<_>>();
    let mut stats = ExecutionStats::default();
    select_top_k_semantic_positions_for_test(
        &mut positions,
        &column,
        0,
        ordering,
        OrderDirection::Ascending,
        2,
        &context,
        &registry,
        &mut stats,
    )
    .unwrap();
    assert_eq!(positions.len(), 2);
    assert_eq!(values[positions[0]], 0.0_f64.to_bits());
    assert_eq!(values[positions[1]], 1.0_f64.to_bits());
    assert_eq!(stats.values_read, values.len());
}

#[test]
fn native_group_count_matches_logical_reference_including_empty_global_group() {
    let (context, registry, relation) = planning_context();
    for (group_columns, rows) in [
        (
            vec![0],
            vec![
                vec![Value::I64(1)],
                vec![Value::I64(1)],
                vec![Value::I64(2)],
            ],
        ),
        (Vec::new(), Vec::new()),
    ] {
        let group_equivalences = if group_columns.is_empty() {
            Vec::new()
        } else {
            vec![sid(101)]
        };
        let logical = RelExpr::Group {
            input: Box::new(RelExpr::Scan(relation)),
            group_columns,
            group_equivalences,
            aggregate: AggregateSpec::Count {
                result_equivalence: sid(101),
            },
        };
        let binding = LayoutBinding {
            id: LayoutId(903),
            family: LayoutFamily::RowStore,
        };
        let mut catalog = PhysicalCatalog::default();
        catalog.bind_relation(relation, binding);
        let prepared =
            prepare_with_catalog(logical.clone(), &context, &registry, &catalog).unwrap();
        let mut store = PhysicalStore::default();
        store
            .install(relation, binding, NativeRelation::row_store(rows.clone()))
            .unwrap();
        let (native, _) = prepared.execute_native_pinned(&store, &registry).unwrap();
        let mut model = kernel_model::FiniteModel::default();
        model.relations.insert(relation, rows);
        let reference = logical.evaluate(&model, &context, &registry).unwrap();
        assert_eq!(native, reference);
    }
}

#[test]
fn native_group_exact_f64_sum_matches_logical_reference() {
    let relation = sid(210);
    let equivalence = sid(211);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::F64Bitwise);
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(2));
    environment.pin_module(equivalence, digest);
    let mut schema = Schema::new(SchemaRevisionId::new(2));
    schema
        .define_relation(RelationDef {
            id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::F64)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![equivalence],
            },
        })
        .unwrap();
    let context = SemanticContext {
        schema,
        environment,
    };
    let logical = RelExpr::Group {
        input: Box::new(RelExpr::Scan(relation)),
        group_columns: Vec::new(),
        group_equivalences: Vec::new(),
        aggregate: AggregateSpec::ExactF64Sum {
            value_column: 0,
            result_equivalence: equivalence,
        },
    };
    let binding = LayoutBinding {
        id: LayoutId(910),
        family: LayoutFamily::RowStore,
    };
    let mut catalog = PhysicalCatalog::default();
    catalog.bind_relation(relation, binding);
    let prepared = prepare_with_catalog(logical.clone(), &context, &registry, &catalog).unwrap();
    let rows = [1.5_f64, 2.25, -0.75]
        .into_iter()
        .map(|value| vec![Value::F64Bits(value.to_bits())])
        .collect::<Vec<_>>();
    let mut store = PhysicalStore::default();
    store
        .install(relation, binding, NativeRelation::row_store(rows.clone()))
        .unwrap();
    let (native, _) = prepared.execute_native_pinned(&store, &registry).unwrap();
    let mut model = kernel_model::FiniteModel::default();
    model.relations.insert(relation, rows);
    let reference = logical.evaluate(&model, &context, &registry).unwrap();
    assert_eq!(native, reference);
}

#[test]
fn native_top_k_with_ties_matches_logical_reference() {
    let (mut context, mut registry, relation) = planning_context();
    let ordering = sid(102);
    let digest = registry.install_ordering(kernel_semantics::OrderingModule::I64Ascending);
    context.environment.pin_module(ordering, digest);
    let logical = RelExpr::TopKWithTies {
        input: Box::new(RelExpr::Scan(relation)),
        column: 0,
        ordering,
        direction: OrderDirection::Ascending,
        k: 2,
    };
    let binding = LayoutBinding {
        id: LayoutId(906),
        family: LayoutFamily::RowStore,
    };
    let mut catalog = PhysicalCatalog::default();
    catalog.bind_relation(relation, binding);
    let prepared = prepare_with_catalog(logical.clone(), &context, &registry, &catalog).unwrap();
    let rows = vec![
        vec![Value::I64(3)],
        vec![Value::I64(2)],
        vec![Value::I64(1)],
        vec![Value::I64(2)],
    ];
    let mut store = PhysicalStore::default();
    store
        .install(relation, binding, NativeRelation::row_store(rows.clone()))
        .unwrap();
    let (native, _) = prepared.execute_native_pinned(&store, &registry).unwrap();
    let mut model = kernel_model::FiniteModel::default();
    model.relations.insert(relation, rows);
    let reference = logical.evaluate(&model, &context, &registry).unwrap();
    assert_eq!(native, reference);
}

#[test]
fn ordered_view_cursor_is_revision_gamma_bound_and_layout_independent_under_ties() {
    let relation = sid(9_995_000);
    let equivalence = sid(9_995_001);
    let ordering = sid(9_995_002);
    let revision = RevisionId::new(9_995_000);
    let (mut context, mut registry) = two_i64_column_context(relation, equivalence, 9_995_000);
    let ordering_digest = registry.install_ordering(OrderingModule::I64Ascending);
    context.environment.pin_module(ordering, ordering_digest);
    let logical = RelExpr::Scan(relation);
    let rows = vec![
        vec![Value::I64(2), Value::I64(4)],
        vec![Value::I64(1), Value::I64(2)],
        vec![Value::I64(1), Value::I64(1)],
        vec![Value::I64(2), Value::I64(3)],
        vec![Value::I64(1), Value::I64(1)],
    ];
    let expected = [
        vec![Value::I64(1), Value::I64(1)],
        vec![Value::I64(1), Value::I64(1)],
        vec![Value::I64(1), Value::I64(2)],
        vec![Value::I64(2), Value::I64(3)],
        vec![Value::I64(2), Value::I64(4)],
    ];
    let mut prepared_and_stores = Vec::new();
    for (binding, data) in ordered_view_test_backends(&rows) {
        prepared_and_stores.push(install_ordered_view_backend(
            relation, binding, data, &logical, &context, &registry, revision,
        ));
    }
    let spec = OrderedViewSpec {
        column: 0,
        ordering,
        direction: OrderDirection::Ascending,
    };
    let first_view = prepared_and_stores[0]
        .0
        .ordered_view(spec.clone(), &registry)
        .unwrap();
    let first_snapshot = first_view
        .snapshot_native_pinned(&prepared_and_stores[0].1, &registry)
        .unwrap();
    let first = first_snapshot.page(None, 2).unwrap();
    assert_eq!(first.rows, expected[..2]);
    let cursor = first.next_cursor.unwrap();
    assert_eq!(cursor.revision(), revision);
    assert_eq!(cursor.semantic_revision(), context.revision());
    for (prepared, store) in &prepared_and_stores {
        let view = prepared.ordered_view(spec.clone(), &registry).unwrap();
        let snapshot = view.snapshot_native_pinned(store, &registry).unwrap();
        let second = snapshot.page(Some(&cursor), 2).unwrap();
        assert_eq!(second.rows, expected[2..4]);
        let third = snapshot.page(second.next_cursor.as_ref(), 2).unwrap();
        assert_eq!(third.rows, expected[4..]);
        assert!(third.next_cursor.is_none());
    }
    let mut wrong_revision_store = prepared_and_stores[0].1.clone();
    wrong_revision_store.set_revision_for_test(Some(RevisionId::new(9_995_999)));
    let wrong_revision_snapshot = first_view
        .snapshot_native_pinned(&wrong_revision_store, &registry)
        .unwrap();
    assert_eq!(
        wrong_revision_snapshot.page(Some(&cursor), 2),
        Err(OrderedViewError::CursorBindingMismatch)
    );
    let descending = prepared_and_stores[0]
        .0
        .ordered_view(
            OrderedViewSpec {
                direction: OrderDirection::Descending,
                ..spec.clone()
            },
            &registry,
        )
        .unwrap();
    let descending_snapshot = descending
        .snapshot_native_pinned(&prepared_and_stores[0].1, &registry)
        .unwrap();
    assert_eq!(
        descending_snapshot.page(None, 8).unwrap().rows,
        vec![
            vec![Value::I64(2), Value::I64(3)],
            vec![Value::I64(2), Value::I64(4)],
            vec![Value::I64(1), Value::I64(1)],
            vec![Value::I64(1), Value::I64(1)],
            vec![Value::I64(1), Value::I64(2)],
        ]
    );
    assert_eq!(
        descending_snapshot.page(Some(&cursor), 2),
        Err(OrderedViewError::CursorBindingMismatch)
    );
    ordered_view_rejects_semantic_revision_drift(
        relation,
        equivalence,
        ordering,
        logical,
        &prepared_and_stores[0].1,
        &cursor,
    );
}

fn ordered_view_rejects_semantic_revision_drift(
    relation: SemanticId,
    equivalence: SemanticId,
    ordering: SemanticId,
    logical: RelExpr,
    store: &PhysicalStore,
    cursor: &OrderedViewCursor,
) {
    let (mut context, mut registry) = two_i64_column_context(relation, equivalence, 9_995_000);
    let ordering_digest = registry.install_ordering(OrderingModule::I64Ascending);
    context.environment.pin_module(ordering, ordering_digest);
    let unrelated = sid(9_995_099);
    let unrelated_digest = registry.install_equivalence(EquivalenceModule::BoolExact);
    context.environment.pin_module(unrelated, unrelated_digest);
    let binding = LayoutBinding {
        id: LayoutId(9_995_010),
        family: LayoutFamily::RowStore,
    };
    let mut catalog = PhysicalCatalog::default();
    catalog.bind_relation(relation, binding);
    let prepared = prepare_with_catalog(logical, &context, &registry, &catalog).unwrap();
    let view = prepared
        .ordered_view(
            OrderedViewSpec {
                column: 0,
                ordering,
                direction: OrderDirection::Ascending,
            },
            &registry,
        )
        .unwrap();
    let snapshot = view.snapshot_native_pinned(store, &registry).unwrap();
    assert_eq!(
        snapshot.page(Some(cursor), 2),
        Err(OrderedViewError::CursorBindingMismatch)
    );
}

#[test]
fn ordered_view_requires_revision_binding_and_congruent_ordering() {
    let (mut context, mut registry, relation) = planning_context();
    let ordering = sid(9_995_100);
    let ordering_digest = registry.install_ordering(OrderingModule::I64Ascending);
    context.environment.pin_module(ordering, ordering_digest);
    let binding = LayoutBinding {
        id: LayoutId(9_995_100),
        family: LayoutFamily::RowStore,
    };
    let mut catalog = PhysicalCatalog::default();
    catalog.bind_relation(relation, binding);
    let prepared =
        prepare_with_catalog(RelExpr::Scan(relation), &context, &registry, &catalog).unwrap();
    let view = prepared
        .ordered_view(
            OrderedViewSpec {
                column: 0,
                ordering,
                direction: OrderDirection::Ascending,
            },
            &registry,
        )
        .unwrap();
    let mut store = PhysicalStore::default();
    store
        .install(
            relation,
            binding,
            NativeRelation::row_store(vec![vec![Value::I64(1)]]),
        )
        .unwrap();
    assert_eq!(
        view.snapshot_native_pinned(&store, &registry),
        Err(OrderedViewError::UnboundPhysicalRevision)
    );
    store.bind_revision(RevisionId::new(1)).unwrap();
    let snapshot = view.snapshot_native_pinned(&store, &registry).unwrap();
    assert_eq!(snapshot.page(None, 0), Err(OrderedViewError::ZeroPageSize));
}

#[test]
fn ordered_view_snapshot_compacts_bag_multiplicity_and_seeks_within_run() {
    let (mut context, mut registry, relation) = planning_context();
    let ordering = sid(9_995_101);
    let ordering_digest = registry.install_ordering(OrderingModule::I64Ascending);
    context.environment.pin_module(ordering, ordering_digest);
    let binding = LayoutBinding {
        id: LayoutId(9_995_101),
        family: LayoutFamily::RowStore,
    };
    let mut catalog = PhysicalCatalog::default();
    catalog.bind_relation(relation, binding);
    let prepared =
        prepare_with_catalog(RelExpr::Scan(relation), &context, &registry, &catalog).unwrap();
    let view = prepared
        .ordered_view(
            OrderedViewSpec {
                column: 0,
                ordering,
                direction: OrderDirection::Ascending,
            },
            &registry,
        )
        .unwrap();
    let row = vec![Value::I64(7)];
    let mut store = PhysicalStore::default();
    store
        .install(
            relation,
            binding,
            NativeRelation::row_store(vec![row.clone(); 10_000]),
        )
        .unwrap();
    store.bind_revision(RevisionId::new(9_995_101)).unwrap();

    let snapshot = view.snapshot_native_pinned(&store, &registry).unwrap();
    assert_eq!(snapshot.run_count_for_test(), 1);
    assert_eq!(snapshot.first_run_count_for_test().unwrap(), 10_000);

    let first = snapshot.page(None, 3).unwrap();
    assert_eq!(first.rows, vec![row.clone(); 3]);
    let first_cursor = first.next_cursor.unwrap();
    assert_eq!(first_cursor.occurrence, 2);
    let second = snapshot.page(Some(&first_cursor), 3).unwrap();
    assert_eq!(second.rows, vec![row; 3]);
    assert_eq!(second.next_cursor.as_ref().unwrap().occurrence, 5);

    let mut invalid = first_cursor;
    invalid.occurrence = 10_000;
    assert_eq!(
        snapshot.page(Some(&invalid), 3),
        Err(OrderedViewError::CursorPositionMismatch)
    );
}

#[test]
fn prepared_ordered_view_keeps_bound_ordering_after_registry_replacement() {
    let (mut context, mut registry, relation) = planning_context();
    let ordering = sid(9_995_111);
    let ordering_digest = registry.install_ordering(OrderingModule::I64Ascending);
    context.environment.pin_module(ordering, ordering_digest);
    let binding = LayoutBinding {
        id: LayoutId(9_995_111),
        family: LayoutFamily::RowStore,
    };
    let mut catalog = PhysicalCatalog::default();
    catalog.bind_relation(relation, binding);
    let prepared =
        prepare_with_catalog(RelExpr::Scan(relation), &context, &registry, &catalog).unwrap();
    let view = prepared
        .ordered_view(
            OrderedViewSpec {
                column: 0,
                ordering,
                direction: OrderDirection::Ascending,
            },
            &registry,
        )
        .unwrap();
    let mut store = PhysicalStore::default();
    store
        .install(
            relation,
            binding,
            NativeRelation::row_store(vec![vec![Value::I64(2)], vec![Value::I64(1)]]),
        )
        .unwrap();
    store.bind_revision(RevisionId::new(9_995_111)).unwrap();

    let mut replacement_registry = SemanticRegistry::default();
    replacement_registry.install_equivalence(EquivalenceModule::I64Exact);
    let snapshot = view
        .snapshot_native_pinned(&store, &replacement_registry)
        .unwrap();
    assert!(
        snapshot
            .schema_binding()
            .same_authority(prepared.schema_binding())
    );
    let cursor = snapshot.page(None, 1).unwrap().next_cursor.unwrap();
    assert!(
        cursor
            .schema_binding()
            .same_authority(snapshot.schema_binding())
    );
    assert_eq!(
        snapshot.page(None, 2).unwrap().rows,
        vec![vec![Value::I64(1)], vec![Value::I64(2)]]
    );
}

fn ordered_materialization_fixture() -> (
    SemanticContext,
    SemanticRegistry,
    SemanticId,
    LayoutBinding,
    RelExpr,
    SemanticId,
    RuntimeRevisionBundle,
) {
    let (mut context, mut registry, relation) = planning_context();
    let ordering = sid(9_995_102);
    let ordering_digest = registry.install_ordering(OrderingModule::I64Ascending);
    context.environment.pin_module(ordering, ordering_digest);
    let binding = LayoutBinding {
        id: LayoutId(9_995_102),
        family: LayoutFamily::Columnar,
    };
    let query = RelExpr::Scan(relation);
    let rows = [3_i64, 1, 2, 2];
    let mut model = kernel_model::FiniteModel::default();
    model.relations.insert(
        relation,
        rows.iter()
            .copied()
            .map(|value| vec![Value::I64(value)])
            .collect(),
    );
    let mut store = PhysicalStore::default();
    store
        .install(
            relation,
            binding,
            NativeRelation::typed_columnar(vec![NativeColumn::I64(rows.to_vec().into())]).unwrap(),
        )
        .unwrap();
    let revision = kernel_revision::Revision::build(
        RevisionId::new(9_995_102),
        &context,
        &registry,
        kernel_model::DatabaseState {
            model,
            ..kernel_model::DatabaseState::default()
        },
    )
    .unwrap();
    let runtime = RuntimeRevisionBundle::build(
        revision,
        store,
        BTreeMap::from([(relation, binding)]),
        &[RuntimeMaterializationSpec {
            id: test_materialization_id(),
            query: query.clone(),
        }],
        &registry,
    )
    .unwrap();
    (
        context, registry, relation, binding, query, ordering, runtime,
    )
}

#[test]
fn ordered_view_snapshot_can_use_runtime_maintained_materialization_without_plan_execution() {
    let (context, registry, relation, binding, query, ordering, runtime) =
        ordered_materialization_fixture();
    let mut catalog = PhysicalCatalog::default();
    catalog.bind_relation(relation, binding);
    let prepared = prepare_with_catalog(query.clone(), &context, &registry, &catalog).unwrap();
    let view = prepared
        .ordered_view(
            OrderedViewSpec {
                column: 0,
                ordering,
                direction: OrderDirection::Ascending,
            },
            &registry,
        )
        .unwrap();
    let snapshot = view
        .snapshot_materialized_pinned(&runtime, test_materialization_id(), &registry)
        .unwrap();
    let page = snapshot.page(None, 8).unwrap();
    assert_eq!(
        page.rows,
        vec![
            vec![Value::I64(1)],
            vec![Value::I64(2)],
            vec![Value::I64(2)],
            vec![Value::I64(3)],
        ]
    );
    assert_eq!(snapshot.revision, runtime.revision_id());
    assert!(page.next_cursor.is_none());
    assert_eq!(
        view.snapshot_materialized_pinned(&runtime, MaterializationId::new(9_995_999), &registry,),
        Err(OrderedViewError::UnknownMaterialization(
            MaterializationId::new(9_995_999,)
        ))
    );

    let projected = prepare_with_catalog(
        RelExpr::Project {
            input: Box::new(query),
            columns: vec![0],
        },
        &context,
        &registry,
        &catalog,
    )
    .unwrap();
    let projected_view = projected
        .ordered_view(
            OrderedViewSpec {
                column: 0,
                ordering,
                direction: OrderDirection::Ascending,
            },
            &registry,
        )
        .unwrap();
    assert_eq!(
        projected_view
            .snapshot_materialized_pinned(&runtime, test_materialization_id(), &registry,),
        Err(OrderedViewError::MaterializationQueryMismatch)
    );
}

#[test]
fn ordered_view_advances_from_certified_materialization_output_delta() {
    let (context, registry, relation, binding, query, ordering, runtime) =
        ordered_materialization_fixture();
    let mut catalog = PhysicalCatalog::default();
    catalog.bind_relation(relation, binding);
    let prepared = prepare_with_catalog(query, &context, &registry, &catalog).unwrap();
    let view = prepared
        .ordered_view(
            OrderedViewSpec {
                column: 0,
                ordering,
                direction: OrderDirection::Ascending,
            },
            &registry,
        )
        .unwrap();
    let snapshot = view
        .snapshot_materialized_pinned(&runtime, test_materialization_id(), &registry)
        .unwrap();
    let old_page = snapshot.page(None, 2).unwrap();
    let old_cursor = old_page.next_cursor.unwrap();

    let delta = scan_delta(relation, &[0, 4], &[2], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    let transition = prepare_runtime_revision(&runtime, 9_995_103, &mutations, &registry).unwrap();
    let output_delta = transition
        .output_deltas().materialize_one(test_materialization_id())
        .unwrap();
    assert_eq!(output_delta.inserted.len(), 2);
    assert_eq!(output_delta.removed.len(), 1);

    let advanced = transition
        .advance_ordered_view(&snapshot, test_materialization_id(), &registry)
        .unwrap();
    assert_eq!(advanced.revision, RevisionId::new(9_995_103));
    assert_eq!(
        advanced.page(None, 16).unwrap().rows,
        vec![
            vec![Value::I64(0)],
            vec![Value::I64(1)],
            vec![Value::I64(2)],
            vec![Value::I64(3)],
            vec![Value::I64(4)],
        ]
    );
    assert_eq!(
        advanced.page(Some(&old_cursor), 2),
        Err(OrderedViewError::CursorBindingMismatch)
    );

    let mut stale = snapshot.clone();
    stale.revision = RevisionId::new(9_995_999);
    assert_eq!(
        transition.advance_ordered_view(&stale, test_materialization_id(), &registry),
        Err(OrderedViewError::SnapshotBindingMismatch)
    );
}

#[test]
fn cont1124_ordered_view_consumes_weighted_publication() {
    use kernel_query::{ExactDelta, ExactDeltaSink};
    use kernel_exact::{ExactInteger, ExactNatural};
    let (context, registry, relation, binding, query, ordering, runtime) = ordered_materialization_fixture();
    let result_type = query.typecheck(&context, &registry).unwrap();
    let mut catalog = PhysicalCatalog::default();
    catalog.bind_relation(relation, binding);
    let prepared = prepare_with_catalog(query, &context, &registry, &catalog).unwrap();
    let view = prepared.ordered_view(OrderedViewSpec { column: 0, ordering, direction: OrderDirection::Ascending }, &registry).unwrap();
    let id = test_materialization_id();
    let snapshot = view.snapshot_materialized_pinned(&runtime, id, &registry).unwrap();
    let target = RevisionId::new(9_995_103);
    let row = |n| vec![Value::I64(n)];
    let mut exact = ExactDelta::default();
    exact.push_exact(ExactInteger::from_i64(8192), row(0));
    exact.push_exact(ExactInteger::from_i64(-2), row(2));
    exact.push_exact(ExactInteger::from_i64(3), row(4));
    let mut map = MaterializationOutputDeltaMap::default();
    map.test_insert_exact1124(id, exact, result_type.clone()).unwrap();
    assert!(map.is_factorized(id));
    let mut support = Vec::new();
    assert!(map.visit_weighted_rows(id, true, |n, r| support.push((n, r.clone()))));
    assert_eq!(support, vec![(2, row(2))]);
    support.clear();
    assert!(map.visit_weighted_rows(id, false, |n, r| support.push((n, r.clone()))));
    assert_eq!(support, vec![(8192, row(0)), (3, row(4))]);
    let advanced = snapshot.advance_with_publication(target, &map, id, &registry).unwrap();
    assert_eq!(advanced.page(None, 4).unwrap().rows, vec![row(0); 4]);
    assert_eq!(snapshot.page(None, 8).unwrap().rows, vec![row(1), row(2), row(2), row(3)]);
    let expanded = map.materialize_one(id).unwrap();
    assert_eq!(expanded.removed, vec![row(2); 2]);
    assert_eq!(expanded.inserted, [vec![row(0); 8192], vec![row(4); 3]].concat());
    let mut inserted = Vec::new(); let mut removed = Vec::new();
    assert!(map.visit_rows(id, |r| inserted.push(r.clone()), |r| removed.push(r.clone())));
    assert_eq!(inserted, expanded.inserted); assert_eq!(removed, expanded.removed);
    let visits = std::cell::RefCell::new(Vec::new());
    assert!(map.visit_rows(id, |_| visits.borrow_mut().push(false), |_| visits.borrow_mut().push(true)));
    assert_eq!(visits.into_inner(), [vec![false;8195],vec![true;2]].concat());
    let mut split = ExactDelta::default();
    split.push_exact(ExactInteger::from_i64(4096), row(0));
    split.push_exact(ExactInteger::from_i64(-1), row(2));
    split.push_exact(ExactInteger::from_i64(4096), row(0));
    split.push_exact(ExactInteger::from_i64(-1), row(2));
    split.push_exact(ExactInteger::from_i64(3), row(4));
    let mut other = MaterializationOutputDeltaMap::default();
    other.test_insert_exact1124(id, split, result_type.clone()).unwrap();
    assert_eq!(map, other);
    let mut underflow = ExactDelta::default();
    underflow.push_exact(ExactInteger::from_i64(-3), row(2));
    other.test_insert_exact1124(id, underflow, result_type.clone()).unwrap();
    assert_eq!(snapshot.advance_with_publication(target, &other, id, &registry), Err(OrderedViewError::SnapshotMultiplicityUnderflow));
    let mut huge = ExactDelta::default();
    huge.push_exact(ExactInteger::from_parts(false, ExactNatural::from_shifted_u64(1, 80)), row(0));
    assert_eq!(other.test_insert_exact1124(id, huge, result_type.clone()), Err(RelQueryError::DerivedIdentityExhausted));
    let mut huge_total = ExactDelta::default();
    let limit = (isize::MAX as usize / std::mem::size_of::<kernel_query::Row>()) as u64;
    huge_total.push_exact(ExactInteger::from_parts(false, ExactNatural::from_u64(limit)), row(0));
    huge_total.push_exact(ExactInteger::from_i64(1), row(1));
    assert_eq!(other.test_insert_exact1124(id, huge_total, result_type), Err(RelQueryError::DerivedIdentityExhausted));
}

#[test]
fn typed_i64_columnar_rejects_non_i64_schema() {
    let relation = sid(200);
    let equivalence = sid(201);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::TextExact);
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
    environment.pin_module(equivalence, digest);
    let mut schema = Schema::new(SchemaRevisionId::new(1));
    schema
        .define_relation(RelationDef {
            id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::Text)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![equivalence],
            },
        })
        .unwrap();
    let context = SemanticContext {
        schema,
        environment,
    };
    let binding = LayoutBinding {
        id: LayoutId(907),
        family: LayoutFamily::Columnar,
    };
    let mut catalog = PhysicalCatalog::default();
    catalog.bind_relation(relation, binding);
    let prepared =
        prepare_with_catalog(RelExpr::Scan(relation), &context, &registry, &catalog).unwrap();
    let mut store = PhysicalStore::default();
    store
        .install(
            relation,
            binding,
            NativeRelation::i64_columnar(vec![vec![1, 2, 3]]).unwrap(),
        )
        .unwrap();
    assert_eq!(
        prepared.execute_native_pinned(&store, &registry),
        Err(PhysicalExecutionError::PhysicalTypeMismatch)
    );
}

#[test]
fn baseline_lowering_is_exact_round_trip_for_every_operator_shape() {
    let expr = RelExpr::PromoteToBag(Box::new(RelExpr::TopKWithTies {
        input: Box::new(RelExpr::Group {
            input: Box::new(RelExpr::Distinct {
                input: Box::new(RelExpr::Project {
                    input: Box::new(RelExpr::FilterEqConst {
                        input: Box::new(RelExpr::JoinEq {
                            left: Box::new(RelExpr::Scan(sid(1))),
                            right: Box::new(RelExpr::Scan(sid(2))),
                            left_column: 0,
                            right_column: 1,
                            equivalence: sid(10),
                        }),
                        column: 0,
                        value: Value::I64(7),
                        equivalence: sid(10),
                    }),
                    columns: vec![0, 2],
                }),
                column_equivalences: vec![sid(10), sid(11)],
            }),
            group_columns: vec![0],
            group_equivalences: vec![sid(10)],
            aggregate: AggregateSpec::Count {
                result_equivalence: sid(12),
            },
        }),
        column: 1,
        ordering: sid(20),
        direction: OrderDirection::Descending,
        k: 5,
    }));

    let plan = Plan::lower_baseline(&expr);
    assert_eq!(plan.to_logical_expr(), expr);
    assert_eq!(
        plan.shape(),
        PlanShape {
            nodes: 9,
            scans: 2,
            filters: 1,
            projects: 1,
            joins: 1,
            differences: 0,
            unions: 0,
            anti_joins: 0,
            distincts: 1,
            groups: 1,
            top_k: 1,
            bag_promotions: 1,
        }
    );
    assert_eq!(plan.shape().stateful_operator_upper_bound(), 4);
    assert_eq!(plan.shape().nodes, logical_node_count(&expr));
}

#[test]
fn plan_shape_counts_difference_and_anti_join_as_stateful_producers() {
    let expr = RelExpr::Difference {
        left: Box::new(RelExpr::AntiJoin {
            left: Box::new(RelExpr::Scan(sid(1))),
            right: Box::new(RelExpr::Scan(sid(2))),
            left_column: 0,
            right_column: 0,
            equivalence: sid(10),
        }),
        right: Box::new(RelExpr::Scan(sid(3))),
    };
    let shape = Plan::lower_baseline(&expr).shape();
    assert_eq!(shape.differences, 1);
    assert_eq!(shape.anti_joins, 1);
    assert_eq!(shape.stateful_operator_upper_bound(), 2);
    assert_eq!(shape.nodes, logical_node_count(&expr));
}

#[test]
fn baseline_choices_are_explicit_and_contain_no_opaque_operator_variant() {
    let join = Plan::lower_baseline(&RelExpr::JoinEq {
        left: Box::new(RelExpr::Scan(sid(1))),
        right: Box::new(RelExpr::Scan(sid(2))),
        left_column: 0,
        right_column: 0,
        equivalence: sid(3),
    });
    assert!(matches!(join, Plan::JoinEq { .. }));

    let top_k = Plan::lower_baseline(&RelExpr::TopKWithTies {
        input: Box::new(RelExpr::Scan(sid(1))),
        column: 0,
        ordering: sid(4),
        direction: OrderDirection::Ascending,
        k: 3,
    });
    assert!(matches!(top_k, Plan::TopKWithTies { .. }));
}

#[test]
fn lowering_crosses_the_generic_checked_certificate_boundary() {
    let logical = RelExpr::Project {
        input: Box::new(RelExpr::Scan(sid(1))),
        columns: vec![0],
    };
    let checked = certify_baseline_lowering(logical.clone()).unwrap();
    assert_eq!(checked.spec().logical, logical);
    assert_eq!(checked.spec().physical.to_logical_expr(), logical);
    assert_eq!(
        checked.certificate(),
        &LoweringCertificate::ExactLogicalRoundTrip
    );
}

#[test]
fn lowering_checker_rejects_a_plan_that_changes_logical_meaning() {
    let logical = RelExpr::Project {
        input: Box::new(RelExpr::Scan(sid(1))),
        columns: vec![0],
    };
    let physical = Plan::Project {
        input: Box::new(Plan::Scan {
            relation: sid(1),
            layout: LayoutBinding::LOGICAL_MODEL_ROWS,
        }),
        columns: vec![1],
    };
    let spec = LoweringSpec { logical, physical };
    let result = kernel_proof::verify_certificate::<LoweringChecker>(
        &spec,
        LoweringCertificate::ExactLogicalRoundTrip,
    );
    assert!(matches!(result, Err(LoweringError::LogicalMeaningChanged)));
}

#[test]
fn prepared_plan_requires_logical_typecheck_before_lowering() {
    let (context, registry, relation) = planning_context();
    let invalid = RelExpr::Project {
        input: Box::new(RelExpr::Scan(relation)),
        columns: vec![1],
    };
    assert!(matches!(
        prepare_baseline(invalid, &context, &registry),
        Err(PlanPrepareError::Query(RelQueryError::ColumnOutOfBounds))
    ));

    let valid = RelExpr::Project {
        input: Box::new(RelExpr::Scan(relation)),
        columns: vec![0],
    };
    let prepared = prepare_baseline(valid.clone(), &context, &registry).unwrap();
    assert_eq!(prepared.logical(), &valid);
    assert_eq!(prepared.physical().to_logical_expr(), valid);
    assert_eq!(prepared.semantic_context(), &context);
}

#[test]
fn lowering_preserves_native_relation_layout_without_forced_conversion_node() {
    let relation = sid(77);
    let layout = LayoutBinding {
        id: LayoutId(9001),
        family: LayoutFamily::Columnar,
    };
    let mut catalog = PhysicalCatalog::default();
    catalog.bind_relation(relation, layout);
    let logical = RelExpr::Project {
        input: Box::new(RelExpr::Scan(relation)),
        columns: vec![0],
    };
    let checked = certify_lowering_with_catalog(logical.clone(), &catalog).unwrap();
    let Plan::Project { input, .. } = &checked.spec().physical else {
        unreachable!();
    };
    assert!(matches!(
        input.as_ref(),
        Plan::Scan {
            relation: actual,
            layout: actual_layout,
        } if *actual == relation && *actual_layout == layout
    ));
    assert_eq!(checked.spec().physical.to_logical_expr(), logical);
    assert_eq!(checked.spec().physical.shape().nodes, 2);
}

#[test]
fn prepared_plan_preserves_catalog_layout_after_typecheck() {
    let (context, registry, relation) = planning_context();
    let layout = LayoutBinding {
        id: LayoutId(42),
        family: LayoutFamily::KeyValue,
    };
    let mut catalog = PhysicalCatalog::default();
    catalog.bind_relation(relation, layout);
    let prepared =
        prepare_with_catalog(RelExpr::Scan(relation), &context, &registry, &catalog).unwrap();
    assert!(matches!(
        prepared.physical(),
        Plan::Scan {
            relation: actual,
            layout: actual_layout,
        } if *actual == relation && *actual_layout == layout
    ));
    assert_eq!(prepared.result_type().columns.len(), 1);
    assert_eq!(prepared.semantic_context(), &context);
}

#[test]
fn prepared_plan_reference_execution_rejects_semantic_context_drift() {
    let (context, registry, relation) = planning_context();
    let prepared = prepare_baseline(RelExpr::Scan(relation), &context, &registry).unwrap();
    let mut drifted = context.clone();
    drifted.environment = SemanticEnvironment::new(SemanticEnvId::new(999));
    assert_eq!(
        prepared.reference_execute(&kernel_model::FiniteModel::default(), &drifted, &registry),
        Err(RelQueryError::SemanticRevisionMismatch)
    );
}

#[test]
fn generational_slots_reuse_metadata_without_reviving_stale_handles() {
    let mut relation = InstalledRelation::new(
        NativeRelation::typed_columnar(vec![NativeColumn::I64(vec![10, 20, 30].into())]).unwrap(),
    );
    let stale = relation.row_id_at(0).unwrap();
    assert_eq!(relation.remove_row(0).unwrap(), stale);
    assert_eq!(relation.position(stale), None);
    assert_eq!(relation.slots.len(), 3);
    assert_eq!(relation.free_slots.len(), 1);

    let replacement = relation.push_row(&vec![Value::I64(40)]).unwrap();
    assert_eq!(replacement.slot, stale.slot);
    assert_eq!(replacement.generation, stale.generation + 1);
    assert_eq!(relation.position(stale), None);
    assert_eq!(relation.position(replacement), Some(2));
    assert_eq!(relation.slots.len(), 3);
    assert!(relation.free_slots.is_empty());

    let values = relation
        .scan_positions()
        .map(|position| materialize_native_row(&relation.data, position).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(
        values,
        vec![
            vec![Value::I64(20)],
            vec![Value::I64(30)],
            vec![Value::I64(40)],
        ]
    );
}

#[test]
fn generation_exhaustion_is_rejected_before_any_relation_mutation() {
    let (context, registry, relation) = planning_context();
    let binding = LayoutBinding {
        id: LayoutId(943),
        family: LayoutFamily::Columnar,
    };
    let mut store = PhysicalStore::default();
    store
        .install(
            relation,
            binding,
            NativeRelation::typed_columnar(vec![NativeColumn::I64(vec![1, 2].into())]).unwrap(),
        )
        .unwrap();
    {
        let installed = store.relation_entry_mut((relation, binding.id)).unwrap();
        let installed = Arc::make_mut(installed);
        installed.row_ids[0].generation = u64::MAX;
        installed.slots[0].generation = u64::MAX;
        installed.logical_head = Some(installed.row_ids[0]);
        installed.slots[1].previous = Some(installed.row_ids[0]);
        installed.slots[0].next = Some(installed.row_ids[1]);
    }
    let before = store.clone();
    let result_type = RelExpr::Scan(relation)
        .typecheck(&context, &registry)
        .unwrap();
    let delta = RelationDelta {
        inserted: Vec::new(),
        removed: vec![vec![Value::I64(1)]],
        result_type,
    };
    assert_eq!(
        store.apply_relation_delta(relation, binding, &delta, &context, &registry),
        Err(PhysicalExecutionError::HandleGenerationExhausted)
    );
    assert_eq!(store, before);
}

#[test]
fn high_churn_slot_metadata_is_bounded_by_peak_live_rows() {
    let mut relation = InstalledRelation::new(
        NativeRelation::typed_columnar(vec![NativeColumn::I64(vec![0].into())]).unwrap(),
    );
    let first = relation.row_id_at(0).unwrap();
    for value in 1_i64..=10_000 {
        let current = relation.row_id_at(0).unwrap();
        relation.remove_row(0).unwrap();
        relation.push_row(&vec![Value::I64(value)]).unwrap();
        assert_eq!(relation.slots.len(), 1);
        assert!(relation.free_slots.is_empty());
        assert_eq!(relation.scan_positions().collect::<Vec<_>>(), vec![0]);
        assert_eq!(relation.position(current), None);
    }
    let current = relation.row_id_at(0).unwrap();
    assert_eq!(current.slot, first.slot);
    assert_eq!(current.generation, 10_000);
    assert_eq!(relation.position(first), None);
    assert_eq!(relation.position(current), Some(0));
}

#[test]
fn durable_commit_linearizes_before_runtime_publication_and_recovers_from_logical_wal() {
    let (context, registry, relation, binding, runtime) = scan_runtime_bundle(300, 980, &[1, 2]);
    let base_revision = runtime.revision().clone();
    let specs = [RuntimeMaterializationSpec {
        id: test_materialization_id(),
        query: RelExpr::Scan(relation),
    }];
    let delta = scan_delta(relation, &[3], &[1], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    let target = target_revision_for(&runtime, 301, &mutations, &registry);
    let cell = RuntimeRevisionCell::new(runtime);
    let mut wal = kernel_durability::SimulatedRevisionWal::new();

    let receipt = cell
        .commit_revision_durable(
            ClientTransactionId::new(1001),
            &RevisionTransitionRequest {
                target_revision: &target,
                mutations: &mutations,
                registry: &registry,
            },
            &mut wal,
        )
        .unwrap();

    assert_eq!(receipt.durable.target_revision(), RevisionId::new(301));
    let live = cell.snapshot().unwrap();
    assert_eq!(live.revision_id(), RevisionId::new(301));
    assert_eq!(
        runtime_physical_i64_values(live.root(), relation, binding),
        vec![2, 3]
    );

    let scan = kernel_durability::scan_wal(wal.crash_image(), base_revision.id()).unwrap();
    assert_eq!(scan.durable_revision(), RevisionId::new(301));
    let recovered = recover_runtime_bundle(&base_revision, &scan, &specs, &[], &registry).unwrap();
    assert_eq!(recovered.revision(), live.revision());
    assert_eq!(
        runtime_physical_i64_values(&recovered, relation, LayoutBinding::RECOVERY_ROW_STORE,),
        vec![2, 3]
    );
    assert_eq!(
        runtime_maintained_i64_values(&recovered, &context, &registry),
        vec![2, 3]
    );
}

#[test]
fn durable_recovery_replays_multiple_nonconsecutive_revision_ids_idempotently() {
    let (context, registry, relation, _, runtime) = scan_runtime_bundle(310, 981, &[1, 2]);
    let base_revision = runtime.revision().clone();
    let cell = RuntimeRevisionCell::new(runtime);
    let mut wal = kernel_durability::SimulatedRevisionWal::new();

    let delta_a = scan_delta(relation, &[3], &[1], &context, &registry);
    let mutations_a = [RevisionRelationMutation {
        relation,
        delta: &delta_a,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    let snapshot = cell.snapshot().unwrap();
    let target_a = target_revision_for(snapshot.root(), 400, &mutations_a, &registry);
    drop(snapshot);
    cell.commit_revision_durable(
        ClientTransactionId::new(1002),
        &RevisionTransitionRequest {
            target_revision: &target_a,
            mutations: &mutations_a,
            registry: &registry,
        },
        &mut wal,
    )
    .unwrap();

    let delta_b = scan_delta(relation, &[4], &[2], &context, &registry);
    let mutations_b = [RevisionRelationMutation {
        relation,
        delta: &delta_b,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    let snapshot = cell.snapshot().unwrap();
    let target_b = target_revision_for(snapshot.root(), 900, &mutations_b, &registry);
    drop(snapshot);
    cell.commit_revision_durable(
        ClientTransactionId::new(1003),
        &RevisionTransitionRequest {
            target_revision: &target_b,
            mutations: &mutations_b,
            registry: &registry,
        },
        &mut wal,
    )
    .unwrap();

    let scan = kernel_durability::scan_wal(wal.crash_image(), base_revision.id()).unwrap();
    let first = replay_durable_revisions(&base_revision, &scan, &registry).unwrap();
    let second = replay_durable_revisions(&base_revision, &scan, &registry).unwrap();
    assert_eq!(first, second);
    assert_eq!(first.id(), RevisionId::new(900));
    assert_eq!(first, *cell.snapshot().unwrap().revision());
}

struct FailCommitDurability {
    inner: kernel_durability::SimulatedRevisionWal,
}

impl kernel_durability::RevisionDurability for FailCommitDurability {
    fn durably_prepare(
        &mut self,
        descriptor: &kernel_durability::DurableRevisionDescriptor,
    ) -> Result<kernel_durability::DurablePrepareToken, kernel_durability::DurabilityError> {
        self.inner.durably_prepare(descriptor)
    }

    fn durably_commit(
        &mut self,
        _prepared: kernel_durability::DurablePrepareToken,
    ) -> Result<kernel_durability::DurableCommitReceipt, kernel_durability::DurabilityError> {
        Err(kernel_durability::DurabilityError::Poisoned)
    }
}

#[test]
fn commit_durability_failure_after_seal_fail_stops_runtime_until_recovery() {
    let (context, registry, relation, _, runtime) = scan_runtime_bundle(320, 982, &[1, 2]);
    let delta = scan_delta(relation, &[3], &[1], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    let target = target_revision_for(&runtime, 321, &mutations, &registry);
    let cell = RuntimeRevisionCell::new(runtime);
    let mut durability = FailCommitDurability {
        inner: kernel_durability::SimulatedRevisionWal::new(),
    };

    assert!(matches!(
        cell.commit_revision_durable(
            ClientTransactionId::new(1004),
            &RevisionTransitionRequest {
                target_revision: &target,
                mutations: &mutations,
                registry: &registry,
            },
            &mut durability,
        ),
        Err(DurableRuntimeCommitError::CommitDurabilityUncertain(
            kernel_durability::DurabilityError::Poisoned
        ))
    ));
    assert_eq!(
        cell.snapshot(),
        Err(PhysicalExecutionError::RuntimeRecoveryRequired)
    );
    let scan =
        kernel_durability::scan_wal(durability.inner.crash_image(), RevisionId::new(320)).unwrap();
    assert_eq!(scan.durable_revision(), RevisionId::new(320));
}

struct ConflictingAckWal400 {
    inner: kernel_durability::SimulatedRevisionWal,
    foreign_ack: Option<kernel_durability::DurableCommitReceipt>,
}

impl kernel_durability::RevisionDurability for ConflictingAckWal400 {
    fn durably_prepare(
        &mut self,
        descriptor: &kernel_durability::DurableRevisionDescriptor,
    ) -> Result<kernel_durability::DurablePrepareToken, kernel_durability::DurabilityError> {
        let prepared = self.inner.durably_prepare(descriptor)?;
        let mut separate = kernel_durability::SimulatedRevisionWal::new();
        let first = separate.durably_prepare(descriptor)?;
        separate.durably_commit(first)?;
        let second = separate.durably_prepare(descriptor)?;
        self.foreign_ack = Some(separate.durably_commit(second)?);
        Ok(prepared)
    }

    fn durably_commit(
        &mut self,
        prepared: kernel_durability::DurablePrepareToken,
    ) -> Result<kernel_durability::DurableCommitReceipt, kernel_durability::DurabilityError> {
        self.inner.durably_commit(prepared)?;
        Ok(self
            .foreign_ack
            .take()
            .expect("foreign acknowledgement must exist"))
    }
}

#[test]
fn cont400_full_wal_foreign_commit_receipt_fail_stops_before_publication() {
    let (context, registry, relation, _, runtime) = scan_runtime_bundle(400_100, 400_900, &[1, 2]);
    let delta = scan_delta(relation, &[3], &[1], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    let target = target_revision_for(&runtime, 400_101, &mutations, &registry);
    let cell = RuntimeRevisionCell::new(runtime);
    let mut wal = ConflictingAckWal400 {
        inner: kernel_durability::SimulatedRevisionWal::new(),
        foreign_ack: None,
    };
    let outcome = cell.commit_revision_durable(
        ClientTransactionId::new(400_111),
        &RevisionTransitionRequest {
            target_revision: &target,
            mutations: &mutations,
            registry: &registry,
        },
        &mut wal,
    );
    assert!(matches!(
        outcome,
        Err(DurableRuntimeCommitError::CommitDurabilityUncertain(
            kernel_durability::DurabilityError::Protocol { .. }
        ))
    ));
    assert_eq!(
        cell.snapshot(),
        Err(PhysicalExecutionError::RuntimeRecoveryRequired)
    );
    let scan =
        kernel_durability::scan_wal(wal.inner.crash_image(), RevisionId::new(400_100)).unwrap();
    assert_eq!(scan.durable_revision(), RevisionId::new(400_101));
}

#[test]
fn cont400_rowless_wal_foreign_commit_receipt_fail_stops_before_publication() {
    let (context, registry, relation, _, root) = scan_runtime_bundle(400_200, 400_901, &[2, 2, 3]);
    let cell = RuntimeRevisionCell::try_from_full_root(root, &registry).unwrap();
    let delta = scan_delta(relation, &[7], &[2], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    let mut wal = ConflictingAckWal400 {
        inner: kernel_durability::SimulatedRevisionWal::new(),
        foreign_ack: None,
    };
    let outcome = cell.commit_relation_data_rowless370(
        ClientTransactionId::new(400_211),
        &mutations,
        RevisionId::new(400_201),
        &registry,
        &mut wal,
        None,
    );
    assert!(matches!(
        outcome,
        Err(DurableRuntimeCommitError::CommitDurabilityUncertain(
            kernel_durability::DurabilityError::Protocol { .. }
        ))
    ));
    assert!(matches!(
        cell.snapshot(),
        Err(PhysicalExecutionError::RuntimeRecoveryRequired)
    ));
    let scan =
        kernel_durability::scan_wal(wal.inner.crash_image(), RevisionId::new(400_200)).unwrap();
    assert_eq!(scan.durable_revision(), RevisionId::new(400_201));
}

struct ForgedCausalIntentWal420 {
    inner: kernel_durability::SimulatedRevisionWal,
    forged: Option<std::sync::Arc<kernel_durability::DurableRevisionEffectRecord>>,
}

impl kernel_durability::RevisionDurability for ForgedCausalIntentWal420 {
    fn durably_prepare(
        &mut self,
        descriptor: &kernel_durability::DurableRevisionDescriptor,
    ) -> Result<kernel_durability::DurablePrepareToken, kernel_durability::DurabilityError> {
        let token = self.inner.durably_prepare(descriptor)?;
        let intent = descriptor.intent.clone().with_client_guard_digest(Some(
            kernel_durability::ClientIntentGuardDigest([0x42; 32]),
        ));
        let forged = kernel_durability::DurableRevisionEffectRecord {
            atomic_group1213: None,
            id: token.revision_effect_id(),
            prerequisites: std::collections::BTreeSet::new(),
            transaction_epoch: descriptor.idempotency_epoch,
            transaction_id: token.transaction_id(),
            intent,
            change: descriptor.change.clone(),
            source_revision: descriptor.source_revision,
            target_revision: descriptor.target_revision,
        };
        assert!(forged.validate_identity().is_ok());
        self.forged = Some(std::sync::Arc::new(forged));
        Ok(token)
    }

    fn prepared_causal_receipt(
        &mut self,
        _prepared: kernel_durability::DurablePrepareToken,
    ) -> Result<
        Option<std::sync::Arc<kernel_durability::DurableRevisionEffectRecord>>,
        kernel_durability::DurabilityError,
    > {
        Ok(self.forged.clone())
    }

    fn durably_commit(
        &mut self,
        prepared: kernel_durability::DurablePrepareToken,
    ) -> Result<kernel_durability::DurableCommitReceipt, kernel_durability::DurabilityError> {
        self.inner.durably_commit(prepared)
    }
}

#[test]
fn cont420_full_runtime_rejects_same_epoch_forged_causal_intent_before_commit() {
    let (context, registry, relation, _, root) = scan_runtime_bundle(420_000, 420_100, &[1, 2]);
    let delta = scan_delta(relation, &[3], &[1], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    let target = target_revision_for(&root, 420_001, &mutations, &registry);
    let cell = RuntimeRevisionCell::new(root);
    let mut wal = ForgedCausalIntentWal420 {
        inner: kernel_durability::SimulatedRevisionWal::new(),
        forged: None,
    };
    assert!(matches!(
        cell.commit_revision_durable(
            ClientTransactionId::new(420_010),
            &RevisionTransitionRequest {
                target_revision: &target,
                mutations: &mutations,
                registry: &registry,
            },
            &mut wal,
        ),
        Err(DurableRuntimeCommitError::PrepareDurability(
            kernel_durability::DurabilityError::Protocol { .. }
        ))
    ));
    assert_eq!(cell.snapshot().unwrap().revision_id(), RevisionId::new(420_000));
    let scan = kernel_durability::scan_wal(wal.inner.crash_image(), RevisionId::new(420_000)).unwrap();
    assert_eq!(scan.durable_revision(), RevisionId::new(420_000));
    assert!(scan.committed().is_empty());
}

struct ForgedRewriteReceiptWal421 {
    inner: kernel_durability::SimulatedRevisionWal,
    forge_change: bool,
    forged: Option<std::sync::Arc<kernel_durability::DurableRevisionEffectRecord>>,
}

impl kernel_durability::RevisionDurability for ForgedRewriteReceiptWal421 {
    fn durably_prepare(
        &mut self,
        descriptor: &kernel_durability::DurableRevisionDescriptor,
    ) -> Result<kernel_durability::DurablePrepareToken, kernel_durability::DurabilityError> {
        let token = self.inner.durably_prepare(descriptor)?;
        let mut intent = descriptor.intent.clone();
        match &mut intent {
            DurableTransactionIntent::RelationRewrite { rewrite_intents, .. }
            | DurableTransactionIntent::RelationResolution { rewrite_intents, .. } => {
                rewrite_intents[0].rewrite_spec = SemanticId::new(421_999);
            }
            _ => panic!("expected source-issued rewrite or resolution descriptor"),
        }
        let mut change = descriptor.change.canonical_causal_projection();
        if self.forge_change {
            let kernel_durability::DurableRevisionChange::RelationData {
                relation_mutations,
                carrier_effect,
                ..
            } = &mut change else {
                panic!("rewrite realization must be relation data");
            };
            if carrier_effect.is_some() {
                *carrier_effect = None;
            } else {
                relation_mutations.clear();
            }
            intent = descriptor.intent.clone();
        }
        let forged = kernel_durability::DurableRevisionEffectRecord {
            atomic_group1213: None,
            id: token.revision_effect_id(),
            prerequisites: std::collections::BTreeSet::new(),
            transaction_epoch: descriptor.idempotency_epoch,
            transaction_id: token.transaction_id(),
            intent,
            change,
            source_revision: descriptor.source_revision,
            target_revision: descriptor.target_revision,
        };
        assert!(forged.validate_identity().is_ok());
        self.forged = Some(std::sync::Arc::new(forged));
        Ok(token)
    }

    fn prepared_causal_receipt(
        &mut self,
        _prepared: kernel_durability::DurablePrepareToken,
    ) -> Result<
        Option<std::sync::Arc<kernel_durability::DurableRevisionEffectRecord>>,
        kernel_durability::DurabilityError,
    > {
        Ok(self.forged.clone())
    }

    fn durably_commit(
        &mut self,
        prepared: kernel_durability::DurablePrepareToken,
    ) -> Result<kernel_durability::DurableCommitReceipt, kernel_durability::DurabilityError> {
        self.inner.durably_commit(prepared)
    }
}

#[test]
fn cont421_rewrite_and_resolution_reject_forged_canonical_receipts_before_commit() {
    for (resolution, forge_change) in [(false, false), (false, true), (true, false), (true, true)] {
        let source = if resolution { 421_100 } else { 421_000 };
        let (context, registry, relation, _, root) =
            scan_runtime_bundle(source, source + 100, &[1, 2]);
        let delta = scan_delta(relation, &[3], &[1], &context, &registry);
        let mutations = [RevisionRelationMutation {
            relation,
            delta: &delta,
            object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }];
        let target = target_revision_for(&root, source + 1, &mutations, &registry);
        let old = RelExpr::Scan(relation)
            .evaluate(&root.revision().state().model, &context, &registry)
            .unwrap();
        let spec = kernel_change::RewriteSpec {
            id: RewriteSpecId(SemanticId::new(421_501)),
            law_set: RewriteLawSetId(SemanticId::new(421_502)),
            footprint: kernel_change::RewriteFootprint::opaque_relation(relation),
        };
        let rewrite = delta
            .prepare_relation_rewrite(
                relation,
                &old,
                &context,
                &registry,
                &spec,
                Vec::<Value>::new(),
            )
            .unwrap();
        let rewrites = [RevisionRelationRewrite {
            relation,
            rewrite: &rewrite,
        }];
        let cell = RuntimeRevisionCell::new(root);
        let prepared = cell.prepare_rewrites(&RevisionRewriteTransitionRequest {
            target_revision: &target,
            rewrites: &rewrites,
            registry: &registry,
        }).unwrap();
        let mut wal = ForgedRewriteReceiptWal421 {
            inner: kernel_durability::SimulatedRevisionWal::new(),
            forge_change,
            forged: None,
        };
        let outcome = if resolution {
            cell.commit_multi_parent_resolution_prepared_durable(
                ClientTransactionId::new(421_602),
                prepared,
                vec![RevisionId::new(source - 1), RevisionId::new(source)],
                &registry,
                &mut wal,
            )
        } else {
            cell.commit_prepared_durable(
                ClientTransactionId::new(421_601),
                prepared,
                &registry,
                &mut wal,
            )
        };
        assert!(matches!(
            outcome,
            Err(DurableRuntimeCommitError::PrepareDurability(
                kernel_durability::DurabilityError::Protocol { .. }
            ))
        ));
        assert_eq!(cell.snapshot().unwrap().revision_id(), RevisionId::new(source));
        let scan = kernel_durability::scan_wal(wal.inner.crash_image(), RevisionId::new(source)).unwrap();
        assert_eq!(scan.durable_revision(), RevisionId::new(source));
        assert!(scan.committed().is_empty());
    }
}

struct ForeignCausalReceiptWal400 {
    inner: kernel_durability::SimulatedRevisionWal,
    forged: Option<std::sync::Arc<kernel_durability::DurableRevisionEffectRecord>>,
}

impl kernel_durability::RevisionDurability for ForeignCausalReceiptWal400 {
    fn durably_prepare(
        &mut self,
        descriptor: &kernel_durability::DurableRevisionDescriptor,
    ) -> Result<kernel_durability::DurablePrepareToken, kernel_durability::DurabilityError> {
        let token = self.inner.durably_prepare(descriptor)?;
        self.forged = Some(std::sync::Arc::new(
            kernel_durability::DurableRevisionEffectRecord {
                atomic_group1213: None,
                id: token.revision_effect_id(),
                prerequisites: std::collections::BTreeSet::new(),
                transaction_epoch: descriptor.idempotency_epoch,
                transaction_id: token.transaction_id(),
                intent: descriptor.intent.clone(),
                change: descriptor.change.clone(),
                source_revision: RevisionId::new(descriptor.source_revision.raw() + 7),
                target_revision: descriptor.target_revision,
            },
        ));
        Ok(token)
    }

    fn prepared_causal_receipt(
        &mut self,
        _prepared: kernel_durability::DurablePrepareToken,
    ) -> Result<
        Option<std::sync::Arc<kernel_durability::DurableRevisionEffectRecord>>,
        kernel_durability::DurabilityError,
    > {
        Ok(self.forged.clone())
    }

    fn durably_commit(
        &mut self,
        prepared: kernel_durability::DurablePrepareToken,
    ) -> Result<kernel_durability::DurableCommitReceipt, kernel_durability::DurabilityError> {
        self.inner.durably_commit(prepared)
    }
}

#[test]
fn cont400_rowless_foreign_causal_source_is_rejected_before_wal_commit() {
    let (context, registry, relation, _, root) = scan_runtime_bundle(400_300, 400_902, &[1, 2]);
    let cell = RuntimeRevisionCell::try_from_full_root(root, &registry).unwrap();
    let delta = scan_delta(relation, &[3], &[1], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    let mut wal = ForeignCausalReceiptWal400 {
        inner: kernel_durability::SimulatedRevisionWal::new(),
        forged: None,
    };
    assert!(matches!(
        cell.commit_relation_data_rowless370(
            ClientTransactionId::new(400_311),
            &mutations,
            RevisionId::new(400_301),
            &registry,
            &mut wal,
            None,
        ),
        Err(DurableRuntimeCommitError::Runtime(
            PhysicalExecutionError::InvalidRevisionTransition
        ))
    ));
    assert_eq!(
        cell.snapshot().unwrap().revision_id(),
        RevisionId::new(400_300)
    );
    let scan =
        kernel_durability::scan_wal(wal.inner.crash_image(), RevisionId::new(400_300)).unwrap();
    assert_eq!(scan.durable_revision(), RevisionId::new(400_300));
}

struct InvalidateAfterPrepare<'a> {
    inner: kernel_durability::SimulatedRevisionWal,
    live: &'a RuntimeRevisionCell,
    index: I64IndexBinding,
    registry: &'a SemanticRegistry,
}

impl kernel_durability::RevisionDurability for InvalidateAfterPrepare<'_> {
    fn durably_prepare(
        &mut self,
        descriptor: &kernel_durability::DurableRevisionDescriptor,
    ) -> Result<kernel_durability::DurablePrepareToken, kernel_durability::DurabilityError> {
        let prepared = self.inner.durably_prepare(descriptor)?;
        self.live
            .install_i64_index(self.index, self.registry)
            .expect("reconstructible index publication");
        Ok(prepared)
    }

    fn durably_commit(
        &mut self,
        prepared: kernel_durability::DurablePrepareToken,
    ) -> Result<kernel_durability::DurableCommitReceipt, kernel_durability::DurabilityError> {
        self.inner.durably_commit(prepared)
    }
}

#[test]
fn stale_after_durable_prepare_leaves_only_uncommitted_wal_prepare() {
    let (context, registry, relation, binding, runtime) = scan_runtime_bundle(330, 983, &[1, 2]);
    let delta = scan_delta(relation, &[3], &[1], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    let target = target_revision_for(&runtime, 331, &mutations, &registry);
    let cell = RuntimeRevisionCell::new(runtime);
    let mut durability = InvalidateAfterPrepare {
        inner: kernel_durability::SimulatedRevisionWal::new(),
        live: &cell,
        index: I64IndexBinding {
            relation,
            layout: binding,
            key_column: 0,
            equivalence: sid(101),
        },
        registry: &registry,
    };

    assert!(matches!(
        cell.commit_revision_durable(
            ClientTransactionId::new(1005),
            &RevisionTransitionRequest {
                target_revision: &target,
                mutations: &mutations,
                registry: &registry,
            },
            &mut durability,
        ),
        Err(DurableRuntimeCommitError::Runtime(
            PhysicalExecutionError::StalePreparedTransition
        ))
    ));
    assert_eq!(cell.snapshot().unwrap().revision_id(), RevisionId::new(330));
    let scan =
        kernel_durability::scan_wal(durability.inner.crash_image(), RevisionId::new(330)).unwrap();
    assert_eq!(scan.durable_revision(), RevisionId::new(330));
    assert!(scan.committed().is_empty());
}

#[test]
fn runtime_bootstrap_rejects_semantically_equal_bag_reordering() {
    let (context, registry, relation) = planning_context();
    let binding = LayoutBinding {
        id: LayoutId(4242),
        family: LayoutFamily::Columnar,
    };
    let mut model = kernel_model::FiniteModel::default();
    model
        .relations
        .insert(relation, vec![vec![Value::I64(1)], vec![Value::I64(2)]]);
    let revision = kernel_revision::Revision::build(
        RevisionId::new(500),
        &context,
        &registry,
        kernel_model::DatabaseState {
            model,
            ..kernel_model::DatabaseState::default()
        },
    )
    .unwrap();
    let mut store = PhysicalStore::default();
    store
        .install(
            relation,
            binding,
            NativeRelation::typed_columnar(vec![NativeColumn::I64(vec![2, 1].into())]).unwrap(),
        )
        .unwrap();

    assert_eq!(
        RuntimeRevisionBundle::build(
            revision,
            store,
            BTreeMap::from([(relation, binding)]),
            &[RuntimeMaterializationSpec {
                id: test_materialization_id(),
                query: RelExpr::Scan(relation),
            }],
            &registry,
        ),
        Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
            relation
        ))
    );
}

#[test]
fn resolved_leaf_delete_preserves_authoritative_scan_order() {
    let (context, registry, relation, _binding, runtime) =
        scan_runtime_bundle(600, 4600, &[1, 2, 3]);
    let delta = scan_delta(relation, &[], &[1], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    let cell = RuntimeRevisionCell::new(runtime);
    let prepared = prepare_runtime_cell_revision(&cell, 601, &mutations, &registry).unwrap();
    let _ = prepared.seal(&cell).unwrap().publish();
    let after = cell.snapshot().unwrap();

    let logical = after.revision().state().model.relations[&relation]
        .iter()
        .map(|row| match row.as_slice() {
            [Value::I64(value)] => *value,
            _ => unreachable!(),
        })
        .collect::<Vec<_>>();
    let maintained = after
        .materialization(test_materialization_id())
        .unwrap()
        .output_value(&context, &registry)
        .unwrap()
        .rows()
        .iter()
        .map(|row| match row.as_slice() {
            [Value::I64(value)] => *value,
            _ => unreachable!(),
        })
        .collect::<Vec<_>>();

    assert_eq!(logical, vec![2, 3]);
    assert_eq!(maintained, logical);
}

fn durable_test_dir(name: &str) -> std::path::PathBuf {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("cfmd-plan-{name}-{}-{id}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

fn coarse_observable_core_root_fixture() -> (
    SemanticContext,
    SemanticRegistry,
    SemanticId,
    LayoutBinding,
    SemanticIndexBinding,
    RuntimeRevisionBundle,
) {
    let relation = sid(5_372);
    let equivalence = sid(5_371);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(5_372));
    environment.pin_module(equivalence, digest);
    let mut schema = Schema::new(SchemaRevisionId::new(5_372));
    schema
        .define_relation(RelationDef {
            id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::Text)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![equivalence],
            },
        })
        .unwrap();
    let context = SemanticContext {
        schema,
        environment,
    };
    let rows = vec![
        vec![Value::Text("Alpha".into())],
        vec![Value::Text("ALPHA".into())],
        vec![Value::Text("Beta".into())],
    ];
    let mut model = kernel_model::FiniteModel::default();
    model.relations.insert(relation, rows.clone());
    let revision = kernel_revision::Revision::build(
        RevisionId::new(5_372),
        &context,
        &registry,
        kernel_model::DatabaseState {
            model,
            ..kernel_model::DatabaseState::default()
        },
    )
    .unwrap();
    let layout = LayoutBinding {
        id: LayoutId(9_372),
        family: LayoutFamily::RowStore,
    };
    let mut physical = PhysicalStore::default();
    physical
        .install(relation, layout, NativeRelation::row_store(rows))
        .unwrap();
    let binding = SemanticIndexBinding::single(relation, layout, 0, equivalence);
    physical
        .install_observable_atom_state(binding.clone(), &context, &registry)
        .unwrap();
    let root = RuntimeRevisionBundle::build(
        revision,
        physical,
        BTreeMap::from([(relation, layout)]),
        &[],
        &registry,
    )
    .unwrap();
    (context, registry, relation, layout, binding, root)
}

fn coarse_observable_core_fixture(
    dir: &std::path::Path,
) -> (
    SemanticContext,
    SemanticRegistry,
    SemanticId,
    LayoutBinding,
    SemanticIndexBinding,
    DurableRuntime,
) {
    let (context, registry, relation, layout, binding, root) =
        coarse_observable_core_root_fixture();
    let runtime = DurableRuntime::create(root, dir, &registry).unwrap();
    (context, registry, relation, layout, binding, runtime)
}

#[test]
fn durable_runtime_owner_restarts_from_checkpoint_plus_wal_tail() {
    let dir = durable_test_dir("restart-tail");
    let (context, registry, relation, layout, root) = scan_runtime_bundle(500, 1200, &[1, 2]);
    let runtime = DurableRuntime::create(root, &dir, &registry).unwrap();
    let delta = scan_delta(relation, &[3], &[1], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    let snapshot = runtime.snapshot().unwrap();
    let target = target_revision_for(snapshot.root(), 501, &mutations, &registry);
    drop(snapshot);
    runtime
        .commit_revision(
            ClientTransactionId::new(2001),
            &RevisionTransitionRequest {
                target_revision: &target,
                mutations: &mutations,
                registry: &registry,
            },
        )
        .unwrap();
    drop(runtime);

    let reopened = DurableRuntime::open(&dir).unwrap();
    let snapshot = reopened.snapshot().unwrap();
    assert_eq!(snapshot.revision_id(), RevisionId::new(501));
    assert_eq!(
        runtime_physical_i64_values(snapshot.root(), relation, layout),
        vec![2, 3]
    );
    assert_eq!(
        runtime_maintained_i64_values(snapshot.root(), &context, &registry),
        vec![2, 3]
    );
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn durable_runtime_checkpoint_rotates_base_then_replays_only_new_tail() {
    let dir = durable_test_dir("checkpoint-tail");
    let (context, registry, relation, layout, root) = scan_runtime_bundle(510, 1201, &[1, 2]);
    let runtime = DurableRuntime::create(root, &dir, &registry).unwrap();
    let rowless = runtime.into_rowless_authority().unwrap();

    let delta_a = scan_delta(relation, &[3], &[1], &context, &registry);
    let mutations_a = [RevisionRelationMutation {
        relation,
        delta: &delta_a,
        object_field_writes: &[],
        authorization: Default::default(),
    }];
    rowless.commit_relation_data(
        ClientTransactionId::new(2002), &mutations_a, RevisionId::new(511),
    ).unwrap();
    let checkpoint = rowless.checkpoint_rowless458().unwrap();
    assert_eq!(checkpoint.generation, 3);
    assert_eq!(checkpoint.base_revision, RevisionId::new(511));

    let delta_b = scan_delta(relation, &[4], &[2], &context, &registry);
    let mutations_b = [RevisionRelationMutation {
        relation,
        delta: &delta_b,
        object_field_writes: &[],
        authorization: Default::default(),
    }];
    rowless.commit_relation_data(
        ClientTransactionId::new(2003), &mutations_b, RevisionId::new(512),
    ).unwrap();
    let expected = rowless.snapshot().unwrap();
    let expected_handles = expected.physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order();
    let expected_rows = expected.physical_direct_root().relation(relation).unwrap()
        .ordered().unwrap();
    assert_eq!(expected_rows.iter().map(|(_, row)| row.clone()).collect::<Vec<_>>(),
        vec![vec![Value::I64(3)], vec![Value::I64(4)]]);
    drop(expected);
    drop(rowless);

    let reopened = DurableRuntime::open_rowless_authority(&dir).unwrap();
    let snapshot = reopened.snapshot().unwrap();
    assert_eq!(snapshot.revision_id(), RevisionId::new(512));
    assert_eq!(snapshot.physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order(), expected_handles);
    assert_eq!(snapshot.physical_direct_root().relation(relation).unwrap()
        .ordered().unwrap(), expected_rows);
    assert_eq!(snapshot.cont381_exact_effect_count(RevisionId::new(511)), 1);
    assert!(snapshot.physical_direct_root().relation(relation).is_some());
    let _ = layout;
    drop(snapshot);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn durable_runtime_compaction_preserves_reopenability() {
    let dir = durable_test_dir("compact");
    let (_, registry, _relation, _, root) = scan_runtime_bundle(520, 1202, &[1, 2]);
    let runtime = DurableRuntime::create(root, &dir, &registry).unwrap();
    runtime.checkpoint().unwrap();
    runtime.compact_obsolete_generations().unwrap();
    drop(runtime);
    let reopened = DurableRuntime::open(&dir).unwrap();
    assert_eq!(
        reopened.snapshot().unwrap().revision_id(),
        RevisionId::new(520)
    );
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn durable_checkpoint_rebuilds_physical_index_recipes_on_reopen() {
    let dir = durable_test_dir("physical-recipes");
    let (context, registry, relation, layout, root) =
        scan_runtime_bundle(515, 1215, &[1, 2, 3, 3]);
    let runtime = DurableRuntime::create(root, &dir, &registry).unwrap();
    let binding = SemanticIndexBinding::single(relation, layout, 0, sid(101));
    runtime.install_observable_atom_state(binding.clone()).unwrap();
    runtime.checkpoint().unwrap();
    runtime.compact_obsolete_generations().unwrap();
    let rowless = runtime.into_rowless_authority().unwrap();
    let delta = scan_delta(relation, &[4], &[1], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: Default::default(),
    }];
    rowless.commit_relation_data(
        ClientTransactionId::new(2516), &mutations, RevisionId::new(516),
    ).unwrap();
    let live = rowless.snapshot().unwrap();
    let expected_handles = live.physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order();
    let live_atom = live.physical_direct_root().observable_atom_state(&binding).unwrap();
    assert_eq!(live_atom.row_count(), 4);
    drop(live);
    drop(rowless);
    let authority = DurableRevisionStore::read_published_native_tail381(&dir).unwrap();
    assert_eq!(authority.physical_artifact_specs().len(), 2);
    assert_eq!(authority.artifact_cores().len(), 1);
    drop(authority);

    let reopened = DurableRuntime::open_rowless_authority(&dir).unwrap();
    let snapshot = reopened.snapshot().unwrap();
    assert_eq!(snapshot.revision_id(), RevisionId::new(516));
    let physical = snapshot.physical_direct_root();
    assert_eq!(physical.relation(relation).unwrap().occurrence()
        .occurrence_handles_in_logical_order(), expected_handles);
    assert_eq!(physical.observable_atom_state(&binding).unwrap().row_count(), 4);
    assert!(!physical.advisor_managed_artifacts_for_test().contains(
        &UnifiedArtifactId::semantic_observable(binding.clone())
    ));
    let mut catalog = PhysicalCatalog::default();
    catalog.bind_relation(relation, layout);
    let query = RelExpr::FilterEqConst {
        input: Box::new(RelExpr::Scan(relation)),
        column: 0,
        value: Value::I64(4),
        equivalence: sid(101),
    };
    let _prepared = prepare_with_catalog(query, &context, &registry, &catalog).unwrap();
    assert_eq!(physical.relation(relation).unwrap().ordered().unwrap()
        .iter().filter(|(_, row)| row == &vec![Value::I64(4)]).count(), 1);
    drop(snapshot);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn durable_typed_layout_and_i64_index_rebuild_and_serve_after_compaction() {
    let dir = durable_test_dir("typed-layout-i64-recovery");
    let values = (1_i64..=64).collect::<Vec<_>>();
    let (context, registry, relation, layout, root) = scan_runtime_bundle(5_180, 9_180, &values);
    let runtime = DurableRuntime::create(root, &dir, &registry).unwrap();
    let index = I64IndexBinding {
        relation,
        layout,
        key_column: 0,
        equivalence: sid(101),
    };
    runtime.install_i64_index(index, &registry).unwrap();
    runtime.checkpoint().unwrap();
    runtime.compact_obsolete_generations().unwrap();
    drop(runtime);

    let reopened = DurableRuntime::open(&dir).unwrap();
    let snapshot = reopened.snapshot().unwrap();
    assert_eq!(snapshot.root().relation_layout(relation), Some(layout));
    let physical = snapshot.physical_direct_root().relation(relation).unwrap();
    assert_eq!(
        physical.durable_layout_kind176(),
        DurableRelationLayoutKind::TypedColumnar
    );
    assert_eq!(physical.ordered().unwrap().len(), 64);
    assert_eq!(physical.ordered().unwrap()[31].1, vec![Value::I64(32)]);
    let recovered_index = snapshot.physical_direct_root().i64_index(index).unwrap();
    assert_eq!(recovered_index.row_count(), 64);
    assert_eq!(recovered_index.probe_len_for_test(32).unwrap(), 1);

    let mut catalog = PhysicalCatalog::default();
    catalog.bind_relation(relation, layout);
    let query = RelExpr::JoinEq {
        left: Box::new(RelExpr::Scan(relation)),
        right: Box::new(RelExpr::Scan(relation)),
        left_column: 0,
        right_column: 0,
        equivalence: sid(101),
    };
    let _prepared = prepare_with_catalog(query.clone(), &context, &registry, &catalog).unwrap();
    let result = query
        .evaluate(&snapshot.revision().state().model, &context, &registry)
        .unwrap();
    assert_eq!(result.rows().len(), 64);
    assert_eq!(
        snapshot
            .physical_direct_root()
            .i64_index(index)
            .unwrap()
            .row_count(),
        64
    );
    drop(snapshot);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn durable_layout_recipe_round_trips_supported_native_representations() {
    let (context, registry, relation) = planning_context();
    let rows = vec![vec![Value::I64(1)], vec![Value::I64(2)]];
    let mut model = kernel_model::FiniteModel::default();
    model.relations.insert(relation, rows.clone());
    let revision = kernel_revision::Revision::build(
        RevisionId::new(5_179),
        &context,
        &registry,
        kernel_model::DatabaseState {
            model,
            ..kernel_model::DatabaseState::default()
        },
    )
    .unwrap();
    let cases = [
        (
            "row",
            LayoutBinding {
                id: LayoutId(9_179),
                family: LayoutFamily::RowStore,
            },
            NativeRelation::row_store(rows.clone()),
        ),
        (
            "value-columnar",
            LayoutBinding {
                id: LayoutId(9_180),
                family: LayoutFamily::Columnar,
            },
            NativeRelation::columnar(vec![vec![Value::I64(1), Value::I64(2)]]).unwrap(),
        ),
        (
            "i64-columnar",
            LayoutBinding {
                id: LayoutId(9_181),
                family: LayoutFamily::Columnar,
            },
            NativeRelation::i64_columnar(vec![vec![1, 2]]).unwrap(),
        ),
    ];
    for (name, layout, native) in cases {
        let dir = durable_test_dir(name);
        let mut physical = PhysicalStore::default();
        physical.install(relation, layout, native.clone()).unwrap();
        let root = RuntimeRevisionBundle::build(
            revision.clone(),
            physical,
            BTreeMap::from([(relation, layout)]),
            &[],
            &registry,
        )
        .unwrap();
        drop(DurableRuntime::create(root, &dir, &registry).unwrap());
        let reopened = DurableRuntime::open(&dir).unwrap();
        let snapshot = reopened.snapshot().unwrap();
        assert_eq!(snapshot.root().relation_layout(relation), Some(layout));
        let physical = snapshot.physical_direct_root().relation(relation).unwrap();
        let expected_kind = match &native {
            NativeRelation::RowStore { .. } => DurableRelationLayoutKind::RowStore,
            NativeRelation::Columnar { .. } => DurableRelationLayoutKind::ValueColumnar,
            NativeRelation::I64Columnar { .. } => DurableRelationLayoutKind::I64Columnar,
            NativeRelation::TypedColumnar { .. } => DurableRelationLayoutKind::TypedColumnar,
        };
        assert_eq!(physical.durable_layout_kind176(), expected_kind);
        assert_eq!(
            physical
                .ordered()
                .unwrap()
                .into_iter()
                .map(|(_, row)| row)
                .collect::<Vec<_>>(),
            rows
        );
        drop(snapshot);
        drop(reopened);
        std::fs::remove_dir_all(dir).unwrap();
    }
}

fn assert_recovered_dense_live_ref_layout(
    snapshot: &RuntimeRevisionSnapshot,
    relation: SemanticId,
    layout: LayoutBinding,
    source_dense: &Arc<DenseEntityIds>,
    first: EntityId,
    second: EntityId,
) {
    let recovered_dense = snapshot.revision().dense_entity_ids();
    assert!(!Arc::ptr_eq(source_dense, &recovered_dense));
    let physical = snapshot.physical_direct_root().relation(relation).unwrap();
    assert_eq!(
        physical.durable_layout_kind176(),
        DurableRelationLayoutKind::TypedColumnar
    );
    let ordered = physical.ordered().unwrap();
    assert_eq!(ordered.len(), 2);
    let recovered_ids = ordered
        .into_iter()
        .map(|(_, row)| match row.as_slice() {
            [Value::LiveEntityRef { id, .. }] => *id,
            _ => panic!("expected a direct live reference"),
        })
        .collect::<Vec<_>>();
    assert_eq!(recovered_ids, vec![first, second]);
    assert_eq!(
        recovered_dense.external(recovered_dense.local(first).unwrap()),
        Some(first)
    );
}

#[test]
fn durable_typed_live_ref_layout_rebinds_fresh_revision_local_dense_ids() {
    let dir = durable_test_dir("typed-live-ref-recovery");
    let relation = sid(5_181);
    let entity_type = sid(5_182);
    let equivalence = sid(5_183);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::LiveEntityIdExact(entity_type));
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(5_181));
    environment.pin_module(equivalence, digest);
    let mut schema = Schema::new(SchemaRevisionId::new(5_181));
    schema
        .define_relation(RelationDef {
            id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::LiveEntityRef(entity_type))],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![equivalence],
            },
        })
        .unwrap();
    let context = SemanticContext {
        schema,
        environment,
    };
    let first = EntityId::new(5_181);
    let second = EntityId::new(5_182);
    let rows = [first, second]
        .into_iter()
        .map(|id| vec![Value::LiveEntityRef { entity_type, id }])
        .collect::<Vec<_>>();
    let mut state = kernel_model::DatabaseState::default();
    for entity in [first, second] {
        state.lifecycle.entities.insert(entity);
        state.lifecycle.roots.insert(entity);
        state
            .model
            .carriers
            .entry(entity_type)
            .or_default()
            .insert(entity);
    }
    state.model.relations.insert(relation, rows);
    let revision =
        kernel_revision::Revision::build(RevisionId::new(5_181), &context, &registry, state)
            .unwrap();
    let source_dense = revision.dense_entity_ids();
    let layout = LayoutBinding {
        id: LayoutId(9_181),
        family: LayoutFamily::Columnar,
    };
    let dense_column = NativeColumn::dense_live_entity_ids(
        entity_type,
        Arc::clone(&source_dense),
        vec![first, second],
    )
    .unwrap();
    let mut physical = PhysicalStore::default();
    physical
        .install(
            relation,
            layout,
            NativeRelation::typed_columnar(vec![dense_column]).unwrap(),
        )
        .unwrap();
    let root = RuntimeRevisionBundle::build(
        revision,
        physical,
        BTreeMap::from([(relation, layout)]),
        &[],
        &registry,
    )
    .unwrap();
    let runtime = DurableRuntime::create(root, &dir, &registry).unwrap();
    runtime.checkpoint().unwrap();
    runtime.compact_obsolete_generations().unwrap();
    drop(runtime);

    let reopened = DurableRuntime::open(&dir).unwrap();
    let snapshot = reopened.snapshot().unwrap();
    assert_recovered_dense_live_ref_layout(
        &snapshot,
        relation,
        layout,
        &source_dense,
        first,
        second,
    );
    drop(snapshot);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn durable_initial_recipes_rebuild_samf_statistics_and_quotient_factor_with_ownership() {
    let dir = durable_test_dir("physical-recipes-initial");
    let (context, registry, relation, layout, mut root) =
        scan_runtime_bundle(516, 1216, &[1, 1, 2, 3]);
    let binding = SemanticIndexBinding::single(relation, layout, 0, sid(101));
    root.cont192_install_direct_statistics_for_test(binding.clone(), &registry)
        .unwrap();
    root.cont192_install_direct_observable_for_test(binding.clone(), &registry)
        .unwrap();
    let factor = MaterializedSemanticQuotientFactorState::build(
        binding.clone(),
        root.physical_direct_root(),
        &context,
        &registry,
    )
    .unwrap();
    root.cont192_install_direct_quotient_for_test(binding.clone(), &registry)
        .unwrap();
    assert_eq!(
        root.physical_direct_root()
            .semantic_quotient_factors_for_test()[&binding]
            .as_ref(),
        &factor,
    );
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_quotient(
        binding.clone(),
    ))
    .unwrap();

    assert_eq!(root.durable_physical_artifact_specs().len(), 4);
    drop(DurableRuntime::create(root, &dir, &registry).unwrap());
    let reopened = DurableRuntime::open(&dir).unwrap();
    let snapshot = reopened.snapshot().unwrap();
    let recovered = SemanticIndexBinding::single(relation, layout, 0, sid(101));
    assert!(
        snapshot
            .physical_direct_root()
            .has_semantic_statistics_for_test(&recovered)
    );
    assert!(
        snapshot
            .physical_direct_root()
            .semantic_quotient_factors_for_test()
            .contains_key(&recovered)
    );
    assert!(
        snapshot
            .physical_direct_root()
            .observable_atom_states_for_test()
            .contains_key(&recovered)
    );
    assert!(
        snapshot
            .physical_direct_root()
            .advisor_managed_artifacts_for_test()
            .contains(&UnifiedArtifactId::semantic_quotient(recovered.clone()))
    );
    assert!(
        !snapshot
            .physical_direct_root()
            .advisor_managed_artifacts_for_test()
            .contains(&UnifiedArtifactId::semantic_cardinality(recovered.clone()))
    );
    assert!(
        !snapshot
            .physical_direct_root()
            .advisor_managed_artifacts_for_test()
            .contains(&UnifiedArtifactId::semantic_observable(recovered))
    );
    drop(snapshot);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn checkpoint_rehydrates_observable_atom_core_without_semantic_rebuild_work() {
    let dir = durable_test_dir("observable-atom-core-rehydrate-pass84");
    let (context, registry, relation, layout, mut root) =
        scan_runtime_bundle(5_274, 9_274, &[1, 1, 2, 3]);
    let binding = SemanticIndexBinding::single(relation, layout, 0, sid(101));
    root.cont192_install_direct_observable_for_test(binding.clone(), &registry)
        .unwrap();
    let runtime = DurableRuntime::create(root, &dir, &registry).unwrap();
    runtime.checkpoint().unwrap();
    drop(runtime);

    let (durability, _) = DurableRevisionStore::open(&dir).unwrap();
    assert_eq!(durability.artifact_cores().len(), 1);
    drop(durability);

    let (reopened, report) = DurableRuntime::open_with_recovery_policy(
        &dir,
        PhysicalRecoveryPolicy {
            max_advisor_rebuild_key_evaluations: 0,
            max_advisor_rebuild_semantic_work_units: 0,
            ..PhysicalRecoveryPolicy::default()
        },
    )
    .unwrap();
    assert_eq!(report.rehydrated.len(), 1);
    assert!(report.rebuilt.is_empty());
    assert_eq!(report.attempted_rebuild_key_evaluations, 0);
    assert_eq!(report.attempted_rebuild_semantic_work_units, 0);
    let snapshot = reopened.snapshot().unwrap();
    let atom = snapshot
        .physical_direct_root()
        .observable_atom_states_for_test()
        .get(&binding)
        .unwrap();
    assert_eq!(atom.row_count(), 4);
    assert_eq!(atom.distinct_key_count(), 3);
    drop(snapshot);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn j1_incremental_append_wal_recovery_preserves_exact_revision_and_bag_values() {
    let dir = durable_test_dir("j1-incremental-append-wal");
    let (context, registry, relation, _, root) =
        scan_runtime_bundle(5_290, 9_290, &[1, 1, 2]);
    let full = DurableRuntime::create(root, &dir, &registry).unwrap();
    let rowless = full.into_rowless_authority().unwrap();
    let checkpoint = rowless.checkpoint_rowless458().unwrap();
    assert_eq!(checkpoint.base_revision, RevisionId::new(5_290));
    for step in 0_u64..4 {
        let delta = scan_delta(relation, &[10 + step as i64], &[], &context, &registry);
        let mutations = [RevisionRelationMutation {
            relation, delta: &delta, object_field_writes: &[], authorization: Default::default(),
        }];
        rowless.commit_relation_data(
            ClientTransactionId::new(0x5290 + u128::from(step)),
            &mutations, RevisionId::new(5_291 + step),
        ).unwrap();
    }
    let live = rowless.snapshot().unwrap();
    let live_relation = live.physical_direct_root().relation(relation).unwrap();
    let expected_handles = live_relation.occurrence().occurrence_handles_in_logical_order();
    let expected_rows = live_relation.ordered().unwrap();
    assert_eq!(expected_rows.len(), 7);
    assert_eq!(expected_rows.iter().filter(|(_, row)| row == &vec![Value::I64(1)]).count(), 2);
    for value in 10..14 {
        assert!(expected_rows.iter().any(|(_, row)| row == &vec![Value::I64(value)]));
    }
    drop(live);
    drop(rowless);
    let authority = DurableRevisionStore::read_published_native_tail381(&dir).unwrap();
    assert_eq!(authority.scan().committed().len(), 4);
    assert_eq!(authority.scan().durable_revision(), RevisionId::new(5_294));
    drop(authority);

    let reopened = DurableRuntime::open_rowless_authority(&dir).unwrap();
    let recovered = reopened.snapshot().unwrap();
    assert_eq!(recovered.revision_id(), RevisionId::new(5_294));
    let physical = recovered.physical_direct_root().relation(relation).unwrap();
    assert_eq!(physical.ordered().unwrap(), expected_rows);
    assert_eq!(physical.occurrence().occurrence_handles_in_logical_order(), expected_handles);
    assert_eq!(recovered.cont381_exact_effect_count(RevisionId::new(5_290)), 4);
    drop(recovered);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn j1_incremental_mixed_wal_recovery_matches_legacy_oracle_and_public_rows() {
    let dir = durable_test_dir("j1-incremental-mixed-wal");
    let (context, registry, relation, _, root) =
        scan_runtime_bundle(5_310, 9_310, &[1, 1, 2, 3]);
    let full = DurableRuntime::create(root, &dir, &registry).unwrap();
    let rowless = full.into_rowless_authority().unwrap();
    let checkpoint = rowless.checkpoint_rowless458().unwrap();
    assert_eq!(checkpoint.base_revision, RevisionId::new(5_310));
    for step in 0_u64..6 {
        let removed = if step == 0 { 1 } else { 50 + step as i64 - 1 };
        let delta = scan_delta(relation, &[50 + step as i64], &[removed], &context, &registry);
        let mutations = [RevisionRelationMutation {
            relation, delta: &delta, object_field_writes: &[], authorization: Default::default(),
        }];
        rowless.commit_relation_data(
            ClientTransactionId::new(0x5310 + u128::from(step)),
            &mutations, RevisionId::new(5_311 + step),
        ).unwrap();
    }
    let live = rowless.snapshot().unwrap();
    let expected_handles = live.physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order();
    let expected_rows = live.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
    assert_eq!(expected_rows.iter().map(|(_, row)| row.clone()).collect::<Vec<_>>(),
        vec![vec![Value::I64(1)], vec![Value::I64(2)],
             vec![Value::I64(3)], vec![Value::I64(55)]]);
    drop(live);
    drop(rowless);
    let authority = DurableRevisionStore::read_published_native_tail381(&dir).unwrap();
    assert_eq!(authority.scan().committed().len(), 6);
    assert_eq!(authority.scan().durable_revision(), RevisionId::new(5_316));
    drop(authority);

    let reopened = DurableRuntime::open_rowless_authority(&dir).unwrap();
    let recovered = reopened.snapshot().unwrap();
    assert_eq!(recovered.revision_id(), RevisionId::new(5_316));
    let physical = recovered.physical_direct_root().relation(relation).unwrap();
    assert_eq!(physical.ordered().unwrap(), expected_rows);
    assert_eq!(physical.occurrence().occurrence_handles_in_logical_order(), expected_handles);
    assert_eq!(recovered.cont381_exact_effect_count(RevisionId::new(5_310)), 6);
    drop(recovered);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn wal_tail_replays_observable_atom_core_before_rehydration() {
    let dir = durable_test_dir("observable-atom-core-wal-replay-pass84");
    let (context, registry, relation, layout, mut root) =
        scan_runtime_bundle(5_273, 9_273, &[1, 1, 2, 3]);
    let binding = SemanticIndexBinding::single(relation, layout, 0, sid(101));
    root.cont192_install_direct_observable_for_test(binding.clone(), &registry).unwrap();
    let tuple_binding = SemanticIndexBinding {
        relation,
        layout,
        key_parts: vec![
            SemanticIndexKeyPart { column: 0, equivalence: sid(101) },
            SemanticIndexKeyPart { column: 0, equivalence: sid(101) },
        ],
    };
    root.cont192_install_direct_observable_for_test(tuple_binding.clone(), &registry).unwrap();
    let runtime = DurableRuntime::create(root, &dir, &registry).unwrap();
    runtime.checkpoint().unwrap();
    let rowless = runtime.into_rowless_authority().unwrap();
    let delta = scan_delta(relation, &[4], &[1], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation, delta: &delta, object_field_writes: &[], authorization: Default::default(),
    }];
    rowless.commit_relation_data(
        ClientTransactionId::new(0x5273), &mutations, RevisionId::new(5_274),
    ).unwrap();
    let live = rowless.snapshot().unwrap();
    let expected_handles = live.physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order();
    drop(live);
    drop(rowless);
    let authority = DurableRevisionStore::read_published_native_tail381(&dir).unwrap();
    assert_eq!(authority.artifact_cores().len(), 2);
    drop(authority);

    let reopened = DurableRuntime::open_rowless_authority(&dir).unwrap();
    let snapshot = reopened.snapshot().unwrap();
    assert_eq!(snapshot.revision_id(), RevisionId::new(5_274));
    let physical = snapshot.physical_direct_root();
    assert_eq!(physical.relation(relation).unwrap().occurrence()
        .occurrence_handles_in_logical_order(), expected_handles);
    let atom = physical.observable_atom_state(&binding).unwrap();
    assert_eq!(atom.row_count(), 4);
    assert_eq!(atom.distinct_key_count(), 4);
    let tuple_atom = physical.observable_atom_state(&tuple_binding).unwrap();
    assert_eq!(tuple_atom.row_count(), 4);
    assert_eq!(tuple_atom.distinct_key_count(), 4);
    drop(snapshot);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont156_carrier_wal_replay_rejects_wrong_epoch_and_duplicate_occurrence_removals() {
    use kernel_model::{Carrier, CarrierOwner};
    use kernel_semantics::{CarrierCommitEffect, CarrierMutation, SourceOccurrenceHandle};
    use std::sync::Arc;

    let dir = durable_test_dir("cont156-hostile-carrier-epoch");
    let (context, registry, relation, _, root) = scan_runtime_bundle(5_356, 9_356, &[1, 1, 2]);
    let runtime = DurableRuntime::create(root, &dir, &registry).unwrap();
    let delta = scan_delta(relation, &[3], &[], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    runtime
        .commit_derived_relation_data(
            ClientTransactionId::new(0x5356),
            &DerivedRelationTransitionRequest {
                source_revision: RevisionId::new(5_356),
                target_revision: RevisionId::new(5_357),
                mutations: &mutations,
            },
        )
        .unwrap();
    let source = runtime.snapshot().unwrap().revision().clone();
    let target = RevisionId::new(5_358);
    let witnesses = RuntimeRevisionBundle::relation_base_witnesses(&source, &registry).unwrap();
    let witness = witnesses.get(&relation).unwrap();
    let insertion = scan_delta(relation, &[42], &[], &context, &registry);
    let expected = witness
        .advance_with_source_positions(target, &insertion, &registry)
        .unwrap();
    let handle = expected.inserted_handles()[0];
    let well_formed = CarrierCommitEffect::new(
        source.id(),
        target,
        vec![CarrierMutation::Create {
            new: Arc::new(Carrier::new_relation_occurrence(
                relation,
                Arc::new(vec![Value::I64(42)]),
                target,
                handle,
                Arc::from([]),
            )),
        }],
    );
    for force_legacy in [false, true] {
        assert!(
            crate::recovery::cont156_validate_untrusted_carrier_effect(
                &source,
                target,
                &well_formed,
                &registry,
                force_legacy
            )
            .is_ok(),
            "positive exact carrier effect must survive both replay paths"
        );
        let forged = CarrierCommitEffect::new(
            source.id(),
            target,
            vec![CarrierMutation::Create {
                new: Arc::new(Carrier::new_relation_occurrence(
                    relation,
                    Arc::new(vec![Value::I64(42)]),
                    source.id(), // WRONG: identical row and occurrence, stale semantic epoch
                    handle,
                    Arc::from([]),
                )),
            }],
        );
        assert!(
            crate::recovery::cont156_validate_untrusted_carrier_effect(
                &source,
                target,
                &forged,
                &registry,
                force_legacy
            )
            .is_err(),
            "forged carrier epoch must fail closed on both replay paths"
        );
    }
    let rows = source
        .state()
        .model
        .relations
        .get_shared(&relation)
        .unwrap();
    let old = rows.carrier_at(0).unwrap();
    let source_handle = SourceOccurrenceHandle::new(
        source.id(),
        CarrierOwner::Relation(relation),
        old.occurrence(),
    );
    let repeated_delete = CarrierCommitEffect::new(
        source.id(),
        target,
        vec![
            CarrierMutation::Delete {
                source: source_handle,
                old: Arc::clone(&old),
            },
            CarrierMutation::Delete {
                source: source_handle,
                old: Arc::clone(old),
            },
        ],
    );
    for force_legacy in [false, true] {
        assert!(
            crate::recovery::cont156_validate_untrusted_carrier_effect(
                &source,
                target,
                &repeated_delete,
                &registry,
                force_legacy
            )
            .is_err(),
            "duplicate deletion of one occurrence must not be deduplicated and accepted"
        );
    }
    drop(runtime);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont304_direct_wal_replay_visits_only_touched_relation_witnesses() {
    let dir = durable_test_dir("cont304-epoch-relative-direct-replay");
    let (context, registry, left, right, _, _, _, root) = join_runtime_bundle(30_410);
    let base = root.revision().clone();
    let runtime = DurableRuntime::create(root, &dir, &registry).unwrap();
    runtime.checkpoint().unwrap();
    for step in 0_u64..3 {
        let delta = scan_delta(left, &[40 + step as i64], &[], &context, &registry);
        let mutations = [RevisionRelationMutation {
            relation: left,
            delta: &delta,
            object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }];
        runtime
            .commit_derived_relation_data(
                ClientTransactionId::new(0x3040 + u128::from(step)),
                &DerivedRelationTransitionRequest {
                    source_revision: RevisionId::new(30_410 + step),
                    target_revision: RevisionId::new(30_411 + step),
                    mutations: &mutations,
                },
            )
            .unwrap();
    }
    let live = runtime.snapshot().unwrap().revision().clone();
    drop(runtime);
    let (_, scan) = DurableRevisionStore::open(&dir).unwrap();
    crate::recovery::J1_FORCE_LEGACY_REPLAY.with(|forced| forced.set(true));
    let oracle = replay_durable_revisions(&base, &scan, &registry).unwrap();
    crate::recovery::J1_FORCE_LEGACY_REPLAY.with(|forced| forced.set(false));
    let independently_replayed = replay_durable_revisions(&base, &scan, &registry).unwrap();
    assert_eq!(independently_replayed, oracle);
    for relation in [left, right] {
        assert_eq!(
            oracle
                .state()
                .model
                .relations
                .get_shared(&relation)
                .unwrap()
                .materialize_owned(),
            live.state()
                .model
                .relations
                .get_shared(&relation)
                .unwrap()
                .materialize_owned(),
        );
    }
    let before = crate::recovery::J1_DIRECT_RELATION_VISITS.with(std::cell::Cell::get);
    let hits_before =
        crate::recovery::J1_DIRECT_ROOT_BORROW_HITS.load(std::sync::atomic::Ordering::Relaxed);
    let reopened = DurableRuntime::open(&dir).unwrap();
    let after = crate::recovery::J1_DIRECT_RELATION_VISITS.with(std::cell::Cell::get);
    let hits_after =
        crate::recovery::J1_DIRECT_ROOT_BORROW_HITS.load(std::sync::atomic::Ordering::Relaxed);
    assert!(
        hits_after >= hits_before + 3,
        "all three commits must use direct root replay"
    );
    assert_eq!(
        after - before,
        3,
        "one touched relation per commit, not two"
    );
    let snapshot = reopened.snapshot().unwrap();
    assert_eq!(*snapshot.revision(), oracle);
    assert_eq!(
        snapshot
            .physical_direct_root()
            .relation(right)
            .unwrap()
            .ordered()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        snapshot
            .physical_direct_root()
            .relation(left)
            .unwrap()
            .ordered()
            .unwrap()
            .len(),
        5
    );
    drop(snapshot);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont334_sparse_inherited_leaf_survives_checkpoint_reopen_and_next_wal_transition() {
    let dir = durable_test_dir("cont334-sparse-checkpoint-lineage");
    let (context, registry, left, right, _, _, _, root) = join_runtime_bundle(33_400);
    let runtime = DurableRuntime::create(root, &dir, &registry).unwrap();
    let original_right = runtime
        .snapshot()
        .unwrap()
        .physical_direct_root()
        .relation(right)
        .unwrap()
        .revision();

    for step in 0_u64..2 {
        let delta = scan_delta(left, &[50 + step as i64], &[], &context, &registry);
        let mutations = [RevisionRelationMutation {
            relation: left,
            delta: &delta,
            object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }];
        runtime
            .commit_derived_relation_data(
                ClientTransactionId::new(33_400 + u128::from(step)),
                &DerivedRelationTransitionRequest {
                    source_revision: RevisionId::new(33_400 + step),
                    target_revision: RevisionId::new(33_401 + step),
                    mutations: &mutations,
                },
            )
            .unwrap();
    }
    let before = runtime.snapshot().unwrap();
    assert_eq!(before.revision_id(), RevisionId::new(33_402));
    let inherited = before.physical_direct_root().relation(right).unwrap();
    assert_eq!(inherited.revision(), original_right);
    assert_ne!(inherited.revision(), before.revision_id());
    let expected_revision = before.revision().clone();
    let expected_checkpoint = before.root().durable_physical_checkpoint188().unwrap();
    let before_right_rows = inherited.ordered().unwrap();
    let before_right_handles = inherited.occurrence().occurrence_handles_in_logical_order();
    drop(before);

    let checkpoint = runtime.checkpoint().unwrap();
    assert_eq!(checkpoint.base_revision, RevisionId::new(33_402));
    drop(runtime);

    let reopened = DurableRuntime::open(&dir).unwrap();
    let after = reopened.snapshot().unwrap();
    assert_eq!(after.revision_id(), expected_revision.id());
    assert_eq!(
        after.revision().semantic_context(),
        expected_revision.semantic_context()
    );
    for relation in [left, right] {
        assert_eq!(
            after
                .revision()
                .state()
                .model
                .relations
                .get_shared(&relation)
                .unwrap()
                .materialize_owned(),
            expected_revision
                .state()
                .model
                .relations
                .get_shared(&relation)
                .unwrap()
                .materialize_owned(),
        );
    }
    assert_eq!(
        after.root().durable_physical_checkpoint188().unwrap(),
        expected_checkpoint
    );
    let recovered_right = after.physical_direct_root().relation(right).unwrap();
    assert_eq!(recovered_right.ordered().unwrap(), before_right_rows);
    assert_eq!(
        recovered_right
            .occurrence()
            .occurrence_handles_in_logical_order(),
        before_right_handles,
    );
    drop(after);

    let delta = scan_delta(left, &[52], &[50], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation: left,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    reopened
        .commit_derived_relation_data(
            ClientTransactionId::new(33_403),
            &DerivedRelationTransitionRequest {
                source_revision: RevisionId::new(33_402),
                target_revision: RevisionId::new(33_403),
                mutations: &mutations,
            },
        )
        .unwrap();
    let final_revision = reopened.snapshot().unwrap().revision().clone();
    drop(reopened);

    let second_reopen = DurableRuntime::open(&dir).unwrap();
    let final_snapshot = second_reopen.snapshot().unwrap();
    assert_eq!(final_snapshot.revision_id(), final_revision.id());
    assert_eq!(
        final_snapshot.revision().semantic_context(),
        final_revision.semantic_context()
    );
    for relation in [left, right] {
        assert_eq!(
            final_snapshot
                .revision()
                .state()
                .model
                .relations
                .get_shared(&relation)
                .unwrap()
                .materialize_owned(),
            final_revision
                .state()
                .model
                .relations
                .get_shared(&relation)
                .unwrap()
                .materialize_owned(),
        );
    }
    assert_eq!(
        final_snapshot
            .physical_direct_root()
            .relation(right)
            .unwrap()
            .ordered()
            .unwrap(),
        before_right_rows,
    );
    assert_eq!(
        final_snapshot
            .physical_direct_root()
            .relation(right)
            .unwrap()
            .occurrence()
            .occurrence_handles_in_logical_order(),
        before_right_handles,
    );
    drop(final_snapshot);
    drop(second_reopen);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont334_ascii_ci_bag_fifo_checkpoint_reopen_retains_oldest_occurrence() {
    let dir = durable_test_dir("cont334-ascii-ci-fifo");
    let (context, registry, relation, _, _, runtime) = coarse_observable_core_fixture(&dir);
    let original = runtime.snapshot().unwrap();
    let first = original
        .physical_direct_root()
        .relation(relation)
        .unwrap()
        .occurrence()
        .occurrence_handles_in_logical_order();
    assert_eq!(first.len(), 3);
    drop(original);

    let bag_delta = |inserted: &[&str], removed: &[&str]| RelationDelta {
        inserted: inserted
            .iter()
            .map(|v| vec![Value::Text((*v).into())])
            .collect(),
        removed: removed
            .iter()
            .map(|v| vec![Value::Text((*v).into())])
            .collect(),
        result_type: RelExpr::Scan(relation)
            .typecheck(&context, &registry)
            .unwrap(),
    };
    let delta = bag_delta(&["alpha"], &["aLpHa"]);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    runtime
        .commit_derived_relation_data(
            ClientTransactionId::new(53_731),
            &DerivedRelationTransitionRequest {
                source_revision: RevisionId::new(5_372),
                target_revision: RevisionId::new(5_373),
                mutations: &mutations,
            },
        )
        .unwrap();
    let committed = runtime.snapshot().unwrap();
    let before = committed.physical_direct_root().relation(relation).unwrap();
    let handles = before.occurrence().occurrence_handles_in_logical_order();
    assert_eq!(handles.len(), 3);
    assert_eq!(handles[0], first[1]);
    assert_eq!(handles[1], first[2]);
    assert_ne!(handles[2], first[0]);
    let rows = before
        .ordered()
        .unwrap()
        .into_iter()
        .map(|(_, row)| row)
        .collect::<Vec<_>>();
    assert_eq!(
        rows,
        vec![
            vec![Value::Text("ALPHA".into())],
            vec![Value::Text("Beta".into())],
            vec![Value::Text("alpha".into())],
        ]
    );
    drop(committed);
    runtime.checkpoint().unwrap();
    runtime.compact_obsolete_generations().unwrap();
    drop(runtime);

    let reopened = DurableRuntime::open(&dir).unwrap();
    let snapshot = reopened.snapshot().unwrap();
    let after = snapshot.physical_direct_root().relation(relation).unwrap();
    assert_eq!(
        after.occurrence().occurrence_handles_in_logical_order(),
        handles
    );
    assert_eq!(
        after
            .ordered()
            .unwrap()
            .into_iter()
            .map(|(_, row)| row)
            .collect::<Vec<_>>(),
        rows
    );
    drop(snapshot);

    let second_delta = bag_delta(&[], &["ALphA"]);
    let second_mutations = [RevisionRelationMutation {
        relation,
        delta: &second_delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    reopened
        .commit_derived_relation_data(
            ClientTransactionId::new(53_732),
            &DerivedRelationTransitionRequest {
                source_revision: RevisionId::new(5_373),
                target_revision: RevisionId::new(5_374),
                mutations: &second_mutations,
            },
        )
        .unwrap();
    let live = reopened.snapshot().unwrap();
    assert_eq!(
        live.physical_direct_root()
            .relation(relation)
            .unwrap()
            .occurrence()
            .occurrence_handles_in_logical_order(),
        handles[1..],
    );
    drop(live);
    drop(reopened);

    let final_reopen = DurableRuntime::open(&dir).unwrap();
    let final_snapshot = final_reopen.snapshot().unwrap();
    assert_eq!(final_snapshot.revision_id(), RevisionId::new(5_374));
    assert_eq!(
        final_snapshot
            .physical_direct_root()
            .relation(relation)
            .unwrap()
            .occurrence()
            .occurrence_handles_in_logical_order(),
        handles[1..],
    );
    drop(final_snapshot);
    drop(final_reopen);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont334_p16_checkpoint_rejects_foreign_root_epoch_and_layout() {
    let (_, _, relation, layout, mut root) = scan_runtime_bundle(33_600, 43_600, &[1, 2]);
    let (_, _, _, _, foreign_epoch) = scan_runtime_bundle(33_601, 43_600, &[1, 2]);
    root.cont334_replace_physical_for_test(foreign_epoch.physical_direct_root_arc_for_test326());
    assert!(matches!(
        root.durable_physical_checkpoint188(),
        Err(PhysicalExecutionError::InvalidRevisionTransition)
    ));

    let (_, _, _, _, mut root) = scan_runtime_bundle(33_600, 43_600, &[1, 2]);
    let (_, _, _, _, foreign_layout) = scan_runtime_bundle(33_600, 43_601, &[1, 2]);
    root.cont334_replace_physical_for_test(foreign_layout.physical_direct_root_arc_for_test326());
    assert!(matches!(
        root.durable_physical_checkpoint188(),
        Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(id)) if id == relation
    ));
    assert_eq!(root.relation_layout(relation), Some(layout));
}

#[test]
fn cont325_recovery_source_seal_rejects_foreign_catalog_and_wal_lineage() {
    let (_context, _registry, _relation, _layout, root) =
        scan_runtime_bundle(32_500, 42_500, &[1, 1, 2]);
    let (_foreign_context, _foreign_registry, _foreign_relation, _foreign_layout, foreign) =
        scan_runtime_bundle(32_500, 42_501, &[1, 1, 2]);
    let source = RevisionId::new(32_500);
    let target = RevisionId::new(32_501);
    let effect = kernel_semantics::CarrierCommitEffect::new(source, target, Vec::new());
    let image = kernel_durability::DurablePhysicalTransitionImage {
        incremental: true,
        source_revision: source,
        target_revision: target,
        target_schema_revision: root.revision().semantic_context().schema.revision,
        relations: std::sync::Arc::new(Vec::new()),
        transition_receipt438: None,
        row_local_preimages718:Default::default(),
        source_issued_finite656: false,
        source_issued_query722: false,
        original_target_physical_digest819: None,
};
    let source_root = root.physical_direct_root_arc_for_test326();
    let verified = crate::direct_relation_root::VerifiedRecoveryRoot327::certify_existing_for_test(
        root.revision(),
        source_root,
        &_registry,
    )
    .unwrap();
    let lineage =
        crate::recovery::RecoveryRootLineage326::from_certified_anchor(root.revision(), verified)
            .unwrap();
    let admissible = crate::recovery::SourceSealedReplayEpoch325::admit(
        &lineage,
        root.revision(),
        root.physical_direct_root(),
        source,
        target,
        &image,
        &effect,
    );
    assert!(
        admissible.is_ok(),
        "exact published source and WAL transition must be admitted"
    );
    assert!(
        crate::recovery::SourceSealedReplayEpoch325::admit(
            &lineage,
            root.revision(),
            foreign.physical_direct_root(),
            source,
            target,
            &image,
            &effect,
        )
        .is_err(),
        "equal revision number cannot authorize a different Γ catalog"
    );
    assert!(
        crate::recovery::SourceSealedReplayEpoch325::admit(
            &lineage,
            root.revision(),
            root.physical_direct_root(),
            target,
            target,
            &image,
            &effect,
        )
        .is_err(),
        "foreign descriptor source must be rejected"
    );
    let mut wrong_image = image.clone();
    wrong_image.target_revision = RevisionId::new(32_502);
    assert!(
        crate::recovery::SourceSealedReplayEpoch325::admit(
            &lineage,
            root.revision(),
            root.physical_direct_root(),
            source,
            target,
            &wrong_image,
            &effect,
        )
        .is_err(),
        "physical WAL target cannot differ from Carrier target"
    );
    let mut wrong_schema = image.clone();
    wrong_schema.target_schema_revision = kernel_types::SchemaRevisionId::new(42_500);
    assert!(
        crate::recovery::SourceSealedReplayEpoch325::admit(
            &lineage,
            root.revision(),
            root.physical_direct_root(),
            source,
            target,
            &wrong_schema,
            &effect,
        )
        .is_err(),
        "schema epoch must be bound to the source Γ catalog"
    );
}

#[test]
fn cont327_verified_recovery_root_is_issued_only_after_exact_checkpoint_parity() {
    let (_context, registry, relation, _layout, runtime) =
        scan_runtime_bundle(32_700, 42_700, &[7, 7, 11]);
    let physical = runtime.physical_direct_root();
    let specs = physical.durable_physical_artifact_specs176();
    let images = physical.durable_physical_images324().unwrap();
    let verified = crate::DirectRelationSetRoot::recover_verified_anchor327(
        runtime.revision(),
        &specs,
        &images,
        &registry,
    )
    .unwrap();
    let source = verified.root();
    assert_eq!(source.revision(), runtime.revision().id());
    assert_eq!(
        source.relation(relation).unwrap().ordered().unwrap().len(),
        3
    );
    let _lineage = crate::recovery::RecoveryRootLineage326::from_certified_anchor(
        runtime.revision(),
        verified,
    )
    .unwrap();
    let mut corrupted = images.clone();
    assert!(!corrupted[0].bytes.is_empty());
    { let mut bytes = corrupted[0].bytes.to_vec().unwrap(); bytes[0] ^= 0x5a; corrupted[0].bytes = bytes.into(); }
    assert!(
        crate::DirectRelationSetRoot::recover_verified_anchor327(
            runtime.revision(),
            &specs,
            &corrupted,
            &registry,
        )
        .is_err()
    );
    let mut omitted = images;
    omitted.clear();
    assert!(
        crate::DirectRelationSetRoot::recover_verified_anchor327(
            runtime.revision(),
            &specs,
            &omitted,
            &registry,
        )
        .is_err()
    );
}

#[test]
fn cont341_recovery_checkpoint_indexes_source_images_and_layout_recipes_once() {
    let (_context, registry, left, right, _, _, _, runtime) = join_runtime_bundle(34_100);
    let source = runtime.physical_direct_root();
    let specs = source.durable_physical_artifact_specs176();
    let images = source.durable_physical_images324().unwrap();
    assert_eq!(images.len(), 2);

    let recovered = crate::DirectRelationSetRoot::recover_verified_anchor327(
        runtime.revision(),
        &specs,
        &images,
        &registry,
    )
    .unwrap();
    for relation in [left, right] {
        assert_eq!(
            recovered
                .root()
                .relation(relation)
                .unwrap()
                .ordered()
                .unwrap(),
            source.relation(relation).unwrap().ordered().unwrap(),
        );
        assert_eq!(
            recovered.root().relation(relation).unwrap().layout(),
            source.relation(relation).unwrap().layout(),
        );
    }

    let mut reversed = images.clone();
    reversed.reverse();
    assert!(
        crate::DirectRelationSetRoot::recover_verified_anchor327(
            runtime.revision(),
            &specs,
            &reversed,
            &registry,
        )
        .is_ok()
    );

    let duplicate_images = vec![images[0].clone(), images[0].clone()];
    assert!(
        crate::DirectRelationSetRoot::recover_verified_anchor327(
            runtime.revision(),
            &specs,
            &duplicate_images,
            &registry,
        )
        .is_err()
    );

    let mut foreign_relation = images.clone();
    foreign_relation[0].relation = sid(34_999);
    assert!(
        crate::DirectRelationSetRoot::recover_verified_anchor327(
            runtime.revision(),
            &specs,
            &foreign_relation,
            &registry,
        )
        .is_err()
    );

    let mut duplicate_recipe = specs.clone();
    let original_layout = specs
        .iter()
        .find(|spec| {
            matches!(
                spec,
                kernel_durability::DurablePhysicalArtifactSpec::RelationLayout { .. }
            )
        })
        .unwrap()
        .clone();
    duplicate_recipe.push(original_layout);
    assert!(
        crate::DirectRelationSetRoot::recover_verified_anchor327(
            runtime.revision(),
            &duplicate_recipe,
            &images,
            &registry,
        )
        .is_err()
    );

    let mut corrupted = images;
    { let mut bytes = corrupted[0].bytes.to_vec().unwrap(); bytes[0] ^= 0x5a; corrupted[0].bytes = bytes.into(); }
    assert!(
        crate::DirectRelationSetRoot::recover_verified_anchor327(
            runtime.revision(),
            &specs,
            &corrupted,
            &registry,
        )
        .is_err()
    );
}

#[test]
fn cont344_p17_durable_expected_layout_is_independent_of_physical_root() {
    let (_context, registry, relation, _layout, runtime) =
        scan_runtime_bundle(34_400, 44_400, &[7, 7, 11]);
    let physical = runtime.physical_direct_root();
    let expected = physical.durable_physical_artifact_specs176();
    physical
        .certify_durable_layout_recipes344(runtime.revision().semantic_context(), &expected)
        .unwrap();

    let leaf = physical.relation(relation).unwrap();
    let original_layout = leaf.layout();
    let foreign_layout = LayoutBinding {
        id: LayoutId(original_layout.id.0 + 9),
        family: original_layout.family,
    };
    let foreign_leaf = leaf
        .with_fresh_layout191(foreign_layout, leaf.durable_layout_kind176())
        .unwrap();
    let forged = crate::DirectRelationSetRoot::assemble([foreign_leaf]).unwrap();
    forged
        .certify_revision(runtime.revision(), &registry)
        .unwrap();
    assert!(
        forged
            .certify_durable_layout_recipes344(runtime.revision().semantic_context(), &expected,)
            .is_err()
    );

    let mut forged_recipe = expected.clone();
    for spec in &mut forged_recipe {
        if let kernel_durability::DurablePhysicalArtifactSpec::RelationLayout {
            relation: recipe_relation,
            layout_id,
            ..
        } = spec
        {
            if *recipe_relation == relation {
                *layout_id = foreign_layout.id.0;
            }
        }
    }
    assert!(
        physical
            .certify_durable_layout_recipes344(
                runtime.revision().semantic_context(),
                &forged_recipe,
            )
            .is_err()
    );
    forged
        .certify_durable_layout_recipes344(runtime.revision().semantic_context(), &forged_recipe)
        .unwrap();

    let mut duplicate = expected.clone();
    duplicate.extend(
        expected
            .iter()
            .filter(|spec| {
                matches!(
                    spec,
                    kernel_durability::DurablePhysicalArtifactSpec::RelationLayout { .. }
                )
            })
            .cloned(),
    );
    assert!(
        physical
            .certify_durable_layout_recipes344(runtime.revision().semantic_context(), &duplicate,)
            .is_err()
    );

    let (_other_context, _other_registry, _left, _right, _, _, _, other) =
        join_runtime_bundle(34_401);
    assert_ne!(
        runtime.revision().semantic_context(),
        other.revision().semantic_context()
    );
    assert!(
        physical
            .certify_durable_layout_recipes344(other.revision().semantic_context(), &expected,)
            .is_err()
    );
}

#[test]
fn cont342_single_pass_recovery_rejects_foreign_valid_payload_and_preserves_b1() {
    let (_context, registry, relation, _layout, source) =
        scan_runtime_bundle(34_200, 44_200, &[7, 7, 11]);
    let (_foreign_context, _foreign_registry, foreign_relation, _, foreign) =
        scan_runtime_bundle(34_200, 44_200, &[7, 8, 11]);
    assert_eq!(relation, foreign_relation);
    let physical = source.physical_direct_root();
    let specs = physical.durable_physical_artifact_specs176();
    let images = physical.durable_physical_images324().unwrap();
    let source_witness = crate::RuntimeRevisionBundle::relation_base_witness_for(
        source.revision(),
        relation,
        &registry,
    )
    .unwrap();
    let all_witnesses =
        crate::RuntimeRevisionBundle::relation_base_witnesses(source.revision(), &registry)
            .unwrap();
    assert_eq!(all_witnesses.get(&relation), Some(&source_witness));
    let shared = source
        .revision()
        .state()
        .model
        .relations
        .get_shared(&relation)
        .unwrap();
    let exact_rows = shared.materialize_owned();
    let handles = (0..shared.len())
        .map(|rank| {
            shared
                .carrier_at(rank)
                .map(|carrier| carrier.occurrence())
                .unwrap_or(kernel_types::StableRowHandle {
                    slot: rank,
                    generation: 0,
                })
        })
        .collect::<Vec<_>>();
    let result_type = RelExpr::Scan(relation)
        .typecheck(source.revision().semantic_context(), &registry)
        .unwrap();
    let legacy_oracle =
        kernel_query::RelationBaseWitness::build_with_occurrence_handles_and_schema_binding(
            source.revision().id(),
            relation,
            &exact_rows,
            &handles,
            result_type.clone(),
            source.revision().semantic_context(),
            &registry,
            Some(source.revision().schema_binding()),
        )
        .unwrap();
    assert_eq!(
        legacy_oracle, source_witness,
        "borrowed B1 must equal old exact Γ+handles oracle"
    );
    let duplicate_handle =
        kernel_query::RelationBaseWitness::build_from_borrowed_rows_with_schema_binding(
            source.revision().id(),
            relation,
            shared.iter(),
            |_| Some(handles[0]),
            result_type.clone(),
            source.revision().semantic_context(),
            &registry,
            Some(source.revision().schema_binding()),
        );
    assert!(
        duplicate_handle.is_err(),
        "duplicate source handle must fail closed"
    );
    let missing_handle =
        kernel_query::RelationBaseWitness::build_from_borrowed_rows_with_schema_binding(
            source.revision().id(),
            relation,
            shared.iter(),
            |rank| handles.get(rank).copied().filter(|_| rank != 1),
            result_type,
            source.revision().semantic_context(),
            &registry,
            Some(source.revision().schema_binding()),
        );
    assert!(
        missing_handle.is_err(),
        "incomplete source handle domain must fail closed"
    );
    let verified = crate::DirectRelationSetRoot::recover_verified_anchor327(
        source.revision(),
        &specs,
        &images,
        &registry,
    )
    .unwrap();
    assert_eq!(
        verified.root().relation(relation).unwrap().occurrence(),
        physical.relation(relation).unwrap().occurrence(),
    );
    let foreign_images = foreign
        .physical_direct_root()
        .durable_physical_images324()
        .unwrap();
    assert!(
        crate::DirectRelationSetRoot::recover_verified_anchor327(
            source.revision(),
            &specs,
            &foreign_images,
            &registry,
        )
        .is_err(),
        "a valid foreign physical image must not match the source mathematical Revision"
    );
}

#[test]
fn cont343_borrowed_b1_preserves_custom_ascii_ci_and_rejects_wrong_source() {
    let dir = durable_test_dir("cont343-borrowed-ascii-ci");
    let (_context, registry, relation, _layout, _binding, durable) =
        coarse_observable_core_fixture(&dir);
    let snapshot = durable.snapshot().unwrap();
    let revision = snapshot.revision();
    let rows = revision
        .state()
        .model
        .relations
        .get_shared(&relation)
        .unwrap();
    let result_type = RelExpr::Scan(relation)
        .typecheck(revision.semantic_context(), &registry)
        .unwrap();
    let original = kernel_query::RelationBaseWitness::build_with_schema_binding(
        revision.id(),
        relation,
        &rows.materialize_owned(),
        result_type.clone(),
        revision.semantic_context(),
        &registry,
        Some(revision.schema_binding()),
    )
    .unwrap();
    let borrowed =
        crate::RuntimeRevisionBundle::relation_base_witness_for(revision, relation, &registry)
            .unwrap();
    assert_eq!(borrowed, original);
    assert_eq!(
        borrowed
            .live_gamma_class_handles(&[Value::Text("aLpHa".into())])
            .unwrap()
            .collect::<Vec<_>>(),
        original
            .live_gamma_class_handles(&[Value::Text("ALPHA".into())])
            .unwrap()
            .collect::<Vec<_>>()
    );
    let bad = vec![vec![Value::I64(1)]];
    assert!(
        kernel_query::RelationBaseWitness::build_from_borrowed_rows_with_schema_binding(
            revision.id(),
            relation,
            bad.iter(),
            |rank| Some(kernel_types::StableRowHandle {
                slot: rank,
                generation: 0
            }),
            result_type,
            revision.semantic_context(),
            &registry,
            Some(revision.schema_binding()),
        )
        .is_err()
    );
    drop(snapshot);
    drop(durable);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont336_recovery_receipt_uses_catalog_epoch_across_inherited_leaf_and_reopen() {
    let dir = durable_test_dir("cont336-root-issued-recovery-receipt");
    let (context, registry, left, right, _, _, _, root) = join_runtime_bundle(33_700);
    let runtime = DurableRuntime::create(root, &dir, &registry).unwrap();
    runtime.checkpoint().unwrap();
    for step in 0_u64..2 {
        let delta = scan_delta(left, &[70 + step as i64], &[], &context, &registry);
        let mutations = [RevisionRelationMutation {
            relation: left,
            delta: &delta,
            object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }];
        runtime
            .commit_derived_relation_data(
                ClientTransactionId::new(33_700 + u128::from(step)),
                &DerivedRelationTransitionRequest {
                    source_revision: RevisionId::new(33_700 + step),
                    target_revision: RevisionId::new(33_701 + step),
                    mutations: &mutations,
                },
            )
            .unwrap();
    }
    let before = runtime.snapshot().unwrap();
    let physical = before.root().physical_direct_root_arc_for_test326();
    assert_eq!(physical.revision(), RevisionId::new(33_702));
    assert_eq!(
        physical.relation(right).unwrap().revision(),
        RevisionId::new(33_700)
    );
    let delta = scan_delta(right, &[12], &[1], &context, &registry);
    let target = RevisionId::new(33_703);
    let raw = physical
        .relation(right)
        .unwrap()
        .occurrence()
        .advance_with_source_positions(target, &delta, &registry)
        .unwrap();
    assert!(
        physical
            .pin_relation_epoch307(right)
            .unwrap()
            .certify_receipt(target, &delta, &raw)
            .is_err()
    );
    assert!(
        physical
            .prepare_from_receipts(target, &[(right, &delta, &raw)], &registry)
            .is_err()
    );
    let issued = physical
        .pin_relation_epoch307(right)
        .unwrap()
        .derive_receipt320(target, &delta, &registry)
        .unwrap();
    let predicted = physical
        .prepare_from_receipts(target, &[(right, &delta, &issued)], &registry)
        .unwrap();
    let expected_rows = predicted
        .successor()
        .relation(right)
        .unwrap()
        .ordered()
        .unwrap();
    let expected_handles = predicted
        .successor()
        .relation(right)
        .unwrap()
        .occurrence()
        .occurrence_handles_in_logical_order();
    drop(before);
    let mutations = [RevisionRelationMutation {
        relation: right,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    runtime
        .commit_derived_relation_data(
            ClientTransactionId::new(33_703),
            &DerivedRelationTransitionRequest {
                source_revision: RevisionId::new(33_702),
                target_revision: target,
                mutations: &mutations,
            },
        )
        .unwrap();
    let before_reopen = runtime.snapshot().unwrap();
    assert_eq!(
        before_reopen
            .physical_direct_root()
            .relation(right)
            .unwrap()
            .ordered()
            .unwrap(),
        expected_rows
    );
    drop(before_reopen);
    drop(runtime);
    let reopened = DurableRuntime::open(&dir).unwrap();
    let after = reopened.snapshot().unwrap();
    assert_eq!(after.revision_id(), target);
    assert_eq!(
        after
            .physical_direct_root()
            .relation(right)
            .unwrap()
            .ordered()
            .unwrap(),
        expected_rows
    );
    assert_eq!(
        after
            .physical_direct_root()
            .relation(right)
            .unwrap()
            .occurrence()
            .occurrence_handles_in_logical_order(),
        expected_handles,
    );
    drop(after);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont347_observation_fiber_reads_pinned_physical_source_without_semantic_row_owner() {
    let (context, registry, relation, _layout, root) =
        scan_runtime_bundle(34_700, 44_700, &[1, 1, 2, 3]);
    let query = RelExpr::FilterEqConst {
        input: Box::new(RelExpr::Scan(relation)),
        column: 0,
        value: Value::I64(1),
        equivalence: sid(101),
    };
    let pinned =
        PinnedDirectRelationRead::bind(root.physical_direct_root(), root.revision_id()).unwrap();
    let observed_physical = query.evaluate(&pinned, &context, &registry).unwrap();
    let observed_oracle = query
        .evaluate(&root.revision().state().model, &context, &registry)
        .unwrap();
    assert_eq!(observed_physical, observed_oracle);
    assert_eq!(observed_physical.rows().len(), 2);
    let guard = root.observe_query(&query, &registry).unwrap();
    assert_eq!(guard.source_revision(), root.revision_id());
    assert_eq!(guard.source_relations(), &BTreeSet::from([relation]));
    let delta = scan_delta(relation, &[1], &[3], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    let prepared = prepare_runtime_revision(&root, 34_701, &mutations, &registry).unwrap();
    assert_eq!(
        guard.impact_prepared(&root, &prepared, &registry).unwrap(),
        guard
            .impact_prepared_by_recompute_oracle(&root, &prepared, &registry)
            .unwrap(),
    );
}

#[test]
fn cont347_observation_fiber_refuses_foreign_physical_epoch_or_layout() {
    let (_, registry, relation, _, mut root) = scan_runtime_bundle(34_710, 44_710, &[1, 1, 2]);
    let query = RelExpr::Scan(relation);
    let (_, _, _, _, foreign_epoch) = scan_runtime_bundle(34_711, 44_710, &[1, 1, 2]);
    root.cont334_replace_physical_for_test(foreign_epoch.physical_direct_root_arc_for_test326());
    assert!(matches!(
        root.observe_query(&query, &registry),
        Err(PhysicalExecutionError::Query(
            kernel_query::RelQueryError::InvalidRevisionTransition
        ))
    ));

    let (_, registry, relation, _, mut root) = scan_runtime_bundle(34_710, 44_710, &[1, 1, 2]);
    let (_, _, _, _, foreign_layout) = scan_runtime_bundle(34_710, 44_711, &[1, 1, 2]);
    root.cont334_replace_physical_for_test(foreign_layout.physical_direct_root_arc_for_test326());
    assert!(matches!(
        root.observe_query(&query, &registry),
        Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(id)) if id == relation
    ));
}

#[test]
fn cont348_materialization_bootstrap_reads_pinned_physical_rows_with_exact_bag_multiplicity() {
    let (context, registry, relation, _, root) = scan_runtime_bundle(34_800, 44_800, &[1, 1, 2, 3]);
    let query = RelExpr::FilterEqConst {
        input: Box::new(RelExpr::Scan(relation)),
        column: 0,
        value: Value::I64(1),
        equivalence: sid(101),
    };
    let materialized = root
        .cont348_materialization_bootstrap_for_test(&query, &registry)
        .unwrap();
    let expected = query
        .evaluate(&root.revision().state().model, &context, &registry)
        .unwrap();
    assert_eq!(
        materialized.output_value(&context, &registry).unwrap(),
        expected
    );
    assert_eq!(expected.rows().len(), 2);
    assert!(matches!(
        materialized,
        RuntimeMaterializationState::DeferredPhysicalObservation(_)
    ));
}

#[test]
fn cont412_deferred_linear_single_source_keeps_only_physical_leaf_and_matches_oracle() {
    let (context, registry, relation, _, root) =
        scan_runtime_bundle(41_200, 51_200, &[1, 1, 2, 3]);
    let scan = RelExpr::Scan(relation);
    let filtered = RelExpr::FilterEqConst {
        input: Box::new(scan.clone()),
        column: 0,
        value: Value::I64(1),
        equivalence: sid(101),
    };
    let projected = RelExpr::Project {
        input: Box::new(filtered.clone()),
        columns: vec![0],
    };
    let repeated = RelExpr::Union {
        left: Box::new(scan.clone()),
        right: Box::new(scan),
    };
    for (query, can_defer) in [(filtered, true), (projected, true), (repeated, true)] {
        let materialized = root.cont348_materialization_bootstrap_for_test(&query, &registry)
            .unwrap();
        assert_eq!(matches!(materialized, RuntimeMaterializationState::DeferredPhysicalObservation(_)), can_defer);
        if can_defer {
            assert!(std::sync::Arc::ptr_eq(
                materialized.deferred_physical_leaf413().unwrap(),
                root.physical_direct_root().relation(relation).unwrap(),
            ));
        }
        assert_eq!(
            materialized.output_value(&context, &registry).unwrap(),
            query.evaluate(&root.revision().state().model, &context, &registry).unwrap(),
        );
    }
}

#[test]
fn cont348_materialization_bootstrap_rejects_foreign_epoch_and_expected_layout() {
    let (_, registry, relation, _, mut root) = scan_runtime_bundle(34_810, 44_810, &[1, 1, 2]);
    let query = RelExpr::Scan(relation);
    let (_, _, _, _, wrong_epoch) = scan_runtime_bundle(34_811, 44_810, &[1, 1, 2]);
    root.cont334_replace_physical_for_test(wrong_epoch.physical_direct_root_arc_for_test326());
    assert!(matches!(
        root.cont348_materialization_bootstrap_for_test(&query, &registry),
        Err(PhysicalExecutionError::Query(
            kernel_query::RelQueryError::InvalidRevisionTransition
        ))
    ));

    let (_, registry, relation, _, mut root) = scan_runtime_bundle(34_820, 44_820, &[1, 1, 2]);
    let (_, _, _, _, wrong_layout) = scan_runtime_bundle(34_820, 44_821, &[1, 1, 2]);
    root.cont334_replace_physical_for_test(wrong_layout.physical_direct_root_arc_for_test326());
    assert!(matches!(
        root.cont348_materialization_bootstrap_for_test(&RelExpr::Scan(relation), &registry),
        Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(id)) if id == relation
    ));
}

#[test]
fn cont349_sparse_reader_seed_is_admitted_by_current_root_not_stale_leaf() {
    let (context, registry, left, right, _, _, _, runtime) = join_runtime_bundle(34_900);
    let cell = RuntimeRevisionCell::new(runtime);
    let first = cell.snapshot().unwrap();
    let source_leaf = first.relation_base_witness(left).unwrap();
    let first_seed = first.relation_scan_occurrence_seed(left).unwrap().unwrap();
    assert!(first_seed.shares_logical_order_root_with(source_leaf));
    for (epoch, value) in [(34_901, 3), (34_902, 4)] {
        let delta = RelationDelta {
            removed: vec![],
            inserted: vec![vec![Value::I64(value)]],
            result_type: RelExpr::Scan(right).typecheck(&context, &registry).unwrap(),
        };
        let mutations = [RevisionRelationMutation {
            relation: right,
            delta: &delta,
            object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }];
        let prepared = prepare_runtime_cell_revision(&cell, epoch, &mutations, &registry).unwrap();
        let _ = prepared.seal(&cell).unwrap().publish();
        let current = cell.snapshot().unwrap();
        assert_eq!(current.revision_id(), RevisionId::new(epoch));
        assert_eq!(
            current.relation_base_witness(left).unwrap().revision(),
            RevisionId::new(34_900)
        );
        let admitted = current
            .relation_scan_occurrence_seed(left)
            .unwrap()
            .unwrap();
        assert_eq!(admitted, first_seed);
        assert!(
            admitted.shares_logical_order_root_with(current.relation_base_witness(left).unwrap())
        );
    }
    assert_eq!(first.revision_id(), RevisionId::new(34_900));
}

#[test]
fn cont349_scan_seed_rejects_unadmitted_forged_catalog_epoch() {
    let (_, _, relation, _, mut root) = scan_runtime_bundle(34_910, 44_910, &[1, 1, 2]);
    assert!(
        root.relation_scan_occurrence_seed(relation)
            .unwrap()
            .is_some()
    );
    let forged = root
        .physical_direct_root()
        .forged_unadmitted_epoch_for_test307(RevisionId::new(34_911));
    root.cont334_replace_physical_for_test(forged);
    assert!(root.relation_scan_occurrence_seed(relation).is_err());
}

#[test]
fn cont350_gamma_bootstrap_requires_source_physical_value_parity() {
    let (context, registry, left, right, equivalence) = two_relation_context();
    let bindings = BTreeMap::from([
        (
            left,
            LayoutBinding {
                id: LayoutId(35_001),
                family: LayoutFamily::Columnar,
            },
        ),
        (
            right,
            LayoutBinding {
                id: LayoutId(35_002),
                family: LayoutFamily::Columnar,
            },
        ),
    ]);
    let anti_id = MaterializationId::new(35_001);
    let gamma_id = MaterializationId::new(35_002);
    let specs = [
        RuntimeMaterializationSpec {
            id: anti_id,
            query: RelExpr::AntiJoin {
                left: Box::new(RelExpr::Scan(left)),
                right: Box::new(RelExpr::Scan(right)),
                left_column: 0,
                right_column: 0,
                equivalence,
            },
        },
        RuntimeMaterializationSpec {
            id: gamma_id,
            query: RelExpr::Group {
                input: Box::new(RelExpr::JoinEq {
                    left: Box::new(RelExpr::Scan(left)),
                    right: Box::new(RelExpr::Scan(right)),
                    left_column: 0,
                    right_column: 0,
                    equivalence,
                }),
                group_columns: vec![],
                group_equivalences: vec![],
                aggregate: AggregateSpec::Count {
                    result_equivalence: equivalence,
                },
            },
        },
    ];
    let create = |left_values: &[i64]| {
        let mut model = kernel_model::FiniteModel::default();
        model.relations.insert(
            left,
            left_values.iter().map(|n| vec![Value::I64(*n)]).collect(),
        );
        model.relations.insert(right, vec![vec![Value::I64(1)]]);
        let revision = kernel_revision::Revision::build(
            RevisionId::new(35_000),
            &context,
            &registry,
            kernel_model::DatabaseState {
                model,
                ..kernel_model::DatabaseState::default()
            },
        )
        .unwrap();
        let mut physical = PhysicalStore::default();
        physical
            .install(
                left,
                bindings[&left],
                NativeRelation::typed_columnar(vec![NativeColumn::I64(
                    left_values.to_vec().into(),
                )])
                .unwrap(),
            )
            .unwrap();
        physical
            .install(
                right,
                bindings[&right],
                NativeRelation::typed_columnar(vec![NativeColumn::I64(vec![1].into())]).unwrap(),
            )
            .unwrap();
        RuntimeRevisionBundle::build_with_compiled_exact_i64_gamma_pairs(
            revision,
            physical,
            bindings.clone(),
            &specs,
            &registry,
        )
        .unwrap()
    };
    let mut actual = create(&[0, 1, 1]);
    actual
        .cont350_verify_gamma_bootstrap_for_test(&registry)
        .unwrap();
    let foreign = create(&[0, 2, 2]);
    actual.cont334_replace_physical_for_test(foreign.physical_direct_root_arc_for_test326());
    assert!(matches!(
        actual.cont350_verify_gamma_bootstrap_for_test(&registry),
        Err(PhysicalExecutionError::Query(
            kernel_query::RelQueryError::InconsistentIncrementalDelta
        )) | Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(_))
    ));
}

#[test]
fn cont378_checkpoint_epoch_bootstrap_without_full_revision_matches_canonical_physical() {
    let (_, registry, relation, _, root) = scan_runtime_bundle(37_800, 47_800, &[5, 5, 9]);
    let canonical = root
        .physical_direct_root()
        .relation(relation)
        .unwrap()
        .ordered()
        .unwrap();
    let dir = std::env::temp_dir().join(format!(
        "cfmd-cont378-native-checkpoint-{}-{}",
        std::process::id(),
        37_800,
    ));
    let _ = std::fs::remove_dir_all(&dir);
    let runtime = DurableRuntime::create(root, &dir, &registry).unwrap();
    runtime.checkpoint().unwrap();
    drop(runtime);
    let admitted = crate::runtime_impl::recover_verified_checkpoint_native378(&dir).unwrap();
    assert_eq!(admitted.root().revision(), RevisionId::new(37_800));
    assert_eq!(
        admitted
            .root()
            .relation(relation)
            .unwrap()
            .ordered()
            .unwrap(),
        canonical
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont378_checkpoint_epoch_bootstrap_preserves_bag_fifo_handles_after_commit() {
    let dir = durable_test_dir("cont378-native-carrier-bag-fifo");
    let (context, registry, relation, _layout, root) =
        scan_runtime_bundle(37_820, 47_820, &[2, 2, 7]);
    let runtime = DurableRuntime::create(root, &dir, &registry).unwrap();
    let delta = scan_delta(relation, &[11], &[2], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    runtime
        .commit_derived_relation_data(
            ClientTransactionId::new(37_821),
            &DerivedRelationTransitionRequest {
                source_revision: RevisionId::new(37_820),
                target_revision: RevisionId::new(37_821),
                mutations: &mutations,
            },
        )
        .unwrap();
    let before = runtime.snapshot().unwrap();
    let expected_handles = before
        .physical_direct_root()
        .relation(relation)
        .unwrap()
        .occurrence()
        .occurrence_handles_in_logical_order();
    let expected_rows = before
        .physical_direct_root()
        .relation(relation)
        .unwrap()
        .ordered()
        .unwrap();
    drop(before);
    runtime.checkpoint().unwrap();
    drop(runtime);
    let verified = crate::runtime_impl::recover_verified_checkpoint_native378(&dir).unwrap();
    let physical = verified.root().relation(relation).unwrap();
    assert_eq!(
        physical.occurrence().occurrence_handles_in_logical_order(),
        expected_handles
    );
    assert_eq!(physical.ordered().unwrap(), expected_rows);
    assert_eq!(physical.ordered().unwrap().len(), 3);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont378_native_provisional_root_does_not_accept_foreign_physical_rows() {
    let dir = durable_test_dir("cont378-native-foreign-physical");
    let (_, registry, relation, _, root) = scan_runtime_bundle(37_830, 47_830, &[2, 2, 7]);
    let runtime = DurableRuntime::create(root, &dir, &registry).unwrap();
    runtime.checkpoint().unwrap();
    drop(runtime);
    let envelope =
        kernel_durability::DurableRevisionStore::read_published_checkpoint_bootstrap378(&dir)
            .unwrap();
    let (_, _, _, _, foreign) = scan_runtime_bundle(37_830, 47_830, &[3, 3, 7]);
    let foreign_images = foreign
        .physical_direct_root()
        .durable_physical_images324()
        .unwrap();
    let provisional = crate::DirectRelationSetRoot::recover_provisional_checkpoint378(
        envelope.proposal(),
        envelope.recipes(),
        &foreign_images,
        envelope.registry(),
    )
    .unwrap();
    let reader = crate::runtime_impl::IssuedPhysicalCheckpoint372 {
        root: std::sync::Arc::clone(provisional.candidate()),
        semantic_context: envelope.proposal().semantic_context().clone(),
    };
    assert!(envelope.verify_source_native(&dir, &reader).is_err());
    assert_eq!(
        provisional
            .candidate()
            .relation(relation)
            .unwrap()
            .ordered()
            .unwrap()
            .len(),
        3
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont379_native_checkpoint_semantic_head_matches_full_oracle_without_full_recovery() {
    let dir = durable_test_dir("cont379-native-semantic-head");
    let (_, registry, relation, _, root) = scan_runtime_bundle(37_900, 47_900, &[2, 2, 7]);
    let runtime = DurableRuntime::create(root, &dir, &registry).unwrap();
    runtime.checkpoint().unwrap();
    let oracle = runtime.snapshot().unwrap();
    let expected_handles = oracle
        .physical_direct_root()
        .relation(relation)
        .unwrap()
        .occurrence()
        .occurrence_handles_in_logical_order();
    let expected_dense = oracle.revision().dense_entity_ids();
    let expected_rules = oracle.revision().model_rule_witnesses().clone();
    drop(oracle);
    drop(runtime);
    let native = crate::runtime_impl::recover_checkpoint_semantic_native379(&dir).unwrap();
    assert_eq!(native.semantic.id(), RevisionId::new(37_900));
    assert_eq!(native.semantic.model_rule_witnesses(), &expected_rules);
    assert_eq!(native.semantic.dense_entity_ids(), expected_dense);
    assert_eq!(native.physical.root().revision(), native.semantic.id());
    assert_eq!(
        native
            .physical
            .root()
            .relation(relation)
            .unwrap()
            .occurrence()
            .occurrence_handles_in_logical_order(),
        expected_handles
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont379_native_semantic_checkpoint_preserves_noncanonical_carrier_fifo_and_model_rules() {
    let dir = durable_test_dir("cont379-semantic-carrier-fifo");
    let (context, registry, relation, _, root) = scan_runtime_bundle(37_910, 47_910, &[1, 1, 2]);
    let runtime = DurableRuntime::create(root, &dir, &registry).unwrap();
    let delta = scan_delta(relation, &[5], &[1], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    runtime
        .commit_derived_relation_data(
            ClientTransactionId::new(37_911),
            &DerivedRelationTransitionRequest {
                source_revision: RevisionId::new(37_910),
                target_revision: RevisionId::new(37_911),
                mutations: &mutations,
            },
        )
        .unwrap();
    runtime.checkpoint().unwrap();
    let oracle = runtime.snapshot().unwrap();
    let expected_handles = oracle
        .physical_direct_root()
        .relation(relation)
        .unwrap()
        .occurrence()
        .occurrence_handles_in_logical_order();
    let expected_rules = oracle.revision().model_rule_witnesses().clone();
    let expected_extents = oracle.revision().dense_type_extents().clone();
    drop(oracle);
    drop(runtime);
    let native = crate::runtime_impl::recover_checkpoint_semantic_native379(&dir).unwrap();
    assert_eq!(native.semantic.model_rule_witnesses(), &expected_rules);
    assert_eq!(native.semantic.dense_type_extents(), &expected_extents);
    assert_eq!(
        native
            .physical
            .root()
            .relation(relation)
            .unwrap()
            .occurrence()
            .occurrence_handles_in_logical_order(),
        expected_handles
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont379_native_checkpoint_gamma_model_rule_matches_full_semantic_oracle() {
    let dir = durable_test_dir("cont379-native-gamma-model-rule");
    let (mut context, registry, relation) = planning_context();
    context
        .schema
        .add_model_rule(kernel_schema::ModelRuleExpr::RelationExactMeasure {
            constraint: kernel_schema::ExactMeasureConstraint::Range {
                measure: kernel_schema::ExactAggregateMeasureExpr::Count {
                    relation,
                    predicate: kernel_schema::SemanticRuleExpr::True,
                },
                range: kernel_schema::ExactAggregateRange::Count {
                    min: 3,
                    max: Some(3),
                },
            },
        })
        .unwrap();
    let binding = LayoutBinding {
        id: LayoutId(47_920),
        family: LayoutFamily::Columnar,
    };
    let mut model = kernel_model::FiniteModel::default();
    model.relations.insert(
        relation,
        vec![
            vec![Value::I64(1)],
            vec![Value::I64(1)],
            vec![Value::I64(2)],
        ],
    );
    let revision = kernel_revision::Revision::build(
        RevisionId::new(37_920),
        &context,
        &registry,
        kernel_model::DatabaseState {
            model,
            ..kernel_model::DatabaseState::default()
        },
    )
    .unwrap();
    let mut physical = PhysicalStore::default();
    physical
        .install(
            relation,
            binding,
            NativeRelation::typed_columnar(vec![NativeColumn::I64(vec![1, 1, 2].into())]).unwrap(),
        )
        .unwrap();
    let root = RuntimeRevisionBundle::build(
        revision,
        physical,
        BTreeMap::from([(relation, binding)]),
        &[RuntimeMaterializationSpec {
            id: test_materialization_id(),
            query: RelExpr::Scan(relation),
        }],
        &registry,
    )
    .unwrap();
    let runtime = DurableRuntime::create(root, &dir, &registry).unwrap();
    runtime.checkpoint().unwrap();
    let full = runtime
        .snapshot()
        .unwrap()
        .revision()
        .model_rule_witnesses()
        .clone();
    assert_eq!(full.len(), 1);
    drop(runtime);
    let native = crate::runtime_impl::recover_checkpoint_semantic_native379(&dir).unwrap();
    assert_eq!(native.semantic.model_rule_witnesses(), &full);
    assert_eq!(native.semantic.model_rule_witnesses().len(), 1);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont380_checkpoint_native_bundle_contains_materializations_without_full_revision() {
    let dir = durable_test_dir("cont380-native-root-and-materialization");
    let (_, registry, relation, _, root) = scan_runtime_bundle(38_000, 48_000, &[2, 2, 8]);
    let specs = [RuntimeMaterializationSpec {
        id: test_materialization_id(),
        query: RelExpr::Scan(relation),
    }];
    let runtime = DurableRuntime::create(root, &dir, &registry).unwrap();
    runtime.checkpoint().unwrap();
    let full = runtime.snapshot().unwrap();
    let expected = full
        .physical_direct_root()
        .relation(relation)
        .unwrap()
        .ordered()
        .unwrap();
    let full_materialization = full
        .materialization_state_source380(test_materialization_id())
        .unwrap()
        .clone();
    assert!(std::sync::Arc::ptr_eq(
        full_materialization.deferred_physical_leaf413().unwrap(),
        full.physical_direct_root().relation(relation).unwrap(),
    ));
    drop(full);
    drop(runtime);
    let native = crate::runtime_impl::recover_checkpoint_bundle_native380(&dir, &specs).unwrap();
    assert_eq!(native.revision_id(), RevisionId::new(38_000));
    assert_eq!(
        native
            .physical_direct_root()
            .relation(relation)
            .unwrap()
            .ordered()
            .unwrap(),
        expected
    );
    assert_eq!(
        native.materialization_state_source380(test_materialization_id()),
        Some(&full_materialization)
    );
    assert!(std::sync::Arc::ptr_eq(
        native.materialization_state_source380(test_materialization_id())
            .unwrap().deferred_physical_leaf413().unwrap(),
        native.physical_direct_root().relation(relation).unwrap(),
    ));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont380_native_replay_exact_carrier_wal_preserves_bag_fifo_and_views() {
    let dir = durable_test_dir("cont380-native-wal-replay");
    let (context, registry, relation, _, root) = scan_runtime_bundle(38_010, 48_010, &[1, 1, 4, 8]);
    let specs = [RuntimeMaterializationSpec {
        id: test_materialization_id(),
        query: RelExpr::Scan(relation),
    }];
    let runtime = DurableRuntime::create(root, &dir, &registry).unwrap();
    runtime.checkpoint().unwrap();
    for (target, removed, inserted) in [(38_011_u64, 1, 11), (38_012_u64, 1, 12)] {
        let delta = scan_delta(relation, &[inserted], &[removed], &context, &registry);
        let mutations = [RevisionRelationMutation {
            relation,
            delta: &delta,
            object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }];
        runtime
            .commit_derived_relation_data(
                ClientTransactionId::new(u128::from(target)),
                &DerivedRelationTransitionRequest {
                    source_revision: RevisionId::new(target - 1),
                    target_revision: RevisionId::new(target),
                    mutations: &mutations,
                },
            )
            .unwrap();
    }
    let full = runtime.snapshot().unwrap();
    let canonical_rows = full
        .physical_direct_root()
        .relation(relation)
        .unwrap()
        .ordered()
        .unwrap();
    let canonical_handles = full
        .physical_direct_root()
        .relation(relation)
        .unwrap()
        .occurrence()
        .occurrence_handles_in_logical_order();
    drop(full);
    drop(runtime);
    let checkpoint =
        crate::runtime_impl::recover_checkpoint_bundle_native380(&dir, &specs).unwrap();
    let (_store, scan) = kernel_durability::DurableRevisionStore::open(&dir).unwrap();
    assert_eq!(scan.committed().len(), 2);
    let native =
        crate::runtime_impl::replay_native_relation_wal380(checkpoint, &scan, &registry).unwrap();
    assert_eq!(native.revision_id(), RevisionId::new(38_012));
    assert_eq!(
        native
            .physical_direct_root()
            .relation(relation)
            .unwrap()
            .ordered()
            .unwrap(),
        canonical_rows
    );
    assert_eq!(
        native
            .physical_direct_root()
            .relation(relation)
            .unwrap()
            .occurrence()
            .occurrence_handles_in_logical_order(),
        canonical_handles
    );
    assert!(
        native
            .materialization_state_source380(test_materialization_id())
            .is_some()
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont381_native_wal_ledger_receipts_and_rowless_history_match_durable_head() {
    let dir = durable_test_dir("cont381-native-ledger-receipts");
    let (context, registry, relation, _, root) = scan_runtime_bundle(38_110, 48_110, &[1, 1, 4, 8]);
    let runtime = DurableRuntime::create(root, &dir, &registry).unwrap();
    runtime.checkpoint().unwrap();
    for (target, removed, inserted) in [(38_111_u64, 1, 11), (38_112_u64, 1, 12)] {
        let delta = scan_delta(relation, &[inserted], &[removed], &context, &registry);
        let mutations = [RevisionRelationMutation {
            relation,
            delta: &delta,
            object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }];
        runtime
            .commit_derived_relation_data(
                ClientTransactionId::new(u128::from(target)),
                &DerivedRelationTransitionRequest {
                    source_revision: RevisionId::new(target - 1),
                    target_revision: RevisionId::new(target),
                    mutations: &mutations,
                },
            )
            .unwrap();
    }
    let full = runtime.snapshot().unwrap();
    let rows = full
        .physical_direct_root()
        .relation(relation)
        .unwrap()
        .ordered()
        .unwrap();
    let handles = full
        .physical_direct_root()
        .relation(relation)
        .unwrap()
        .occurrence()
        .occurrence_handles_in_logical_order();
    drop(full);
    drop(runtime);
    let tail =
        kernel_durability::DurableRevisionStore::read_published_native_tail381(&dir).unwrap();
    assert_eq!(tail.scan().committed().len(), 2);
    for (index, item) in tail.scan().committed().iter().enumerate() {
        let receipt = tail.receipt(item.descriptor.target_revision).unwrap();
        assert_eq!(receipt.target_revision, item.descriptor.target_revision);
        assert_eq!(receipt.source_revision, item.descriptor.source_revision);
        assert_eq!(receipt.transaction_id, item.descriptor.transaction_id);
        assert!(receipt.validate_identity().is_ok());
        assert_eq!(
            receipt.target_revision,
            RevisionId::new(38_111 + index as u64)
        );
    }
    drop(tail);
    let native = crate::runtime_impl::recover_native_relation_bundle381(&dir).unwrap();
    assert_eq!(native.revision_id(), RevisionId::new(38_112));
    assert_eq!(
        native
            .physical_direct_root()
            .relation(relation)
            .unwrap()
            .ordered()
            .unwrap(),
        rows
    );
    assert_eq!(
        native
            .physical_direct_root()
            .relation(relation)
            .unwrap()
            .occurrence()
            .occurrence_handles_in_logical_order(),
        handles
    );
    assert_eq!(
        native.cont381_exact_effect_count(RevisionId::new(38_110)),
        2
    );
    assert!(
        native
            .materialization_state_source380(test_materialization_id())
            .is_some()
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont382_zero_net_wal_is_a_real_causal_epoch_with_rowless_replay() {
    let dir = durable_test_dir("cont382-zero-net-native-causal-epoch");
    let (_, registry, relation, _, root) = scan_runtime_bundle(38_210, 48_210, &[1, 1, 4]);
    let runtime = DurableRuntime::create(root, &dir, &registry).unwrap();
    runtime.checkpoint().unwrap();
    let rowless = runtime.into_rowless_authority().unwrap();
    rowless
        .commit_relation_data(
            ClientTransactionId::new(38_211),
            &[],
            RevisionId::new(38_211),
        )
        .unwrap();
    let snapshot = rowless.snapshot().unwrap();
    let rows = snapshot
        .physical_direct_root()
        .relation(relation)
        .unwrap()
        .ordered()
        .unwrap();
    assert_eq!(snapshot.revision_id(), RevisionId::new(38_211));
    drop(snapshot);
    drop(rowless);
    let published =
        kernel_durability::DurableRevisionStore::read_published_native_tail381(&dir).unwrap();
    assert_eq!(published.scan().committed().len(), 1);
    assert!(matches!(
        &published.scan().committed()[0].descriptor.change,
        kernel_durability::DurableRevisionChange::RelationData { carrier_effect: Some(effect), .. } if effect.is_empty()
    ));
    drop(published);
    let native = crate::runtime_impl::recover_native_relation_bundle381(&dir).unwrap();
    assert_eq!(native.revision_id(), RevisionId::new(38_211));
    assert_eq!(
        native
            .physical_direct_root()
            .relation(relation)
            .unwrap()
            .ordered()
            .unwrap(),
        rows
    );
    assert_eq!(
        native.cont381_exact_effect_count(RevisionId::new(38_210)),
        1
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont383_native_writable_reopen_repeated_commits_zero_net_and_fifo_history() {
    let dir = durable_test_dir("cont383-native-writable-multi-epoch");
    let (context, registry, relation, _, root) = scan_runtime_bundle(38_310, 48_310, &[1, 1, 4, 8]);
    let full = DurableRuntime::create(root, &dir, &registry).unwrap();
    full.checkpoint().unwrap();
    for (target, removed, inserted) in [(38_311_u64, 1, 11), (38_312, 1, 12)] {
        let delta = scan_delta(relation, &[inserted], &[removed], &context, &registry);
        let mutations = [RevisionRelationMutation {
            relation,
            delta: &delta,
            object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }];
        full.commit_derived_relation_data(
            ClientTransactionId::new(u128::from(target)),
            &DerivedRelationTransitionRequest {
                source_revision: RevisionId::new(target - 1),
                target_revision: RevisionId::new(target),
                mutations: &mutations,
            },
        )
        .unwrap();
    }
    let expected_pre_open = full.snapshot().unwrap();
    let expected_handles = expected_pre_open
        .physical_direct_root()
        .relation(relation)
        .unwrap()
        .occurrence()
        .occurrence_handles_in_logical_order();
    drop(expected_pre_open);
    drop(full);

    let native = DurableRuntime::open_rowless_authority(&dir).unwrap();
    assert!(native.checkpoint_payload_is_retired_for_test372());
    let pinned = native.snapshot().unwrap();
    assert_eq!(pinned.revision_id(), RevisionId::new(38_312));
    assert_eq!(
        pinned
            .physical_direct_root()
            .relation(relation)
            .unwrap()
            .occurrence()
            .occurrence_handles_in_logical_order(),
        expected_handles
    );
    assert_eq!(
        pinned.cont381_exact_effect_count(RevisionId::new(38_310)),
        2
    );
    drop(pinned);
    let delta = scan_delta(relation, &[14], &[4], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    native
        .commit_relation_data(
            ClientTransactionId::new(38_313),
            &mutations,
            RevisionId::new(38_313),
        )
        .unwrap();
    native
        .commit_relation_data(
            ClientTransactionId::new(38_314),
            &[],
            RevisionId::new(38_314),
        )
        .unwrap();
    let before_reopen = native.snapshot().unwrap();
    let target_handles = before_reopen
        .physical_direct_root()
        .relation(relation)
        .unwrap()
        .occurrence()
        .occurrence_handles_in_logical_order();
    let target_rows = before_reopen
        .physical_direct_root()
        .relation(relation)
        .unwrap()
        .ordered()
        .unwrap();
    assert_eq!(
        target_rows
            .into_iter()
            .map(|(_, row)| row)
            .collect::<Vec<_>>(),
        vec![
            vec![Value::I64(8)],
            vec![Value::I64(11)],
            vec![Value::I64(12)],
            vec![Value::I64(14)]
        ]
    );
    drop(before_reopen);
    drop(native);

    let reopened = DurableRuntime::open_rowless_authority(&dir).unwrap();
    let snapshot = reopened.snapshot().unwrap();
    assert_eq!(snapshot.revision_id(), RevisionId::new(38_314));
    assert_eq!(
        snapshot
            .physical_direct_root()
            .relation(relation)
            .unwrap()
            .occurrence()
            .occurrence_handles_in_logical_order(),
        target_handles
    );
    assert_eq!(
        snapshot.cont381_exact_effect_count(RevisionId::new(38_310)),
        4
    );
    drop(snapshot);
    let delta = scan_delta(relation, &[18], &[8], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    reopened
        .commit_relation_data(
            ClientTransactionId::new(38_315),
            &mutations,
            RevisionId::new(38_315),
        )
        .unwrap();
    drop(reopened);

    let last = DurableRuntime::open_rowless_authority(&dir).unwrap();
    let head = last.snapshot().unwrap();
    assert_eq!(head.revision_id(), RevisionId::new(38_315));
    assert_eq!(head.cont381_exact_effect_count(RevisionId::new(38_310)), 5);
    assert_eq!(
        head.physical_direct_root()
            .relation(relation)
            .unwrap()
            .ordered()
            .unwrap()
            .into_iter()
            .map(|(_, row)| row)
            .collect::<Vec<_>>(),
        vec![
            vec![Value::I64(11)],
            vec![Value::I64(12)],
            vec![Value::I64(14)],
            vec![Value::I64(18)]
        ]
    );
    drop(head);
    drop(last);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont384_consuming_live_full_head_after_wal_tail_preserves_carrier_birth_and_reopens() {
    let dir = durable_test_dir("cont384-consuming-full-with-tail");
    let (context, registry, relation, _, root) = scan_runtime_bundle(38_410, 48_410, &[1, 1, 4, 8]);
    let full = DurableRuntime::create(root, &dir, &registry).unwrap();
    full.checkpoint().unwrap();
    for (target, removed, inserted) in [(38_411_u64, 1, 11), (38_412, 1, 12)] {
        let delta = scan_delta(relation, &[inserted], &[removed], &context, &registry);
        let mutations = [RevisionRelationMutation {
            relation,
            delta: &delta,
            object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }];
        full.commit_derived_relation_data(
            ClientTransactionId::new(u128::from(target)),
            &DerivedRelationTransitionRequest {
                source_revision: RevisionId::new(target - 1),
                target_revision: RevisionId::new(target),
                mutations: &mutations,
            },
        )
        .unwrap();
    }
    let source = full.snapshot().unwrap();
    let expected = source
        .physical_direct_root()
        .relation(relation)
        .unwrap()
        .occurrence()
        .occurrence_handles_in_logical_order();
    drop(source);
    let rowless = full.into_rowless_authority().unwrap();
    assert!(
        rowless.checkpoint_payload_is_retired_for_test372(),
        "historical checkpoint rows must be retired against their own persisted epoch"
    );
    assert_eq!(
        rowless.snapshot().unwrap().revision_id(),
        RevisionId::new(38_412)
    );
    let delta = scan_delta(relation, &[14], &[4], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    rowless
        .commit_relation_data(
            ClientTransactionId::new(38_413),
            &mutations,
            RevisionId::new(38_413),
        )
        .unwrap();
    rowless
        .commit_relation_data(
            ClientTransactionId::new(38_414),
            &[],
            RevisionId::new(38_414),
        )
        .unwrap();
    let head = rowless.snapshot().unwrap();
    let handles = head
        .physical_direct_root()
        .relation(relation)
        .unwrap()
        .occurrence()
        .occurrence_handles_in_logical_order();
    assert_eq!(&handles[..3], &expected[1..4]);
    drop(head);
    drop(rowless);
    let reopened = DurableRuntime::open_rowless_authority(&dir).unwrap();
    let snapshot = reopened.snapshot().unwrap();
    assert_eq!(snapshot.revision_id(), RevisionId::new(38_414));
    assert_eq!(
        snapshot
            .physical_direct_root()
            .relation(relation)
            .unwrap()
            .occurrence()
            .occurrence_handles_in_logical_order(),
        handles
    );
    assert_eq!(
        snapshot.cont381_exact_effect_count(RevisionId::new(38_410)),
        4
    );
    drop(snapshot);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont384_live_origin_admission_rejects_foreign_handle_birth_and_gamma_coordinate() {
    let (_, registry, relation, _, bundle) = scan_runtime_bundle(38_430, 48_430, &[2, 2, 3]);
    let store =
        kernel_durability::DurableRevisionStore::create_volatile(bundle.revision(), &registry)
            .unwrap();
    let handle = bundle
        .physical_direct_root()
        .relation(relation)
        .unwrap()
        .occurrence()
        .occurrence_handles_in_logical_order()[0];
    let mut origins = std::collections::BTreeMap::new();
    let rows = std::collections::BTreeMap::new();
    origins.insert(
        relation,
        vec![kernel_durability::SourceNativeOccurrence {
            source_revision: RevisionId::new(38_431),
            handle,
            coordinates: Arc::from([]),
        }],
    );
    assert!(
        store
            .certify_live_carrier_origins384(&origins, &rows)
            .is_err(),
        "future birth is not a valid persisted source"
    );
    origins.get_mut(&relation).unwrap()[0].source_revision = RevisionId::new(38_430);
    origins.get_mut(&relation).unwrap()[0].handle = kernel_types::StableRowHandle {
        slot: usize::MAX,
        generation: 1,
    };
    assert!(
        store
            .certify_live_carrier_origins384(&origins, &rows)
            .is_err(),
        "checkpoint rank cannot be forged"
    );
    origins.get_mut(&relation).unwrap()[0].handle = handle;
    origins.get_mut(&relation).unwrap()[0].coordinates =
        Arc::from([kernel_model::CarrierSemanticCoordinate::new(
            sid(38_431),
            sid(38_432),
            &[1_u8][..],
        )]);
    assert!(
        store
            .certify_live_carrier_origins384(&origins, &rows)
            .is_err(),
        "Gamma coordinates cannot be invented for an old checkpoint occurrence"
    );
}

#[test]
fn cont386_native_wal_replay_retains_certified_causal_observation() {
    let dir = durable_test_dir("cont386-native-causal-observations");
    let (context, registry, relation, _, root) = scan_runtime_bundle(38_610, 48_610, &[1, 1, 4]);
    let full = DurableRuntime::create(root, &dir, &registry).unwrap();
    full.checkpoint().unwrap();
    let coordinate = crate::RuntimeHistoryCoordinate::CarrierPresence { carrier: relation };
    let guard =
        crate::RuntimeGuardObservationFootprint::new(RevisionId::new(38_610), [coordinate.clone()])
            .unwrap();
    let delta = scan_delta(relation, &[11], &[1], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    full.commit_derived_relation_data_guarded_with_dependencies(
        ClientTransactionId::new(38_611),
        &DerivedRelationTransitionRequest {
            source_revision: RevisionId::new(38_610),
            target_revision: RevisionId::new(38_611),
            mutations: &mutations,
        },
        None,
        Some(&guard),
    )
    .unwrap();
    drop(full);
    let tail =
        kernel_durability::DurableRevisionStore::read_published_native_tail381(&dir).unwrap();
    let receipt = tail.receipt(RevisionId::new(38_611)).unwrap();
    assert_eq!(receipt.intent.causal_observations().len(), 1);
    let expected_effect_id = receipt.id.0;
    drop(tail);
    let rowless = DurableRuntime::open_rowless_authority(&dir).unwrap();
    let native = rowless.snapshot().unwrap();
    assert_eq!(native.revision_id(), RevisionId::new(38_611));
    assert_eq!(
        native.cont381_exact_effect_count(RevisionId::new(38_610)),
        1
    );
    assert_eq!(
        native.cont386_causal_observation(&coordinate, RevisionId::new(38_611)),
        Some((expected_effect_id, None, 0))
    );
    assert_eq!(
        native
            .physical_direct_root()
            .relation(relation)
            .unwrap()
            .ordered()
            .unwrap()
            .into_iter()
            .map(|(_, row)| row)
            .collect::<Vec<_>>(),
        vec![
            vec![Value::I64(1)],
            vec![Value::I64(4)],
            vec![Value::I64(11)]
        ]
    );
    drop(native);
    drop(rowless);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont386_mixed_revision_with_identity_model_witness_replays_as_carrier_transition() {
    let dir = durable_test_dir("cont386-mixed-identity-model-carrier");
    let (context, registry, relation, _, root) = scan_runtime_bundle(38_620, 48_620, &[1, 1, 4]);
    let source = root.revision().clone();
    let mut state = source.state().clone();
    state.model.relations.insert(
        relation,
        vec![
            vec![Value::I64(1)],
            vec![Value::I64(4)],
            vec![Value::I64(7)],
        ],
    );
    let target =
        kernel_revision::Revision::build(RevisionId::new(38_621), &context, &registry, state)
            .unwrap();
    let model_delta = kernel_durability::DurableModelDelta::between(source.state(), target.state());
    assert!(model_delta.carriers.is_empty());
    assert!(model_delta.fields.is_empty());
    let delta = scan_delta(relation, &[7], &[1], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    let full = DurableRuntime::create(root, &dir, &registry).unwrap();
    full.checkpoint().unwrap();
    full.commit_mixed_revision(
        ClientTransactionId::new(38_621),
        &MixedRevisionTransitionRequest {
            source_revision: source.id(),
            target_revision: &target,
            mutations: &mutations,
            model_delta: &model_delta,
            certified_transition: None,
            registry: &registry,
        },
    )
    .unwrap();
    drop(full);
    let tail =
        kernel_durability::DurableRevisionStore::read_published_native_tail381(&dir).unwrap();
    assert!(matches!(
        &tail.scan().committed()[0].descriptor.change,
        kernel_durability::DurableRevisionChange::MixedRevision {
            carrier_effect: Some(_),
            ..
        }
    ));
    drop(tail);
    let native = DurableRuntime::open_rowless_authority(&dir).unwrap();
    let snapshot = native.snapshot().unwrap();
    assert_eq!(snapshot.revision_id(), target.id());
    assert_eq!(
        snapshot.rowless_revision().model_rule_witnesses(),
        target.model_rule_witnesses(),
    );
    assert_eq!(
        snapshot.rowless_revision().semantic_context(),
        target.semantic_context()
    );
    assert_eq!(snapshot.cont381_exact_effect_count(source.id()), 1);
    assert_eq!(
        snapshot
            .physical_direct_root()
            .relation(relation)
            .unwrap()
            .ordered()
            .unwrap()
            .into_iter()
            .map(|(_, row)| row)
            .collect::<Vec<_>>(),
        vec![
            vec![Value::I64(1)],
            vec![Value::I64(4)],
            vec![Value::I64(7)]
        ]
    );
    drop(snapshot);
    drop(native);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont388_birth_rank_projection_rejects_foreign_handle_future_epoch_and_missing_rank() {
    let (_, _, relation, _, root) = scan_runtime_bundle(38_801, 48_801, &[1, 1, 4, 9]);
    let physical = root.physical_direct_root_arc_for_checkpoint372();
    let handles = physical
        .relation(relation)
        .unwrap()
        .occurrence()
        .occurrence_handles_in_logical_order();
    let born = RevisionId::new(38_801);
    let occurrences = handles
        .iter()
        .copied()
        .map(|handle| kernel_durability::SourceNativeOccurrence {
            source_revision: born,
            handle,
            coordinates: Arc::from([]),
        })
        .collect::<Vec<_>>();
    let origins = std::collections::BTreeMap::from([(relation, occurrences.clone())]);
    let compact =
        crate::runtime_impl::CheckpointCarrierOrigins382::new(Arc::clone(&physical), origins)
            .unwrap();
    for handle in handles {
        assert_eq!(compact.origin(relation, handle), Some(born));
    }
    assert_eq!(std::mem::size_of::<RevisionId>(), 8);
    assert!(
        std::mem::size_of::<kernel_durability::SourceNativeOccurrence>()
            > std::mem::size_of::<RevisionId>()
    );

    let mut reordered = occurrences.clone();
    reordered.swap(0, 1);
    assert!(
        crate::runtime_impl::CheckpointCarrierOrigins382::new(
            Arc::clone(&physical),
            std::collections::BTreeMap::from([(relation, reordered)]),
        )
        .is_err()
    );

    let mut missing = occurrences.clone();
    missing.pop();
    assert!(
        crate::runtime_impl::CheckpointCarrierOrigins382::new(
            Arc::clone(&physical),
            std::collections::BTreeMap::from([(relation, missing)]),
        )
        .is_err()
    );

    let mut future = occurrences;
    future[0].source_revision = RevisionId::new(38_802);
    assert!(
        crate::runtime_impl::CheckpointCarrierOrigins382::new(
            physical,
            std::collections::BTreeMap::from([(relation, future)]),
        )
        .is_err()
    );
}

#[test]
fn cont388_compact_birth_index_sparse_and_uniform_are_handle_exact() {
    let values = (0..64).collect::<Vec<i64>>();
    let (_, _, relation, _, root) = scan_runtime_bundle(38_811, 48_811, &values);
    let physical = root.physical_direct_root_arc_for_checkpoint372();
    let handles = physical
        .relation(relation)
        .unwrap()
        .occurrence()
        .occurrence_handles_in_logical_order();
    let input = |births: &[RevisionId]| {
        std::collections::BTreeMap::from([(
            relation,
            handles
                .iter()
                .copied()
                .zip(births.iter().copied())
                .map(
                    |(handle, source_revision)| kernel_durability::SourceNativeOccurrence {
                        source_revision,
                        handle,
                        coordinates: Arc::from([]),
                    },
                )
                .collect(),
        )])
    };
    let early = RevisionId::new(38_810);
    let late = RevisionId::new(38_811);
    let all_early = vec![early; handles.len()];
    let runs = crate::runtime_impl::CheckpointCarrierOrigins382::new(
        Arc::clone(&physical),
        input(&all_early),
    )
    .unwrap();
    assert_eq!(
        runs.retained_birth_bytes388(),
        std::mem::size_of::<RevisionId>()
    );
    let alternating = (0..handles.len())
        .map(|rank| if rank % 2 == 0 { early } else { late })
        .collect::<Vec<_>>();
    let dense =
        crate::runtime_impl::CheckpointCarrierOrigins382::new(physical, input(&alternating))
            .unwrap();
    assert_eq!(
        dense.retained_birth_bytes388(),
        std::mem::size_of::<RevisionId>() + (handles.len() / 2) * std::mem::size_of::<(kernel_types::StableRowHandle, RevisionId)>()
    );
    for (rank, handle) in handles.iter().copied().enumerate() {
        assert_eq!(runs.origin(relation, handle), Some(early));
        assert_eq!(dense.origin(relation, handle), Some(alternating[rank]));
    }
}

#[test]
fn cont389_source_admitted_lineage_rejects_forged_proposal_and_foreign_root() {
    let dir = durable_test_dir("cont389-certified-lineage");
    let (context, registry, relation, _, root) = scan_runtime_bundle(38_901, 48_901, &[2, 2, 7]);
    let runtime = DurableRuntime::create(root, &dir, &registry).unwrap();
    let delta = scan_delta(relation, &[8], &[2], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    runtime
        .commit_derived_relation_data(
            ClientTransactionId::new(38_902),
            &DerivedRelationTransitionRequest {
                source_revision: RevisionId::new(38_901),
                target_revision: RevisionId::new(38_902),
                mutations: &mutations,
            },
        )
        .unwrap();
    runtime.checkpoint().unwrap();
    drop(runtime);

    let open = || {
        let envelope =
            kernel_durability::DurableRevisionStore::read_published_checkpoint_bootstrap378(&dir)
                .unwrap();
        let provisional = crate::DirectRelationSetRoot::recover_provisional_checkpoint378(
            envelope.proposal(),
            envelope.recipes(),
            &envelope.physical().relations,
            envelope.registry(),
        )
        .unwrap();
        let issued = crate::runtime_impl::IssuedPhysicalCheckpoint372 {
            root: Arc::clone(provisional.candidate()),
            semantic_context: envelope.proposal().semantic_context().clone(),
        };
        let scanned = envelope.verify_source_native(&dir, &issued).unwrap();
        (provisional, scanned, envelope.into_provenance389())
    };

    let (provisional, scanned, mut forged) = open();
    forged.insert(
        relation,
        vec![kernel_durability::SourceNativeOccurrence {
            source_revision: RevisionId::new(38_901),
            handle: kernel_types::StableRowHandle {
                slot: usize::MAX,
                generation: 0,
            },
            coordinates: Arc::from([]),
        }],
    );
    assert!(
        provisional
            .admit_native_scan_with_provenance382(scanned, forged)
            .is_err()
    );

    let (provisional, mut scanned, proposal) = open();
    scanned.provenance.get_mut(&relation).unwrap()[0].coordinates =
        Arc::from([kernel_model::CarrierSemanticCoordinate::new(
            sid(389_010),
            sid(389_011),
            vec![17],
        )]);
    assert!(
        provisional
            .admit_native_scan_with_provenance382(scanned, proposal)
            .is_err()
    );

    let (provisional, mut scanned, mut proposal) = open();
    let future = RevisionId::new(38_903);
    scanned.provenance.get_mut(&relation).unwrap()[0].source_revision = future;
    proposal.get_mut(&relation).unwrap()[0].source_revision = future;
    assert!(
        provisional
            .admit_native_scan_with_provenance382(scanned, proposal)
            .is_err()
    );

    let (provisional, scanned, proposal) = open();
    let (physical, lineage) = provisional
        .admit_native_scan_with_provenance382(scanned, proposal)
        .unwrap();
    let foreign = crate::runtime_impl::recover_verified_checkpoint_native378(&dir).unwrap();
    assert!(lineage.into_births_for_root(foreign.root()).is_err());
    assert_eq!(physical.root().revision(), RevisionId::new(38_902));

    let (provisional, scanned, proposal) = open();
    let (physical, lineage) = provisional
        .admit_native_scan_with_provenance382(scanned, proposal)
        .unwrap();
    let births = lineage.into_births_for_root(physical.root()).unwrap();
    assert!(
        births
            .values()
            .all(|v| v.iter().all(|birth| *birth <= physical.root().revision()))
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont392_native_full_replacement_then_carrier_replay_uses_verified_physical_source() {
    let dir = durable_test_dir("cont392-full-native-carrier");
    let (context, registry, relation, _layout, root) =
        scan_runtime_bundle(38_920, 38_921, &[1, 2, 2]);
    let mut state = root.revision().state().clone();
    state.model.relations.insert(
        relation,
        vec![
            vec![Value::I64(9)],
            vec![Value::I64(9)],
            vec![Value::I64(10)],
        ],
    );
    let target =
        kernel_revision::Revision::build(RevisionId::new(38_922), &context, &registry, state)
            .unwrap();
    let full = DurableRuntime::create(root, &dir, &registry).unwrap();
    full.checkpoint().unwrap();
    full.replace_revision(
        ClientTransactionId::new(38_922),
        &FullRevisionTransitionRequest {
            target_revision: &target,
            registry: &registry,
        },
    )
    .unwrap();
    let delta = scan_delta(relation, &[11], &[9], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    full.commit_derived_relation_data(
        ClientTransactionId::new(38_923),
        &DerivedRelationTransitionRequest {
            source_revision: RevisionId::new(38_922),
            target_revision: RevisionId::new(38_923),
            mutations: &mutations,
        },
    )
    .unwrap();
    let before = full.snapshot().unwrap();
    let expected_handles = before
        .physical_direct_root()
        .relation(relation)
        .unwrap()
        .occurrence()
        .occurrence_handles_in_logical_order();
    drop(before);
    drop(full);
    // A WAL payload by itself cannot issue physical/causal admission.
    let preliminary =
        kernel_durability::DurableRevisionStore::read_published_native_tail381(&dir).unwrap();
    let specs = preliminary
        .materializations()
        .iter()
        .map(|spec| RuntimeMaterializationSpec {
            id: spec.id,
            query: spec.query.clone(),
        })
        .collect::<Vec<_>>();
    drop(preliminary);
    let checkpoint =
        crate::runtime_impl::recover_checkpoint_bundle_native380(&dir, &specs).unwrap();
    let independently_certified =
        kernel_durability::DurableRevisionStore::read_published_native_tail381(&dir).unwrap();
    assert!(
        crate::runtime_impl::replay_native_relation_wal380(
            checkpoint,
            independently_certified.scan(),
            independently_certified.registry(),
        )
        .is_err()
    );
    drop(independently_certified);
    let native = DurableRuntime::open_rowless_authority(&dir).unwrap();
    let snapshot = native.snapshot().unwrap();
    assert_eq!(snapshot.revision_id(), RevisionId::new(38_923));
    assert_eq!(
        snapshot
            .physical_direct_root()
            .relation(relation)
            .unwrap()
            .occurrence()
            .occurrence_handles_in_logical_order(),
        expected_handles,
    );
    drop(snapshot);
    drop(native);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont392_native_full_replacement_rebinds_canonical_materializations() {
    let dir = durable_test_dir("cont392-full-materialization-native");
    let (context, registry, relation, _layout, root) =
        scan_runtime_bundle(38_930, 38_931, &[1, 2, 3]);
    let target = kernel_revision::Revision::build(
        RevisionId::new(38_932),
        &context,
        &registry,
        root.revision().state().clone(),
    )
    .unwrap();
    let desired = [RuntimeMaterializationSpec {
        id: MaterializationId::new(38_933),
        query: RelExpr::Scan(relation),
    }];
    let full = DurableRuntime::create(root, &dir, &registry).unwrap();
    full.checkpoint().unwrap();
    full.replace_revision_and_materializations(
        ClientTransactionId::new(38_932),
        &RevisionAndMaterializationsTransitionRequest {
            target_revision: &target,
            materializations: &desired,
            registry: &registry,
        },
    )
    .unwrap();
    drop(full);
    let native = DurableRuntime::open_rowless_authority(&dir).unwrap();
    let snapshot = native.snapshot().unwrap();
    assert_eq!(snapshot.revision_id(), target.id());
    assert!(
        snapshot
            .root()
            .materialization(test_materialization_id())
            .is_none()
    );
    assert!(snapshot.root().materialization(desired[0].id).is_some());
    assert_eq!(snapshot.root().materializations().len(), 1);
    drop(snapshot);
    drop(native);
    let (store, scan) = DurableRevisionStore::open(&dir).unwrap();
    assert_eq!(scan.durable_revision(), target.id());
    assert_eq!(store.materialization_specs().len(), 1);
    assert_eq!(store.materialization_specs()[0].id, desired[0].id);
    drop(store);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont392_full_replacement_rebinds_schema_and_allows_native_rowless_write() {
    let dir = durable_test_dir("cont392-full-schema-native");
    let (context, registry, relation, _layout, root) =
        scan_runtime_bundle(38_940, 38_941, &[1, 2, 2]);
    let mut next_context = context.clone();
    next_context.schema.revision = SchemaRevisionId::new(38_942);
    let target = kernel_revision::Revision::build(
        RevisionId::new(38_942),
        &next_context,
        &registry,
        root.revision().state().clone(),
    )
    .unwrap();
    let full = DurableRuntime::create(root, &dir, &registry).unwrap();
    full.checkpoint().unwrap();
    full.replace_revision(
        ClientTransactionId::new(38_942),
        &FullRevisionTransitionRequest {
            target_revision: &target,
            registry: &registry,
        },
    )
    .unwrap();
    drop(full);
    let native = DurableRuntime::open_rowless_authority(&dir).unwrap();
    let snapshot = native.snapshot().unwrap();
    assert_eq!(snapshot.revision_id(), target.id());
    assert_eq!(
        snapshot.rowless_revision().semantic_context(),
        &next_context
    );
    drop(snapshot);
    let delta = scan_delta(relation, &[3], &[1], &next_context, &registry);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    native
        .commit_relation_data(
            ClientTransactionId::new(38_943),
            &mutations,
            RevisionId::new(38_943),
        )
        .unwrap();
    drop(native);
    let reopened = DurableRuntime::open_rowless_authority(&dir).unwrap();
    let pinned = reopened.snapshot().unwrap();
    assert_eq!(pinned.revision_id(), RevisionId::new(38_943));
    assert_eq!(pinned.rowless_revision().semantic_context(), &next_context);
    drop(pinned);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont394_source_epoch_relational_capsules_reopen_with_physical_forest() {
    let dir = durable_test_dir("cont394-source-epoch-relational-capsules");
    let (context, registry, relation, _, root) = scan_runtime_bundle(39_410, 49_410, &[1, 1, 4]);
    let full = DurableRuntime::create(root, &dir, &registry).unwrap();
    full.checkpoint().unwrap();
    let query = RelExpr::Distinct {
        input: Box::new(RelExpr::Scan(relation)),
        column_equivalences: vec![sid(101)],
    };
    let source = full.snapshot().unwrap();
    let mut maintained = MaterializedRelPlanState::build(
        &query,
        &source.revision().state().model,
        &context,
        &registry,
    )
    .unwrap();
    maintained.bind_revision(RevisionId::new(39_410)).unwrap();
    let original = kernel_query::RelCausalCapsule::capture(&maintained).unwrap();
    let observation = RuntimeRelationalCausalObservation {
        observation_id: 7,
        observed_revision: RevisionId::new(39_410),
        intent_prefix: kernel_durability::DurableIntentPrefix::empty(),
        capsule: original.clone(),
        plan_factor_count_proof700: None,
            multi_root_count_proof703: None,
            mixed_count_sum_proof707: None,
            forest_cohort_receipt732: None,
    };
    drop(source);
    let delta = scan_delta(relation, &[11], &[1], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    full.commit_derived_relation_data_guarded_with_dependencies_and_relational_observations(
        ClientTransactionId::new(39_411),
        &DerivedRelationTransitionRequest {
            source_revision: RevisionId::new(39_410),
            target_revision: RevisionId::new(39_411),
            mutations: &mutations,
        },
        None,
        None,
        &[observation],
    )
    .unwrap();
    drop(full);
    let receipt = kernel_durability::DurableRevisionStore::read_published_native_tail381(&dir)
        .unwrap()
        .receipt(RevisionId::new(39_411))
        .unwrap()
        .clone();
    let reopened = DurableRuntime::open_rowless_authority(&dir).unwrap();
    let snapshot = reopened.snapshot().unwrap();
    let reconstructed = snapshot
        .cont394_relational_capsule(receipt.id.0, 7)
        .expect("replayed relational capsule indexed by durable effect and observation");
    assert_eq!(reconstructed.revision(), RevisionId::new(39_410));
    assert_eq!(reconstructed.query(), &query);
    let future = scan_delta(relation, &[], &[1], &context, &registry);
    let effects = BTreeMap::from([(relation, future)]);
    assert_eq!(
        reconstructed
            .impact_relation_deltas(&effects, &context, &registry)
            .unwrap(),
        original
            .impact_relation_deltas(&effects, &context, &registry)
            .unwrap(),
    );
    drop(snapshot);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont394_prefixed_causal_observation_rebuilds_without_base_row_catalog() {
    let dir = durable_test_dir("cont394-prefixed-relational-capsule");
    let (context, registry, relation, _, root) = scan_runtime_bundle(39_420, 49_420, &[1, 1, 4]);
    let full = DurableRuntime::create(root, &dir, &registry).unwrap();
    full.checkpoint().unwrap();
    let query = RelExpr::Distinct {
        input: Box::new(RelExpr::Scan(relation)),
        column_equivalences: vec![sid(101)],
    };
    let source = full.snapshot().unwrap();
    let mut maintained = MaterializedRelPlanState::build(
        &query,
        &source.revision().state().model,
        &context,
        &registry,
    )
    .unwrap();
    maintained.bind_revision(RevisionId::new(39_420)).unwrap();
    let prefix_delta = scan_delta(relation, &[7], &[], &context, &registry);
    let (prefixed, _) = maintained
        .candidate_from_relation_deltas_for_revision(
            RevisionId::new(39_421),
            &BTreeMap::from([(relation, prefix_delta)]),
            &context,
            &registry,
        )
        .unwrap();
    let original = kernel_query::RelCausalCapsule::capture(&prefixed).unwrap();
    let observations = [
        RuntimeRelationalCausalObservation {
            observation_id: 0,
            observed_revision: RevisionId::new(39_420),
            intent_prefix: kernel_durability::DurableIntentPrefix::empty(),
            capsule: kernel_query::RelCausalCapsule::capture(&maintained).unwrap(),
            plan_factor_count_proof700: None,
            multi_root_count_proof703: None,
            mixed_count_sum_proof707: None,
            forest_cohort_receipt732: None,
        },
        RuntimeRelationalCausalObservation {
            observation_id: 1,
            observed_revision: RevisionId::new(39_420),
            intent_prefix: kernel_durability::DurableIntentPrefix::empty().append(vec![
                kernel_durability::DurableRelationMutation {
                    relation,
                    inserted: vec![vec![Value::I64(7)]],
                    removed: Vec::new(),
                    object_field_writes: Vec::new(),
                    authorization: kernel_durability::DurableRelationAuthorization::default(),
                },
            ]),
            capsule: original.clone(),
            plan_factor_count_proof700: None,
            multi_root_count_proof703: None,
            mixed_count_sum_proof707: None,
            forest_cohort_receipt732: None,
        },
    ];
    drop(source);
    let delta = scan_delta(relation, &[11], &[1], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    full.commit_derived_relation_data_guarded_with_dependencies_and_relational_observations(
        ClientTransactionId::new(39_421),
        &DerivedRelationTransitionRequest {
            source_revision: RevisionId::new(39_420),
            target_revision: RevisionId::new(39_421),
            mutations: &mutations,
        },
        None,
        None,
        &observations,
    )
    .unwrap();
    drop(full);
    let tail =
        kernel_durability::DurableRevisionStore::read_published_native_tail381(&dir).unwrap();
    let effect_id = tail.receipt(RevisionId::new(39_421)).unwrap().id.0;
    drop(tail);
    let rowless = DurableRuntime::open_rowless_authority(&dir).unwrap();
    let snapshot = rowless.snapshot().unwrap();
    let plain = snapshot.cont394_relational_capsule(effect_id, 0).unwrap();
    let restored = snapshot.cont394_relational_capsule(effect_id, 1).unwrap();
    assert_eq!(plain.revision(), RevisionId::new(39_420));
    assert_eq!(restored.revision(), RevisionId::new(39_421));
    let future = scan_delta(relation, &[], &[7], &context, &registry);
    let effects = BTreeMap::from([(relation, future)]);
    assert_eq!(
        restored
            .impact_relation_deltas(&effects, &context, &registry)
            .unwrap(),
        original
            .impact_relation_deltas(&effects, &context, &registry)
            .unwrap(),
    );
    drop(snapshot);
    drop(rowless);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont394_historical_causal_source_requires_own_epoch_authority() {
    let (_context, registry, relation, _, root) = scan_runtime_bundle(39_430, 49_430, &[1, 4]);
    let rowless = root.into_source_certified_rowless_root(&registry).unwrap();
    let observation = kernel_durability::DurableRelationalCausalObservation {
        observation_id: 0,
        observed_revision: RevisionId::new(39_429),
        intent_prefix: kernel_durability::DurableIntentPrefix::empty(),
        source_transition_epoch: None,
        plan_factor_count_commitment700: None,
            multi_root_count_receipt703: None,
            mixed_count_sum_receipt707: None,
            forest_cohort_receipt732: None,
        query: RelExpr::Scan(relation),
    };
    assert!(rowless.cont394_rejects_historical_source(observation, &registry));
}
#[test]
fn cont594_historical_capsule_rewinds_unaffected_wal_epoch_without_row_reconstruction() {
    let dir = durable_test_dir("cont594-historical-unaffected-epoch");
    let (context, registry, relation, _, root) =
        scan_runtime_bundle(59_410, 59_411, &[1, 1, 4]);
    let runtime = DurableRuntime::create(root, &dir, &registry).unwrap();
    runtime.checkpoint().unwrap();
    let query = RelExpr::Distinct {
        input: Box::new(RelExpr::Scan(relation)),
        column_equivalences: vec![sid(101)],
    };
    let source = runtime.snapshot().unwrap();
    let mut state = MaterializedRelPlanState::build(
        &query, &source.revision().state().model, &context, &registry,
    ).unwrap();
    state.bind_revision(RevisionId::new(59_410)).unwrap();
    let original = kernel_query::RelCausalCapsule::capture(&state).unwrap();
    drop(source);
    runtime.commit_derived_relation_data(
        ClientTransactionId::new(59_411),
        &DerivedRelationTransitionRequest {
            source_revision: RevisionId::new(59_410),
            target_revision: RevisionId::new(59_411),
            mutations: &[],
        },
    ).unwrap();
    let change = scan_delta(relation, &[11], &[4], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &change,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    runtime.commit_derived_relation_data_guarded_with_dependencies_and_relational_observations(
        ClientTransactionId::new(59_412),
        &DerivedRelationTransitionRequest {
            source_revision: RevisionId::new(59_411),
            target_revision: RevisionId::new(59_412),
            mutations: &mutations,
        },
        None,
        None,
        &[RuntimeRelationalCausalObservation {
            observation_id: 594,
            observed_revision: RevisionId::new(59_410),
            intent_prefix: kernel_durability::DurableIntentPrefix::empty(),
            capsule: original.clone(),
            plan_factor_count_proof700: None,
            multi_root_count_proof703: None,
            mixed_count_sum_proof707: None,
            forest_cohort_receipt732: None,
        }],
    ).unwrap();
    drop(runtime);
    let certified = kernel_durability::DurableRevisionStore::read_published_native_tail381(&dir).unwrap();
    let receipt = certified.receipt(RevisionId::new(59_412)).unwrap();
    let effect_id = receipt.id.0;
    drop(certified);
    let reopened = DurableRuntime::open_rowless_authority(&dir).unwrap();
    let snapshot = reopened.snapshot().unwrap();
    let restored = snapshot.cont394_relational_capsule(effect_id, 594).unwrap();
    assert_eq!(restored.revision(), RevisionId::new(59_410));
    let future = BTreeMap::from([(
        relation,
        scan_delta(relation, &[], &[1], &context, &registry),
    )]);
    assert_eq!(
        restored.impact_relation_deltas(&future, &context, &registry).unwrap(),
        original.impact_relation_deltas(&future, &context, &registry).unwrap(),
    );
    drop(snapshot);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont594_single_file_plain_aes_historical_unaffected_epoch() {
    for encrypted in [false, true] {
        let path = durable_test_dir(if encrypted {
            "cont594-unaffected-epoch-aes"
        } else {
            "cont594-unaffected-epoch-plain"
        }).with_extension("cfmd");
        let encryption = if encrypted {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x94; 32]).unwrap(),
            )
        } else {
            kernel_durability::StorageEncryption::None
        };
        let (context, registry, relation, _, root) =
            scan_runtime_bundle(59_420, 59_421, &[1, 1, 4]);
        let storage = RuntimeStorageOptions::new(RuntimeDurabilityBackend::SingleFile)
            .with_encryption(encryption.clone());
        let runtime = DurableRuntime::create_with_storage_options(
            root, &path, &registry, &storage,
        ).unwrap();
        runtime.checkpoint().unwrap();
        let query = RelExpr::Distinct {
            input: Box::new(RelExpr::Scan(relation)),
            column_equivalences: vec![sid(101)],
        };
        let source = runtime.snapshot().unwrap();
        let mut state = MaterializedRelPlanState::build(
            &query, &source.revision().state().model, &context, &registry,
        ).unwrap();
        state.bind_revision(RevisionId::new(59_420)).unwrap();
        let original = kernel_query::RelCausalCapsule::capture(&state).unwrap();
        drop(source);
        runtime.commit_derived_relation_data(
            ClientTransactionId::new(59_421),
            &DerivedRelationTransitionRequest {
                source_revision: RevisionId::new(59_420),
                target_revision: RevisionId::new(59_421),
                mutations: &[],
            },
        ).unwrap();
        let delta = scan_delta(relation, &[11], &[4], &context, &registry);
        runtime.commit_derived_relation_data_guarded_with_dependencies_and_relational_observations(
            ClientTransactionId::new(59_422),
            &DerivedRelationTransitionRequest {
                source_revision: RevisionId::new(59_421),
                target_revision: RevisionId::new(59_422),
                mutations: &[RevisionRelationMutation {
                    relation,
                    delta: &delta,
                    object_field_writes: &[],
                    authorization: kernel_durability::DurableRelationAuthorization::default(),
                }],
            },
            None,
            None,
            &[RuntimeRelationalCausalObservation {
                observation_id: 595,
                observed_revision: RevisionId::new(59_420),
                intent_prefix: kernel_durability::DurableIntentPrefix::empty(),
                capsule: original.clone(),
                plan_factor_count_proof700: None,
            multi_root_count_proof703: None,
            mixed_count_sum_proof707: None,
            forest_cohort_receipt732: None,
            }],
        ).unwrap();
        drop(runtime);
        let (mut durable, scan) =
            kernel_durability::DurableRevisionStore::open_single_file_with_encryption(
                &path, &encryption,
            ).unwrap();
        let evidence = durable.certify_single_file_native_tail557(&scan).unwrap();
        let effect_id = kernel_durability::PublishedNativeReplayEvidence557::receipt(
            &evidence, RevisionId::new(59_422),
        ).unwrap().id.0;
        drop(durable);
        let reopened = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>
            ::open_single_file_rowless_authority558(&path, &encryption).unwrap();
        let snapshot = reopened.snapshot().unwrap();
        let restored = snapshot.cont394_relational_capsule(effect_id, 595).unwrap();
        assert_eq!(restored.revision(), RevisionId::new(59_420));
        let future = BTreeMap::from([(
            relation, scan_delta(relation, &[], &[1], &context, &registry),
        )]);
        assert_eq!(
            restored.impact_relation_deltas(&future, &context, &registry).unwrap(),
            original.impact_relation_deltas(&future, &context, &registry).unwrap(),
        );
        drop(snapshot);
        drop(reopened);
        std::fs::remove_file(path).unwrap();
    }
}

#[test]
fn cont395_historical_bag_capsule_rewinds_receipt_bound_wal_epochs() {
    let dir = durable_test_dir("cont395-historical-bag-capsule");
    let (context, registry, relation, _, root) = scan_runtime_bundle(39_500, 49_500, &[1, 1, 4]);
    let full = DurableRuntime::create(root, &dir, &registry).unwrap();
    full.checkpoint().unwrap();
    let query = RelExpr::Distinct {
        input: Box::new(RelExpr::Scan(relation)),
        column_equivalences: vec![sid(101)],
    };
    let first = full.snapshot().unwrap();
    let mut old_plan = MaterializedRelPlanState::build(
        &query,
        &first.revision().state().model,
        &context,
        &registry,
    )
    .unwrap();
    old_plan.bind_revision(RevisionId::new(39_500)).unwrap();
    let old_capsule = kernel_query::RelCausalCapsule::capture(&old_plan).unwrap();
    drop(first);

    let first_delta = scan_delta(relation, &[4], &[1], &context, &registry);
    full.commit_derived_relation_data_guarded_with_dependencies_and_relational_observations(
        ClientTransactionId::new(39_501),
        &DerivedRelationTransitionRequest {
            source_revision: RevisionId::new(39_500),
            target_revision: RevisionId::new(39_501),
            mutations: &[RevisionRelationMutation {
                relation,
                delta: &first_delta,
                object_field_writes: &[],
                authorization: kernel_durability::DurableRelationAuthorization::default(),
            }],
        },
        None,
        None,
        &[],
    )
    .unwrap();

    let middle = full.snapshot().unwrap();
    let mut middle_plan = MaterializedRelPlanState::build(
        &query,
        &middle.revision().state().model,
        &context,
        &registry,
    )
    .unwrap();
    middle_plan.bind_revision(RevisionId::new(39_501)).unwrap();
    let middle_capsule = kernel_query::RelCausalCapsule::capture(&middle_plan).unwrap();
    drop(middle);
    let middle_observed = RuntimeRelationalCausalObservation {
        observation_id: 18,
        observed_revision: RevisionId::new(39_501),
        intent_prefix: kernel_durability::DurableIntentPrefix::empty(),
        capsule: middle_capsule.clone(),
        plan_factor_count_proof700: None,
            multi_root_count_proof703: None,
            mixed_count_sum_proof707: None,
            forest_cohort_receipt732: None,
    };
    let observed = RuntimeRelationalCausalObservation {
        observation_id: 17,
        observed_revision: RevisionId::new(39_500),
        intent_prefix: kernel_durability::DurableIntentPrefix::empty(),
        capsule: old_capsule.clone(),
        plan_factor_count_proof700: None,
            multi_root_count_proof703: None,
            mixed_count_sum_proof707: None,
            forest_cohort_receipt732: None,
    };
    let second_delta = scan_delta(relation, &[11], &[4], &context, &registry);
    full.commit_derived_relation_data_guarded_with_dependencies_and_relational_observations(
        ClientTransactionId::new(39_502),
        &DerivedRelationTransitionRequest {
            source_revision: RevisionId::new(39_501),
            target_revision: RevisionId::new(39_502),
            mutations: &[RevisionRelationMutation {
                relation,
                delta: &second_delta,
                object_field_writes: &[],
                authorization: kernel_durability::DurableRelationAuthorization::default(),
            }],
        },
        None,
        None,
        &[observed, middle_observed],
    )
    .unwrap();
    drop(full);
    let tail =
        kernel_durability::DurableRevisionStore::read_published_native_tail381(&dir).unwrap();
    let effect_id = tail.receipt(RevisionId::new(39_502)).unwrap().id.0;
    drop(tail);
    let reopened = DurableRuntime::open_rowless_authority(&dir).unwrap();
    let snapshot = reopened.snapshot().unwrap();
    let restored = snapshot.cont394_relational_capsule(effect_id, 17).unwrap();
    assert_eq!(restored.revision(), RevisionId::new(39_500));
    let restored_middle = snapshot.cont394_relational_capsule(effect_id, 18).unwrap();
    assert_eq!(restored_middle.revision(), RevisionId::new(39_501));
    let remove_one = BTreeMap::from([(
        relation,
        scan_delta(relation, &[], &[1], &context, &registry),
    )]);
    assert_eq!(
        restored
            .impact_relation_deltas(&remove_one, &context, &registry)
            .unwrap(),
        old_capsule
            .impact_relation_deltas(&remove_one, &context, &registry)
            .unwrap(),
    );
    assert_eq!(
        restored_middle
            .impact_relation_deltas(&remove_one, &context, &registry)
            .unwrap(),
        middle_capsule
            .impact_relation_deltas(&remove_one, &context, &registry)
            .unwrap(),
    );
    assert_ne!(
        restored
            .impact_relation_deltas(&remove_one, &context, &registry)
            .unwrap(),
        restored_middle
            .impact_relation_deltas(&remove_one, &context, &registry)
            .unwrap(),
    );
    drop(reopened);
    let independently_certified =
        kernel_durability::DurableRevisionStore::read_published_native_tail381(&dir).unwrap();
    let unavailable = kernel_durability::DurableRelationalCausalObservation {
        observation_id: 19,
        observed_revision: RevisionId::new(39_499),
        intent_prefix: kernel_durability::DurableIntentPrefix::empty(),
        source_transition_epoch: None,
        plan_factor_count_commitment700: None,
            multi_root_count_receipt703: None,
            mixed_count_sum_receipt707: None,
            forest_cohort_receipt732: None,
        query: query.clone(),
    };
    assert!(snapshot.root().cont395_rejects_unadmitted_epoch(
        unavailable,
        &registry,
        &independently_certified,
    ));
    drop(independently_certified);
    drop(snapshot);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont402_full_and_rowless_share_physical_snapshot_reader_and_b1_rank_identity() {
    use kernel_query::RelationReadSource;
    let dir = durable_test_dir("cont402-generic-physical-snapshot");
    let (_, registry, relation, _, full) = scan_runtime_bundle(40_300, 50_300, &[3, 3, 5]);
    let physical = full.physical_direct_root();
    let original_b1 = physical.relation(relation).unwrap().occurrence();
    let expected_handles = original_b1.occurrence_handles_in_logical_order();
    assert_eq!(expected_handles.len(), 3);
    for (position, &handle) in expected_handles.iter().enumerate() {
        assert_eq!(original_b1.occurrence_handle_at_position(position), Some(handle));
        assert_eq!(original_b1.logical_position_of_handle(handle), Some(position));
    }
    assert_eq!(original_b1.occurrence_handle_at_position(3), None);
    let full_snapshot = RuntimeRevisionCell::new(full).snapshot().unwrap();
    let query = RelExpr::Scan(relation);
    assert_eq!(full_snapshot.row_count(relation).unwrap(), 3);
    let full_observation = full_snapshot.observe_query(&query, &registry).unwrap();
    assert_eq!(full_observation.source_revision(), RevisionId::new(40_300));
    let mut full_rows = Vec::new();
    full_snapshot.visit_rows(relation, &mut |row| {
        full_rows.push(row.to_vec());
        Ok(())
    }).unwrap();
    assert_eq!(full_rows, vec![vec![Value::I64(3)], vec![Value::I64(3)], vec![Value::I64(5)]]);
    // CONT464: the full snapshot can issue a row-free semantic source without
    // making its relation catalogue authoritative for the candidate path.
    let full_projection = full_snapshot.source_issued_rowless_projection464().unwrap();
    assert_eq!(full_projection.id(), full_snapshot.revision_id());
    assert_eq!(full_projection.schema_binding(), full_snapshot.source_schema_binding462());
    let full_non_relation = full_projection.non_relation_view();
    let full_pinned_non_relation = full_snapshot.source_non_relation_view462().unwrap();
    assert_eq!(full_non_relation.carriers, full_pinned_non_relation.carriers);
    assert_eq!(full_non_relation.fields, full_pinned_non_relation.fields);
    assert_eq!(full_non_relation.lifecycle, full_pinned_non_relation.lifecycle);
    drop(full_snapshot);
    let (_, _, _, _, source) = scan_runtime_bundle(40_300, 50_300, &[3, 3, 5]);
    let runtime = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        source, &dir, &registry,
    ).unwrap();
    let rowless = runtime.snapshot().unwrap();
    let rowless_projection = rowless.source_issued_rowless_projection464().unwrap();
    assert_eq!(rowless_projection.id(), full_projection.id());
    assert_eq!(rowless_projection.schema_binding(), full_projection.schema_binding());
    let rowless_non_relation = rowless_projection.non_relation_view();
    assert_eq!(rowless_non_relation.carriers, full_non_relation.carriers);
    assert_eq!(rowless_non_relation.fields, full_non_relation.fields);
    assert_eq!(rowless_non_relation.lifecycle, full_non_relation.lifecycle);
    assert_eq!(rowless_projection.model_rule_witnesses(), full_projection.model_rule_witnesses());
    assert_eq!(rowless.row_count(relation).unwrap(), 3);
    let mut rowless_rows = Vec::new();
    rowless.visit_rows(relation, &mut |row| {
        rowless_rows.push(row.to_vec());
        Ok(())
    }).unwrap();
    assert_eq!(rowless_rows, full_rows);
    assert_eq!(rowless.observe_query(&query, &registry).unwrap().source_revision(), RevisionId::new(40_300));
    let root_seed = rowless.root().relation_scan_occurrence_seed(relation).unwrap().unwrap();
    let source_b1 = rowless.physical_direct_root().relation(relation).unwrap().occurrence();
    assert_eq!(root_seed.relation(), relation);
    assert_eq!(root_seed.row_count(), 3);
    assert!(root_seed.shares_logical_order_root_with(source_b1));
    assert_eq!(source_b1.occurrence_handles_in_logical_order(), expected_handles);
    for (position, handle) in expected_handles.iter().copied().enumerate() {
        assert_eq!(source_b1.occurrence_handle_at_position(position), Some(handle));
        assert_eq!(source_b1.logical_position_of_handle(handle), Some(position));
    }
    drop(rowless);
    drop(runtime);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont402_b1_position_lookup_matches_borrowed_iterator_across_sparse_page_boundaries() {
    let values = (0..825).map(|position| (position % 29) as i64).collect::<Vec<_>>();
    let (_, _, relation, _, full) = scan_runtime_bundle(40_400, 50_400, &values);
    let root = full.physical_direct_root();
    let witness = root.relation(relation).unwrap().occurrence();
    assert_eq!(witness.occurrence_count(), values.len());
    for (position, handle) in witness.iter_occurrence_handles_in_logical_order().enumerate() {
        assert_eq!(witness.occurrence_handle_at_position(position), Some(handle));
        assert_eq!(witness.logical_position_of_handle(handle), Some(position));
    }
    assert_eq!(witness.occurrence_handle_at_position(values.len()), None);
    assert_eq!(witness.occurrence_handle_at_position(usize::MAX), None);
}

#[test]
fn cont401_native_genesis_has_no_servable_full_owner_and_reopens_carrier_wal() {
    let dir = durable_test_dir("cont401-native-genesis");
    let (context, registry, relation, _, root) =
        scan_runtime_bundle(40_100, 50_100, &[1, 1, 4]);
    let runtime = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &dir, &registry,
    )
    .unwrap();
    assert!(runtime.checkpoint_payload_is_retired_for_test372());
    assert!(dir.join("manifest-00000000000000000001.cfmf").is_file());
    assert!(dir.join("causal-00000000000000000001.cfna").is_file());
    assert!(!dir.join("manifest-00000000000000000002.cfmf").exists());
    assert!(!dir.join("wal-00000000000000000001.cfmw").exists());
    let genesis = runtime.snapshot().unwrap();
    assert_eq!(genesis.revision_id(), RevisionId::new(40_100));
    let original_handles = genesis
        .physical_direct_root()
        .relation(relation)
        .unwrap()
        .occurrence()
        .occurrence_handles_in_logical_order();
    assert_eq!(original_handles.len(), 3);
    let original = genesis
        .root()
        .observe_query(&RelExpr::Scan(relation), &registry)
        .unwrap();
    assert_eq!(original.source_revision(), RevisionId::new(40_100));
    drop(original);
    drop(genesis);

    let delta = scan_delta(relation, &[9], &[1], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    runtime
        .commit_relation_data(
            ClientTransactionId::new(40_101),
            &mutations,
            RevisionId::new(40_101),
        )
        .unwrap();
    runtime
        .commit_relation_data(
            ClientTransactionId::new(40_102),
            &[],
            RevisionId::new(40_102),
        )
        .unwrap();
    let before = runtime.snapshot().unwrap();
    let expected_handles = before
        .physical_direct_root()
        .relation(relation)
        .unwrap()
        .occurrence()
        .occurrence_handles_in_logical_order();
    assert_eq!(expected_handles.len(), 3);
    assert_eq!(expected_handles[0], original_handles[1]);
    assert_eq!(expected_handles[1], original_handles[2]);
    assert_ne!(expected_handles[2], original_handles[0]);
    drop(before);
    drop(runtime);

    let recovered = DurableRuntime::open_rowless_authority(&dir).unwrap();
    assert!(recovered.checkpoint_payload_is_retired_for_test372());
    let after = recovered.snapshot().unwrap();
    assert_eq!(after.revision_id(), RevisionId::new(40_102));
    assert_eq!(
        after.physical_direct_root().relation(relation).unwrap().occurrence()
            .occurrence_handles_in_logical_order(),
        expected_handles,
    );
    drop(after);
    drop(recovered);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont401_native_genesis_preserves_custom_gamma_and_bag_fifo_across_reopen() {
    let dir = durable_test_dir("cont401-native-genesis-custom-gamma");
    let (context, registry, relation, _, _, root) = coarse_observable_core_root_fixture();
    let native = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &dir, &registry,
    )
    .unwrap();
    assert!(native.checkpoint_payload_is_retired_for_test372());
    let original = native.snapshot().unwrap();
    let handles = original
        .physical_direct_root()
        .relation(relation)
        .unwrap()
        .occurrence()
        .occurrence_handles_in_logical_order();
    assert_eq!(handles.len(), 3);
    drop(original);
    let delta = RelationDelta {
        inserted: vec![vec![Value::Text("alpha".into())]],
        removed: vec![vec![Value::Text("aLpHa".into())]],
        result_type: RelExpr::Scan(relation)
            .typecheck(&context, &registry)
            .unwrap(),
    };
    native
        .commit_relation_data(
            ClientTransactionId::new(40_201),
            &[RevisionRelationMutation {
                relation,
                delta: &delta,
                object_field_writes: &[],
                authorization: kernel_durability::DurableRelationAuthorization::default(),
            }],
            RevisionId::new(5_373),
        )
        .unwrap();
    let before = native.snapshot().unwrap();
    let root = before.physical_direct_root().relation(relation).unwrap();
    let next_handles = root.occurrence().occurrence_handles_in_logical_order();
    assert_eq!(next_handles.len(), 3);
    assert_eq!(next_handles[0], handles[1]);
    assert_eq!(next_handles[1], handles[2]);
    assert_ne!(next_handles[2], handles[0]);
    let values = root
        .ordered()
        .unwrap()
        .into_iter()
        .map(|(_, row)| row)
        .collect::<Vec<_>>();
    assert_eq!(
        values,
        vec![
            vec![Value::Text("ALPHA".into())],
            vec![Value::Text("Beta".into())],
            vec![Value::Text("alpha".into())],
        ],
    );
    drop(before);
    drop(native);
    let reopened = DurableRuntime::open_rowless_authority(&dir).unwrap();
    let after = reopened.snapshot().unwrap();
    assert_eq!(after.revision_id(), RevisionId::new(5_373));
    assert_eq!(
        after.physical_direct_root().relation(relation).unwrap().occurrence()
            .occurrence_handles_in_logical_order(),
        next_handles,
    );
    assert_eq!(
        after.physical_direct_root().relation(relation).unwrap().ordered().unwrap()
            .into_iter().map(|(_, row)| row).collect::<Vec<_>>(),
        values,
    );
    drop(after);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont555_single_file_cold_checkpoint_recovers_independent_b1() {
    let file = durable_test_dir("cont555-cold-b1").with_extension("cfmd");
    let (_, registry, relation, _, root) = scan_runtime_bundle(55_500, 65_500, &[2, 2, 7]);
    let physical = root.durable_physical_checkpoint188().unwrap();
    let materializations = root.durable_materialization_specs();
    let recipes = root.durable_physical_artifact_specs();
    let cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
    let mut store = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
        &file, &kernel_durability::StorageEncryption::None, root.revision(),
        &materializations, &recipes, &cores, &registry,
    ).unwrap();
    store.rotate_checkpoint_with_exact_physical188(
        root.revision(), &materializations, &recipes, &cores, &physical,
    ).unwrap();
    drop(store);
    let recovered = crate::runtime_impl::recover_checkpoint_semantic_single_file555(
        &file, &kernel_durability::StorageEncryption::None,
    ).unwrap();
    assert_eq!(recovered.semantic.id(), root.revision().id());
    assert_eq!(recovered.physical.root().relation(relation).unwrap().ordered().unwrap(),
        root.physical_direct_root().relation(relation).unwrap().ordered().unwrap());
    let envelope = kernel_durability::DurableRevisionStore::read_single_file_native_bootstrap555(
        &file, &kernel_durability::StorageEncryption::None,
    ).unwrap();
    let (_, _, _, _, foreign) = scan_runtime_bundle(55_500, 65_500, &[3, 3, 7]);
    let foreign_images = foreign.physical_direct_root().durable_physical_images324().unwrap();
    let provisional = crate::DirectRelationSetRoot::recover_provisional_checkpoint378(
        envelope.proposal(), envelope.recipes(), &foreign_images, envelope.registry(),
    ).unwrap();
    let forged = crate::runtime_impl::IssuedPhysicalCheckpoint372 {
        root: Arc::clone(provisional.candidate()),
        semantic_context: envelope.proposal().semantic_context().clone(),
    };
    assert!(envelope.verify_births555(&file, &kernel_durability::StorageEncryption::None, &forged).is_err());
    let writable = crate::runtime_impl::recover_writable_single_file_checkpoint556(
        &file, &kernel_durability::StorageEncryption::None,
    ).unwrap();
    assert!(writable.store.has_rowless_checkpoint_authority());
    assert_eq!(writable.store.durable_head(), writable.scan.durable_revision());
    assert_eq!(writable.semantic.id(), writable.physical.root().revision());
    drop(writable);
    std::fs::remove_file(file).unwrap();
}

#[test]
fn cont556_encrypted_single_file_cold_bootstrap_requires_correct_key() {
    let file = durable_test_dir("cont556-encrypted-cold-b1").with_extension("cfmd");
    let (_, registry, relation, _, root) = scan_runtime_bundle(55_600, 65_600, &[4, 4, 9]);
    let physical = root.durable_physical_checkpoint188().unwrap();
    let materializations = root.durable_materialization_specs();
    let recipes = root.durable_physical_artifact_specs();
    let cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
    let key = kernel_durability::StorageEncryption::aes256_gcm_siv(
        kernel_durability::StorageEncryptionKey::try_new([0x56; 32]).unwrap(),
    );
    let wrong_key = kernel_durability::StorageEncryption::aes256_gcm_siv(
        kernel_durability::StorageEncryptionKey::try_new([0x57; 32]).unwrap(),
    );
    let mut store = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
        &file, &key, root.revision(),
        &materializations, &recipes, &cores, &registry,
    ).unwrap();
    store.rotate_checkpoint_with_exact_physical188(
        root.revision(), &materializations, &recipes, &cores, &physical,
    ).unwrap();
    drop(store);
    assert!(crate::runtime_impl::recover_checkpoint_semantic_single_file555(
        &file, &wrong_key,
    ).is_err());
    let recovered = crate::runtime_impl::recover_checkpoint_semantic_single_file555(
        &file, &key,
    ).unwrap();
    assert_eq!(recovered.semantic.id(), root.revision().id());
    let original = root.physical_direct_root().relation(relation).unwrap();
    let restored = recovered.physical.root().relation(relation).unwrap();
    assert_eq!(restored.ordered().unwrap(), original.ordered().unwrap());
    assert_eq!(
        restored.occurrence().occurrence_handles_in_logical_order(),
        original.occurrence().occurrence_handles_in_logical_order(),
    );
    let writable = crate::runtime_impl::recover_writable_single_file_checkpoint556(
        &file, &key,
    ).unwrap();
    assert!(writable.store.has_rowless_checkpoint_authority());
    assert_eq!(writable.semantic.id(), writable.scan.base_revision());
    assert_eq!(writable.store.durable_head(), writable.scan.durable_revision());
    drop(writable);
    std::fs::remove_file(file).unwrap();
}

#[test]
fn cont558_single_file_native_serving_reopens_committed_bag_wal_without_full_revision() {
    let file = durable_test_dir("cont558-native-serving-wal").with_extension("cfmd");
    let (context, registry, relation, _, root) =
        scan_runtime_bundle(55_801, 65_801, &[1, 1, 4]);
    let physical = root.durable_physical_checkpoint188().unwrap();
    let materializations = root.durable_materialization_specs();
    let recipes = root.durable_physical_artifact_specs();
    let cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
    let mut initial = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
        &file, &kernel_durability::StorageEncryption::None, root.revision(),
        &materializations, &recipes, &cores, &registry,
    ).unwrap();
    initial.rotate_checkpoint_with_exact_physical188(
        root.revision(), &materializations, &recipes, &cores, &physical,
    ).unwrap();
    drop(initial);
    let native = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority558(
        &file, &kernel_durability::StorageEncryption::None,
    ).unwrap();
    let initial_snapshot = native.snapshot().unwrap();
    let initial_handles = initial_snapshot.physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order();
    drop(initial_snapshot);
    let delta = scan_delta(relation, &[8], &[1], &context, &registry);
    native.commit_relation_data(
        ClientTransactionId::new(55_802),
        &[RevisionRelationMutation {
            relation, delta: &delta, object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }],
        RevisionId::new(55_802),
    ).unwrap();
    let expected = native.snapshot().unwrap();
    let after_handles = expected.physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order();
    assert_eq!(after_handles.len(), 3);
    assert_eq!(after_handles[0], initial_handles[1]);
    assert_eq!(after_handles[1], initial_handles[2]);
    assert_ne!(after_handles[2], initial_handles[0]);
    drop(expected);
    drop(native);
    let recovered = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority558(
        &file, &kernel_durability::StorageEncryption::None,
    ).unwrap();
    let actual = recovered.snapshot().unwrap();
    assert_eq!(actual.revision_id(), RevisionId::new(55_802));
    assert_eq!(actual.physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order(), after_handles);
    drop(actual);
    drop(recovered);
    std::fs::remove_file(file).unwrap();
}

#[test]
fn cont558_encrypted_single_file_native_serving_rejects_wrong_key() {
    let file = durable_test_dir("cont558-encrypted-serving").with_extension("cfmd");
    let (_, registry, relation, _, root) = scan_runtime_bundle(55_811, 65_811, &[4, 4, 9]);
    let physical = root.durable_physical_checkpoint188().unwrap();
    let materializations = root.durable_materialization_specs();
    let recipes = root.durable_physical_artifact_specs();
    let cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
    let key = kernel_durability::StorageEncryption::aes256_gcm_siv(
        kernel_durability::StorageEncryptionKey::try_new([0x58; 32]).unwrap(),
    );
    let wrong_key = kernel_durability::StorageEncryption::aes256_gcm_siv(
        kernel_durability::StorageEncryptionKey::try_new([0x59; 32]).unwrap(),
    );
    let mut initial = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
        &file, &key, root.revision(), &materializations, &recipes, &cores, &registry,
    ).unwrap();
    initial.rotate_checkpoint_with_exact_physical188(
        root.revision(), &materializations, &recipes, &cores, &physical,
    ).unwrap();
    drop(initial);
    assert!(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority558(
        &file, &wrong_key,
    ).is_err());
    let recovered = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority558(
        &file, &key,
    ).unwrap();
    let snapshot = recovered.snapshot().unwrap();
    assert_eq!(snapshot.revision_id(), root.revision().id());
    assert_eq!(snapshot.physical_direct_root().relation(relation).unwrap().ordered().unwrap(),
        root.physical_direct_root().relation(relation).unwrap().ordered().unwrap());
    drop(snapshot);
    drop(recovered);
    std::fs::remove_file(file).unwrap();
}


#[test]
fn cont579_single_file_observable_cores_survive_wal_replay_plain_and_aes() {
    for encrypted in [false, true] {
        let file = durable_test_dir(if encrypted {
            "cont579-observable-aes"
        } else {
            "cont579-observable-plain"
        }).with_extension("cfmd");
        let (context, registry, relation, layout, mut root) =
            scan_runtime_bundle(57_900, 67_900, &[1, 1, 2, 3]);
        let binding = SemanticIndexBinding::single(relation, layout, 0, sid(101));
        root.cont192_install_direct_observable_for_test(binding.clone(), &registry).unwrap();
        let cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
        assert_eq!(cores.len(), 1);
        let image = root.durable_physical_checkpoint188().unwrap();
        let specs = root.durable_materialization_specs();
        let recipes = root.durable_physical_artifact_specs();
        let encryption = if encrypted {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x79; 32]).unwrap(),
            )
        } else {
            kernel_durability::StorageEncryption::None
        };
        let mut store = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
            &file, &encryption, root.revision(), &specs, &recipes, &cores, &registry,
        ).unwrap();
        store.rotate_checkpoint_with_exact_physical188(
            root.revision(), &specs, &recipes, &cores, &image,
        ).unwrap();
        drop(store);
        let native = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority558(
            &file, &encryption,
        ).unwrap();
        let before = native.snapshot().unwrap();
        let expected_handles = before.physical_direct_root().relation(relation).unwrap()
            .occurrence().occurrence_handles_in_logical_order();
        let core = before.physical_direct_root().observable_atom_state(&binding).unwrap();
        assert_eq!(core.row_count(), 4);
        assert_eq!(core.distinct_key_count(), 3);
        drop(before);
        let delta = scan_delta(relation, &[9], &[1], &context, &registry);
        native.commit_relation_data(
            ClientTransactionId::new(57_901),
            &[RevisionRelationMutation {
                relation, delta: &delta, object_field_writes: &[],
                authorization: Default::default(),
            }],
            RevisionId::new(57_901),
        ).unwrap();
        let expected = native.snapshot().unwrap();
        let after_handles = expected.physical_direct_root().relation(relation).unwrap()
            .occurrence().occurrence_handles_in_logical_order();
        assert_eq!(after_handles.len(), 4);
        assert_eq!(after_handles[0], expected_handles[1]);
        assert_eq!(after_handles[1], expected_handles[2]);
        assert_eq!(after_handles[2], expected_handles[3]);
        assert_eq!(expected.physical_direct_root().observable_atom_state(&binding).unwrap().row_count(), 4);
        drop(expected);
        drop(native);
        let reopened = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority558(
            &file, &encryption,
        ).unwrap();
        let restored = reopened.snapshot().unwrap();
        assert_eq!(restored.revision_id(), RevisionId::new(57_901));
        assert_eq!(restored.physical_direct_root().relation(relation).unwrap()
            .occurrence().occurrence_handles_in_logical_order(), after_handles);
        let observable = restored.physical_direct_root().observable_atom_state(&binding).unwrap();
        assert_eq!(observable.row_count(), 4);
        assert_eq!(observable.distinct_key_count(), 4);
        drop(restored);
        drop(reopened);
        if encrypted {
            let wrong = kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x78; 32]).unwrap(),
            );
            assert!(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority558(
                &file, &wrong,
            ).is_err());
        }
        std::fs::remove_file(file).unwrap();
    }
}

#[test]
fn cont579_single_file_rejects_forged_observable_core() {
    for forged_revision in [false, true] {
        let file = durable_test_dir(if forged_revision {
            "cont579-forged-observable-epoch"
        } else {
            "cont579-forged-observable-key"
        }).with_extension("cfmd");
        let (_, registry, relation, layout, mut root) =
            scan_runtime_bundle(57_910, 67_910, &[1, 1, 2, 3]);
        let binding = SemanticIndexBinding::single(relation, layout, 0, sid(101));
        root.cont192_install_direct_observable_for_test(binding, &registry).unwrap();
        let mut cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
        let kernel_durability::DurableArtifactCore::ObservableAtom {
            source_revision, encoded_keys_by_ordinal, ..
        } = &mut cores[0] else { panic!("expected observable core") };
        if forged_revision {
            *source_revision = RevisionId::new(57_911);
        } else {
            encoded_keys_by_ordinal[0] = vec![0xFF];
        }
        let image = root.durable_physical_checkpoint188().unwrap();
        let specs = root.durable_materialization_specs();
        let recipes = root.durable_physical_artifact_specs();
        let result = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
            &file, &kernel_durability::StorageEncryption::None,
            root.revision(), &specs, &recipes, &cores, &registry,
        );
        if let Ok(mut store) = result {
            let rotation = store.rotate_checkpoint_with_exact_physical188(
                root.revision(), &specs, &recipes, &cores, &image,
            );
            drop(store);
            if rotation.is_ok() {
                assert!(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority558(
                    &file, &kernel_durability::StorageEncryption::None,
                ).is_err());
            }
        }
        let _ = std::fs::remove_file(file);
    }
}

#[test]
fn cont580_directory_rowless_recovery_reports_exact_persisted_cores_without_advisor_work() {
    let dir = durable_test_dir("cont580-rowless-report-directory");
    let (_, registry, relation, layout, mut root) =
        scan_runtime_bundle(58_000, 68_000, &[1, 1, 2, 3]);
    let binding = SemanticIndexBinding::single(relation, layout, 0, sid(101));
    root.cont192_install_direct_observable_for_test(binding.clone(), &registry).unwrap();
    drop(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &dir, &registry,
    ).unwrap());
    let (native, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &dir,
        PhysicalRecoveryPolicy {
            max_advisor_rebuild_key_evaluations: 0,
            max_advisor_rebuild_semantic_work_units: 0,
            max_total_estimated_bytes: 0,
            max_advisor_estimated_bytes: 0,
        },
    ).unwrap();
    assert_eq!(report.rehydrated.len(), 1);
    assert!(matches!(report.rehydrated[0], kernel_durability::DurablePhysicalArtifactSpec::ObservableAtom { .. }));
    assert!(report.rebuilt.is_empty());
    assert_eq!(report.attempted_rebuild_key_evaluations, 0);
    assert_eq!(report.advisor_rebuild_key_evaluations, 0);
    assert_eq!(report.attempted_rebuild_semantic_work_units, 0);
    assert_eq!(report.advisor_rebuild_semantic_work_units, 0);
    let snap = native.snapshot().unwrap();
    assert_eq!(snap.physical_direct_root().observable_atom_state(&binding).unwrap().row_count(), 4);
    drop(snap);
    drop(native);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont580_single_file_rowless_recovery_reports_persisted_cores_plain_and_aes() {
    for encrypted in [false, true] {
        let file = durable_test_dir(if encrypted {
            "cont580-rowless-report-aes"
        } else {
            "cont580-rowless-report-plain"
        }).with_extension("cfmd");
        let (_, registry, relation, layout, mut root) =
            scan_runtime_bundle(58_010, 68_010, &[2, 2, 3, 4]);
        let binding = SemanticIndexBinding::single(relation, layout, 0, sid(101));
        root.cont192_install_direct_observable_for_test(binding.clone(), &registry).unwrap();
        let specs = root.durable_materialization_specs();
        let recipes = root.durable_physical_artifact_specs();
        let cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
        let image = root.durable_physical_checkpoint188().unwrap();
        let encryption = if encrypted {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x80; 32]).unwrap(),
            )
        } else {
            kernel_durability::StorageEncryption::None
        };
        let mut store = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
            &file, &encryption, root.revision(), &specs, &recipes, &cores, &registry,
        ).unwrap();
        store.rotate_checkpoint_with_exact_physical188(
            root.revision(), &specs, &recipes, &cores, &image,
        ).unwrap();
        drop(store);
        let cold = crate::runtime_impl::recover_writable_single_file_checkpoint556(
            &file, &encryption,
        ).unwrap();
        assert!(cold.physical.root().observable_atom_state(&binding).is_some());
        assert_eq!(cold.physical.root().revision(), cold.semantic.id());
        assert_eq!(cold.store.durable_head(), cold.scan.durable_revision());
        drop(cold);
        let (native, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_policy580(
            &file, &encryption,
            PhysicalRecoveryPolicy {
                max_advisor_rebuild_key_evaluations: 0,
                max_advisor_rebuild_semantic_work_units: 0,
                max_total_estimated_bytes: 0,
                max_advisor_estimated_bytes: 0,
            },
        ).unwrap();
        assert_eq!(report.rehydrated.len(), 1);
        assert!(report.rebuilt.is_empty());
        assert_eq!(report.attempted_rebuild_key_evaluations, 0);
        assert_eq!(report.advisor_rebuild_key_evaluations, 0);
        assert_eq!(report.attempted_rebuild_semantic_work_units, 0);
        assert_eq!(report.advisor_rebuild_semantic_work_units, 0);
        let snap = native.snapshot().unwrap();
        assert_eq!(snap.physical_direct_root().observable_atom_state(&binding).unwrap().row_count(), 4);
        drop(snap);
        drop(native);
        std::fs::remove_file(file).unwrap();
    }
}

#[test]
fn cont560_single_file_native_serving_process_kill_after_ack_preserves_retry_and_handles() {
    verify_single_file_native_sigkill_recovery560(false);
}

#[test]
fn cont561_single_file_native_serving_pre_ack_wal_kill_recovers_uncertain_commit() {
    verify_single_file_native_sigkill_recovery560(true);
}

fn verify_single_file_native_sigkill_recovery560(pre_ack: bool) {
    use std::process::Command;
    use std::time::{Duration, Instant};

    for encrypted in [false, true] {
        let file = durable_test_dir(match (pre_ack, encrypted) {
            (false, false) => "cont560-native-process-kill-plain",
            (false, true) => "cont560-native-process-kill-encrypted",
            (true, false) => "cont561-native-pre-ack-kill-plain",
            (true, true) => "cont561-native-pre-ack-kill-encrypted",
        }).with_extension("cfmd");
        let marker = file.with_extension(if pre_ack { "wal-durable" } else { "ack-ready" });
        let returned = file.with_extension("unexpected-ack-returned");
        let (context, registry, relation, _, root) =
            scan_runtime_bundle(56_000, 66_000, &[1, 1, 4]);
        let encryption = if encrypted {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x60; 32]).unwrap(),
            )
        } else {
            kernel_durability::StorageEncryption::None
        };
        let materializations = root.durable_materialization_specs();
        let recipes = root.durable_physical_artifact_specs();
        let cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
        let physical = root.durable_physical_checkpoint188().unwrap();
        let old_handles = root.physical_direct_root().relation(relation).unwrap()
            .occurrence().occurrence_handles_in_logical_order();
        let mut store = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
            &file, &encryption, root.revision(), &materializations, &recipes, &cores, &registry,
        ).unwrap();
        store.rotate_checkpoint_with_exact_physical188(
            root.revision(), &materializations, &recipes, &cores, &physical,
        ).unwrap();
        drop(store);

        let mut command = Command::new(std::env::current_exe().unwrap());
        command.arg("--exact")
            .arg(if pre_ack { "tests::cont561_worker_single_file_native_commit_without_ack" }
                 else { "tests::cont560_worker_single_file_native_commit_ack" })
            .arg("--nocapture")
            .env("CFMD_CONT560_WORKER_FILE", &file)
            .env("CFMD_CONT560_WORKER_ENCRYPTED", if encrypted { "1" } else { "0" });
        if pre_ack {
            command.env("CFMD_CONT561_PRE_ACK_MARKER", &marker);
        }
        let mut child = command.spawn().unwrap();
        let deadline = Instant::now() + Duration::from_secs(40);
        let expected_marker = if pre_ack {
            b"WAL_DURABLE_NO_ACK".as_slice()
        } else {
            b"COMMIT_ACKED".as_slice()
        };
        while std::fs::read(&marker).ok().as_deref() != Some(expected_marker) {
            if let Some(status) = child.try_wait().unwrap() {
                panic!("single-file ACK worker exited before complete marker: {status}");
            }
            assert!(Instant::now() < deadline, "single-file native ACK marker timeout");
            std::thread::sleep(Duration::from_millis(10));
        }
        child.kill().unwrap();
        assert!(!child.wait().unwrap().success(), "worker must terminate by signal");
        let acknowledgement = std::fs::read(&marker).unwrap();
        assert_eq!(acknowledgement, if pre_ack { b"WAL_DURABLE_NO_ACK".as_slice() }
            else { b"COMMIT_ACKED".as_slice() });
        assert!(!returned.exists(), "worker must not return an ACK before pre-ACK SIGKILL");
        std::fs::remove_file(&marker).unwrap();

        let native = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority558(
            &file, &encryption,
        ).unwrap();
        let reopened = native.snapshot().unwrap();
        assert_eq!(reopened.revision_id(), RevisionId::new(56_001));
        let after_handles = reopened.physical_direct_root().relation(relation).unwrap()
            .occurrence().occurrence_handles_in_logical_order();
        assert_eq!(after_handles.len(), 3);
        assert_eq!(&after_handles[..2], &old_handles[1..]);
        assert_ne!(after_handles[2], old_handles[0]);
        let expected_rows = reopened.physical_direct_root().relation(relation).unwrap()
            .ordered().unwrap().into_iter().map(|(_, row)| row).collect::<Vec<_>>();
        assert_eq!(expected_rows, vec![
            vec![Value::I64(1)], vec![Value::I64(4)], vec![Value::I64(8)],
        ]);
        drop(reopened);

        let delta = scan_delta(relation, &[8], &[1], &context, &registry);
        let mutations = [RevisionRelationMutation {
            relation, delta: &delta, object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }];
        assert!(matches!(native.commit_current_schema_intent411(
            ClientTransactionId::new(56_001), RevisionId::new(56_000),
            context.revision(), &mutations, &DurableModelDelta::default(),
        ).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { target_revision }
            if target_revision == RevisionId::new(56_001)));
        let changed_delta = scan_delta(relation, &[9], &[1], &context, &registry);
        let changed = [RevisionRelationMutation {
            relation, delta: &changed_delta, object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }];
        assert!(matches!(native.commit_current_schema_intent411(
            ClientTransactionId::new(56_001), RevisionId::new(56_000),
            context.revision(), &changed, &DurableModelDelta::default(),
        ), Err(DurableRuntimeCommitError::TransactionIdConflict { .. })));
        assert!(native.commit_current_schema_intent411(
            ClientTransactionId::new(56_002), RevisionId::new(56_000),
            context.revision(), &mutations, &DurableModelDelta::default(),
        ).is_err(), "new txid must not bypass stale formation");
        let stable = native.snapshot().unwrap();
        assert_eq!(stable.physical_direct_root().relation(relation).unwrap()
            .occurrence().occurrence_handles_in_logical_order(), after_handles);
        drop(stable);
        drop(native);
        std::fs::remove_file(file).unwrap();
    }
}

#[test]
fn cont560_worker_single_file_native_commit_ack() {
    run_single_file_native_commit_worker560(false);
}

#[test]
fn cont561_worker_single_file_native_commit_without_ack() {
    run_single_file_native_commit_worker560(true);
}

fn run_single_file_native_commit_worker560(pre_ack: bool) {
    let Some(file) = std::env::var_os("CFMD_CONT560_WORKER_FILE") else { return };
    let file = std::path::PathBuf::from(file);
    let encrypted = std::env::var_os("CFMD_CONT560_WORKER_ENCRYPTED")
        .is_some_and(|value| value == "1");
    let encryption = if encrypted {
        kernel_durability::StorageEncryption::aes256_gcm_siv(
            kernel_durability::StorageEncryptionKey::try_new([0x60; 32]).unwrap(),
        )
    } else {
        kernel_durability::StorageEncryption::None
    };
    let (context, registry, relation, _, _) = scan_runtime_bundle(56_000, 66_000, &[1, 1, 4]);
    let native = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority558(
        &file, &encryption,
    ).unwrap();
    let delta = scan_delta(relation, &[8], &[1], &context, &registry);
    let mutations = [RevisionRelationMutation {
        relation, delta: &delta, object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    assert!(matches!(native.commit_current_schema_intent411(
        ClientTransactionId::new(56_001), RevisionId::new(56_000),
        context.revision(), &mutations, &DurableModelDelta::default(),
    ).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
    let marker = file.with_extension(if pre_ack { "unexpected-ack-returned" } else { "ack-ready" });
    let mut acknowledged = std::fs::File::create(&marker).unwrap();
    use std::io::Write as _;
    acknowledged.write_all(b"COMMIT_ACKED").unwrap();
    acknowledged.sync_all().unwrap();
    loop { std::thread::sleep(std::time::Duration::from_secs(60)); }
}


#[test]
fn cont562_native_single_file_replication_membership_retains_one_durable_authority() {
    use kernel_durability::{ReplicaId, ReplicationMembership, ReplicationMembershipChange};
    use std::collections::BTreeSet;

    for encrypted in [false, true] {
        let file = durable_test_dir(if encrypted {
            "cont562-native-replication-encrypted"
        } else {
            "cont562-native-replication-plain"
        }).with_extension("cfmd");
        let encryption = if encrypted {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x62; 32]).unwrap(),
            )
        } else {
            kernel_durability::StorageEncryption::None
        };
        let (context, registry, relation, _, root) =
            scan_runtime_bundle(56_200, 66_200, &[1, 1, 4]);
        let physical = root.durable_physical_checkpoint188().unwrap();
        let materializations = root.durable_materialization_specs();
        let recipes = root.durable_physical_artifact_specs();
        let cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
        let mut initial = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
            &file, &encryption, root.revision(), &materializations, &recipes, &cores, &registry,
        ).unwrap();
        initial.rotate_checkpoint_with_exact_physical188(
            root.revision(), &materializations, &recipes, &cores, &physical,
        ).unwrap();
        drop(initial);

        let native = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority558(
            &file, &encryption,
        ).unwrap();
        assert_eq!(native.replication_membership562().unwrap(), None);
        let members: BTreeSet<_> = [1, 2, 3].into_iter().map(ReplicaId::new).collect();
        native.install_replication_membership562(ReplicationMembershipChange {
            next: ReplicationMembership { epoch: 1, members: members.clone(), quorum_size: 2 },
            acknowledged_by_previous: BTreeSet::new(),
        }).unwrap();
        assert_eq!(native.replication_membership562().unwrap().unwrap().epoch, 1);
        assert!(native.install_replication_membership562(ReplicationMembershipChange {
            next: ReplicationMembership { epoch: 2, members: members.clone(), quorum_size: 2 },
            acknowledged_by_previous: BTreeSet::new(),
        }).is_err(), "unapproved replacement must not advance durable membership");
        assert_eq!(native.replication_membership562().unwrap().unwrap().epoch, 1);
        let quorum: BTreeSet<_> = [1, 2].into_iter().map(ReplicaId::new).collect();
        assert!(native.install_replication_membership562(ReplicationMembershipChange {
            next: ReplicationMembership { epoch: 2, members: members.clone(), quorum_size: 2 },
            acknowledged_by_previous: quorum,
        }).is_err(), "quorum identities cannot substitute for registered durable vote evidence");
        let expected_membership = native.replication_membership562().unwrap().unwrap();
        assert_eq!(expected_membership.epoch, 1);
        assert_eq!(expected_membership.members, members);
        let delta = scan_delta(relation, &[8], &[1], &context, &registry);
        native.commit_relation_data(
            ClientTransactionId::new(56_201),
            &[RevisionRelationMutation {
                relation, delta: &delta, object_field_writes: &[],
                authorization: kernel_durability::DurableRelationAuthorization::default(),
            }],
            RevisionId::new(56_201),
        ).unwrap();
        let handles = native.snapshot().unwrap().physical_direct_root()
            .relation(relation).unwrap().occurrence().occurrence_handles_in_logical_order();
        drop(native);

        let recovered = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority558(
            &file, &encryption,
        ).unwrap();
        assert_eq!(recovered.replication_membership562().unwrap(), Some(expected_membership));
        let snapshot = recovered.snapshot().unwrap();
        assert_eq!(snapshot.revision_id(), RevisionId::new(56_201));
        assert_eq!(snapshot.physical_direct_root().relation(relation).unwrap()
            .occurrence().occurrence_handles_in_logical_order(), handles);
        drop(snapshot);
        drop(recovered);
        std::fs::remove_file(file).unwrap();
    }
}

#[test]
fn cont563_native_single_file_authenticated_membership_votes_survive_cold_reopen() {
    use ed25519_dalek::{Signer, SigningKey};
    use kernel_auth::{TrustRootSet, key_id};
    use kernel_durability::{
        ReplicaId, ReplicationClusterId, ReplicationMembership, ReplicationMembershipChange,
        ReplicationMembershipVote, ReplicationPeerAuthPolicy, ReplicationPeerEvidence,
        SignedReplicationPeerEvidence, replication_peer_evidence_signing_message,
    };
    use std::collections::{BTreeMap, BTreeSet};

    for encrypted in [false, true] {
        let file = durable_test_dir(if encrypted {
            "cont563-authenticated-votes-encrypted"
        } else {
            "cont563-authenticated-votes-plain"
        }).with_extension("cfmd");
        let encryption = if encrypted {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x63; 32]).unwrap(),
            )
        } else {
            kernel_durability::StorageEncryption::None
        };
        let (context, registry, relation, _, root) =
            scan_runtime_bundle(56_300, 66_300, &[1, 1, 4]);
        let physical = root.durable_physical_checkpoint188().unwrap();
        let materializations = root.durable_materialization_specs();
        let recipes = root.durable_physical_artifact_specs();
        let cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
        let mut initial = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
            &file, &encryption, root.revision(), &materializations, &recipes, &cores, &registry,
        ).unwrap();
        initial.rotate_checkpoint_with_exact_physical188(
            root.revision(), &materializations, &recipes, &cores, &physical,
        ).unwrap();
        drop(initial);

        let native = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority558(
            &file, &encryption,
        ).unwrap();
        let old_members: BTreeSet<_> = [1, 2, 3].into_iter().map(ReplicaId::new).collect();
        native.install_replication_membership562(ReplicationMembershipChange {
            next: ReplicationMembership {
                epoch: 1, members: old_members.clone(), quorum_size: 2,
            },
            acknowledged_by_previous: BTreeSet::new(),
        }).unwrap();

        let keys: Vec<_> = [41_u8, 42, 43].into_iter()
            .map(|seed| SigningKey::from_bytes(&[seed; 32]))
            .collect();
        let trust = TrustRootSet::bootstrap(
            1, &keys.iter().map(|key| *key.verifying_key().as_bytes()).collect::<Vec<_>>(),
        ).unwrap();
        let policy = ReplicationPeerAuthPolicy {
            cluster: ReplicationClusterId([0x63; 32]),
            trust_epoch: 1,
            peer_keys: keys.iter().enumerate().map(|(idx, key)| {
                (ReplicaId::new(idx as u64 + 1), key_id(key.verifying_key().as_bytes()))
            }).collect::<BTreeMap<_, _>>(),
        };
        native.install_replication_peer_auth_policy563(policy.clone(), &trust).unwrap();

        let next_members: BTreeSet<_> = [2, 3, 4].into_iter().map(ReplicaId::new).collect();
        let next = ReplicationMembership { epoch: 2, members: next_members, quorum_size: 2 };
        let voters: BTreeSet<_> = [1, 2].into_iter().map(ReplicaId::new).collect();
        let change = ReplicationMembershipChange {
            next: next.clone(), acknowledged_by_previous: voters.clone(),
        };
        assert!(native.install_replication_membership562(change.clone()).is_err());

        for (idx, key) in keys.iter().take(2).enumerate() {
            let evidence = ReplicationPeerEvidence::MembershipVote(ReplicationMembershipVote {
                voter: ReplicaId::new(idx as u64 + 1),
                previous_membership_epoch: 1,
                term: 10,
                next: next.clone(),
            });
            let signer = key_id(key.verifying_key().as_bytes());
            let message = replication_peer_evidence_signing_message(
                policy.cluster, policy.trust_epoch, signer, &evidence,
            ).unwrap();
            let mut signed = SignedReplicationPeerEvidence {
                trust_epoch: 1,
                signer,
                evidence,
                signature: key.sign(&message).to_bytes(),
            };
            signed.signature[0] ^= 1;
            assert!(native.record_authenticated_replication_peer_evidence563(&trust, signed.clone()).is_err(),
                "a forged signature must not create durable quorum authority");
            signed.signature[0] ^= 1;
            native.record_authenticated_replication_peer_evidence563(&trust, signed.clone()).unwrap();
            native.record_authenticated_replication_peer_evidence563(&trust, signed).unwrap();
        }

        native.install_replication_membership562(change.clone()).unwrap();
        assert_eq!(native.replication_membership562().unwrap(), Some(next.clone()));
        assert!(native.install_replication_membership562(ReplicationMembershipChange {
            next: ReplicationMembership {
                epoch: 3, members: old_members, quorum_size: 2,
            },
            acknowledged_by_previous: voters,
        }).is_err(), "old membership voters must not authorize a new epoch");

        let delta = scan_delta(relation, &[8], &[1], &context, &registry);
        native.commit_relation_data(
            ClientTransactionId::new(56_301),
            &[RevisionRelationMutation {
                relation, delta: &delta, object_field_writes: &[],
                authorization: kernel_durability::DurableRelationAuthorization::default(),
            }],
            RevisionId::new(56_301),
        ).unwrap();
        let handles = native.snapshot().unwrap().physical_direct_root()
            .relation(relation).unwrap().occurrence().occurrence_handles_in_logical_order();
        drop(native);

        let reopened = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority558(
            &file, &encryption,
        ).unwrap();
        assert_eq!(reopened.replication_membership562().unwrap(), Some(next));
        let snapshot = reopened.snapshot().unwrap();
        assert_eq!(snapshot.revision_id(), RevisionId::new(56_301));
        assert_eq!(snapshot.physical_direct_root().relation(relation).unwrap()
            .occurrence().occurrence_handles_in_logical_order(), handles);
        drop(snapshot);
        drop(reopened);
        std::fs::remove_file(file).unwrap();
    }
}

#[test]
fn cont564_native_single_file_replication_effect_branch_quorum_survives_cold_reopen() {
    use ed25519_dalek::{Signer, SigningKey};
    use kernel_auth::{TrustRootSet, key_id};
    use kernel_durability::{
        DurableSequencerOrder, ReplicatedEffectEnvelope, ReplicaId, ReplicationBranchId,
        ReplicationEffectStage, ReplicationEffectVote, ReplicationIngestOutcome,
        ReplicationMembership, ReplicationMembershipChange, ReplicationPeerAuthPolicy,
        ReplicationPeerEvidence, ReplicationClusterId, ReplicationQuorumCertificate,
        SignedReplicationPeerEvidence, replicated_effect_id,
        replication_peer_evidence_signing_message,
    };
    use std::collections::{BTreeMap, BTreeSet};

    for encrypted in [false, true] {
        let file = durable_test_dir(if encrypted {
            "cont564-replicated-effect-encrypted"
        } else {
            "cont564-replicated-effect-plain"
        }).with_extension("cfmd");
        let encryption = if encrypted {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x64; 32]).unwrap(),
            )
        } else {
            kernel_durability::StorageEncryption::None
        };
        let (context, registry, relation, _, root) =
            scan_runtime_bundle(56_400, 66_400, &[1, 1, 4]);
        let physical = root.durable_physical_checkpoint188().unwrap();
        let materializations = root.durable_materialization_specs();
        let recipes = root.durable_physical_artifact_specs();
        let cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
        let mut initial = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
            &file, &encryption, root.revision(), &materializations, &recipes, &cores, &registry,
        ).unwrap();
        initial.rotate_checkpoint_with_exact_physical188(
            root.revision(), &materializations, &recipes, &cores, &physical,
        ).unwrap();
        drop(initial);

        let native = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority558(
            &file, &encryption,
        ).unwrap();
        let members: BTreeSet<_> = [1, 2, 3].into_iter().map(ReplicaId::new).collect();
        native.install_replication_membership562(ReplicationMembershipChange {
            next: ReplicationMembership {
                epoch: 1, members, quorum_size: 2,
            },
            acknowledged_by_previous: BTreeSet::new(),
        }).unwrap();
        let keys: Vec<_> = [51_u8, 52, 53].into_iter()
            .map(|seed| SigningKey::from_bytes(&[seed; 32]))
            .collect();
        let trust = TrustRootSet::bootstrap(
            1, &keys.iter().map(|key| *key.verifying_key().as_bytes()).collect::<Vec<_>>(),
        ).unwrap();
        let policy = ReplicationPeerAuthPolicy {
            cluster: ReplicationClusterId([0x64; 32]),
            trust_epoch: 1,
            peer_keys: keys.iter().enumerate().map(|(idx, key)| {
                (ReplicaId::new(idx as u64 + 1), key_id(key.verifying_key().as_bytes()))
            }).collect::<BTreeMap<_, _>>(),
        };
        native.install_replication_peer_auth_policy563(policy.clone(), &trust).unwrap();

        let origin = ReplicaId::new(50);
        let effect = replicated_effect_id(origin, 1);
        let branch = ReplicationBranchId::new(50);
        let source = RevisionId::new(56_400);
        let target = RevisionId::new(56_401);
        let semantic = root.revision().semantic_revision();
        let intent = DurableTransactionIntent::RelationData {
            source_revision: source,
            target_revision: target,
            semantic_revision: semantic,
            relation_mutations: Vec::new().into(),
            client_guard_digest: None,
            causal_observations: Vec::new(),
            causal_observation_groups: Vec::new(),
            relational_causal_observations: Vec::new(),
            semantic_modules: Vec::new(),
            retention805: None,
        };
        let envelope = ReplicatedEffectEnvelope {
            source_binding: None,
            origin,
            origin_sequence: 1,
            branch,
            effect: DurableRevisionEffectRecord {
                atomic_group1213: None,
                id: effect,
                prerequisites: BTreeSet::new(),
                transaction_epoch: IdempotencyEpoch::ZERO,
                transaction_id: ClientTransactionId::new(effect.0),
                intent,
                change: DurableRevisionChange::RelationData {
                    semantic_revision: semantic,
                    relation_mutations: Vec::new(),
                    carrier_effect: None,
                },
                source_revision: source,
                target_revision: target,
            },
            ordered_by: DurableSequencerOrder {
                sequencer: ReplicaId::new(99), epoch: 7, position: 1,
            },
        };
        assert_eq!(native.ingest_replicated_effect564(envelope.clone()).unwrap(), ReplicationIngestOutcome::Inserted);
        assert_eq!(native.ingest_replicated_effect564(envelope).unwrap(), ReplicationIngestOutcome::AlreadyPresent);
        assert_eq!(native.replication_effect_stage564(effect).unwrap(), Some(ReplicationEffectStage::LocalDurable));
        assert!(native.publish_replicated_effect564(effect).is_err());
        assert!(native.certify_replicated_effect_quorum564(ReplicationQuorumCertificate {
            effect, membership_epoch: 1,
            acknowledged_by: [ReplicaId::new(1)].into_iter().collect(),
        }).is_err());
        for (idx, key) in keys.iter().take(2).enumerate() {
            let evidence = ReplicationPeerEvidence::EffectVote(ReplicationEffectVote {
                voter: ReplicaId::new(idx as u64 + 1),
                effect, membership_epoch: 1,
                effect_digest: native.replicated_effect_digest1044(effect).unwrap(),
            });
            let signer = key_id(key.verifying_key().as_bytes());
            let message = replication_peer_evidence_signing_message(
                policy.cluster, policy.trust_epoch, signer, &evidence,
            ).unwrap();
            let mut signed = SignedReplicationPeerEvidence {
                trust_epoch: 1, signer, evidence,
                signature: key.sign(&message).to_bytes(),
            };
            signed.signature[0] ^= 1;
            assert!(native.record_authenticated_replication_peer_evidence563(&trust, signed.clone()).is_err());
            signed.signature[0] ^= 1;
            native.record_authenticated_replication_peer_evidence563(&trust, signed).unwrap();
        }
        native.certify_replicated_effect_quorum564(ReplicationQuorumCertificate {
            effect, membership_epoch: 1,
            acknowledged_by: [ReplicaId::new(1), ReplicaId::new(2)].into_iter().collect(),
        }).unwrap();
        assert_eq!(native.replication_effect_stage564(effect).unwrap(), Some(ReplicationEffectStage::QuorumDurable));
        native.publish_replicated_effect564(effect).unwrap();
        assert_eq!(native.replication_effect_stage564(effect).unwrap(), Some(ReplicationEffectStage::Published));
        assert_eq!(native.replication_published_branch_head564(branch).unwrap().unwrap().head_effect, effect);
        assert_eq!(native.snapshot().unwrap().revision_id(), source);
        drop(native);

        let reopened = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority558(
            &file, &encryption,
        ).unwrap();
        assert_eq!(reopened.replication_effect_stage564(effect).unwrap(), Some(ReplicationEffectStage::Published));
        assert_eq!(reopened.replication_published_branch_head564(branch).unwrap().unwrap().head_revision, target);
        assert_eq!(reopened.snapshot().unwrap().revision_id(), source);
        let delta = scan_delta(relation, &[8], &[1], &context, &registry);
        reopened.commit_relation_data(ClientTransactionId::new(56_402), &[RevisionRelationMutation {
            relation, delta: &delta, object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }], RevisionId::new(56_402)).unwrap();
        let handles = reopened.snapshot().unwrap().physical_direct_root().relation(relation).unwrap()
            .occurrence().occurrence_handles_in_logical_order();
        drop(reopened);
        let final_open = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority558(
            &file, &encryption,
        ).unwrap();
        assert_eq!(final_open.replication_effect_stage564(effect).unwrap(), Some(ReplicationEffectStage::Published));
        assert_eq!(final_open.replication_published_branch_head564(branch).unwrap().unwrap().head_effect, effect);
        assert_eq!(final_open.snapshot().unwrap().physical_direct_root().relation(relation).unwrap()
            .occurrence().occurrence_handles_in_logical_order(), handles);
        drop(final_open);
        std::fs::remove_file(file).unwrap();
    }
}

#[test]
fn cont569_single_file_rowless_published_remote_relation_data_commits_once() {
    use kernel_query::RelationReadSource;
    use ed25519_dalek::{Signer, SigningKey};
    use kernel_auth::{TrustRootSet, key_id};
    use kernel_durability::{
        DurableRemoteAdoption566, DurableRevisionEffectRecord, DurableSequencerOrder,
        ReplicatedEffectEnvelope, ReplicaId, ReplicationBranchId, ReplicationMembership,
        ReplicationMembershipChange, ReplicationPeerAuthPolicy, ReplicationPeerEvidence,
        ReplicationClusterId, ReplicationQuorumCertificate, ReplicationEffectVote,
        SignedReplicationPeerEvidence, replicated_effect_id,
        replication_peer_evidence_signing_message,
    };
    use std::collections::{BTreeMap, BTreeSet};
    use kernel_durability::{TcpTransportSequenceClient1014, TcpTransportSequenceServer1014,
        TransportLanePins1014, TransportSequenceLedger1014, TransportSequenceQuery1014,
        ReplicationTransportFrame, ReplicationTransportPayload, SignedReplicationTransportFrame,
        replication_transport_signing_message};
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;
    use std::sync::Arc;

    for profile in 0..3 {
        let encrypted = profile == 2;
        let case = durable_test_dir(&format!("cont1044-native-adoption-{profile}"));
        let file = case.join("database.cfmd");
        let encryption = if encrypted {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x69; 32]).unwrap(),
            )
        } else {
            kernel_durability::StorageEncryption::None
        };
        let source_id = RevisionId::new(56_900);
        let target_id = RevisionId::new(56_901);
        let txid = ClientTransactionId::new(56_901);
        let (context, registry, relation, _, root) =
            scan_runtime_bundle(56_900, 66_900, &[1, 1, 4]);
        let (mutations_delta, _) = (scan_delta(relation, &[8], &[1], &context, &registry), ());
        let mutations = [RevisionRelationMutation {
            relation, delta: &mutations_delta, object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }];

        let next_id = RevisionId::new(56_902);
        let next_txid = ClientTransactionId::new(56_902);
        let next_delta = scan_delta(relation, &[9], &[4], &context, &registry);
        let next_mutations = [RevisionRelationMutation {
            relation, delta: &next_delta, object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }];
        let origin_path = case.join("origin");
        let (_, _, _, _, origin_root) = scan_runtime_bundle(56_900, 66_900, &[1, 1, 4]);
        let source_native = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
            origin_root, &origin_path, &registry,
        ).unwrap();
        for (transaction, formation, mutation) in [
            (txid, source_id, &mutations[..]),
            (next_txid, target_id, &next_mutations[..]),
        ] {
            assert!(matches!(source_native.commit_current_schema_intent411(
                transaction, formation, context.revision(), mutation, &DurableModelDelta::default(),
            ).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
        }
        let source_images = source_native.snapshot().unwrap().physical_direct_root().durable_physical_images324().unwrap();
        drop(source_native);
        let (source_store, source_scan) = DurableRevisionStore::open(&origin_path).unwrap();
        assert_eq!(source_scan.durable_revision(), next_id);
        let source_record = |revision| {
            let id = *source_store.revision_effect_frontier(revision).unwrap().first().unwrap();
            source_store.revision_effect_record(id).unwrap().clone()
        };
        let first_source_record = source_record(target_id);
        let second_source_record = source_record(next_id);
        assert_eq!(second_source_record.prerequisites, BTreeSet::from([first_source_record.id]));
        drop(source_store);

        let open = || if profile == 0 {
            DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&file)
        } else {
            DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority558(&file, &encryption)
        };
        let native = if profile == 0 {
            DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(root, &file, &registry).unwrap()
        } else {
            let physical = root.durable_physical_checkpoint188().unwrap();
            let materializations = root.durable_materialization_specs();
            let recipes = root.durable_physical_artifact_specs();
            let cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
            let mut bootstrap = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
                &file, &encryption, root.revision(), &materializations, &recipes, &cores, &registry,
            ).unwrap();
            bootstrap.rotate_checkpoint_with_exact_physical188(
                root.revision(), &materializations, &recipes, &cores, &physical,
            ).unwrap();
            drop(bootstrap);
            open().unwrap()
        };
        native.install_replication_membership562(ReplicationMembershipChange {
            next: ReplicationMembership {
                epoch: 1, members: [1, 2, 3].into_iter().map(ReplicaId::new).collect(),
                quorum_size: 2,
            },
            acknowledged_by_previous: BTreeSet::new(),
        }).unwrap();
        let keys: Vec<_> = [61_u8, 62, 63].into_iter()
            .map(|seed| SigningKey::from_bytes(&[seed; 32])).collect();
        let trust = TrustRootSet::bootstrap(1, &keys.iter()
            .map(|key| *key.verifying_key().as_bytes()).collect::<Vec<_>>()).unwrap();
        let policy = ReplicationPeerAuthPolicy {
            cluster: ReplicationClusterId([0x69; 32]), trust_epoch: 1,
            peer_keys: keys.iter().enumerate().map(|(idx, key)| {
                (ReplicaId::new(idx as u64 + 1), key_id(key.verifying_key().as_bytes()))
            }).collect::<BTreeMap<_, _>>(),
        };
        native.install_replication_peer_auth_policy563(policy.clone(), &trust).unwrap();
        let origin = ReplicaId::new(69);
        let effect = replicated_effect_id(origin, 1);
        let branch = ReplicationBranchId::new(69);
        let envelope = ReplicatedEffectEnvelope {
            source_binding: None,
            origin, origin_sequence: 1, branch,
            effect: DurableRevisionEffectRecord {
                atomic_group1213: None,
                id: effect, prerequisites: BTreeSet::new(),
                transaction_epoch: kernel_durability::IdempotencyEpoch::ZERO,
                transaction_id: txid,
                intent: first_source_record.intent.clone(),
                change: first_source_record.change.canonical_causal_projection(),
                source_revision: source_id, target_revision: target_id,
            },
            ordered_by: DurableSequencerOrder {
                sequencer: ReplicaId::new(99), epoch: 7, position: 1,
            },
        };
        let exact_digest = envelope.vote_digest1044().unwrap();
        native.ingest_replicated_effect564(envelope.clone()).unwrap();
        assert_eq!(native.replicated_effect_digest1044(effect).unwrap(), exact_digest);
        let adoption = DurableRemoteAdoption566 { remote_effect: effect, branch };
        assert!(native.adopt_published_remote_relation_data569(
            txid, source_id, context.revision(), adoption, &mutations,
        ).is_err(), "no write before quorum-published remote certificate");
        let mut lanes = Vec::new();
        for (idx, key) in keys.iter().take(2).enumerate() {
            let voter = idx as u64 + 1;
            let receiver = SigningKey::from_bytes(&[71;32]);
            let custodian = SigningKey::from_bytes(&[72;32]);
            let authority = SigningKey::from_bytes(&[73;32]);
            let pins = TransportLanePins1014 { cluster: policy.cluster.0, epoch: 1, sender: voter,
                membership_epoch: 1, sender_key: key.verifying_key().to_bytes(),
                receiver_key: receiver.verifying_key().to_bytes(), custodian_key: custodian.verifying_key().to_bytes(),
                authority_key: authority.verifying_key().to_bytes(), target_roster_commitment1019: [0;32] };
            let ledger = TransportSequenceLedger1014::provision(&case.join(format!("lane-{voter}")),pins,authority).unwrap();
            let listener=TcpListener::bind("127.0.0.1:0").unwrap(); listener.set_nonblocking(true).unwrap();
            let client=TcpTransportSequenceClient1014 { address: listener.local_addr().unwrap(), pins };
            let stop=Arc::new(AtomicBool::new(false)); let done=Arc::clone(&stop);
            let worker=std::thread::spawn(move || { let mut server=TcpTransportSequenceServer1014::new(listener,ledger);
                while !done.load(Ordering::Acquire) { let _=server.serve_one(); std::thread::sleep(Duration::from_millis(1)); } });
            native.provision_independent_replication_lane1023(&client,&receiver).unwrap();
            let frame = |effect_digest| {
                let evidence = ReplicationPeerEvidence::EffectVote(ReplicationEffectVote { voter: ReplicaId::new(voter), effect, membership_epoch: 1, effect_digest });
                let signer = key_id(key.verifying_key().as_bytes());
                let message = replication_peer_evidence_signing_message(policy.cluster,policy.trust_epoch,signer,&evidence).unwrap();
                let peer = SignedReplicationPeerEvidence { trust_epoch: 1, signer, evidence, signature: key.sign(&message).to_bytes() };
                let frame = ReplicationTransportFrame { cluster: policy.cluster, trust_epoch: 1, sender: ReplicaId::new(voter), sequence: 1,
                    payload: ReplicationTransportPayload::PeerEvidence(peer) };
                SignedReplicationTransportFrame { signature: key.sign(&replication_transport_signing_message(&frame).unwrap()).to_bytes(), frame }
            };
            let mut wrong = exact_digest; wrong.0[0] ^= 1;
            assert!(native.commit_independent_replication_transport1023(&trust,&frame(wrong),&client,&receiver).is_err());
            assert!(client.observe(&TransportSequenceQuery1014::new(&pins,1,&receiver).unwrap()).unwrap().record.is_none());
            let exact = frame(exact_digest);
            native.commit_independent_replication_transport1023(&trust,&exact,&client,&receiver).unwrap();
            native.commit_independent_replication_transport1023(&trust,&exact,&client,&receiver).unwrap();
            if idx == 0 {
                assert!(native.certify_replicated_effect_quorum564(ReplicationQuorumCertificate { effect, membership_epoch: 1,
                    acknowledged_by: [ReplicaId::new(1),ReplicaId::new(2)].into_iter().collect() }).is_err());
            }
            lanes.push((stop,worker,client,receiver,exact));
        }
        native.certify_replicated_effect_quorum564(ReplicationQuorumCertificate {
            effect, membership_epoch: 1,
            acknowledged_by: [ReplicaId::new(1), ReplicaId::new(2)].into_iter().collect(),
        }).unwrap();
        native.publish_replicated_effect564(effect).unwrap();
        assert!(matches!(native.adopt_published_remote_relation_data569(
            txid, source_id, context.revision(), adoption, &mutations,
        ).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
        let snapshot = native.snapshot().unwrap();
        let handles = snapshot.physical_direct_root().relation(relation).unwrap()
            .occurrence().occurrence_handles_in_logical_order();
        assert_eq!(snapshot.revision_id(), target_id);
        assert_eq!(handles.len(), 3);
        drop(snapshot);
        assert!(matches!(native.adopt_published_remote_relation_data569(
            txid, source_id, context.revision(), adoption, &mutations,
        ).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
        assert!(native.adopt_published_remote_relation_data569(
            txid, source_id, context.revision(), DurableRemoteAdoption566 {
                remote_effect: replicated_effect_id(origin, 2), branch,
            }, &mutations,
        ).is_err());
        let snapshot = native.snapshot().unwrap();
        let physical_image = kernel_durability::DurablePhysicalCheckpointImage {
            revision: target_id,
            schema_revision: context.schema.revision,
            relations: snapshot.physical_direct_root().durable_physical_images324().unwrap(),
        };
        let causal = snapshot.durable_causal_checkpoint_source_issued461(&physical_image, &registry)
            .unwrap().unwrap();
        assert_eq!(causal.images.len(), 1);
        causal.validate416(&physical_image, &snapshot.durable_materialization_specs()).unwrap();
        snapshot.cont573_reject_forged_scan_checkpoint_for_test(&physical_image, &registry).unwrap();
        drop(snapshot);
        let first = native.checkpoint_rowless458().unwrap();
        assert!(first.generation > 1);
        native.compact_obsolete_generations_rowless456().unwrap();
        drop(native);

        let reopened = open().unwrap();
        for (_,_,client,receiver,exact) in &lanes {
            reopened.commit_independent_replication_transport1023(&trust,exact,client,receiver).unwrap();
        }
        assert_eq!(reopened.snapshot().unwrap().revision_id(), target_id);
        assert_eq!(reopened.snapshot().unwrap().physical_direct_root().relation(relation).unwrap()
            .occurrence().occurrence_handles_in_logical_order(), handles);
        assert!(matches!(reopened.adopt_published_remote_relation_data569(
            txid, source_id, context.revision(), adoption, &mutations,
        ).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
        let recovered = reopened.snapshot().unwrap();
        let recovered_image = kernel_durability::DurablePhysicalCheckpointImage {
            revision: target_id,
            schema_revision: context.schema.revision,
            relations: recovered.physical_direct_root().durable_physical_images324().unwrap(),
        };
        let issued = recovered.durable_causal_checkpoint_source_issued461(&recovered_image, &registry)
            .unwrap().unwrap();
        assert_eq!(issued.images.len(), 1);
        issued.validate416(&recovered_image, &recovered.durable_materialization_specs()).unwrap();
        recovered.cont573_reject_forged_scan_checkpoint_for_test(&recovered_image, &registry).unwrap();
        drop(recovered);
        let second = reopened.checkpoint_rowless458().unwrap();
        assert!(second.generation > first.generation);
        reopened.compact_obsolete_generations_rowless456().unwrap();
        drop(reopened);
        let reopened_again = open().unwrap();
        for (_,_,client,receiver,exact) in &lanes {
            reopened_again.commit_independent_replication_transport1023(&trust,exact,client,receiver).unwrap();
        }
        assert_eq!(reopened_again.snapshot().unwrap().revision_id(), target_id);
        assert_eq!(reopened_again.snapshot().unwrap().physical_direct_root().relation(relation).unwrap()
            .occurrence().occurrence_handles_in_logical_order(), handles);
        assert!(matches!(reopened_again.adopt_published_remote_relation_data569(
            txid, source_id, context.revision(), adoption, &mutations,
        ).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
        assert_eq!(reopened_again.ingest_replicated_effect564(envelope.clone()).unwrap(),
            kernel_durability::ReplicationIngestOutcome::AlreadyPresent);
        let next_effect = replicated_effect_id(origin, 2);
        let next_envelope = ReplicatedEffectEnvelope {
            source_binding: None, origin, origin_sequence: 2, branch,
            effect: DurableRevisionEffectRecord {
                atomic_group1213: None,
                id: next_effect, prerequisites: BTreeSet::from([effect]),
                transaction_epoch: kernel_durability::IdempotencyEpoch::ZERO,
                transaction_id: next_txid, intent: second_source_record.intent.clone(),
                change: second_source_record.change.canonical_causal_projection(),
                source_revision: target_id, target_revision: next_id,
            },
            ordered_by: DurableSequencerOrder {
                sequencer: ReplicaId::new(99), epoch: 7, position: 2,
            },
        };
        let next_digest = next_envelope.vote_digest1044().unwrap();
        assert_eq!(reopened_again.ingest_replicated_effect564(next_envelope.clone()).unwrap(),
            kernel_durability::ReplicationIngestOutcome::Inserted);
        let next_adoption = DurableRemoteAdoption566 { remote_effect: next_effect, branch };
        assert!(reopened_again.adopt_published_remote_relation_data569(
            next_txid, target_id, context.revision(), next_adoption, &next_mutations,
        ).is_err());
        let mut next_frames = Vec::new();
        for (idx, ((_,_,client,receiver,_), key)) in lanes.iter().zip(keys.iter()).enumerate() {
            let voter = ReplicaId::new(idx as u64 + 1);
            let peer_evidence = ReplicationPeerEvidence::EffectVote(ReplicationEffectVote {
                voter, membership_epoch: 1, effect: next_effect, effect_digest: next_digest,
            });
            let signer = key_id(key.verifying_key().as_bytes());
            let msg = replication_peer_evidence_signing_message(
                policy.cluster, policy.trust_epoch, signer, &peer_evidence,
            ).unwrap();
            let peer = SignedReplicationPeerEvidence {
                trust_epoch: 1, signer, evidence: peer_evidence, signature: key.sign(&msg).to_bytes(),
            };
            let frame = ReplicationTransportFrame {
                cluster: policy.cluster, trust_epoch: 1, sender: voter, sequence: 2,
                payload: ReplicationTransportPayload::PeerEvidence(peer),
            };
            let signed = SignedReplicationTransportFrame {
                signature: key.sign(&replication_transport_signing_message(&frame).unwrap()).to_bytes(), frame,
            };
            reopened_again.commit_independent_replication_transport1023(&trust,&signed,client,receiver).unwrap();
            reopened_again.commit_independent_replication_transport1023(&trust,&signed,client,receiver).unwrap();
            if idx == 0 {
                assert!(reopened_again.certify_replicated_effect_quorum564(ReplicationQuorumCertificate {
                    effect: next_effect, membership_epoch: 1,
                    acknowledged_by: [ReplicaId::new(1),ReplicaId::new(2)].into_iter().collect(),
                }).is_err());
            }
            next_frames.push(signed);
        }
        reopened_again.certify_replicated_effect_quorum564(ReplicationQuorumCertificate {
            effect: next_effect, membership_epoch: 1,
            acknowledged_by: [ReplicaId::new(1), ReplicaId::new(2)].into_iter().collect(),
        }).unwrap();
        reopened_again.publish_replicated_effect564(next_effect).unwrap();
        assert!(matches!(reopened_again.adopt_published_remote_relation_data569(
            next_txid, target_id, context.revision(), next_adoption, &next_mutations,
        ).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
        let snapshot = reopened_again.snapshot().unwrap();
        assert_eq!(snapshot.revision_id(), next_id);
        let mut rows = Vec::new();
        snapshot.visit_rows(relation, &mut |row| { rows.push(row.to_vec()); Ok(()) }).unwrap();
        assert_eq!(rows.len(), 3);
        for value in [1,8,9] { assert!(rows.contains(&vec![Value::I64(value)])); }
        let next_images = snapshot.physical_direct_root().durable_physical_images324().unwrap();
        assert_eq!(next_images, source_images);
        drop(snapshot);
        let mut current = reopened_again;
        for _ in 0..2 {
            current.checkpoint_rowless458().unwrap();
            current.compact_obsolete_generations_rowless456().unwrap();
            drop(current);
            current = open().unwrap();
            let snapshot = current.snapshot().unwrap();
            assert_eq!(snapshot.revision_id(), next_id);
            assert_eq!(snapshot.physical_direct_root().durable_physical_images324().unwrap(), next_images);
            drop(snapshot);
            assert_eq!(current.replication_published_branch_head564(branch).unwrap().unwrap().head_effect, next_effect);
            assert_eq!(current.ingest_replicated_effect564(envelope.clone()).unwrap(),
                kernel_durability::ReplicationIngestOutcome::AlreadyPresent);
            assert_eq!(current.ingest_replicated_effect564(next_envelope.clone()).unwrap(),
                kernel_durability::ReplicationIngestOutcome::AlreadyPresent);
            for ((_,_,client,receiver,_), signed) in lanes.iter().zip(next_frames.iter()) {
                current.commit_independent_replication_transport1023(&trust,signed,client,receiver).unwrap();
            }
            assert!(matches!(current.adopt_published_remote_relation_data569(
                next_txid, target_id, context.revision(), next_adoption, &next_mutations,
            ).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
        }
        assert!(matches!(current.release_causal_history_rowless938(),
            Err(DurableRuntimeCheckpointError::Durability(kernel_durability::DurabilityError::Protocol {
                reason: "causal-history release is blocked by committed remote adoptions", ..
            }))));
        let retained = current.snapshot().unwrap();
        assert_eq!(retained.revision_id(), next_id);
        assert_eq!(retained.physical_direct_root().durable_physical_images324().unwrap(), source_images);
        drop(retained);
        current.checkpoint_rowless458().unwrap();
        current.compact_obsolete_generations_rowless456().unwrap();
        drop(current);
        let cold = open().unwrap();
        assert_eq!(cold.snapshot().unwrap().physical_direct_root().durable_physical_images324().unwrap(), source_images);
        assert!(matches!(cold.adopt_published_remote_relation_data569(
            next_txid, target_id, context.revision(), next_adoption, &next_mutations,
        ).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
        drop(cold);
        for (stop,worker,_,_,_) in lanes { stop.store(true,Ordering::Release); worker.join().unwrap(); }
        eprintln!("CONT1045_NATIVE_CHAIN_PASS profile={profile}");
        std::fs::remove_dir_all(case).unwrap();
        eprintln!("CONT1044_NATIVE_ADOPTION_PASS profile={profile}");
    }
}

#[test]
fn cont581_directory_i64_core_rehydration_zero_rebuild() {
    let dir = durable_test_dir("cont581-i64-directory");
    let (_, registry, relation, layout, mut root) =
        scan_runtime_bundle(58_100, 68_100, &[2, 2, 9, 3]);
    let index = I64IndexBinding {
        relation, layout, key_column: 0, equivalence: sid(101),
    };
    root.cont165_install_native_i64_for_test(index, &registry).unwrap();
    let expected = root.physical_direct_root().durable_artifact_cores176().unwrap();
    assert!(matches!(expected.as_slice(), [kernel_durability::DurableArtifactCore::I64Index {
        keys_by_ordinal, ..
    }] if keys_by_ordinal == &[2, 2, 9, 3]));
    let ids = root.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
    drop(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &dir, &registry,
    ).unwrap());
    let (native, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &dir, PhysicalRecoveryPolicy {
            max_advisor_rebuild_key_evaluations: 0,
            max_advisor_rebuild_semantic_work_units: 0,
            max_total_estimated_bytes: 0,
            max_advisor_estimated_bytes: 0,
        },
    ).unwrap();
    assert_eq!(report.rehydrated.len(), 1);
    assert!(matches!(report.rehydrated[0], kernel_durability::DurablePhysicalArtifactSpec::I64Index { .. }));
    assert!(report.rebuilt.is_empty());
    assert_eq!(report.attempted_rebuild_key_evaluations, 0);
    assert_eq!(report.attempted_rebuild_semantic_work_units, 0);
    assert_eq!(report.advisor_rebuild_key_evaluations, 0);
    assert_eq!(report.advisor_rebuild_semantic_work_units, 0);
    let snap = native.snapshot().unwrap();
    assert_eq!(snap.physical_direct_root().relation(relation).unwrap().ordered().unwrap(), ids);
    let state = snap.physical_direct_root().i64_index(index).unwrap();
    assert_eq!(state.row_count(), 4);
    assert_eq!(state.probe_len_for_test(2), Some(2));
    assert_eq!(snap.physical_direct_root().durable_artifact_cores176().unwrap(), expected);
    drop(snap);
    drop(native);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont581_single_file_i64_core_plain_aes_and_cold_helper() {
    for encrypted in [false, true] {
        let file = durable_test_dir(if encrypted {
            "cont581-i64-aes"
        } else { "cont581-i64-plain" }).with_extension("cfmd");
        let (_, registry, relation, layout, mut root) =
            scan_runtime_bundle(58_110, 68_110, &[3, 1, 3, 7]);
        let index = I64IndexBinding {
            relation, layout, key_column: 0, equivalence: sid(101),
        };
        root.cont165_install_native_i64_for_test(index, &registry).unwrap();
        let specs = root.durable_materialization_specs();
        let recipes = root.durable_physical_artifact_specs();
        let cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
        let ids = root.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
        let image = root.durable_physical_checkpoint188().unwrap();
        let encryption = if encrypted {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x81; 32]).unwrap(),
            )
        } else { kernel_durability::StorageEncryption::None };
        let mut store = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
            &file, &encryption, root.revision(), &specs, &recipes, &cores, &registry,
        ).unwrap();
        store.rotate_checkpoint_with_exact_physical188(
            root.revision(), &specs, &recipes, &cores, &image,
        ).unwrap();
        drop(store);
        let cold = crate::runtime_impl::recover_writable_single_file_checkpoint556(
            &file, &encryption,
        ).unwrap();
        assert_eq!(cold.physical.root().i64_index(index).unwrap().row_count(), 4);
        assert_eq!(cold.physical.root().relation(relation).unwrap().ordered().unwrap(), ids);
        drop(cold);
        let (native, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_policy580(
            &file, &encryption, PhysicalRecoveryPolicy {
                max_advisor_rebuild_key_evaluations: 0,
                max_advisor_rebuild_semantic_work_units: 0,
                max_total_estimated_bytes: 0,
                max_advisor_estimated_bytes: 0,
            },
        ).unwrap();
        assert_eq!(report.rehydrated.len(), 1);
        assert!(report.rebuilt.is_empty());
        assert_eq!(report.attempted_rebuild_key_evaluations, 0);
        assert_eq!(native.snapshot().unwrap().physical_direct_root().durable_artifact_cores176().unwrap(), cores);
        drop(native);
        std::fs::remove_file(file).unwrap();
    }
}

#[test]
fn cont581_i64_core_rejects_forged_key_length_revision_and_binding() {
    let (_, registry, relation, layout, mut root) =
        scan_runtime_bundle(58_120, 68_120, &[4, 5, 4]);
    let index = I64IndexBinding {
        relation, layout, key_column: 0, equivalence: sid(101),
    };
    let pristine = root.physical_direct_root_arc_for_test326();
    root.cont165_install_native_i64_for_test(index, &registry).unwrap();
    let source = root.physical_direct_root();
    let cores = source.durable_artifact_cores176().unwrap();
    let recipe = root.durable_physical_artifact_specs().into_iter()
        .find(|spec| matches!(spec, kernel_durability::DurablePhysicalArtifactSpec::I64Index { .. })).unwrap();
    assert!(crate::recovery::matching_durable_artifact_core(&recipe, &cores, source.revision()).is_some());
    for forged in 0..4 {
        let mut changed = cores.clone();
        let kernel_durability::DurableArtifactCore::I64Index {
            source_revision, key_column, keys_by_ordinal, ..
        } = &mut changed[0] else { panic!("expected I64 core") };
        match forged {
            0 => keys_by_ordinal[0] = 99,
            1 => { keys_by_ordinal.pop(); },
            2 => *source_revision = RevisionId::new(58_121),
            3 => *key_column += 1,
            _ => unreachable!(),
        }
        if forged >= 2 {
            assert!(crate::recovery::matching_durable_artifact_core(&recipe, &changed, source.revision()).is_none());
        } else {
            assert!(pristine.with_durable_i64_index581(index, keys_by_ordinal, &registry).is_err());
        }
    }
}

#[test]
fn cont581_single_file_rejects_missing_and_forged_i64_cores_plain_aes() {
    for encrypted in [false, true] {
        for forged in 0..4 {
            let file = durable_test_dir(&format!(
                "cont581-i64-hostile-{}-{forged}", if encrypted { "aes" } else { "plain" },
            )).with_extension("cfmd");
            let (_, registry, relation, layout, mut root) =
                scan_runtime_bundle(58_130, 68_130, &[4, 4, 8, 7]);
            let index = I64IndexBinding {
                relation, layout, key_column: 0, equivalence: sid(101),
            };
            root.cont165_install_native_i64_for_test(index, &registry).unwrap();
            let mut cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
            if forged == 0 { cores.clear(); } else {
                let kernel_durability::DurableArtifactCore::I64Index {
                    source_revision, keys_by_ordinal, ..
                } = &mut cores[0] else { panic!("expected I64 core") };
                match forged {
                    1 => keys_by_ordinal[0] = 999,
                    2 => keys_by_ordinal.pop().map(|_| ()).unwrap(),
                    3 => *source_revision = RevisionId::new(58_131),
                    _ => unreachable!(),
                }
            }
            let specs = root.durable_materialization_specs();
            let recipes = root.durable_physical_artifact_specs();
            let image = root.durable_physical_checkpoint188().unwrap();
            let encryption = if encrypted {
                kernel_durability::StorageEncryption::aes256_gcm_siv(
                    kernel_durability::StorageEncryptionKey::try_new([0x82; 32]).unwrap(),
                )
            } else { kernel_durability::StorageEncryption::None };
            let result = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
                &file, &encryption, root.revision(), &specs, &recipes, &cores, &registry,
            );
            if let Ok(mut store) = result {
                let rotated = store.rotate_checkpoint_with_exact_physical188(
                    root.revision(), &specs, &recipes, &cores, &image,
                );
                drop(store);
                if rotated.is_ok() {
                    assert!(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_policy580(
                        &file, &encryption, PhysicalRecoveryPolicy::default(),
                    ).is_err(), "forged I64 payload must fail closed: {encrypted} {forged}");
                }
            }
            let _ = std::fs::remove_file(file);
        }
    }
}

#[test]
fn cont581_i64_core_recovery_replays_wal_tail_without_rebuilding_index() {
    let dir = durable_test_dir("cont581-i64-wal");
    let (context, registry, relation, layout, mut root) =
        scan_runtime_bundle(58_140, 68_140, &[2, 2, 9]);
    let index = I64IndexBinding {
        relation, layout, key_column: 0, equivalence: sid(101),
    };
    root.cont165_install_native_i64_for_test(index, &registry).unwrap();
    let native = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &dir, &registry,
    ).unwrap();
    let delta = scan_delta(relation, &[5], &[2], &context, &registry);
    native.commit_relation_data(
        ClientTransactionId::new(58_141),
        &[RevisionRelationMutation {
            relation, delta: &delta, object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }],
        RevisionId::new(58_141),
    ).unwrap();
    let expected = native.snapshot().unwrap().physical_direct_root()
        .relation(relation).unwrap().ordered().unwrap();
    drop(native);
    let (reopened, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &dir, PhysicalRecoveryPolicy {
            max_advisor_rebuild_key_evaluations: 0,
            max_advisor_rebuild_semantic_work_units: 0,
            max_total_estimated_bytes: 0,
            max_advisor_estimated_bytes: 0,
        },
    ).unwrap();
    assert_eq!(report.rehydrated.len(), 1);
    assert!(report.rebuilt.is_empty());
    assert_eq!(report.attempted_rebuild_key_evaluations, 0);
    let snap = reopened.snapshot().unwrap();
    assert_eq!(snap.revision_id(), RevisionId::new(58_141));
    assert_eq!(snap.physical_direct_root().relation(relation).unwrap().ordered().unwrap(), expected);
    assert_eq!(snap.physical_direct_root().i64_index(index).unwrap().row_count(), 3);
    assert_eq!(snap.physical_direct_root().i64_index(index).unwrap().probe_len_for_test(2), Some(1));
    assert_eq!(snap.physical_direct_root().i64_index(index).unwrap().probe_len_for_test(5), Some(1));
    drop(snap);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont582_statistics_directory_cold_core_zero_rebuild() {
    let dir = durable_test_dir("cont582-stats-directory");
    let (_, registry, relation, layout, mut root) =
        scan_runtime_bundle(58_200, 68_200, &[2, 2, 9, 3]);
    let binding = SemanticIndexBinding {
        relation, layout,
        key_parts: vec![SemanticIndexKeyPart { column: 0, equivalence: sid(101) }],
    };
    root.cont167_install_native_statistics_for_test(binding.clone(), &registry).unwrap();
    let expected = root.physical_direct_root().durable_artifact_cores176().unwrap();
    assert!(matches!(expected.as_slice(), [kernel_durability::DurableArtifactCore::SemanticStatistics {
        encoded_keys_by_ordinal, ..
    }] if encoded_keys_by_ordinal.len() == 4));
    let masses = root.physical_direct_root().statistics_masses167(&binding, &registry).unwrap();
    let ids = root.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
    drop(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &dir, &registry,
    ).unwrap());
    let (native, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &dir, PhysicalRecoveryPolicy {
            max_advisor_rebuild_key_evaluations: 0,
            max_advisor_rebuild_semantic_work_units: 0,
            max_total_estimated_bytes: 0,
            max_advisor_estimated_bytes: 0,
        },
    ).unwrap();
    assert_eq!(report.rehydrated.len(), 1);
    assert!(matches!(report.rehydrated[0], kernel_durability::DurablePhysicalArtifactSpec::SemanticStatistics { .. }));
    assert!(report.rebuilt.is_empty());
    assert_eq!(report.attempted_rebuild_key_evaluations, 0);
    assert_eq!(report.attempted_rebuild_semantic_work_units, 0);
    let snap = native.snapshot().unwrap();
    assert_eq!(snap.physical_direct_root().relation(relation).unwrap().ordered().unwrap(), ids);
    assert_eq!(snap.physical_direct_root().statistics_masses167(&binding, &registry).unwrap(), masses);
    assert_eq!(snap.physical_direct_root().durable_artifact_cores176().unwrap(), expected);
    drop(snap);
    drop(native);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont582_statistics_single_file_plain_aes_cold_helper() {
    for encrypted in [false, true] {
        let file = durable_test_dir(if encrypted { "cont582-stats-aes" } else { "cont582-stats-plain" })
            .with_extension("cfmd");
        let (_, registry, relation, layout, mut root) =
            scan_runtime_bundle(58_210, 68_210, &[3, 1, 3, 7]);
        let binding = SemanticIndexBinding {
            relation, layout,
            key_parts: vec![SemanticIndexKeyPart { column: 0, equivalence: sid(101) }],
        };
        root.cont167_install_native_statistics_for_test(binding.clone(), &registry).unwrap();
        let specs = root.durable_materialization_specs();
        let recipes = root.durable_physical_artifact_specs();
        let cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
        let rows = root.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
        let masses = root.physical_direct_root().statistics_masses167(&binding, &registry).unwrap();
        let image = root.durable_physical_checkpoint188().unwrap();
        let encryption = if encrypted {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x82; 32]).unwrap(),
            )
        } else { kernel_durability::StorageEncryption::None };
        let mut store = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
            &file, &encryption, root.revision(), &specs, &recipes, &cores, &registry,
        ).unwrap();
        store.rotate_checkpoint_with_exact_physical188(
            root.revision(), &specs, &recipes, &cores, &image,
        ).unwrap();
        drop(store);
        let cold = crate::runtime_impl::recover_writable_single_file_checkpoint556(&file, &encryption).unwrap();
        assert_eq!(cold.physical.root().statistics_masses167(&binding, &registry).unwrap(), masses);
        assert_eq!(cold.physical.root().relation(relation).unwrap().ordered().unwrap(), rows);
        drop(cold);
        let (native, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_policy580(
            &file, &encryption, PhysicalRecoveryPolicy {
                max_advisor_rebuild_key_evaluations: 0,
                max_advisor_rebuild_semantic_work_units: 0,
                max_total_estimated_bytes: 0,
                max_advisor_estimated_bytes: 0,
            },
        ).unwrap();
        assert_eq!(report.rehydrated.len(), 1);
        assert!(report.rebuilt.is_empty());
        assert_eq!(report.attempted_rebuild_key_evaluations, 0);
        assert_eq!(native.snapshot().unwrap().physical_direct_root().durable_artifact_cores176().unwrap(), cores);
        drop(native);
        std::fs::remove_file(file).unwrap();
    }
}

#[test]
fn cont582_statistics_rejects_forged_key_cardinality_and_epoch() {
    let (_, registry, relation, layout, mut root) =
        scan_runtime_bundle(58_220, 68_220, &[4, 5, 4]);
    let binding = SemanticIndexBinding {
        relation, layout,
        key_parts: vec![SemanticIndexKeyPart { column: 0, equivalence: sid(101) }],
    };
    let pristine = root.physical_direct_root_arc_for_test326();
    root.cont167_install_native_statistics_for_test(binding.clone(), &registry).unwrap();
    let source = root.physical_direct_root();
    let cores = source.durable_artifact_cores176().unwrap();
    let recipe = root.durable_physical_artifact_specs().into_iter()
        .find(|spec| matches!(spec, kernel_durability::DurablePhysicalArtifactSpec::SemanticStatistics { .. })).unwrap();
    for forged in 0..5 {
        let mut changed = cores.clone();
        let kernel_durability::DurableArtifactCore::SemanticStatistics {
            source_revision, key_parts, encoded_keys_by_ordinal, ..
        } = &mut changed[0] else { panic!("expected statistics core") };
        match forged {
            0 => encoded_keys_by_ordinal.swap(0, 1),
            1 => { encoded_keys_by_ordinal.pop(); },
            2 => *source_revision = RevisionId::new(58_221),
            3 => key_parts[0].column = 1,
            4 => encoded_keys_by_ordinal[0] = vec![0xFF],
            _ => unreachable!(),
        }
        if forged == 0 {
            encoded_keys_by_ordinal[0] = kernel_semantics::encode_canonical_eq_key_tuple(&[
                kernel_semantics::CanonicalEqKey::I64(99),
            ]);
        }
        if forged == 2 || forged == 3 {
            assert!(crate::recovery::matching_durable_artifact_core(&recipe, &changed, source.revision()).is_none());
        } else {
            assert!(pristine.with_durable_semantic_statistics582(binding.clone(), encoded_keys_by_ordinal, &registry).is_err());
        }
    }
    let kernel_durability::DurableArtifactCore::SemanticStatistics {
        encoded_keys_by_ordinal, ..
    } = &cores[0] else { unreachable!() };
    let admitted = pristine.with_durable_semantic_statistics582(
        binding.clone(), encoded_keys_by_ordinal, &registry,
    ).unwrap();
    assert!(Arc::ptr_eq(pristine.relation(relation).unwrap(), admitted.relation(relation).unwrap()));
    assert_eq!(admitted.statistics_masses167(&binding, &registry).unwrap(),
        source.statistics_masses167(&binding, &registry).unwrap());
}

#[test]
fn cont582_statistics_single_file_rejects_missing_forged_plain_aes() {
    for encrypted in [false, true] {
        for forged in 0..4 {
            let file = durable_test_dir(&format!("cont582-stats-hostile-{}-{forged}", if encrypted { "aes" } else { "plain" }))
                .with_extension("cfmd");
            let (_, registry, relation, layout, mut root) =
                scan_runtime_bundle(58_230, 68_230, &[4, 4, 8, 7]);
            let binding = SemanticIndexBinding {
                relation, layout,
                key_parts: vec![SemanticIndexKeyPart { column: 0, equivalence: sid(101) }],
            };
            root.cont167_install_native_statistics_for_test(binding, &registry).unwrap();
            let mut cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
            if forged == 0 { cores.clear(); } else {
                let kernel_durability::DurableArtifactCore::SemanticStatistics {
                    source_revision, encoded_keys_by_ordinal, ..
                } = &mut cores[0] else { panic!("expected statistics core") };
                match forged {
                    1 => encoded_keys_by_ordinal[0] = kernel_semantics::encode_canonical_eq_key_tuple(&[
                        kernel_semantics::CanonicalEqKey::I64(999),
                    ]),
                    2 => { encoded_keys_by_ordinal.pop(); },
                    3 => *source_revision = RevisionId::new(58_231),
                    _ => unreachable!(),
                }
            }
            let specs = root.durable_materialization_specs();
            let recipes = root.durable_physical_artifact_specs();
            let image = root.durable_physical_checkpoint188().unwrap();
            let encryption = if encrypted {
                kernel_durability::StorageEncryption::aes256_gcm_siv(
                    kernel_durability::StorageEncryptionKey::try_new([0x83; 32]).unwrap(),
                )
            } else { kernel_durability::StorageEncryption::None };
            let result = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
                &file, &encryption, root.revision(), &specs, &recipes, &cores, &registry,
            );
            if let Ok(mut store) = result {
                let rotated = store.rotate_checkpoint_with_exact_physical188(
                    root.revision(), &specs, &recipes, &cores, &image,
                );
                drop(store);
                if rotated.is_ok() {
                    assert!(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_policy580(
                        &file, &encryption, PhysicalRecoveryPolicy::default(),
                    ).is_err(), "forged statistics payload must fail closed: {encrypted} {forged}");
                }
            }
            let _ = std::fs::remove_file(file);
        }
    }
}

#[test]
fn cont582_statistics_wal_tail_updates_native_masses() {
    let dir = durable_test_dir("cont582-stats-wal");
    let (context, registry, relation, layout, mut root) =
        scan_runtime_bundle(58_240, 68_240, &[2, 2, 9]);
    let binding = SemanticIndexBinding {
        relation, layout,
        key_parts: vec![SemanticIndexKeyPart { column: 0, equivalence: sid(101) }],
    };
    root.cont167_install_native_statistics_for_test(binding.clone(), &registry).unwrap();
    let native = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &dir, &registry,
    ).unwrap();
    let delta = scan_delta(relation, &[5], &[2], &context, &registry);
    native.commit_relation_data(
        ClientTransactionId::new(58_241),
        &[RevisionRelationMutation {
            relation, delta: &delta, object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }],
        RevisionId::new(58_241),
    ).unwrap();
    let before = native.snapshot().unwrap();
    let rows = before.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
    let masses = before.physical_direct_root().statistics_masses167(&binding, &registry).unwrap();
    drop(before);
    drop(native);
    let (reopened, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &dir, PhysicalRecoveryPolicy {
            max_advisor_rebuild_key_evaluations: 0,
            max_advisor_rebuild_semantic_work_units: 0,
            max_total_estimated_bytes: 0,
            max_advisor_estimated_bytes: 0,
        },
    ).unwrap();
    assert_eq!(report.rehydrated.len(), 1);
    assert!(report.rebuilt.is_empty());
    let snap = reopened.snapshot().unwrap();
    assert_eq!(snap.physical_direct_root().relation(relation).unwrap().ordered().unwrap(), rows);
    assert_eq!(snap.physical_direct_root().statistics_masses167(&binding, &registry).unwrap(), masses);
    drop(snap);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont582_statistics_and_i64_cores_share_one_physical_directory_source() {
    let dir = durable_test_dir("cont582-stats-i64-mixed");
    let (_, registry, relation, layout, mut root) =
        scan_runtime_bundle(58_250, 68_250, &[1, 2, 1, 3]);
    let index = I64IndexBinding {
        relation, layout, key_column: 0, equivalence: sid(101),
    };
    let binding = SemanticIndexBinding {
        relation, layout,
        key_parts: vec![
            SemanticIndexKeyPart { column: 0, equivalence: sid(101) },
            SemanticIndexKeyPart { column: 0, equivalence: sid(101) },
        ],
    };
    root.cont165_install_native_i64_for_test(index, &registry).unwrap();
    root.cont167_install_native_statistics_for_test(binding.clone(), &registry).unwrap();
    let source = root.physical_direct_root();
    let rows = source.relation(relation).unwrap().ordered().unwrap();
    let masses = source.statistics_masses167(&binding, &registry).unwrap();
    let cores = source.durable_artifact_cores176().unwrap();
    assert_eq!(cores.len(), 2);
    assert!(matches!(&cores[0], kernel_durability::DurableArtifactCore::SemanticStatistics { key_parts, .. } if key_parts.len() == 2));
    assert!(matches!(&cores[1], kernel_durability::DurableArtifactCore::I64Index { .. }));
    drop(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &dir, &registry,
    ).unwrap());
    let (native, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &dir, PhysicalRecoveryPolicy {
            max_advisor_rebuild_key_evaluations: 0,
            max_advisor_rebuild_semantic_work_units: 0,
            max_total_estimated_bytes: 0,
            max_advisor_estimated_bytes: 0,
        },
    ).unwrap();
    assert_eq!(report.rehydrated.len(), 2);
    assert!(report.rebuilt.is_empty());
    let snap = native.snapshot().unwrap();
    assert_eq!(snap.physical_direct_root().relation(relation).unwrap().ordered().unwrap(), rows);
    assert_eq!(snap.physical_direct_root().i64_index(index).unwrap().row_count(), rows.len());
    assert_eq!(snap.physical_direct_root().statistics_masses167(&binding, &registry).unwrap(), masses);
    assert_eq!(snap.physical_direct_root().durable_artifact_cores176().unwrap(), cores);
    drop(snap);
    drop(native);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont583_quotient_directory_cold_core_preserves_physical_ids() {
    let dir = durable_test_dir("cont583-quotient-directory");
    let (_, registry, relation, layout, mut root) =
        scan_runtime_bundle(58_300, 68_300, &[2, 2, 5, 3]);
    let binding = SemanticIndexBinding::single(relation, layout, 0, sid(101));
    root.cont192_install_direct_quotient_for_test(binding.clone(), &registry).unwrap();
    let source = root.physical_direct_root();
    let rows = source.relation(relation).unwrap().ordered().unwrap();
    let expected = source.durable_artifact_cores176().unwrap();
    assert!(matches!(expected.as_slice(), [kernel_durability::DurableArtifactCore::SemanticQuotientFactor {
        encoded_keys_by_ordinal, ..
    }] if encoded_keys_by_ordinal.len() == 4));
    let stats = source.quotient_statistics166(&binding, &registry).unwrap();
    let keys = rows.iter().map(|(id, _)| source.quotient_row_key166(&binding, *id, &registry).unwrap())
        .collect::<Vec<_>>();
    drop(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &dir, &registry,
    ).unwrap());
    let (reopened, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &dir, PhysicalRecoveryPolicy {
            max_advisor_rebuild_key_evaluations: 0,
            max_advisor_rebuild_semantic_work_units: 0,
            max_total_estimated_bytes: 0,
            max_advisor_estimated_bytes: 0,
        },
    ).unwrap();
    assert_eq!(report.rehydrated.len(), 1);
    assert!(matches!(&report.rehydrated[0], kernel_durability::DurablePhysicalArtifactSpec::SemanticQuotientFactor { .. }));
    assert!(report.rebuilt.is_empty());
    assert_eq!(report.attempted_rebuild_key_evaluations, 0);
    let snap = reopened.snapshot().unwrap();
    let target = snap.physical_direct_root();
    assert_eq!(target.relation(relation).unwrap().ordered().unwrap(), rows);
    assert_eq!(target.quotient_statistics166(&binding, &registry).unwrap(), stats);
    assert_eq!(target.durable_artifact_cores176().unwrap(), expected);
    for ((id, _), key) in rows.iter().zip(keys) {
        assert_eq!(target.quotient_row_key166(&binding, *id, &registry).unwrap(), key);
    }
    drop(snap);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont583_quotient_single_file_plain_aes_and_cold_helper() {
    for encrypted in [false, true] {
        let file = durable_test_dir(if encrypted { "cont583-quotient-aes" } else { "cont583-quotient-plain" })
            .with_extension("cfmd");
        let (_, registry, relation, layout, mut root) =
            scan_runtime_bundle(58_310, 68_310, &[4, 6, 4, 8]);
        let binding = SemanticIndexBinding::single(relation, layout, 0, sid(101));
        root.cont192_install_direct_quotient_for_test(binding.clone(), &registry).unwrap();
        let specs = root.durable_materialization_specs();
        let recipes = root.durable_physical_artifact_specs();
        let cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
        let rows = root.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
        let image = root.durable_physical_checkpoint188().unwrap();
        let encryption = if encrypted {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x85; 32]).unwrap(),
            )
        } else { kernel_durability::StorageEncryption::None };
        let mut store = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
            &file, &encryption, root.revision(), &specs, &recipes, &cores, &registry,
        ).unwrap();
        store.rotate_checkpoint_with_exact_physical188(
            root.revision(), &specs, &recipes, &cores, &image,
        ).unwrap();
        drop(store);
        let cold = crate::runtime_impl::recover_writable_single_file_checkpoint556(&file, &encryption).unwrap();
        assert_eq!(cold.physical.root().relation(relation).unwrap().ordered().unwrap(), rows);
        assert_eq!(cold.physical.root().durable_artifact_cores176().unwrap(), cores);
        drop(cold);
        let (reopened, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_policy580(
            &file, &encryption, PhysicalRecoveryPolicy::default(),
        ).unwrap();
        assert_eq!(report.rehydrated.len(), 1);
        assert!(report.rebuilt.is_empty());
        let snap = reopened.snapshot().unwrap();
        assert_eq!(snap.physical_direct_root().quotient_statistics166(&binding, &registry).unwrap().row_count, 4);
        assert_eq!(snap.physical_direct_root().durable_artifact_cores176().unwrap(), cores);
        drop(snap);
        drop(reopened);
        std::fs::remove_file(file).unwrap();
    }
}

#[test]
fn cont583_quotient_core_rejects_forged_key_arity_cardinality_revision_and_binding() {
    let (_, registry, relation, layout, mut root) =
        scan_runtime_bundle(58_320, 68_320, &[1, 3, 1]);
    let binding = SemanticIndexBinding::single(relation, layout, 0, sid(101));
    let pristine = root.physical_direct_root_arc_for_test326();
    root.cont192_install_direct_quotient_for_test(binding.clone(), &registry).unwrap();
    let expected = root.physical_direct_root().durable_artifact_cores176().unwrap();
    let kernel_durability::DurableArtifactCore::SemanticQuotientFactor {
        encoded_keys_by_ordinal: original_keys, ..
    } = &expected[0] else { panic!("expected quotient core") };
    for case in 0..5 {
        let mut altered = expected.clone();
        let kernel_durability::DurableArtifactCore::SemanticQuotientFactor {
            source_revision, key_parts, encoded_keys_by_ordinal, ..
        } = &mut altered[0] else { unreachable!() };
        match case {
            0 => encoded_keys_by_ordinal[0] = kernel_semantics::encode_canonical_eq_key_tuple(&[
                kernel_semantics::CanonicalEqKey::I64(9),
            ]),
            1 => { encoded_keys_by_ordinal.pop(); },
            2 => { *source_revision = RevisionId::new(58_321); },
            3 => { key_parts[0].column = 1; },
            4 => encoded_keys_by_ordinal[0] = kernel_semantics::encode_canonical_eq_key_tuple(&[
                kernel_semantics::CanonicalEqKey::I64(1),
                kernel_semantics::CanonicalEqKey::I64(1),
            ]),
            _ => unreachable!(),
        }
        let recipe = &root.durable_physical_artifact_specs()[1];
        if case == 2 || case == 3 {
            assert!(crate::recovery::matching_durable_artifact_core(recipe, &altered, pristine.revision()).is_none());
        } else {
            assert!(pristine.with_durable_semantic_quotient583(binding.clone(), encoded_keys_by_ordinal, &registry).is_err());
        }
    }
    let recovered = pristine.with_durable_semantic_quotient583(binding.clone(), original_keys, &registry).unwrap();
    assert!(std::sync::Arc::ptr_eq(
        pristine.relation(relation).unwrap(), recovered.relation(relation).unwrap(),
    ));
    assert_eq!(recovered.quotient_statistics166(&binding, &registry).unwrap().row_count, 3);
}

#[test]
fn cont583_quotient_single_file_rejects_missing_or_forged_core_plain_aes() {
    for encrypted in [false, true] {
        for forged in 0..4 {
            let file = durable_test_dir(&format!("cont583-quotient-hostile-{}-{forged}", if encrypted { "aes" } else { "plain" }))
                .with_extension("cfmd");
            let (_, registry, relation, layout, mut root) =
                scan_runtime_bundle(58_330, 68_330, &[4, 4, 8, 7]);
            let binding = SemanticIndexBinding::single(relation, layout, 0, sid(101));
            root.cont192_install_direct_quotient_for_test(binding, &registry).unwrap();
            let mut cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
            if forged == 0 { cores.clear(); } else {
                let kernel_durability::DurableArtifactCore::SemanticQuotientFactor {
                    source_revision, encoded_keys_by_ordinal, ..
                } = &mut cores[0] else { panic!("expected quotient core") };
                match forged {
                    1 => encoded_keys_by_ordinal[0] = kernel_semantics::encode_canonical_eq_key_tuple(&[
                        kernel_semantics::CanonicalEqKey::I64(999),
                    ]),
                    2 => { encoded_keys_by_ordinal.pop(); },
                    3 => *source_revision = RevisionId::new(58_331),
                    _ => unreachable!(),
                }
            }
            let specs = root.durable_materialization_specs();
            let recipes = root.durable_physical_artifact_specs();
            let image = root.durable_physical_checkpoint188().unwrap();
            let encryption = if encrypted {
                kernel_durability::StorageEncryption::aes256_gcm_siv(
                    kernel_durability::StorageEncryptionKey::try_new([0x86; 32]).unwrap(),
                )
            } else { kernel_durability::StorageEncryption::None };
            let result = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
                &file, &encryption, root.revision(), &specs, &recipes, &cores, &registry,
            );
            if let Ok(mut store) = result {
                let rotated = store.rotate_checkpoint_with_exact_physical188(
                    root.revision(), &specs, &recipes, &cores, &image,
                );
                drop(store);
                if rotated.is_ok() {
                    assert!(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_policy580(
                        &file, &encryption, PhysicalRecoveryPolicy::default(),
                    ).is_err(), "forged quotient core must fail closed: {encrypted} {forged}");
                }
            }
            let _ = std::fs::remove_file(file);
        }
    }
}

#[test]
fn cont583_quotient_wal_tail_updates_retained_ids_and_masses() {
    let dir = durable_test_dir("cont583-quotient-wal");
    let (context, registry, relation, layout, mut root) =
        scan_runtime_bundle(58_340, 68_340, &[2, 2, 9]);
    let binding = SemanticIndexBinding::single(relation, layout, 0, sid(101));
    root.cont192_install_direct_quotient_for_test(binding.clone(), &registry).unwrap();
    let native = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &dir, &registry,
    ).unwrap();
    let delta = scan_delta(relation, &[5], &[2], &context, &registry);
    native.commit_relation_data(
        ClientTransactionId::new(58_341),
        &[RevisionRelationMutation {
            relation, delta: &delta, object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }], RevisionId::new(58_341),
    ).unwrap();
    let before = native.snapshot().unwrap();
    let expected_rows = before.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
    let expected_cores = before.physical_direct_root().durable_artifact_cores176().unwrap();
    drop(before);
    drop(native);
    let (reopened, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &dir, PhysicalRecoveryPolicy::default(),
    ).unwrap();
    assert_eq!(report.rehydrated.len(), 1);
    assert!(report.rebuilt.is_empty());
    let snap = reopened.snapshot().unwrap();
    let target = snap.physical_direct_root();
    assert_eq!(target.relation(relation).unwrap().ordered().unwrap(), expected_rows);
    assert_eq!(target.durable_artifact_cores176().unwrap(), expected_cores);
    assert_eq!(target.quotient_statistics166(&binding, &registry).unwrap().row_count, 3);
    drop(snap);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont583_all_four_native_artifact_families_share_one_source() {
    let dir = durable_test_dir("cont583-four-cores");
    let (_, registry, relation, layout, mut root) =
        scan_runtime_bundle(58_350, 68_350, &[1, 2, 1, 3]);
    let index = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
    let binding = SemanticIndexBinding {
        relation, layout,
        key_parts: vec![
            SemanticIndexKeyPart { column: 0, equivalence: sid(101) },
            SemanticIndexKeyPart { column: 0, equivalence: sid(101) },
        ],
    };
    root.cont165_install_native_i64_for_test(index, &registry).unwrap();
    root.cont167_install_native_statistics_for_test(binding.clone(), &registry).unwrap();
    root.cont192_install_direct_quotient_for_test(binding.clone(), &registry).unwrap();
    root.cont192_install_direct_observable_for_test(binding.clone(), &registry).unwrap();
    let source = root.physical_direct_root();
    let cores = source.durable_artifact_cores176().unwrap();
    assert_eq!(cores.len(), 4);
    let rows = source.relation(relation).unwrap().ordered().unwrap();
    drop(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &dir, &registry,
    ).unwrap());
    let (reopened, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &dir, PhysicalRecoveryPolicy::default(),
    ).unwrap();
    assert_eq!(report.rehydrated.len(), 4);
    assert!(report.rebuilt.is_empty());
    let snap = reopened.snapshot().unwrap();
    let target = snap.physical_direct_root();
    assert_eq!(target.relation(relation).unwrap().ordered().unwrap(), rows);
    assert_eq!(target.durable_artifact_cores176().unwrap(), cores);
    assert_eq!(target.i64_index(index).unwrap().row_count(), rows.len());
    assert_eq!(target.quotient_statistics166(&binding, &registry).unwrap().row_count, rows.len());
    assert_eq!(target.statistics_masses167(&binding, &registry).unwrap().iter().map(|(_, mass)| *mass).sum::<usize>(), rows.len());
    drop(snap);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont584_native_directory_restores_exact_advisor_provenance_across_all_four_cores() {
    let dir = durable_test_dir("cont584-native-directory-provenance");
    let (_, registry, relation, layout, mut root) =
        scan_runtime_bundle(58_400, 68_400, &[1, 2, 1, 3]);
    let i64_binding = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
    let semantic = SemanticIndexBinding::single(relation, layout, 0, sid(101));
    root.cont192_install_direct_i64_for_test(i64_binding, &registry).unwrap();
    root.cont192_install_direct_statistics_for_test(semantic.clone(), &registry).unwrap();
    root.cont192_install_direct_quotient_for_test(semantic.clone(), &registry).unwrap();
    root.cont192_install_direct_observable_for_test(semantic.clone(), &registry).unwrap();
    let managed_i64 = UnifiedArtifactId::I64Index(i64_binding);
    let managed_quotient = UnifiedArtifactId::semantic_quotient(semantic.clone());
    root.cont192_mark_direct_advisor_for_test(managed_i64.clone()).unwrap();
    root.cont192_mark_direct_advisor_for_test(managed_quotient.clone()).unwrap();
    let expected_recipes = root.durable_physical_artifact_specs();
    let expected_cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
    let expected_rows = root.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
    drop(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &dir, &registry,
    ).unwrap());
    let (reopened, report) =
        DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
            &dir, PhysicalRecoveryPolicy::default(),
        ).unwrap();
    assert_eq!(report.rehydrated.len(), 4);
    assert_eq!(report.attempted_rebuild_key_evaluations, 0);
    assert!(report.advisor_estimated_bytes > 0);
    assert!(report.total_estimated_bytes_after >= report.advisor_estimated_bytes);
    let snap = reopened.snapshot().unwrap();
    let physical = snap.physical_direct_root();
    assert_eq!(report.advisor_estimated_bytes, physical.advisor_estimated_retained_bytes584().unwrap());
    assert_eq!(physical.durable_physical_artifact_specs176(), expected_recipes);
    assert_eq!(physical.durable_artifact_cores176().unwrap(), expected_cores);
    assert_eq!(physical.relation(relation).unwrap().ordered().unwrap(), expected_rows);
    let managed = physical.advisor_managed_artifacts_for_test();
    assert_eq!(managed.len(), 2);
    assert!(managed.contains(&managed_i64));
    assert!(managed.contains(&managed_quotient));
    assert!(!managed.contains(&UnifiedArtifactId::semantic_cardinality(semantic.clone())));
    assert!(!managed.contains(&UnifiedArtifactId::semantic_observable(semantic)));
    drop(snap);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont584_native_single_file_restores_advisor_provenance_plain_aes_and_cold_helper() {
    for encrypted in [false, true] {
        let file = durable_test_dir(if encrypted {
            "cont584-native-provenance-aes"
        } else {
            "cont584-native-provenance-plain"
        }).with_extension("cfmd");
        let (_, registry, relation, layout, mut root) =
            scan_runtime_bundle(58_410, 68_410, &[4, 6, 4, 8]);
        let i64_binding = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
        let semantic = SemanticIndexBinding::single(relation, layout, 0, sid(101));
        root.cont192_install_direct_i64_for_test(i64_binding, &registry).unwrap();
        root.cont192_install_direct_statistics_for_test(semantic.clone(), &registry).unwrap();
        root.cont192_install_direct_quotient_for_test(semantic.clone(), &registry).unwrap();
        root.cont192_install_direct_observable_for_test(semantic.clone(), &registry).unwrap();
        let managed_i64 = UnifiedArtifactId::I64Index(i64_binding);
        let managed_statistics = UnifiedArtifactId::semantic_cardinality(semantic.clone());
        let managed_observable = UnifiedArtifactId::semantic_observable(semantic.clone());
        root.cont192_mark_direct_advisor_for_test(managed_i64.clone()).unwrap();
        root.cont192_mark_direct_advisor_for_test(managed_statistics.clone()).unwrap();
        root.cont192_mark_direct_advisor_for_test(managed_observable.clone()).unwrap();
        let specs = root.durable_materialization_specs();
        let recipes = root.durable_physical_artifact_specs();
        let cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
        let image = root.durable_physical_checkpoint188().unwrap();
        let encryption = if encrypted {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x84; 32]).unwrap(),
            )
        } else { kernel_durability::StorageEncryption::None };
        let mut store = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
            &file, &encryption, root.revision(), &specs, &recipes, &cores, &registry,
        ).unwrap();
        store.rotate_checkpoint_with_exact_physical188(
            root.revision(), &specs, &recipes, &cores, &image,
        ).unwrap();
        drop(store);
        let cold = crate::runtime_impl::recover_writable_single_file_checkpoint556(&file, &encryption).unwrap();
        assert_eq!(cold.physical.root().durable_physical_artifact_specs176(), recipes);
        assert_eq!(cold.physical.root().durable_artifact_cores176().unwrap(), cores);
        drop(cold);
        let (reopened, report) =
            DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_policy580(
                &file, &encryption, PhysicalRecoveryPolicy::default(),
            ).unwrap();
        assert_eq!(report.rehydrated.len(), 4);
        assert!(report.rebuilt.is_empty());
        assert!(report.advisor_estimated_bytes > 0);
        assert!(report.total_estimated_bytes_after >= report.advisor_estimated_bytes);
        let snap = reopened.snapshot().unwrap();
        let physical = snap.physical_direct_root();
        assert_eq!(report.advisor_estimated_bytes, physical.advisor_estimated_retained_bytes584().unwrap());
        assert_eq!(physical.durable_physical_artifact_specs176(), recipes);
        assert_eq!(physical.durable_artifact_cores176().unwrap(), cores);
        let managed = physical.advisor_managed_artifacts_for_test();
        assert_eq!(managed.len(), 3);
        assert!(managed.contains(&managed_i64));
        assert!(managed.contains(&managed_statistics));
        assert!(managed.contains(&managed_observable));
        assert!(!managed.contains(&UnifiedArtifactId::semantic_quotient(semantic)));
        drop(snap);
        drop(reopened);
        std::fs::remove_file(file).unwrap();
    }
}

#[test]
fn cont584_native_advisor_provenance_survives_second_checkpoint_generation() {
    let dir = durable_test_dir("cont584-native-provenance-second-checkpoint");
    let (_, registry, relation, layout, mut root) =
        scan_runtime_bundle(58_420, 68_420, &[8, 5, 8, 2]);
    let i64_binding = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
    let semantic = SemanticIndexBinding::single(relation, layout, 0, sid(101));
    root.cont192_install_direct_i64_for_test(i64_binding, &registry).unwrap();
    root.cont192_install_direct_statistics_for_test(semantic.clone(), &registry).unwrap();
    root.cont192_install_direct_observable_for_test(semantic.clone(), &registry).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::I64Index(i64_binding)).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_observable(semantic.clone())).unwrap();
    let expected_recipes = root.durable_physical_artifact_specs();
    let expected_cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
    let initial = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &dir, &registry,
    ).unwrap();
    initial.checkpoint_rowless458().unwrap();
    drop(initial);
    let (first, report) =
        DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
            &dir, PhysicalRecoveryPolicy::default(),
        ).unwrap();
    assert_eq!(report.rehydrated.len(), 3);
    assert_eq!(first.snapshot().unwrap().physical_direct_root().durable_physical_artifact_specs176(), expected_recipes);
    first.checkpoint_rowless458().unwrap();
    drop(first);
    let (second, report) =
        DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
            &dir, PhysicalRecoveryPolicy::default(),
        ).unwrap();
    assert_eq!(report.rehydrated.len(), 3);
    assert!(report.advisor_estimated_bytes > 0);
    let snapshot = second.snapshot().unwrap();
    let physical = snapshot.physical_direct_root();
    assert_eq!(physical.durable_physical_artifact_specs176(), expected_recipes);
    assert_eq!(physical.durable_artifact_cores176().unwrap(), expected_cores);
    assert_eq!(physical.advisor_managed_artifacts_for_test().len(), 2);
    assert!(!physical.advisor_managed_artifacts_for_test().contains(
        &UnifiedArtifactId::semantic_cardinality(semantic),
    ));
    drop(snapshot);
    drop(second);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont585_directory_verified_budget_projection_keeps_manual_pins() {
    let dir = durable_test_dir("cont585-dir-projection");
    let (_, registry, relation, layout, mut root) =
        scan_runtime_bundle(58_510, 68_510, &[5, 4, 5, 6]);
    let i64_binding = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
    let semantic = SemanticIndexBinding::single(relation, layout, 0, sid(101));
    root.cont192_install_direct_i64_for_test(i64_binding, &registry).unwrap();
    root.cont192_install_direct_quotient_for_test(semantic.clone(), &registry).unwrap();
    root.cont192_install_direct_statistics_for_test(semantic.clone(), &registry).unwrap();
    root.cont192_install_direct_observable_for_test(semantic.clone(), &registry).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::I64Index(i64_binding)).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_cardinality(semantic.clone())).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_observable(semantic.clone())).unwrap();
    let runtime = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &dir, &registry,
    ).unwrap();
    runtime.checkpoint_rowless458().unwrap();
    drop(runtime);
    let (limited, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &dir, PhysicalRecoveryPolicy {
            max_advisor_rebuild_key_evaluations: 0,
            max_advisor_rebuild_semantic_work_units: 0,
            max_total_estimated_bytes: 0,
            max_advisor_estimated_bytes: 0,
        },
    ).unwrap();
    assert_eq!(report.rehydrated.len(), 1);
    assert_eq!(report.skipped_estimated_byte_budget.len(), 3);
    assert_eq!(report.deferred_advisor_artifacts().len(), 3);
    assert_eq!(report.advisor_estimated_bytes, 0);
    assert!(report.rebuilt.is_empty());
    assert_eq!(report.attempted_rebuild_key_evaluations, 0);
    let snapshot = limited.snapshot().unwrap();
    let physical = snapshot.physical_direct_root();
    assert_eq!(physical.durable_artifact_cores176().unwrap().len(), 1);
    assert!(physical.advisor_managed_artifacts_for_test().is_empty());
    assert_eq!(physical.quotient_statistics166(&semantic, &registry).unwrap().row_count, 4);
    assert_eq!(physical.relation(relation).unwrap().ordered().unwrap().len(), 4);
    drop(snapshot);
    limited.checkpoint_rowless458().unwrap();
    drop(limited);
    let (reopened, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &dir, PhysicalRecoveryPolicy::default(),
    ).unwrap();
    assert_eq!(report.rehydrated.len(), 1);
    assert!(report.skipped_estimated_byte_budget.is_empty());
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont585_single_file_verified_budget_projection_plain_and_aes() {
    for encrypted in [false, true] {
        let file = durable_test_dir(if encrypted {
            "cont585-budget-aes"
        } else {
            "cont585-budget-plain"
        }).with_extension("cfmd");
        let (_, registry, relation, layout, mut root) =
            scan_runtime_bundle(58_520, 68_520, &[2, 8, 8, 1]);
        let i64_binding = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
        let semantic = SemanticIndexBinding::single(relation, layout, 0, sid(101));
        root.cont192_install_direct_i64_for_test(i64_binding, &registry).unwrap();
        root.cont192_install_direct_quotient_for_test(semantic.clone(), &registry).unwrap();
        root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::I64Index(i64_binding)).unwrap();
        let specs = root.durable_materialization_specs();
        let recipes = root.durable_physical_artifact_specs();
        let cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
        let image = root.durable_physical_checkpoint188().unwrap();
        let encryption = if encrypted {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x85; 32]).unwrap(),
            )
        } else { kernel_durability::StorageEncryption::None };
        let mut store = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
            &file, &encryption, root.revision(), &specs, &recipes, &cores, &registry,
        ).unwrap();
        store.rotate_checkpoint_with_exact_physical188(
            root.revision(), &specs, &recipes, &cores, &image,
        ).unwrap();
        drop(store);
        let (limited, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_policy580(
            &file, &encryption, PhysicalRecoveryPolicy {
                max_advisor_rebuild_key_evaluations: 0,
                max_advisor_rebuild_semantic_work_units: 0,
                max_total_estimated_bytes: 0,
                max_advisor_estimated_bytes: 0,
            },
        ).unwrap();
        assert_eq!(report.rehydrated.len(), 1);
        assert_eq!(report.skipped_estimated_byte_budget.len(), 1);
        assert_eq!(report.advisor_estimated_bytes, 0);
        let snapshot = limited.snapshot().unwrap();
        let physical = snapshot.physical_direct_root();
        assert!(physical.advisor_managed_artifacts_for_test().is_empty());
        assert_eq!(physical.durable_artifact_cores176().unwrap().len(), 1);
        assert_eq!(physical.quotient_statistics166(&semantic, &registry).unwrap().row_count, 4);
        drop(snapshot);
        limited.checkpoint_rowless458().unwrap();
        drop(limited);
        let (again, again_report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_policy580(
            &file, &encryption, PhysicalRecoveryPolicy::default(),
        ).unwrap();
        assert_eq!(again_report.rehydrated.len(), 1);
        assert_eq!(again.snapshot().unwrap().physical_direct_root().durable_artifact_cores176().unwrap().len(), 1);
        drop(again);
        std::fs::remove_file(file).unwrap();
    }
}

#[test]
fn cont585_advisor_partial_byte_admission_is_deterministic() {
    let dir = durable_test_dir("cont585-advisor-partial-budget");
    let (_, registry, relation, layout, mut root) =
        scan_runtime_bundle(58_530, 68_530, &[1, 5, 9, 5]);
    let i64_binding = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
    let semantic = SemanticIndexBinding::single(relation, layout, 0, sid(101));
    let i64_identity = UnifiedArtifactId::I64Index(i64_binding);
    let observable_identity = UnifiedArtifactId::semantic_observable(semantic.clone());
    root.cont192_install_direct_i64_for_test(i64_binding, &registry).unwrap();
    root.cont192_install_direct_observable_for_test(semantic, &registry).unwrap();
    root.cont192_mark_direct_advisor_for_test(i64_identity.clone()).unwrap();
    root.cont192_mark_direct_advisor_for_test(observable_identity.clone()).unwrap();
    let full = root.physical_direct_root_arc_for_test326();
    let without_i64 = full.without_advisor_derivative585(&i64_identity).unwrap();
    let without_observable = full.without_advisor_derivative585(&observable_identity).unwrap();
    let cap = without_i64.advisor_estimated_retained_bytes584().unwrap().max(
        without_observable.advisor_estimated_retained_bytes584().unwrap(),
    );
    assert!(full.advisor_estimated_retained_bytes584().unwrap() > cap);
    drop(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &dir, &registry,
    ).unwrap());
    let (reopened, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &dir, PhysicalRecoveryPolicy { max_advisor_estimated_bytes: cap, ..PhysicalRecoveryPolicy::default() },
    ).unwrap();
    assert_eq!(report.rehydrated.len(), 1);
    assert_eq!(report.skipped_estimated_byte_budget.len(), 1);
    assert!(report.advisor_estimated_bytes > 0);
    assert!(report.advisor_estimated_bytes <= cap);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont585_forged_skipped_advisor_core_fails_closed_plain_aes() {
    for encrypted in [false, true] {
        let file = durable_test_dir(if encrypted {
            "cont585-forged-skip-aes"
        } else {
            "cont585-forged-skip-plain"
        }).with_extension("cfmd");
        let (_, registry, relation, layout, mut root) =
            scan_runtime_bundle(58_540, 68_540, &[4, 8, 7]);
        let i64_binding = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
        root.cont192_install_direct_i64_for_test(i64_binding, &registry).unwrap();
        root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::I64Index(i64_binding)).unwrap();
        let specs = root.durable_materialization_specs();
        let recipes = root.durable_physical_artifact_specs();
        let mut cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
        let kernel_durability::DurableArtifactCore::I64Index { keys_by_ordinal, .. } = &mut cores[0] else {
            panic!("expected I64 core")
        };
        keys_by_ordinal[0] = 999_999;
        let image = root.durable_physical_checkpoint188().unwrap();
        let encryption = if encrypted {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x8a; 32]).unwrap(),
            )
        } else { kernel_durability::StorageEncryption::None };
        let created = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
            &file, &encryption, root.revision(), &specs, &recipes, &cores, &registry,
        );
        if let Ok(mut store) = created {
            let rotated = store.rotate_checkpoint_with_exact_physical188(
                root.revision(), &specs, &recipes, &cores, &image,
            );
            drop(store);
            if rotated.is_ok() {
                assert!(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_policy580(
                    &file, &encryption, PhysicalRecoveryPolicy {
                        max_total_estimated_bytes: 0,
                        max_advisor_estimated_bytes: 0,
                        ..PhysicalRecoveryPolicy::default()
                    },
                ).is_err(), "forged advisor core must not bypass verification through budget skip");
            }
        }
        let _ = std::fs::remove_file(file);
    }
}

#[test]
fn cont585_wal_tail_after_budget_skip_retains_source_issued_rows() {
    let dir = durable_test_dir("cont585-wal-tail-budget");
    let (context, registry, relation, layout, mut root) =
        scan_runtime_bundle(58_550, 68_550, &[2, 2, 9]);
    let i64_binding = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
    let quotient = SemanticIndexBinding::single(relation, layout, 0, sid(101));
    root.cont192_install_direct_i64_for_test(i64_binding, &registry).unwrap();
    root.cont192_install_direct_quotient_for_test(quotient.clone(), &registry).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::I64Index(i64_binding)).unwrap();
    let runtime = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &dir, &registry,
    ).unwrap();
    let delta = scan_delta(relation, &[5], &[2], &context, &registry);
    runtime.commit_relation_data(
        ClientTransactionId::new(58_551),
        &[RevisionRelationMutation {
            relation, delta: &delta, object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }],
        RevisionId::new(58_551),
    ).unwrap();
    let expected = runtime.snapshot().unwrap().physical_direct_root().relation(relation).unwrap().ordered().unwrap();
    drop(runtime);
    let (reopened, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &dir, PhysicalRecoveryPolicy {
            max_advisor_estimated_bytes: 0,
            max_total_estimated_bytes: 0,
            ..PhysicalRecoveryPolicy::default()
        },
    ).unwrap();
    assert_eq!(report.skipped_estimated_byte_budget.len(), 1);
    assert_eq!(report.rehydrated.len(), 1);
    let snapshot = reopened.snapshot().unwrap();
    assert_eq!(snapshot.physical_direct_root().relation(relation).unwrap().ordered().unwrap(), expected);
    assert_eq!(snapshot.physical_direct_root().quotient_statistics166(&quotient, &registry).unwrap().row_count, 3);
    drop(snapshot);
    reopened.checkpoint_rowless458().unwrap();
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont586_nonmaterializing_four_core_verification_rejects_forged_ordinals() {
    let (_, registry, relation, layout, mut root) =
        scan_runtime_bundle(58_600, 68_600, &[7, 3, 7, 9]);
    let index = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
    let semantic = SemanticIndexBinding::single(relation, layout, 0, sid(101));
    root.cont192_install_direct_i64_for_test(index, &registry).unwrap();
    root.cont192_install_direct_quotient_for_test(semantic.clone(), &registry).unwrap();
    root.cont192_install_direct_statistics_for_test(semantic.clone(), &registry).unwrap();
    root.cont192_install_direct_observable_for_test(semantic, &registry).unwrap();
    let source = root.physical_direct_root();
    let recipes = source.durable_physical_artifact_specs176();
    let cores = source.durable_artifact_cores176().unwrap();
    let mut checked = 0;
    for recipe in &recipes {
        if matches!(recipe, kernel_durability::DurablePhysicalArtifactSpec::RelationLayout { .. }) {
            continue;
        }
        let core = crate::recovery::matching_durable_artifact_core(recipe, &cores, source.revision()).unwrap();
        source.verify_unmaterialized_core586(recipe, core, &registry).unwrap();
        let mut forged = core.clone();
        match &mut forged {
            kernel_durability::DurableArtifactCore::I64Index { keys_by_ordinal, .. } => {
                keys_by_ordinal[0] += 1;
            }
            kernel_durability::DurableArtifactCore::ObservableAtom { encoded_keys_by_ordinal, .. }
            | kernel_durability::DurableArtifactCore::SemanticStatistics { encoded_keys_by_ordinal, .. }
            | kernel_durability::DurableArtifactCore::SemanticQuotientFactor { encoded_keys_by_ordinal, .. } => {
                encoded_keys_by_ordinal[0].push(0xff);
            }
        }
        assert!(source.verify_unmaterialized_core586(recipe, &forged, &registry).is_err());
        checked += 1;
    }
    assert_eq!(checked, 4);
    assert_eq!(source.durable_artifact_cores176().unwrap(), cores);
}

#[test]
fn cont586_directory_zero_budget_skips_four_cores_without_materialization() {
    let dir = durable_test_dir("cont586-directory-four-core-nonmaterializing");
    let (_, registry, relation, layout, mut root) =
        scan_runtime_bundle(58_610, 68_610, &[4, 2, 4, 6]);
    let index = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
    let semantic = SemanticIndexBinding::single(relation, layout, 0, sid(101));
    root.cont192_install_direct_i64_for_test(index, &registry).unwrap();
    root.cont192_install_direct_quotient_for_test(semantic.clone(), &registry).unwrap();
    root.cont192_install_direct_statistics_for_test(semantic.clone(), &registry).unwrap();
    root.cont192_install_direct_observable_for_test(semantic.clone(), &registry).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::I64Index(index)).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_quotient(semantic.clone())).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_cardinality(semantic.clone())).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_observable(semantic)).unwrap();
    let expected_rows = root.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
    let durable = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &dir, &registry,
    ).unwrap();
    durable.checkpoint_rowless458().unwrap();
    drop(durable);
    let (recovered, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &dir, PhysicalRecoveryPolicy {
            max_total_estimated_bytes: 0,
            max_advisor_estimated_bytes: 0,
            ..PhysicalRecoveryPolicy::default()
        },
    ).unwrap();
    assert_eq!(report.skipped_estimated_byte_budget.len(), 4);
    assert!(report.rehydrated.is_empty());
    assert!(report.rebuilt.is_empty());
    let snapshot = recovered.snapshot().unwrap();
    let source = snapshot.physical_direct_root();
    assert!(source.durable_artifact_cores176().unwrap().is_empty());
    assert_eq!(source.relation(relation).unwrap().ordered().unwrap(), expected_rows);
    drop(snapshot);
    recovered.checkpoint_rowless458().unwrap();
    drop(recovered);
    let (again, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &dir, PhysicalRecoveryPolicy::default(),
    ).unwrap();
    assert!(report.rehydrated.is_empty());
    assert_eq!(again.snapshot().unwrap().physical_direct_root().relation(relation).unwrap().ordered().unwrap(), expected_rows);
    drop(again);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont587_single_file_nonmaterializing_four_core_cut_plain_aes() {
    for encrypted in [false, true] {
        let file = durable_test_dir(if encrypted {
            "cont587-four-core-aes"
        } else {
            "cont587-four-core-plain"
        }).with_extension("cfmd");
        let (context, registry, relation, layout, mut root) =
            scan_runtime_bundle(58_700, 68_700, &[8, 2, 8, 6]);
        let i64_binding = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
        let semantic = SemanticIndexBinding::single(relation, layout, 0, sid(101));
        root.cont192_install_direct_i64_for_test(i64_binding, &registry).unwrap();
        root.cont192_install_direct_quotient_for_test(semantic.clone(), &registry).unwrap();
        root.cont192_install_direct_statistics_for_test(semantic.clone(), &registry).unwrap();
        root.cont192_install_direct_observable_for_test(semantic.clone(), &registry).unwrap();
        root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::I64Index(i64_binding)).unwrap();
        root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_quotient(semantic.clone())).unwrap();
        root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_cardinality(semantic.clone())).unwrap();
        root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_observable(semantic)).unwrap();
        let expected = root.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
        let specs = root.durable_materialization_specs();
        let recipes = root.durable_physical_artifact_specs();
        let cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
        assert_eq!(cores.len(), 4);
        let image = root.durable_physical_checkpoint188().unwrap();
        let encryption = if encrypted {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x87; 32]).unwrap(),
            )
        } else { kernel_durability::StorageEncryption::None };
        let mut store = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
            &file, &encryption, root.revision(), &specs, &recipes, &cores, &registry,
        ).unwrap();
        store.rotate_checkpoint_with_exact_physical188(
            root.revision(), &specs, &recipes, &cores, &image,
        ).unwrap();
        drop(store);
        let (recovered, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_policy580(
            &file, &encryption, PhysicalRecoveryPolicy {
                max_total_estimated_bytes: 0,
                max_advisor_estimated_bytes: 0,
                ..PhysicalRecoveryPolicy::default()
            },
        ).unwrap();
        assert!(report.rehydrated.is_empty());
        assert_eq!(report.skipped_estimated_byte_budget.len(), 4);
        let snapshot = recovered.snapshot().unwrap();
        let physical = snapshot.physical_direct_root();
        assert!(physical.durable_artifact_cores176().unwrap().is_empty());
        assert!(physical.advisor_managed_artifacts_for_test().is_empty());
        assert_eq!(physical.relation(relation).unwrap().ordered().unwrap(), expected);
        drop(snapshot);
        let delta = scan_delta(relation, &[5], &[2], &context, &registry);
        recovered.commit_relation_data(
            ClientTransactionId::new(58_701),
            &[RevisionRelationMutation {
                relation, delta: &delta, object_field_writes: &[],
                authorization: kernel_durability::DurableRelationAuthorization::default(),
            }],
            RevisionId::new(58_701),
        ).unwrap();
        let successor = recovered.snapshot().unwrap().physical_direct_root()
            .relation(relation).unwrap().ordered().unwrap();
        drop(recovered);
        let (recovered, tail_report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_policy580(
            &file, &encryption, PhysicalRecoveryPolicy {
                max_total_estimated_bytes: 0,
                max_advisor_estimated_bytes: 0,
                ..PhysicalRecoveryPolicy::default()
            },
        ).unwrap();
        assert_eq!(tail_report.skipped_estimated_byte_budget.len(), 4);
        assert_eq!(recovered.snapshot().unwrap().physical_direct_root()
            .relation(relation).unwrap().ordered().unwrap(), successor);
        recovered.checkpoint_rowless458().unwrap();
        drop(recovered);
        let (again, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_policy580(
            &file, &encryption, PhysicalRecoveryPolicy::default(),
        ).unwrap();
        assert!(report.rehydrated.is_empty());
        assert_eq!(again.snapshot().unwrap().physical_direct_root().relation(relation).unwrap().ordered().unwrap(), successor);
        drop(again);
        std::fs::remove_file(file).unwrap();
    }
}

#[test]
fn cont587_single_file_nonmaterializing_keeps_manual_quotient_plain_aes() {
    for encrypted in [false, true] {
        let file = durable_test_dir(if encrypted {
            "cont587-manual-aes"
        } else {
            "cont587-manual-plain"
        }).with_extension("cfmd");
        let (_, registry, relation, layout, mut root) =
            scan_runtime_bundle(58_710, 68_710, &[1, 9, 1, 5]);
        let i64_binding = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
        let semantic = SemanticIndexBinding::single(relation, layout, 0, sid(101));
        root.cont192_install_direct_i64_for_test(i64_binding, &registry).unwrap();
        root.cont192_install_direct_quotient_for_test(semantic.clone(), &registry).unwrap();
        root.cont192_install_direct_statistics_for_test(semantic.clone(), &registry).unwrap();
        root.cont192_install_direct_observable_for_test(semantic.clone(), &registry).unwrap();
        root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::I64Index(i64_binding)).unwrap();
        root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_cardinality(semantic.clone())).unwrap();
        root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_observable(semantic.clone())).unwrap();
        let specs = root.durable_materialization_specs();
        let recipes = root.durable_physical_artifact_specs();
        let cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
        let image = root.durable_physical_checkpoint188().unwrap();
        let encryption = if encrypted {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x88; 32]).unwrap(),
            )
        } else { kernel_durability::StorageEncryption::None };
        let mut store = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
            &file, &encryption, root.revision(), &specs, &recipes, &cores, &registry,
        ).unwrap();
        store.rotate_checkpoint_with_exact_physical188(
            root.revision(), &specs, &recipes, &cores, &image,
        ).unwrap();
        drop(store);
        let (recovered, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_policy580(
            &file, &encryption, PhysicalRecoveryPolicy {
                max_total_estimated_bytes: 0,
                max_advisor_estimated_bytes: 0,
                ..PhysicalRecoveryPolicy::default()
            },
        ).unwrap();
        assert_eq!(report.rehydrated.len(), 1);
        assert_eq!(report.skipped_estimated_byte_budget.len(), 3);
        assert!(report.rebuilt.is_empty());
        let snapshot = recovered.snapshot().unwrap();
        let physical = snapshot.physical_direct_root();
        assert_eq!(physical.durable_artifact_cores176().unwrap().len(), 1);
        assert!(physical.advisor_managed_artifacts_for_test().is_empty());
        assert_eq!(physical.quotient_statistics166(&semantic, &registry).unwrap().row_count, 4);
        drop(snapshot);
        recovered.checkpoint_rowless458().unwrap();
        drop(recovered);
        let (again, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_policy580(
            &file, &encryption, PhysicalRecoveryPolicy::default(),
        ).unwrap();
        assert_eq!(report.rehydrated.len(), 1);
        assert!(report.skipped_estimated_byte_budget.is_empty());
        drop(again);
        std::fs::remove_file(file).unwrap();
    }
}

#[test]
fn cont588_positive_prefix_matches_exact_reverse_eviction_directory() {
    for case in 0..5 {
        let (_, registry, relation, layout, mut root) =
            scan_runtime_bundle(58_800, 68_800, &[1, 1, 2, 9, 9, 9]);
        let i64_binding = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
        let semantic = SemanticIndexBinding::single(relation, layout, 0, sid(101));
        root.cont192_install_direct_i64_for_test(i64_binding, &registry).unwrap();
        root.cont192_install_direct_quotient_for_test(semantic.clone(), &registry).unwrap();
        root.cont192_install_direct_statistics_for_test(semantic.clone(), &registry).unwrap();
        root.cont192_install_direct_observable_for_test(semantic.clone(), &registry).unwrap();
        root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::I64Index(i64_binding)).unwrap();
        root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_quotient(semantic.clone())).unwrap();
        root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_cardinality(semantic.clone())).unwrap();
        root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_observable(semantic)).unwrap();
        let full = root.physical_direct_root_arc_for_test326();
        let dir = durable_test_dir(&format!("cont588-prefix-dir-{case}"));
        drop(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
            root, &dir, &registry,
        ).unwrap());
        let baseline = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
            &dir, PhysicalRecoveryPolicy::default(),
        ).unwrap().0;
        let fully_recovered = baseline.snapshot().unwrap().physical_root_for_test588();
        drop(baseline);
        let originals = fully_recovered.advisor_managed_artifacts_for_test().iter().cloned().collect::<Vec<_>>();
        let mut cuts = Vec::new();
        let mut reference = fully_recovered.clone();
        cuts.push(reference.clone());
        for identity in originals.iter().rev() {
            reference = reference.without_advisor_derivative585(identity).unwrap();
            cuts.push(reference.clone());
        }
        let total_full = fully_recovered.estimated_physical_artifact_bytes184().unwrap();
        let caps = [0, 1, usize::MAX, total_full, total_full.saturating_sub(1)];
        let advisor_cap = caps[case];
        let policy = PhysicalRecoveryPolicy {
            max_advisor_estimated_bytes: advisor_cap,
            max_total_estimated_bytes: if case == 3 || case == 4 { advisor_cap } else { usize::MAX },
            ..PhysicalRecoveryPolicy::default()
        };
        let expected = cuts.iter().find(|candidate| {
            candidate.advisor_estimated_retained_bytes584().unwrap() <= policy.max_advisor_estimated_bytes
                && candidate.estimated_physical_artifact_bytes184().unwrap() <= policy.max_total_estimated_bytes
        }).unwrap_or(cuts.last().unwrap());
        let (recovered, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
            &dir, policy,
        ).unwrap();
        let snapshot = recovered.snapshot().unwrap();
        let actual = snapshot.physical_direct_root();
        assert_eq!(actual.durable_physical_artifact_specs176(), expected.durable_physical_artifact_specs176());
        assert_eq!(actual.advisor_estimated_retained_bytes584().unwrap(), expected.advisor_estimated_retained_bytes584().unwrap());
        assert_eq!(report.rehydrated.len() + report.skipped_estimated_byte_budget.len(), 4);
        assert_eq!(actual.relation(relation).unwrap().ordered().unwrap(), full.relation(relation).unwrap().ordered().unwrap());
        drop(snapshot);
        drop(recovered);
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn cont588_single_file_positive_prefix_plain_aes_and_manual_checkpoint() {
    for encrypted in [false, true] {
        let file = durable_test_dir(if encrypted { "cont588-pos-aes" } else { "cont588-pos-plain" })
            .with_extension("cfmd");
        let (_, registry, relation, layout, mut root) =
            scan_runtime_bundle(58_810, 68_810, &[3, 3, 4, 5, 5]);
        let i64_binding = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
        let semantic = SemanticIndexBinding::single(relation, layout, 0, sid(101));
        root.cont192_install_direct_i64_for_test(i64_binding, &registry).unwrap();
        root.cont192_install_direct_quotient_for_test(semantic.clone(), &registry).unwrap();
        root.cont192_install_direct_statistics_for_test(semantic.clone(), &registry).unwrap();
        root.cont192_install_direct_observable_for_test(semantic.clone(), &registry).unwrap();
        root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::I64Index(i64_binding)).unwrap();
        root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_cardinality(semantic.clone())).unwrap();
        root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_observable(semantic.clone())).unwrap();
        let full = root.physical_direct_root_arc_for_test326();
        let manual = full.advisor_managed_artifacts_for_test().iter().cloned().collect::<Vec<_>>();
        let mut expected = full.clone();
        for identity in manual.iter().rev().take(2) {
            expected = expected.without_advisor_derivative585(identity).unwrap();
        }
        let cap = expected.advisor_estimated_retained_bytes584().unwrap();
        assert!(cap > 0);
        let specs = root.durable_materialization_specs();
        let recipes = root.durable_physical_artifact_specs();
        let cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
        let image = root.durable_physical_checkpoint188().unwrap();
        let encryption = if encrypted {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x88; 32]).unwrap(),
            )
        } else { kernel_durability::StorageEncryption::None };
        let mut store = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
            &file, &encryption, root.revision(), &specs, &recipes, &cores, &registry,
        ).unwrap();
        store.rotate_checkpoint_with_exact_physical188(
            root.revision(), &specs, &recipes, &cores, &image,
        ).unwrap();
        drop(store);
        let (recovered, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_policy580(
            &file, &encryption, PhysicalRecoveryPolicy { max_advisor_estimated_bytes: cap, ..PhysicalRecoveryPolicy::default() },
        ).unwrap();
        assert_eq!(report.rehydrated.len(), 2);
        assert_eq!(report.skipped_estimated_byte_budget.len(), 2);
        let snap = recovered.snapshot().unwrap();
        assert_eq!(snap.physical_direct_root().durable_physical_artifact_specs176(), expected.durable_physical_artifact_specs176());
        assert_eq!(snap.physical_direct_root().relation(relation).unwrap().ordered().unwrap(), full.relation(relation).unwrap().ordered().unwrap());
        drop(snap);
        recovered.checkpoint_rowless458().unwrap();
        drop(recovered);
        let (reopened, second_report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_policy580(
            &file, &encryption, PhysicalRecoveryPolicy::default(),
        ).unwrap();
        assert_eq!(second_report.rehydrated.len(), 2);
        assert_eq!(reopened.snapshot().unwrap().physical_direct_root().durable_physical_artifact_specs176(), expected.durable_physical_artifact_specs176());
        drop(reopened);
        std::fs::remove_file(file).unwrap();
    }
}

#[test]
fn cont588_forged_positive_budget_skipped_tail_fails_closed_plain_aes() {
    for encrypted in [false, true] {
        let file = durable_test_dir(if encrypted { "cont588-forged-pos-aes" } else { "cont588-forged-pos-plain" })
            .with_extension("cfmd");
        let (_, registry, relation, layout, mut root) =
            scan_runtime_bundle(58_820, 68_820, &[2, 6, 2, 6]);
        let i64_binding = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
        let semantic = SemanticIndexBinding::single(relation, layout, 0, sid(101));
        root.cont192_install_direct_i64_for_test(i64_binding, &registry).unwrap();
        root.cont192_install_direct_statistics_for_test(semantic.clone(), &registry).unwrap();
        root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::I64Index(i64_binding)).unwrap();
        root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_cardinality(semantic)).unwrap();
        let specs = root.durable_materialization_specs();
        let recipes = root.durable_physical_artifact_specs();
        let mut cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
        let kernel_durability::DurableArtifactCore::SemanticStatistics { encoded_keys_by_ordinal, .. } =
            cores.iter_mut().find(|core| matches!(core,
                kernel_durability::DurableArtifactCore::SemanticStatistics { .. })).unwrap()
        else { panic!("expected statistics core") };
        encoded_keys_by_ordinal[0].push(0xFF);
        let image = root.durable_physical_checkpoint188().unwrap();
        let encryption = if encrypted {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x89; 32]).unwrap(),
            )
        } else { kernel_durability::StorageEncryption::None };
        let created = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
            &file, &encryption, root.revision(), &specs, &recipes, &cores, &registry,
        );
        if let Ok(mut store) = created {
            let rotated = store.rotate_checkpoint_with_exact_physical188(
                root.revision(), &specs, &recipes, &cores, &image,
            );
            drop(store);
            if rotated.is_ok() {
                assert!(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_policy580(
                    &file, &encryption, PhysicalRecoveryPolicy {
                        max_advisor_estimated_bytes: 1,
                        ..PhysicalRecoveryPolicy::default()
                    },
                ).is_err(), "forged core in skipped positive-budget tail must fail closed");
            }
        }
        let _ = std::fs::remove_file(file);
    }
}

#[test]
fn cont589_verified_directory_resume_is_epoch_bound_and_publishes_one_successor() {
    let (_, registry, relation, layout, mut root) =
        scan_runtime_bundle(58_900, 68_900, &[1, 1, 2, 4]);
    let binding = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
    let semantic = SemanticIndexBinding::single(relation, layout, 0, sid(101));
    root.cont192_install_direct_i64_for_test(binding, &registry).unwrap();
    root.cont192_install_direct_quotient_for_test(semantic.clone(), &registry).unwrap();
    root.cont192_install_direct_statistics_for_test(semantic.clone(), &registry).unwrap();
    root.cont192_install_direct_observable_for_test(semantic.clone(), &registry).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::I64Index(binding)).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_quotient(semantic.clone())).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_cardinality(semantic.clone())).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_observable(semantic)).unwrap();
    let directory = durable_test_dir("cont589-dir-resume");
    drop(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &directory, &registry,
    ).unwrap());
    let (recovered, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &directory, PhysicalRecoveryPolicy {
            max_advisor_estimated_bytes: 0,
            ..PhysicalRecoveryPolicy::default()
        },
    ).unwrap();
    assert_eq!(report.skipped_estimated_byte_budget.len(), 4);
    let pre = recovered.snapshot().unwrap();
    assert_eq!(pre.physical_direct_root().durable_artifact_cores176().unwrap().len(), 0);
    let zero = recovered.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy {
        max_advisor_rebuild_key_evaluations: 0,
        ..PhysicalRecoveryPolicy::default()
    }).unwrap();
    assert!(zero.rebuilt.is_empty());
    assert_eq!(zero.skipped_key_evaluation_budget.len(), 4);
    assert_eq!(recovered.snapshot().unwrap().root_version(), pre.root_version());
    let result = recovered.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy::default()).unwrap();
    assert_eq!(result.rebuilt.len(), 4);
    let post = recovered.snapshot().unwrap();
    assert_ne!(post.root_version(), pre.root_version());
    assert!(post.physical_direct_root().relation(relation).is_some());
    assert_eq!(post.physical_direct_root().durable_artifact_cores176().unwrap().len(), 4);
    assert_eq!(post.physical_direct_root().relation(relation).unwrap().ordered().unwrap(),
               pre.physical_direct_root().relation(relation).unwrap().ordered().unwrap());
    assert!(matches!(
        recovered.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy::default()),
        Err(PhysicalExecutionError::StalePreparedTransition),
    ));
    drop(post);
    drop(pre);
    recovered.checkpoint_rowless458().unwrap();
    drop(recovered);
    let (reopened, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &directory, PhysicalRecoveryPolicy::default(),
    ).unwrap();
    assert_eq!(report.rehydrated.len(), 4);
    drop(reopened);
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn cont589_single_file_resume_preserves_manual_and_rejects_rotation_plain_aes() {
    for encrypted in [false, true] {
        let file = durable_test_dir(if encrypted { "cont589-aes" } else { "cont589-plain" })
            .with_extension("cfmd");
        let (_, registry, relation, layout, mut root) =
            scan_runtime_bundle(58_910, 68_910, &[1, 1, 2, 7]);
        let binding = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
        let semantic = SemanticIndexBinding::single(relation, layout, 0, sid(101));
        root.cont192_install_direct_i64_for_test(binding, &registry).unwrap();
        root.cont192_install_direct_quotient_for_test(semantic.clone(), &registry).unwrap();
        root.cont192_install_direct_statistics_for_test(semantic.clone(), &registry).unwrap();
        root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::I64Index(binding)).unwrap();
        root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_cardinality(semantic)).unwrap();
        let recipes = root.durable_physical_artifact_specs();
        let cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
        let image = root.durable_physical_checkpoint188().unwrap();
        let specs = root.durable_materialization_specs();
        let encryption = if encrypted {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x88; 32]).unwrap(),
            )
        } else { kernel_durability::StorageEncryption::None };
        let mut store = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
            &file, &encryption, root.revision(), &specs, &recipes, &cores, &registry,
        ).unwrap();
        store.rotate_checkpoint_with_exact_physical188(
            root.revision(), &specs, &recipes, &cores, &image,
        ).unwrap();
        drop(store);
        let (recovered, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_policy580(
            &file, &encryption, PhysicalRecoveryPolicy {
                max_advisor_estimated_bytes: 0,
                ..PhysicalRecoveryPolicy::default()
            },
        ).unwrap();
        assert_eq!(report.rehydrated.len(), 1);
        assert_eq!(report.skipped_estimated_byte_budget.len(), 2);
        assert_eq!(recovered.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy::default()).unwrap().rebuilt.len(), 2);
        assert_eq!(recovered.snapshot().unwrap().physical_direct_root().durable_artifact_cores176().unwrap().len(), 3);
        recovered.checkpoint_rowless458().unwrap();
        assert!(matches!(
            recovered.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy::default()),
            Err(PhysicalExecutionError::StalePreparedTransition),
        ));
        drop(recovered);
        let (reopened, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_policy580(
            &file, &encryption, PhysicalRecoveryPolicy::default(),
        ).unwrap();
        assert_eq!(report.rehydrated.len(), 3);
        drop(reopened);
        std::fs::remove_file(file).unwrap();
    }
}

#[test]
fn cont589_checkpoint_rotation_invalidates_unconsumed_deferred_authority() {
    let (_, registry, relation, layout, mut root) =
        scan_runtime_bundle(58_920, 68_920, &[2, 3, 3]);
    let binding = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
    root.cont192_install_direct_i64_for_test(binding, &registry).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::I64Index(binding)).unwrap();
    let directory = durable_test_dir("cont589-rotate-before-resume");
    drop(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &directory, &registry,
    ).unwrap());
    let (recovered, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &directory, PhysicalRecoveryPolicy {
            max_advisor_estimated_bytes: 0,
            ..PhysicalRecoveryPolicy::default()
        },
    ).unwrap();
    assert_eq!(report.skipped_estimated_byte_budget.len(), 1);
    recovered.checkpoint_rowless458().unwrap();
    assert!(matches!(
        recovered.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy::default()),
        Err(PhysicalExecutionError::StalePreparedTransition),
    ));
    drop(recovered);
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn cont590_wal_tail_rebinds_verified_advisor_to_current_head() {
    let (context, registry, relation, layout, mut root) =
        scan_runtime_bundle(58_930, 68_930, &[1, 2, 4]);
    let binding = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
    root.cont192_install_direct_i64_for_test(binding, &registry).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::I64Index(binding)).unwrap();
    let directory = durable_test_dir("cont589-wal-tail");
    drop(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &directory, &registry,
    ).unwrap());
    let (recovered, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &directory, PhysicalRecoveryPolicy {
            max_advisor_estimated_bytes: 0,
            ..PhysicalRecoveryPolicy::default()
        },
    ).unwrap();
    assert_eq!(report.skipped_estimated_byte_budget.len(), 1);
    let delta = scan_delta(relation, &[5], &[2], &context, &registry);
    recovered.commit_relation_data(
        ClientTransactionId::new(58_931),
        &[RevisionRelationMutation {
            relation, delta: &delta, object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }],
        RevisionId::new(58_931),
    ).unwrap();
    assert!(matches!(
        recovered.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy::default()),
        Err(PhysicalExecutionError::StalePreparedTransition),
    ));
    drop(recovered);
    let (reopened, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &directory, PhysicalRecoveryPolicy {
            max_advisor_estimated_bytes: 0,
            ..PhysicalRecoveryPolicy::default()
        },
    ).unwrap();
    assert_eq!(report.skipped_estimated_byte_budget.len(), 1);
    let before = reopened.snapshot().unwrap();
    assert_eq!(before.revision_id(), RevisionId::new(58_931));
    let expected_rows = before.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
    let rebuilt = reopened.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy::default()).unwrap();
    assert_eq!(rebuilt.rebuilt.len(), 1);
    let after = reopened.snapshot().unwrap();
    assert_eq!(after.physical_direct_root().relation(relation).unwrap().ordered().unwrap(), expected_rows);
    assert_eq!(after.physical_direct_root().durable_artifact_cores176().unwrap().len(), 1);
    assert!(matches!(
        reopened.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy::default()),
        Err(PhysicalExecutionError::StalePreparedTransition),
    ));
    drop(reopened);
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn cont590_single_file_plain_aes_wal_rebinds_mixed_advisor_without_reusing_checkpoint_keys() {
    for encrypted in [false, true] {
        let file = durable_test_dir(if encrypted { "cont590-aes-tail" } else { "cont590-plain-tail" })
            .with_extension("cfmd");
        let (context, registry, relation, layout, mut root) =
            scan_runtime_bundle(59_000, 69_000, &[1, 2, 2, 7]);
        let binding = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
        let semantic = SemanticIndexBinding::single(relation, layout, 0, sid(101));
        root.cont192_install_direct_i64_for_test(binding, &registry).unwrap();
        root.cont192_install_direct_statistics_for_test(semantic.clone(), &registry).unwrap();
        root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::I64Index(binding)).unwrap();
        root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_cardinality(semantic)).unwrap();
        let specs = root.durable_materialization_specs();
        let recipes = root.durable_physical_artifact_specs();
        let cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
        let image = root.durable_physical_checkpoint188().unwrap();
        let encryption = if encrypted {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x90; 32]).unwrap(),
            )
        } else { kernel_durability::StorageEncryption::None };
        let mut store = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
            &file, &encryption, root.revision(), &specs, &recipes, &cores, &registry,
        ).unwrap();
        store.rotate_checkpoint_with_exact_physical188(
            root.revision(), &specs, &recipes, &cores, &image,
        ).unwrap();
        drop(store);
        let (opened, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_policy580(
            &file, &encryption, PhysicalRecoveryPolicy {
                max_advisor_estimated_bytes: 0,
                ..PhysicalRecoveryPolicy::default()
            },
        ).unwrap();
        assert_eq!(report.skipped_estimated_byte_budget.len(), 2);
        let delta = scan_delta(relation, &[2, 5], &[2, 2], &context, &registry);
        opened.commit_relation_data(
            ClientTransactionId::new(59_001),
            &[RevisionRelationMutation {
                relation, delta: &delta, object_field_writes: &[],
                authorization: kernel_durability::DurableRelationAuthorization::default(),
            }],
            RevisionId::new(59_001),
        ).unwrap();
        assert!(matches!(
            opened.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy::default()),
            Err(PhysicalExecutionError::StalePreparedTransition),
        ));
        drop(opened);
        let (reopened, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_policy580(
            &file, &encryption, PhysicalRecoveryPolicy {
                max_advisor_estimated_bytes: 0,
                ..PhysicalRecoveryPolicy::default()
            },
        ).unwrap();
        assert_eq!(report.skipped_estimated_byte_budget.len(), 2);
        let before = reopened.snapshot().unwrap();
        assert_eq!(before.revision_id(), RevisionId::new(59_001));
        let rows = before.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
        let rebuilt = reopened.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy::default()).unwrap();
        assert_eq!(rebuilt.rebuilt.len(), 2);
        let after = reopened.snapshot().unwrap();
        assert_eq!(after.physical_direct_root().relation(relation).unwrap().ordered().unwrap(), rows);
        assert_eq!(after.physical_direct_root().durable_artifact_cores176().unwrap().len(), 2);
        reopened.checkpoint_rowless458().unwrap();
        assert!(matches!(
            reopened.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy::default()),
            Err(PhysicalExecutionError::StalePreparedTransition),
        ));
        drop(after);
        drop(before);
        drop(reopened);
        std::fs::remove_file(file).unwrap();
    }
}

#[test]
fn cont590_bag_same_value_aba_rebind_zero_work_and_post_commit_stale() {
    let (context, registry, relation, layout, mut root) =
        scan_runtime_bundle(59_010, 69_010, &[2, 2, 4]);
    let binding = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
    root.cont192_install_direct_i64_for_test(binding, &registry).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::I64Index(binding)).unwrap();
    let directory = durable_test_dir("cont590-aba-bag-rebind");
    drop(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &directory, &registry,
    ).unwrap());
    let policy = PhysicalRecoveryPolicy {
        max_advisor_estimated_bytes: 0,
        ..PhysicalRecoveryPolicy::default()
    };
    let (opened, _) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &directory, policy,
    ).unwrap();
    let original_handles = opened.snapshot().unwrap().physical_direct_root()
        .relation(relation).unwrap().occurrence()
        .iter_occurrence_handles_in_logical_order().collect::<Vec<_>>();
    let same_value = scan_delta(relation, &[2], &[2], &context, &registry);
    opened.commit_relation_data(
        ClientTransactionId::new(59_011),
        &[RevisionRelationMutation {
            relation, delta: &same_value, object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }],
        RevisionId::new(59_011),
    ).unwrap();
    assert!(matches!(
        opened.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy::default()),
        Err(PhysicalExecutionError::StalePreparedTransition),
    ));
    drop(opened);
    let (reopened, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &directory, policy,
    ).unwrap();
    assert_eq!(report.skipped_estimated_byte_budget.len(), 1);
    let snapshot = reopened.snapshot().unwrap();
    let head_handles = snapshot.physical_direct_root().relation(relation).unwrap().occurrence()
        .iter_occurrence_handles_in_logical_order().collect::<Vec<_>>();
    assert_ne!(head_handles, original_handles);
    let before_version = snapshot.root_version();
    let no_work = reopened.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy {
        max_advisor_rebuild_key_evaluations: 0,
        ..PhysicalRecoveryPolicy::default()
    }).unwrap();
    assert!(no_work.rebuilt.is_empty());
    assert_eq!(reopened.snapshot().unwrap().root_version(), before_version);
    reopened.commit_relation_data(
        ClientTransactionId::new(59_012),
        &[RevisionRelationMutation {
            relation, delta: &same_value, object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }],
        RevisionId::new(59_012),
    ).unwrap();
    assert!(matches!(
        reopened.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy::default()),
        Err(PhysicalExecutionError::StalePreparedTransition),
    ));
    drop(snapshot);
    drop(reopened);
    let (final_open, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &directory, policy,
    ).unwrap();
    assert_eq!(report.skipped_estimated_byte_budget.len(), 1);
    let before = final_open.snapshot().unwrap();
    let final_handles = before.physical_direct_root().relation(relation).unwrap().occurrence()
        .iter_occurrence_handles_in_logical_order().collect::<Vec<_>>();
    let rebuilt = final_open.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy::default()).unwrap();
    assert_eq!(rebuilt.rebuilt.len(), 1);
    let after = final_open.snapshot().unwrap();
    assert_eq!(after.physical_direct_root().relation(relation).unwrap().occurrence()
        .iter_occurrence_handles_in_logical_order().collect::<Vec<_>>(), final_handles);
    drop(after);
    drop(before);
    drop(final_open);
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn cont590_commit_and_deferred_resume_race_is_single_root_linearizable() {
    let (context, registry, relation, layout, mut root) =
        scan_runtime_bundle(59_020, 69_020, &[1, 2, 3]);
    let binding = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
    root.cont192_install_direct_i64_for_test(binding, &registry).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::I64Index(binding)).unwrap();
    let directory = durable_test_dir("cont590-concurrent-resume-commit");
    drop(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &directory, &registry,
    ).unwrap());
    let policy = PhysicalRecoveryPolicy {
        max_advisor_estimated_bytes: 0,
        ..PhysicalRecoveryPolicy::default()
    };
    let (first, _) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &directory, policy,
    ).unwrap();
    let first_delta = scan_delta(relation, &[4], &[1], &context, &registry);
    first.commit_relation_data(
        ClientTransactionId::new(59_021),
        &[RevisionRelationMutation {
            relation, delta: &first_delta, object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }],
        RevisionId::new(59_021),
    ).unwrap();
    drop(first);
    let (recovered, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &directory, policy,
    ).unwrap();
    assert_eq!(report.skipped_estimated_byte_budget.len(), 1);
    let recovered = std::sync::Arc::new(recovered);
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(3));
    let delta = scan_delta(relation, &[5], &[2], &context, &registry);
    let (commit, resume) = std::thread::scope(|scope| {
        let commit_runtime = std::sync::Arc::clone(&recovered);
        let commit_barrier = std::sync::Arc::clone(&barrier);
        let writer = scope.spawn(move || {
            commit_barrier.wait();
            commit_runtime.commit_relation_data(
                ClientTransactionId::new(59_022),
                &[RevisionRelationMutation {
                    relation, delta: &delta, object_field_writes: &[],
                    authorization: kernel_durability::DurableRelationAuthorization::default(),
                }],
                RevisionId::new(59_022),
            )
        });
        let resume_runtime = std::sync::Arc::clone(&recovered);
        let resume_barrier = std::sync::Arc::clone(&barrier);
        let rebuilder = scope.spawn(move || {
            resume_barrier.wait();
            resume_runtime.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy::default())
        });
        barrier.wait();
        (writer.join().unwrap(), rebuilder.join().unwrap())
    });
    commit.unwrap();
    match resume {
        Ok(receipt) => assert_eq!(receipt.rebuilt.len(), 1),
        Err(PhysicalExecutionError::StalePreparedTransition) => {},
        other => panic!("unexpected result from concurrent resume: {other:?}"),
    }
    let head = recovered.snapshot().unwrap();
    assert_eq!(head.revision_id(), RevisionId::new(59_022));
    let rows = head.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
    assert_eq!(rows.len(), 3);
    recovered.checkpoint_rowless458().unwrap();
    drop(head);
    drop(recovered);
    let reopened = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(
        &directory,
    ).unwrap();
    assert_eq!(reopened.snapshot().unwrap().physical_direct_root()
        .relation(relation).unwrap().ordered().unwrap(), rows);
    drop(reopened);
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn cont590_directory_four_families_rebind_after_wal_without_checkpoint_key_reuse() {
    let (context, registry, relation, layout, mut root) =
        scan_runtime_bundle(59_030, 69_030, &[1, 1, 2, 4]);
    let binding = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
    let semantic = SemanticIndexBinding::single(relation, layout, 0, sid(101));
    root.cont192_install_direct_i64_for_test(binding, &registry).unwrap();
    root.cont192_install_direct_quotient_for_test(semantic.clone(), &registry).unwrap();
    root.cont192_install_direct_statistics_for_test(semantic.clone(), &registry).unwrap();
    root.cont192_install_direct_observable_for_test(semantic.clone(), &registry).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::I64Index(binding)).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_quotient(semantic.clone())).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_cardinality(semantic.clone())).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_observable(semantic)).unwrap();
    let directory = durable_test_dir("cont590-wal-four-families");
    drop(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &directory, &registry,
    ).unwrap());
    let policy = PhysicalRecoveryPolicy {
        max_advisor_estimated_bytes: 0,
        ..PhysicalRecoveryPolicy::default()
    };
    let (opened, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &directory, policy,
    ).unwrap();
    assert_eq!(report.skipped_estimated_byte_budget.len(), 4);
    let delta = scan_delta(relation, &[3, 3], &[1, 2], &context, &registry);
    opened.commit_relation_data(
        ClientTransactionId::new(59_031),
        &[RevisionRelationMutation {
            relation, delta: &delta, object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }],
        RevisionId::new(59_031),
    ).unwrap();
    drop(opened);
    let (reopened, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &directory, policy,
    ).unwrap();
    assert_eq!(report.skipped_estimated_byte_budget.len(), 4);
    let before = reopened.snapshot().unwrap();
    let handles = before.physical_direct_root().relation(relation).unwrap().occurrence()
        .iter_occurrence_handles_in_logical_order().collect::<Vec<_>>();
    let result = reopened.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy::default()).unwrap();
    assert_eq!(result.rebuilt.len(), 4);
    let after = reopened.snapshot().unwrap();
    assert_eq!(after.physical_direct_root().durable_artifact_cores176().unwrap().len(), 4);
    assert_eq!(after.physical_direct_root().relation(relation).unwrap().occurrence()
        .iter_occurrence_handles_in_logical_order().collect::<Vec<_>>(), handles);
    reopened.checkpoint_rowless458().unwrap();
    drop(after);
    drop(before);
    drop(reopened);
    let (final_open, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_policy580(
        &directory, PhysicalRecoveryPolicy::default(),
    ).unwrap();
    assert_eq!(report.rehydrated.len(), 4);
    drop(final_open);
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn cont591_directory_scoped_receipt_never_labels_checkpoint_keys_as_head_keys() {
    let (context, registry, relation, layout, mut root) =
        scan_runtime_bundle(59_100, 69_100, &[2, 3, 5]);
    let binding = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
    root.cont192_install_direct_i64_for_test(binding, &registry).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::I64Index(binding)).unwrap();
    let dir = durable_test_dir("cont591-scoped-directory");
    drop(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &dir, &registry,
    ).unwrap());
    let policy = PhysicalRecoveryPolicy {
        max_advisor_estimated_bytes: 0,
        ..PhysicalRecoveryPolicy::default()
    };
    let (first, checkpoint) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_scope591(
        &dir, policy,
    ).unwrap();
    assert_eq!(checkpoint.checkpoint_revision, RevisionId::new(59_100));
    assert_eq!(checkpoint.head_revision, RevisionId::new(59_100));
    assert!(!checkpoint.has_wal_continuation());
    assert_eq!(checkpoint.checkpoint_artifacts.skipped_estimated_byte_budget.len(), 1);
    assert_eq!(checkpoint.head_bound_deferred_intent, checkpoint.checkpoint_artifacts.deferred_advisor_artifacts());
    let delta = scan_delta(relation, &[7], &[2], &context, &registry);
    first.commit_relation_data(
        ClientTransactionId::new(59_101),
        &[RevisionRelationMutation {
            relation, delta: &delta, object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }],
        RevisionId::new(59_101),
    ).unwrap();
    drop(first);
    let (recovered, scope) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_scope591(
        &dir, policy,
    ).unwrap();
    assert_eq!(scope.checkpoint_revision, RevisionId::new(59_100));
    assert_eq!(scope.head_revision, RevisionId::new(59_101));
    assert!(scope.has_wal_continuation());
    assert_eq!(scope.checkpoint_artifacts.rehydrated.len(), 0);
    assert_eq!(scope.checkpoint_artifacts.skipped_estimated_byte_budget.len(), 1);
    assert_eq!(scope.head_bound_deferred_intent, scope.checkpoint_artifacts.deferred_advisor_artifacts());
    assert!(recovered.snapshot().unwrap().physical_direct_root().durable_artifact_cores176().unwrap().is_empty());
    let rebuilt = recovered.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy::default()).unwrap();
    assert_eq!(rebuilt.rebuilt.len(), 1);
    assert!(recovered.snapshot().unwrap().physical_direct_root().durable_artifact_cores176().unwrap().len() == 1);
    drop(recovered);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont591_single_file_scoped_receipt_plain_aes_wal_and_legacy_api_agree() {
    for encrypted in [false, true] {
        let file = durable_test_dir(if encrypted { "cont591-scoped-aes" } else { "cont591-scoped-plain" })
            .with_extension("cfmd");
        let (context, registry, relation, layout, mut root) =
            scan_runtime_bundle(59_110, 69_110, &[1, 4, 4]);
        let binding = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
        root.cont192_install_direct_i64_for_test(binding, &registry).unwrap();
        root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::I64Index(binding)).unwrap();
        let specs = root.durable_materialization_specs();
        let recipes = root.durable_physical_artifact_specs();
        let cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
        let image = root.durable_physical_checkpoint188().unwrap();
        let encryption = if encrypted {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x91; 32]).unwrap(),
            )
        } else { kernel_durability::StorageEncryption::None };
        let mut store = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
            &file, &encryption, root.revision(), &specs, &recipes, &cores, &registry,
        ).unwrap();
        store.rotate_checkpoint_with_exact_physical188(root.revision(), &specs, &recipes, &cores, &image).unwrap();
        drop(store);
        let policy = PhysicalRecoveryPolicy {
            max_advisor_estimated_bytes: 0,
            ..PhysicalRecoveryPolicy::default()
        };
        let (first, checkpoint) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_scope591(
            &file, &encryption, policy,
        ).unwrap();
        assert_eq!(checkpoint.checkpoint_revision, checkpoint.head_revision);
        assert!(!checkpoint.has_wal_continuation());
        let delta = scan_delta(relation, &[8], &[1], &context, &registry);
        first.commit_relation_data(
            ClientTransactionId::new(59_111),
            &[RevisionRelationMutation {
                relation, delta: &delta, object_field_writes: &[],
                authorization: kernel_durability::DurableRelationAuthorization::default(),
            }], RevisionId::new(59_111),
        ).unwrap();
        drop(first);
        let (scoped, receipt) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_scope591(
            &file, &encryption, policy,
        ).unwrap();
        assert_eq!(receipt.checkpoint_revision, RevisionId::new(59_110));
        assert_eq!(receipt.head_revision, RevisionId::new(59_111));
        assert!(receipt.has_wal_continuation());
        assert_eq!(receipt.head_bound_deferred_intent.len(), 1);
        assert_eq!(receipt.checkpoint_artifacts.skipped_estimated_byte_budget.len(), 1);
        drop(scoped);
        let (legacy, legacy_report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_policy580(
            &file, &encryption, policy,
        ).unwrap();
        assert_eq!(receipt.checkpoint_artifacts, legacy_report);
        assert_eq!(legacy.snapshot().unwrap().revision_id(), receipt.head_revision);
        drop(legacy);
        std::fs::remove_file(file).unwrap();
    }
}

#[test]
fn cont591_forged_checkpoint_core_with_valid_carrier_wal_tail_fails_closed_plain_aes() {
    for encrypted in [false, true] {
        let file = durable_test_dir(if encrypted { "cont591-forged-wal-aes" } else { "cont591-forged-wal-plain" })
            .with_extension("cfmd");
        let valid_dir = durable_test_dir(if encrypted { "cont591-valid-wal-aes" } else { "cont591-valid-wal-plain" });
        let (context, registry, relation, layout, mut root) =
            scan_runtime_bundle(59_120, 69_120, &[2, 4, 2]);
        let binding = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
        root.cont192_install_direct_i64_for_test(binding, &registry).unwrap();
        root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::I64Index(binding)).unwrap();
        let specs = root.durable_materialization_specs();
        let recipes = root.durable_physical_artifact_specs();
        let mut forged_cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
        let kernel_durability::DurableArtifactCore::I64Index { keys_by_ordinal, .. } = &mut forged_cores[0] else {
            panic!("expected I64")
        };
        keys_by_ordinal[0] = 8_888;
        let image = root.durable_physical_checkpoint188().unwrap();
        let base_revision = root.revision().clone();
        let valid = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
            root, &valid_dir, &registry,
        ).unwrap();
        let delta = scan_delta(relation, &[9], &[2], &context, &registry);
        let descriptor = valid.cont569_preview_descriptor_for_test(
            ClientTransactionId::new(59_121),
            &[RevisionRelationMutation {
                relation, delta: &delta, object_field_writes: &[],
                authorization: kernel_durability::DurableRelationAuthorization::default(),
            }],
            RevisionId::new(59_121),
        ).unwrap();
        drop(valid);
        let encryption = if encrypted {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x92; 32]).unwrap(),
            )
        } else { kernel_durability::StorageEncryption::None };
        let mut forged = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
            &file, &encryption, &base_revision, &specs, &recipes, &forged_cores, &registry,
        ).unwrap();
        forged.rotate_checkpoint_with_exact_physical188(
            &base_revision, &specs, &recipes, &forged_cores, &image,
        ).unwrap();
        let commits = forged.durably_commit_group(&[descriptor]).unwrap();
        assert_eq!(commits.len(), 1);
        drop(forged);
        assert!(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_scope591(
            &file, &encryption, PhysicalRecoveryPolicy {
                max_advisor_estimated_bytes: 0,
                ..PhysicalRecoveryPolicy::default()
            },
        ).is_err(), "WAL replay must not launder a forged checkpoint core: {encrypted}");
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir_all(valid_dir).unwrap();
    }
}

#[test]
fn cont591_directory_forged_checkpoint_core_with_valid_carrier_wal_fails_closed() {
    let directory = durable_test_dir("cont591-forged-dir");
    let valid_dir = durable_test_dir("cont591-valid-dir");
    let (context, registry, relation, layout, mut root) =
        scan_runtime_bundle(59_130, 69_130, &[3, 6, 3]);
    let binding = I64IndexBinding { relation, layout, key_column: 0, equivalence: sid(101) };
    root.cont192_install_direct_i64_for_test(binding, &registry).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::I64Index(binding)).unwrap();
    let specs = root.durable_materialization_specs();
    let recipes = root.durable_physical_artifact_specs();
    let mut cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
    let kernel_durability::DurableArtifactCore::I64Index { keys_by_ordinal, .. } = &mut cores[0] else {
        panic!("expected I64")
    };
    keys_by_ordinal[1] = -41;
    let image = root.durable_physical_checkpoint188().unwrap();
    let base_revision = root.revision().clone();
    let valid = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &valid_dir, &registry,
    ).unwrap();
    let delta = scan_delta(relation, &[7], &[3], &context, &registry);
    let descriptor = valid.cont569_preview_descriptor_for_test(
        ClientTransactionId::new(59_131),
        &[RevisionRelationMutation {
            relation, delta: &delta, object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }],
        RevisionId::new(59_131),
    ).unwrap();
    drop(valid);
    let mut forged = kernel_durability::DurableRevisionStore::create_with_materializations_physical_artifacts_and_cores(
        &directory, &base_revision, &specs, &recipes, &cores, &registry,
    ).unwrap();
    forged.rotate_checkpoint_with_exact_physical188(
        &base_revision, &specs, &recipes, &cores, &image,
    ).unwrap();
    assert_eq!(forged.durably_commit_group(&[descriptor]).unwrap().len(), 1);
    drop(forged);
    assert!(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_scope591(
        &directory, PhysicalRecoveryPolicy {
            max_advisor_estimated_bytes: 0,
            ..PhysicalRecoveryPolicy::default()
        },
    ).is_err(), "valid WAL must not turn a forged directory checkpoint core into a permit");
    std::fs::remove_dir_all(directory).unwrap();
    std::fs::remove_dir_all(valid_dir).unwrap();
}

#[test]
fn cont592_b1_work_admission_four_families_zero_and_exact_budgets() {
    let directory = durable_test_dir("cont592-b1-work-admission");
    let (_, registry, relation, layout, mut root) =
        scan_runtime_bundle(59_200, 69_200, &[1, 2, 1, 3]);
    let i64_binding = I64IndexBinding {
        relation, layout, key_column: 0, equivalence: sid(101),
    };
    let semantic = SemanticIndexBinding::single(relation, layout, 0, sid(101));
    root.cont192_install_direct_i64_for_test(i64_binding, &registry).unwrap();
    root.cont192_install_direct_quotient_for_test(semantic.clone(), &registry).unwrap();
    root.cont192_install_direct_statistics_for_test(semantic.clone(), &registry).unwrap();
    root.cont192_install_direct_observable_for_test(semantic.clone(), &registry).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::I64Index(i64_binding)).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_quotient(semantic.clone())).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_cardinality(semantic.clone())).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_observable(semantic)).unwrap();
    let expected = root.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
    let row_work = expected.iter().map(|(_, row)|
        kernel_semantics::semantic_value_work_estimate(&row[0]).total_units()
    ).sum::<usize>();
    drop(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &directory, &registry,
    ).unwrap());
    let policy = PhysicalRecoveryPolicy {
        max_advisor_estimated_bytes: 0,
        ..PhysicalRecoveryPolicy::default()
    };
    for budget in [
        PhysicalRecoveryPolicy {
            max_advisor_rebuild_key_evaluations: 0,
            ..PhysicalRecoveryPolicy::default()
        },
        PhysicalRecoveryPolicy {
            max_advisor_rebuild_semantic_work_units: 0,
            ..PhysicalRecoveryPolicy::default()
        },
    ] {
        let (runtime, scope) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_scope591(
            &directory, policy,
        ).unwrap();
        assert_eq!(scope.checkpoint_artifacts.skipped_estimated_byte_budget.len(), 4);
        assert_eq!(scope.head_bound_deferred_intent.len(), 4);
        let before = runtime.snapshot().unwrap();
        let version = before.root_version();
        let report = runtime.resume_verified_deferred_advisor589(budget).unwrap();
        assert!(report.rebuilt.is_empty());
        assert_eq!(report.advisor_rebuild_key_evaluations, 0);
        assert_eq!(report.advisor_rebuild_semantic_work_units, 0);
        if budget.max_advisor_rebuild_key_evaluations == 0 {
            assert_eq!(report.skipped_key_evaluation_budget.len(), 4);
            assert!(report.skipped_semantic_work_budget.is_empty());
        } else {
            assert_eq!(report.skipped_semantic_work_budget.len(), 4);
            assert!(report.skipped_key_evaluation_budget.is_empty());
        }
        let after = runtime.snapshot().unwrap();
        assert_eq!(after.root_version(), version);
        assert_eq!(after.physical_direct_root().relation(relation).unwrap().ordered().unwrap(), expected);
        drop(after);
        drop(before);
        drop(runtime);
    }
    let (runtime, _) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_scope591(
        &directory, policy,
    ).unwrap();
    let before = runtime.snapshot().unwrap();
    let report = runtime.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy {
        max_advisor_rebuild_key_evaluations: expected.len(),
        max_advisor_rebuild_semantic_work_units: row_work,
        ..PhysicalRecoveryPolicy::default()
    }).unwrap();
    assert_eq!(report.rebuilt.len(), 1);
    assert_eq!(report.skipped_key_evaluation_budget.len(), 3);
    assert_eq!(report.advisor_rebuild_key_evaluations, expected.len());
    assert_eq!(report.advisor_rebuild_semantic_work_units, row_work);
    let after = runtime.snapshot().unwrap();
    assert_eq!(after.physical_direct_root().durable_artifact_cores176().unwrap().len(), 1);
    assert_eq!(after.physical_direct_root().relation(relation).unwrap().ordered().unwrap(), expected);
    assert!(std::sync::Arc::ptr_eq(
        before.physical_direct_root().relation(relation).unwrap(),
        after.physical_direct_root().relation(relation).unwrap(),
    ));
    assert!(matches!(
        runtime.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy::default()),
        Err(PhysicalExecutionError::StalePreparedTransition),
    ));
    drop(after);
    drop(before);
    drop(runtime);
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn cont592_wal_head_work_budget_counts_current_b1_not_checkpoint_rows() {
    let directory = durable_test_dir("cont592-wal-head-b1-work");
    let (context, registry, relation, layout, mut root) =
        scan_runtime_bundle(59_210, 69_210, &[2, 2, 4]);
    let binding = I64IndexBinding {
        relation, layout, key_column: 0, equivalence: sid(101),
    };
    root.cont192_install_direct_i64_for_test(binding, &registry).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::I64Index(binding)).unwrap();
    drop(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &directory, &registry,
    ).unwrap());
    let skip_policy = PhysicalRecoveryPolicy {
        max_advisor_estimated_bytes: 0,
        ..PhysicalRecoveryPolicy::default()
    };
    let (live, _) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_scope591(
        &directory, skip_policy,
    ).unwrap();
    let delta = scan_delta(relation, &[5, 6], &[], &context, &registry);
    live.commit_relation_data(
        ClientTransactionId::new(59_211),
        &[RevisionRelationMutation {
            relation, delta: &delta, object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }],
        RevisionId::new(59_211),
    ).unwrap();
    drop(live);
    let (reopened, scope) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_scope591(
        &directory, skip_policy,
    ).unwrap();
    assert!(scope.has_wal_continuation());
    assert_eq!(scope.head_bound_deferred_intent.len(), 1);
    let before = reopened.snapshot().unwrap();
    let rows = before.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
    assert_eq!(rows.len(), 5);
    let version = before.root_version();
    let no_work = reopened.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy {
        max_advisor_rebuild_key_evaluations: 3,
        ..PhysicalRecoveryPolicy::default()
    }).unwrap();
    assert_eq!(no_work.skipped_key_evaluation_budget.len(), 1);
    assert!(no_work.rebuilt.is_empty());
    assert_eq!(reopened.snapshot().unwrap().root_version(), version);
    let accepted = reopened.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy {
        max_advisor_rebuild_key_evaluations: 5,
        ..PhysicalRecoveryPolicy::default()
    }).unwrap();
    assert_eq!(accepted.rebuilt.len(), 1);
    assert_eq!(accepted.advisor_rebuild_key_evaluations, 5);
    let after = reopened.snapshot().unwrap();
    assert_eq!(after.physical_direct_root().relation(relation).unwrap().ordered().unwrap(), rows);
    assert_eq!(after.physical_direct_root().i64_index(binding).unwrap().row_count(), 5);
    assert!(std::sync::Arc::ptr_eq(
        before.physical_direct_root().relation(relation).unwrap(),
        after.physical_direct_root().relation(relation).unwrap(),
    ));
    drop(before);
    drop(after);
    drop(reopened);
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn cont592_multikey_b1_work_budget_matches_row_owned_reference() {
    let directory = durable_test_dir("cont592-multikey-work-reference");
    let (_, registry, relation, layout, mut root) =
        scan_runtime_bundle(59_220, 69_220, &[2, 3, 2, 7]);
    let binding = SemanticIndexBinding {
        relation, layout,
        key_parts: vec![
            SemanticIndexKeyPart { column: 0, equivalence: sid(101) },
            SemanticIndexKeyPart { column: 0, equivalence: sid(101) },
        ],
    };
    root.cont192_install_direct_statistics_for_test(binding.clone(), &registry).unwrap();
    root.cont192_mark_direct_advisor_for_test(
        UnifiedArtifactId::semantic_cardinality(binding.clone()),
    ).unwrap();
    let rows = root.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
    let exact_semantic = rows.iter().flat_map(|(_, row)| {
        binding.key_parts.iter().map(move |part|
            kernel_semantics::semantic_value_work_estimate(&row[part.column]).total_units()
        )
    }).sum::<usize>();
    drop(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &directory, &registry,
    ).unwrap());
    let (runtime, scope) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_scope591(
        &directory, PhysicalRecoveryPolicy {
            max_advisor_estimated_bytes: 0,
            ..PhysicalRecoveryPolicy::default()
        },
    ).unwrap();
    assert_eq!(scope.head_bound_deferred_intent.len(), 1);
    let before = runtime.snapshot().unwrap();
    let denied_key = runtime.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy {
        max_advisor_rebuild_key_evaluations: rows.len() * 2 - 1,
        ..PhysicalRecoveryPolicy::default()
    }).unwrap();
    assert_eq!(denied_key.skipped_key_evaluation_budget.len(), 1);
    let denied_semantic = runtime.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy {
        max_advisor_rebuild_key_evaluations: rows.len() * 2,
        max_advisor_rebuild_semantic_work_units: exact_semantic - 1,
        ..PhysicalRecoveryPolicy::default()
    }).unwrap();
    assert_eq!(denied_semantic.skipped_semantic_work_budget.len(), 1);
    assert!(denied_semantic.rebuilt.is_empty());
    let accepted = runtime.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy {
        max_advisor_rebuild_key_evaluations: rows.len() * 2,
        max_advisor_rebuild_semantic_work_units: exact_semantic,
        ..PhysicalRecoveryPolicy::default()
    }).unwrap();
    assert_eq!(accepted.rebuilt.len(), 1);
    assert_eq!(accepted.advisor_rebuild_key_evaluations, rows.len() * 2);
    assert_eq!(accepted.advisor_rebuild_semantic_work_units, exact_semantic);
    let after = runtime.snapshot().unwrap();
    assert_eq!(after.physical_direct_root().relation(relation).unwrap().ordered().unwrap(), rows);
    assert!(std::sync::Arc::ptr_eq(
        before.physical_direct_root().relation(relation).unwrap(),
        after.physical_direct_root().relation(relation).unwrap(),
    ));
    drop(after);
    drop(before);
    drop(runtime);
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn cont592_deferred_byte_budget_includes_existing_advisor_prefix() {
    let directory = durable_test_dir("cont592-existing-advisor-byte-budget");
    let (_, registry, relation, layout, mut root) =
        scan_runtime_bundle(59_230, 69_230, &[2, 4, 2, 5, 8]);
    let i64_binding = I64IndexBinding {
        relation, layout, key_column: 0, equivalence: sid(101),
    };
    let semantic = SemanticIndexBinding::single(relation, layout, 0, sid(101));
    root.cont192_install_direct_i64_for_test(i64_binding, &registry).unwrap();
    root.cont192_install_direct_quotient_for_test(semantic.clone(), &registry).unwrap();
    root.cont192_install_direct_statistics_for_test(semantic.clone(), &registry).unwrap();
    root.cont192_install_direct_observable_for_test(semantic.clone(), &registry).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::I64Index(i64_binding)).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_quotient(semantic.clone())).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_cardinality(semantic.clone())).unwrap();
    root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::semantic_observable(semantic)).unwrap();
    let full = root.physical_direct_root_arc_for_test326();
    let ids = full.advisor_managed_artifacts_for_test().iter().cloned().collect::<Vec<_>>();
    assert_eq!(ids.len(), 4);
    let mut one = full.clone();
    for identity in ids.iter().rev().take(3) {
        one = one.without_advisor_derivative585(identity).unwrap();
    }
    let cap = one.advisor_estimated_retained_bytes584().unwrap();
    assert!(cap > 0);
    let expected_rows = full.relation(relation).unwrap().ordered().unwrap();
    drop(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &directory, &registry,
    ).unwrap());
    let (runtime, scope) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority_with_recovery_scope591(
        &directory, PhysicalRecoveryPolicy {
            max_advisor_estimated_bytes: cap,
            ..PhysicalRecoveryPolicy::default()
        },
    ).unwrap();
    assert_eq!(scope.checkpoint_artifacts.rehydrated.len(), 1);
    assert_eq!(scope.checkpoint_artifacts.skipped_estimated_byte_budget.len(), 3);
    let before = runtime.snapshot().unwrap();
    assert_eq!(before.physical_direct_root().advisor_estimated_retained_bytes584().unwrap(), cap);
    let prior_version = before.root_version();
    let bounded = runtime.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy {
        max_advisor_estimated_bytes: cap,
        ..PhysicalRecoveryPolicy::default()
    }).unwrap();
    assert!(bounded.rebuilt.is_empty());
    assert_eq!(bounded.skipped_estimated_byte_budget.len(), 3);
    assert_eq!(bounded.advisor_estimated_bytes, cap);
    assert_eq!(runtime.snapshot().unwrap().root_version(), prior_version);
    let admitted = runtime.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy::default()).unwrap();
    assert_eq!(admitted.rebuilt.len(), 3);
    let after = runtime.snapshot().unwrap();
    assert_eq!(admitted.advisor_estimated_bytes,
        after.physical_direct_root().advisor_estimated_retained_bytes584().unwrap());
    assert_eq!(after.physical_direct_root().durable_artifact_cores176().unwrap().len(), 4);
    assert_eq!(after.physical_direct_root().relation(relation).unwrap().ordered().unwrap(), expected_rows);
    assert!(std::sync::Arc::ptr_eq(
        before.physical_direct_root().relation(relation).unwrap(),
        after.physical_direct_root().relation(relation).unwrap(),
    ));
    drop(after);
    drop(before);
    drop(runtime);
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn cont592_single_file_plain_aes_resume_respects_retained_advisor_budget() {
    for encrypted in [false, true] {
        let file = durable_test_dir(if encrypted {
            "cont592-existing-advisor-aes"
        } else { "cont592-existing-advisor-plain" }).with_extension("cfmd");
        let (_, registry, relation, layout, mut root) =
            scan_runtime_bundle(59_240, 69_240, &[4, 5, 4, 8]);
        let index = I64IndexBinding {
            relation, layout, key_column: 0, equivalence: sid(101),
        };
        let semantic = SemanticIndexBinding::single(relation, layout, 0, sid(101));
        root.cont192_install_direct_i64_for_test(index, &registry).unwrap();
        root.cont192_install_direct_statistics_for_test(semantic.clone(), &registry).unwrap();
        root.cont192_mark_direct_advisor_for_test(UnifiedArtifactId::I64Index(index)).unwrap();
        root.cont192_mark_direct_advisor_for_test(
            UnifiedArtifactId::semantic_cardinality(semantic),
        ).unwrap();
        let full = root.physical_direct_root_arc_for_test326();
        let ids = full.advisor_managed_artifacts_for_test().iter().cloned().collect::<Vec<_>>();
        assert_eq!(ids.len(), 2);
        let one = full.without_advisor_derivative585(ids.last().unwrap()).unwrap();
        let cap = one.advisor_estimated_retained_bytes584().unwrap();
        assert!(cap > 0);
        let specs = root.durable_materialization_specs();
        let recipes = root.durable_physical_artifact_specs();
        let cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
        let image = root.durable_physical_checkpoint188().unwrap();
        let encryption = if encrypted {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x92; 32]).unwrap(),
            )
        } else { kernel_durability::StorageEncryption::None };
        let mut store = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
            &file, &encryption, root.revision(), &specs, &recipes, &cores, &registry,
        ).unwrap();
        store.rotate_checkpoint_with_exact_physical188(
            root.revision(), &specs, &recipes, &cores, &image,
        ).unwrap();
        drop(store);
        let (runtime, scope) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_scope591(
            &file, &encryption, PhysicalRecoveryPolicy {
                max_advisor_estimated_bytes: cap,
                ..PhysicalRecoveryPolicy::default()
            },
        ).unwrap();
        assert_eq!(scope.checkpoint_artifacts.rehydrated.len(), 1);
        assert_eq!(scope.head_bound_deferred_intent.len(), 1);
        let before = runtime.snapshot().unwrap();
        let prior_version = before.root_version();
        assert_eq!(before.physical_direct_root().advisor_estimated_retained_bytes584().unwrap(), cap);
        let denied = runtime.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy {
            max_advisor_estimated_bytes: cap,
            ..PhysicalRecoveryPolicy::default()
        }).unwrap();
        assert!(denied.rebuilt.is_empty());
        assert_eq!(denied.skipped_estimated_byte_budget.len(), 1);
        assert_eq!(denied.advisor_estimated_bytes, cap);
        assert_eq!(runtime.snapshot().unwrap().root_version(), prior_version);
        let rebuilt = runtime.resume_verified_deferred_advisor589(PhysicalRecoveryPolicy::default()).unwrap();
        assert_eq!(rebuilt.rebuilt.len(), 1);
        let after = runtime.snapshot().unwrap();
        assert_eq!(after.physical_direct_root().durable_artifact_cores176().unwrap().len(), 2);
        assert_eq!(rebuilt.advisor_estimated_bytes,
            after.physical_direct_root().advisor_estimated_retained_bytes584().unwrap());
        assert!(std::sync::Arc::ptr_eq(
            before.physical_direct_root().relation(relation).unwrap(),
            after.physical_direct_root().relation(relation).unwrap(),
        ));
        drop(after);
        drop(before);
        runtime.checkpoint_rowless458().unwrap();
        drop(runtime);
        let (again, report) = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority_with_recovery_policy580(
            &file, &encryption, PhysicalRecoveryPolicy::default(),
        ).unwrap();
        assert_eq!(report.rehydrated.len(), 2);
        drop(again);
        std::fs::remove_file(file).unwrap();
    }
}

#[test]
fn cont593_source_issued_serving_views_reject_foreign_physical_root_token() {
    let (_, registry, relation, _, original) =
        scan_runtime_bundle(593_100, 593_200, &[4, 4, 9]);
    let (_, _, _, _, foreign_bundle) =
        scan_runtime_bundle(593_100, 593_200, &[4, 4, 9]);
    let foreign = foreign_bundle.physical_direct_root_arc_for_test326();
    let own = original.physical_direct_root_arc_for_test326();
    assert!(!std::sync::Arc::ptr_eq(&foreign, &own));
    assert_eq!(foreign.revision(), own.revision());
    assert_eq!(foreign.semantic_context(), own.semantic_context());

    let valid = RuntimeRevisionCell::new(original.clone_for_test())
        .snapshot()
        .unwrap();
    assert_eq!(valid.source_row_by_b1_rank459(relation, 1), Some(vec![Value::I64(4)]));
    assert!(valid.source_relation_b1_witness475(relation).is_some());
    assert!(valid.source_non_relation_view462().is_some());
    assert!(valid.source_non_relation_state462().is_some());
    assert!(valid.source_issued_rowless_projection464().is_some());
    assert!(valid.pinned_relation_reader().is_ok());

    let mut forged = original;
    forged.cont593_bind_foreign_source_token_for_test(&foreign);
    let invalid = RuntimeRevisionCell::new(forged).snapshot().unwrap();
    assert!(!valid.same_pinned_physical486(&invalid));
    assert!(invalid.source_relation_b1_witness475(relation).is_none());
    assert!(invalid.source_row_by_b1_rank459(relation, 0).is_none());
    assert!(invalid.source_non_relation_view462().is_none());
    assert!(invalid.source_non_relation_state462().is_none());
    assert!(invalid.source_issued_rowless_projection464().is_none());
    assert!(invalid.pinned_relation_reader().is_err());
    assert!(invalid.bind_source_epoch([relation]).is_err());
    let query = RelExpr::Scan(relation);
    assert!(invalid.observe_query(&query, &registry).is_err());
}

#[test]
fn cont593_rowless_serving_rejects_foreign_source_epoch_even_if_rows_match() {
    let (_, registry, relation, _, original) =
        scan_runtime_bundle(593_300, 593_400, &[7, 7, 8]);
    let (_, _, _, _, foreign_bundle) =
        scan_runtime_bundle(593_300, 593_400, &[7, 7, 8]);
    let foreign = foreign_bundle.physical_direct_root_arc_for_test326();
    let cell = RuntimeRevisionCell::<kernel_revision::RowlessRevisionCandidate>::try_from_full_root(
        original, &registry,
    ).unwrap();
    let actual = cell.snapshot().unwrap();
    assert!(actual.source_row_by_b1_rank459(relation, 1).is_some());
    assert!(actual.source_non_relation_view462().is_some());
    assert!(actual.source_issued_rowless_projection464().is_some());

    let forged = actual.root().cont593_clone_with_foreign_source_token_for_test(&foreign);
    let invalid = RuntimeRevisionCell::new(forged).snapshot().unwrap();
    assert!(!actual.same_pinned_physical486(&invalid));
    assert_eq!(invalid.source_revision_id460(), actual.source_revision_id460());
    assert_eq!(invalid.source_semantic_context460(), actual.source_semantic_context460());
    assert!(invalid.source_relation_b1_witness475(relation).is_none());
    assert!(invalid.source_row_by_b1_rank459(relation, 1).is_none());
    assert!(invalid.source_non_relation_view462().is_none());
    assert!(invalid.source_non_relation_state462().is_none());
    assert!(invalid.source_issued_rowless_projection464().is_none());
    assert!(invalid.pinned_relation_reader().is_err());
    assert!(invalid.observe_query(&RelExpr::Scan(relation), &registry).is_err());
}

fn cont595_historical_unobserved_and_aba_case(single_file: Option<bool>) {
    let tag = match single_file {
        None => "directory",
        Some(false) => "plain",
        Some(true) => "aes",
    };
    let location = durable_test_dir(&format!("cont595-history-{tag}"));
    let path = if single_file.is_some() { location.with_extension("cfmd") } else { location };
    let encryption = if single_file == Some(true) {
        kernel_durability::StorageEncryption::aes256_gcm_siv(
            kernel_durability::StorageEncryptionKey::try_new([0x95; 32]).unwrap(),
        )
    } else {
        kernel_durability::StorageEncryption::None
    };
    let (context, registry, left, right, _) = two_relation_context();
    let left_binding = LayoutBinding { id: LayoutId(59_500), family: LayoutFamily::Columnar };
    let right_binding = LayoutBinding { id: LayoutId(59_501), family: LayoutFamily::Columnar };
    let mut model = kernel_model::FiniteModel::default();
    model.relations.insert(left, vec![vec![Value::I64(1)], vec![Value::I64(2)]]);
    model.relations.insert(right, vec![vec![Value::I64(1)], vec![Value::I64(2)]]);
    let revision = kernel_revision::Revision::build(
        RevisionId::new(59_500), &context, &registry,
        kernel_model::DatabaseState { model, ..kernel_model::DatabaseState::default() },
    ).unwrap();
    let mut store = PhysicalStore::default();
    store.install(left, left_binding,
        NativeRelation::typed_columnar(vec![NativeColumn::I64(vec![1, 2].into())]).unwrap(),
    ).unwrap();
    store.install(right, right_binding,
        NativeRelation::typed_columnar(vec![NativeColumn::I64(vec![1, 2].into())]).unwrap(),
    ).unwrap();
    let root = RuntimeRevisionBundle::build(
        revision, store,
        BTreeMap::from([(left, left_binding), (right, right_binding)]),
        &[RuntimeMaterializationSpec {
            id: MaterializationId::new(59_500), query: RelExpr::Scan(left),
        }], &registry,
    ).unwrap();
    let runtime = if single_file.is_some() {
        DurableRuntime::create_with_storage_options(
            root, &path, &registry,
            &RuntimeStorageOptions::new(RuntimeDurabilityBackend::SingleFile)
                .with_encryption(encryption.clone()),
        ).unwrap()
    } else {
        DurableRuntime::create(root, &path, &registry).unwrap()
    };
    runtime.checkpoint().unwrap();
    let query = RelExpr::Scan(left);
    let source = runtime.snapshot().unwrap();
    let mut observed = MaterializedRelPlanState::build(
        &query, &source.revision().state().model, &context, &registry,
    ).unwrap();
    observed.bind_revision(RevisionId::new(59_500)).unwrap();
    let original = kernel_query::RelCausalCapsule::capture(&observed).unwrap();
    drop(source);
    let unrelated = scan_delta(right, &[3], &[1], &context, &registry);
    runtime.commit_derived_relation_data(
        ClientTransactionId::new(59_501),
        &DerivedRelationTransitionRequest {
            source_revision: RevisionId::new(59_500),
            target_revision: RevisionId::new(59_501),
            mutations: &[RevisionRelationMutation {
                relation: right, delta: &unrelated, object_field_writes: &[],
                authorization: kernel_durability::DurableRelationAuthorization::default(),
            }],
        },
    ).unwrap();
    let aba = scan_delta(left, &[1], &[1], &context, &registry);
    runtime.commit_derived_relation_data(
        ClientTransactionId::new(59_502),
        &DerivedRelationTransitionRequest {
            source_revision: RevisionId::new(59_501),
            target_revision: RevisionId::new(59_502),
            mutations: &[RevisionRelationMutation {
                relation: left, delta: &aba, object_field_writes: &[],
                authorization: kernel_durability::DurableRelationAuthorization::default(),
            }],
        },
    ).unwrap();
    let relevant = scan_delta(left, &[9], &[2], &context, &registry);
    runtime.commit_derived_relation_data_guarded_with_dependencies_and_relational_observations(
        ClientTransactionId::new(59_503),
        &DerivedRelationTransitionRequest {
            source_revision: RevisionId::new(59_502),
            target_revision: RevisionId::new(59_503),
            mutations: &[RevisionRelationMutation {
                relation: left, delta: &relevant, object_field_writes: &[],
                authorization: kernel_durability::DurableRelationAuthorization::default(),
            }],
        }, None, None,
        &[RuntimeRelationalCausalObservation {
            observation_id: 595,
            observed_revision: RevisionId::new(59_500),
            intent_prefix: kernel_durability::DurableIntentPrefix::empty(),
            capsule: original.clone(),
            plan_factor_count_proof700: None,
            multi_root_count_proof703: None,
            mixed_count_sum_proof707: None,
            forest_cohort_receipt732: None,
        }],
    ).unwrap();
    drop(runtime);
    let effect_id = if single_file.is_some() {
        let (mut durable, scan) = kernel_durability::DurableRevisionStore
            ::open_single_file_with_encryption(&path, &encryption).unwrap();
        let evidence = durable.certify_single_file_native_tail557(&scan).unwrap();
        kernel_durability::PublishedNativeReplayEvidence557::receipt(
            &evidence, RevisionId::new(59_503),
        ).unwrap().id.0
    } else {
        let tail = kernel_durability::DurableRevisionStore
            ::read_published_native_tail381(&path).unwrap();
        tail.receipt(RevisionId::new(59_503)).unwrap().id.0
    };
    let reopened = if single_file.is_some() {
        DurableRuntime::<kernel_revision::RowlessRevisionCandidate>
            ::open_single_file_rowless_authority558(&path, &encryption).unwrap()
    } else {
        DurableRuntime::<kernel_revision::RowlessRevisionCandidate>
            ::open_rowless_authority(&path).unwrap()
    };
    let head = reopened.snapshot().unwrap();
    let restored = head.cont394_relational_capsule(effect_id, 595).unwrap();
    assert_eq!(restored.revision(), RevisionId::new(59_500));
    assert_eq!(head.revision_id(), RevisionId::new(59_503));
    let future = BTreeMap::from([(
        left, scan_delta(left, &[11], &[1], &context, &registry),
    )]);
    assert_eq!(restored.impact_relation_deltas(&future, &context, &registry).unwrap(),
               original.impact_relation_deltas(&future, &context, &registry).unwrap());
    drop(head);
    drop(reopened);
    if single_file.is_some() { std::fs::remove_file(path).unwrap(); }
    else { std::fs::remove_dir_all(path).unwrap(); }
}

#[test]
fn cont595_historical_unobserved_nonempty_carrier_and_value_neutral_aba_directory() {
    cont595_historical_unobserved_and_aba_case(None);
}

#[test]
fn cont595_historical_unobserved_nonempty_carrier_and_value_neutral_aba_single_file() {
    for encrypted in [false, true] {
        cont595_historical_unobserved_and_aba_case(Some(encrypted));
    }
}

fn cont596_historical_prefix_retains_unrelated_virtual_epoch(single_file: Option<bool>) {
    let tag = match single_file { None => "directory", Some(false) => "plain", Some(true) => "aes" };
    let directory = durable_test_dir(&format!("cont596-historical-prefix-{tag}"));
    let path = if single_file.is_some() { directory.with_extension("cfmd") } else { directory };
    let encryption = if single_file == Some(true) {
        kernel_durability::StorageEncryption::aes256_gcm_siv(
            kernel_durability::StorageEncryptionKey::try_new([0x96; 32]).unwrap(),
        )
    } else { kernel_durability::StorageEncryption::None };
    let (context, registry, left, right, _) = two_relation_context();
    let mut model = kernel_model::FiniteModel::default();
    model.relations.insert(left, vec![vec![Value::I64(1)], vec![Value::I64(2)]]);
    model.relations.insert(right, vec![vec![Value::I64(1)], vec![Value::I64(2)]]);
    let initial = RevisionId::new(59_600);
    let revision = kernel_revision::Revision::build(
        initial, &context, &registry,
        kernel_model::DatabaseState { model, ..kernel_model::DatabaseState::default() },
    ).unwrap();
    let bindings = BTreeMap::from([
        (left, LayoutBinding { id: LayoutId(59_600), family: LayoutFamily::Columnar }),
        (right, LayoutBinding { id: LayoutId(59_601), family: LayoutFamily::Columnar }),
    ]);
    let mut physical = PhysicalStore::default();
    for (relation, binding) in &bindings {
        physical.install(*relation, *binding,
            NativeRelation::typed_columnar(vec![NativeColumn::I64(vec![1, 2].into())]).unwrap(),
        ).unwrap();
    }
    let root = RuntimeRevisionBundle::build(revision, physical, bindings,
        &[RuntimeMaterializationSpec {
            id: MaterializationId::new(59_600), query: RelExpr::Scan(left),
        }], &registry,
    ).unwrap();
    let runtime = if single_file.is_some() {
        DurableRuntime::create_with_storage_options(root, &path, &registry,
            &RuntimeStorageOptions::new(RuntimeDurabilityBackend::SingleFile)
                .with_encryption(encryption.clone()),
        ).unwrap()
    } else { DurableRuntime::create(root, &path, &registry).unwrap() };
    runtime.checkpoint().unwrap();
    let query = RelExpr::Scan(left);
    let pinned = runtime.snapshot().unwrap();
    let mut forest = kernel_query::RelObservationForest::build(
        &[query.clone()], &pinned.revision().state().model, &context, &registry,
    ).unwrap();
    forest.bind_revision(initial).unwrap();
    let after_unrelated = forest.advance_certified_unaffected_epoch596(
        RevisionId::new(59_601), &context,
    ).unwrap();
    let stage = scan_delta(left, &[7], &[], &context, &registry);
    let prefixed = after_unrelated.candidate_from_relation_deltas_for_revision(
        RevisionId::new(59_602), &BTreeMap::from([(left, stage)]), &context, &registry,
    ).unwrap().0;
    let original = kernel_query::RelCausalCapsule::capture_forest_root(
        Arc::new(prefixed), 0,
    ).unwrap();
    drop(pinned);
    let mutation = |relation, inserted: i64, removed: Option<i64>|
        kernel_durability::DurableRelationMutation {
            relation, inserted: vec![vec![Value::I64(inserted)]],
            removed: removed.into_iter().map(|value| vec![Value::I64(value)]).collect(),
            object_field_writes: Vec::new(),
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        };
    let prefix = kernel_durability::DurableIntentPrefix::empty()
        .append(vec![mutation(right, 3, Some(1))])
        .append(vec![mutation(left, 7, None)]);
    let change = scan_delta(left, &[9], &[1], &context, &registry);
    runtime.commit_derived_relation_data_guarded_with_dependencies_and_relational_observations(
        ClientTransactionId::new(59_601),
        &DerivedRelationTransitionRequest {
            source_revision: initial, target_revision: RevisionId::new(59_601),
            mutations: &[RevisionRelationMutation {
                relation: left, delta: &change, object_field_writes: &[],
                authorization: kernel_durability::DurableRelationAuthorization::default(),
            }],
        }, None, None,
        &[RuntimeRelationalCausalObservation {
            observation_id: 596, observed_revision: initial,
            intent_prefix: prefix, capsule: original.clone(),
            plan_factor_count_proof700: None,
            multi_root_count_proof703: None,
            mixed_count_sum_proof707: None,
            forest_cohort_receipt732: None,
        }],
    ).unwrap();
    drop(runtime);
    let effect_id = if single_file.is_some() {
        let (mut durable, scan) = kernel_durability::DurableRevisionStore
            ::open_single_file_with_encryption(&path, &encryption).unwrap();
        let evidence = durable.certify_single_file_native_tail557(&scan).unwrap();
        kernel_durability::PublishedNativeReplayEvidence557::receipt(
            &evidence, RevisionId::new(59_601),
        ).unwrap().id.0
    } else {
        let tail = kernel_durability::DurableRevisionStore
            ::read_published_native_tail381(&path).unwrap();
        tail.receipt(RevisionId::new(59_601)).unwrap().id.0
    };
    let reopened = if single_file.is_some() {
        DurableRuntime::<kernel_revision::RowlessRevisionCandidate>
            ::open_single_file_rowless_authority558(&path, &encryption).unwrap()
    } else {
        DurableRuntime::<kernel_revision::RowlessRevisionCandidate>
            ::open_rowless_authority(&path).unwrap()
    };
    let snapshot = reopened.snapshot().unwrap();
    let rebuilt = snapshot.cont394_relational_capsule(effect_id, 596).unwrap();
    assert_eq!(rebuilt.revision(), RevisionId::new(59_602));
    assert_eq!(rebuilt.query(), &query);
    let future = BTreeMap::from([(left, scan_delta(left, &[11], &[7], &context, &registry))]);
    assert_eq!(rebuilt.impact_relation_deltas(&future, &context, &registry).unwrap(),
               original.impact_relation_deltas(&future, &context, &registry).unwrap());
    drop(snapshot);
    drop(reopened);
    if single_file.is_some() { std::fs::remove_file(path).unwrap(); }
    else { std::fs::remove_dir_all(path).unwrap(); }
}

#[test]
fn cont596_historical_unrelated_prefix_epoch_directory() {
    cont596_historical_prefix_retains_unrelated_virtual_epoch(None);
}

#[test]
fn cont596_historical_unrelated_prefix_epoch_single_file() {
    for encrypted in [false, true] {
        cont596_historical_prefix_retains_unrelated_virtual_epoch(Some(encrypted));
    }
}
fn cont597_mixed_non_relation_history_case(single_file: Option<bool>) {
    let tag = match single_file { None => "directory", Some(false) => "plain", Some(true) => "aes" };
    let dir = durable_test_dir(&format!("cont597-mixed-history-{tag}"));
    let path = if single_file.is_some() { dir.with_extension("cfmd") } else { dir };
    let encryption = if single_file == Some(true) {
        kernel_durability::StorageEncryption::aes256_gcm_siv(
            kernel_durability::StorageEncryptionKey::try_new([0x97; 32]).unwrap(),
        )
    } else { kernel_durability::StorageEncryption::None };
    let relation = sid(59_710);
    let equivalence = sid(59_711);
    let entity_type = sid(59_712);
    let field = sid(59_713);
    let entity = EntityId::new(59_714);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::TextExact);
    let context = migration_context(59_710, 59_710, relation, equivalence, entity_type, field, digest);
    let source_revision = RevisionId::new(59_710);
    let source = kernel_revision::Revision::build(
        source_revision, &context, &registry,
        migration_state(entity_type, field, relation, &[(entity, 1)], &["A"]),
    ).unwrap();
    let target = kernel_revision::Revision::build(
        RevisionId::new(59_711), &context, &registry,
        migration_state(entity_type, field, relation, &[(entity, 2)], &["B"]),
    ).unwrap();
    let model_delta = DurableModelDelta::between(source.state(), target.state());
    assert!(!model_delta.fields.is_empty());
    let mut physical = PhysicalStore::default();
    physical.install(relation, LayoutBinding::RECOVERY_ROW_STORE,
        NativeRelation::row_store(vec![vec![Value::Text("A".into())]]),
    ).unwrap();
    let bundle = RuntimeRevisionBundle::build(source.clone(), physical,
        BTreeMap::from([(relation, LayoutBinding::RECOVERY_ROW_STORE)]),
        &[RuntimeMaterializationSpec {
            id: MaterializationId::new(59_710), query: RelExpr::Scan(relation),
        }], &registry,
    ).unwrap();
    let runtime = if single_file.is_some() {
        DurableRuntime::create_with_storage_options(bundle, &path, &registry,
            &RuntimeStorageOptions::new(RuntimeDurabilityBackend::SingleFile)
                .with_encryption(encryption.clone()),
        ).unwrap()
    } else { DurableRuntime::create(bundle, &path, &registry).unwrap() };
    runtime.checkpoint().unwrap();
    let query = RelExpr::Scan(relation);
    let mut original_plan = MaterializedRelPlanState::build(
        &query, &source.state().model, &context, &registry,
    ).unwrap();
    original_plan.bind_revision(source_revision).unwrap();
    let original = kernel_query::RelCausalCapsule::capture(&original_plan).unwrap();
    let delta = |insert: &str, remove: &str| RelationDelta {
        inserted: vec![vec![Value::Text(insert.into())]],
        removed: vec![vec![Value::Text(remove.into())]],
        result_type: query.typecheck(&context, &registry).unwrap(),
    };
    let first_delta = delta("B", "A");
    runtime.commit_mixed_revision(ClientTransactionId::new(59_711),
        &MixedRevisionTransitionRequest {
            source_revision, target_revision: &target,
            mutations: &[RevisionRelationMutation {
                relation, delta: &first_delta, object_field_writes: &[],
                authorization: kernel_durability::DurableRelationAuthorization::default(),
            }],
            model_delta: &model_delta, certified_transition: None, registry: &registry,
        },
    ).unwrap();
    let second_delta = delta("C", "B");
    runtime.commit_derived_relation_data_guarded_with_dependencies_and_relational_observations(
        ClientTransactionId::new(59_712),
        &DerivedRelationTransitionRequest {
            source_revision: target.id(), target_revision: RevisionId::new(59_712),
            mutations: &[RevisionRelationMutation {
                relation, delta: &second_delta, object_field_writes: &[],
                authorization: kernel_durability::DurableRelationAuthorization::default(),
            }],
        }, None, None,
        &[RuntimeRelationalCausalObservation {
            observation_id: 597, observed_revision: source_revision,
            intent_prefix: kernel_durability::DurableIntentPrefix::empty(),
            capsule: original.clone(),
            plan_factor_count_proof700: None,
            multi_root_count_proof703: None,
            mixed_count_sum_proof707: None,
            forest_cohort_receipt732: None,
        }],
    ).unwrap();
    drop(runtime);
    let (effect_id, complement) = if single_file.is_some() {
        let (mut store, scan) = kernel_durability::DurableRevisionStore
            ::open_single_file_with_encryption(&path, &encryption).unwrap();
        let evidence = store.certify_single_file_native_tail557(&scan).unwrap();
        let first = kernel_durability::PublishedNativeReplayEvidence557::receipt(
            &evidence, target.id(),
        ).unwrap();
        let complement = match &first.change {
            kernel_durability::DurableRevisionChange::MixedRevision {
                model_complement: Some(inverse), ..
            } => inverse.clone(),
            _ => panic!("mixed WAL must preserve nonempty complement"),
        };
        let id = kernel_durability::PublishedNativeReplayEvidence557::receipt(
            &evidence, RevisionId::new(59_712),
        ).unwrap().id.0;
        (id, complement)
    } else {
        let tail = kernel_durability::DurableRevisionStore::read_published_native_tail381(&path).unwrap();
        let first = tail.receipt(target.id()).unwrap();
        let complement = match &first.change {
            kernel_durability::DurableRevisionChange::MixedRevision {
                model_complement: Some(inverse), ..
            } => inverse.clone(),
            _ => panic!("mixed WAL must preserve nonempty complement"),
        };
        (tail.receipt(RevisionId::new(59_712)).unwrap().id.0, complement)
    };
    assert!(!complement.is_empty());
    assert!(!complement.fields.is_empty());
    let reopened = if single_file.is_some() {
        DurableRuntime::<kernel_revision::RowlessRevisionCandidate>
            ::open_single_file_rowless_authority558(&path, &encryption).unwrap()
    } else {
        DurableRuntime::<kernel_revision::RowlessRevisionCandidate>
            ::open_rowless_authority(&path).unwrap()
    };
    let snapshot = reopened.snapshot().unwrap();
    assert_eq!(snapshot.revision_id(), RevisionId::new(59_712));
    assert_eq!(snapshot.rowless_revision().non_relation_view().fields,
               target.state().non_relation_view().fields);
    let restored = snapshot.cont394_relational_capsule(effect_id, 597).unwrap();
    assert_eq!(restored.revision(), source_revision);
    let future = BTreeMap::from([(relation, delta("D", "A"))]);
    assert_eq!(restored.impact_relation_deltas(&future, &context, &registry).unwrap(),
               original.impact_relation_deltas(&future, &context, &registry).unwrap());
    drop(snapshot);
    drop(reopened);
    if single_file.is_some() { std::fs::remove_file(path).unwrap(); }
    else { std::fs::remove_dir_all(path).unwrap(); }
}

#[test]
fn cont597_nonempty_non_relation_inverse_with_historical_capsule_directory() {
    cont597_mixed_non_relation_history_case(None);
}

#[test]
fn cont597_nonempty_non_relation_inverse_with_historical_capsule_single_file() {
    for encrypted in [false, true] {
        cont597_mixed_non_relation_history_case(Some(encrypted));
    }
}

#[test]
fn cont598_native_receipt_identity_rejects_forged_epoch_effect_and_inverse() {
    let dir = durable_test_dir("cont598-mixed-receipt-identity");
    let relation = sid(59_810);
    let equivalence = sid(59_811);
    let entity_type = sid(59_812);
    let field = sid(59_813);
    let entity = EntityId::new(59_814);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::TextExact);
    let context = migration_context(59_810, 59_810, relation, equivalence, entity_type, field, digest);
    let source = kernel_revision::Revision::build(
        RevisionId::new(59_810), &context, &registry,
        migration_state(entity_type, field, relation, &[(entity, 1)], &["A"]),
    ).unwrap();
    let target = kernel_revision::Revision::build(
        RevisionId::new(59_811), &context, &registry,
        migration_state(entity_type, field, relation, &[(entity, 2)], &["B"]),
    ).unwrap();
    let model_delta = DurableModelDelta::between(source.state(), target.state());
    let mut physical = PhysicalStore::default();
    physical.install(relation, LayoutBinding::RECOVERY_ROW_STORE,
        NativeRelation::row_store(vec![vec![Value::Text("A".into())]]),
    ).unwrap();
    let bundle = RuntimeRevisionBundle::build(source.clone(), physical,
        BTreeMap::from([(relation, LayoutBinding::RECOVERY_ROW_STORE)]),
        &[RuntimeMaterializationSpec {
            id: MaterializationId::new(59_810), query: RelExpr::Scan(relation),
        }], &registry,
    ).unwrap();
    let runtime = DurableRuntime::create(bundle, &dir, &registry).unwrap();
    runtime.checkpoint().unwrap();
    let query = RelExpr::Scan(relation);
    let delta = RelationDelta {
        inserted: vec![vec![Value::Text("B".into())]],
        removed: vec![vec![Value::Text("A".into())]],
        result_type: query.typecheck(&context, &registry).unwrap(),
    };
    runtime.commit_mixed_revision(ClientTransactionId::new(59_811),
        &MixedRevisionTransitionRequest {
            source_revision: source.id(), target_revision: &target,
            mutations: &[RevisionRelationMutation {
                relation, delta: &delta, object_field_writes: &[],
                authorization: kernel_durability::DurableRelationAuthorization::default(),
            }],
            model_delta: &model_delta, certified_transition: None, registry: &registry,
        },
    ).unwrap();
    drop(runtime);
    let tail = kernel_durability::DurableRevisionStore::read_published_native_tail381(&dir).unwrap();
    let descriptor = &tail.scan().committed()[0].descriptor;
    let receipt = tail.receipt(target.id()).unwrap();
    assert!(crate::runtime_impl::receipt_matches_native_descriptor598(receipt, descriptor));
    let mut forged = receipt.as_ref().clone();
    forged.transaction_epoch = kernel_durability::IdempotencyEpoch::new(
        receipt.transaction_epoch.raw() + 1,
    );
    assert!(forged.validate_identity().is_ok());
    assert!(!crate::runtime_impl::receipt_matches_native_descriptor598(&forged, descriptor));
    forged = receipt.as_ref().clone();
    forged.id = kernel_change::RevisionEffectId(receipt.id.0 + 1);
    assert!(forged.validate_identity().is_ok());
    assert!(!crate::runtime_impl::receipt_matches_native_descriptor598(&forged, descriptor));
    forged = receipt.as_ref().clone();
    if let kernel_durability::DurableRevisionChange::MixedRevision {
        model_complement: Some(inverse), ..
    } = &mut forged.change {
        assert!(!inverse.fields.is_empty());
        inverse.fields[0].value = Some(Value::I64(99));
    } else { panic!("expected persisted mixed complement") }
    assert!(forged.validate_identity().is_ok());
    assert!(!crate::runtime_impl::receipt_matches_native_descriptor598(&forged, descriptor));
    drop(tail);
    let reopened = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>
        ::open_rowless_authority(&dir).unwrap();
    assert_eq!(reopened.snapshot().unwrap().revision_id(), target.id());
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont598_native_history_cannot_cross_full_replacement_without_old_authority() {
    let dir = durable_test_dir("cont598-full-boundary-history");
    let (context, registry, relation, _layout, root) =
        scan_runtime_bundle(59_820, 59_821, &[1, 2, 3]);
    let original_revision = root.revision().id();
    let query = RelExpr::Scan(relation);
    let mut source_plan = MaterializedRelPlanState::build(
        &query, &root.revision().state().model, &context, &registry,
    ).unwrap();
    source_plan.bind_revision(original_revision).unwrap();
    let historical_capsule = kernel_query::RelCausalCapsule::capture(&source_plan).unwrap();
    let target = kernel_revision::Revision::build(
        RevisionId::new(59_822), &context, &registry,
        root.revision().state().clone(),
    ).unwrap();
    let full = DurableRuntime::create(root, &dir, &registry).unwrap();
    full.checkpoint().unwrap();
    full.replace_revision(ClientTransactionId::new(59_822),
        &FullRevisionTransitionRequest { target_revision: &target, registry: &registry },
    ).unwrap();
    let delta = scan_delta(relation, &[4], &[1], &context, &registry);
    let result = full.commit_derived_relation_data_guarded_with_dependencies_and_relational_observations(
        ClientTransactionId::new(59_823),
        &DerivedRelationTransitionRequest {
            source_revision: target.id(), target_revision: RevisionId::new(59_823),
            mutations: &[RevisionRelationMutation {
                relation, delta: &delta, object_field_writes: &[],
                authorization: kernel_durability::DurableRelationAuthorization::default(),
            }],
        }, None, None,
        &[RuntimeRelationalCausalObservation {
            observation_id: 598, observed_revision: original_revision,
            intent_prefix: kernel_durability::DurableIntentPrefix::empty(),
            capsule: historical_capsule,
            plan_factor_count_proof700: None,
            multi_root_count_proof703: None,
            mixed_count_sum_proof707: None,
            forest_cohort_receipt732: None,
        }],
    );
    // Either the writer rejects uncertified historical authority, or the
    // native cold reader must reject the ensuing WAL history.
    if result.is_ok() {
        drop(full);
        assert!(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>
            ::open_rowless_authority(&dir).is_err());
    } else {
        drop(full);
    }
    std::fs::remove_dir_all(dir).unwrap();
}

fn cont599_crc32c(bytes: &[u8]) -> u32 {
    let mut crc = !0_u32;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (if crc & 1 == 1 { 0x82F6_3B78 } else { 0 });
        }
    }
    !crc
}

fn cont599_reframe(bytes: &mut [u8], offset: usize, length: usize) {
    let payload = &bytes[offset + 36..offset + 36 + length];
    let crc = cont599_crc32c(payload);
    bytes[offset + 28..offset + 32].copy_from_slice(&crc.to_le_bytes());
    let header_crc = cont599_crc32c(&bytes[offset..offset + 32]);
    bytes[offset + 32..offset + 36].copy_from_slice(&header_crc.to_le_bytes());
}

fn cont599_patch_wal_inverse_bytes(bytes: &mut [u8]) {
    use sha2::Digest;
    assert_eq!(cont599_crc32c(b"123456789"), 0xE306_9283);
    let mut frames = Vec::new();
    let mut cursor = 0_usize;
    while cursor < bytes.len() {
        assert_eq!(&bytes[cursor..cursor + 4], b"CFMW");
        let size = u32::from_le_bytes(bytes[cursor + 8..cursor + 12].try_into().unwrap()) as usize;
        let end = cursor + 36 + size;
        assert!(end <= bytes.len());
        assert_eq!(cont599_crc32c(&bytes[cursor + 36..end]),
                   u32::from_le_bytes(bytes[cursor + 28..cursor + 32].try_into().unwrap()));
        frames.push((cursor, size, bytes[cursor + 6]));
        cursor = end;
    }
    let (prepare, plen, _) = *frames.iter().find(|(_, _, kind)| *kind == 1).unwrap();
    let (commit, clen, _) = *frames.iter().find(|(_, _, kind)| *kind == 2).unwrap();
    assert_eq!(clen, 12);
    let payload = &mut bytes[prepare + 36..prepare + 36 + plen];
    let mut hasher = sha2::Sha256::new();
    let mut hashed_suffix = Vec::new();
    for i in 0..=payload.len().saturating_sub(32) {
        if hasher.clone().finalize().as_slice() == &payload[i..i + 32] {
            hashed_suffix.push(i);
        }
        hasher.update([payload[i]]);
    }
    assert_eq!(hashed_suffix.len(), 1, "the physical WAL image SHA-256 is unique");
    let old = [2_u8].into_iter().chain(314_159_265_358_979_i64.to_le_bytes()).collect::<Vec<_>>();
    let places: Vec<_> = payload.windows(old.len()).enumerate()
        .filter_map(|(i, w)| (w == old).then_some(i)).collect();
    assert_eq!(places.len(), 1, "test must modify precisely one serialized inverse value");
    let position = places[0];
    payload[position + 1..position + 9].copy_from_slice(&314_159_265_358_980_i64.to_le_bytes());
    for position in hashed_suffix {
        let digest = sha2::Sha256::digest(&payload[..position]);
        payload[position..position + 32].copy_from_slice(&digest);
    }
    cont599_reframe(bytes, prepare, plen);
    let new_prepare_crc = bytes[prepare + 28..prepare + 32].to_vec();
    bytes[commit + 36 + 8..commit + 36 + 12].copy_from_slice(&new_prepare_crc);
    cont599_reframe(bytes, commit, clen);
    for (offset, len, _) in frames {
        assert_eq!(cont599_crc32c(&bytes[offset + 36..offset + 36 + len]),
                   u32::from_le_bytes(bytes[offset + 28..offset + 32].try_into().unwrap()));
        assert_eq!(cont599_crc32c(&bytes[offset..offset + 32]),
                   u32::from_le_bytes(bytes[offset + 32..offset + 36].try_into().unwrap()));
    }
}

/// Rebind every physical CFNA hash after a hostile byte-level mutation. An
/// outer-valid hash chain must never authorize a foreign causal PREPARE/effect.
fn cont964_mutate_native_cfna(
    bytes: &mut [u8],
    mut mutate: impl FnMut(u8, &mut [u8]),
) {
    use sha2::Digest;
    const DOMAIN: &[u8] = b"CFMD-NATIVE-CAUSAL-APPEND-v2\0";
    assert!(bytes.len() >= 64 && &bytes[..4] == b"CFNA");
    let mut root = sha2::Sha256::new();
    root.update(DOMAIN);
    root.update(&bytes[..64]);
    let mut root: [u8; 32] = root.finalize().into();
    let mut offset = 64;
    while offset < bytes.len() {
        assert!(bytes.len() - offset >= 4);
        let size = u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap()) as usize;
        assert!(size >= 9 && offset + 4 + size + 32 <= bytes.len());
        let body_start = offset + 4;
        let body_end = body_start + size;
        let kind = bytes[body_start];
        mutate(kind, &mut bytes[body_start..body_end]);
        let mut hasher = sha2::Sha256::new();
        hasher.update(DOMAIN);
        hasher.update(root);
        hasher.update((size as u32).to_le_bytes());
        hasher.update(&bytes[body_start..body_end]);
        root = hasher.finalize().into();
        bytes[body_end..body_end + 32].copy_from_slice(&root);
        offset = body_end + 32;
    }
    assert_eq!(offset, bytes.len());
}

#[test]
fn cont599_outer_valid_native_inverse_tampering_is_rejected() {
    let dir = durable_test_dir("cont599-disk-wal-tamper");
    let relation = sid(59_910);
    let equivalence = sid(59_911);
    let entity_type = sid(59_912);
    let field = sid(59_913);
    let entity = EntityId::new(59_914);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::TextExact);
    let context = migration_context(59_910, 59_910, relation, equivalence, entity_type, field, digest);
    let source = kernel_revision::Revision::build(
        RevisionId::new(59_910), &context, &registry,
        migration_state(entity_type, field, relation, &[(entity, 314_159_265_358_979)], &["A"]),
    ).unwrap();
    let target = kernel_revision::Revision::build(
        RevisionId::new(59_911), &context, &registry,
        migration_state(entity_type, field, relation, &[(entity, 2)], &["B"]),
    ).unwrap();
    let model_delta = DurableModelDelta::between(source.state(), target.state());
    let mut physical = PhysicalStore::default();
    physical.install(relation, LayoutBinding::RECOVERY_ROW_STORE,
        NativeRelation::row_store(vec![vec![Value::Text("A".into())]]),
    ).unwrap();
    let bundle = RuntimeRevisionBundle::build(source.clone(), physical,
        BTreeMap::from([(relation, LayoutBinding::RECOVERY_ROW_STORE)]),
        &[RuntimeMaterializationSpec {
            id: MaterializationId::new(59_910), query: RelExpr::Scan(relation),
        }], &registry,
    ).unwrap();
    let runtime = DurableRuntime::create(bundle, &dir, &registry).unwrap();
    runtime.checkpoint().unwrap();
    let query = RelExpr::Scan(relation);
    let delta = RelationDelta {
        inserted: vec![vec![Value::Text("B".into())]],
        removed: vec![vec![Value::Text("A".into())]],
        result_type: query.typecheck(&context, &registry).unwrap(),
    };
    runtime.commit_mixed_revision(ClientTransactionId::new(59_911),
        &MixedRevisionTransitionRequest {
            source_revision: source.id(), target_revision: &target,
            mutations: &[RevisionRelationMutation {
                relation, delta: &delta, object_field_writes: &[],
                authorization: kernel_durability::DurableRelationAuthorization::default(),
            }],
            model_delta: &model_delta, certified_transition: None, registry: &registry,
        },
    ).unwrap();
    drop(runtime);
    let journal = std::fs::read_dir(&dir).unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.extension().is_some_and(|ext| ext == "cfna")
            && std::fs::metadata(path).unwrap().len() > 64)
        .expect("a committed native causal journal must exist");
    let mut bytes = std::fs::read(&journal).unwrap();
    let old = [2_u8].into_iter()
        .chain(314_159_265_358_979_i64.to_le_bytes())
        .collect::<Vec<_>>();
    let mut changed = 0;
    cont964_mutate_native_cfna(&mut bytes, |_kind, record| {
        let matches = record.windows(old.len()).enumerate()
            .filter_map(|(at, window)| (window == old).then_some(at))
            .collect::<Vec<_>>();
        for position in matches {
            record[position + 1..position + 9]
                .copy_from_slice(&314_159_265_358_980_i64.to_le_bytes());
            changed += 1;
        }
    });
    assert!(changed > 0, "the serialized inverse target must be present in native CFNA");
    std::fs::write(&journal, bytes).unwrap();
    assert!(kernel_durability::DurableRevisionStore::read_published_native_tail381(&dir)
        .is_err(), "a rehashed CFNA root cannot legalize an altered causal inverse");
    assert!(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>
        ::open_rowless_authority(&dir).is_err(),
        "a rehashed native inverse cannot be installed as source authority");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont642_wal_inverse_retains_exact_older_equal_bag_handle() {
    let dir = durable_test_dir("cont642-exact-inverse-wal");
    let (context, registry, relation, _, source) =
        scan_runtime_bundle(642_100, 642_200, &[13]);
    let native = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        source, &dir, &registry,
    ).unwrap();
    let original = native.snapshot().unwrap();
    let preserved = original.physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order()[0];
    drop(original);
    let delta = scan_delta(relation, &[13], &[], &context, &registry);
    native.commit_relation_data(
        ClientTransactionId::new(642_201),
        &[RevisionRelationMutation {
            relation, delta: &delta, object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }],
        RevisionId::new(642_101),
    ).unwrap();
    let source = native.snapshot().unwrap();
    let before = source.physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order();
    assert_eq!(before.len(), 2);
    assert_eq!(before[0], preserved);
    assert_ne!(before[1], preserved);
    let ticket = native.source_head_inverse_requirements640(&source).unwrap().unwrap();
    assert_eq!(ticket.requirements.len(), 1);
    let tx = ClientTransactionId::new(642_202);
    assert!(matches!(native.commit_source_head_create_inverse642(
        tx, ticket.effect_id, ticket.target_revision, ticket.requirements.len(),
    ).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
    let live = native.snapshot().unwrap();
    assert_eq!(live.physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order(), vec![preserved]);
    drop(live);
    drop(source);
    drop(native);

    let cold = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&dir).unwrap();
    assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order(), vec![preserved]);
    assert!(matches!(cold.commit_source_head_create_inverse642(
        tx, ticket.effect_id, ticket.target_revision, ticket.requirements.len(),
    ).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
    cold.checkpoint_rowless458().unwrap();
    drop(cold);
    let recovered = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&dir).unwrap();
    assert_eq!(recovered.snapshot().unwrap().physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order(), vec![preserved]);
    drop(recovered);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont643_head_reinstate_born_handle_is_fresh_and_durable() {
    let dir = durable_test_dir("cont643-fresh-reinstate-wal");
    let (context, registry, relation, _, source) =
        scan_runtime_bundle(643_300, 643_400, &[13, 13]);
    let native = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        source, &dir, &registry,
    ).unwrap();
    let before = native.snapshot().unwrap();
    let original = before.physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order();
    assert_eq!(original.len(), 2);
    drop(before);

    let remove = scan_delta(relation, &[], &[13], &context, &registry);
    native.commit_relation_data(
        ClientTransactionId::new(643_401),
        &[RevisionRelationMutation {
            relation, delta: &remove, object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }],
        RevisionId::new(643_301),
    ).unwrap();
    let after_delete = native.snapshot().unwrap();
    let surviving = after_delete.physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order();
    assert_eq!(surviving.len(), 1);
    assert_eq!(surviving[0], original[1]);
    let retired = original[0];
    let proof = native.source_head_inverse_requirements640(&after_delete).unwrap().unwrap();
    assert_eq!(proof.requirements.len(), 1);
    let undo = ClientTransactionId::new(643_402);
    assert!(matches!(native.commit_source_head_delete_inverse643(
        undo, proof.effect_id, proof.target_revision, proof.requirements.len(),
    ).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
    let restored = native.snapshot().unwrap();
    let new_handles = restored.physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order();
    assert_eq!(new_handles.len(), 2);
    assert_eq!(new_handles[0], surviving[0]);
    assert_ne!(new_handles[1], retired);
    assert_ne!(new_handles[1], surviving[0]);
    let born = new_handles[1];
    drop(restored);
    drop(after_delete);
    drop(native);

    let cold = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&dir).unwrap();
    assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order(), vec![surviving[0], born]);
    assert!(matches!(cold.commit_source_head_delete_inverse643(
        undo, proof.effect_id, proof.target_revision, proof.requirements.len(),
    ).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
    cold.checkpoint_rowless458().unwrap();
    drop(cold);
    let replay = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&dir).unwrap();
    assert_eq!(replay.snapshot().unwrap().physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order(), vec![surviving[0], born]);
    drop(replay);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont645_same_handle_update_preserves_certified_birth_across_two_wal_edges() {
    use kernel_semantics::{CarrierCommitEffect, CarrierMutation, SourceOccurrenceHandle};
    let (_, registry, relation, _, root) = scan_runtime_bundle(38_845, 48_845, &[2, 2, 3]);
    let physical = root.physical_direct_root_arc_for_checkpoint372();
    let handles = physical.relation(relation).unwrap().occurrence()
        .occurrence_handles_in_logical_order();
    let handle = handles[1];
    let birth = RevisionId::new(38_810);
    let mut births = crate::runtime_impl::CheckpointCarrierOrigins382::new(
        Arc::clone(&physical), std::collections::BTreeMap::from([(
            relation, handles.iter().copied().map(|handle| {
                kernel_durability::SourceNativeOccurrence {
                    source_revision: birth, handle, coordinates: Arc::from([]),
                }
            }).collect(),
        )]),
    ).unwrap();
    let coordinate = kernel_model::CarrierSemanticCoordinate::new(
        sid(38_845), sid(38_846), &[42_u8][..],
    );
    let make = |value: i64, epoch: RevisionId, keys: Arc<[_]>| {
        Arc::new(kernel_model::Carrier::new_relation_occurrence(
            relation, Arc::new(vec![Value::I64(value)]), epoch, handle, keys,
        ))
    };
    let old = make(2, birth, Arc::from([]));
    let mid = make(7, RevisionId::new(38_846), Arc::from([coordinate.clone()]));
    let effect = CarrierCommitEffect::new(RevisionId::new(38_845), RevisionId::new(38_846),
        vec![CarrierMutation::Update {
            source: SourceOccurrenceHandle::new(RevisionId::new(38_845), old.owner(), handle),
            old: Arc::clone(&old), new: Arc::clone(&mid),
        }]);
    let candidate = physical.prepare_source_issued_updates646(effect.target_revision(), &[(relation, vec![(handle, vec![Value::I64(2)], vec![Value::I64(7)])])], &registry).unwrap();
    let physical = Arc::clone(candidate.successor());
    births.verify_and_advance(&effect, Arc::clone(&physical)).unwrap();
    assert_eq!(births.origin(relation, handle), Some(birth));
    assert_eq!(births.coordinates458(relation, handle), Some([coordinate.clone()].as_slice()));
    assert_eq!(births.origin(relation, handles[0]), Some(birth));
    let second_old = make(7, birth, Arc::from([coordinate.clone()]));
    let second_new = make(9, RevisionId::new(38_847), Arc::from([]));
    let effect = CarrierCommitEffect::new(RevisionId::new(38_846), RevisionId::new(38_847),
        vec![CarrierMutation::Update {
            source: SourceOccurrenceHandle::new(RevisionId::new(38_846), second_old.owner(), handle),
            old: second_old, new: second_new,
        }]);
    let candidate = physical.prepare_source_issued_updates646(effect.target_revision(), &[(relation, vec![(handle, vec![Value::I64(7)], vec![Value::I64(9)])])], &registry).unwrap();
    births.verify_and_advance(&effect, Arc::clone(candidate.successor())).unwrap();
    assert_eq!(births.origin(relation, handle), Some(birth));
    assert_eq!(births.coordinates458(relation, handle), Some([].as_slice()));
    assert_eq!(births.origin(relation, handles[2]), Some(birth));
}

#[test]
fn cont645_update_rejects_handle_substitution_and_invalid_batch_atomically() {
    use kernel_semantics::{CarrierCommitEffect, CarrierMutation, SourceOccurrenceHandle};
    let (_, registry, relation, _, root) = scan_runtime_bundle(38_855, 48_855, &[2, 2, 3]);
    let physical = root.physical_direct_root_arc_for_checkpoint372();
    let handles = physical.relation(relation).unwrap().occurrence()
        .occurrence_handles_in_logical_order();
    let birth = RevisionId::new(38_855);
    let mut births = crate::runtime_impl::CheckpointCarrierOrigins382::new(
        Arc::clone(&physical), std::collections::BTreeMap::from([(
            relation, handles.iter().copied().map(|handle| {
                kernel_durability::SourceNativeOccurrence {
                    source_revision: birth, handle, coordinates: Arc::from([]),
                }
            }).collect(),
        )]),
    ).unwrap();
    let old = Arc::new(kernel_model::Carrier::new_relation_occurrence(
        relation, Arc::new(vec![Value::I64(2)]), birth, handles[1], Arc::from([]),
    ));
    let forged_new = Arc::new(kernel_model::Carrier::new_relation_occurrence(
        relation, Arc::new(vec![Value::I64(4)]), RevisionId::new(38_856), handles[0], Arc::from([]),
    ));
    let foreign = CarrierMutation::Update {
        source: SourceOccurrenceHandle::new(birth, old.owner(), handles[1]),
        old: Arc::clone(&old), new: forged_new,
    };
    let candidate = physical.prepare_source_issued_updates646(RevisionId::new(38_856), &[(relation, vec![(handles[1], vec![Value::I64(2)], vec![Value::I64(4)])])], &registry).unwrap();
    let successor = Arc::clone(candidate.successor());
    assert!(births.verify_and_advance(&CarrierCommitEffect::new(
        birth, RevisionId::new(38_856), vec![foreign],
    ), Arc::clone(&successor)).is_err());
    let valid_new = Arc::new(kernel_model::Carrier::new_relation_occurrence(
        relation, Arc::new(vec![Value::I64(4)]), RevisionId::new(38_856), handles[1], Arc::from([]),
    ));
    let valid = CarrierMutation::Update {
        source: SourceOccurrenceHandle::new(birth, old.owner(), handles[1]),
        old: Arc::clone(&old), new: Arc::clone(&valid_new),
    };
    let bogus = CarrierMutation::Create { new: Arc::new(
        kernel_model::Carrier::new_relation_occurrence(
            relation, Arc::new(vec![Value::I64(100)]), RevisionId::new(38_856),
            handles[2], Arc::from([]),
        ),
    )};
    assert!(births.verify_and_advance(&CarrierCommitEffect::new(
        birth, RevisionId::new(38_856), vec![valid.clone(), bogus],
    ), Arc::clone(&successor)).is_err());
    assert_eq!(births.origin(relation, handles[0]), Some(birth));
    assert_eq!(births.origin(relation, handles[1]), Some(birth));
    assert_eq!(births.origin(relation, handles[2]), Some(birth));
    births.verify_and_advance(&CarrierCommitEffect::new(
        birth, RevisionId::new(38_856), vec![valid],
    ), Arc::clone(&successor)).unwrap();
    assert_eq!(births.origin(relation, handles[1]), Some(birth));
}

#[test]
fn cont645_source_issued_update_binds_birth_and_current_physical_without_fallback() {
    use kernel_semantics::{CarrierCommitEffect, CarrierMutation, SourceOccurrenceHandle};
    let (_, registry, relation, _, root) = scan_runtime_bundle(38_865, 48_865, &[11, 11, 17]);
    let physical = root.physical_direct_root_arc_for_checkpoint372();
    let handles = physical.relation(relation).unwrap().occurrence()
        .occurrence_handles_in_logical_order();
    let handle = handles[1];
    let birth = RevisionId::new(38_800);
    let origins = crate::runtime_impl::CheckpointCarrierOrigins382::new(
        Arc::clone(&physical), std::collections::BTreeMap::from([(
            relation, handles.iter().copied().map(|handle| {
                kernel_durability::SourceNativeOccurrence {
                    source_revision: birth, handle, coordinates: Arc::from([]),
                }
            }).collect(),
        )]),
    ).unwrap();
    let source = RevisionId::new(38_865);
    let target = RevisionId::new(38_866);
    let make = |value, epoch, handle| Arc::new(kernel_model::Carrier::new_relation_occurrence(
        relation, Arc::new(vec![Value::I64(value)]), epoch, handle, Arc::from([]),
    ));
    let old = make(11, birth, handle);
    let new = make(19, target, handle);
    let update = |old, new| CarrierCommitEffect::new(source, target,
        vec![CarrierMutation::Update {
            source: SourceOccurrenceHandle::new(source, kernel_model::CarrierOwner::Relation(relation), handle),
            old, new,
        }]);
    let certified = origins.prepare_source_issued_updates645(
        &physical, &update(Arc::clone(&old), Arc::clone(&new)), &registry,
    ).unwrap();
    let candidate = certified.get(&relation).unwrap();
    assert_eq!(candidate.successor().row(handle), Some(vec![Value::I64(19)]));
    assert_eq!(candidate.successor().row(handles[0]), Some(vec![Value::I64(11)]));
    assert_eq!(physical.relation(relation).unwrap().row(handle), Some(vec![Value::I64(11)]));
    assert_eq!(origins.origin(relation, handle), Some(birth));
    let replacement_root = crate::DirectRelationSetRoot::assemble([
        Arc::clone(candidate.successor()),
    ]).unwrap();
    assert!(origins.rebase_head458(Arc::clone(&replacement_root)).is_err());
    let mut rebased = origins.clone();
    rebased.verify_and_advance(&update(Arc::clone(&old), Arc::clone(&new)), replacement_root).unwrap();
    assert_eq!(rebased.origin(relation, handle), Some(birth));
    assert_eq!(rebased.origin(relation, handles[0]), Some(birth));
    assert_eq!(rebased.origin(relation, handles[2]), Some(birth));
    assert!(origins.prepare_source_issued_updates645(
        &physical, &update(make(11, source, handle), Arc::clone(&new)), &registry,
    ).is_err());
    assert!(origins.prepare_source_issued_updates645(
        &physical, &update(Arc::clone(&old), make(19, target, handles[0])), &registry,
    ).is_err());
    assert!(origins.prepare_source_issued_updates645(
        &physical, &update(make(12, birth, handle), new), &registry,
    ).is_err());
}

#[test]
fn cont646_source_born_carrier_update_issues_one_full_physical_root() {
    use kernel_semantics::{CarrierCommitEffect, CarrierMutation, SourceOccurrenceHandle};
    let (_, registry, relation, _, runtime) = scan_runtime_bundle(38_966, 48_966, &[11, 11, 17]);
    let source = runtime.physical_direct_root_arc_for_checkpoint372();
    let handles = source.relation(relation).unwrap().occurrence()
        .occurrence_handles_in_logical_order();
    let handle = handles[1];
    let physical_id = source.relation(relation).unwrap().physical_id(handle).unwrap();
    let birth = RevisionId::new(38_900);
    let origins = crate::runtime_impl::CheckpointCarrierOrigins382::new(
        Arc::clone(&source), std::collections::BTreeMap::from([(
            relation, handles.iter().copied().map(|handle| {
                kernel_durability::SourceNativeOccurrence {
                    source_revision: birth, handle, coordinates: Arc::from([]),
                }
            }).collect(),
        )]),
    ).unwrap();
    let rev = RevisionId::new(38_966);
    let target = RevisionId::new(38_967);
    let make = |value, epoch, occurrence| Arc::new(kernel_model::Carrier::new_relation_occurrence(
        relation, Arc::new(vec![Value::I64(value)]), epoch, occurrence, Arc::from([]),
    ));
    let old = make(11, birth, handle);
    let new = make(19, target, handle);
    let effect = CarrierCommitEffect::new(rev, target, vec![CarrierMutation::Update {
        source: SourceOccurrenceHandle::new(rev, old.owner(), handle),
        old: Arc::clone(&old), new: Arc::clone(&new),
    }]);
    let candidate = origins.prepare_source_issued_root_updates646(&source, &effect, &registry).unwrap();
    let successor = candidate.successor();
    let binding = runtime.revision().schema_binding();
    let layouts = source.relation_layouts190();
    let p16 = candidate.issue_p16_admission338(&source, target, &layouts, binding).unwrap().bind_semantic_target345(binding).unwrap();
    p16.admit(successor, rev, target, &layouts, binding).unwrap();
    assert!(p16.admit(&source, rev, target, &layouts, binding).is_err());
    assert_eq!(successor.revision(), target);
    assert_eq!(successor.relation(relation).unwrap().row(handle), Some(vec![Value::I64(19)]));
    assert_eq!(successor.relation(relation).unwrap().physical_id(handle), Some(physical_id));
    assert_eq!(successor.relation(relation).unwrap().occurrence().occurrence_handles_in_logical_order(), handles);
    assert_eq!(source.relation(relation).unwrap().row(handle), Some(vec![Value::I64(11)]));
    assert_eq!(origins.origin(relation, handle), Some(birth));
    assert!(origins.rebase_head458(Arc::clone(successor)).is_err());
    let mut rebased = origins.clone();
    rebased.verify_and_advance(&effect, Arc::clone(successor)).unwrap();
    assert_eq!(rebased.origin(relation, handle), Some(birth));
    assert!(origins.prepare_source_issued_root_updates646(&source,
        &CarrierCommitEffect::new(rev, target, vec![CarrierMutation::Update {
            source: SourceOccurrenceHandle::new(rev, old.owner(), handle),
            old: make(11, rev, handle), new: Arc::clone(&new),
        }]), &registry).is_err());
    assert!(origins.prepare_source_issued_root_updates646(&source,
        &CarrierCommitEffect::new(rev, target, vec![CarrierMutation::Update {
            source: SourceOccurrenceHandle::new(rev, old.owner(), handle),
            old, new: make(19, target, handles[0]),
        }]), &registry).is_err());
}

#[test]
fn cont647_one_source_issued_p09_handles_exact_delete_and_same_identity_update() {
    use crate::direct_relation_root::SourceIssuedRelationEdits647;
    let (context, registry, left, right, _) = two_relation_context();
    let begin = RevisionId::new(647_000);
    let target = RevisionId::new(647_001);
    let bindings = BTreeMap::from([
        (left, LayoutBinding { id: LayoutId(647_010), family: LayoutFamily::Columnar }),
        (right, LayoutBinding { id: LayoutId(647_011), family: LayoutFamily::Columnar }),
    ]);
    let mut model = kernel_model::FiniteModel::default();
    model.relations.insert(left, vec![vec![Value::I64(5)], vec![Value::I64(5)]]);
    model.relations.insert(right, vec![vec![Value::I64(7)], vec![Value::I64(7)]]);
    let revision = kernel_revision::Revision::build(
        begin, &context, &registry,
        kernel_model::DatabaseState { model, ..kernel_model::DatabaseState::default() },
    ).unwrap();
    let mut store = PhysicalStore::default();
    for (relation, layout, values) in [(left, bindings[&left], vec![5, 5]),
                                       (right, bindings[&right], vec![7, 7])] {
        store.install(relation, layout,
            NativeRelation::typed_columnar(vec![NativeColumn::I64(values.into())]).unwrap(),
        ).unwrap();
    }
    let runtime = RuntimeRevisionBundle::build(revision, store, bindings,
        &[], &registry).unwrap();
    let source = runtime.physical_direct_root_arc_for_checkpoint372();
    let left_handles = source.relation(left).unwrap().occurrence()
        .occurrence_handles_in_logical_order();
    let right_handles = source.relation(right).unwrap().occurrence()
        .occurrence_handles_in_logical_order();
    let left_id = source.relation(left).unwrap().physical_id(left_handles[1]);
    let delta = scan_delta(right, &[], &[7], &context, &registry);
    let removed = [right_handles[1]];
    let updated = [(left_handles[1], vec![Value::I64(5)], vec![Value::I64(9)])];
    let changes = [
        (left, SourceIssuedRelationEdits647::SameHandleUpdates { updates: &updated }),
        (right, SourceIssuedRelationEdits647::ExactDelta { delta: &delta, removed: &removed }),
    ];
    let candidate = source.prepare_source_issued_edits647(target, &changes, &registry).unwrap();
    let result = candidate.successor();
    assert_eq!(result.revision(), target);
    assert_eq!(result.relation(left).unwrap().physical_id(left_handles[1]), left_id);
    assert_eq!(result.relation(left).unwrap().row(left_handles[0]), Some(vec![Value::I64(5)]));
    assert_eq!(result.relation(left).unwrap().row(left_handles[1]), Some(vec![Value::I64(9)]));
    assert_eq!(result.relation(right).unwrap().row(right_handles[0]), Some(vec![Value::I64(7)]));
    assert_eq!(result.relation(right).unwrap().row(right_handles[1]), None);
    assert_eq!(source.relation(left).unwrap().row(left_handles[1]), Some(vec![Value::I64(5)]));
    let expected_witnesses = result.relation_roots().iter()
        .map(|(&relation, leaf)| (relation, leaf.occurrence().clone())).collect();
    let recovered = crate::DirectRelationSetRoot::recover_checkpoint158(
        result.checkpoint158(), &expected_witnesses, &context, &registry,
    ).unwrap();
    assert_eq!(recovered.revision(), target);
    assert_eq!(recovered.relation(left).unwrap().physical_id(left_handles[1]), left_id);
    assert_eq!(recovered.relation(left).unwrap().row(left_handles[1]), Some(vec![Value::I64(9)]));
    assert_eq!(recovered.relation(right).unwrap().row(right_handles[0]), Some(vec![Value::I64(7)]));
    let one = source.prepare_source_issued_edits647(target, &[changes[0]], &registry).unwrap();
    let sparse = one.successor();
    assert_eq!(sparse.revision(), target);
    assert_eq!(sparse.relation(right).unwrap().revision(), begin);
    let expected_sparse = sparse.relation_roots().iter()
        .map(|(&relation, leaf)| (relation, leaf.occurrence().clone())).collect();
    let replayed_sparse = crate::DirectRelationSetRoot::recover_checkpoint158(
        sparse.checkpoint158(), &expected_sparse, &context, &registry,
    ).unwrap();
    assert_eq!(replayed_sparse.revision(), target);
    assert_eq!(replayed_sparse.relation(right).unwrap().revision(), begin);
    assert_eq!(replayed_sparse.relation(right).unwrap().row(right_handles[1]), Some(vec![Value::I64(7)]));
    let forged_old = source.relation_roots().iter()
        .map(|(&relation, leaf)| (relation, leaf.occurrence().clone())).collect();
    assert!(crate::DirectRelationSetRoot::recover_checkpoint158(
        sparse.checkpoint158(), &forged_old, &context, &registry,
    ).is_err());
    let mut reordered = changes.to_vec();
    reordered.reverse();
    let reverse = source.prepare_source_issued_edits647(target, &reordered, &registry).unwrap();
    assert_eq!(result.relation(left).unwrap().row(left_handles[1]),
               reverse.successor().relation(left).unwrap().row(left_handles[1]));
    assert_eq!(result.relation(right).unwrap().occurrence().occurrence_handles_in_logical_order(),
               reverse.successor().relation(right).unwrap().occurrence().occurrence_handles_in_logical_order());
    assert!(source.prepare_source_issued_edits647(target,
        &[changes[0], changes[0]], &registry).is_err());
    assert!(source.prepare_source_issued_edits647(target,
        &[(right, SourceIssuedRelationEdits647::ExactDelta { delta: &delta, removed: &[right_handles[0], right_handles[1]] })],
        &registry).is_err());
    assert!(source.prepare_source_issued_edits647(begin, &changes, &registry).is_err());
}

#[test]
fn cont652_one_bag_mixed_exact_update_retire_birth_single_p09_successor() {
    use crate::direct_relation_root::SourceIssuedRelationEdits647;
    let (context, registry, left, right, _) = two_relation_context();
    let begin = RevisionId::new(652_000);
    let target = RevisionId::new(652_001);
    let bindings = BTreeMap::from([
        (left, LayoutBinding { id: LayoutId(652_010), family: LayoutFamily::Columnar }),
        (right, LayoutBinding { id: LayoutId(652_011), family: LayoutFamily::Columnar }),
    ]);
    let mut model = kernel_model::FiniteModel::default();
    model.relations.insert(left, vec![vec![Value::I64(5)], vec![Value::I64(5)], vec![Value::I64(7)]]);
    model.relations.insert(right, vec![vec![Value::I64(9)]]);
    let revision = kernel_revision::Revision::build(begin, &context, &registry,
        kernel_model::DatabaseState { model, ..kernel_model::DatabaseState::default() },
    ).unwrap();
    let mut store = PhysicalStore::default();
    store.install(left, bindings[&left],
        NativeRelation::typed_columnar(vec![NativeColumn::I64(vec![5, 5, 7].into())]).unwrap(),
    ).unwrap();
    store.install(right, bindings[&right],
        NativeRelation::typed_columnar(vec![NativeColumn::I64(vec![9].into())]).unwrap(),
    ).unwrap();
    let runtime = RuntimeRevisionBundle::build(revision, store, bindings,
        &[], &registry).unwrap();
    let source = runtime.physical_direct_root_arc_for_checkpoint372();
    let handles = source.relation(left).unwrap().occurrence().occurrence_handles_in_logical_order();
    let old_physical = source.relation(left).unwrap().physical_id(handles[1]);
    let removed = [(handles[2], vec![Value::I64(7)])];
    let updated = [(handles[1], vec![Value::I64(5)], vec![Value::I64(8)])];
    let created = [vec![Value::I64(11)]];
    let edits = [(left, SourceIssuedRelationEdits647::MixedExact {
        removed: &removed, updated: &updated, created: &created,
    })];
    let prepared = source.prepare_source_issued_edits647(target, &edits, &registry).unwrap();
    let result = prepared.successor();
    let leaf = result.relation(left).unwrap();
    let after_handles = leaf.occurrence().occurrence_handles_in_logical_order();
    assert_eq!(after_handles.len(), 3);
    assert_eq!(after_handles[0], handles[0]);
    assert_eq!(after_handles[1], handles[1]);
    assert_ne!(after_handles[2], handles[2]);
    assert_eq!(leaf.row(handles[0]), Some(vec![Value::I64(5)]));
    assert_eq!(leaf.row(handles[1]), Some(vec![Value::I64(8)]));
    assert_eq!(leaf.row(handles[2]), None);
    assert_eq!(leaf.row(after_handles[2]), Some(vec![Value::I64(11)]));
    assert_eq!(leaf.physical_id(handles[1]), old_physical);
    assert_eq!(source.relation(left).unwrap().row(handles[1]), Some(vec![Value::I64(5)]));
    let resolved = prepared.source_issued_storage_mixed653(&registry, None).unwrap();
    let signed = resolved.get(&left).unwrap();
    assert_eq!(signed.removed_handles(), &[handles[2], handles[1]]);
    assert_eq!(signed.inserted_handles(), &[handles[1], after_handles[2]]);
    assert_eq!(signed.delta().removed.len(), 2);
    assert_eq!(signed.delta().inserted.len(), 2);
    let effect = prepared.source_carrier_effect652().unwrap();
    assert_eq!(effect.mutations().len(), 3);
    let expected = result.relation_roots().iter().map(|(&id, leaf)|
        (id, leaf.occurrence().clone())).collect();
    let recovered = crate::DirectRelationSetRoot::recover_checkpoint158(
        result.checkpoint158(), &expected, &context, &registry,
    ).unwrap();
    assert_eq!(recovered.relation(left).unwrap().physical_id(handles[1]), old_physical);
    assert_eq!(recovered.relation(left).unwrap().row(after_handles[2]), Some(vec![Value::I64(11)]));
    let right_handle = source.relation(right).unwrap().occurrence()
        .occurrence_handles_in_logical_order()[0];
    let right_updated = [(right_handle, vec![Value::I64(9)], vec![Value::I64(12)])];
    let across_relations = source.prepare_source_issued_edits647(target, &[
        edits[0],
        (right, SourceIssuedRelationEdits647::SameHandleUpdates { updates: &right_updated }),
    ], &registry).unwrap();
    assert_eq!(across_relations.successor().relation(left).unwrap().row(handles[1]),
        Some(vec![Value::I64(8)]));
    assert_eq!(across_relations.successor().relation(right).unwrap().row(right_handle),
        Some(vec![Value::I64(12)]));
    assert_eq!(across_relations.source_carrier_effect652().unwrap().mutations().len(), 4);
    assert!(source.prepare_source_issued_edits647(target, &[(left,
        SourceIssuedRelationEdits647::MixedExact {
            removed: &[(handles[1], vec![Value::I64(5)])],
            updated: &updated, created: &created,
        })], &registry).is_err());
    assert!(source.prepare_source_issued_edits647(target, &[(left,
        SourceIssuedRelationEdits647::MixedExact {
            removed: &removed,
            updated: &[(handles[1], vec![Value::I64(33)], vec![Value::I64(8)])],
            created: &created,
        })], &registry).is_err());
}

#[test]
fn cont886_large_physical_suffix_batch_survives_checkpoint_cold_open_with_original_handles() {
    let dir = durable_test_dir("cont886-suffix-rowless-cold-open");
    let original = (0..8192_i64).collect::<Vec<_>>();
    let (context, registry, relation, binding, root) =
        scan_runtime_bundle(88_601, 98_601, &original);
    let runtime = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
        root, &dir, &registry,
    ).unwrap();
    let initial_snapshot = runtime.snapshot().unwrap();
    let original_handles = initial_snapshot.physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order();
    assert_eq!(original_handles.len(), 8192);
    let removed = (7168..8192_i64).rev().collect::<Vec<_>>();
    let delta = scan_delta(relation, &[], &removed, &context, &registry);
    runtime.commit_relation_data(
        ClientTransactionId::new(88_602),
        &[RevisionRelationMutation {
            relation,
            delta: &delta,
            object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }],
        RevisionId::new(88_602),
    ).unwrap();
    let current = runtime.snapshot().unwrap();
    let current_handles = current.physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order();
    assert_eq!(current_handles, original_handles[..7168]);
    let current_rows = current.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
    assert_eq!(current_rows.len(), 7168);
    assert_eq!(initial_snapshot.physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order(), original_handles);
    drop(current);
    drop(initial_snapshot);
    runtime.checkpoint_rowless458().unwrap();
    drop(runtime);
    let reopened = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&dir).unwrap();
    let recovered = reopened.snapshot().unwrap();
    assert_eq!(recovered.revision_id(), RevisionId::new(88_602));
    assert_eq!(recovered.physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order(), current_handles);
    assert_eq!(recovered.physical_direct_root().relation(relation).unwrap().ordered().unwrap(), current_rows);
    drop(recovered);
    reopened.checkpoint_rowless458().unwrap();
    drop(reopened);
    let rotated = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&dir).unwrap();
    assert_eq!(rotated.snapshot().unwrap().physical_direct_root().relation(relation).unwrap()
        .occurrence().occurrence_handles_in_logical_order(), current_handles);
    drop(rotated);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
#[ignore = "isolated native cold-open benchmark; set CFMD_CONT1029_BENCH_PATH"]
fn cont1029_single_file_cold_open_benchmark() {
    let path = std::path::PathBuf::from(std::env::var_os("CFMD_CONT1029_BENCH_PATH").expect("benchmark path"));
    let encrypted = std::env::var_os("CFMD_CONT1029_BENCH_AES").is_some();
    let key = if encrypted {
        kernel_durability::StorageEncryption::aes256_gcm_siv(
            kernel_durability::StorageEncryptionKey::try_new([0x29; 32]).unwrap(),
        )
    } else { kernel_durability::StorageEncryption::None };
    let n: usize = std::env::var("CFMD_CONT1029_BENCH_ROWS").ok()
        .map(|value| value.parse().expect("benchmark row count")).unwrap_or(8_192);
    if std::env::var_os("CFMD_CONT1029_BENCH_CREATE").is_some() {
        let values = (0..n).map(|i| (i % 1021) as i64).collect::<Vec<_>>();
        let (_, registry, _, _, root) = scan_runtime_bundle(102_929, 202_929, &values);
        let runtime = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_single_file_rowless_authority_with_notifier611(
            root, &path, &registry, &key, Arc::new(crate::InProcessRevisionPublicationNotifier::default()),
        ).unwrap();
        drop(runtime);
    }
    let start = std::time::Instant::now();
    let runtime = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority558(&path, &key).unwrap();
    let elapsed = start.elapsed().as_secs_f64();
    let snapshot = runtime.snapshot().unwrap();
    assert_eq!(snapshot.revision_id(), RevisionId::new(102_929));
    let relation = snapshot.physical_direct_root().relation(sid(100)).unwrap();
    assert_eq!(relation.occurrence().iter_occurrence_handles_in_logical_order().count(), n);
    drop(snapshot);
    drop(runtime);
    println!("CONT1029_COLD_OPEN rows={n} aes={encrypted} seconds={elapsed:.9} file_bytes={}", std::fs::metadata(path).unwrap().len());
}

fn cont1030_large_native_checkpoint_roundtrip(single_file: bool, encrypted: bool) {
    let dir = durable_test_dir(if encrypted { "cont1030-aes" } else if single_file { "cont1030-plain" } else { "cont1030-dir" });
    let path = if single_file { std::fs::create_dir_all(&dir).unwrap(); dir.join("db.cfmd") } else { dir.clone() };
    let key = if encrypted {
        kernel_durability::StorageEncryption::aes256_gcm_siv(
            kernel_durability::StorageEncryptionKey::try_new([0x30; 32]).unwrap(),
        )
    } else { kernel_durability::StorageEncryption::None };
    let n = 100_000usize;
    let values = (0..n).map(|i| (i % 1021) as i64).collect::<Vec<_>>();
    let initial = 103_000;
    let (context, registry, relation, _, root) = scan_runtime_bundle(initial, 203_000, &values);
    type Runtime = DurableRuntime<kernel_revision::RowlessRevisionCandidate>;
    let start = std::time::Instant::now();
    let runtime = if single_file {
        Runtime::create_single_file_rowless_authority_with_notifier611(root, &path, &registry, &key,
            Arc::new(crate::InProcessRevisionPublicationNotifier::default())).unwrap()
    } else { Runtime::create_rowless_authority(root, &path, &registry).unwrap() };
    println!("CONT1030 genesis single={single_file} aes={encrypted} seconds={:.3}", start.elapsed().as_secs_f64());
    let snapshot = runtime.snapshot().unwrap();
    let expected = snapshot.physical_direct_root().relation(relation).unwrap().occurrence().occurrence_handles_in_logical_order();
    assert_eq!(expected.len(), n);
    drop(snapshot);
    drop(runtime);
    let open = || if single_file { Runtime::open_single_file_rowless_authority558(&path, &key).unwrap() }
        else { Runtime::open_rowless_authority(&path).unwrap() };
    let start = std::time::Instant::now();
    let runtime = open();
    println!("CONT1030 cold open seconds={:.3}", start.elapsed().as_secs_f64());
    let snapshot = runtime.snapshot().unwrap();
    assert_eq!(snapshot.revision_id(), RevisionId::new(initial));
    assert_eq!(snapshot.physical_direct_root().relation(relation).unwrap().occurrence().occurrence_handles_in_logical_order(), expected);
    drop(snapshot);
    let delta = scan_delta(relation, &[13], &[], &context, &registry);
    runtime.commit_relation_data(ClientTransactionId::new(103_001), &[RevisionRelationMutation {
        relation, delta: &delta, object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }], RevisionId::new(initial + 1)).unwrap();
    let snapshot = runtime.snapshot().unwrap();
    let with_insert = snapshot.physical_direct_root().relation(relation).unwrap().occurrence().occurrence_handles_in_logical_order();
    assert_eq!(with_insert.len(), n + 1);
    assert_eq!(&with_insert[..n], expected.as_slice());
    let ticket = runtime.source_head_inverse_requirements640(&snapshot).unwrap().unwrap();
    assert_eq!(ticket.requirements.len(), 1);
    drop(snapshot);
    runtime.checkpoint_rowless458().unwrap();
    println!("CONT1030 first checkpoint complete");
    drop(runtime);
    let runtime = open();
    let snapshot = runtime.snapshot().unwrap();
    assert_eq!(snapshot.revision_id(), RevisionId::new(initial + 1));
    assert_eq!(snapshot.physical_direct_root().relation(relation).unwrap().occurrence().occurrence_handles_in_logical_order(), with_insert);
    drop(snapshot);
    let tx = ClientTransactionId::new(103_002);
    assert!(matches!(runtime.commit_source_head_create_inverse642(tx, ticket.effect_id, ticket.target_revision,
        ticket.requirements.len()).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
    let snapshot = runtime.snapshot().unwrap();
    assert_eq!(snapshot.physical_direct_root().relation(relation).unwrap().occurrence().occurrence_handles_in_logical_order(), expected);
    drop(snapshot);
    runtime.checkpoint_rowless458().unwrap();
    drop(runtime);
    let runtime = open();
    let snapshot = runtime.snapshot().unwrap();
    let leaf = snapshot.physical_direct_root().relation(relation).unwrap();
    assert_eq!(leaf.occurrence().occurrence_handles_in_logical_order(), expected);
    assert_eq!(leaf.ordered().unwrap().into_iter().map(|(_, row)| row).collect::<Vec<_>>(), values.iter().map(|&v| vec![Value::I64(v)]).collect::<Vec<_>>());
    drop(snapshot);
    assert!(matches!(runtime.commit_source_head_create_inverse642(tx, ticket.effect_id, ticket.target_revision,
        ticket.requirements.len()).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
    drop(runtime);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont1030_large_native_checkpoint_directory() { cont1030_large_native_checkpoint_roundtrip(false, false); }
#[test]
fn cont1030_large_native_checkpoint_single_plain() { cont1030_large_native_checkpoint_roundtrip(true, false); }
#[test]
fn cont1030_large_native_checkpoint_single_aes() { cont1030_large_native_checkpoint_roundtrip(true, true); }

#[cfg(all(unix, feature = "allocation-probe"))]
fn cont1036_heap_delta(phase: &str, before: cfmd_allocator::AllocationSnapshot, after: cfmd_allocator::AllocationSnapshot) {
    println!("CONT1036_HEAP phase={phase} alloc={} grow={} shrink={} free={} bytes={} live_before={} live_after={} peak={} failures={}",
        after.allocations-before.allocations, after.grows-before.grows, after.shrinks-before.shrinks,
        after.frees-before.frees, after.requested_bytes-before.requested_bytes, before.live_bytes, after.live_bytes,
        after.peak_live_bytes, after.failures-before.failures);
}

#[cfg(unix)]
#[test]
fn cont1031_native_directory_page_publication_reuses_unchanged_physical_packs() {
    use std::os::unix::fs::MetadataExt;
    let dir = durable_test_dir("cont1031-page-native");
    let n=16_384usize;
    #[cfg(feature = "allocation-probe")]
    let create_before = cfmd_allocator::HeapProbe::snapshot();
    let values=(0..n).map(|i| (i%1021) as i64).collect::<Vec<_>>();
    let initial=103_200;
    let (context,registry,relation,_,root)=scan_runtime_bundle(initial,203_200,&values);
    type Runtime=DurableRuntime<kernel_revision::RowlessRevisionCandidate>;
    let runtime=Runtime::create_rowless_authority(root,&dir,&registry).unwrap();
    #[cfg(feature = "allocation-probe")]
    cont1036_heap_delta("create", create_before, cfmd_allocator::HeapProbe::snapshot());
    let read_pages=|generation: u64| {
        let prefix=format!("metadata-{generation:020}-page-");
        let mut files=std::fs::read_dir(&dir).unwrap().filter_map(|entry| {
            let entry=entry.unwrap(); let name=entry.file_name();
            name.to_str().filter(|name|name.starts_with(&prefix) && name.ends_with(".cfmp"))?;
            let meta=entry.metadata().unwrap(); Some((entry.path(),meta.dev(),meta.ino(),meta.len()))
        }).collect::<Vec<_>>(); files.sort_by(|a,b|a.0.cmp(&b.0)); files
    };
    let a=read_pages(1); assert!(a.len()>5);
    let old_snapshot=runtime.snapshot().unwrap();
    let before=old_snapshot.physical_direct_root().relation(relation).unwrap().occurrence().occurrence_handles_in_logical_order();
    let prior_frames = old_snapshot.physical_direct_root().durable_physical_images324().unwrap();
    assert_eq!(prior_frames[0].bytes.native_frames().unwrap().1.len(),512);
    let delta=scan_delta(relation,&[13],&[],&context,&registry);
    #[cfg(feature = "allocation-probe")]
    let commit_before = cfmd_allocator::HeapProbe::snapshot();
    runtime.commit_relation_data(ClientTransactionId::new(103_201),&[RevisionRelationMutation {
        relation,delta:&delta,object_field_writes:&[],authorization:kernel_durability::DurableRelationAuthorization::default(),
    }],RevisionId::new(initial+1)).unwrap();
    #[cfg(feature = "allocation-probe")]
    cont1036_heap_delta("commit1", commit_before, cfmd_allocator::HeapProbe::snapshot());
    #[cfg(feature = "allocation-probe")]
    let checkpoint_before = cfmd_allocator::HeapProbe::snapshot();
    let started=std::time::Instant::now();runtime.checkpoint_rowless458().unwrap();
    #[cfg(feature = "allocation-probe")]
    cont1036_heap_delta("checkpoint1", checkpoint_before, cfmd_allocator::HeapProbe::snapshot());
    let b=read_pages(2);
    let old_inodes=a.iter().map(|p|(p.1,p.2)).collect::<std::collections::BTreeSet<_>>();
    let reused=b.iter().filter(|p|old_inodes.contains(&(p.1,p.2))).collect::<Vec<_>>();
    let reused_bytes: u64=reused.iter().map(|p|p.3).sum();
    let total_bytes: u64=b.iter().map(|p|p.3).sum();
    let new_bytes=total_bytes-reused_bytes;
    println!("CONT1031_NATIVE_PAGES predecessor={} successor={} reused={} logical_bytes={} reused_bytes={} new_bytes={} root_bytes={} checkpoint_s={:.6}",a.len(),b.len(),reused.len(),total_bytes,reused_bytes,new_bytes,std::fs::metadata(dir.join(format!("metadata-{:020}.cfdm",2))).unwrap().len(),started.elapsed().as_secs_f64());
    assert!(reused.len()>=6 && reused_bytes>500_000);
    let snapshot=runtime.snapshot().unwrap();
    let after=snapshot.physical_direct_root().relation(relation).unwrap().occurrence().occurrence_handles_in_logical_order();
    let successor_frames=snapshot.physical_direct_root().durable_physical_images324().unwrap();
    let (_,a_frames)=prior_frames[0].bytes.native_frames().unwrap();
    let (_,b_frames)=successor_frames[0].bytes.native_frames().unwrap();
    let shared=a_frames.iter().zip(b_frames.iter()).filter(|(a,b)|std::sync::Arc::ptr_eq(a.as_ref().unwrap(),b.as_ref().unwrap())).count();
    assert!(shared>=510);
    println!("CONT1032_PLAN_NATIVE before={} after={} shared={} changed_frames={}",a_frames.len(),b_frames.len(),shared,b_frames.len()-shared);
    assert_eq!(&after[..n],before.as_slice());
    assert_eq!(after.len(),n+1);
    assert_eq!(old_snapshot.physical_direct_root().relation(relation).unwrap().occurrence().occurrence_handles_in_logical_order(),before);
    drop(snapshot);drop(old_snapshot);
    // Append another historical frame; previous frame pages must retain their
    // exact inode despite the transition from a single CPH1 to a chain.
    #[cfg(feature = "allocation-probe")]
    let commit_before = cfmd_allocator::HeapProbe::snapshot();
    runtime.commit_relation_data(ClientTransactionId::new(103_202),&[RevisionRelationMutation {
        relation,delta:&delta,object_field_writes:&[],authorization:kernel_durability::DurableRelationAuthorization::default(),
    }],RevisionId::new(initial+2)).unwrap();
    #[cfg(feature = "allocation-probe")]
    cont1036_heap_delta("commit2", commit_before, cfmd_allocator::HeapProbe::snapshot());
    #[cfg(feature = "allocation-probe")]
    let checkpoint_before = cfmd_allocator::HeapProbe::snapshot();
    let started=std::time::Instant::now();runtime.checkpoint_rowless458().unwrap();
    #[cfg(feature = "allocation-probe")]
    cont1036_heap_delta("checkpoint2", checkpoint_before, cfmd_allocator::HeapProbe::snapshot());
    let c=read_pages(3);
    let previous_inodes=b.iter().map(|p|(p.1,p.2)).collect::<std::collections::BTreeSet<_>>();
    let c_reused: u64=c.iter().filter(|p|previous_inodes.contains(&(p.1,p.2))).map(|p|p.3).sum();
    let historical_reused: u64=c.iter().filter(|p|previous_inodes.contains(&(p.1,p.2)) && !old_inodes.contains(&(p.1,p.2))).map(|p|p.3).sum();
    let c_total: u64=c.iter().map(|p|p.3).sum();
    println!("CONT1031_NATIVE_HISTORY predecessor={} successor={} logical_bytes={} reused_bytes={} reused_after_first={} new_bytes={} root_bytes={} checkpoint_s={:.6}",b.len(),c.len(),c_total,c_reused,historical_reused,c_total-c_reused,std::fs::metadata(dir.join(format!("metadata-{:020}.cfdm",3))).unwrap().len(),started.elapsed().as_secs_f64());
    assert!(historical_reused>500_000);
    let final_snapshot=runtime.snapshot().unwrap();
    let final_handles=final_snapshot.physical_direct_root().relation(relation).unwrap().occurrence().occurrence_handles_in_logical_order();
    assert_eq!(&final_handles[..n+1],after.as_slice());
    assert_eq!(final_handles.len(),n+2);
    drop(final_snapshot);
    runtime.compact_obsolete_generations_rowless456().unwrap();
    assert!(c.iter().all(|p|p.0.is_file()));
    drop(runtime);
    #[cfg(feature = "allocation-probe")]
    let cold_before = cfmd_allocator::HeapProbe::snapshot();
    let cold=Runtime::open_rowless_authority(&dir).unwrap();
    #[cfg(feature = "allocation-probe")]
    cont1036_heap_delta("cold", cold_before, cfmd_allocator::HeapProbe::snapshot());
    let snapshot=cold.snapshot().unwrap();
    assert_eq!(snapshot.revision_id(),RevisionId::new(initial+2));
    assert_eq!(snapshot.physical_direct_root().relation(relation).unwrap().occurrence().occurrence_handles_in_logical_order(),final_handles);
    drop(snapshot);drop(cold);std::fs::remove_dir_all(dir).unwrap();
    #[cfg(feature = "allocation-probe")]
    println!("CONT1036_DOMAINS {:?}", cfmd_allocator::KernelAllocationCensus::snapshot());
}

#[cfg(unix)]
#[test]
fn cont1039_nested_value_native_checkpoint_roundtrip() {
    let dir = durable_test_dir("cont1039-nested-value");
    let n = 8_192usize;
    let initial = 103_900;
    let relation = sid(103_901);
    let text_equivalence = sid(103_902);
    let seq_equivalence = sid(103_903);
    #[cfg(feature = "allocation-probe")]
    let create_before = cfmd_allocator::HeapProbe::snapshot();
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(initial));
    environment.pin_module(text_equivalence, digest);
    let mut schema = Schema::new(SchemaRevisionId::new(initial));
    schema.define_structural_equivalence(seq_equivalence,
        kernel_schema::StructuralEquivalenceDef::Seq { element: text_equivalence }).unwrap();
    let ty = TypeExpr::Seq(Box::new(TypeExpr::Scalar(ScalarType::Text)));
    schema.define_relation(RelationDef { id: relation, columns: vec![ty.clone()],
        semantics: RelationSemantics::Bag { column_equivalences: vec![seq_equivalence] } }).unwrap();
    let context = SemanticContext { schema, environment };
    let make = |i: usize| vec![Value::Seq([
        Value::Text(format!("payload-{:04}-a-long-key-for-native-durable-sequences", i % 1021).into()),
        Value::Text(if i % 2 == 0 { "MixedCase" } else { "mixedcase" }.into()),
    ].into())];
    let rows = (0..n).map(make).collect::<Vec<_>>();
    let mut model = kernel_model::FiniteModel::default();
    model.relations.insert(relation, rows.clone());
    let revision = kernel_revision::Revision::build(RevisionId::new(initial), &context, &registry,
        kernel_model::DatabaseState { model, ..kernel_model::DatabaseState::default() }).unwrap();
    let binding = LayoutBinding { id: LayoutId(203_900), family: LayoutFamily::Columnar };
    let mut store = PhysicalStore::default();
    store.install(relation, binding, NativeRelation::typed_from_rows(&rows, &[ty]).unwrap()).unwrap();
    let query = RelExpr::Scan(relation);
    let root = RuntimeRevisionBundle::build(revision, store, BTreeMap::from([(relation,binding)]),
        &[RuntimeMaterializationSpec { id: test_materialization_id(), query: query.clone() }], &registry).unwrap();
    type Runtime = DurableRuntime<kernel_revision::RowlessRevisionCandidate>;
    let runtime = Runtime::create_rowless_authority(root, &dir, &registry).unwrap();
    #[cfg(feature = "allocation-probe")]
    cont1036_heap_delta("create", create_before, cfmd_allocator::HeapProbe::snapshot());
    let old = runtime.snapshot().unwrap();
    let old_handles = old.physical_direct_root().relation(relation).unwrap().occurrence().occurrence_handles_in_logical_order();
    assert_eq!(old_handles.len(),n);
    let delta = RelationDelta { inserted: vec![make(n+1)], removed: vec![], result_type: query.typecheck(&context,&registry).unwrap() };
    for (i, phase, checkpoint) in [(1,"commit1","checkpoint1"),(2,"commit2","checkpoint2")] {
        #[cfg(feature = "allocation-probe")]
        let before = cfmd_allocator::HeapProbe::snapshot();
        runtime.commit_relation_data(ClientTransactionId::new(u128::from(initial+i)), &[RevisionRelationMutation {
            relation, delta: &delta, object_field_writes: &[], authorization: kernel_durability::DurableRelationAuthorization::default(),
        }], RevisionId::new(initial+i)).unwrap();
        #[cfg(feature = "allocation-probe")]
        cont1036_heap_delta(phase,before,cfmd_allocator::HeapProbe::snapshot());
        #[cfg(feature = "allocation-probe")]
        let before = cfmd_allocator::HeapProbe::snapshot();
        let started = std::time::Instant::now();runtime.checkpoint_rowless458().unwrap();
        #[cfg(feature = "allocation-probe")]
        cont1036_heap_delta(checkpoint,before,cfmd_allocator::HeapProbe::snapshot());
        println!("CONT1039_NESTED checkpoint_s={:.6}",started.elapsed().as_secs_f64());
    }
    let final_snapshot = runtime.snapshot().unwrap();
    let final_handles = final_snapshot.physical_direct_root().relation(relation).unwrap().occurrence().occurrence_handles_in_logical_order();
    assert_eq!(final_handles.len(),n+2);assert_eq!(&final_handles[..n],old_handles.as_slice());
    assert_eq!(old.physical_direct_root().relation(relation).unwrap().row(old_handles[n-1]),Some(rows[n-1].clone()));
    drop(final_snapshot);drop(old);runtime.compact_obsolete_generations_rowless456().unwrap();drop(runtime);
    #[cfg(feature = "allocation-probe")]
    let before = cfmd_allocator::HeapProbe::snapshot();
    let cold = Runtime::open_rowless_authority(&dir).unwrap();
    #[cfg(feature = "allocation-probe")]
    cont1036_heap_delta("cold",before,cfmd_allocator::HeapProbe::snapshot());
    let snapshot = cold.snapshot().unwrap();assert_eq!(snapshot.revision_id(),RevisionId::new(initial+2));
    let leaf = snapshot.physical_direct_root().relation(relation).unwrap();
    assert_eq!(leaf.occurrence().occurrence_handles_in_logical_order(),final_handles);
    for (handle,row) in final_handles.iter().zip(rows.iter().chain(delta.inserted.iter()).chain(delta.inserted.iter())) {
        assert_eq!(leaf.row(*handle).as_ref(),Some(row));
    }
    drop(snapshot);drop(cold);std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont1058_rank_visitor_is_exact_ordered_and_fail_closed() {
    use kernel_validation::{RelationRuleSource, RuleEvaluationError};
    let (_, _, relation, _, bundle) = scan_runtime_bundle(1058_100, 1058_200, &[4, 4, 9, 5, 9]);
    let snapshot = RuntimeRevisionCell::new(bundle).snapshot().unwrap();
    let reader = snapshot.pinned_relation_reader().unwrap();
    let mut all = Vec::new();
    reader.visit_rule_rows(relation, &mut |row| { all.push(row.to_vec()); Ok(()) }).unwrap();
    let mut result = Vec::new();
    reader.visit_rule_ranks1058(relation, &mut [0,2,4].into_iter(), &mut |rank, row| {
        result.push((rank, row.to_vec())); Ok(())
    }).unwrap();
    assert_eq!(result, vec![(0,all[0].clone()),(2,all[2].clone()),(4,all[4].clone())]);
    for ranks in [vec![1,1],vec![3,2],vec![all.len()]] {
        assert!(reader.visit_rule_ranks1058(relation, &mut ranks.into_iter(), &mut |_,_| Ok(())).is_err());
    }
    assert_eq!(reader.visit_rule_ranks1058(relation, &mut [1].into_iter(), &mut |_,_| Err(RuleEvaluationError::MissingValue)),Err(RuleEvaluationError::MissingValue));
}

#[test]
fn cont1058_rank_visitor_follows_target_bag_ranks_not_reused_physical_slots() {
    use kernel_validation::RelationRuleSource;
    use crate::{DirectRelationRoot, DirectRelationSetRoot, DirectRelationSetCell, PinnedDirectRelationRead};
    let (context, registry, relation) = planning_context();
    let kind = RelExpr::Scan(relation).typecheck(&context, &registry).unwrap();
    let rows = [4,4,9,5,9].map(|v| vec![Value::I64(v)]);
    let source_rev = RevisionId::new(1058_300);
    let leaf = DirectRelationRoot::install(source_rev, relation, &rows, kind.clone(), &context, &registry).unwrap();
    let source = DirectRelationSetRoot::assemble([leaf]).unwrap();
    let cell = DirectRelationSetCell::new(source.clone());
    let target_rev = RevisionId::new(1058_301);
    let delta = RelationDelta { removed: vec![vec![Value::I64(4)],vec![Value::I64(9)]], inserted: vec![vec![Value::I64(13)],vec![Value::I64(4)]], result_type: kind };
    let candidate = source.prepare(target_rev, &[(relation,delta)], &registry).unwrap();
    let target = cell.publish(candidate).unwrap();
    for (root, rev, expected) in [(&source, source_rev, [4,4,9,5,9]),(&target, target_rev, [4,5,9,13,4])] {
        let reader = PinnedDirectRelationRead::bind(root, rev).unwrap();
        let mut seen = Vec::new();
        reader.visit_rule_ranks1058(relation,&mut [0,1,2,3,4].into_iter(),&mut |_,row| { seen.push(row.to_vec()); Ok(()) }).unwrap();
        assert_eq!(seen, expected.map(|v| vec![Value::I64(v)]));
    }
    assert!(PinnedDirectRelationRead::bind(&target,source_rev).is_err());
}

#[test]
fn cont1084_lineage_overlay_exact_lifecycle_and_atomicity() {
    use kernel_semantics::{CarrierCommitEffect, CarrierMutation, SourceOccurrenceHandle};
    use crate::direct_relation_root::SourceIssuedRelationEdits647;
    let (_, registry, relation, _, root) = scan_runtime_bundle(48_084, 58_084, &[2, 2, 3]);
    let mut physical = root.physical_direct_root_arc_for_checkpoint372();
    let handles = physical.relation(relation).unwrap().occurrence().occurrence_handles_in_logical_order();
    let base = RevisionId::new(48_084);
    let key = kernel_model::CarrierSemanticCoordinate::new(sid(48_084), sid(48_085), &[9_u8][..]);
    let empty: Arc<[_]> = Arc::from([]);
    let keyed: Arc<[_]> = Arc::from([key]);
    let mut origins = crate::runtime_impl::CheckpointCarrierOrigins382::new(Arc::clone(&physical),
        BTreeMap::from([(relation, handles.iter().map(|&handle| kernel_durability::SourceNativeOccurrence {
            source_revision: base, handle, coordinates: Arc::clone(&keyed),
        }).collect())])).unwrap();
    let mut model = BTreeMap::from_iter(handles.iter().map(|&h| (h, (base, Arc::clone(&keyed)))));
    let initial = origins.clone();
    let mut known = handles.clone();
    for i in 0..384_usize {
        let source = RevisionId::new(48_084 + i as u64);
        let target = RevisionId::new(48_085 + i as u64);
        let next_keys = if i % 2 == 0 { Arc::clone(&keyed) } else { Arc::clone(&empty) };
        let mut removed = Vec::new();
        let mut updated = Vec::new();
        let mut created = Vec::new();
        if i % 3 == 0 || model.is_empty() {
            created.push(vec![Value::I64(i as i64)]);
        } else {
            let h = *model.keys().nth((i * 17) % model.len()).unwrap();
            let row = physical.relation(relation).unwrap().row(h).unwrap().to_vec();
            if i % 3 == 1 { removed.push((h,row)); }
            else { updated.push((h,row,vec![Value::I64(i as i64)])); }
        }
        let candidate = physical.prepare_source_issued_edits647(target, &[(relation,
            SourceIssuedRelationEdits647::MixedExact { removed: &removed, updated: &updated, created: &created })], &registry).unwrap();
        let physical_effect = candidate.source_carrier_effect652().unwrap();
        assert_eq!(physical_effect.mutations().len(), 1);
        let make = |row, h, birth, keys| Arc::new(kernel_model::Carrier::new_relation_occurrence(relation, row, birth, h, keys));
        let (h, mutation) = match &physical_effect.mutations()[0] {
            CarrierMutation::Create { new } => {
                let h = new.occurrence();
                known.push(h);
                assert!(model.insert(h,(target,Arc::clone(&next_keys))).is_none());
                (h, CarrierMutation::Create { new: make(new.relation_row_arc().unwrap(), h, target, next_keys) })
            }
            CarrierMutation::Delete { source, old } => {
                let h = source.occurrence;
                let (birth, keys) = model.remove(&h).unwrap();
                (h, CarrierMutation::Delete { source: *source, old: make(old.relation_row_arc().unwrap(), h, birth, keys) })
            }
            CarrierMutation::Update { source, old, new } => {
                let h = source.occurrence;
                let (birth, keys) = model.insert(h, (model[&h].0, Arc::clone(&next_keys))).unwrap();
                (h, CarrierMutation::Update { source: SourceOccurrenceHandle::new(source.revision, old.owner(), h),
                    old: make(old.relation_row_arc().unwrap(), h, birth, keys),
                    new: make(new.relation_row_arc().unwrap(), h, target, next_keys) })
            }
        };
        let successor = Arc::clone(candidate.successor());
        let invalid = CarrierCommitEffect::new(source, target, vec![mutation.clone(), mutation.clone()]);
        assert!(origins.verify_and_advance(&invalid, Arc::clone(&successor)).is_err());
        let frozen = origins.clone();
        let effect = CarrierCommitEffect::new(source, target, vec![mutation]);
        origins.validate_transition1084(&effect).unwrap();
        assert_eq!(origins.origin(relation, h), frozen.origin(relation, h));
        origins.verify_and_advance(&effect, Arc::clone(&successor)).unwrap();
        physical = successor;
        for &h in &known {
            assert_eq!(origins.origin(relation, h), model.get(&h).map(|v| v.0));
            assert_eq!(origins.coordinates458(relation, h), model.get(&h).map(|v| v.1.as_ref()));
        }
        // An arbitrary absent generation is not a member of the default birth epoch.
        let foreign = kernel_types::StableRowHandle { slot: h.slot, generation: h.generation + 1 };
        assert!(origins.origin(relation, foreign).is_none());
        for &h in &handles { assert_eq!(initial.origin(relation, h), Some(base)); assert_eq!(initial.coordinates458(relation,h), Some(keyed.as_ref())); }
    }
}

#[cfg(feature = "allocation-probe")]
#[test]
fn cont1084_lineage_growth_census() {
    use crate::direct_relation_root::SourceIssuedRelationEdits647;
    let (_, registry, relation, _, root) = scan_runtime_bundle(48_086, 58_086, &[2]);
    let physical = root.physical_direct_root_arc_for_checkpoint372();
    let origins = crate::runtime_impl::CheckpointCarrierOrigins382::new(Arc::clone(&physical), BTreeMap::new()).unwrap();
    for n in [256_usize, 1024, 4096] {
        let mut head = Arc::clone(&physical);
        let effects = (0..n).map(|i| {
            let target = RevisionId::new(48_087 + i as u64);
            let candidate = head.prepare_source_issued_edits647(target, &[(relation,
                SourceIssuedRelationEdits647::MixedExact { removed: &[], updated: &[], created: &[vec![Value::I64(i as i64)]] })], &registry).unwrap();
            let effect = candidate.source_carrier_effect652().unwrap();
            head = Arc::clone(candidate.successor());
            (effect, Arc::clone(&head))
        }).collect::<Vec<_>>();
        for variant in ["copy-model", "persistent", "persistent", "copy-model"] {
            let before = cfmd_allocator::HeapProbe::snapshot();
            let domain_before = cfmd_allocator::PersistentAllocation::snapshot();
            let clock = std::time::Instant::now();
            if variant == "copy-model" {
                let mut map = BTreeMap::new();
                for (e, _) in &effects {
                    let new = e.mutations()[0].replacement().unwrap();
                    let mut next = map.clone();
                    next.insert(new.occurrence(), new.source_revision());
                    std::hint::black_box(&map);
                    map = next;
                }
                for (e, _) in &effects { let new = e.mutations()[0].replacement().unwrap(); assert_eq!(map.get(&new.occurrence()), Some(&new.source_revision())); }
            } else {
                let mut state = origins.clone();
                for (e, successor) in &effects {
                    let mut next = state.clone();
                    next.verify_and_advance(e, Arc::clone(successor)).unwrap();
                    std::hint::black_box(&state);
                    state = next;
                }
                for (e, _) in &effects { let new = e.mutations()[0].replacement().unwrap(); assert_eq!(state.origin(relation, new.occurrence()), Some(new.source_revision())); }
            }
            let elapsed = clock.elapsed().as_nanos();
            let after = cfmd_allocator::HeapProbe::snapshot();
            let domain_after = cfmd_allocator::PersistentAllocation::snapshot();
            println!("CONT1084_GROWTH {n} {variant} {elapsed} heap_alloc={} heap_grow={} heap_requested={} persistent_alloc={} persistent_requested={}", after.allocations-before.allocations, after.grows-before.grows, after.requested_bytes-before.requested_bytes, domain_after.allocations-domain_before.allocations, domain_after.requested_bytes-domain_before.requested_bytes);
        }
    }
}
