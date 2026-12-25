use kernel_durability::{
    DurableRelationMutation, DurableRevisionDescriptor, DurableRevisionStore,
    RelationDataRetention805,
};
use kernel_model::{DatabaseState, Value};
use kernel_types::{ClientTransactionId, RevisionId, SchemaRevisionId, SemanticEnvId, SemanticId};

#[test]
fn cont813_original_wal_issues_exact_intermediate_boundary_and_canonical_retained_wal() {
    let directory = std::env::temp_dir().join(format!(
        "cfmd-cont813-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
    ));
    let relation = SemanticId::new(81301);
    let equivalence = SemanticId::new(81302);
    let mut registry = kernel_semantics::SemanticRegistry::default();
    let mut environment = kernel_schema::SemanticEnvironment::new(SemanticEnvId::new(81303));
    environment.pin_module(
        equivalence,
        registry.install_equivalence(kernel_semantics::EquivalenceModule::I64Exact),
    );
    let mut schema = kernel_schema::Schema::new(SchemaRevisionId::new(81304));
    schema
        .define_relation(kernel_schema::RelationDef {
            id: relation,
            columns: vec![kernel_schema::TypeExpr::Scalar(
                kernel_schema::ScalarType::I64,
            )],
            semantics: kernel_schema::RelationSemantics::Bag {
                column_equivalences: vec![equivalence],
            },
        })
        .unwrap();
    let context = kernel_schema::SemanticContext {
        schema,
        environment,
    };
    let mut state = DatabaseState::default();
    state
        .model
        .relations
        .insert(relation, vec![vec![Value::I64(1)]]);
    let base = kernel_revision::Revision::build(RevisionId::new(81310), &context, &registry, state)
        .unwrap();
    let mut revisions = vec![base.clone()];
    let mut descriptors = Vec::new();
    for (id, value, policy) in [
        (81311_u64, 2_i64, RelationDataRetention805::UntilEpoch(10)),
        (81312_u64, 3_i64, RelationDataRetention805::Forever),
    ] {
        let source = revisions.last().unwrap();
        let mut state = source.state().clone();
        state
            .model
            .relations
            .get_mut(&relation)
            .unwrap()
            .push(vec![Value::I64(value)]);
        let target =
            kernel_revision::Revision::build(RevisionId::new(id), &context, &registry, state)
                .unwrap();
        let descriptor = DurableRevisionDescriptor::relation_data(
            ClientTransactionId::new(u128::from(id)),
            source.id(),
            &target,
            source.semantic_revision(),
            vec![DurableRelationMutation {
                relation,
                inserted: vec![vec![Value::I64(value)]],
                removed: vec![],
                object_field_writes: vec![],
                authorization: Default::default(),
            }],
            &registry,
        )
        .unwrap()
        .with_relation_retention805(policy);
        revisions.push(target);
        descriptors.push(descriptor);
    }
    let head = revisions.last().unwrap();
    let mut store = DurableRevisionStore::create(&directory, &base, &registry).unwrap();
    store.durably_commit_group(&descriptors).unwrap();
    let before = store.generation();
    assert!(
        kernel_plan::stage_original_relation_boundary_and_wal813(
            &mut store,
            head.id(),
            9,
            &directory.join("incorrect-epoch.wal"),
        )
        .is_err()
    );
    assert!(!directory.join("incorrect-epoch.wal").exists());
    let error = kernel_plan::stage_original_relation_boundary_and_wal813(
        &mut store,
        head.id(),
        10,
        &directory.join("denied-no-carrier.wal"),
    )
    .unwrap_err();
    assert!(format!("{error:?}").contains("Carrier ownership"));
    assert!(!directory.join("denied-no-carrier.wal").exists());
    assert_eq!(store.generation(), before);
    drop(store);
    for _ in 0..2 {
        let (mut reopened, original) = DurableRevisionStore::open(&directory).unwrap();
        assert_eq!(original.committed().len(), 2);
        assert!(
            reopened
                .issue_original_relation_boundary_source813(head.id(), 10)
                .is_err()
        );
        drop(reopened);
    }
    std::fs::remove_dir_all(directory).unwrap();
}
