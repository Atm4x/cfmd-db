use super::*;

#[test]
fn parallel_history_h0018_durable_carrier_pins() {
    for profile in 0..3 {
        carrier_pins(profile);
    }
}
fn carrier_fixture(
    dir: &Path,
    profile: u64,
) -> (
    DurableRevisionStore,
    Revision,
    Arc<kernel_model::Carrier>,
    Arc<kernel_model::Carrier>,
) {
    use kernel_semantics::{CarrierMutation, SourceOccurrenceHandle};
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
    (store, head, original_owner, survivor)
}
fn carrier_pins(profile: u64) {
    let dir = test_dir(&format!("h0018-carrier-pins-{profile}"));
    let path = dir.join("db");
    let encryption = crate::StorageEncryption::aes256_gcm_siv(
        crate::StorageEncryptionKey::try_new([0x15; 32]).unwrap(),
    );
    let (mut store, head, original_owner, survivor) = carrier_fixture(&dir, profile);
    use crate::HistoricalCarrierPinRequestH0018;
    let consumer = kernel_types::MaterializationId::new(31);
    let requests = [
        HistoricalCarrierPinRequestH0018 {
            carrier: &original_owner,
            consumer,
            role: 0,
        },
        HistoricalCarrierPinRequestH0018 {
            carrier: &survivor,
            consumer,
            role: 1,
        },
    ];
    let forged = kernel_model::Carrier::new_relation_occurrence(
        match survivor.owner() {
            kernel_model::CarrierOwner::Relation(relation) => relation,
            _ => unreachable!(),
        },
        Arc::new(vec![Value::I64(999)]),
        survivor.source_revision(),
        survivor.occurrence(),
        Arc::from([]),
    );
    let before_generation = store.generation();
    assert!(
        store
            .pin_boundary_carriers_h0018(
                &head,
                10,
                &[HistoricalCarrierPinRequestH0018 {
                    carrier: &forged,
                    consumer,
                    role: 1
                }]
            )
            .is_err()
    );
    assert_eq!(store.generation(), before_generation);
    assert_eq!(store.historical_carrier_pins_h0018().count(), 0);
    let before = cfmd_allocator::HistoryScratchAllocation::snapshot();
    let start = std::time::Instant::now();
    let pins = store
        .pin_boundary_carriers_h0018(&head, 10, &requests)
        .unwrap();
    let elapsed = start.elapsed();
    let after = cfmd_allocator::HistoryScratchAllocation::snapshot();
    println!(
        "H0018_PIN_ALLOC profile={profile} elapsed_ns={} requested_bytes={} allocations={} grows={} failures={}",
        elapsed.as_nanos(),
        after.requested_bytes - before.requested_bytes,
        after.allocations - before.allocations,
        after.grows - before.grows,
        after.failures - before.failures
    );
    assert!(store.require_unreserved_causal_cut1089().is_err());
    assert_eq!(pins.len(), 2);
    assert_ne!(pins[0].id(), pins[1].id());
    let source_generation = pins[0].generation();
    assert_eq!(source_generation, pins[1].generation());
    let open = || {
        match profile {
            0 => DurableRevisionStore::open(&path),
            1 => DurableRevisionStore::open_single_file(&path),
            _ => DurableRevisionStore::open_single_file_with_encryption(&path, &encryption),
        }
        .unwrap()
    };
    let retained = |store: &mut DurableRevisionStore| -> bool {
        if profile == 0 {
            super::super::generation_layout::native_causal_path(&path, source_generation).exists()
        } else {
            store
                .backend
                .single_file_container()
                .unwrap()
                .has_historical_epoch_archive(source_generation)
                .unwrap()
        }
    };
    store.compact_obsolete_generations().unwrap();
    assert!(retained(&mut store));
    drop(store);
    if profile == 0 {
        let original =
            super::super::generation_layout::native_causal_path(&path, source_generation);
        let unavailable = dir.join("temporarily-unavailable.cfna");
        fs::rename(&original, &unavailable).unwrap();
        assert!(DurableRevisionStore::open(&path).is_err());
        fs::rename(&unavailable, &original).unwrap();
        println!("H0018_MISSING_SOURCE directory cold rejection PASS");
    }
    let (mut store, scan) = open();
    assert_eq!(scan.durable_revision(), head.id());
    assert_eq!(store.historical_carrier_pins_h0018().count(), 2);
    assert!(store.historical_carrier_pins_h0018().any(|p| p == &pins[0]));
    assert!(store.historical_carrier_pins_h0018().any(|p| p == &pins[1]));
    let new_pin = store
        .duplicate_historical_carrier_pin_h0018(&head, &pins[0])
        .unwrap();
    assert_ne!(new_pin.id(), pins[0].id());
    assert!(
        store
            .release_historical_carrier_pin_h0018(&head, &pins[0])
            .unwrap()
            .is_some()
    );
    assert!(
        store
            .release_historical_carrier_pin_h0018(&head, &pins[0])
            .unwrap()
            .is_none()
    );
    assert!(
        store
            .duplicate_historical_carrier_pin_h0018(&head, &pins[0])
            .is_err()
    );
    assert!(
        store
            .release_historical_carrier_pin_h0018(&head, &pins[1])
            .unwrap()
            .is_some()
    );
    store.compact_obsolete_generations().unwrap();
    assert!(retained(&mut store));
    drop(store);
    let (mut store, _) = open();
    assert_eq!(
        store
            .historical_carrier_pins_h0018()
            .copied()
            .collect::<Vec<_>>(),
        vec![new_pin]
    );
    assert!(
        store
            .release_historical_carrier_pin_h0018(&head, &new_pin)
            .unwrap()
            .is_some()
    );
    store.compact_obsolete_generations().unwrap();
    assert!(!retained(&mut store));
    drop(store);
    let (mut store, scan) = open();
    assert_eq!(scan.durable_revision(), head.id());
    assert_eq!(store.historical_carrier_pins_h0018().count(), 0);
    assert!(store.require_unreserved_causal_cut1089().is_ok());
    assert!(!retained(&mut store));
    drop(store);
    println!(
        "H0018_PINS profile={profile} references=3 release=3 cold=3 ABA=PASS reclamation=PASS"
    );
    fs::remove_dir_all(dir).unwrap();
}

fn h0018_points(profile: u64) -> Vec<StoreFaultPoint> {
    if profile == 0 {
        vec![
            StoreFaultPoint::AfterCheckpointSync,
            StoreFaultPoint::AfterWalSync,
            StoreFaultPoint::AfterMetadataSync,
            StoreFaultPoint::AfterPrerequisiteDirectorySync,
            StoreFaultPoint::AfterPendingManifestSync,
            StoreFaultPoint::AfterManifestRename,
            StoreFaultPoint::AfterManifestDirectorySync,
        ]
    } else {
        use crate::single_file::SingleFileCheckpointFaultPoint as P;
        [
            P::AfterWalSealed,
            P::AfterReplicationAuthority,
            P::AfterHistoricalSources,
            P::AfterGenerationWritten,
            P::AfterGenerationSynced,
            P::AfterRootWritten,
            P::AfterRootSynced,
        ]
        .into_iter()
        .map(StoreFaultPoint::SingleFileCheckpoint)
        .collect()
    }
}
#[test]
fn parallel_history_h0018_pin_crash_worker() {
    if std::env::var_os(CRASH_WORKER_ENV).is_none() {
        return;
    }
    let dir = PathBuf::from(std::env::var_os(CRASH_DIR_ENV).unwrap());
    let args = std::env::var(CRASH_POINT_ENV).unwrap();
    let args: Vec<u64> = args.split(':').map(|n| n.parse().unwrap()).collect();
    let (profile, release, point) = (
        args[0],
        args[1] != 0,
        h0018_points(args[0])[args[2] as usize],
    );
    let (mut store, head, owner, _) = carrier_fixture(&dir, profile);
    let request = crate::HistoricalCarrierPinRequestH0018 {
        carrier: &owner,
        consumer: kernel_types::MaterializationId::new(31),
        role: 0,
    };
    let mut fault = BlockingKillFault {
        target: point,
        directory: dir,
    };
    if release {
        let pin = store
            .pin_boundary_carriers_h0018(&head, 10, &[request])
            .unwrap()[0];
        store
            .release_historical_carrier_pin_with_hook_h0018(&head, &pin, &mut fault)
            .unwrap();
    } else {
        store
            .pin_boundary_carriers_with_hook_h0018(&head, 10, &[request], &mut fault)
            .unwrap();
    }
    panic!("H0018 publication did not hit {point:?}");
}
#[test]
fn parallel_history_h0018_pin_crash_matrix() {
    for profile in 0..3 {
        for release in [false, true] {
            for index in 0..7 {
                let dir = test_dir(&format!("h0018-crash-{profile}-{release}-{index}"));
                run_crash_worker(
                    "store::tests::parallel_history_h0018::parallel_history_h0018_pin_crash_worker",
                    &dir,
                    &format!("{profile}:{}:{index}", u8::from(release)),
                );
                let path = dir.join("db");
                let encryption = crate::StorageEncryption::aes256_gcm_siv(
                    crate::StorageEncryptionKey::try_new([0x15; 32]).unwrap(),
                );
                let (mut store, scan) = match profile {
                    0 => DurableRevisionStore::open(&path),
                    1 => DurableRevisionStore::open_single_file(&path),
                    _ => DurableRevisionStore::open_single_file_with_encryption(&path, &encryption),
                }
                .unwrap();
                assert_eq!(scan.durable_revision(), RevisionId::new(685_007));
                let expected_pin = release != (index >= 5);
                assert_eq!(
                    store.historical_carrier_pins_h0018().count(),
                    usize::from(expected_pin)
                );
                let original_active = store.generation() == 1;
                store.compact_obsolete_generations().unwrap();
                let retained = if profile == 0 {
                    super::super::generation_layout::native_causal_path(&path, 1).exists()
                } else {
                    store
                        .backend
                        .single_file_container()
                        .unwrap()
                        .has_historical_epoch_archive(1)
                        .unwrap()
                        || original_active
                };
                assert_eq!(retained, expected_pin || original_active);
                drop(store);
                fs::remove_dir_all(dir).unwrap();
                println!("H0018_PIN_CRASH profile={profile} release={release} point={index} PASS");
            }
        }
    }
}
