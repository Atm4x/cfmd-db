use super::*;
use crate::store::replay_cut_h0001::PinnedCausalLedgerH0007;

#[test]
fn parallel_history_h0007_ledger_pin_exact_replay_and_staleness() {
    for profile in 0..3 {
        let root = test_dir(&format!("h0007-ledger-{profile}"));
        let path = root.join("db");
        let (base, registry, relation) = setup_revision(1_870_000, &[1, 2]);
        let encryption = crate::StorageEncryption::aes256_gcm_siv(
            crate::StorageEncryptionKey::try_new([0x77; 32]).unwrap(),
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
        let mut targets = Vec::new();
        for batch in 0..8 {
            let mut group = Vec::new();
            for item in 1..=8 {
                let offset = batch * 8 + item;
                let (next, desc) = transition_from(
                    &head,
                    &registry,
                    relation,
                    base.id().raw() + 2 * offset,
                    offset as i64 + 2,
                );
                targets.push(next.id());
                head = next;
                group.push(desc);
            }
            store.durably_commit_group(&group).unwrap();
        }
        assert_eq!(store.revision_effects.len(), targets.len());
        assert_eq!(store.revision_effect_frontiers.len(), targets.len() + 1);
        let replay = |store: &DurableRevisionStore| {
            let material = store
                .pin_replay_read_source_h0006()
                .unwrap()
                .read()
                .unwrap()
                .0;
            let meta = material.metadata();
            let state = super::super::causal_ledger::recover_revision_effect_state(
                meta.causal_coverage_root,
                meta.revision_effects.clone(),
                meta.revision_effect_frontiers.clone(),
                material.recovery_scan(),
            )
            .unwrap();
            super::super::causal_ledger::validate_revision_effect_state(
                state.0, &state.1, &state.2,
            )
            .unwrap();
            state
        };
        let independently_read = replay(&store);
        let pin = PinnedCausalLedgerH0007::capture(&store);
        pin.certify_exact(&independently_read).unwrap();
        pin.certify_current(&store).unwrap();
        // Independent dense oracle: every target has a single original effect,
        // with the previous target's exact frontier (the base frontier is empty).
        let effects: BTreeMap<_, _> = store
            .revision_effects
            .iter()
            .map(|(id, record)| (*id, record.clone()))
            .collect();
        let frontiers: BTreeMap<_, _> = store
            .revision_effect_frontiers
            .iter()
            .map(|(revision, ids)| (*revision, ids.clone()))
            .collect();
        let mut previous = base.id();
        for revision in &targets {
            let ids = &frontiers[revision];
            assert_eq!(ids.len(), 1);
            let record = &effects[ids.first().unwrap()];
            assert_eq!(record.source_revision, previous);
            assert_eq!(record.target_revision, *revision);
            assert_eq!(record.prerequisites, frontiers[&previous]);
            previous = *revision;
        }
        for start in [0, 1, 15, 31, 63, 64] {
            let source = if start == 0 {
                base.id()
            } else {
                targets[start - 1]
            };
            let page = store
                .watch_forward_page934(source, head.id(), 7)
                .unwrap()
                .unwrap();
            assert_eq!(
                page.iter().map(|r| r.target_revision).collect::<Vec<_>>(),
                targets
                    .iter()
                    .skip(start)
                    .take(7)
                    .copied()
                    .collect::<Vec<_>>()
            );
            assert_eq!(
                store
                    .certify_watch_forward_lineage934(source, head.id())
                    .unwrap(),
                Some(targets.len() - start)
            );
        }
        // Independently reconstruct equal values with a different insertion
        // order. Exact equality is not mistaken for root ownership.
        let reverse: crate::store::CausalEffectsH0007 =
            effects.iter().rev().map(|(k, v)| (*k, v.clone())).collect();
        let reverse_frontiers: crate::store::CausalFrontiersH0007 = frontiers
            .iter()
            .rev()
            .map(|(k, v)| (*k, v.clone()))
            .collect();
        pin.certify_exact(&(base.id(), reverse.clone(), reverse_frontiers.clone()))
            .unwrap();
        assert!(!reverse.shares_root_with(&store.revision_effects));
        let saved = (
            store.causal_coverage_root,
            store.revision_effects.clone(),
            store.revision_effect_frontiers.clone(),
        );
        let first = *effects.keys().next().unwrap();
        let read_pin = store.pin_causal_history1239();
        let original_projection = store
            .project_revision_effect_ideal639(head.id(), |r| {
                (
                    r.id,
                    r.source_revision,
                    r.target_revision,
                    r.prerequisites.clone(),
                )
            })
            .unwrap()
            .unwrap();
        let original_records = store
            .revision_effect_records_for_revision(head.id())
            .unwrap()
            .unwrap();
        assert_eq!(
            read_pin
                .read1239()
                .project_revision_effect_ideal639(head.id(), |r| (
                    r.id,
                    r.source_revision,
                    r.target_revision,
                    r.prerequisites.clone()
                ))
                .unwrap()
                .unwrap(),
            original_projection
        );
        assert!(
            read_pin
                .read1239()
                .revision_effect_records_for_revision(head.id())
                .unwrap()
                .unwrap()
                .iter()
                .zip(&original_records)
                .all(|(a, b)| Arc::ptr_eq(a, b))
        );
        let original_wal = store.wal.native_ref().unwrap().state().root;
        for variant in 0..5 {
            match variant {
                0 => {
                    Arc::make_mut(store.revision_effects.get_mut(&first).unwrap()).transaction_id =
                        ClientTransactionId::new(999_999)
                }
                1 => {
                    store
                        .revision_effect_frontiers
                        .get_mut(&targets[2])
                        .unwrap()
                        .insert(RevisionEffectId(999_999));
                }
                2 => store.causal_coverage_root = targets[1],
                3 => {
                    store.revision_effects.remove(&first);
                }
                _ => {
                    store.revision_effect_frontiers.remove(&targets[7]);
                }
            }
            assert_eq!(store.wal.native_ref().unwrap().state().root, original_wal);
            assert!(pin.certify_current(&store).is_err());
            assert!(
                PinnedCausalLedgerH0007::capture(&store)
                    .certify_exact(&independently_read)
                    .is_err()
            );
            (
                store.causal_coverage_root,
                store.revision_effects,
                store.revision_effect_frontiers,
            ) = saved.clone();
            pin.certify_current(&store).unwrap();
        }
        // Concurrent writer appends with the original roots pinned, then the
        // old replay is still exact on its own pin, but cannot publish live.
        let (next, desc) = transition_from(&head, &registry, relation, head.id().raw() + 2, 100);
        store.durably_commit_group(&[desc]).unwrap();
        pin.certify_exact(&independently_read).unwrap();
        assert!(pin.certify_current(&store).is_err());
        let live = PinnedCausalLedgerH0007::capture(&store);
        live.certify_exact(&replay(&store)).unwrap();
        store.rotate_checkpoint(&next).unwrap();
        live.certify_current(&store).unwrap();
        live.certify_exact(&replay(&store)).unwrap();
        // A legitimate release changes the floor even at the same head.
        store
            .release_causal_history_before_head(&next)
            .unwrap()
            .unwrap();
        assert!(live.certify_current(&store).is_err());
        assert!(store.revision_effects.is_empty());
        // An already-linearized detached read may finish on the old roots.
        // A newly acquired cut must observe the retired floor, even at the same head.
        assert_eq!(read_pin.read1239().coverage_root(), base.id());
        assert_eq!(
            read_pin
                .read1239()
                .certify_watch_forward_lineage934(base.id(), head.id())
                .unwrap(),
            Some(64)
        );
        assert_eq!(
            read_pin
                .read1239()
                .watch_forward_page934(base.id(), head.id(), 7)
                .unwrap()
                .unwrap()
                .len(),
            7
        );
        assert_eq!(
            read_pin
                .read1239()
                .project_revision_effect_ideal639(head.id(), |r| (
                    r.id,
                    r.source_revision,
                    r.target_revision,
                    r.prerequisites.clone()
                ))
                .unwrap()
                .unwrap(),
            original_projection
        );
        assert_eq!(
            store.pin_causal_history1239().read1239().coverage_root(),
            next.id()
        );
        assert_eq!(
            store
                .pin_causal_history1239()
                .read1239()
                .certify_watch_forward_lineage934(base.id(), next.id())
                .unwrap(),
            None
        );

        let released = PinnedCausalLedgerH0007::capture(&store);
        released.certify_exact(&replay(&store)).unwrap();
        drop(store);
        let (reopened, _) = match profile {
            0 => DurableRevisionStore::open(&path),
            1 => DurableRevisionStore::open_single_file(&path),
            _ => DurableRevisionStore::open_single_file_with_encryption(&path, &encryption),
        }
        .unwrap();
        released.certify_exact(&replay(&reopened)).unwrap();
        assert_eq!(reopened.causal_coverage_root(), next.id());
        assert!(reopened.revision_effects.is_empty());
        assert_eq!(reopened.revision_effect_frontiers.len(), 1);
        drop(reopened);
        fs::remove_dir_all(root).unwrap();
        eprintln!(
            "H0007_LEDGER profile={profile} 65 effects, 5 same-WAL hostile edits, append/rotation/release/reopen PASS"
        );
    }
}
