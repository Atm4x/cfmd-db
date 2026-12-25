use super::*;

#[test]
fn parallel_history_h0015_boundary_carrier_claims() {
    for profile in 0..3 {
        boundary_claims(profile);
    }
}

fn boundary_claims(profile: u64) {
    use kernel_semantics::{CarrierInverseRequirement640, CarrierMutation, SourceOccurrenceHandle};
    let dir = test_dir(&format!("h0015-boundary-carrier-claims-{profile}"));
    let path = dir.join("db");
    let encryption = crate::StorageEncryption::aes256_gcm_siv(
        crate::StorageEncryptionKey::try_new([0x15; 32]).unwrap(),
    );
    let (base, registry, relation) = setup_revision(685_000, &[1, 2, 2]);
    let mut middle_state = base.state().clone();
    middle_state
        .model
        .relations
        .get_mut(&relation)
        .unwrap()
        .extend([vec![Value::I64(3)], vec![Value::I64(4)]]);
    let middle = Revision::build(
        RevisionId::new(685_001),
        base.semantic_context(),
        &registry,
        middle_state,
    )
    .unwrap();
    let owner = |slot, value| {
        Arc::new(kernel_model::Carrier::new_relation_occurrence(
            relation,
            Arc::new(vec![Value::I64(value)]),
            middle.id(),
            kernel_types::StableRowHandle {
                slot,
                generation: 0,
            },
            Arc::from([]),
        ))
    };
    let original_owner = owner(3, 3);
    let survivor = owner(4, 4);
    let created = kernel_semantics::CarrierCommitEffect::new(
        base.id(),
        middle.id(),
        vec![
            CarrierMutation::Create {
                new: original_owner.clone(),
            },
            CarrierMutation::Create {
                new: survivor.clone(),
            },
        ],
    );
    let first = DurableRevisionDescriptor::relation_data_with_carrier_authority(
        ClientTransactionId::new(685_003),
        base.id(),
        &middle,
        base.semantic_revision(),
        vec![DurableRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(3)], vec![Value::I64(4)]],
            removed: vec![],
            object_field_writes: vec![],
            authorization: crate::DurableRelationAuthorization::default(),
        }],
        Some(created),
        &registry,
    )
    .unwrap()
    .with_relation_retention805(crate::RelationDataRetention805::UntilEpoch(10));
    let mut final_state = middle.state().clone();
    final_state
        .model
        .relations
        .get_mut(&relation)
        .unwrap()
        .retain(|row| row != &vec![Value::I64(3)]);
    let head = Revision::build(
        RevisionId::new(685_007),
        middle.semantic_context(),
        &registry,
        final_state,
    )
    .unwrap();
    let deleted = kernel_semantics::CarrierCommitEffect::new(
        middle.id(),
        head.id(),
        vec![CarrierMutation::Delete {
            source: SourceOccurrenceHandle::new(
                middle.id(),
                kernel_model::CarrierOwner::Relation(relation),
                original_owner.occurrence(),
            ),
            old: original_owner.clone(),
        }],
    );
    let second = DurableRevisionDescriptor::relation_data_with_carrier_authority(
        ClientTransactionId::new(685_008),
        middle.id(),
        &head,
        middle.semantic_revision(),
        vec![DurableRelationMutation {
            relation,
            inserted: vec![],
            removed: vec![vec![Value::I64(3)]],
            object_field_writes: vec![],
            authorization: crate::DurableRelationAuthorization::default(),
        }],
        Some(deleted),
        &registry,
    )
    .unwrap()
    .with_relation_retention805(crate::RelationDataRetention805::Forever);
    let mut store = match profile {
        0 => DurableRevisionStore::create(&path, &base, &registry),
        1 => DurableRevisionStore::create_single_file(&path, &base, &registry),
        _ => DurableRevisionStore::create_single_file_with_encryption(
            &path,
            &encryption,
            &base,
            &registry,
        ),
    }
    .unwrap();
    store
        .durably_commit_group(&[first.clone(), second.clone()])
        .unwrap();
    let boundary = store
        .audit_original_relation_retention_partition805(&head, 10)
        .unwrap();
    let before = cfmd_allocator::HistoryScratchAllocation::snapshot();
    let started = std::time::Instant::now();
    let proof = store
        .audit_original_relation_carrier_dependencies806(&head, 10)
        .unwrap();
    let after = cfmd_allocator::HistoryScratchAllocation::snapshot();
    println!(
        "H0015_ROSTER_ALLOC profile={profile} elapsed_ns={} requested_bytes={} live_delta={} allocs={} grows={} peak={} failures={}",
        started.elapsed().as_nanos(),
        after.requested_bytes - before.requested_bytes,
        after.live_bytes as i128 - before.live_bytes as i128,
        after.allocations - before.allocations,
        after.grows - before.grows,
        after.peak_live_bytes,
        after.failures - before.failures
    );
    assert_eq!(proof.partition, boundary);
    assert_eq!(proof.retained_descriptors.len(), 1);
    assert_eq!(proof.retained_descriptors[0].intent, second.intent);
    let [previous] = proof.crossing_inverse_preimages.as_slice() else {
        panic!("exact one crossing inverse owner required");
    };
    assert_eq!(previous.as_ref(), original_owner.as_ref());
    assert_eq!(
        previous.relation_row().unwrap().as_slice(),
        &[Value::I64(3)]
    );
    assert_eq!(previous.source_revision(), middle.id());
    assert_eq!(
        proof.boundary_carriers_h0015(),
        &[original_owner.clone(), survivor.clone()]
    );
    let source = store
        .issue_original_relation_boundary_source813(head.id(), 10)
        .unwrap();
    assert_eq!(source.retained().dependencies, proof);
    assert!(
        source
            .boundary_carrier_required_by_inverse_h0015(&original_owner)
            .unwrap()
    );
    assert!(
        !source
            .boundary_carrier_required_by_inverse_h0015(&survivor)
            .unwrap()
    );
    proof
        .certify_boundary_carrier_h0015(&original_owner)
        .unwrap();
    for (revision, handle, row) in [
        (base.id(), original_owner.occurrence(), vec![Value::I64(3)]),
        (
            middle.id(),
            kernel_types::StableRowHandle {
                slot: original_owner.occurrence().slot,
                generation: original_owner.occurrence().generation + 1,
            },
            vec![Value::I64(3)],
        ),
        (
            middle.id(),
            kernel_types::StableRowHandle {
                slot: 999,
                generation: 0,
            },
            vec![Value::I64(3)],
        ),
        (
            middle.id(),
            original_owner.occurrence(),
            vec![Value::I64(4)],
        ),
    ] {
        let forged = kernel_model::Carrier::new_relation_occurrence(
            relation,
            Arc::new(row),
            revision,
            handle,
            Arc::from([]),
        );
        assert!(proof.certify_boundary_carrier_h0015(&forged).is_err());
    }

    let foreign = kernel_model::Carrier::new_relation_occurrence(
        SemanticId::new(relation.raw() + 1),
        Arc::new(vec![Value::I64(3)]),
        middle.id(),
        original_owner.occurrence(),
        Arc::from([]),
    );
    assert!(proof.certify_boundary_carrier_h0015(&foreign).is_err());
    let forged_coordinate = kernel_model::Carrier::new_relation_occurrence(
        relation,
        Arc::new(vec![Value::I64(3)]),
        middle.id(),
        original_owner.occurrence(),
        Arc::from([kernel_model::CarrierSemanticCoordinate::new(
            relation,
            relation,
            Arc::<[u8]>::from([7_u8].as_slice()),
        )]),
    );
    assert!(
        proof
            .certify_boundary_carrier_h0015(&forged_coordinate)
            .is_err()
    );
    let crate::DurableRevisionChange::RelationData {
        carrier_effect: Some(ref retained),
        ..
    } = proof.retained_descriptors[0].change
    else {
        panic!("missing retained Carrier");
    };
    assert!(
        matches!(retained.inverse_requirements640().unwrap().as_slice(),
            [CarrierInverseRequirement640::Reinstate { previous: restored }] if restored.as_ref() == previous.as_ref()
        )
    );
    let projected = store
        .issue_original_relation_retained_scan808(head.id(), 10)
        .unwrap();
    assert_eq!(projected.dependencies, proof);
    assert_eq!(projected.retained_scan.base_revision(), middle.id());
    assert_eq!(projected.retained_scan.durable_revision(), head.id());
    assert_eq!(projected.retained_scan.committed().len(), 1);
    assert_eq!(
        projected.retained_scan.committed()[0].descriptor.intent,
        second.intent
    );
    assert_eq!(
        projected.retained_scan.committed()[0].descriptor.change,
        second.change
    );
    assert!(
        projected.retained_scan.committed()[0]
            .descriptor
            .revision_effect_id
            .is_some()
    );
    assert_eq!(projected.retained_scan.committed_transactions().len(), 1);
    let first_key =
        crate::DurableTransactionKey::new(first.idempotency_epoch, first.transaction_id);
    let second_key =
        crate::DurableTransactionKey::new(second.idempotency_epoch, second.transaction_id);
    assert!(
        !projected
            .retained_scan
            .committed_transactions()
            .contains_key(&first_key)
    );
    assert!(
        projected
            .retained_scan
            .committed_transactions()
            .contains_key(&second_key)
    );
    assert!(
        store
            .issue_original_relation_retained_scan808(head.id(), 9)
            .is_err()
    );
    assert!(
        store
            .audit_original_relation_carrier_dependencies806(&head, 9)
            .is_err()
    );
    assert!(
        store
            .audit_selective_retention_boundary736(&head, 10)
            .is_err()
    );
    drop(store);
    for _ in 0..2 {
        let (mut cold, scan) = match profile {
            0 => DurableRevisionStore::open(&path),
            1 => DurableRevisionStore::open_single_file(&path),
            _ => DurableRevisionStore::open_single_file_with_encryption(&path, &encryption),
        }
        .unwrap();
        assert_eq!(scan.durable_revision(), head.id());
        let reissued = cold
            .audit_original_relation_carrier_dependencies806(&head, 10)
            .unwrap();
        assert_eq!(reissued, proof);
        reissued
            .certify_boundary_carrier_h0015(&original_owner)
            .unwrap();
        assert_eq!(
            cold.issue_original_relation_retained_scan808(head.id(), 10)
                .unwrap(),
            projected
        );
        assert!(
            cold.audit_selective_retention_boundary736(&head, 10)
                .is_err()
        );
    }
    println!(
        "H0015_BOUNDARY_CARRIER profile={profile} owners=2 inverse=1 survivor=1 hostile=6 PASS"
    );
    fs::remove_dir_all(dir).unwrap();
}
