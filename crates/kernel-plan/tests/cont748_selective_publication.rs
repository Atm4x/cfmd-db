use std::collections::BTreeMap;

use kernel_durability::{
    DurableMigrationComplement, DurableRevisionDescriptor, DurableRevisionStore,
    DurableTransactionOutcome, IdempotencyEpoch,
};
use kernel_model::Value;
use kernel_plan::{
    DurableRuntime, LayoutBinding, NativeRelation, PhysicalStore, RuntimeDurabilityBackend,
    RuntimeRevisionBundle, RuntimeStorageOptions, publish_selective_migration_retention748,
};
use kernel_types::{ClientTransactionId, RevisionId, SchemaRevisionId, SemanticId};

#[derive(Clone, Copy)]
enum MaintainedScanFixture758 {
    None,
    SetScan,
    SetForest,
    SetPredicateForest,
    BagScan,
    BagPredicate,
    BagUnion,
}

#[test]
fn cont765_historical_union_bag_survives_atomic_mixed_cut_and_runtime_open() {
    for expired_count in [1_u64, 2] {
        for profile in 0..3 {
            let path = std::env::temp_dir().join(format!(
                "cfmd-cont765-union-published-{expired_count}-{profile}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos(),
            ));
            let encryption = if profile == 2 {
                kernel_durability::StorageEncryption::aes256_gcm_siv(
                    kernel_durability::StorageEncryptionKey::try_new([0x75; 32]).unwrap(),
                )
            } else {
                kernel_durability::StorageEncryption::None
            };
            let (head, registry, _, txids, expired_markers, _) =
                seed_mixed_retention_case_with_set_scan757(
                    &path,
                    expired_count,
                    (profile != 0).then_some(&encryption),
                    false,
                    false,
                    false,
                    MaintainedScanFixture758::BagUnion,
                );
            let open = || {
                if profile == 0 {
                    DurableRevisionStore::open(&path)
                } else {
                    DurableRevisionStore::open_single_file_with_encryption(&path, &encryption)
                }
            };
            let (mut store, _) = open().unwrap();
            let source = store.causal_output_checkpoint416().unwrap().clone();
            let old_generation = store.generation();
            let source_physical = store.exact_physical_checkpoint188().unwrap().clone();
            let candidate = kernel_plan::certify_selective_boundary_checkpoint_candidate740(
                &mut store, &head, 10,
            )
            .unwrap();
            let boundary = kernel_durability::decode_revision_checkpoint_candidate740(
                &candidate.canonical_checkpoint,
                &candidate.semantic_registry,
            )
            .unwrap();
            let capsule = store
                .issue_boundary_normalized_generation_capsule747(
                    &head,
                    10,
                    &boundary,
                    &candidate.physical_checkpoint,
                )
                .unwrap();
            let final_physical = kernel_durability::DurablePhysicalCheckpointImage {
                revision: head.id(),
                schema_revision: head.semantic_revision().schema,
                relations: candidate
                    .retained_suffix
                    .committed()
                    .last()
                    .unwrap()
                    .descriptor
                    .physical_transition
                    .as_ref()
                    .unwrap()
                    .relations
                    .to_vec(),
            };
            assert!(
                store
                    .publish_verified_mixed_retention748(
                        &head,
                        10,
                        &boundary,
                        &candidate.physical_checkpoint,
                        &final_physical,
                        &capsule,
                    )
                    .is_err()
            );
            assert_eq!(store.generation(), old_generation);
            publish_selective_migration_retention748(&mut store, &head, 10).unwrap();
            assert!(store.generation() > old_generation);
            let published = store.causal_output_checkpoint416().unwrap().clone();
            assert_ne!(published, source);
            assert_eq!(published.revision, head.id());
            published
                .certify_rowfree_bag_union765(
                    &final_physical,
                    store.materialization_specs(),
                    head.semantic_context(),
                    &registry,
                )
                .unwrap();
            assert_ne!(source_physical.revision, final_physical.revision);
            store.compact_obsolete_generations().unwrap();
            drop(store);
            for _ in 0..2 {
                let (reopened, scan) = open().unwrap();
                assert_eq!(scan.durable_revision(), head.id());
                assert_eq!(reopened.checkpoint_revision().unwrap(), &head);
                assert_eq!(reopened.causal_output_checkpoint416(), Some(&published));
                assert_eq!(
                    reopened.transaction_outcome_at(IdempotencyEpoch::ZERO, txids[0]),
                    DurableTransactionOutcome::RetryHistoryExpired
                );
                assert_eq!(
                    reopened.transaction_outcome_at(IdempotencyEpoch::ZERO, *txids.last().unwrap()),
                    DurableTransactionOutcome::Committed {
                        target_revision: head.id()
                    }
                );
            }
            let runtime = if profile == 0 {
                DurableRuntime::open(&path).unwrap()
            } else {
                DurableRuntime::open_with_storage_options(
                    &path,
                    &RuntimeStorageOptions::new(RuntimeDurabilityBackend::SingleFile)
                        .with_encryption(encryption.clone()),
                )
                .unwrap()
            };
            let snapshot = runtime.snapshot().unwrap();
            let materialized = snapshot
                .materialization(kernel_types::MaterializationId::new(99_975))
                .unwrap();
            let output = materialized
                .output_value(head.semantic_context(), &registry)
                .unwrap();
            assert_eq!(
                output.rows(),
                &[
                    vec![Value::I64(1)],
                    vec![Value::I64(2)],
                    vec![Value::I64(2)],
                    vec![Value::I64(11)],
                    vec![Value::I64(12)],
                ]
            );
            drop(snapshot);
            drop(runtime);
            let files = if profile == 0 {
                let contents = std::fs::read_dir(&path)
                    .unwrap()
                    .filter_map(Result::ok)
                    .filter(|entry| entry.path().is_file())
                    .map(|entry| std::fs::read(entry.path()).unwrap())
                    .collect::<Vec<_>>();
                std::fs::remove_dir_all(path).unwrap();
                contents
            } else {
                let contents = vec![std::fs::read(&path).unwrap()];
                std::fs::remove_file(path).unwrap();
                contents
            };
            for bytes in files {
                for marker in expired_markers.iter().take(expired_count as usize) {
                    assert!(
                        !bytes
                            .windows(marker.len())
                            .any(|window| window == marker.as_bytes())
                    );
                }
            }
        }
    }
}

#[test]
fn cont765_historical_union_415_candidate_rebind_preserves_source_chronology() {
    use sha2::Digest;
    for expired_count in [1_u64, 2] {
        for profile in 0..3 {
            let path = std::env::temp_dir().join(format!(
                "cfmd-cont765-union-causal-{expired_count}-{profile}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos(),
            ));
            let encryption = if profile == 2 {
                kernel_durability::StorageEncryption::aes256_gcm_siv(
                    kernel_durability::StorageEncryptionKey::try_new([0x75; 32]).unwrap(),
                )
            } else {
                kernel_durability::StorageEncryption::None
            };
            let (head, registry, _, _txids, _, _) = seed_mixed_retention_case_with_set_scan757(
                &path,
                expired_count,
                (profile != 0).then_some(&encryption),
                false,
                false,
                false,
                MaintainedScanFixture758::BagUnion,
            );
            let open = || {
                if profile == 0 {
                    DurableRevisionStore::open(&path)
                } else {
                    DurableRevisionStore::open_single_file_with_encryption(&path, &encryption)
                }
            };
            let (mut store, scan) = open().unwrap();
            let last_effect = scan
                .committed()
                .last()
                .unwrap()
                .descriptor
                .revision_effect_id
                .unwrap();
            let verified_native = kernel_plan::certify_historical_bag_union_causal_candidate765(
                &mut store,
                &head,
                last_effect,
            )
            .unwrap();
            let old = store.causal_output_checkpoint416().unwrap().clone();
            let original_physical = store.exact_physical_checkpoint188().unwrap().clone();
            let original_revision = store.checkpoint_revision().unwrap();
            let first_context = original_revision.semantic_context();
            let specs = store.materialization_specs().to_vec();
            old.certify_rowfree_bag_union765(&original_physical, &specs, first_context, &registry)
                .unwrap();
            let last = scan.committed().last().unwrap();
            let final_physical = kernel_durability::DurablePhysicalCheckpointImage {
                revision: head.id(),
                schema_revision: head.semantic_revision().schema,
                relations: last
                    .descriptor
                    .physical_transition
                    .as_ref()
                    .unwrap()
                    .relations
                    .to_vec(),
            };
            let candidate = old
                .candidate_rebind_rowfree_bag_union765(
                    &original_physical,
                    &final_physical,
                    &specs,
                    first_context,
                    head.semantic_context(),
                    &registry,
                )
                .unwrap();
            candidate
                .certify_rowfree_bag_union765(
                    &final_physical,
                    &specs,
                    head.semantic_context(),
                    &registry,
                )
                .unwrap();
            assert_eq!(verified_native, candidate);
            assert_eq!(candidate.revision, head.id());
            assert_ne!(candidate.physical_digest, old.physical_digest);
            assert_eq!(candidate.images.len(), old.images.len());
            for (before, after) in old.images.iter().zip(&candidate.images) {
                let left = &before.bytes;
                let right = &after.bytes;
                assert_eq!(left.len(), right.len());
                for (event, rebound) in left[80..left.len() - 32]
                    .chunks_exact(49)
                    .zip(right[80..right.len() - 32].chunks_exact(49))
                {
                    assert_eq!(&event[0..24], &rebound[0..24]);
                    assert_eq!(&event[32..49], &rebound[32..49]);
                }
            }
            let mut tampered = old.clone();
            tampered.images[0].bytes[80 + 40] ^= 1;
            assert!(
                tampered
                    .certify_rowfree_bag_union765(
                        &original_physical,
                        &specs,
                        first_context,
                        &registry,
                    )
                    .is_err()
            );
            let mut forged_order = old.clone();
            let bytes = &mut forged_order.images[0].bytes;
            let start = 80;
            if bytes.len() >= 112 + 2 * 49 {
                let (a, b) = bytes[start..start + 98].split_at_mut(49);
                a.swap_with_slice(b);
                let result_type = specs[0].query.typecheck(first_context, &registry).unwrap();
                let binding = format!("{:?}", (&specs[0].query, &result_type));
                let mut h = sha2::Sha256::new();
                h.update(b"CFMD/causal-order-checkpoint/1123/v1");
                h.update(kernel_durability::DurableCausalCheckpoint416::domain416(
                    &original_physical,
                ));
                h.update(specs[0].id.raw().to_le_bytes());
                h.update(old.revision.raw().to_le_bytes());
                h.update(&bytes[32..40]);
                h.update((binding.len() as u64).to_le_bytes());
                h.update(binding.as_bytes());
                h.update(&bytes[72..80]);
                h.update(&bytes[80..bytes.len() - 32]);
                let digest: [u8; 32] = h.finalize().into();
                let end = bytes.len();
                bytes[end - 32..].copy_from_slice(&digest);
                assert!(
                    forged_order
                        .certify_rowfree_bag_union765(
                            &original_physical,
                            &specs,
                            first_context,
                            &registry,
                        )
                        .is_err()
                );
            }
            let mut head_drift = final_physical.clone();
            {
                let mut bytes = head_drift.relations[0].bytes.to_vec().unwrap();
                bytes.push(0x55);
                head_drift.relations[0].bytes = bytes.into();
            }
            assert!(
                old.candidate_rebind_rowfree_bag_union765(
                    &original_physical,
                    &head_drift,
                    &specs,
                    first_context,
                    head.semantic_context(),
                    &registry,
                )
                .is_err()
            );
            let mut forged_identity = old.clone();
            let bytes = &mut forged_identity.images[0].bytes;
            if bytes.len() >= 112 + 2 * 49 {
                let copied = bytes[80 + 8..80 + 48].to_vec();
                bytes[80 + 49 + 8..80 + 49 + 48].copy_from_slice(&copied);
                let result_type = specs[0].query.typecheck(first_context, &registry).unwrap();
                let binding = format!("{:?}", (&specs[0].query, &result_type));
                let mut h = sha2::Sha256::new();
                h.update(b"CFMD/causal-order-checkpoint/1123/v1");
                h.update(kernel_durability::DurableCausalCheckpoint416::domain416(
                    &original_physical,
                ));
                h.update(specs[0].id.raw().to_le_bytes());
                h.update(old.revision.raw().to_le_bytes());
                h.update(&bytes[32..40]);
                h.update((binding.len() as u64).to_le_bytes());
                h.update(binding.as_bytes());
                h.update(&bytes[72..80]);
                h.update(&bytes[80..bytes.len() - 32]);
                let digest: [u8; 32] = h.finalize().into();
                let end = bytes.len();
                bytes[end - 32..].copy_from_slice(&digest);
                assert!(
                    forged_identity
                        .certify_rowfree_bag_union765(
                            &original_physical,
                            &specs,
                            first_context,
                            &registry,
                        )
                        .is_err()
                );
            }
            assert_eq!(store.causal_output_checkpoint416().unwrap(), &old);
            drop(store);
            if profile == 0 {
                std::fs::remove_dir_all(path).unwrap();
            } else {
                std::fs::remove_file(path).unwrap();
            }
        }
    }
}

#[test]
fn cont759_extensional_set_predicate_forest_publishes_without_causal_output_images() {
    for expired_count in [1_u64, 2] {
        for profile in 0..3 {
            let path = std::env::temp_dir().join(format!(
                "cfmd-cont759-set-predicate-{expired_count}-{profile}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos(),
            ));
            let encryption = if profile == 2 {
                kernel_durability::StorageEncryption::aes256_gcm_siv(
                    kernel_durability::StorageEncryptionKey::try_new([0x75; 32]).unwrap(),
                )
            } else {
                kernel_durability::StorageEncryption::None
            };
            let (head, registry, _, txids, markers, _) = seed_mixed_retention_case_with_set_scan757(
                &path,
                expired_count,
                (profile != 0).then_some(&encryption),
                false,
                false,
                false,
                MaintainedScanFixture758::SetPredicateForest,
            );
            let open = || {
                if profile == 0 {
                    DurableRevisionStore::open(&path)
                } else {
                    DurableRevisionStore::open_single_file_with_encryption(&path, &encryption)
                }
            };
            let (mut store, _) = open().unwrap();
            let specs = store.materialization_specs().to_vec();
            assert_eq!(specs.len(), 3);
            for (spec, expected) in specs.iter().zip([2_i64, 2, 12]) {
                assert_eq!(
                    kernel_durability::DurableCausalCheckpoint416::requires_output_image_for_query416(
                        &spec.query, head.semantic_context(),
                    ), false,
                );
                assert!(matches!(
                    spec.query
                        .typecheck(head.semantic_context(), &registry)
                        .unwrap()
                        .semantics,
                    kernel_schema::RelationSemantics::Set { .. }
                ));
                assert_eq!(
                    spec.query
                        .evaluate(&head.state().model, head.semantic_context(), &registry)
                        .unwrap()
                        .rows(),
                    &[vec![Value::I64(expected)]],
                );
            }
            assert!(store.causal_output_checkpoint416().is_none());
            publish_selective_migration_retention748(&mut store, &head, 10).unwrap();
            store.compact_obsolete_generations().unwrap();
            drop(store);
            for _ in 0..2 {
                let (reopened, scan) = open().unwrap();
                assert_eq!(scan.durable_revision(), head.id());
                assert_eq!(reopened.checkpoint_revision().unwrap(), &head);
                assert_eq!(reopened.materialization_specs(), specs.as_slice());
                assert!(reopened.causal_output_checkpoint416().is_none());
                assert_eq!(
                    reopened
                        .revision_effect_ideal(head.id())
                        .unwrap()
                        .unwrap()
                        .events()
                        .len(),
                    1
                );
                assert_eq!(
                    reopened.transaction_outcome_at(IdempotencyEpoch::ZERO, txids[0]),
                    DurableTransactionOutcome::RetryHistoryExpired
                );
                assert_eq!(
                    reopened.transaction_outcome_at(IdempotencyEpoch::ZERO, *txids.last().unwrap()),
                    DurableTransactionOutcome::Committed {
                        target_revision: head.id()
                    }
                );
            }
            let contents = if profile == 0 {
                let contents = std::fs::read_dir(&path)
                    .unwrap()
                    .filter_map(Result::ok)
                    .filter(|entry| entry.path().is_file())
                    .map(|entry| std::fs::read(entry.path()).unwrap())
                    .collect::<Vec<_>>();
                std::fs::remove_dir_all(&path).unwrap();
                contents
            } else {
                let contents = vec![std::fs::read(&path).unwrap()];
                std::fs::remove_file(&path).unwrap();
                contents
            };
            for bytes in contents {
                for marker in markers.iter().take(expired_count as usize) {
                    assert!(
                        !bytes
                            .windows(marker.len())
                            .any(|window| window == marker.as_bytes())
                    );
                }
            }
        }
    }
}

#[test]
fn cont759_bag_predicate_must_not_bypass_causal_output_requirement() {
    for profile in 0..3 {
        let path = std::env::temp_dir().join(format!(
            "cfmd-cont759-bag-predicate-{profile}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
        ));
        let encryption = if profile == 2 {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x75; 32]).unwrap(),
            )
        } else {
            kernel_durability::StorageEncryption::None
        };
        let (head, _, _, txids, _, _) = seed_mixed_retention_case_with_set_scan757(
            &path,
            1,
            (profile != 0).then_some(&encryption),
            false,
            false,
            false,
            MaintainedScanFixture758::BagPredicate,
        );
        let open = || {
            if profile == 0 {
                DurableRevisionStore::open(&path)
            } else {
                DurableRevisionStore::open_single_file_with_encryption(&path, &encryption)
            }
        };
        let (mut store, _) = open().unwrap();
        assert_eq!(store.materialization_specs().len(), 1);
        assert!(
            kernel_durability::DurableCausalCheckpoint416::requires_output_image_for_query416(
                &store.materialization_specs()[0].query,
                head.semantic_context(),
            )
        );
        let generation = store.generation();
        assert!(publish_selective_migration_retention748(&mut store, &head, 10).is_err());
        assert_eq!(store.generation(), generation);
        drop(store);
        for _ in 0..2 {
            let (reopened, scan) = open().unwrap();
            assert_eq!(reopened.generation(), generation);
            assert_eq!(scan.durable_revision(), head.id());
            assert_eq!(
                reopened.transaction_outcome_at(IdempotencyEpoch::ZERO, txids[0]),
                DurableTransactionOutcome::Committed {
                    target_revision: RevisionId::new(head.id().raw() - 1),
                }
            );
        }
        if profile == 0 {
            std::fs::remove_dir_all(path).unwrap();
        } else {
            std::fs::remove_file(path).unwrap();
        }
    }
}

#[test]
fn cont758_head_owned_set_scan_forest_survives_mixed_cut() {
    let primary = SemanticId::new(99_941);
    let secondary = SemanticId::new(99_982);
    for expired_count in [1_u64, 2] {
        for profile in 0..3 {
            let path = std::env::temp_dir().join(format!(
                "cfmd-cont758-set-forest-{expired_count}-{profile}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos(),
            ));
            let encryption = if profile == 2 {
                kernel_durability::StorageEncryption::aes256_gcm_siv(
                    kernel_durability::StorageEncryptionKey::try_new([0x75; 32]).unwrap(),
                )
            } else {
                kernel_durability::StorageEncryption::None
            };
            let (head, _, _, txids, markers, _) = seed_mixed_retention_case_with_set_scan757(
                &path,
                expired_count,
                (profile != 0).then_some(&encryption),
                false,
                false,
                false,
                MaintainedScanFixture758::SetForest,
            );
            let open = || {
                if profile == 0 {
                    DurableRevisionStore::open(&path)
                } else {
                    DurableRevisionStore::open_single_file_with_encryption(&path, &encryption)
                }
            };
            let (mut store, _) = open().unwrap();
            let expected = [
                (kernel_types::MaterializationId::new(99_975), primary),
                (kernel_types::MaterializationId::new(99_976), primary),
                (kernel_types::MaterializationId::new(99_977), secondary),
            ];
            assert_eq!(store.materialization_specs().len(), expected.len());
            for ((id, relation), spec) in expected.iter().zip(store.materialization_specs()) {
                assert_eq!(spec.id, *id);
                assert_eq!(spec.query, kernel_query::RelExpr::Scan(*relation));
            }
            assert!(store.causal_output_checkpoint416().is_none());
            publish_selective_migration_retention748(&mut store, &head, 10).unwrap();
            store.compact_obsolete_generations().unwrap();
            drop(store);
            for _ in 0..2 {
                let (reopened, scan) = open().unwrap();
                assert_eq!(scan.durable_revision(), head.id());
                assert_eq!(reopened.checkpoint_revision().unwrap(), &head);
                assert_eq!(reopened.materialization_specs().len(), expected.len());
                for ((id, relation), spec) in expected.iter().zip(reopened.materialization_specs())
                {
                    assert_eq!(spec.id, *id);
                    assert_eq!(spec.query, kernel_query::RelExpr::Scan(*relation));
                }
                assert_eq!(
                    reopened
                        .revision_effect_ideal(head.id())
                        .unwrap()
                        .unwrap()
                        .events()
                        .len(),
                    1
                );
                assert_eq!(
                    reopened.transaction_outcome_at(IdempotencyEpoch::ZERO, txids[0]),
                    DurableTransactionOutcome::RetryHistoryExpired
                );
                assert_eq!(
                    reopened.transaction_outcome_at(IdempotencyEpoch::ZERO, *txids.last().unwrap()),
                    DurableTransactionOutcome::Committed {
                        target_revision: head.id()
                    }
                );
                assert_eq!(
                    head.state().model.relations.get(&primary).unwrap().to_vec(),
                    vec![
                        vec![Value::I64(1)],
                        vec![Value::I64(2)],
                        vec![Value::I64(3)]
                    ]
                );
                assert_eq!(
                    head.state()
                        .model
                        .relations
                        .get(&secondary)
                        .unwrap()
                        .to_vec(),
                    vec![vec![Value::I64(11)], vec![Value::I64(12)]]
                );
            }
            let remaining = if profile == 0 {
                let bytes = std::fs::read_dir(&path)
                    .unwrap()
                    .filter_map(Result::ok)
                    .filter(|f| f.path().is_file())
                    .map(|f| std::fs::read(f.path()).unwrap())
                    .collect::<Vec<_>>();
                std::fs::remove_dir_all(&path).unwrap();
                bytes
            } else {
                let bytes = vec![std::fs::read(&path).unwrap()];
                std::fs::remove_file(&path).unwrap();
                bytes
            };
            for bytes in remaining {
                for marker in markers.iter().take(expired_count as usize) {
                    assert!(
                        !bytes
                            .windows(marker.len())
                            .any(|window| window == marker.as_bytes())
                    );
                }
            }
        }
    }
}

#[test]
fn cont758_bag_predicate_cannot_use_b1_identity_retention_admission() {
    for profile in 0..3 {
        let path = std::env::temp_dir().join(format!(
            "cfmd-cont758-bag-owner-{profile}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
        ));
        let encryption = if profile == 2 {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x75; 32]).unwrap(),
            )
        } else {
            kernel_durability::StorageEncryption::None
        };
        let (head, _, _, txids, _, _) = seed_mixed_retention_case_with_set_scan757(
            &path,
            1,
            (profile != 0).then_some(&encryption),
            false,
            false,
            false,
            MaintainedScanFixture758::BagPredicate,
        );
        let open = || {
            if profile == 0 {
                DurableRevisionStore::open(&path)
            } else {
                DurableRevisionStore::open_single_file_with_encryption(&path, &encryption)
            }
        };
        let (mut store, _) = open().unwrap();
        assert_eq!(store.materialization_specs().len(), 1);
        assert!(
            kernel_durability::DurableCausalCheckpoint416::requires_output_image_for_query416(
                &store.materialization_specs()[0].query,
                head.semantic_context(),
            )
        );
        let before = store.generation();
        assert!(publish_selective_migration_retention748(&mut store, &head, 10).is_err());
        assert_eq!(store.generation(), before);
        assert_eq!(store.durable_head(), head.id());
        drop(store);
        for _ in 0..2 {
            let (reopened, scan) = open().unwrap();
            assert_eq!(reopened.generation(), before);
            assert_eq!(scan.durable_revision(), head.id());
            assert_eq!(reopened.materialization_specs().len(), 1);
            assert_eq!(
                reopened.transaction_outcome_at(IdempotencyEpoch::ZERO, txids[0]),
                DurableTransactionOutcome::Committed {
                    target_revision: RevisionId::new(head.id().raw() - 1),
                }
            );
        }
        if profile == 0 {
            std::fs::remove_dir_all(path).unwrap();
        } else {
            std::fs::remove_file(path).unwrap();
        }
    }
}

#[derive(Debug, Clone)]
struct Cont762SourceReader {
    revision: kernel_types::RevisionId,
    context: kernel_schema::SemanticContext,
    image: kernel_durability::DurablePhysicalCheckpointImage,
    occurrences: Vec<(kernel_types::StableRowHandle, Vec<Value>)>,
    tamper_handles_only: bool,
}

impl kernel_durability::SourceIssuedCheckpointRows for Cont762SourceReader {
    fn source_revision(&self) -> RevisionId {
        self.revision
    }
    fn semantic_context(&self) -> &kernel_schema::SemanticContext {
        &self.context
    }
    fn visit_occurrences(
        &self,
        _relation: SemanticId,
        visitor: &mut dyn FnMut(
            kernel_types::StableRowHandle,
            &[Value],
        ) -> Result<(), kernel_durability::DurabilityError>,
    ) -> Result<(), kernel_durability::DurabilityError> {
        for (handle, row) in &self.occurrences {
            visitor(*handle, row)?;
        }
        Ok(())
    }
    fn visit_handles(
        &self,
        _relation: SemanticId,
        visitor: &mut dyn FnMut(
            kernel_types::StableRowHandle,
        ) -> Result<(), kernel_durability::DurabilityError>,
    ) -> Result<(), kernel_durability::DurabilityError> {
        for (index, (handle, _)) in self.occurrences.iter().enumerate() {
            let mut actual = *handle;
            if index == 0 && self.tamper_handles_only {
                actual.generation += 1;
            }
            visitor(actual)?;
        }
        Ok(())
    }
    fn certify_physical_image762(
        &self,
        image: &kernel_durability::DurablePhysicalCheckpointImage,
    ) -> Result<(), kernel_durability::DurabilityError> {
        if &self.image != image {
            return Err(kernel_durability::DurabilityError::Protocol {
                offset: 0,
                reason: "negative test B1 native image mismatch",
            });
        }
        Ok(())
    }
}

#[test]
fn cont761_b1_identity_bag_scan_publishes_without_losing_occurrence_multiplicity() {
    for expired_count in [1_u64, 2] {
        for profile in 0..3 {
            let path = std::env::temp_dir().join(format!(
                "cfmd-cont761-b1-identity-{expired_count}-{profile}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos(),
            ));
            let encryption = if profile == 2 {
                kernel_durability::StorageEncryption::aes256_gcm_siv(
                    kernel_durability::StorageEncryptionKey::try_new([0x75; 32]).unwrap(),
                )
            } else {
                kernel_durability::StorageEncryption::None
            };
            let (head, registry, _, txids, expired_markers, _) =
                seed_mixed_retention_case_with_set_scan757(
                    &path,
                    expired_count,
                    (profile != 0).then_some(&encryption),
                    false,
                    false,
                    false,
                    MaintainedScanFixture758::BagScan,
                );
            let open = || {
                if profile == 0 {
                    DurableRevisionStore::open(&path)
                } else {
                    DurableRevisionStore::open_single_file_with_encryption(&path, &encryption)
                }
            };
            let (mut store, _) = open().unwrap();
            let source_causal = store.causal_output_checkpoint416().unwrap().clone();
            let source_physical = store.exact_physical_checkpoint188().unwrap();
            assert!(
                source_causal
                    .certify_b1_identity_checkpoint761(
                        source_physical,
                        store.materialization_specs(),
                        head.semantic_context(),
                        &registry,
                    )
                    .is_ok()
            );
            let source_causal_after_check762 = source_causal.clone();
            let mut forged = source_causal;
            assert!(forged.images[0].bytes.len() > 120);
            forged.images[0].bytes[112] ^= 1;
            assert!(
                forged
                    .certify_b1_identity_checkpoint761(
                        source_physical,
                        store.materialization_specs(),
                        head.semantic_context(),
                        &registry,
                    )
                    .is_err()
            );
            assert!(
                kernel_durability::DurableCausalCheckpoint416::requires_output_image_for_query416(
                    &store.materialization_specs()[0].query,
                    head.semantic_context(),
                )
            );
            // Correct caller-supplied artifacts alone are no longer a valid B1
            // admission. The low-level publisher must observe the original and
            // head native readers at its own prepublication boundary.
            let candidate = kernel_plan::certify_selective_boundary_checkpoint_candidate740(
                &mut store, &head, 10,
            )
            .unwrap();
            let boundary = kernel_durability::decode_revision_checkpoint_candidate740(
                &candidate.canonical_checkpoint,
                &candidate.semantic_registry,
            )
            .unwrap();
            let capsule = store
                .issue_boundary_normalized_generation_capsule747(
                    &head,
                    10,
                    &boundary,
                    &candidate.physical_checkpoint,
                )
                .unwrap();
            let head_physical = kernel_durability::DurablePhysicalCheckpointImage {
                revision: head.id(),
                schema_revision: head.semantic_revision().schema,
                relations: candidate
                    .retained_suffix
                    .committed()
                    .last()
                    .unwrap()
                    .descriptor
                    .physical_transition
                    .as_ref()
                    .unwrap()
                    .relations
                    .to_vec(),
            };
            let generation = store.generation();
            assert!(
                store
                    .publish_verified_mixed_retention748(
                        &head,
                        10,
                        &boundary,
                        &candidate.physical_checkpoint,
                        &head_physical,
                        &capsule,
                    )
                    .is_err()
            );
            assert_eq!(store.generation(), generation);
            assert_eq!(
                store.causal_output_checkpoint416().unwrap(),
                &source_causal_after_check762
            );

            let (_, original, _) = store
                .issue_retained_suffix_replay_inputs737(&head, 10)
                .unwrap();
            let events = &source_causal_after_check762.images[0].bytes;
            let body = &events[80..events.len() - 32];
            let rows = head
                .state()
                .model
                .relations
                .get(&SemanticId::new(99_941))
                .unwrap()
                .to_vec();
            let live = body
                .chunks_exact(49)
                .zip(rows)
                .map(|(event, row)| {
                    let slot = u64::from_le_bytes(event[32..40].try_into().unwrap());
                    let generation = u64::from_le_bytes(event[40..48].try_into().unwrap());
                    (
                        kernel_types::StableRowHandle {
                            slot: usize::try_from(slot).unwrap(),
                            generation,
                        },
                        row,
                    )
                })
                .collect::<Vec<_>>();
            assert_eq!(live.len(), 3);
            let source = Cont762SourceReader {
                revision: original.checkpoint().id(),
                context: original.checkpoint().semantic_context().clone(),
                image: original.exact_physical_checkpoint721().unwrap().clone(),
                occurrences: live.clone(),
                tamper_handles_only: false,
            };
            let target = Cont762SourceReader {
                revision: head.id(),
                context: head.semantic_context().clone(),
                image: head_physical.clone(),
                occurrences: live,
                tamper_handles_only: false,
            };
            let reject = |store: &mut DurableRevisionStore,
                          source: &Cont762SourceReader,
                          target: &Cont762SourceReader| {
                assert!(
                    store
                        .publish_verified_mixed_retention_b1_source762(
                            &head,
                            10,
                            &boundary,
                            &candidate.physical_checkpoint,
                            &head_physical,
                            &capsule,
                            source,
                            target,
                        )
                        .is_err()
                );
                assert_eq!(store.generation(), generation);
                assert_eq!(
                    store.causal_output_checkpoint416().unwrap(),
                    &source_causal_after_check762
                );
            };
            let mut permuted = source.clone();
            permuted.occurrences.swap(0, 1);
            reject(&mut store, &permuted, &target);
            let mut changed_row = target.clone();
            changed_row.occurrences[2].1 = vec![Value::I64(3)];
            reject(&mut store, &source, &changed_row);
            let mut wrong_physical = source.clone();
            wrong_physical.image.revision = head.id();
            reject(&mut store, &wrong_physical, &target);
            let mut wrong_epoch = target.clone();
            wrong_epoch.revision = source.revision;
            reject(&mut store, &source, &wrong_epoch);
            let mut colluding_source = source.clone();
            let mut colluding_target = target.clone();
            colluding_source.occurrences[1].1 = vec![Value::I64(9_941)];
            colluding_target.occurrences[1].1 = vec![Value::I64(9_941)];
            reject(&mut store, &colluding_source, &colluding_target);
            let mut forged_handle_traversal = source.clone();
            forged_handle_traversal.tamper_handles_only = true;
            reject(&mut store, &forged_handle_traversal, &target);
            publish_selective_migration_retention748(&mut store, &head, 10).unwrap();
            store.compact_obsolete_generations().unwrap();
            drop(store);
            for _ in 0..2 {
                let (reopened, scan) = open().unwrap();
                assert_eq!(scan.durable_revision(), head.id());
                assert_eq!(reopened.checkpoint_revision().unwrap(), &head);
                assert_eq!(reopened.materialization_specs().len(), 1);
                assert!(reopened.causal_output_checkpoint416().is_none());
                assert_eq!(
                    reopened
                        .revision_effect_ideal(head.id())
                        .unwrap()
                        .unwrap()
                        .events()
                        .len(),
                    1
                );
                assert_eq!(
                    reopened.transaction_outcome_at(IdempotencyEpoch::ZERO, txids[0]),
                    DurableTransactionOutcome::RetryHistoryExpired
                );
                assert_eq!(
                    reopened.transaction_outcome_at(IdempotencyEpoch::ZERO, *txids.last().unwrap()),
                    DurableTransactionOutcome::Committed {
                        target_revision: head.id()
                    }
                );
                assert_eq!(
                    head.state()
                        .model
                        .relations
                        .get(&SemanticId::new(99_941))
                        .unwrap()
                        .to_vec(),
                    vec![
                        vec![Value::I64(1)],
                        vec![Value::I64(2)],
                        vec![Value::I64(2)]
                    ]
                );
            }
            // Reopen the actual runtime, not just the durable metadata: the
            // B1-derived Bag Scan must reconstruct duplicate occurrences.
            let restored_runtime = if profile == 0 {
                DurableRuntime::open(&path).unwrap()
            } else {
                DurableRuntime::open_with_storage_options(
                    &path,
                    &RuntimeStorageOptions::new(RuntimeDurabilityBackend::SingleFile)
                        .with_encryption(encryption.clone()),
                )
                .unwrap()
            };
            let snapshot = restored_runtime.snapshot().unwrap();
            let plan = snapshot
                .materialization(kernel_types::MaterializationId::new(99_975))
                .unwrap();
            let result = plan
                .output_value(head.semantic_context(), &registry)
                .unwrap();
            assert_eq!(
                result.rows(),
                &[
                    vec![Value::I64(1)],
                    vec![Value::I64(2)],
                    vec![Value::I64(2)],
                ]
            );
            drop(snapshot);
            drop(restored_runtime);
            let contents = if profile == 0 {
                let contents = std::fs::read_dir(&path)
                    .unwrap()
                    .filter_map(Result::ok)
                    .filter(|entry| entry.path().is_file())
                    .map(|entry| std::fs::read(entry.path()).unwrap())
                    .collect::<Vec<_>>();
                std::fs::remove_dir_all(&path).unwrap();
                contents
            } else {
                let bytes = vec![std::fs::read(&path).unwrap()];
                std::fs::remove_file(&path).unwrap();
                bytes
            };
            for bytes in contents {
                for marker in expired_markers.iter().take(expired_count as usize) {
                    assert!(!bytes.windows(marker.len()).any(|w| w == marker.as_bytes()));
                }
            }
        }
    }
}

#[cfg(all(unix, feature = "test-crash697"))]
#[test]
fn cont762_b1_identity_scan_selective_sigkill_all_seven_backends() {
    use std::os::unix::process::ExitStatusExt;
    use std::process::Command;
    use std::time::{Duration, Instant};

    for prefix in [1_u64, 2] {
        for profile in 0..3 {
            for point in 0_u8..7 {
                let path = std::env::temp_dir().join(format!(
                    "cfmd-cont762-b1-kill-{prefix}-{profile}-{point}-{}-{}",
                    std::process::id(),
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_nanos(),
                ));
                let encryption = if profile == 2 {
                    kernel_durability::StorageEncryption::aes256_gcm_siv(
                        kernel_durability::StorageEncryptionKey::try_new([0x75; 32]).unwrap(),
                    )
                } else {
                    kernel_durability::StorageEncryption::None
                };
                let (expected, registry, _, txids, markers, _) =
                    seed_mixed_retention_case_with_set_scan757(
                        &path,
                        prefix,
                        (profile != 0).then_some(&encryption),
                        false,
                        false,
                        false,
                        MaintainedScanFixture758::BagScan,
                    );
                let open = || {
                    if profile == 0 {
                        DurableRevisionStore::open(&path)
                    } else {
                        DurableRevisionStore::open_single_file_with_encryption(&path, &encryption)
                    }
                };
                let (initial, _) = open().unwrap();
                let generation = initial.generation();
                drop(initial);
                let marker = if profile == 0 {
                    path.join("cont762-ready")
                } else {
                    path.with_extension("cont762-ready")
                };
                let mut worker = Command::new(std::env::current_exe().unwrap())
                    .arg("--exact")
                    .arg("cont762_b1_identity_sigkill_worker")
                    .env("CFMD_CONT762_WORKER", "1")
                    .env("CFMD_CONT762_PATH", &path)
                    .env("CFMD_CONT762_MARKER", &marker)
                    .env("CFMD_CONT762_PROFILE", profile.to_string())
                    .env("CFMD_CONT762_POINT", point.to_string())
                    .spawn()
                    .unwrap();
                let deadline = Instant::now() + Duration::from_secs(30);
                while !marker.exists() {
                    if let Some(status) = worker.try_wait().unwrap() {
                        panic!("CONT762 worker ended before barrier {point}: {status}");
                    }
                    if Instant::now() >= deadline {
                        worker.kill().unwrap();
                        worker.wait().unwrap();
                        panic!("CONT762 worker missed barrier {point}");
                    }
                    std::thread::sleep(Duration::from_millis(5));
                }
                assert_eq!(std::fs::read_to_string(&marker).unwrap(), point.to_string());
                worker.kill().unwrap();
                assert_eq!(worker.wait().unwrap().signal(), Some(9));
                std::fs::remove_file(&marker).unwrap();
                let (mut recovered, scan) = open().unwrap();
                assert_eq!(scan.durable_revision(), expected.id());
                let published = recovered.generation() == generation + 1;
                assert!(published || recovered.generation() == generation);
                assert_eq!(
                    recovered
                        .revision_effect_ideal(expected.id())
                        .unwrap()
                        .unwrap()
                        .events()
                        .len(),
                    if published { 1 } else { prefix as usize + 1 }
                );
                assert_eq!(recovered.causal_output_checkpoint416().is_none(), published);
                assert_eq!(
                    recovered.transaction_outcome_at(IdempotencyEpoch::ZERO, txids[0]),
                    if published {
                        DurableTransactionOutcome::RetryHistoryExpired
                    } else {
                        DurableTransactionOutcome::Committed {
                            target_revision: RevisionId::new(expected.id().raw() - prefix),
                        }
                    }
                );
                if !published {
                    publish_selective_migration_retention748(&mut recovered, &expected, 10)
                        .unwrap();
                }
                recovered.compact_obsolete_generations().unwrap();
                drop(recovered);
                for _ in 0..2 {
                    let (reopened, scan) = open().unwrap();
                    assert_eq!(scan.durable_revision(), expected.id());
                    assert_eq!(reopened.checkpoint_revision().unwrap(), &expected);
                    assert!(reopened.causal_output_checkpoint416().is_none());
                    assert_eq!(
                        reopened
                            .revision_effect_ideal(expected.id())
                            .unwrap()
                            .unwrap()
                            .events()
                            .len(),
                        1
                    );
                    assert_eq!(
                        reopened.transaction_outcome_at(IdempotencyEpoch::ZERO, txids[0]),
                        DurableTransactionOutcome::RetryHistoryExpired
                    );
                    assert_eq!(
                        reopened
                            .transaction_outcome_at(IdempotencyEpoch::ZERO, *txids.last().unwrap()),
                        DurableTransactionOutcome::Committed {
                            target_revision: expected.id(),
                        }
                    );
                }
                let runtime = if profile == 0 {
                    DurableRuntime::open(&path).unwrap()
                } else {
                    DurableRuntime::open_with_storage_options(
                        &path,
                        &RuntimeStorageOptions::new(RuntimeDurabilityBackend::SingleFile)
                            .with_encryption(encryption.clone()),
                    )
                    .unwrap()
                };
                let snapshot = runtime.snapshot().unwrap();
                let value = snapshot
                    .materialization(kernel_types::MaterializationId::new(99_975))
                    .unwrap()
                    .output_value(expected.semantic_context(), &registry)
                    .unwrap();
                assert_eq!(
                    value.rows(),
                    &[
                        vec![Value::I64(1)],
                        vec![Value::I64(2)],
                        vec![Value::I64(2)]
                    ]
                );
                drop(snapshot);
                drop(runtime);
                let stored = if profile == 0 {
                    let blobs = std::fs::read_dir(&path)
                        .unwrap()
                        .filter_map(Result::ok)
                        .filter(|entry| entry.path().is_file())
                        .map(|entry| std::fs::read(entry.path()).unwrap())
                        .collect::<Vec<_>>();
                    std::fs::remove_dir_all(&path).unwrap();
                    blobs
                } else {
                    let bytes = vec![std::fs::read(&path).unwrap()];
                    std::fs::remove_file(&path).unwrap();
                    bytes
                };
                for blob in stored {
                    for old in markers.iter().take(prefix as usize) {
                        assert!(!blob.windows(old.len()).any(|slice| slice == old.as_bytes()));
                    }
                }
            }
        }
    }
}

#[cfg(all(unix, feature = "test-crash697"))]
#[test]
fn cont762_b1_identity_sigkill_worker() {
    if std::env::var_os("CFMD_CONT762_WORKER").is_none() {
        return;
    }
    let path = std::path::PathBuf::from(std::env::var_os("CFMD_CONT762_PATH").unwrap());
    let marker = std::path::PathBuf::from(std::env::var_os("CFMD_CONT762_MARKER").unwrap());
    let profile: usize = std::env::var("CFMD_CONT762_PROFILE")
        .unwrap()
        .parse()
        .unwrap();
    let point: u8 = std::env::var("CFMD_CONT762_POINT")
        .unwrap()
        .parse()
        .unwrap();
    let encryption = if profile == 2 {
        kernel_durability::StorageEncryption::aes256_gcm_siv(
            kernel_durability::StorageEncryptionKey::try_new([0x75; 32]).unwrap(),
        )
    } else {
        kernel_durability::StorageEncryption::None
    };
    let (mut store, scan) = if profile == 0 {
        DurableRevisionStore::open(&path)
    } else {
        DurableRevisionStore::open_single_file_with_encryption(&path, &encryption)
    }
    .unwrap();
    let head = kernel_plan::replay_durable_revisions(
        store.checkpoint_revision().unwrap(),
        &scan,
        store.semantic_registry(),
    )
    .unwrap();
    kernel_plan::test_publish_selective_migration_retention_crash762(
        &mut store, &head, 10, point, &marker,
    )
    .unwrap();
    panic!("CONT762 B1 crash marker was never reached");
}

#[cfg(all(unix, feature = "test-crash697"))]
#[test]
fn cont765_union_selective_sigkill_all_seven_backends() {
    use std::os::unix::process::ExitStatusExt;
    use std::process::Command;
    use std::time::{Duration, Instant};

    for prefix in [1_u64, 2] {
        for profile in 0..3 {
            for point in 0_u8..7 {
                let path = std::env::temp_dir().join(format!(
                    "cfmd-cont765-b1-kill-{prefix}-{profile}-{point}-{}-{}",
                    std::process::id(),
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_nanos(),
                ));
                let encryption = if profile == 2 {
                    kernel_durability::StorageEncryption::aes256_gcm_siv(
                        kernel_durability::StorageEncryptionKey::try_new([0x75; 32]).unwrap(),
                    )
                } else {
                    kernel_durability::StorageEncryption::None
                };
                let (expected, registry, _, txids, markers, _) =
                    seed_mixed_retention_case_with_set_scan757(
                        &path,
                        prefix,
                        (profile != 0).then_some(&encryption),
                        false,
                        false,
                        false,
                        MaintainedScanFixture758::BagUnion,
                    );
                let open = || {
                    if profile == 0 {
                        DurableRevisionStore::open(&path)
                    } else {
                        DurableRevisionStore::open_single_file_with_encryption(&path, &encryption)
                    }
                };
                let (initial, _) = open().unwrap();
                let generation = initial.generation();
                drop(initial);
                let marker = if profile == 0 {
                    path.join("cont765-ready")
                } else {
                    path.with_extension("cont765-ready")
                };
                let mut worker = Command::new(std::env::current_exe().unwrap())
                    .arg("--exact")
                    .arg("cont765_union_sigkill_worker")
                    .env("CFMD_CONT765_WORKER", "1")
                    .env("CFMD_CONT765_PATH", &path)
                    .env("CFMD_CONT765_MARKER", &marker)
                    .env("CFMD_CONT765_PROFILE", profile.to_string())
                    .env("CFMD_CONT765_POINT", point.to_string())
                    .spawn()
                    .unwrap();
                let deadline = Instant::now() + Duration::from_secs(30);
                while !marker.exists() {
                    if let Some(status) = worker.try_wait().unwrap() {
                        panic!("CONT765 worker ended before barrier {point}: {status}");
                    }
                    if Instant::now() >= deadline {
                        worker.kill().unwrap();
                        worker.wait().unwrap();
                        panic!("CONT765 worker missed barrier {point}");
                    }
                    std::thread::sleep(Duration::from_millis(5));
                }
                assert_eq!(std::fs::read_to_string(&marker).unwrap(), point.to_string());
                worker.kill().unwrap();
                assert_eq!(worker.wait().unwrap().signal(), Some(9));
                eprintln!(
                    "CONT765 SIGKILL confirmed prefix={prefix} profile={profile} point={point}"
                );
                std::fs::remove_file(&marker).unwrap();
                let (mut recovered, scan) = open().unwrap();
                assert_eq!(scan.durable_revision(), expected.id());
                let published = recovered.generation() == generation + 1;
                assert!(published || recovered.generation() == generation);
                assert_eq!(
                    recovered
                        .revision_effect_ideal(expected.id())
                        .unwrap()
                        .unwrap()
                        .events()
                        .len(),
                    if published { 1 } else { prefix as usize + 1 }
                );
                assert!(recovered.causal_output_checkpoint416().is_some());
                assert_eq!(
                    recovered.transaction_outcome_at(IdempotencyEpoch::ZERO, txids[0]),
                    if published {
                        DurableTransactionOutcome::RetryHistoryExpired
                    } else {
                        DurableTransactionOutcome::Committed {
                            target_revision: RevisionId::new(expected.id().raw() - prefix),
                        }
                    }
                );
                if !published {
                    publish_selective_migration_retention748(&mut recovered, &expected, 10)
                        .unwrap();
                }
                recovered.compact_obsolete_generations().unwrap();
                drop(recovered);
                for _ in 0..2 {
                    let (reopened, scan) = open().unwrap();
                    assert_eq!(scan.durable_revision(), expected.id());
                    assert_eq!(reopened.checkpoint_revision().unwrap(), &expected);
                    assert!(reopened.causal_output_checkpoint416().is_some());
                    assert_eq!(
                        reopened
                            .revision_effect_ideal(expected.id())
                            .unwrap()
                            .unwrap()
                            .events()
                            .len(),
                        1
                    );
                    assert_eq!(
                        reopened.transaction_outcome_at(IdempotencyEpoch::ZERO, txids[0]),
                        DurableTransactionOutcome::RetryHistoryExpired
                    );
                    assert_eq!(
                        reopened
                            .transaction_outcome_at(IdempotencyEpoch::ZERO, *txids.last().unwrap()),
                        DurableTransactionOutcome::Committed {
                            target_revision: expected.id(),
                        }
                    );
                }
                let runtime = if profile == 0 {
                    DurableRuntime::open(&path).unwrap()
                } else {
                    DurableRuntime::open_with_storage_options(
                        &path,
                        &RuntimeStorageOptions::new(RuntimeDurabilityBackend::SingleFile)
                            .with_encryption(encryption.clone()),
                    )
                    .unwrap()
                };
                let snapshot = runtime.snapshot().unwrap();
                let value = snapshot
                    .materialization(kernel_types::MaterializationId::new(99_975))
                    .unwrap()
                    .output_value(expected.semantic_context(), &registry)
                    .unwrap();
                assert_eq!(
                    value.rows(),
                    &[
                        vec![Value::I64(1)],
                        vec![Value::I64(2)],
                        vec![Value::I64(2)],
                        vec![Value::I64(11)],
                        vec![Value::I64(12)],
                    ]
                );
                drop(snapshot);
                drop(runtime);
                let stored = if profile == 0 {
                    let blobs = std::fs::read_dir(&path)
                        .unwrap()
                        .filter_map(Result::ok)
                        .filter(|entry| entry.path().is_file())
                        .map(|entry| std::fs::read(entry.path()).unwrap())
                        .collect::<Vec<_>>();
                    std::fs::remove_dir_all(&path).unwrap();
                    blobs
                } else {
                    let bytes = vec![std::fs::read(&path).unwrap()];
                    std::fs::remove_file(&path).unwrap();
                    bytes
                };
                for blob in stored {
                    for old in markers.iter().take(prefix as usize) {
                        assert!(!blob.windows(old.len()).any(|slice| slice == old.as_bytes()));
                    }
                }
            }
        }
    }
}

#[cfg(all(unix, feature = "test-crash697"))]
#[test]
fn cont765_union_sigkill_worker() {
    if std::env::var_os("CFMD_CONT765_WORKER").is_none() {
        return;
    }
    let path = std::path::PathBuf::from(std::env::var_os("CFMD_CONT765_PATH").unwrap());
    let marker = std::path::PathBuf::from(std::env::var_os("CFMD_CONT765_MARKER").unwrap());
    let profile: usize = std::env::var("CFMD_CONT765_PROFILE")
        .unwrap()
        .parse()
        .unwrap();
    let point: u8 = std::env::var("CFMD_CONT765_POINT")
        .unwrap()
        .parse()
        .unwrap();
    let encryption = if profile == 2 {
        kernel_durability::StorageEncryption::aes256_gcm_siv(
            kernel_durability::StorageEncryptionKey::try_new([0x75; 32]).unwrap(),
        )
    } else {
        kernel_durability::StorageEncryption::None
    };
    let (mut store, scan) = if profile == 0 {
        DurableRevisionStore::open(&path)
    } else {
        DurableRevisionStore::open_single_file_with_encryption(&path, &encryption)
    }
    .unwrap();
    let head = kernel_plan::replay_durable_revisions(
        store.checkpoint_revision().unwrap(),
        &scan,
        store.semantic_registry(),
    )
    .unwrap();
    kernel_plan::test_publish_selective_migration_retention_crash762(
        &mut store, &head, 10, point, &marker,
    )
    .unwrap();
    panic!("CONT765 B1 crash marker was never reached");
}

#[test]
fn cont757_head_only_set_scan_plan_survives_selective_publication() {
    let relation = SemanticId::new(99_941);
    let plan_id = kernel_types::MaterializationId::new(99_975);
    for expired_count in [1_u64, 2] {
        for profile in 0..3 {
            let path = std::env::temp_dir().join(format!(
                "cfmd-cont757-set-scan-{expired_count}-{profile}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos(),
            ));
            let encryption = if profile == 2 {
                kernel_durability::StorageEncryption::aes256_gcm_siv(
                    kernel_durability::StorageEncryptionKey::try_new([0x75; 32]).unwrap(),
                )
            } else {
                kernel_durability::StorageEncryption::None
            };
            let (head, _, _, txids, markers, _) = seed_mixed_retention_case_with_set_scan757(
                &path,
                expired_count,
                (profile != 0).then_some(&encryption),
                false,
                false,
                false,
                MaintainedScanFixture758::SetScan,
            );
            let open = || {
                if profile == 0 {
                    DurableRevisionStore::open(&path)
                } else {
                    DurableRevisionStore::open_single_file_with_encryption(&path, &encryption)
                }
            };
            let (mut store, _) = open().unwrap();
            assert_eq!(store.materialization_specs().len(), 1);
            assert_eq!(store.materialization_specs()[0].id, plan_id);
            assert_eq!(
                store.materialization_specs()[0].query,
                kernel_query::RelExpr::Scan(relation)
            );
            let receipt = publish_selective_migration_retention748(&mut store, &head, 10).unwrap();
            assert!(receipt.generation > 0);
            store.compact_obsolete_generations().unwrap();
            drop(store);
            for _ in 0..2 {
                let (recovered, scan) = open().unwrap();
                assert_eq!(scan.durable_revision(), head.id());
                assert_eq!(recovered.checkpoint_revision().unwrap(), &head);
                assert_eq!(recovered.materialization_specs().len(), 1);
                assert_eq!(recovered.materialization_specs()[0].id, plan_id);
                assert_eq!(
                    recovered.materialization_specs()[0].query,
                    kernel_query::RelExpr::Scan(relation)
                );
                let ideal = recovered.revision_effect_ideal(head.id()).unwrap().unwrap();
                assert_eq!(ideal.events().len(), 1);
                assert_eq!(
                    recovered.transaction_outcome_at(IdempotencyEpoch::ZERO, txids[0]),
                    DurableTransactionOutcome::RetryHistoryExpired
                );
                assert_eq!(
                    recovered
                        .transaction_outcome_at(IdempotencyEpoch::ZERO, *txids.last().unwrap()),
                    DurableTransactionOutcome::Committed {
                        target_revision: head.id()
                    }
                );
                assert_eq!(
                    head.state()
                        .model
                        .relations
                        .get(&relation)
                        .unwrap()
                        .to_vec(),
                    vec![
                        vec![Value::I64(1)],
                        vec![Value::I64(2)],
                        vec![Value::I64(3)]
                    ]
                );
            }
            if profile == 0 {
                for file in std::fs::read_dir(&path).unwrap().filter_map(Result::ok) {
                    if file.path().is_file() {
                        let bytes = std::fs::read(file.path()).unwrap();
                        for marker in markers.iter().take(expired_count as usize) {
                            assert!(
                                !bytes
                                    .windows(marker.len())
                                    .any(|window| window == marker.as_bytes())
                            );
                        }
                    }
                }
                std::fs::remove_dir_all(&path).unwrap();
            } else {
                let bytes = std::fs::read(&path).unwrap();
                for marker in markers.iter().take(expired_count as usize) {
                    assert!(
                        !bytes
                            .windows(marker.len())
                            .any(|window| window == marker.as_bytes())
                    );
                }
                std::fs::remove_file(&path).unwrap();
            }
        }
    }
}

#[test]
fn cont748_single_expired_forever_publishes_with_cold_recovery() {
    run_mixed_retention_case(1);
}

#[test]
fn cont748_two_expired_forever_publishes_without_resurrecting_old_sources() {
    run_mixed_retention_case(2);
}

#[test]
fn cont753_retained_nonlocal_query_distinct_publishes_all_storage_profiles() {
    for expired_count in [1_u64, 2] {
        for profile in 0..3 {
            let path = std::env::temp_dir().join(format!(
                "cfmd-cont753-query-{expired_count}-{profile}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos(),
            ));
            let encryption = if profile == 2 {
                kernel_durability::StorageEncryption::aes256_gcm_siv(
                    kernel_durability::StorageEncryptionKey::try_new([0x75; 32]).unwrap(),
                )
            } else {
                kernel_durability::StorageEncryption::None
            };
            let (expected, _, _, txids, markers, base) = seed_mixed_retention_case_with_rewrite753(
                &path,
                expired_count,
                (profile != 0).then_some(&encryption),
                false,
                true,
            );
            let relation = SemanticId::new(99_941);
            assert_eq!(
                expected
                    .state()
                    .model
                    .relations
                    .get(&relation)
                    .unwrap()
                    .to_vec(),
                vec![vec![Value::I64(1)], vec![Value::I64(2)]]
            );
            let open = || {
                if profile == 0 {
                    DurableRevisionStore::open(&path)
                } else {
                    DurableRevisionStore::open_single_file_with_encryption(&path, &encryption)
                }
            };
            let (mut store, _) = open().unwrap();
            let candidate = kernel_plan::certify_selective_boundary_checkpoint_candidate740(
                &mut store, &expected, 10,
            )
            .unwrap();
            let boundary = kernel_durability::decode_revision_checkpoint_candidate740(
                &candidate.canonical_checkpoint,
                &candidate.semantic_registry,
            )
            .unwrap();
            assert_eq!(
                boundary
                    .state()
                    .model
                    .relations
                    .get(&relation)
                    .unwrap()
                    .to_vec(),
                vec![
                    vec![Value::I64(1)],
                    vec![Value::I64(2)],
                    vec![Value::I64(2)]
                ]
            );
            let original_capsule = store.issue_historical_generation_capsule660().unwrap();
            assert_eq!(
                store
                    .certify_query_source_archive722(&original_capsule)
                    .unwrap(),
                1
            );
            let generation = store.generation();
            let mut forged_state = boundary.state().clone();
            forged_state.model.relations.insert(
                relation,
                vec![
                    vec![Value::I64(1)],
                    vec![Value::I64(1)],
                    vec![Value::I64(2)],
                ],
            );
            let forged_boundary = kernel_revision::Revision::build(
                boundary.id(),
                boundary.semantic_context(),
                &candidate.semantic_registry,
                forged_state,
            )
            .unwrap();
            let normalized = store
                .issue_boundary_normalized_generation_capsule747(
                    &expected,
                    10,
                    &boundary,
                    &candidate.physical_checkpoint,
                )
                .unwrap();
            let head_physical = kernel_durability::DurablePhysicalCheckpointImage {
                revision: expected.id(),
                schema_revision: expected.semantic_revision().schema,
                relations: candidate
                    .retained_suffix
                    .committed()
                    .last()
                    .unwrap()
                    .descriptor
                    .physical_transition
                    .as_ref()
                    .unwrap()
                    .relations
                    .to_vec(),
            };
            assert!(
                store
                    .publish_verified_mixed_retention748(
                        &expected,
                        10,
                        &forged_boundary,
                        &candidate.physical_checkpoint,
                        &head_physical,
                        &normalized,
                    )
                    .is_err()
            );
            assert_eq!(store.generation(), generation);
            let receipt =
                publish_selective_migration_retention748(&mut store, &expected, 10).unwrap();
            assert_eq!(receipt.generation, generation + 1);
            assert_eq!(
                store.causal_coverage_root(),
                RevisionId::new(base + expired_count)
            );
            store.compact_obsolete_generations().unwrap();
            drop(store);
            for _ in 0..2 {
                let (mut reopened, scan) = open().unwrap();
                assert_eq!(scan.durable_revision(), expected.id());
                assert_eq!(reopened.checkpoint_revision().unwrap(), &expected);
                assert_eq!(
                    reopened
                        .revision_effect_ideal(expected.id())
                        .unwrap()
                        .unwrap()
                        .events()
                        .len(),
                    1
                );
                let effect = *reopened
                    .revision_effect_ideal(expected.id())
                    .unwrap()
                    .unwrap()
                    .events()
                    .keys()
                    .next()
                    .unwrap();
                let material = reopened.historical_epoch_material(effect).unwrap().unwrap();
                assert_eq!(
                    material
                        .checkpoint()
                        .state()
                        .model
                        .relations
                        .get(&relation)
                        .unwrap()
                        .to_vec(),
                    vec![
                        vec![Value::I64(1)],
                        vec![Value::I64(2)],
                        vec![Value::I64(2)],
                    ]
                );
                assert!(material.exact_physical_checkpoint721().is_some());
                assert_eq!(
                    kernel_plan::replay_durable_revisions(
                        material.checkpoint(),
                        material.recovery_scan(),
                        material.semantic_registry(),
                    )
                    .unwrap(),
                    expected
                );
                assert_eq!(
                    reopened.transaction_outcome_at(IdempotencyEpoch::ZERO, txids[0]),
                    DurableTransactionOutcome::RetryHistoryExpired
                );
                assert_eq!(
                    reopened.transaction_outcome_at(IdempotencyEpoch::ZERO, *txids.last().unwrap()),
                    DurableTransactionOutcome::Committed {
                        target_revision: expected.id()
                    }
                );
            }
            if profile == 0 {
                for file in std::fs::read_dir(&path).unwrap().filter_map(Result::ok) {
                    if file.path().is_file() {
                        let bytes = std::fs::read(file.path()).unwrap();
                        for marker in markers.iter().take(expired_count as usize) {
                            assert!(
                                !bytes
                                    .windows(marker.len())
                                    .any(|window| window == marker.as_bytes())
                            );
                        }
                    }
                }
                std::fs::remove_dir_all(path).unwrap();
            } else {
                let bytes = std::fs::read(&path).unwrap();
                for marker in markers.iter().take(expired_count as usize) {
                    assert!(
                        !bytes
                            .windows(marker.len())
                            .any(|window| window == marker.as_bytes())
                    );
                }
                std::fs::remove_file(path).unwrap();
            }
        }
    }
}

#[test]
fn cont751_retained_row_local_value_transform_publishes_all_storage_profiles() {
    for profile in 0..3 {
        let path = std::env::temp_dir().join(format!(
            "cfmd-cont751-row-local-{profile}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
        ));
        let encryption = if profile == 2 {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x75; 32]).unwrap(),
            )
        } else {
            kernel_durability::StorageEncryption::None
        };
        let (expected, _, _, txids, markers, base) = seed_mixed_retention_case_with_rewrite751(
            &path,
            1,
            (profile != 0).then_some(&encryption),
            true,
        );
        assert_eq!(
            expected
                .state()
                .model
                .relations
                .get(&SemanticId::new(99_941))
                .unwrap()
                .to_vec(),
            vec![
                vec![Value::F64Bits(1.0_f64.to_bits())],
                vec![Value::F64Bits(2.0_f64.to_bits())],
                vec![Value::F64Bits(2.0_f64.to_bits())],
                vec![Value::F64Bits(9_007_199_254_740_992_f64.to_bits())],
                vec![Value::F64Bits(9_007_199_254_740_992_f64.to_bits())],
            ]
        );
        let open = || {
            if profile == 0 {
                DurableRevisionStore::open(&path)
            } else {
                DurableRevisionStore::open_single_file_with_encryption(&path, &encryption)
            }
        };
        let (mut store, scan) = open().unwrap();
        assert_eq!(scan.durable_revision(), expected.id());
        let original_gen = store.generation();
        let candidate = kernel_plan::certify_selective_boundary_checkpoint_candidate740(
            &mut store, &expected, 10,
        )
        .unwrap();
        let boundary = kernel_durability::decode_revision_checkpoint_candidate740(
            &candidate.canonical_checkpoint,
            &candidate.semantic_registry,
        )
        .unwrap();
        assert_ne!(boundary.state(), expected.state());
        let source_rows = boundary
            .state()
            .model
            .relations
            .get(&SemanticId::new(99_941))
            .unwrap()
            .to_vec();
        assert_eq!(source_rows[3], vec![Value::I64(9_007_199_254_740_992)]);
        assert_eq!(source_rows[4], vec![Value::I64(9_007_199_254_740_993)]);
        let forged = kernel_revision::Revision::build(
            boundary.id(),
            boundary.semantic_context(),
            &candidate.semantic_registry,
            expected.state().clone(),
        );
        assert!(forged.is_err());
        let mut alias_state = boundary.state().clone();
        alias_state.model.relations.insert(
            SemanticId::new(99_941),
            vec![
                vec![Value::I64(1)],
                vec![Value::I64(2)],
                vec![Value::I64(2)],
                vec![Value::I64(9_007_199_254_740_992)],
                vec![Value::I64(9_007_199_254_740_992)],
            ],
        );
        let alias_boundary = kernel_revision::Revision::build(
            boundary.id(),
            boundary.semantic_context(),
            &candidate.semantic_registry,
            alias_state,
        )
        .unwrap();
        assert_ne!(alias_boundary, boundary);
        let original_generation = store.generation();
        let capsule = store
            .issue_boundary_normalized_generation_capsule747(
                &expected,
                10,
                &boundary,
                &candidate.physical_checkpoint,
            )
            .unwrap();
        let head_physical = kernel_durability::DurablePhysicalCheckpointImage {
            revision: expected.id(),
            schema_revision: expected.semantic_revision().schema,
            relations: candidate
                .retained_suffix
                .committed()
                .last()
                .unwrap()
                .descriptor
                .physical_transition
                .as_ref()
                .unwrap()
                .relations
                .to_vec(),
        };
        assert!(
            store
                .publish_verified_mixed_retention748(
                    &expected,
                    10,
                    &alias_boundary,
                    &candidate.physical_checkpoint,
                    &head_physical,
                    &capsule,
                )
                .is_err()
        );
        assert_eq!(store.generation(), original_generation);
        let receipt = publish_selective_migration_retention748(&mut store, &expected, 10).unwrap();
        assert_eq!(receipt.generation, original_gen + 1);
        assert_eq!(store.causal_coverage_root(), RevisionId::new(base + 1));
        store.compact_obsolete_generations().unwrap();
        drop(store);
        for _ in 0..2 {
            let (mut reopened, scan) = open().unwrap();
            assert_eq!(scan.durable_revision(), expected.id());
            assert_eq!(reopened.checkpoint_revision().unwrap(), &expected);
            let ideal = reopened
                .revision_effect_ideal(expected.id())
                .unwrap()
                .unwrap();
            assert_eq!(ideal.events().len(), 1);
            let id = *ideal.events().keys().next().unwrap();
            let historical = reopened.historical_epoch_material(id).unwrap().unwrap();
            assert_eq!(
                kernel_plan::replay_durable_revisions(
                    historical.checkpoint(),
                    historical.recovery_scan(),
                    historical.semantic_registry(),
                )
                .unwrap(),
                expected
            );
            assert!(historical.exact_physical_checkpoint721().is_some());
            assert_eq!(
                reopened.transaction_outcome_at(IdempotencyEpoch::ZERO, txids[0]),
                DurableTransactionOutcome::RetryHistoryExpired
            );
            assert_eq!(
                reopened.transaction_outcome_at(IdempotencyEpoch::ZERO, *txids.last().unwrap()),
                DurableTransactionOutcome::Committed {
                    target_revision: expected.id()
                }
            );
        }
        if profile == 0 {
            for entry in std::fs::read_dir(&path).unwrap().filter_map(Result::ok) {
                if entry.path().is_file() {
                    let bytes = std::fs::read(entry.path()).unwrap();
                    assert!(
                        !bytes
                            .windows(markers[0].len())
                            .any(|window| window == markers[0].as_bytes())
                    );
                }
            }
            std::fs::remove_dir_all(path).unwrap();
        } else {
            let bytes = std::fs::read(&path).unwrap();
            assert!(
                !bytes
                    .windows(markers[0].len())
                    .any(|window| window == markers[0].as_bytes())
            );
            std::fs::remove_file(path).unwrap();
        }
    }
}

fn run_mixed_retention_case(expired_count: u64) {
    let dir = std::env::temp_dir().join(format!(
        "cfmd-cont748-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
    ));
    let (expected, registry, source_context, transaction_ids, markers, base) =
        seed_mixed_retention_case(&dir, expired_count);
    let (mut store, _) = DurableRevisionStore::open(&dir).unwrap();
    let original_generation = store.generation();
    assert!(publish_selective_migration_retention748(&mut store, &expected, 9).is_err());
    assert_eq!(store.generation(), original_generation);
    let candidate =
        kernel_plan::certify_selective_boundary_checkpoint_candidate740(&mut store, &expected, 10)
            .unwrap();
    let boundary = kernel_durability::decode_revision_checkpoint_candidate740(
        &candidate.canonical_checkpoint,
        &candidate.semantic_registry,
    )
    .unwrap();
    let correct_capsule = store
        .issue_boundary_normalized_generation_capsule747(
            &expected,
            10,
            &boundary,
            &candidate.physical_checkpoint,
        )
        .unwrap();
    let (_, _, suffix) = store
        .issue_retained_suffix_replay_inputs737(&expected, 10)
        .unwrap();
    let head_physical = kernel_durability::DurablePhysicalCheckpointImage {
        revision: expected.id(),
        schema_revision: expected.semantic_revision().schema,
        relations: suffix
            .committed()
            .last()
            .unwrap()
            .descriptor
            .physical_transition
            .as_ref()
            .unwrap()
            .relations
            .to_vec(),
    };
    let mut forged_boundary = candidate.physical_checkpoint.clone();
    {
        let mut bytes = forged_boundary.relations[0].bytes.to_vec().unwrap();
        bytes[0] ^= 1;
        forged_boundary.relations[0].bytes = bytes.into();
    }
    assert!(
        store
            .publish_verified_mixed_retention748(
                &expected,
                10,
                &boundary,
                &forged_boundary,
                &head_physical,
                &correct_capsule,
            )
            .is_err()
    );
    let stale_capsule = store.issue_historical_generation_capsule660().unwrap();
    assert!(
        store
            .publish_verified_mixed_retention748(
                &expected,
                10,
                &boundary,
                &candidate.physical_checkpoint,
                &head_physical,
                &stale_capsule,
            )
            .is_err()
    );
    assert_eq!(store.generation(), original_generation);
    let receipt = publish_selective_migration_retention748(&mut store, &expected, 10).unwrap();
    assert_eq!(receipt.generation, original_generation + 1);
    assert_eq!(
        store.causal_coverage_root(),
        RevisionId::new(base + expired_count)
    );
    assert_eq!(
        store.migration_complements().len(),
        (expired_count + 1) as usize
    );
    assert!(
        store.migration_complements()[..expired_count as usize]
            .iter()
            .all(|step| step.released && step.local_complement.is_none())
    );
    assert_eq!(
        store
            .revision_effect_ideal(expected.id())
            .unwrap()
            .unwrap()
            .events()
            .len(),
        1
    );
    assert_eq!(
        store.transaction_outcome_at(IdempotencyEpoch::ZERO, transaction_ids[0]),
        DurableTransactionOutcome::RetryHistoryExpired
    );
    assert_eq!(
        store.transaction_outcome_at(IdempotencyEpoch::ZERO, *transaction_ids.last().unwrap()),
        DurableTransactionOutcome::Committed {
            target_revision: expected.id()
        }
    );
    store.compact_obsolete_generations().unwrap();
    drop(store);
    for _ in 0..2 {
        let (mut opened, scan) = DurableRevisionStore::open(&dir).unwrap();
        assert_eq!(scan.durable_revision(), expected.id());
        assert_eq!(opened.checkpoint_revision().unwrap(), &expected);
        assert_eq!(
            opened.causal_coverage_root(),
            RevisionId::new(base + expired_count)
        );
        let ideal = opened
            .revision_effect_ideal(expected.id())
            .unwrap()
            .unwrap();
        assert_eq!(ideal.events().len(), 1);
        let retained_id = *ideal.events().keys().next().unwrap();
        let historical = opened
            .historical_epoch_material(retained_id)
            .unwrap()
            .unwrap();
        assert_eq!(
            kernel_plan::replay_durable_revisions(
                historical.checkpoint(),
                historical.recovery_scan(),
                historical.semantic_registry(),
            )
            .unwrap(),
            expected
        );
        assert!(historical.exact_physical_checkpoint721().is_some());
        assert_eq!(
            opened.transaction_outcome_at(IdempotencyEpoch::ZERO, transaction_ids[0]),
            DurableTransactionOutcome::RetryHistoryExpired
        );
        assert_eq!(
            opened.transaction_outcome_at(IdempotencyEpoch::ZERO, *transaction_ids.last().unwrap()),
            DurableTransactionOutcome::Committed {
                target_revision: expected.id()
            }
        );
    }
    for entry in std::fs::read_dir(&dir).unwrap().filter_map(Result::ok) {
        if entry.path().is_file() {
            let bytes = std::fs::read(entry.path()).unwrap();
            for marker in markers.iter().take(expired_count as usize) {
                assert!(
                    !bytes
                        .windows(marker.len())
                        .any(|part| part == marker.as_bytes()),
                    "expired complement is still physically present"
                );
            }
        }
    }
    // A later legal effect must keep the relative predecessor identity intact.
    let (mut future_store, _) = DurableRevisionStore::open(&dir).unwrap();
    let mut future_context = source_context;
    future_context.schema.revision = SchemaRevisionId::new(99_955 + expired_count);
    let future = kernel_revision::Revision::build(
        RevisionId::new(expected.id().raw() + 1),
        &future_context,
        &registry,
        expected.state().clone(),
    )
    .unwrap();
    let new_effect = DurableRevisionDescriptor::schema_migration_program(
        ClientTransactionId::new(900_000 + u128::from(base)),
        expected.id(),
        future.id(),
        kernel_transport::SchemaMigrationProgram::new(
            future_context.clone(),
            Vec::new(),
            Vec::new(),
        ),
        DurableMigrationComplement::from_capsule(
            kernel_lens::ComplementCapsule {
                source_schema: expected.semantic_revision().schema,
                target_schema: future.semantic_revision().schema,
                lens_spec: kernel_lens::LensSpecId(SemanticId::new(899_001)),
                semantic_pins: kernel_lens::SemanticManifestId(SemanticId::new(899_002)),
                encoding_version: 1,
                complement: Value::Text("cont748-new-live-after-retirement".into()),
            },
            kernel_lens::ComplementRetention::Forever,
        ),
        &registry,
    )
    .unwrap();
    future_store.durably_commit_group(&[new_effect]).unwrap();
    drop(future_store);
    let (next_store, next_scan) = DurableRevisionStore::open(&dir).unwrap();
    assert_eq!(next_scan.durable_revision(), future.id());
    assert_eq!(
        next_store
            .revision_effect_ideal(future.id())
            .unwrap()
            .unwrap()
            .events()
            .len(),
        2
    );
    std::fs::remove_dir_all(dir).unwrap();
}

fn seed_mixed_retention_case(
    dir: &std::path::Path,
    expired_count: u64,
) -> (
    kernel_revision::Revision,
    kernel_semantics::SemanticRegistry,
    kernel_schema::SemanticContext,
    Vec<ClientTransactionId>,
    Vec<String>,
    u64,
) {
    seed_mixed_retention_case_storage(dir, expired_count, None)
}

fn seed_mixed_retention_case_storage(
    dir: &std::path::Path,
    expired_count: u64,
    single_file: Option<&kernel_durability::StorageEncryption>,
) -> (
    kernel_revision::Revision,
    kernel_semantics::SemanticRegistry,
    kernel_schema::SemanticContext,
    Vec<ClientTransactionId>,
    Vec<String>,
    u64,
) {
    seed_mixed_retention_case_with_rewrite751(dir, expired_count, single_file, false)
}

fn seed_mixed_retention_case_with_rewrite751(
    dir: &std::path::Path,
    expired_count: u64,
    single_file: Option<&kernel_durability::StorageEncryption>,
    row_rewrite_retained: bool,
) -> (
    kernel_revision::Revision,
    kernel_semantics::SemanticRegistry,
    kernel_schema::SemanticContext,
    Vec<ClientTransactionId>,
    Vec<String>,
    u64,
) {
    seed_mixed_retention_case_with_rewrite753(
        dir,
        expired_count,
        single_file,
        row_rewrite_retained,
        false,
    )
}

fn seed_mixed_retention_case_with_rewrite753(
    dir: &std::path::Path,
    expired_count: u64,
    single_file: Option<&kernel_durability::StorageEncryption>,
    row_rewrite_retained: bool,
    query_retained: bool,
) -> (
    kernel_revision::Revision,
    kernel_semantics::SemanticRegistry,
    kernel_schema::SemanticContext,
    Vec<ClientTransactionId>,
    Vec<String>,
    u64,
) {
    seed_mixed_retention_case_with_field755(
        dir,
        expired_count,
        single_file,
        row_rewrite_retained,
        query_retained,
        false,
    )
}

fn seed_mixed_retention_case_with_field755(
    dir: &std::path::Path,
    expired_count: u64,
    single_file: Option<&kernel_durability::StorageEncryption>,
    row_rewrite_retained: bool,
    query_retained: bool,
    field_retained: bool,
) -> (
    kernel_revision::Revision,
    kernel_semantics::SemanticRegistry,
    kernel_schema::SemanticContext,
    Vec<ClientTransactionId>,
    Vec<String>,
    u64,
) {
    seed_mixed_retention_case_with_set_scan757(
        dir,
        expired_count,
        single_file,
        row_rewrite_retained,
        query_retained,
        field_retained,
        MaintainedScanFixture758::None,
    )
}

fn seed_mixed_retention_case_with_set_scan757(
    dir: &std::path::Path,
    expired_count: u64,
    single_file: Option<&kernel_durability::StorageEncryption>,
    row_rewrite_retained: bool,
    query_retained: bool,
    field_retained: bool,
    maintained_scan: MaintainedScanFixture758,
) -> (
    kernel_revision::Revision,
    kernel_semantics::SemanticRegistry,
    kernel_schema::SemanticContext,
    Vec<ClientTransactionId>,
    Vec<String>,
    u64,
) {
    let base = 99_940_u64 + expired_count * 100;
    let relation = SemanticId::new(99_941);
    let equivalence = SemanticId::new(99_942);
    let f64_equivalence = SemanticId::new(99_984);
    let mut registry = kernel_semantics::SemanticRegistry::default();
    let mut environment =
        kernel_schema::SemanticEnvironment::new(kernel_types::SemanticEnvId::new(99_943));
    environment.pin_module(
        equivalence,
        registry.install_equivalence(kernel_semantics::EquivalenceModule::I64Exact),
    );
    if matches!(
        maintained_scan,
        MaintainedScanFixture758::SetPredicateForest
    ) {
        environment.pin_module(
            SemanticId::new(99_983),
            registry.install_ordering(kernel_semantics::OrderingModule::I64Ascending),
        );
    }
    if row_rewrite_retained {
        environment.pin_module(
            f64_equivalence,
            registry.install_equivalence(kernel_semantics::EquivalenceModule::F64Bitwise),
        );
    }
    let mut schema = kernel_schema::Schema::new(SchemaRevisionId::new(99_944));
    let forest_relation = SemanticId::new(99_982);
    let field_owner = SemanticId::new(99_994);
    let old_field = SemanticId::new(99_995);
    let new_field = SemanticId::new(99_996);
    let entity = kernel_types::EntityId::new(99_997);
    if field_retained {
        schema
            .define_field(kernel_schema::FieldDef {
                id: old_field,
                owner: field_owner,
                value: kernel_schema::TypeExpr::Scalar(kernel_schema::ScalarType::I64),
            })
            .unwrap();
    }
    schema
        .define_relation(kernel_schema::RelationDef {
            id: relation,
            columns: vec![kernel_schema::TypeExpr::Scalar(
                kernel_schema::ScalarType::I64,
            )],
            semantics: if matches!(
                maintained_scan,
                MaintainedScanFixture758::SetScan
                    | MaintainedScanFixture758::SetForest
                    | MaintainedScanFixture758::SetPredicateForest
            ) {
                kernel_schema::RelationSemantics::Set {
                    column_equivalences: vec![equivalence],
                }
            } else {
                kernel_schema::RelationSemantics::Bag {
                    column_equivalences: vec![equivalence],
                }
            },
        })
        .unwrap();
    if matches!(
        maintained_scan,
        MaintainedScanFixture758::SetForest
            | MaintainedScanFixture758::SetPredicateForest
            | MaintainedScanFixture758::BagUnion
    ) {
        schema
            .define_relation(kernel_schema::RelationDef {
                id: forest_relation,
                columns: vec![kernel_schema::TypeExpr::Scalar(
                    kernel_schema::ScalarType::I64,
                )],
                semantics: if matches!(maintained_scan, MaintainedScanFixture758::BagUnion) {
                    kernel_schema::RelationSemantics::Bag {
                        column_equivalences: vec![equivalence],
                    }
                } else {
                    kernel_schema::RelationSemantics::Set {
                        column_equivalences: vec![equivalence],
                    }
                },
            })
            .unwrap();
    }
    let context = kernel_schema::SemanticContext {
        schema,
        environment,
    };
    let mut rows = if matches!(
        maintained_scan,
        MaintainedScanFixture758::SetScan
            | MaintainedScanFixture758::SetForest
            | MaintainedScanFixture758::SetPredicateForest
    ) {
        vec![
            vec![Value::I64(1)],
            vec![Value::I64(2)],
            vec![Value::I64(3)],
        ]
    } else {
        vec![
            vec![Value::I64(1)],
            vec![Value::I64(2)],
            vec![Value::I64(2)],
        ]
    };
    if row_rewrite_retained {
        rows.extend([
            vec![Value::I64(9_007_199_254_740_992)],
            vec![Value::I64(9_007_199_254_740_993)],
        ]);
    }
    let mut state = kernel_model::DatabaseState::default();
    state.model.relations.insert(relation, rows.clone());
    let forest_rows = vec![vec![Value::I64(11)], vec![Value::I64(12)]];
    if matches!(
        maintained_scan,
        MaintainedScanFixture758::SetForest
            | MaintainedScanFixture758::SetPredicateForest
            | MaintainedScanFixture758::BagUnion
    ) {
        state
            .model
            .relations
            .insert(forest_relation, forest_rows.clone());
    }
    if field_retained {
        let child = kernel_types::EntityId::new(99_998);
        state.lifecycle.entities.insert(entity);
        state.lifecycle.entities.insert(child);
        state.lifecycle.roots.insert(entity);
        state.lifecycle.insert_keeps_alive(entity, child);
        state
            .model
            .carriers
            .entry(field_owner)
            .or_default()
            .extend([entity, child]);
        state
            .model
            .fields
            .insert((old_field, entity), Value::I64(9_007_199_254_740_993));
        state
            .model
            .fields
            .insert((old_field, child), Value::I64(9_007_199_254_740_995));
    }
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
    let mut replayed = initial.clone();
    let mut materializations = Vec::new();
    if !matches!(maintained_scan, MaintainedScanFixture758::None) {
        let query = if matches!(maintained_scan, MaintainedScanFixture758::BagUnion) {
            kernel_query::RelExpr::Union {
                left: Box::new(kernel_query::RelExpr::Scan(relation)),
                right: Box::new(kernel_query::RelExpr::Scan(forest_relation)),
            }
        } else if matches!(
            maintained_scan,
            MaintainedScanFixture758::SetPredicateForest | MaintainedScanFixture758::BagPredicate
        ) {
            kernel_query::RelExpr::FilterEqConst {
                input: Box::new(kernel_query::RelExpr::Scan(relation)),
                column: 0,
                value: Value::I64(2),
                equivalence,
            }
        } else {
            kernel_query::RelExpr::Scan(relation)
        };
        materializations.push(kernel_plan::RuntimeMaterializationSpec {
            id: kernel_types::MaterializationId::new(99_975),
            query,
        });
    }
    let mut layouts = BTreeMap::from([(relation, LayoutBinding::RECOVERY_ROW_STORE)]);
    if matches!(
        maintained_scan,
        MaintainedScanFixture758::SetForest
            | MaintainedScanFixture758::SetPredicateForest
            | MaintainedScanFixture758::BagUnion
    ) {
        if !matches!(maintained_scan, MaintainedScanFixture758::BagUnion) {
            let second_query = if matches!(
                maintained_scan,
                MaintainedScanFixture758::SetPredicateForest
            ) {
                kernel_query::RelExpr::FilterEqColumns {
                    input: Box::new(kernel_query::RelExpr::FilterEqConst {
                        input: Box::new(kernel_query::RelExpr::Scan(relation)),
                        column: 0,
                        value: Value::I64(2),
                        equivalence,
                    }),
                    left_column: 0,
                    right_column: 0,
                    equivalence,
                }
            } else {
                kernel_query::RelExpr::Scan(relation)
            };
            let third_query = if matches!(
                maintained_scan,
                MaintainedScanFixture758::SetPredicateForest
            ) {
                kernel_query::RelExpr::FilterOrderConst {
                    input: Box::new(kernel_query::RelExpr::Scan(forest_relation)),
                    column: 0,
                    value: Value::I64(12),
                    ordering: SemanticId::new(99_983),
                    comparison: kernel_query::OrderComparison::GreaterOrEqual,
                }
            } else {
                kernel_query::RelExpr::Scan(forest_relation)
            };
            materializations.push(kernel_plan::RuntimeMaterializationSpec {
                id: kernel_types::MaterializationId::new(99_976),
                query: second_query,
            });
            materializations.push(kernel_plan::RuntimeMaterializationSpec {
                id: kernel_types::MaterializationId::new(99_977),
                query: third_query,
            });
        }
        physical
            .install(
                forest_relation,
                LayoutBinding::RECOVERY_ROW_STORE,
                NativeRelation::row_store(forest_rows),
            )
            .unwrap();
        layouts.insert(forest_relation, LayoutBinding::RECOVERY_ROW_STORE);
    }
    let bundle =
        RuntimeRevisionBundle::build(initial, physical, layouts, &materializations, &registry)
            .unwrap();
    let runtime = if let Some(encryption) = single_file {
        DurableRuntime::create_with_storage_options(
            bundle,
            dir,
            &registry,
            &RuntimeStorageOptions::new(RuntimeDurabilityBackend::SingleFile)
                .with_encryption(encryption.clone()),
        )
        .unwrap()
    } else {
        DurableRuntime::create(bundle, dir, &registry).unwrap()
    };
    runtime.checkpoint().unwrap();
    let native = runtime.into_rowless_authority().unwrap();
    let mut source_context = context;
    let mut transaction_ids = Vec::new();
    let mut markers = Vec::new();
    for i in 0..=expired_count {
        let mut target_context = source_context.clone();
        target_context.schema.revision = SchemaRevisionId::new(99_945 + i);
        let mut rewrites = Vec::new();
        let mut field_rewrites = Vec::new();
        if field_retained && i == expired_count {
            let mut target_schema = kernel_schema::Schema::new(target_context.schema.revision);
            target_schema
                .define_field(kernel_schema::FieldDef {
                    id: new_field,
                    owner: field_owner,
                    value: kernel_schema::TypeExpr::Scalar(kernel_schema::ScalarType::F64),
                })
                .unwrap();
            target_schema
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
            target_context.schema = target_schema;
            field_rewrites.push(kernel_transport::MigrationFieldRewrite {
                source_fields: vec![old_field],
                target_field: new_field,
                transform: kernel_query::ExactQuery::new(kernel_query::Expr::I64ToF64(Box::new(
                    kernel_query::Expr::ProductField {
                        input: Box::new(kernel_query::Expr::Input),
                        field: old_field,
                    },
                ))),
            });
        }
        if query_retained && i == expired_count {
            let mut target_schema = kernel_schema::Schema::new(target_context.schema.revision);
            target_schema
                .define_relation(kernel_schema::RelationDef {
                    id: relation,
                    columns: vec![kernel_schema::TypeExpr::Scalar(
                        kernel_schema::ScalarType::I64,
                    )],
                    semantics: kernel_schema::RelationSemantics::Set {
                        column_equivalences: vec![equivalence],
                    },
                })
                .unwrap();
            target_context.schema = target_schema;
            rewrites.push(kernel_transport::MigrationRelationRewrite::Query(
                kernel_transport::RelationRewrite {
                    target_relation: relation,
                    transform: kernel_query::RelExpr::Distinct {
                        input: Box::new(kernel_query::RelExpr::Scan(relation)),
                        column_equivalences: vec![equivalence],
                    },
                },
            ));
        } else if row_rewrite_retained && i == expired_count {
            let source_column = source_context.schema.relation_column_ids(relation).unwrap()[0];
            let mut converted = kernel_schema::Schema::new(target_context.schema.revision);
            converted
                .define_relation(kernel_schema::RelationDef {
                    id: relation,
                    columns: vec![kernel_schema::TypeExpr::Scalar(
                        kernel_schema::ScalarType::F64,
                    )],
                    semantics: kernel_schema::RelationSemantics::Bag {
                        column_equivalences: vec![f64_equivalence],
                    },
                })
                .unwrap();
            let target_column = converted.relation_column_ids(relation).unwrap()[0];
            target_context.schema = converted;
            rewrites.push(kernel_transport::MigrationRelationRewrite::Rows(
                kernel_transport::MigrationRowRewrite {
                    source_relation: relation,
                    target_relation: relation,
                    columns: vec![kernel_transport::MigrationColumnRewrite {
                        source_columns: vec![source_column],
                        target_column,
                        transform: kernel_query::ExactQuery::new(kernel_query::Expr::I64ToF64(
                            Box::new(kernel_query::Expr::ProductField {
                                input: Box::new(kernel_query::Expr::Input),
                                field: source_column,
                            }),
                        )),
                    }],
                },
            ));
        }
        let program = kernel_transport::SchemaMigrationProgram::new(
            target_context.clone(),
            field_rewrites,
            rewrites,
        );
        replayed = program
            .verify(&source_context, &registry)
            .unwrap()
            .transport_revision(&replayed, RevisionId::new(base + i + 1), &registry)
            .unwrap();
        let marker = format!("cont748-expired-complement-{i}-private");
        let complement = DurableMigrationComplement::from_capsule(
            kernel_lens::ComplementCapsule {
                source_schema: source_context.schema.revision,
                target_schema: target_context.schema.revision,
                lens_spec: kernel_lens::LensSpecId(SemanticId::new(u128::from(99_950 + i))),
                semantic_pins: kernel_lens::SemanticManifestId(SemanticId::new(u128::from(
                    99_960 + i,
                ))),
                encoding_version: 1,
                complement: Value::Text(marker.clone().into()),
            },
            if i < expired_count {
                kernel_lens::ComplementRetention::UntilEpoch(10)
            } else {
                kernel_lens::ComplementRetention::Forever
            },
        );
        let transaction_id = ClientTransactionId::new(u128::from(99_970 + i));
        native
            .migrate_schema_source_native621(
                transaction_id,
                RevisionId::new(base + i + 1),
                &program,
                &complement,
            )
            .unwrap();
        markers.push(marker);
        transaction_ids.push(transaction_id);
        source_context = target_context;
    }
    drop(native);
    assert_eq!(replayed.id(), RevisionId::new(base + expired_count + 1));
    assert_eq!(replayed.semantic_context(), &source_context);
    (
        replayed,
        registry,
        source_context,
        transaction_ids,
        markers,
        base,
    )
}

#[test]
fn cont755_retained_field_transport_publishes_all_storage_profiles() {
    let old_field = SemanticId::new(99_995);
    let new_field = SemanticId::new(99_996);
    let entity = kernel_types::EntityId::new(99_997);
    let child = kernel_types::EntityId::new(99_998);
    for expired_count in [1_u64, 2] {
        for profile in 0..3 {
            let path = std::env::temp_dir().join(format!(
                "cfmd-cont755-field-{expired_count}-{profile}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos(),
            ));
            let encryption = if profile == 2 {
                kernel_durability::StorageEncryption::aes256_gcm_siv(
                    kernel_durability::StorageEncryptionKey::try_new([0x75; 32]).unwrap(),
                )
            } else {
                kernel_durability::StorageEncryption::None
            };
            let (expected, _, _, txids, markers, base) = seed_mixed_retention_case_with_field755(
                &path,
                expired_count,
                (profile != 0).then_some(&encryption),
                false,
                false,
                true,
            );
            assert_eq!(
                expected.state().model.fields.get(&(new_field, entity)),
                Some(&Value::F64Bits(9_007_199_254_740_992.0_f64.to_bits()))
            );
            assert!(
                !expected
                    .state()
                    .model
                    .fields
                    .contains_key(&(old_field, entity))
            );
            assert_eq!(
                expected.state().model.fields.get(&(new_field, child)),
                Some(&Value::F64Bits(9_007_199_254_740_996.0_f64.to_bits()))
            );
            assert!(!expected.state().lifecycle.roots.contains(&child));
            assert!(
                expected
                    .state()
                    .lifecycle
                    .keeps_alive
                    .get(&entity)
                    .is_some_and(|children| children.contains(&child))
            );
            let open = || {
                if profile == 0 {
                    DurableRevisionStore::open(&path)
                } else {
                    DurableRevisionStore::open_single_file_with_encryption(&path, &encryption)
                }
            };
            let (mut store, _) = open().unwrap();
            let old_gen = store.generation();
            assert!(publish_selective_migration_retention748(&mut store, &expected, 9).is_err());
            assert_eq!(store.generation(), old_gen);
            let candidate = kernel_plan::certify_selective_boundary_checkpoint_candidate740(
                &mut store, &expected, 10,
            )
            .unwrap();
            let boundary = kernel_durability::decode_revision_checkpoint_candidate740(
                &candidate.canonical_checkpoint,
                &candidate.semantic_registry,
            )
            .unwrap();
            assert_eq!(
                boundary.state().model.fields.get(&(old_field, entity)),
                Some(&Value::I64(9_007_199_254_740_993))
            );
            let mut forged_state = boundary.state().clone();
            forged_state
                .model
                .fields
                .insert((old_field, entity), Value::I64(9_007_199_254_740_992));
            let forged_boundary = kernel_revision::Revision::build(
                boundary.id(),
                boundary.semantic_context(),
                &candidate.semantic_registry,
                forged_state,
            )
            .unwrap();
            let normalized = store
                .issue_boundary_normalized_generation_capsule747(
                    &expected,
                    10,
                    &boundary,
                    &candidate.physical_checkpoint,
                )
                .unwrap();
            let head_physical = kernel_durability::DurablePhysicalCheckpointImage {
                revision: expected.id(),
                schema_revision: expected.semantic_revision().schema,
                relations: candidate
                    .retained_suffix
                    .committed()
                    .last()
                    .unwrap()
                    .descriptor
                    .physical_transition
                    .as_ref()
                    .unwrap()
                    .relations
                    .to_vec(),
            };
            assert!(
                store
                    .publish_verified_mixed_retention748(
                        &expected,
                        10,
                        &forged_boundary,
                        &candidate.physical_checkpoint,
                        &head_physical,
                        &normalized,
                    )
                    .is_err()
            );
            assert_eq!(store.generation(), old_gen);
            let mut forged_owner_state = boundary.state().clone();
            forged_owner_state.lifecycle.roots.insert(child);
            let forged_owner_boundary = kernel_revision::Revision::build(
                boundary.id(),
                boundary.semantic_context(),
                &candidate.semantic_registry,
                forged_owner_state,
            )
            .unwrap();
            assert!(
                store
                    .publish_verified_mixed_retention748(
                        &expected,
                        10,
                        &forged_owner_boundary,
                        &candidate.physical_checkpoint,
                        &head_physical,
                        &normalized,
                    )
                    .is_err()
            );
            assert_eq!(store.generation(), old_gen);
            let receipt =
                publish_selective_migration_retention748(&mut store, &expected, 10).unwrap();
            assert_eq!(receipt.generation, old_gen + 1);
            assert_eq!(
                store.causal_coverage_root(),
                RevisionId::new(base + expired_count)
            );
            store.compact_obsolete_generations().unwrap();
            drop(store);
            for _ in 0..2 {
                let (mut reopened, scan) = open().unwrap();
                assert_eq!(scan.durable_revision(), expected.id());
                assert_eq!(reopened.checkpoint_revision().unwrap(), &expected);
                let effect = *reopened
                    .revision_effect_ideal(expected.id())
                    .unwrap()
                    .unwrap()
                    .events()
                    .keys()
                    .next()
                    .unwrap();
                let source = reopened.historical_epoch_material(effect).unwrap().unwrap();
                assert_eq!(
                    source
                        .checkpoint()
                        .state()
                        .model
                        .fields
                        .get(&(old_field, entity)),
                    Some(&Value::I64(9_007_199_254_740_993))
                );
                assert_eq!(
                    source
                        .checkpoint()
                        .state()
                        .model
                        .fields
                        .get(&(old_field, child)),
                    Some(&Value::I64(9_007_199_254_740_995))
                );
                assert!(!source.checkpoint().state().lifecycle.roots.contains(&child));
                assert!(
                    source
                        .checkpoint()
                        .state()
                        .lifecycle
                        .keeps_alive
                        .get(&entity)
                        .is_some_and(|children| children.contains(&child))
                );
                assert_eq!(
                    kernel_plan::replay_durable_revisions(
                        source.checkpoint(),
                        source.recovery_scan(),
                        source.semantic_registry(),
                    )
                    .unwrap(),
                    expected
                );
                assert_eq!(
                    reopened.transaction_outcome_at(IdempotencyEpoch::ZERO, txids[0]),
                    DurableTransactionOutcome::RetryHistoryExpired
                );
                assert_eq!(
                    reopened.transaction_outcome_at(IdempotencyEpoch::ZERO, *txids.last().unwrap()),
                    DurableTransactionOutcome::Committed {
                        target_revision: expected.id()
                    }
                );
            }
            if profile == 0 {
                for entry in std::fs::read_dir(&path).unwrap().filter_map(Result::ok) {
                    if entry.path().is_file() {
                        let bytes = std::fs::read(entry.path()).unwrap();
                        assert!(
                            !bytes
                                .windows(markers[0].len())
                                .any(|window| window == markers[0].as_bytes())
                        );
                    }
                }
                std::fs::remove_dir_all(path).unwrap();
            } else {
                let bytes = std::fs::read(&path).unwrap();
                assert!(
                    !bytes
                        .windows(markers[0].len())
                        .any(|window| window == markers[0].as_bytes())
                );
                std::fs::remove_file(path).unwrap();
            }
        }
    }
}

#[test]
fn cont750_single_file_plain_selective_mixed_published_cold_and_compacted() {
    run_single_file_mixed_retention750(1, false);
}

#[test]
fn cont750_single_file_encrypted_two_expired_selective_mixed_published_cold_and_compacted() {
    run_single_file_mixed_retention750(2, true);
}

fn run_single_file_mixed_retention750(expired_count: u64, encrypted: bool) {
    let file = std::env::temp_dir().join(format!(
        "cfmd-cont750-{}-{}-{}",
        encrypted,
        expired_count,
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
    ));
    let encryption = if encrypted {
        kernel_durability::StorageEncryption::aes256_gcm_siv(
            kernel_durability::StorageEncryptionKey::try_new([0x75; 32]).unwrap(),
        )
    } else {
        kernel_durability::StorageEncryption::None
    };
    let (expected, _, _, txids, markers, base) =
        seed_mixed_retention_case_storage(&file, expired_count, Some(&encryption));
    let (mut store, scan) =
        DurableRevisionStore::open_single_file_with_encryption(&file, &encryption).unwrap();
    assert_eq!(scan.durable_revision(), expected.id());
    let old_gen = store.generation();
    assert!(publish_selective_migration_retention748(&mut store, &expected, 9).is_err());
    assert_eq!(store.generation(), old_gen);
    let receipt = publish_selective_migration_retention748(&mut store, &expected, 10).unwrap();
    assert_eq!(receipt.generation, old_gen + 1);
    assert_eq!(
        store.causal_coverage_root(),
        RevisionId::new(base + expired_count)
    );
    assert_eq!(
        store
            .revision_effect_ideal(expected.id())
            .unwrap()
            .unwrap()
            .events()
            .len(),
        1
    );
    store.compact_obsolete_generations().unwrap();
    drop(store);
    for _ in 0..2 {
        let (mut reopened, scan) =
            DurableRevisionStore::open_single_file_with_encryption(&file, &encryption).unwrap();
        assert_eq!(scan.durable_revision(), expected.id());
        assert_eq!(reopened.checkpoint_revision().unwrap(), &expected);
        assert_eq!(
            reopened.causal_coverage_root(),
            RevisionId::new(base + expired_count)
        );
        let ideal = reopened
            .revision_effect_ideal(expected.id())
            .unwrap()
            .unwrap();
        assert_eq!(ideal.events().len(), 1);
        let retained_id = *ideal.events().keys().next().unwrap();
        let material = reopened
            .historical_epoch_material(retained_id)
            .unwrap()
            .unwrap();
        assert_eq!(
            kernel_plan::replay_durable_revisions(
                material.checkpoint(),
                material.recovery_scan(),
                material.semantic_registry(),
            )
            .unwrap(),
            expected
        );
        assert!(material.exact_physical_checkpoint721().is_some());
        assert_eq!(
            reopened.transaction_outcome_at(IdempotencyEpoch::ZERO, txids[0]),
            DurableTransactionOutcome::RetryHistoryExpired
        );
        assert_eq!(
            reopened.transaction_outcome_at(IdempotencyEpoch::ZERO, *txids.last().unwrap()),
            DurableTransactionOutcome::Committed {
                target_revision: expected.id()
            }
        );
    }
    let bytes = std::fs::read(&file).unwrap();
    for marker in markers.iter().take(expired_count as usize) {
        assert!(!bytes.windows(marker.len()).any(|w| w == marker.as_bytes()));
    }
    std::fs::remove_file(&file).unwrap();
}

#[cfg(unix)]
#[test]
fn cont750_selective_mixed_single_file_sigkill_all_seven_publication_barriers() {
    run_single_file_selective_sigkill754(false, false, false);
}

#[cfg(unix)]
#[test]
fn cont752_row_local_single_file_sigkill_all_seven_publication_barriers() {
    run_single_file_selective_sigkill754(true, false, false);
}

#[cfg(unix)]
#[test]
fn cont754_source_issued_query_single_file_sigkill_all_seven_publication_barriers() {
    run_single_file_selective_sigkill754(false, true, false);
}

#[cfg(unix)]
#[test]
fn cont755_field_single_file_sigkill_all_seven_publication_barriers() {
    run_single_file_selective_sigkill754(false, false, true);
}

#[cfg(unix)]
fn run_single_file_selective_sigkill754(
    row_local: bool,
    query_retained: bool,
    field_retained: bool,
) {
    use std::os::unix::process::ExitStatusExt;
    use std::process::Command;
    use std::time::{Duration, Instant};

    for encrypted in [false, true] {
        for expired_count in [1_u64, 2] {
            for point in 0_u8..7 {
                let file = std::env::temp_dir().join(format!(
                    "cfmd-cont755-kill-{row_local}-{query_retained}-{field_retained}-{encrypted}-{expired_count}-{point}-{}-{}",
                    std::process::id(),
                    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
                        .unwrap().as_nanos(),
                ));
                let encryption = if encrypted {
                    kernel_durability::StorageEncryption::aes256_gcm_siv(
                        kernel_durability::StorageEncryptionKey::try_new([0x75; 32]).unwrap(),
                    )
                } else {
                    kernel_durability::StorageEncryption::None
                };
                let (expected, _, _, txids, markers, base) =
                    seed_mixed_retention_case_with_field755(
                        &file,
                        expired_count,
                        Some(&encryption),
                        row_local,
                        query_retained,
                        field_retained,
                    );
                let (opened, _) =
                    DurableRevisionStore::open_single_file_with_encryption(&file, &encryption)
                        .unwrap();
                let old_generation = opened.generation();
                drop(opened);
                let marker = file.with_extension("kill-ready");
                let mut child = Command::new(std::env::current_exe().unwrap())
                    .arg("--exact")
                    .arg("cont750_selective_mixed_single_file_crash_worker")
                    .arg("--nocapture")
                    .env("CFMD_CONT750_WORKER", "1")
                    .env("CFMD_CONT750_FILE", &file)
                    .env("CFMD_CONT750_MARKER", &marker)
                    .env("CFMD_CONT750_ENCRYPTED", if encrypted { "1" } else { "0" })
                    .env("CFMD_CONT750_POINT", point.to_string())
                    .spawn()
                    .unwrap();
                let deadline = Instant::now() + Duration::from_secs(30);
                while !marker.exists() {
                    if let Some(status) = child.try_wait().unwrap() {
                        panic!("single-file worker exited before SIGKILL at {point}: {status}");
                    }
                    if Instant::now() >= deadline {
                        child.kill().unwrap();
                        child.wait().unwrap();
                        panic!("single-file worker did not reach barrier {point}");
                    }
                    std::thread::sleep(Duration::from_millis(5));
                }
                assert_eq!(std::fs::read_to_string(&marker).unwrap(), point.to_string());
                child.kill().unwrap();
                let status = child.wait().unwrap();
                assert_eq!(status.signal(), Some(9));
                std::fs::remove_file(marker).unwrap();
                let (mut reopened, scan) =
                    DurableRevisionStore::open_single_file_with_encryption(&file, &encryption)
                        .unwrap();
                assert_eq!(scan.durable_revision(), expected.id());
                let published = reopened.generation() == old_generation + 1;
                assert!(
                    published || reopened.generation() == old_generation,
                    "invalid generation after single-file kill {point}"
                );
                assert_eq!(
                    reopened.causal_coverage_root(),
                    RevisionId::new(base + if published { expired_count } else { 0 })
                );
                assert_eq!(
                    reopened
                        .revision_effect_ideal(expected.id())
                        .unwrap()
                        .unwrap()
                        .events()
                        .len(),
                    if published {
                        1
                    } else {
                        expired_count as usize + 1
                    }
                );
                assert_eq!(
                    reopened.transaction_outcome_at(IdempotencyEpoch::ZERO, txids[0]),
                    if published {
                        DurableTransactionOutcome::RetryHistoryExpired
                    } else {
                        DurableTransactionOutcome::Committed {
                            target_revision: RevisionId::new(base + 1),
                        }
                    }
                );
                assert_eq!(
                    reopened.transaction_outcome_at(IdempotencyEpoch::ZERO, *txids.last().unwrap()),
                    DurableTransactionOutcome::Committed {
                        target_revision: expected.id()
                    }
                );
                if !published {
                    publish_selective_migration_retention748(&mut reopened, &expected, 10).unwrap();
                }
                reopened.compact_obsolete_generations().unwrap();
                drop(reopened);
                for _ in 0..2 {
                    let (mut again, scan) =
                        DurableRevisionStore::open_single_file_with_encryption(&file, &encryption)
                            .unwrap();
                    assert_eq!(scan.durable_revision(), expected.id());
                    assert_eq!(again.checkpoint_revision().unwrap(), &expected);
                    let ideal = again.revision_effect_ideal(expected.id()).unwrap().unwrap();
                    assert_eq!(ideal.events().len(), 1);
                    let id = *ideal.events().keys().next().unwrap();
                    let material = again.historical_epoch_material(id).unwrap().unwrap();
                    assert_eq!(
                        kernel_plan::replay_durable_revisions(
                            material.checkpoint(),
                            material.recovery_scan(),
                            material.semantic_registry(),
                        )
                        .unwrap(),
                        expected
                    );
                    assert!(material.exact_physical_checkpoint721().is_some());
                    if row_local {
                        assert_row_local_retained_source752(material.checkpoint());
                    }
                    if query_retained {
                        assert_query_retained_source754(material.checkpoint(), &expected);
                    }
                    if field_retained {
                        assert_field_retained_source755(material.checkpoint(), &expected);
                    }
                    assert_eq!(
                        again.transaction_outcome_at(IdempotencyEpoch::ZERO, txids[0]),
                        DurableTransactionOutcome::RetryHistoryExpired
                    );
                }
                let bytes = std::fs::read(&file).unwrap();
                for old in markers.iter().take(expired_count as usize) {
                    assert!(!bytes.windows(old.len()).any(|w| w == old.as_bytes()));
                }
                std::fs::remove_file(file).unwrap();
            }
        }
    }
}

#[cfg(unix)]
#[test]
fn cont750_selective_mixed_single_file_crash_worker() {
    if std::env::var_os("CFMD_CONT750_WORKER").is_none() {
        return;
    }
    let file = std::path::PathBuf::from(std::env::var_os("CFMD_CONT750_FILE").unwrap());
    let marker = std::path::PathBuf::from(std::env::var_os("CFMD_CONT750_MARKER").unwrap());
    let point: u8 = std::env::var("CFMD_CONT750_POINT")
        .unwrap()
        .parse()
        .unwrap();
    let encryption = if std::env::var("CFMD_CONT750_ENCRYPTED").as_deref() == Ok("1") {
        kernel_durability::StorageEncryption::aes256_gcm_siv(
            kernel_durability::StorageEncryptionKey::try_new([0x75; 32]).unwrap(),
        )
    } else {
        kernel_durability::StorageEncryption::None
    };
    let (mut store, scan) =
        DurableRevisionStore::open_single_file_with_encryption(&file, &encryption).unwrap();
    let expected = kernel_plan::replay_durable_revisions(
        store.checkpoint_revision().unwrap(),
        &scan,
        store.semantic_registry(),
    )
    .unwrap();
    let candidate =
        kernel_plan::certify_selective_boundary_checkpoint_candidate740(&mut store, &expected, 10)
            .unwrap();
    candidate.verify_independent_replay740(&expected).unwrap();
    let boundary = kernel_durability::decode_revision_checkpoint_candidate740(
        &candidate.canonical_checkpoint,
        &candidate.semantic_registry,
    )
    .unwrap();
    let capsule = store
        .issue_boundary_normalized_generation_capsule747(
            &expected,
            10,
            &boundary,
            &candidate.physical_checkpoint,
        )
        .unwrap();
    let (_, _, suffix) = store
        .issue_retained_suffix_replay_inputs737(&expected, 10)
        .unwrap();
    let head_physical = kernel_durability::DurablePhysicalCheckpointImage {
        revision: expected.id(),
        schema_revision: expected.semantic_revision().schema,
        relations: suffix
            .committed()
            .last()
            .unwrap()
            .descriptor
            .physical_transition
            .as_ref()
            .unwrap()
            .relations
            .to_vec(),
    };
    store
        .test_publish_verified_mixed_retention_crash749(
            &expected,
            10,
            &boundary,
            &candidate.physical_checkpoint,
            &head_physical,
            &capsule,
            point,
            &marker,
        )
        .unwrap();
    panic!("single-file SIGKILL barrier {point} was not reached");
}

#[cfg(unix)]
#[test]
fn cont749_selective_mixed_directory_sigkill_all_seven_manifest_boundaries() {
    run_directory_selective_sigkill754(false, false, false);
}

#[cfg(unix)]
#[test]
fn cont752_row_local_directory_sigkill_all_seven_manifest_boundaries() {
    run_directory_selective_sigkill754(true, false, false);
}

#[cfg(unix)]
#[test]
fn cont754_source_issued_query_directory_sigkill_all_seven_manifest_boundaries() {
    run_directory_selective_sigkill754(false, true, false);
}

#[cfg(unix)]
#[test]
fn cont755_field_directory_sigkill_all_seven_publication_barriers() {
    run_directory_selective_sigkill754(false, false, true);
}

#[cfg(unix)]
fn run_directory_selective_sigkill754(row_local: bool, query_retained: bool, field_retained: bool) {
    use std::os::unix::process::ExitStatusExt;
    use std::process::Command;
    use std::time::{Duration, Instant};

    for expired_count in [1_u64, 2] {
        for point in 0_u8..7 {
            let dir = std::env::temp_dir().join(format!(
                "cfmd-cont755-directory-kill-{row_local}-{query_retained}-{field_retained}-{expired_count}-{point}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
                    .unwrap().as_nanos(),
            ));
            let (expected, _registry, _context, transaction_ids, markers, base) =
                seed_mixed_retention_case_with_field755(
                    &dir,
                    expired_count,
                    None,
                    row_local,
                    query_retained,
                    field_retained,
                );
            let (store, scan) = DurableRevisionStore::open(&dir).unwrap();
            let generation = store.generation();
            assert_eq!(scan.durable_revision(), expected.id());
            drop(store);

            let marker = dir.join("cont749-sigkill-ready");
            let mut worker = Command::new(std::env::current_exe().unwrap())
                .arg("--exact")
                .arg("cont749_selective_mixed_crash_worker")
                .arg("--nocapture")
                .env("CFMD_CONT749_WORKER", "1")
                .env("CFMD_CONT749_DIR", &dir)
                .env("CFMD_CONT749_POINT", point.to_string())
                .spawn()
                .unwrap();
            let deadline = Instant::now() + Duration::from_secs(20);
            while !marker.exists() {
                if let Some(status) = worker.try_wait().unwrap() {
                    panic!("selective worker exited before SIGKILL at {point}: {status}");
                }
                if Instant::now() >= deadline {
                    worker.kill().unwrap();
                    worker.wait().unwrap();
                    panic!("selective worker did not reach barrier {point}");
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            assert_eq!(std::fs::read_to_string(&marker).unwrap(), point.to_string());
            worker.kill().unwrap();
            let status = worker.wait().unwrap();
            assert_eq!(
                status.signal(),
                Some(9),
                "worker was not SIGKILLed at {point}"
            );
            std::fs::remove_file(marker).unwrap();

            let published = point >= 5;
            let (mut recovered, scan) = DurableRevisionStore::open(&dir).unwrap();
            assert_eq!(scan.durable_revision(), expected.id());
            assert_eq!(recovered.generation(), generation + u64::from(published));
            assert_eq!(
                recovered.causal_coverage_root(),
                RevisionId::new(base + if published { expired_count } else { 0 }),
            );
            assert_eq!(
                recovered
                    .revision_effect_ideal(expected.id())
                    .unwrap()
                    .unwrap()
                    .events()
                    .len(),
                if published {
                    1
                } else {
                    (expired_count + 1) as usize
                },
            );
            assert_eq!(
                recovered
                    .migration_complements()
                    .iter()
                    .filter(|c| !c.released)
                    .count(),
                if published {
                    1
                } else {
                    (expired_count + 1) as usize
                },
            );
            assert_eq!(
                recovered.transaction_outcome_at(IdempotencyEpoch::ZERO, transaction_ids[0]),
                if published {
                    DurableTransactionOutcome::RetryHistoryExpired
                } else {
                    DurableTransactionOutcome::Committed {
                        target_revision: RevisionId::new(base + 1),
                    }
                },
            );
            assert_eq!(
                recovered.transaction_outcome_at(
                    IdempotencyEpoch::ZERO,
                    *transaction_ids.last().unwrap()
                ),
                DurableTransactionOutcome::Committed {
                    target_revision: expected.id()
                },
            );
            if !published {
                publish_selective_migration_retention748(&mut recovered, &expected, 10).unwrap();
            }
            recovered.compact_obsolete_generations().unwrap();
            drop(recovered);

            for _ in 0..2 {
                let (mut opened, scan) = DurableRevisionStore::open(&dir).unwrap();
                assert_eq!(scan.durable_revision(), expected.id());
                assert_eq!(opened.checkpoint_revision().unwrap(), &expected);
                assert_eq!(
                    opened.causal_coverage_root(),
                    RevisionId::new(base + expired_count)
                );
                assert_eq!(
                    opened
                        .revision_effect_ideal(expected.id())
                        .unwrap()
                        .unwrap()
                        .events()
                        .len(),
                    1
                );
                let retained_id = *opened
                    .revision_effect_ideal(expected.id())
                    .unwrap()
                    .unwrap()
                    .events()
                    .keys()
                    .next()
                    .unwrap();
                let historical = opened
                    .historical_epoch_material(retained_id)
                    .unwrap()
                    .unwrap();
                assert_eq!(
                    kernel_plan::replay_durable_revisions(
                        historical.checkpoint(),
                        historical.recovery_scan(),
                        historical.semantic_registry(),
                    )
                    .unwrap(),
                    expected
                );
                assert!(historical.exact_physical_checkpoint721().is_some());
                if row_local {
                    assert_row_local_retained_source752(historical.checkpoint());
                }
                if query_retained {
                    assert_query_retained_source754(historical.checkpoint(), &expected);
                }
                if field_retained {
                    assert_field_retained_source755(historical.checkpoint(), &expected);
                }
                assert_eq!(
                    opened.transaction_outcome_at(IdempotencyEpoch::ZERO, transaction_ids[0]),
                    DurableTransactionOutcome::RetryHistoryExpired
                );
                assert_eq!(
                    opened.transaction_outcome_at(
                        IdempotencyEpoch::ZERO,
                        *transaction_ids.last().unwrap()
                    ),
                    DurableTransactionOutcome::Committed {
                        target_revision: expected.id()
                    }
                );
            }
            for entry in std::fs::read_dir(&dir).unwrap().filter_map(Result::ok) {
                if entry.path().is_file() {
                    let bytes = std::fs::read(entry.path()).unwrap();
                    for expired_marker in markers.iter().take(expired_count as usize) {
                        assert!(
                            !bytes
                                .windows(expired_marker.len())
                                .any(|slice| slice == expired_marker.as_bytes()),
                            "old payload survived selective SIGKILL {point}"
                        );
                    }
                }
            }
            std::fs::remove_dir_all(dir).unwrap();
        }
    }
}

#[cfg(unix)]
#[test]
fn cont749_selective_mixed_crash_worker() {
    if std::env::var_os("CFMD_CONT749_WORKER").is_none() {
        return;
    }
    let directory = std::path::PathBuf::from(std::env::var_os("CFMD_CONT749_DIR").unwrap());
    let point: u8 = std::env::var("CFMD_CONT749_POINT")
        .unwrap()
        .parse()
        .unwrap();
    let (mut store, scan) = DurableRevisionStore::open(&directory).unwrap();
    let expected = kernel_plan::replay_durable_revisions(
        store.checkpoint_revision().unwrap(),
        &scan,
        store.semantic_registry(),
    )
    .unwrap();
    let candidate =
        kernel_plan::certify_selective_boundary_checkpoint_candidate740(&mut store, &expected, 10)
            .unwrap();
    candidate.verify_independent_replay740(&expected).unwrap();
    let boundary = kernel_durability::decode_revision_checkpoint_candidate740(
        &candidate.canonical_checkpoint,
        &candidate.semantic_registry,
    )
    .unwrap();
    let capsule = store
        .issue_boundary_normalized_generation_capsule747(
            &expected,
            10,
            &boundary,
            &candidate.physical_checkpoint,
        )
        .unwrap();
    let (_, _, suffix) = store
        .issue_retained_suffix_replay_inputs737(&expected, 10)
        .unwrap();
    let head_physical = kernel_durability::DurablePhysicalCheckpointImage {
        revision: expected.id(),
        schema_revision: expected.semantic_revision().schema,
        relations: suffix
            .committed()
            .last()
            .unwrap()
            .descriptor
            .physical_transition
            .as_ref()
            .unwrap()
            .relations
            .to_vec(),
    };
    store
        .test_publish_verified_mixed_retention_crash749(
            &expected,
            10,
            &boundary,
            &candidate.physical_checkpoint,
            &head_physical,
            &capsule,
            point,
            &directory.join("cont749-sigkill-ready"),
        )
        .unwrap();
    panic!("selective SIGKILL barrier {point} was not reached");
}

#[cfg(unix)]
fn assert_field_retained_source755(
    source: &kernel_revision::Revision,
    head: &kernel_revision::Revision,
) {
    let entity = kernel_types::EntityId::new(99_997);
    let child = kernel_types::EntityId::new(99_998);
    let old_field = SemanticId::new(99_995);
    let new_field = SemanticId::new(99_996);
    assert!(!source.state().lifecycle.roots.contains(&child));
    assert!(
        source
            .state()
            .lifecycle
            .keeps_alive
            .get(&entity)
            .is_some_and(|children| children.contains(&child))
    );
    assert_eq!(
        source.state().model.fields.get(&(old_field, child)),
        Some(&Value::I64(9_007_199_254_740_995))
    );
    assert_eq!(
        head.state().model.fields.get(&(new_field, child)),
        Some(&Value::F64Bits(9_007_199_254_740_996.0_f64.to_bits()))
    );
    assert_eq!(
        source.state().model.fields.get(&(old_field, entity)),
        Some(&Value::I64(9_007_199_254_740_993))
    );
    assert_eq!(
        head.state().model.fields.get(&(new_field, entity)),
        Some(&Value::F64Bits(9_007_199_254_740_992.0_f64.to_bits()))
    );
    assert_eq!(source.state().lifecycle, head.state().lifecycle);
    assert_eq!(source.state().model.carriers, head.state().model.carriers);
}

#[cfg(unix)]
fn assert_row_local_retained_source752(source: &kernel_revision::Revision) {
    let rows = source
        .state()
        .model
        .relations
        .get(&SemanticId::new(99_941))
        .unwrap()
        .to_vec();
    assert_eq!(rows[3], vec![Value::I64(9_007_199_254_740_992)]);
    assert_eq!(rows[4], vec![Value::I64(9_007_199_254_740_993)]);
}

#[cfg(unix)]
fn assert_query_retained_source754(
    source: &kernel_revision::Revision,
    head: &kernel_revision::Revision,
) {
    let relation = SemanticId::new(99_941);
    assert_eq!(
        source
            .state()
            .model
            .relations
            .get(&relation)
            .unwrap()
            .to_vec(),
        vec![
            vec![Value::I64(1)],
            vec![Value::I64(2)],
            vec![Value::I64(2)]
        ],
        "retained Query source must preserve the original Bag multiplicity",
    );
    assert_eq!(
        head.state()
            .model
            .relations
            .get(&relation)
            .unwrap()
            .to_vec(),
        vec![vec![Value::I64(1)], vec![Value::I64(2)]],
        "Query head must retain exact Distinct semantics",
    );
    assert_ne!(source.state().model, head.state().model);
}

#[cfg(all(unix, feature = "test-crash697"))]
#[test]
fn cont826_independent_plan_forest_sigkill_worker() {
    if std::env::var_os("CFMD_CONT826_WORKER").is_none() {
        return;
    }
    let path = std::path::PathBuf::from(std::env::var_os("CFMD_CONT826_PATH").unwrap());
    let marker = std::path::PathBuf::from(std::env::var_os("CFMD_CONT826_MARKER").unwrap());
    let profile: usize = std::env::var("CFMD_CONT826_PROFILE")
        .unwrap()
        .parse()
        .unwrap();
    let point: u8 = std::env::var("CFMD_CONT826_POINT")
        .unwrap()
        .parse()
        .unwrap();
    let encryption = if profile == 2 {
        kernel_durability::StorageEncryption::aes256_gcm_siv(
            kernel_durability::StorageEncryptionKey::try_new([0x75; 32]).unwrap(),
        )
    } else {
        kernel_durability::StorageEncryption::None
    };
    let (mut store, scan) = if profile == 0 {
        DurableRevisionStore::open(&path)
    } else {
        DurableRevisionStore::open_single_file_with_encryption(&path, &encryption)
    }
    .unwrap();
    let head = kernel_plan::replay_durable_revisions(
        store.checkpoint_revision().unwrap(),
        &scan,
        store.semantic_registry(),
    )
    .unwrap();
    kernel_plan::test_publish_selective_migration_retention_crash762(
        &mut store, &head, 10, point, &marker,
    )
    .unwrap();
    panic!("CONT826 Plan forest publication missed crash barrier {point}");
}

#[cfg(all(unix, feature = "test-crash697"))]
#[test]
fn cont826_independent_plan_forest_42_sigkill_and_historical_closure() {
    use std::os::unix::process::ExitStatusExt;
    use std::process::Command;
    use std::time::{Duration, Instant};

    for prefix in [1_u64, 2] {
        for profile in 0..3 {
            for point in 0_u8..7 {
                let path = std::env::temp_dir().join(format!(
                    "cfmd-cont826-plan-forest-{prefix}-{profile}-{point}-{}-{}",
                    std::process::id(),
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_nanos(),
                ));
                let encryption = if profile == 2 {
                    kernel_durability::StorageEncryption::aes256_gcm_siv(
                        kernel_durability::StorageEncryptionKey::try_new([0x75; 32]).unwrap(),
                    )
                } else {
                    kernel_durability::StorageEncryption::None
                };
                let (head, registry, _, txids, expired_markers, _) =
                    seed_mixed_retention_case_with_set_scan757(
                        &path,
                        prefix,
                        (profile != 0).then_some(&encryption),
                        false,
                        false,
                        false,
                        MaintainedScanFixture758::SetPredicateForest,
                    );
                let open = || {
                    if profile == 0 {
                        DurableRevisionStore::open(&path)
                    } else {
                        DurableRevisionStore::open_single_file_with_encryption(&path, &encryption)
                    }
                };
                let (initial, scan) = open().unwrap();
                assert_eq!(scan.durable_revision(), head.id());
                let previous_generation = initial.generation();
                let old_root = initial.causal_coverage_root();
                let specs = initial.materialization_specs().to_vec();
                assert_eq!(specs.len(), 3);
                assert!(initial.causal_output_checkpoint416().is_none());
                drop(initial);

                let marker = if profile == 0 {
                    path.join("cont826-ready")
                } else {
                    path.with_extension("cont826-ready")
                };
                let mut worker = Command::new(std::env::current_exe().unwrap())
                    .arg("--exact")
                    .arg("cont826_independent_plan_forest_sigkill_worker")
                    .env("CFMD_CONT826_WORKER", "1")
                    .env("CFMD_CONT826_PATH", &path)
                    .env("CFMD_CONT826_MARKER", &marker)
                    .env("CFMD_CONT826_PROFILE", profile.to_string())
                    .env("CFMD_CONT826_POINT", point.to_string())
                    .spawn()
                    .unwrap();
                let deadline = Instant::now() + Duration::from_secs(30);
                while !marker.exists() {
                    if let Some(status) = worker.try_wait().unwrap() {
                        panic!("CONT826 worker ended before Plan barrier {point}: {status}");
                    }
                    if Instant::now() >= deadline {
                        worker.kill().unwrap();
                        worker.wait().unwrap();
                        panic!("CONT826 worker timeout at Plan barrier {point}");
                    }
                    std::thread::sleep(Duration::from_millis(5));
                }
                assert_eq!(std::fs::read_to_string(&marker).unwrap(), point.to_string());
                worker.kill().unwrap();
                assert_eq!(worker.wait().unwrap().signal(), Some(9));
                std::fs::remove_file(&marker).unwrap();

                let published = point >= 5;
                let (mut recovered, scan) = open().unwrap();
                assert_eq!(
                    recovered.generation(),
                    previous_generation + u64::from(published)
                );
                assert_eq!(scan.durable_revision(), head.id());
                assert_eq!(
                    recovered.checkpoint_revision().unwrap().id(),
                    if published { head.id() } else { old_root }
                );
                assert_eq!(
                    recovered
                        .revision_effect_ideal(head.id())
                        .unwrap()
                        .unwrap()
                        .events()
                        .len(),
                    if published { 1 } else { prefix as usize + 1 }
                );
                assert_eq!(
                    recovered.transaction_outcome_at(IdempotencyEpoch::ZERO, txids[0]),
                    if published {
                        DurableTransactionOutcome::RetryHistoryExpired
                    } else {
                        DurableTransactionOutcome::Committed {
                            target_revision: RevisionId::new(old_root.raw() + 1),
                        }
                    }
                );
                assert_eq!(
                    recovered
                        .transaction_outcome_at(IdempotencyEpoch::ZERO, *txids.last().unwrap()),
                    DurableTransactionOutcome::Committed {
                        target_revision: head.id(),
                    }
                );
                if !published {
                    publish_selective_migration_retention748(&mut recovered, &head, 10).unwrap();
                }
                recovered.compact_obsolete_generations().unwrap();
                drop(recovered);

                for _ in 0..2 {
                    let (mut opened, scan) = open().unwrap();
                    assert_eq!(scan.durable_revision(), head.id());
                    assert_eq!(opened.checkpoint_revision().unwrap(), &head);
                    assert_eq!(opened.materialization_specs(), specs.as_slice());
                    assert!(opened.causal_output_checkpoint416().is_none());
                    assert_eq!(
                        opened
                            .revision_effect_ideal(head.id())
                            .unwrap()
                            .unwrap()
                            .events()
                            .len(),
                        1
                    );
                    let retained_id = *opened
                        .revision_effect_ideal(head.id())
                        .unwrap()
                        .unwrap()
                        .events()
                        .keys()
                        .next()
                        .unwrap();
                    let historical = opened
                        .historical_epoch_material(retained_id)
                        .unwrap()
                        .unwrap();
                    assert_eq!(
                        kernel_plan::replay_durable_revisions(
                            historical.checkpoint(),
                            historical.recovery_scan(),
                            historical.semantic_registry(),
                        )
                        .unwrap(),
                        head
                    );
                    assert!(historical.exact_physical_checkpoint721().is_some());
                    assert_eq!(
                        opened.transaction_outcome_at(IdempotencyEpoch::ZERO, txids[0]),
                        DurableTransactionOutcome::RetryHistoryExpired
                    );
                    drop(opened);
                    let runtime = if profile == 0 {
                        DurableRuntime::open(&path).unwrap()
                    } else {
                        DurableRuntime::open_with_storage_options(
                            &path,
                            &RuntimeStorageOptions::new(RuntimeDurabilityBackend::SingleFile)
                                .with_encryption(encryption.clone()),
                        )
                        .unwrap()
                    };
                    let snapshot = runtime.snapshot().unwrap();
                    for (spec, value) in specs.iter().zip([2_i64, 2, 12]) {
                        assert_eq!(
                            snapshot
                                .materialization(spec.id)
                                .unwrap()
                                .output_value(head.semantic_context(), &registry)
                                .unwrap()
                                .rows(),
                            &[vec![Value::I64(value)]]
                        );
                    }
                }
                let stored = if profile == 0 {
                    let blobs = std::fs::read_dir(&path)
                        .unwrap()
                        .filter_map(Result::ok)
                        .filter(|entry| entry.path().is_file())
                        .map(|entry| std::fs::read(entry.path()).unwrap())
                        .collect::<Vec<_>>();
                    std::fs::remove_dir_all(&path).unwrap();
                    blobs
                } else {
                    let bytes = vec![std::fs::read(&path).unwrap()];
                    std::fs::remove_file(&path).unwrap();
                    bytes
                };
                for blob in stored {
                    for old in expired_markers.iter().take(prefix as usize) {
                        assert!(!blob.windows(old.len()).any(|bytes| bytes == old.as_bytes()));
                    }
                }
                eprintln!(
                    "CONT826_INDEPENDENT_PLAN_SIGKILL_PASS prefix={prefix} profile={profile} point={point} published={published}"
                );
            }
        }
    }
}

#[test]
fn cont826_independent_remote_membership_fences_plan_selective_erasure() {
    use kernel_durability::{ReplicaId, ReplicationMembership, ReplicationMembershipChange};
    use std::collections::BTreeSet;

    for prefix in [1_u64, 2] {
        for profile in 0..3 {
            let path = std::env::temp_dir().join(format!(
                "cfmd-cont826-remote-pin-{prefix}-{profile}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos(),
            ));
            let encryption = if profile == 2 {
                kernel_durability::StorageEncryption::aes256_gcm_siv(
                    kernel_durability::StorageEncryptionKey::try_new([0x75; 32]).unwrap(),
                )
            } else {
                kernel_durability::StorageEncryption::None
            };
            let (head, _, _, txids, expired_markers, _) =
                seed_mixed_retention_case_with_set_scan757(
                    &path,
                    prefix,
                    (profile != 0).then_some(&encryption),
                    false,
                    false,
                    false,
                    MaintainedScanFixture758::SetPredicateForest,
                );
            let open = || {
                if profile == 0 {
                    DurableRevisionStore::open(&path)
                } else {
                    DurableRevisionStore::open_single_file_with_encryption(&path, &encryption)
                }
            };
            let (mut store, _) = open().unwrap();
            store
                .durably_install_replication_membership(ReplicationMembershipChange {
                    next: ReplicationMembership {
                        epoch: 1,
                        members: [ReplicaId::new(1), ReplicaId::new(2), ReplicaId::new(3)]
                            .into_iter()
                            .collect::<BTreeSet<_>>(),
                        quorum_size: 2,
                    },
                    acknowledged_by_previous: BTreeSet::new(),
                })
                .unwrap();
            let authority_pins827 = store.replication_retention_pins827();
            assert!(authority_pins827.is_pinned());
            assert!(
                authority_pins827.membership >= 2,
                "durable membership and its epoch must independently pin remote history"
            );
            assert!(
                authority_pins827.consensus >= 1,
                "current quorum availability must not be mistaken for a snapshot release"
            );
            assert_eq!(
                authority_pins827.causal, 0,
                "an empty replicated-effect map must not release a membership-owned source"
            );
            let persisted_bytes = || -> Vec<(String, Vec<u8>)> {
                if profile == 0 {
                    let mut entries = std::fs::read_dir(&path)
                        .unwrap()
                        .filter_map(Result::ok)
                        .filter(|entry| entry.path().is_file())
                        .map(|entry| {
                            (
                                entry.file_name().to_string_lossy().into_owned(),
                                std::fs::read(entry.path()).unwrap(),
                            )
                        })
                        .collect::<Vec<_>>();
                    entries.sort_by(|a, b| a.0.cmp(&b.0));
                    entries
                } else {
                    vec![("container".to_owned(), std::fs::read(&path).unwrap())]
                }
            };
            let before_attempt = persisted_bytes();
            if profile != 2 {
                for marker in expired_markers.iter().take(prefix as usize) {
                    assert!(before_attempt.iter().any(|(_, bytes)| {
                        bytes
                            .windows(marker.len())
                            .any(|window| window == marker.as_bytes())
                    }));
                }
            }
            let generation = store.generation();
            let original_coverage = store.causal_coverage_root();
            let original_ideal = store
                .revision_effect_ideal(head.id())
                .unwrap()
                .unwrap()
                .clone();
            let original_outcomes = txids
                .iter()
                .map(|id| store.transaction_outcome_at(IdempotencyEpoch::ZERO, *id))
                .collect::<Vec<_>>();
            assert!(
                publish_selective_migration_retention748(&mut store, &head, 10).is_err(),
                "remote member with a durable causal pin must prevent selective erasure"
            );
            assert_eq!(
                persisted_bytes(),
                before_attempt,
                "rejected remote-pinned cut must not rewrite any authoritative on-disk bytes"
            );
            assert_eq!(store.generation(), generation);
            assert_eq!(store.causal_coverage_root(), original_coverage);
            assert_eq!(
                store.revision_effect_ideal(head.id()).unwrap().unwrap(),
                original_ideal
            );
            drop(store);
            for _ in 0..2 {
                let (reopened, scan) = open().unwrap();
                assert_eq!(scan.durable_revision(), head.id());
                assert_eq!(reopened.generation(), generation);
                assert_eq!(reopened.causal_coverage_root(), original_coverage);
                assert_eq!(
                    reopened.revision_effect_ideal(head.id()).unwrap().unwrap(),
                    original_ideal
                );
                assert_eq!(reopened.current_replication_membership().unwrap().epoch, 1);
                let reopened_pins827 = reopened.replication_retention_pins827();
                assert!(reopened_pins827.is_pinned());
                assert_eq!(reopened_pins827.membership, authority_pins827.membership);
                assert_eq!(reopened_pins827.consensus, authority_pins827.consensus);
                assert_eq!(reopened_pins827.causal, authority_pins827.causal);
                for (id, outcome) in txids.iter().zip(&original_outcomes) {
                    assert_eq!(
                        &reopened.transaction_outcome_at(IdempotencyEpoch::ZERO, *id),
                        outcome
                    );
                }
            }
            if profile == 0 {
                std::fs::remove_dir_all(&path).unwrap();
            } else {
                std::fs::remove_file(&path).unwrap();
            }
            eprintln!("CONT826_REMOTE_PIN_FAIL_CLOSED_PASS prefix={prefix} profile={profile}");
        }
    }
}

#[test]
fn cont1046_native_migration_cut_checkpoint_continuity() {
    use kernel_plan::RevisionRelationMutation;
    use kernel_query::{RelExpr, RelationDelta};
    use kernel_revision::RowlessRevisionCandidate;
    for fixture in [
        MaintainedScanFixture758::SetPredicateForest,
        MaintainedScanFixture758::BagUnion,
    ] {
        for expired in [1_u64, 2] {
            for profile in 0..3 {
                let path = std::env::temp_dir().join(format!(
                    "cfmd-cont1046-migration-{profile}-{}-{}",
                    std::process::id(),
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_nanos()
                ));
                let encryption = if profile == 2 {
                    kernel_durability::StorageEncryption::aes256_gcm_siv(
                        kernel_durability::StorageEncryptionKey::try_new([0x75; 32]).unwrap(),
                    )
                } else {
                    kernel_durability::StorageEncryption::None
                };
                let (head, registry, _, txids, markers, base) =
                    seed_mixed_retention_case_with_set_scan757(
                        &path,
                        expired,
                        (profile != 0).then_some(&encryption),
                        false,
                        false,
                        false,
                        fixture,
                    );
                let open = || {
                    if profile == 0 {
                        DurableRevisionStore::open(&path)
                    } else {
                        DurableRevisionStore::open_single_file_with_encryption(&path, &encryption)
                    }
                };
                let native_open = || {
                    if profile == 0 {
                        DurableRuntime::<RowlessRevisionCandidate>::open_rowless_authority(&path)
                    } else {
                        DurableRuntime::<RowlessRevisionCandidate>::open_single_file_rowless_authority558(&path, &encryption)
                    }
                };
                let (mut store, _) = open().unwrap();
                publish_selective_migration_retention748(&mut store, &head, 10).unwrap();
                store.compact_obsolete_generations().unwrap();
                drop(store);
                let native = native_open().expect("native runtime after selective migration");
                native
                    .checkpoint_rowless458()
                    .expect("ordinary same-head checkpoint after selective migration");
                let relation = SemanticId::new(99_941);
                let delta = RelationDelta {
                    inserted: vec![vec![Value::I64(4)]],
                    removed: vec![],
                    result_type: RelExpr::Scan(relation)
                        .typecheck(head.semantic_context(), &registry)
                        .unwrap(),
                };
                let tx = ClientTransactionId::new(104600 + profile as u128);
                let next = RevisionId::new(head.id().raw() + 1);
                native
                    .commit_relation_data(
                        tx,
                        &[RevisionRelationMutation {
                            relation,
                            delta: &delta,
                            object_field_writes: &[],
                            authorization: kernel_durability::DurableRelationAuthorization::default(
                            ),
                        }],
                        next,
                    )
                    .unwrap();
                native
                    .checkpoint_rowless458()
                    .expect("ordinary checkpoint after append to selective migration");
                native.compact_obsolete_generations_rowless456().unwrap();
                drop(native);
                for _ in 0..2 {
                    let (mut store, scan) = open().unwrap();
                    assert_eq!(scan.base_revision(), next);
                    assert_eq!(scan.durable_revision(), next);
                    assert_eq!(
                        store.causal_coverage_root(),
                        RevisionId::new(base + expired)
                    );
                    for id in txids.iter().take(expired as usize) {
                        assert_eq!(
                            store.transaction_outcome_at(IdempotencyEpoch::ZERO, *id),
                            DurableTransactionOutcome::RetryHistoryExpired
                        );
                    }
                    assert_eq!(
                        store.transaction_outcome_at(IdempotencyEpoch::ZERO, tx),
                        DurableTransactionOutcome::Committed {
                            target_revision: next
                        }
                    );
                    let retained = *store.historical_epoch_anchors().keys().next().unwrap();
                    let history = store.historical_epoch_material(retained).unwrap().unwrap();
                    assert_eq!(
                        kernel_plan::replay_durable_revisions(
                            history.checkpoint(),
                            history.recovery_scan(),
                            history.semantic_registry()
                        )
                        .unwrap(),
                        head
                    );
                    drop(store);
                    let native = native_open().unwrap();
                    let snapshot = native.snapshot().unwrap();
                    assert_eq!(snapshot.revision_id(), next);
                    if matches!(fixture, MaintainedScanFixture758::BagUnion) {
                        let output = snapshot
                            .materialization(kernel_types::MaterializationId::new(99_975))
                            .unwrap()
                            .output_value(head.semantic_context(), &registry)
                            .unwrap();
                        let mut rows = output.rows().to_vec();
                        rows.sort_by_key(|row| match row[0] {
                            Value::I64(value) => value,
                            _ => unreachable!(),
                        });
                        assert_eq!(
                            rows,
                            [1, 2, 2, 4, 11, 12].map(|value| vec![Value::I64(value)])
                        );
                    }
                }
                if profile != 2 {
                    let files = if profile == 0 {
                        std::fs::read_dir(&path)
                            .unwrap()
                            .filter_map(Result::ok)
                            .filter(|entry| entry.path().is_file())
                            .map(|entry| std::fs::read(entry.path()).unwrap())
                            .collect::<Vec<_>>()
                    } else {
                        vec![std::fs::read(&path).unwrap()]
                    };
                    for marker in markers.iter().take(expired as usize) {
                        assert!(files.iter().all(|bytes| {
                            !bytes
                                .windows(marker.len())
                                .any(|window| window == marker.as_bytes())
                        }));
                    }
                }
                if profile == 0 {
                    std::fs::remove_dir_all(path).unwrap();
                } else {
                    std::fs::remove_file(path).unwrap();
                }
                eprintln!(
                    "CONT1046_MIGRATION_CHECKPOINT_CONTINUITY_PASS bag={} expired={expired} profile={profile}",
                    matches!(fixture, MaintainedScanFixture758::BagUnion)
                );
            }
        }
    }
}

#[test]
fn cont1046_native_migration_after_retention_cut() {
    use kernel_revision::RowlessRevisionCandidate;
    for profile in 0..3 {
        let path = std::env::temp_dir().join(format!(
            "cfmd-cont1046-new-migration-{profile}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let encryption = if profile == 2 {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x75; 32]).unwrap(),
            )
        } else {
            kernel_durability::StorageEncryption::None
        };
        let (head, registry, context, txids, markers, base) =
            seed_mixed_retention_case_with_set_scan757(
                &path,
                1,
                (profile != 0).then_some(&encryption),
                false,
                false,
                false,
                MaintainedScanFixture758::SetPredicateForest,
            );
        let open = || {
            if profile == 0 {
                DurableRevisionStore::open(&path)
            } else {
                DurableRevisionStore::open_single_file_with_encryption(&path, &encryption)
            }
        };
        let native_open = || {
            if profile == 0 {
                DurableRuntime::<RowlessRevisionCandidate>::open_rowless_authority(&path)
            } else {
                DurableRuntime::<RowlessRevisionCandidate>::open_single_file_rowless_authority558(
                    &path,
                    &encryption,
                )
            }
        };
        let (mut store, _) = open().unwrap();
        publish_selective_migration_retention748(&mut store, &head, 10).unwrap();
        store.compact_obsolete_generations().unwrap();
        drop(store);
        let native = native_open().unwrap();
        let mut target = context.clone();
        target.schema.revision = SchemaRevisionId::new(context.schema.revision.raw() + 1);
        let program =
            kernel_transport::SchemaMigrationProgram::new(target.clone(), Vec::new(), Vec::new());
        let complement = DurableMigrationComplement::from_capsule(
            kernel_lens::ComplementCapsule {
                source_schema: context.schema.revision,
                target_schema: target.schema.revision,
                lens_spec: kernel_lens::LensSpecId(SemanticId::new(104610)),
                semantic_pins: kernel_lens::SemanticManifestId(SemanticId::new(104611)),
                encoding_version: 1,
                complement: Value::Text("cont1046-new-forever".into()),
            },
            kernel_lens::ComplementRetention::Forever,
        );
        let next = RevisionId::new(head.id().raw() + 1);
        let tx = ClientTransactionId::new(104620 + profile as u128);
        native
            .migrate_schema_source_native621(tx, next, &program, &complement)
            .expect("new migration after selective cut");
        native
            .checkpoint_rowless458()
            .expect("checkpoint of new migration after selective cut");
        native.compact_obsolete_generations_rowless456().unwrap();
        drop(native);
        let expected = program
            .verify(&context, &registry)
            .unwrap()
            .transport_revision(&head, next, &registry)
            .unwrap();
        for pass in 0..2 {
            let (mut store, scan) = open().unwrap();
            assert_eq!(scan.durable_revision(), next);
            assert_eq!(store.causal_coverage_root(), RevisionId::new(base + 1));
            assert_eq!(
                store.transaction_outcome_at(IdempotencyEpoch::ZERO, txids[0]),
                DurableTransactionOutcome::RetryHistoryExpired
            );
            assert_eq!(
                store.transaction_outcome_at(IdempotencyEpoch::ZERO, tx),
                DurableTransactionOutcome::Committed {
                    target_revision: next
                }
            );
            let ids = store
                .historical_epoch_anchors()
                .keys()
                .copied()
                .collect::<Vec<_>>();
            assert_eq!(ids.len(), 2);
            let first = store.historical_epoch_material(ids[0]).unwrap().unwrap();
            assert_eq!(first.checkpoint().id(), RevisionId::new(base + 1));
            assert_eq!(
                kernel_plan::replay_durable_revisions(
                    first.checkpoint(),
                    first.recovery_scan(),
                    first.semantic_registry()
                )
                .unwrap(),
                head
            );
            let second = store.historical_epoch_material(ids[1]).unwrap().unwrap();
            assert_eq!(second.checkpoint().id(), head.id());
            assert_eq!(
                kernel_plan::replay_durable_revisions(
                    second.checkpoint(),
                    second.recovery_scan(),
                    second.semantic_registry()
                )
                .unwrap(),
                expected
            );
            assert_eq!(store.checkpoint_revision().unwrap(), &expected);
            drop(store);
            let native = native_open().unwrap();
            assert_eq!(native.snapshot().unwrap().revision_id(), next);
            if pass == 0 {
                native
                    .checkpoint_rowless458()
                    .expect("second rotation with two differently based archives");
                native.compact_obsolete_generations_rowless456().unwrap();
            }
        }
        if profile != 2 {
            let files = if profile == 0 {
                std::fs::read_dir(&path)
                    .unwrap()
                    .filter_map(Result::ok)
                    .filter(|entry| entry.path().is_file())
                    .map(|entry| std::fs::read(entry.path()).unwrap())
                    .collect::<Vec<_>>()
            } else {
                vec![std::fs::read(&path).unwrap()]
            };
            assert!(files.iter().all(|bytes| {
                !bytes
                    .windows(markers[0].len())
                    .any(|window| window == markers[0].as_bytes())
            }));
        }
        if profile == 0 {
            std::fs::remove_dir_all(path).unwrap();
        } else {
            std::fs::remove_file(path).unwrap();
        }
        eprintln!("CONT1046_NEW_MIGRATION_PASS profile={profile}");
    }
}
