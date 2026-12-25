use super::*;
use crate::domain::{DurableClientIntent, DurableTransactionKey};
use crate::store::retry_history::PinnedRetryH0008;

#[test]
fn parallel_history_h0008_retry_roots_prepare_and_expiry() {
    for profile in 0..3 {
        let root = test_dir(&format!("h0008-retry-{profile}"));
        let path = root.join("db");
        let (base, registry, relation) = setup_revision(1_880_000, &[1, 2]);
        let encryption = crate::StorageEncryption::aes256_gcm_siv(
            crate::StorageEncryptionKey::try_new([0x78; 32]).unwrap(),
        );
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
        let mut head = base.clone();
        for item in 1..=32 {
            let (next, descriptor) = transition_from(
                &head,
                &registry,
                relation,
                base.id().raw() + 2 * item,
                item as i64 + 2,
            );
            store.durably_commit_group(&[descriptor]).unwrap();
            head = next;
        }
        assert_eq!(store.committed_transactions.len(), 32);
        let pin = PinnedRetryH0008::capture(&store);
        let old = store.committed_transactions.clone();
        let material = store
            .pin_replay_read_source_h0006()
            .unwrap()
            .read()
            .unwrap()
            .0;
        let meta = material.metadata();
        let ledger = super::super::causal_ledger::recover_revision_effect_state(
            meta.causal_coverage_root,
            meta.revision_effects.clone(),
            meta.revision_effect_frontiers.clone(),
            material.recovery_scan(),
        )
        .unwrap();
        let prepared = pin.prepare_retirement(&ledger.1, ledger.0).unwrap();
        assert_eq!(prepared.examined, 32);
        assert_eq!(prepared.sealed, 32);
        let prepared = prepared.into_root();
        assert_eq!(prepared.len(), old.len());
        for (key, previous) in &old {
            let now = prepared.get(key).unwrap();
            assert!(previous.shared_effect().is_some());
            assert!(now.shared_effect().is_none());
            assert_eq!(now.target_revision(), previous.target_revision());
            assert_eq!(
                now.borrowed_client_intent(),
                previous.borrowed_client_intent()
            );
            let independently_read = material
                .recovery_scan()
                .committed_transactions()
                .get(key)
                .unwrap();
            assert_eq!(
                independently_read.borrowed_client_intent(),
                now.borrowed_client_intent()
            );
        }
        pin.certify_current(&store).unwrap();
        assert!(old.shares_root_with(&store.committed_transactions));
        let original_wal = store.wal.native_ref().unwrap().state().root;
        // Identical values rebuilt under a different owner do not admit a stale plan.
        store.committed_transactions = old.iter().rev().map(|(k, v)| (*k, v.clone())).collect();
        assert_eq!(store.committed_transactions, old);
        assert!(pin.certify_current(&store).is_err());
        store.committed_transactions = old.clone();
        let first = *old.keys().next().unwrap();
        let wrong_key =
            DurableTransactionKey::new(first.epoch, ClientTransactionId::new(9_999_999));
        store
            .committed_transactions
            .insert(wrong_key, old[&first].clone());
        assert!(pin.certify_current(&store).is_err());
        assert!(
            PinnedRetryH0008::capture(&store)
                .prepare_retirement(&ledger.1, ledger.0)
                .is_err()
        );
        store.committed_transactions = old.clone();
        // Same-WAL change of the retired-key set is independently detected.
        store.retired_retry_keys744.insert(wrong_key);
        assert!(pin.certify_current(&store).is_err());
        store.retired_retry_keys744 = Default::default();
        assert_eq!(store.wal.native_ref().unwrap().state().root, original_wal);
        pin.certify_current(&store).unwrap();
        // A real no-revision intent seal changes the retry root without changing head.
        let intent = DurableClientIntent::RelationData {
            semantic_revision: head.semantic_revision(),
            relation_mutations: Vec::new().into(),
            guard_digest: None,
            retention805: None,
        };
        store
            .durably_seal_satisfied_client_intent(wrong_key.transaction_id, intent.clone())
            .unwrap();
        assert_eq!(store.durable_head(), head.id());
        assert!(pin.certify_current(&store).is_err());
        let sealed = PinnedRetryH0008::capture(&store);
        let actual = sealed.prepare_retirement(&ledger.1, ledger.0).unwrap();
        assert_eq!(actual.examined, 33);
        assert_eq!(actual.sealed, 32);
        let actual = actual.into_root();
        assert_eq!(
            actual.get(&wrong_key).unwrap().borrowed_client_intent(),
            DurableCommittedTransaction::from_client_intent(head.id(), intent.clone())
                .borrowed_client_intent()
        );
        store
            .release_causal_history_before_head(&head)
            .unwrap()
            .unwrap();
        assert_eq!(store.committed_transactions, actual);
        assert!(
            store
                .committed_transactions
                .values()
                .all(|v| v.shared_effect().is_none())
        );
        store.compact_obsolete_generations().unwrap();
        drop(store);
        let (mut reopened, _) = match profile {
            0 => DurableRevisionStore::open(&path),
            1 => DurableRevisionStore::open_single_file(&path),
            _ => DurableRevisionStore::open_single_file_with_encryption(&path, &encryption),
        }
        .unwrap();
        assert_eq!(reopened.committed_transactions, actual);
        assert_eq!(
            reopened
                .durably_seal_satisfied_client_intent(wrong_key.transaction_id, intent)
                .unwrap(),
            crate::DurableSatisfiedIntentSealOutcome::AlreadySealed {
                revision: head.id()
            }
        );
        let before_epoch = PinnedRetryH0008::capture(&reopened);
        let wal = reopened.wal.native_ref().unwrap().state().root;
        reopened
            .advance_idempotency_epoch(IdempotencyEpoch::new(1))
            .unwrap();
        assert!(before_epoch.certify_current(&reopened).is_err());
        let before_expiry = PinnedRetryH0008::capture(&reopened);
        assert_eq!(
            reopened
                .expire_retry_history_before(IdempotencyEpoch::new(1))
                .unwrap(),
            33
        );
        assert!(before_expiry.certify_current(&reopened).is_err());
        assert_eq!(reopened.wal.native_ref().unwrap().state().root, wal);
        assert_eq!(
            reopened.transaction_outcome_at(IdempotencyEpoch::ZERO, first.transaction_id),
            crate::DurableTransactionOutcome::RetryHistoryExpired
        );
        reopened.rotate_checkpoint(&head).unwrap();
        drop(reopened);
        let (reopened, _) = match profile {
            0 => DurableRevisionStore::open(&path),
            1 => DurableRevisionStore::open_single_file(&path),
            _ => DurableRevisionStore::open_single_file_with_encryption(&path, &encryption),
        }
        .unwrap();
        assert!(reopened.committed_transactions.is_empty());
        assert_eq!(reopened.minimum_retry_epoch(), IdempotencyEpoch::new(1));
        drop(reopened);
        fs::remove_dir_all(root).unwrap();
        eprintln!(
            "H0008_RETRY profile={profile} 32 committed + seal, independent retirement, same-WAL expiry, cold retry PASS"
        );
    }
}

#[test]
fn parallel_history_h0008_prepared_retry_publication_errors() {
    use crate::single_file::SingleFileCheckpointFaultPoint as Point;
    use crate::store::replay_cut_h0001::PinnedCausalLedgerH0007;
    for profile in 0..3 {
        for published in [false, true] {
            let root = test_dir(&format!("h0008-error-{profile}-{published}"));
            let path = root.join("db");
            let (base, registry, relation) = setup_revision(1_890_000, &[1]);
            let encryption = crate::StorageEncryption::aes256_gcm_siv(
                crate::StorageEncryptionKey::try_new([0x78; 32]).unwrap(),
            );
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
            let (head, desc) = transition_from(&base, &registry, relation, base.id().raw() + 2, 2);
            store.durably_commit_group(&[desc]).unwrap();
            let ledger = PinnedCausalLedgerH0007::capture(&store);
            let retry = PinnedRetryH0008::capture(&store);
            let original = store.committed_transactions.clone();
            let prepared = retry
                .prepare_retirement(&store.revision_effects, store.causal_coverage_root)
                .unwrap();
            let generation = store.generation();
            let point = match (profile, published) {
                (0, false) => StoreFaultPoint::AfterPendingManifestSync,
                (0, true) => StoreFaultPoint::AfterManifestRename,
                (_, false) => StoreFaultPoint::SingleFileCheckpoint(Point::AfterGenerationSynced),
                (_, true) => StoreFaultPoint::SingleFileCheckpoint(Point::AfterRootWritten),
            };
            assert!(
                store
                    .test_release_prepared_retry_h0008(
                        &head,
                        &ledger,
                        &retry,
                        &prepared,
                        &mut ErrorFault { target: point }
                    )
                    .is_err()
            );
            if profile == 0 && !published {
                assert!(!store.requires_recovery());
                ledger.certify_current(&store).unwrap();
                retry.certify_current(&store).unwrap();
                assert!(store.committed_transactions.shares_root_with(&original));
                assert_eq!(store.generation(), generation);
            } else {
                assert!(store.requires_recovery());
                assert!(store.rotate_checkpoint(&head).is_err());
            }
            drop(store);
            let (mut reopened, scan) = match profile {
                0 => DurableRevisionStore::open(&path),
                1 => DurableRevisionStore::open_single_file(&path),
                _ => DurableRevisionStore::open_single_file_with_encryption(&path, &encryption),
            }
            .unwrap();
            assert_eq!(scan.durable_revision(), head.id());
            if published {
                assert_eq!(reopened.causal_coverage_root(), head.id());
                assert_eq!(reopened.committed_transactions, *prepared.root());
                assert!(
                    reopened
                        .committed_transactions
                        .values()
                        .all(|v| v.shared_effect().is_none())
                );
                assert!(
                    reopened
                        .release_causal_history_before_head(&head)
                        .unwrap()
                        .is_none()
                );
            } else {
                assert_eq!(reopened.causal_coverage_root(), base.id());
                assert_eq!(reopened.committed_transactions, original);
                assert!(
                    reopened
                        .committed_transactions
                        .values()
                        .all(|v| v.shared_effect().is_some())
                );
                assert!(
                    reopened
                        .release_causal_history_before_head(&head)
                        .unwrap()
                        .is_some()
                );
                assert_eq!(reopened.committed_transactions, *prepared.root());
            }
            drop(reopened);
            fs::remove_dir_all(root).unwrap();
            eprintln!("H0008_PUBLICATION_ERROR profile={profile} published={published} PASS");
        }
    }
}
