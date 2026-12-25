use kernel_durability::{
    DurableMigrationComplement, DurableRevisionDescriptor, DurableRevisionStore,
};
use kernel_model::Value;
use kernel_plan::{certify_selective_retained_semantic_replay737, replay_durable_revisions};
use kernel_types::{ClientTransactionId, RevisionId, SchemaRevisionId, SemanticId};

#[test]
fn cont737_selective_suffix_semantic_replay_is_independent_of_expired_intent() {
    let dir = std::env::temp_dir().join(format!(
        "cfmd-cont737-{}-{:?}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let relation = SemanticId::new(99_731);
    let equivalence = SemanticId::new(99_732);
    let mut registry = kernel_semantics::SemanticRegistry::default();
    let mut environment =
        kernel_schema::SemanticEnvironment::new(kernel_types::SemanticEnvId::new(99_733));
    environment.pin_module(
        equivalence,
        registry.install_equivalence(kernel_semantics::EquivalenceModule::I64Exact),
    );
    let mut schema = kernel_schema::Schema::new(SchemaRevisionId::new(99_734));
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
    let initial_context = kernel_schema::SemanticContext {
        schema,
        environment,
    };
    let mut state = kernel_model::DatabaseState::default();
    state
        .model
        .relations
        .insert(relation, vec![vec![Value::I64(1)], vec![Value::I64(2)]]);
    let initial = kernel_revision::Revision::build(
        RevisionId::new(99_730),
        &initial_context,
        &registry,
        state,
    )
    .unwrap();
    let mut context = initial_context.clone();
    let mut descriptors = Vec::new();
    for i in 0..2_u64 {
        let source_schema = context.schema.revision;
        context.schema.revision = SchemaRevisionId::new(99_735 + i);
        let program =
            kernel_transport::SchemaMigrationProgram::new(context.clone(), Vec::new(), Vec::new());
        let complement = DurableMigrationComplement::from_capsule(
            kernel_lens::ComplementCapsule {
                source_schema,
                target_schema: context.schema.revision,
                lens_spec: kernel_lens::LensSpecId(SemanticId::new(u128::from(99_740 + i))),
                semantic_pins: kernel_lens::SemanticManifestId(SemanticId::new(u128::from(
                    99_750 + i,
                ))),
                encoding_version: 1,
                complement: Value::Text(format!("cont737-unique-preimage-{i}").into()),
            },
            if i == 0 {
                kernel_lens::ComplementRetention::UntilEpoch(10)
            } else {
                kernel_lens::ComplementRetention::Forever
            },
        );
        descriptors.push(
            DurableRevisionDescriptor::schema_migration_program(
                ClientTransactionId::new(u128::from(99_760 + i)),
                RevisionId::new(99_730 + i),
                RevisionId::new(99_731 + i),
                program,
                complement,
                &registry,
            )
            .unwrap(),
        );
    }
    let target = kernel_revision::Revision::build(
        RevisionId::new(99_732),
        &context,
        &registry,
        initial.state().clone(),
    )
    .unwrap();
    let mut store = DurableRevisionStore::create(&dir, &initial, &registry).unwrap();
    store.durably_commit_group(&descriptors).unwrap();
    let candidate = certify_selective_retained_semantic_replay737(&mut store, &target, 10).unwrap();
    assert_eq!(candidate.boundary.id(), RevisionId::new(99_731));
    assert_eq!(candidate.expired_effects.len(), 1);
    assert_eq!(candidate.retained_effects.len(), 1);
    assert_eq!(candidate.suffix.committed().len(), 1);
    assert!(
        kernel_plan::certify_selective_retained_physical_replay738(&mut store, &target, 10,)
            .is_err(),
        "full-revision WAL without native physical proof must fail closed"
    );
    assert!(
        kernel_plan::certify_selective_boundary_checkpoint_candidate740(&mut store, &target, 10,)
            .is_err(),
        "a semantic-only suffix cannot issue a native boundary checkpoint"
    );
    assert_eq!(
        replay_durable_revisions(&candidate.boundary, &candidate.suffix, &registry).unwrap(),
        target
    );
    assert!(
        candidate
            .suffix
            .retained_suffix_from737(target.id(), &candidate.retained_effects)
            .is_none()
    );
    drop(store);
    for _ in 0..2 {
        let (mut reopened, _) = DurableRevisionStore::open(&dir).unwrap();
        assert_eq!(
            certify_selective_retained_semantic_replay737(&mut reopened, &target, 10).unwrap(),
            candidate
        );
        drop(reopened);
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont738_source_native_suffix_rebuilds_exact_physical_and_b1_from_boundary() {
    use kernel_plan::{
        DurableRuntime, LayoutBinding, NativeRelation, PhysicalStore, RuntimeRevisionBundle,
        certify_selective_retained_physical_replay738,
    };
    use std::collections::BTreeMap;
    let dir = std::env::temp_dir().join(format!(
        "cfmd-cont738-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let base = 99_830_u64;
    let relation = SemanticId::new(99_831);
    let equivalence = SemanticId::new(99_832);
    let mut registry = kernel_semantics::SemanticRegistry::default();
    let mut environment =
        kernel_schema::SemanticEnvironment::new(kernel_types::SemanticEnvId::new(99_833));
    environment.pin_module(
        equivalence,
        registry.install_equivalence(kernel_semantics::EquivalenceModule::I64Exact),
    );
    let mut schema = kernel_schema::Schema::new(SchemaRevisionId::new(99_834));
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
    let rows = vec![
        vec![Value::I64(1)],
        vec![Value::I64(2)],
        vec![Value::I64(2)],
    ];
    let mut state = kernel_model::DatabaseState::default();
    state.model.relations.insert(relation, rows.clone());
    let initial =
        kernel_revision::Revision::build(RevisionId::new(base), &context, &registry, state.clone())
            .unwrap();
    let mut physical = PhysicalStore::default();
    physical
        .install(
            relation,
            LayoutBinding::RECOVERY_ROW_STORE,
            NativeRelation::row_store(rows),
        )
        .unwrap();
    let bundle = RuntimeRevisionBundle::build(
        initial,
        physical,
        BTreeMap::from([(relation, LayoutBinding::RECOVERY_ROW_STORE)]),
        &[],
        &registry,
    )
    .unwrap();
    let runtime = DurableRuntime::create(bundle, &dir, &registry).unwrap();
    runtime.checkpoint().unwrap();
    let native = runtime.into_rowless_authority().unwrap();
    let mut source_context = context;
    for i in 0..2_u64 {
        let mut target_context = source_context.clone();
        target_context.schema.revision = SchemaRevisionId::new(99_835 + i);
        let program = kernel_transport::SchemaMigrationProgram::new(
            target_context.clone(),
            Vec::new(),
            Vec::new(),
        );
        let complement = DurableMigrationComplement::from_capsule(
            kernel_lens::ComplementCapsule {
                source_schema: source_context.schema.revision,
                target_schema: target_context.schema.revision,
                lens_spec: kernel_lens::LensSpecId(SemanticId::new(u128::from(99_840 + i))),
                semantic_pins: kernel_lens::SemanticManifestId(SemanticId::new(u128::from(
                    99_850 + i,
                ))),
                encoding_version: 1,
                complement: Value::Text(format!("cont738-unique-preimage-{i}").into()),
            },
            if i == 0 {
                kernel_lens::ComplementRetention::UntilEpoch(10)
            } else {
                kernel_lens::ComplementRetention::Forever
            },
        );
        native
            .migrate_schema_source_native621(
                ClientTransactionId::new(u128::from(99_860 + i)),
                RevisionId::new(base + i + 1),
                &program,
                &complement,
            )
            .unwrap();
        source_context = target_context;
    }
    drop(native);
    let expected = kernel_revision::Revision::build(
        RevisionId::new(base + 2),
        &source_context,
        &registry,
        state,
    )
    .unwrap();
    let (mut store, _) = DurableRevisionStore::open(&dir).unwrap();
    let certificate =
        certify_selective_retained_physical_replay738(&mut store, &expected, 10).unwrap();
    assert_eq!(certificate.boundary_revision, RevisionId::new(base + 1));
    assert_eq!(certificate.head_revision, RevisionId::new(base + 2));
    assert_eq!(certificate.boundary_b1_frontiers[&relation], 3);
    assert_eq!(certificate.head_b1_frontiers[&relation], 3);
    assert_eq!(
        certify_selective_retained_physical_replay738(&mut store, &expected, 9,).is_err(),
        true
    );
    drop(store);
    for _ in 0..2 {
        let (mut cold, _) = DurableRevisionStore::open(&dir).unwrap();
        assert_eq!(
            certify_selective_retained_physical_replay738(&mut cold, &expected, 10,).unwrap(),
            certificate
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont740_reencoded_boundary_replays_without_expired_source_and_detects_tampering() {
    use kernel_plan::{
        DurableRuntime, LayoutBinding, NativeRelation, PhysicalStore, RuntimeRevisionBundle,
        certify_selective_retained_physical_replay738,
    };
    use std::collections::BTreeMap;
    let dir = std::env::temp_dir().join(format!(
        "cfmd-cont740-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let base = 99_830_u64;
    let relation = SemanticId::new(99_831);
    let equivalence = SemanticId::new(99_832);
    let mut registry = kernel_semantics::SemanticRegistry::default();
    let mut environment =
        kernel_schema::SemanticEnvironment::new(kernel_types::SemanticEnvId::new(99_833));
    environment.pin_module(
        equivalence,
        registry.install_equivalence(kernel_semantics::EquivalenceModule::I64Exact),
    );
    let mut schema = kernel_schema::Schema::new(SchemaRevisionId::new(99_834));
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
    let rows = vec![
        vec![Value::I64(1)],
        vec![Value::I64(2)],
        vec![Value::I64(2)],
    ];
    let mut state = kernel_model::DatabaseState::default();
    state.model.relations.insert(relation, rows.clone());
    let initial =
        kernel_revision::Revision::build(RevisionId::new(base), &context, &registry, state.clone())
            .unwrap();
    let mut physical = PhysicalStore::default();
    physical
        .install(
            relation,
            LayoutBinding::RECOVERY_ROW_STORE,
            NativeRelation::row_store(rows),
        )
        .unwrap();
    let bundle = RuntimeRevisionBundle::build(
        initial,
        physical,
        BTreeMap::from([(relation, LayoutBinding::RECOVERY_ROW_STORE)]),
        &[],
        &registry,
    )
    .unwrap();
    let runtime = DurableRuntime::create(bundle, &dir, &registry).unwrap();
    runtime.checkpoint().unwrap();
    let native = runtime.into_rowless_authority().unwrap();
    let mut source_context = context;
    for i in 0..3_u64 {
        let mut target_context = source_context.clone();
        target_context.schema.revision = SchemaRevisionId::new(99_835 + i);
        let program = kernel_transport::SchemaMigrationProgram::new(
            target_context.clone(),
            Vec::new(),
            Vec::new(),
        );
        let complement = DurableMigrationComplement::from_capsule(
            kernel_lens::ComplementCapsule {
                source_schema: source_context.schema.revision,
                target_schema: target_context.schema.revision,
                lens_spec: kernel_lens::LensSpecId(SemanticId::new(u128::from(99_840 + i))),
                semantic_pins: kernel_lens::SemanticManifestId(SemanticId::new(u128::from(
                    99_850 + i,
                ))),
                encoding_version: 1,
                complement: Value::Text(format!("cont738-unique-preimage-{i}").into()),
            },
            if i < 2 {
                kernel_lens::ComplementRetention::UntilEpoch(10)
            } else {
                kernel_lens::ComplementRetention::Forever
            },
        );
        native
            .migrate_schema_source_native621(
                ClientTransactionId::new(u128::from(99_860 + i)),
                RevisionId::new(base + i + 1),
                &program,
                &complement,
            )
            .unwrap();
        source_context = target_context;
    }
    drop(native);
    let expected = kernel_revision::Revision::build(
        RevisionId::new(base + 3),
        &source_context,
        &registry,
        state,
    )
    .unwrap();
    let (mut store, _) = DurableRevisionStore::open(&dir).unwrap();
    let certificate =
        certify_selective_retained_physical_replay738(&mut store, &expected, 10).unwrap();
    assert_eq!(certificate.boundary_revision, RevisionId::new(base + 2));
    assert_eq!(certificate.head_revision, RevisionId::new(base + 3));
    assert_eq!(certificate.boundary_b1_frontiers[&relation], 3);
    assert_eq!(certificate.head_b1_frontiers[&relation], 3);
    assert_eq!(
        certify_selective_retained_physical_replay738(&mut store, &expected, 9,).is_err(),
        true
    );
    let candidate =
        kernel_plan::certify_selective_boundary_checkpoint_candidate740(&mut store, &expected, 10)
            .unwrap();
    assert_eq!(
        candidate.predecessor.boundary_revision,
        certificate.boundary_revision
    );
    assert_eq!(
        candidate.predecessor.head_revision,
        certificate.head_revision
    );
    assert_eq!(
        candidate.boundary_b1_frontiers,
        certificate.boundary_b1_frontiers
    );
    assert_eq!(candidate.head_b1_frontiers, certificate.head_b1_frontiers);
    assert_eq!(candidate.predecessor.expired_count, 2);
    candidate
        .retained_suffix
        .audit_selective_retained_lineage741(&candidate.predecessor, &candidate.retained_effects)
        .unwrap();
    for marker in [
        b"cont738-unique-preimage-0".as_slice(),
        b"cont738-unique-preimage-1",
    ] {
        assert!(
            !candidate
                .canonical_checkpoint
                .windows(marker.len())
                .any(|part| part == marker)
        );
        assert!(
            !candidate
                .physical_checkpoint
                .relations
                .iter()
                .any(|image| image
                    .bytes
                    .contiguous()
                    .unwrap()
                    .windows(marker.len())
                    .any(|part| part == marker))
        );
    }
    let normalized =
        kernel_plan::certify_boundary_normalized_retained_sources746(&mut store, &expected, 10)
            .unwrap();
    assert_eq!(normalized.len(), 1);
    for bytes in normalized.values() {
        for marker in [
            b"cont738-unique-preimage-0".as_slice(),
            b"cont738-unique-preimage-1",
        ] {
            assert!(!bytes.windows(marker.len()).any(|part| part == marker));
        }
        assert!(
            bytes
                .windows(b"cont738-unique-preimage-2".len())
                .any(|part| part == b"cont738-unique-preimage-2")
        );
    }
    drop(store);
    candidate.verify_independent_replay740(&expected).unwrap();
    let mut forged_effect = candidate.clone();
    forged_effect.retained_effects[0].prerequisites.clear();
    assert!(
        forged_effect
            .verify_independent_replay740(&expected)
            .is_err()
    );
    let mut missing_effect = candidate.clone();
    missing_effect.retained_effects.clear();
    assert!(
        missing_effect
            .verify_independent_replay740(&expected)
            .is_err()
    );
    let mut corrupted = candidate.clone();
    corrupted.canonical_checkpoint[8] ^= 0x80;
    assert!(corrupted.verify_independent_replay740(&expected).is_err());
    let mut forged = candidate.clone();
    forged.predecessor.first_retained_transaction = ClientTransactionId::new(999_999);
    assert!(forged.verify_independent_replay740(&expected).is_err());
    let mut corrupted_physical = candidate.clone();
    {
        let mut bytes = corrupted_physical.physical_checkpoint.relations[0]
            .bytes
            .to_vec()
            .unwrap();
        bytes[7] ^= 1;
        corrupted_physical.physical_checkpoint.relations[0].bytes = bytes.into();
    }
    assert!(
        corrupted_physical
            .verify_independent_replay740(&expected)
            .is_err()
    );
    let mut corrupted_commitment = candidate.clone();
    corrupted_commitment.head_physical_commitment[0] ^= 1;
    assert!(
        corrupted_commitment
            .verify_independent_replay740(&expected)
            .is_err()
    );
    for _ in 0..2 {
        let (mut cold, _) = DurableRevisionStore::open(&dir).unwrap();
        assert_eq!(
            kernel_plan::certify_selective_boundary_checkpoint_candidate740(
                &mut cold, &expected, 10,
            )
            .unwrap(),
            candidate
        );
        assert_eq!(
            kernel_plan::certify_boundary_normalized_retained_sources746(&mut cold, &expected, 10,)
                .unwrap(),
            normalized
        );
        drop(cold);
        candidate.verify_independent_replay740(&expected).unwrap();
    }
    std::fs::remove_dir_all(dir).unwrap();
}
