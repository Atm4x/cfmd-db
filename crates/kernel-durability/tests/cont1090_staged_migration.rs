use kernel_durability::{
    DurableMigrationComplement, DurableRevisionDescriptor, DurableRevisionStore, IdempotencyEpoch,
    RevisionDurability,
};
use kernel_model::{DatabaseState, Value};
use kernel_revision::Revision;
use kernel_schema::{Schema, SemanticContext, SemanticEnvironment};
use kernel_semantics::SemanticRegistry;
use kernel_transport::SchemaMigrationProgram;
use kernel_types::{ClientTransactionId, RevisionId, SchemaRevisionId, SemanticEnvId, SemanticId};

#[test]
fn staged_migration_binds_store_epoch_and_exact_canonical_prepare() {
    let dir = std::env::temp_dir().join(format!("cfmd-cont1090-stage-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let left = dir.join("left");
    let right = dir.join("right");
    let registry = SemanticRegistry::default();
    let context = SemanticContext {
        schema: Schema::new(SchemaRevisionId::new(1)),
        environment: SemanticEnvironment::new(SemanticEnvId::new(1)),
    };
    let base = Revision::build(
        RevisionId::new(1),
        &context,
        &registry,
        DatabaseState::default(),
    )
    .unwrap();
    let mut target = context.clone();
    target.schema.revision = SchemaRevisionId::new(2);
    let program = SchemaMigrationProgram::new(target, vec![], vec![]);
    let complement = DurableMigrationComplement::from_capsule(
        kernel_lens::ComplementCapsule {
            source_schema: context.schema.revision,
            target_schema: program.target().schema.revision,
            lens_spec: kernel_lens::LensSpecId(SemanticId::new(10)),
            semantic_pins: kernel_lens::SemanticManifestId(SemanticId::new(11)),
            encoding_version: 1,
            complement: Value::Unit,
        },
        kernel_lens::ComplementRetention::Forever,
    );
    let txid = ClientTransactionId::new(1090);
    let descriptor = DurableRevisionDescriptor::schema_migration_program(
        txid,
        base.id(),
        RevisionId::new(2),
        program,
        complement.clone(),
        &registry,
    )
    .unwrap();
    let mut a = DurableRevisionStore::create(&left, &base, &registry).unwrap();
    let mut b = DurableRevisionStore::create(&right, &base, &registry).unwrap();
    let mut binding = a.pin_migration_prepare1090().unwrap();
    let mut prior_epoch = a.pin_migration_prepare1090().unwrap();
    assert!(!b.migration_prepare_matches1090(&binding));
    let foreign = binding.stage(descriptor.clone()).unwrap();
    assert!(
        b.reserve_migration_extent1092(&mut binding, foreign)
            .is_err()
    );
    assert_eq!(b.durable_head(), base.id());
    assert!(b.transaction_intent(txid).is_none());
    assert!(binding.stage(descriptor.clone()).is_err());
    a.advance_idempotency_epoch(IdempotencyEpoch::new(1))
        .unwrap();
    b.advance_idempotency_epoch(IdempotencyEpoch::new(1))
        .unwrap();
    assert!(!a.migration_prepare_matches1090(&binding));
    let expired = prior_epoch.stage(descriptor.clone()).unwrap();
    assert!(
        a.reserve_migration_extent1092(&mut prior_epoch, expired)
            .is_err()
    );
    let mut fresh = a.pin_migration_prepare1090().unwrap();
    let mut stale_binding = a.pin_migration_prepare1090().unwrap();
    let stale = stale_binding.stage(descriptor.clone()).unwrap();
    let encoded = fresh.stage(descriptor.clone()).unwrap();
    let mut reserved = a.reserve_migration_extent1092(&mut fresh, encoded).unwrap();
    while !a.write_migration_extent_chunk1092(&mut reserved).unwrap() {}
    let prepared_a = a
        .prepare_staged_migration1090(reserved.finish().unwrap())
        .unwrap();
    let prepared_b = b.durably_prepare(&descriptor).unwrap();
    assert_eq!(prepared_a.transaction_id(), prepared_b.transaction_id());
    assert_eq!(prepared_a.target_revision(), prepared_b.target_revision());
    assert_eq!(
        prepared_a.revision_effect_id(),
        prepared_b.revision_effect_id()
    );
    assert_eq!(prepared_a.prepare_lsn(), prepared_b.prepare_lsn() + 1);
    a.durably_commit(prepared_a).unwrap();
    b.durably_commit(prepared_b).unwrap();
    assert!(
        a.reserve_migration_extent1092(&mut stale_binding, stale)
            .is_err()
    );
    assert_eq!(a.durable_head(), RevisionId::new(2));
    drop(a);
    drop(b);
    let (a, scan_a) = DurableRevisionStore::open(&left).unwrap();
    let (b, scan_b) = DurableRevisionStore::open(&right).unwrap();
    assert_eq!(scan_a.durable_revision(), scan_b.durable_revision());
    assert_eq!(scan_a.durable_revision(), RevisionId::new(2));
    assert_eq!(a.migration_complements(), std::slice::from_ref(&complement));
    assert_eq!(a.migration_complements(), b.migration_complements());
    assert_eq!(
        a.revision_effect_record(prepared_a.revision_effect_id()),
        b.revision_effect_record(prepared_b.revision_effect_id())
    );
    drop(a);
    drop(b);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont1092_streaming_checkpoint_retires_live_extent_and_carries_reference() {
    for profile in 0..3 {
        let dir = std::env::temp_dir().join(format!(
            "cfmd-cont1092-checkpoint-{}-{profile}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("db");
        let encryption = if profile == 2 {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x92; 32]).unwrap(),
            )
        } else {
            kernel_durability::StorageEncryption::None
        };
        let registry = SemanticRegistry::default();
        let context = SemanticContext {
            schema: Schema::new(SchemaRevisionId::new(1)),
            environment: SemanticEnvironment::new(SemanticEnvId::new(1)),
        };
        let base = Revision::build(
            RevisionId::new(1),
            &context,
            &registry,
            DatabaseState::default(),
        )
        .unwrap();
        let mut target = context.clone();
        target.schema.revision = SchemaRevisionId::new(2);
        let program = SchemaMigrationProgram::new(target, vec![], vec![]);
        let complement = DurableMigrationComplement::from_capsule(
            kernel_lens::ComplementCapsule {
                source_schema: context.schema.revision,
                target_schema: program.target().schema.revision,
                lens_spec: kernel_lens::LensSpecId(SemanticId::new(10)),
                semantic_pins: kernel_lens::SemanticManifestId(SemanticId::new(11)),
                encoding_version: 1,
                complement: Value::Unit,
            },
            kernel_lens::ComplementRetention::Forever,
        );
        let txid = ClientTransactionId::new(1092);
        let descriptor = DurableRevisionDescriptor::schema_migration_program(
            txid,
            base.id(),
            RevisionId::new(2),
            program,
            complement.clone(),
            &registry,
        )
        .unwrap();
        let mut store = if profile == 0 {
            DurableRevisionStore::create(&path, &base, &registry).unwrap()
        } else {
            DurableRevisionStore::create_single_file_with_encryption(
                &path,
                &encryption,
                &base,
                &registry,
            )
            .unwrap()
        };
        let mut binding = store.pin_migration_prepare1090().unwrap();
        let encoded = binding.stage(descriptor.clone()).unwrap();
        let mut retired = store
            .reserve_migration_extent1092(&mut binding, encoded)
            .unwrap();
        store
            .begin_streaming_checkpoint_with_chunk_size(&base, 64 * 1024)
            .unwrap();
        store.write_streaming_checkpoint_chunks(usize::MAX).unwrap();
        store.finalize_streaming_checkpoint().unwrap();
        assert!(!store.migration_prepare_matches1090(&binding));
        assert!(
            store
                .write_migration_extent_chunk1092(&mut retired)
                .is_err()
        );
        assert!(retired.finish().is_err());
        assert_eq!(store.durable_head(), base.id());
        let mut binding = store.pin_migration_prepare1090().unwrap();
        let encoded = binding.stage(descriptor.clone()).unwrap();
        let mut reserved = store
            .reserve_migration_extent1092(&mut binding, encoded)
            .unwrap();
        // The checkpoint cut is after reservation, before its referenced PREPARE.
        store
            .begin_streaming_checkpoint_with_chunk_size(&base, 64 * 1024)
            .unwrap();
        while !store
            .write_migration_extent_chunk1092(&mut reserved)
            .unwrap()
        {}
        let token = store
            .prepare_staged_migration1090(reserved.finish().unwrap())
            .unwrap();
        store.durably_commit(token).unwrap();
        let expected = store
            .revision_effect_record(token.revision_effect_id())
            .unwrap()
            .clone();
        store.write_streaming_checkpoint_chunks(usize::MAX).unwrap();
        store.finalize_streaming_checkpoint().unwrap();
        assert_eq!(store.durable_head(), RevisionId::new(2));
        drop(store);
        let (store, scan) = if profile == 0 {
            DurableRevisionStore::open(&path).unwrap()
        } else {
            DurableRevisionStore::open_single_file_with_encryption(&path, &encryption).unwrap()
        };
        assert_eq!(scan.durable_revision(), RevisionId::new(2));
        assert_eq!(
            store.migration_complements(),
            std::slice::from_ref(&complement)
        );
        assert_eq!(
            store
                .revision_effect_record(token.revision_effect_id())
                .unwrap(),
            &expected
        );
        drop(store);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
