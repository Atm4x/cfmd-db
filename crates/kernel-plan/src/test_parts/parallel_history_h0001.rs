fn parallel_history_h0001_store(path: &std::path::Path, mode: u64)
    -> (kernel_durability::DurableRevisionStore, kernel_durability::RecoveryScan)
{
    if mode == 0 { kernel_durability::DurableRevisionStore::open(path).unwrap() }
    else { kernel_durability::DurableRevisionStore::open_single_file_with_encryption(path, &cont1115_bootstrap_encryption(mode)).unwrap() }
}

fn parallel_history_h0001_case(mode: u64, archived: bool, backup_test: bool) {
    parallel_history_h0005_case(mode, archived, backup_test, false);
}

fn parallel_history_h0005_case(mode: u64, archived: bool, backup_test: bool, interleave: bool) {
    use crate::SourceIssuedFiniteRelationEdit657;
    let base = 1_810_000 + mode * 100 + if archived { 500 } else { 0 } + if backup_test { 2000 } else { 0 } + if interleave { 4000 } else { 0 };
    let (mut context, registry, left, right, eq) = two_relation_context();
    context.schema = Schema::new(context.schema.revision);
    for relation in [left, right] {
        context.schema.define_relation(RelationDef { id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::I64); 2],
            semantics: RelationSemantics::Bag { column_equivalences: vec![eq; 2] },
        }).unwrap();
    }
    let id = MaterializationId::new(u128::from(base + 1));
    let query = cont1131_tree_queries(left, right, eq, true)[0].clone();
    let row = |key| vec![Value::I64(key % 2), Value::I64(key)];
    let mut model = kernel_model::FiniteModel::default();
    let mut physical = PhysicalStore::default();
    let mut layouts = BTreeMap::new();
    for relation in [left, right] {
        let rows = [7, 8, 7, 9].into_iter().map(row).collect::<Vec<_>>();
        model.relations.insert(relation, rows.clone());
        physical.install(relation, LayoutBinding::RECOVERY_ROW_STORE, NativeRelation::row_store(rows)).unwrap();
        layouts.insert(relation, LayoutBinding::RECOVERY_ROW_STORE);
    }
    let revision = kernel_revision::Revision::build(RevisionId::new(base), &context, &registry,
        kernel_model::DatabaseState { model, ..Default::default() }).unwrap();
    let bundle = RuntimeRevisionBundle::build(revision, physical, layouts,
        &[RuntimeMaterializationSpec { id, query: query.clone() }], &registry).unwrap();
    let mut oracle = cont1131_tree_coordinates(bundle.physical_direct_root(), left, right, 0, true);
    let dir = durable_test_dir(&format!("parallel-history-h0001-{mode}-{archived}"));
    let path = if mode == 0 { dir.clone() } else { dir.with_extension("cfmd") };
    let storage = RuntimeStorageOptions::new(if mode == 0 { RuntimeDurabilityBackend::Directory }
        else { RuntimeDurabilityBackend::SingleFile }).with_encryption(cont1115_bootstrap_encryption(mode));
    let full = DurableRuntime::create_with_storage_options(bundle, &path, &registry, &storage).unwrap();
    full.checkpoint().unwrap();
    let mut native = full.into_rowless_authority().unwrap();
    let mut previous_proof = None;
    let mut committed_intents = Vec::new();
    for (round, edits) in [
        vec![(right, 7, true), (left, 8, true), (right, 9, false)],
        vec![(right, 9, true), (left, 7, false), (left, 7, true)],
    ].into_iter().enumerate() {
        for (ordinal, (relation, key, insert)) in edits.into_iter().enumerate() {
            let snap = native.snapshot().unwrap();
            let old = cont1131_tree_coordinates(snap.physical_direct_root(), left, right, 0, true);
            let leaf = snap.physical_direct_root().relation(relation).unwrap();
            let removed = if insert { vec![] } else { vec![(leaf.occurrence().iter_occurrence_handles_in_logical_order()
                .find(|h| leaf.row(*h) == Some(row(key))).unwrap(), row(key))] };
            let edit = SourceIssuedFiniteRelationEdit657 { relation, removed, updated: vec![],
                created: if insert { vec![row(key)] } else { vec![] } };
            let source = snap.revision_id();
            let target = RevisionId::new(source.raw() + 1);
            let effect = native.issue_source_issued_finite_effect657(source, target, &[edit]).unwrap();
            drop(snap);
            let tx = ClientTransactionId::new(u128::from(base + 10 + round as u64 * 3 + ordinal as u64));
            let stream_suffix = interleave && round == 1 && ordinal == 0;
            if stream_suffix { native.test_begin_replay_stream_h0005(); }
            if interleave && ordinal == 1 {
                let mut wrote = false;
                let result = native.test_release_causal_history_interleaved_h0005(&mut || {
                    assert!(matches!(native.commit_source_issued_finite655(tx, &effect).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
                    wrote = true;
                });
                assert!(wrote);
                assert!(matches!(result, Err(DurableRuntimeCheckpointError::Durability(kernel_durability::DurabilityError::Protocol {
                    reason: "verified replay cut no longer matches the live runtime root", .. }))));
                assert_eq!(native.snapshot().unwrap().revision_id(), target);
                println!("H0005_COMPETING_COMMIT profile={mode} round={round} PASS");
            } else {
                assert!(matches!(native.commit_source_issued_finite655(tx, &effect).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
            }
            if stream_suffix {
                native.test_finish_replay_stream_h0005(source);
                drop(native);
                let (store, scan) = parallel_history_h0001_store(&path, mode);
                assert_eq!(scan.base_revision(), source);
                assert_eq!(scan.durable_revision(), target);
                assert_eq!(scan.committed().len(), 1);
                let current = store.current_persisted_material1047().unwrap();
                assert_eq!(current.replay_cut_authority_h0001(), previous_proof.as_ref());
                drop(current); drop(store);
                native = cont1115_bootstrap_open(&path, mode);
                println!("H0005_STREAM_SUFFIX profile={mode} PASS");
            }
            committed_intents.push((tx, effect));
            let snap = native.snapshot().unwrap();
            let new = cont1131_tree_coordinates(snap.physical_direct_root(), left, right, 0, true);
            for (_, value) in cont1127_coordinate_surplus(&old, &new) {
                let pos = oracle.iter().position(|v| v.1 == value).unwrap();
                oracle.remove(pos);
            }
            oracle.extend(cont1127_coordinate_surplus(&new, &old));
            cont1127_check_coordinates(snap.materialization(id).unwrap(), &oracle);
            drop(snap);
            if archived && ordinal < 2 {
                if interleave && ordinal == 1 {
                    let mut rotated = false;
                    let result = native.test_release_causal_history_interleaved_h0005(&mut || {
                        native.checkpoint_rowless458().unwrap();
                        native.compact_obsolete_generations_rowless456().unwrap();
                        rotated = true;
                    });
                    assert!(rotated);
                    assert!(matches!(result, Err(DurableRuntimeCheckpointError::Durability(kernel_durability::DurabilityError::Protocol {
                        reason: "verified replay cut is stale or belongs to another store", .. }))));
                    assert_eq!(native.snapshot().unwrap().revision_id(), target);
                    println!("H0005_COMPETING_ROTATION profile={mode} round={round} PASS");
                } else {
                    native.checkpoint_rowless458().unwrap();
                    native.compact_obsolete_generations_rowless456().unwrap();
                }
                drop(native);
                native = cont1115_bootstrap_open(&path, mode);
            }
        }
        let snap = native.snapshot().unwrap();
        let image = kernel_durability::DurablePhysicalCheckpointImage { revision: snap.revision_id(),
            schema_revision: context.schema.revision, relations: snap.physical_direct_root().durable_physical_images324().unwrap() };
        let issued = snap.root().durable_causal_checkpoint416(&image, &registry).unwrap().unwrap();
        assert!(issued.images[0].is_key_product1136());
        assert!(!oracle.is_empty());
        let bytes = &issued.images[0].bytes;
        let frontier = u64::from_le_bytes(bytes[32..40].try_into().unwrap());
        let payload = &bytes[72..bytes.len()-32];
        let mut forged_generation = payload.to_vec();
        let generation = u64::from_le_bytes(payload[40..48].try_into().unwrap());
        forged_generation[40..48].copy_from_slice(&(generation+1).to_le_bytes());
        let mut forged_handle = payload.to_vec();
        forged_handle[32..40].copy_from_slice(&u64::MAX.to_le_bytes());
        let specs = vec![kernel_durability::DurableMaterializationSpec { id, query: query.clone() }];
        let forged = [(frontier, forged_generation.as_slice()), (frontier, forged_handle.as_slice()),
            (frontier+1, payload), (frontier, &payload[..payload.len()-1])].into_iter().map(|(f,p)| {
                let mut candidate = issued.clone();
                candidate.images[0] = kernel_durability::DurableCausalCheckpoint416::encode_key_product1187(&image, id, &query, f, p).unwrap();
                assert!(candidate.validate416(&image, &specs).is_ok());
                candidate
            }).collect::<Vec<_>>();
        let target = snap.revision_id();
        drop(snap);
        if backup_test && round == 1 {
            parallel_history_h0003_backup(&native, &path.with_extension("h0003-successor.cfmd"), mode,
                &issued, id, &oracle, &committed_intents, None, true);
        }
        drop(native);
        let (store, scan) = parallel_history_h0001_store(&path, mode);
        assert_eq!(scan.committed().len(), if archived {1} else {3});
        let active = store.current_persisted_material1047().unwrap();
        let before = if archived {
            let segments = store.early_source_segments1034().unwrap();
            assert_eq!(segments.iter().map(|s| s.source_generations).sum::<u64>(), 2);
            assert_eq!(segments.iter().map(|s| s.commits).sum::<usize>(), 2);
            println!("H0002 three source generations profile={mode} round={round} archived={segments:?} active={}",store.generation());
            store.early_source_transcript1034().unwrap().unwrap().append_contiguous1109(active).unwrap()
        } else { active };
        assert_eq!(crate::runtime_impl::certify_archived_replayed_causal_head788(&before, &issued), Ok(1));
        for bad in &forged { assert!(crate::runtime_impl::certify_archived_replayed_causal_head788(&before, bad).is_err()); }
        let source_generation = store.generation();
        if let Some(proof) = previous_proof { assert_eq!(before.replay_cut_authority_h0001(), Some(&proof)); }
        else { assert!(before.replay_cut_authority_h0001().is_none()); }
        drop(before); drop(store);
        native = cont1115_bootstrap_open(&path, mode);
        let seal_tx = interleave.then(|| ClientTransactionId::new(u128::from(base + 1000 + round as u64)));
        if let Some(tx) = seal_tx {
            let result = native.test_release_causal_history_interleaved_h0005(&mut || {
                assert_eq!(native.test_seal_retry_h0008(tx),
                    kernel_durability::DurableSatisfiedIntentSealOutcome::Sealed { revision: target });
            });
            assert!(matches!(result, Err(DurableRuntimeCheckpointError::Durability(kernel_durability::DurabilityError::Protocol {
                reason: "verified replay cut differs from current retry authority", .. }))));
            assert_eq!(native.snapshot().unwrap().revision_id(), target);
            println!("H0008_COMPETING_SEAL profile={mode} round={round} PASS");
        }
        let cut = native.release_causal_history_rowless938().unwrap().unwrap();
        assert_eq!(cut.base_revision, target);
        assert!(native.release_causal_history_rowless938().unwrap().is_none());
        for (tx, effect) in &committed_intents {
            parallel_history_h0002_check_retry(&native, *tx, effect, target);
        }
        native.compact_obsolete_generations_rowless456().unwrap();
        if mode == 0 {
            assert!(!path.join(format!("causal-{source_generation:020}.cfna")).exists());
            assert!(!path.join(format!("manifest-{source_generation:020}.cfmf")).exists());
            let wals = std::fs::read_dir(&path).unwrap().filter_map(Result::ok)
                .filter(|e| e.file_name().to_string_lossy().ends_with(".cfna")).count();
            assert_eq!(wals, 1);
        }
        drop(native);
        let (mut store, scan) = parallel_history_h0001_store(&path, mode);
        assert!(scan.committed().is_empty());
        assert_eq!(scan.base_revision(), target);
        assert_eq!(store.causal_coverage_root(), target);
        assert!(store.early_source_segments1034().unwrap().is_empty());
        assert!(store.early_source_transcript1034().unwrap().is_none());
        assert!(store.historical_epoch_anchors().is_empty());
        let cold = store.current_persisted_material1047().unwrap();
        assert_eq!(cold.certify_replay_cut_h0001(&issued), Ok(1));
        for bad in &forged { assert!(cold.certify_replay_cut_h0001(bad).is_err()); }
        let proof = *cold.replay_cut_authority_h0001().unwrap();
        assert_eq!(proof.source_generation(), source_generation);
        assert_eq!(proof.target_revision(), target);
        assert_eq!(proof.commits(), 3);
        if let Some(previous) = previous_proof { assert_eq!(proof.source_revision(), previous.target_revision()); }
        if mode == 0 {
            let boundary = cold.checkpoint().clone();
            let physical = store.exact_physical_checkpoint188().unwrap().clone();
            let generation = store.generation();
            assert!(matches!(store.publish_original_relation_retained_generation816(
                target, 10, &boundary, &physical, &[]), Err(kernel_durability::DurabilityError::Protocol {
                    reason: "selective RelationData cut requires independent historical boundary authority", .. })));
            assert_eq!(store.generation(), generation);
            assert!(!store.requires_recovery());
            assert_eq!(store.current_persisted_material1047().unwrap().replay_cut_authority_h0001(), Some(&proof));
            println!("H0015_LEGACY_PROOF_DROP_DENIED profile={mode} round={round} PASS");
        }
        previous_proof = Some(proof);
        println!("H0001 profile={mode} round={round} source_generation={source_generation} target={} mass={} image_bytes={} proof_bytes={} old_commits=3 cold_commits=0 early_frames=0", target.raw(), oracle.len(), bytes.len(), kernel_durability::ReplayCutAuthorityH0001::ENCODED_LEN);
        drop(cold); drop(store);
        native = cont1115_bootstrap_open(&path, mode);
        let snap = native.snapshot().unwrap();
        assert_eq!(snap.revision_id(), target);
        cont1127_check_coordinates(snap.materialization(id).unwrap(), &oracle);
        drop(snap);
        for (tx, effect) in &committed_intents {
            parallel_history_h0002_check_retry(&native, *tx, effect, target);
        }
        if let Some(tx) = seal_tx {
            assert_eq!(native.test_seal_retry_h0008(tx),
                kernel_durability::DurableSatisfiedIntentSealOutcome::AlreadySealed { revision: target });
        }
        println!("H0002 cold exact and hostile finite retries PASS profile={mode} round={round} keys={}", committed_intents.len());
        if backup_test {
            parallel_history_h0003_backup(&native, &path.with_extension(format!("h0003-cut-{round}.cfmd")), mode,
                &issued, id, &oracle, &committed_intents, Some(proof), false);
        }
        native.checkpoint_rowless458().unwrap();
        native.compact_obsolete_generations_rowless456().unwrap();
        drop(native);
        if backup_test { parallel_history_h0003_stream(&path, mode, &issued, Some(proof)); }
        native = cont1115_bootstrap_open(&path, mode);
        for (tx, effect) in &committed_intents {
            parallel_history_h0002_check_retry(&native, *tx, effect, target);
        }
        if backup_test && round == 1 {
            parallel_history_h0014_authenticated_fork(&native, &path, mode, id, left, right,
                &oracle, proof, &committed_intents[0]);
        }
    }
    drop(native);
    if mode == 0 { std::fs::remove_dir_all(&path).unwrap(); } else { std::fs::remove_file(&path).unwrap(); }
}

#[test]
fn parallel_history_h0001_directory_replay_cut() { parallel_history_h0001_case(0, false, false); }
#[test]
fn parallel_history_h0001_plain_replay_cut() { parallel_history_h0001_case(1, false, false); }
#[test]
fn parallel_history_h0001_encrypted_replay_cut() { parallel_history_h0001_case(2, false, false); }

fn parallel_history_h0002_check_retry(
    native: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>,
    tx: ClientTransactionId, effect: &kernel_semantics::CarrierCommitEffect, head: RevisionId,
) {
    use kernel_semantics::{CarrierCommitEffect, CarrierMutation, CarrierDeleteOrder1110, SourceOccurrenceHandle, Carrier};
    let assert_conflict = |bad: &CarrierCommitEffect| {
        assert!(matches!(native.commit_source_issued_finite655(tx, bad),
            Err(DurableRuntimeCommitError::TransactionIdConflict { transaction_id, committed_target, .. })
                if transaction_id == tx && committed_target == effect.target_revision()));
    };
    assert!(matches!(native.commit_source_issued_finite655(tx, effect).unwrap(),
        DurableRuntimeCommitOutcome::AlreadyCommitted { target_revision } if target_revision == effect.target_revision()));
    let plain = CarrierCommitEffect::new(effect.source_revision(), effect.target_revision(), effect.mutations().to_vec());
    assert!(matches!(native.commit_source_issued_finite655(tx, &plain).unwrap(),
        DurableRuntimeCommitOutcome::AlreadyCommitted { target_revision } if target_revision == effect.target_revision()));
    let mut changed = effect.mutations().to_vec();
    let first = changed[0].clone();
    changed.push(first.clone());
    assert_conflict(&CarrierCommitEffect::new(effect.source_revision(), effect.target_revision(), changed));
    let altered = match first {
        CarrierMutation::Create { new } => {
            let kernel_semantics::CarrierOwner::Relation(relation) = new.owner() else { panic!("relation Carrier") };
            let mut handle = new.occurrence(); handle.generation += 1;
            CarrierMutation::Create { new: Arc::new(Carrier::new_relation_occurrence(relation,
                Arc::new(new.relation_row().unwrap().clone()), new.source_revision(), handle,
                Arc::<[kernel_semantics::CarrierSemanticCoordinate]>::from(new.semantic_coordinates()))) }
        },
        CarrierMutation::Delete { source, old } => {
            let mut handle = source.occurrence; handle.generation += 1;
            CarrierMutation::Delete { source: SourceOccurrenceHandle::new(source.revision, source.owner, handle), old }
        },
        _ => unreachable!(),
    };
    let mut mutations = effect.mutations().to_vec(); mutations[0] = altered;
    assert_conflict(&CarrierCommitEffect::new(effect.source_revision(), effect.target_revision(), mutations));
    if let CarrierMutation::Delete { source, .. } = effect.mutations()[0] {
        let actual = effect.delete_order_for1110(source);
        let mut order = Vec::new_in(cfmd_allocator::MetadataAllocation);
        order.push(CarrierDeleteOrder1110 { source, predecessor: actual.and_then(|p| p.predecessor),
            explicit: !actual.is_some_and(|p| p.explicit) });
        let bad = plain.with_delete_order1110(order).unwrap();
        assert_conflict(&bad);
    }
    let wrong_tx = ClientTransactionId::new(tx.raw() + 1_000_000);
    assert!(native.commit_source_issued_finite655(wrong_tx, effect).is_err());
    assert_eq!(native.snapshot().unwrap().revision_id(), head);
}

#[cfg(target_os="linux")]
#[test]
fn parallel_history_h0002_cut_crash_worker() {
    let Some(path) = std::env::var_os("CFMD_H0002_CUT_WORKER") else { return; };
    let mode: u64 = std::env::var("CFMD_H0002_MODE").unwrap().parse().unwrap();
    let point: u8 = std::env::var("CFMD_H0002_POINT").unwrap().parse().unwrap();
    let marker = std::path::PathBuf::from(std::env::var_os("CFMD_H0002_MARKER").unwrap());
    if (7..21).contains(&point) {
        let (mut store, _) = parallel_history_h0001_store(std::path::Path::new(&path), mode);
        store.test_compact_replay_cut_crash_h0004(point, &marker).unwrap();
    } else {
        let native = cont1115_bootstrap_open(std::path::Path::new(&path), mode);
        native.test_release_causal_history_rowless_crash_h0002(point, &marker).unwrap();
    }
    panic!("H0002 replay cut missed real publication barrier {point}");
}

#[cfg(target_os="linux")]
#[test]
fn parallel_history_h0002_cut_crash_matrix() { parallel_history_h0004_crash_case(false, false, false); }

#[cfg(target_os="linux")]
#[test]
fn parallel_history_h0004_archived_crash_matrix() { parallel_history_h0004_crash_case(true, false, false); }

#[cfg(target_os="linux")]
#[test]
fn parallel_history_h0004_compaction_crash_matrix() { parallel_history_h0004_crash_case(true, true, false); }

#[cfg(target_os="linux")]
#[test]
fn parallel_history_h0012_reservation_crash_matrix() {
    parallel_history_h0004_crash_case(false, false, true);
    parallel_history_h0004_crash_case(true, false, true);
}

#[cfg(target_os="linux")]
fn parallel_history_h0004_crash_case(archived: bool, compact: bool, reservation: bool) {
    use crate::SourceIssuedFiniteRelationEdit657;
    use std::os::unix::process::ExitStatusExt;
    for mode in if reservation { 1..3u64 } else { 0..3u64 } { for point in if reservation { 21..28u8 } else if !compact { 0..7u8 } else if mode == 0 { 7..10 } else { 10..21 } {
        let base = 1_820_000 + mode * 1000 + u64::from(point) * 100 + if archived { 10_000 } else { 0 };
        let (mut context, registry, left, right, eq) = two_relation_context();
        context.schema = Schema::new(context.schema.revision);
        for relation in [left, right] {
            context.schema.define_relation(RelationDef { id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64); 2],
                semantics: RelationSemantics::Bag { column_equivalences: vec![eq; 2] },
            }).unwrap();
        }
        let id = MaterializationId::new(u128::from(base + 1));
        let query = cont1131_tree_queries(left, right, eq, true)[0].clone();
        let row = |key| vec![Value::I64(key % 2), Value::I64(key)];
        let mut model = kernel_model::FiniteModel::default();
        let mut physical = PhysicalStore::default();
        let mut layouts = BTreeMap::new();
        for relation in [left, right] {
            let rows = [7, 8, 7, 9].into_iter().map(row).collect::<Vec<_>>();
            model.relations.insert(relation, rows.clone());
            physical.install(relation, LayoutBinding::RECOVERY_ROW_STORE, NativeRelation::row_store(rows)).unwrap();
            layouts.insert(relation, LayoutBinding::RECOVERY_ROW_STORE);
        }
        let revision = kernel_revision::Revision::build(RevisionId::new(base), &context, &registry,
            kernel_model::DatabaseState { model, ..Default::default() }).unwrap();
        let bundle = RuntimeRevisionBundle::build(revision, physical, layouts,
            &[RuntimeMaterializationSpec { id, query }], &registry).unwrap();
        let mut oracle = cont1131_tree_coordinates(bundle.physical_direct_root(), left, right, 0, true);
        let dir = durable_test_dir(&format!("parallel-history-h0002-crash-{mode}-{point}-{archived}"));
        let path = if mode == 0 { dir.clone() } else { dir.with_extension("cfmd") };
        let marker = dir.with_extension("h0002-kill");
        let storage = RuntimeStorageOptions::new(if mode == 0 { RuntimeDurabilityBackend::Directory }
            else { RuntimeDurabilityBackend::SingleFile }).with_encryption(cont1115_bootstrap_encryption(mode));
        let full = DurableRuntime::create_with_storage_options(bundle, &path, &registry, &storage).unwrap();
        full.checkpoint().unwrap();
        let mut native = full.into_rowless_authority().unwrap();
        let mut intents = Vec::new();
        for (ordinal, (relation, key, insert)) in [(right, 7, true), (left, 8, true), (right, 9, false)].into_iter().enumerate() {
            let snap = native.snapshot().unwrap();
            let old = cont1131_tree_coordinates(snap.physical_direct_root(), left, right, 0, true);
            let leaf = snap.physical_direct_root().relation(relation).unwrap();
            let removed = if insert { vec![] } else { vec![(leaf.occurrence().iter_occurrence_handles_in_logical_order()
                .find(|h| leaf.row(*h) == Some(row(key))).unwrap(), row(key))] };
            let edit = SourceIssuedFiniteRelationEdit657 { relation, removed, updated: vec![],
                created: if insert { vec![row(key)] } else { vec![] } };
            let source = snap.revision_id(); let target = RevisionId::new(source.raw() + 1);
            let effect = native.issue_source_issued_finite_effect657(source, target, &[edit]).unwrap();
            drop(snap);
            let tx = ClientTransactionId::new(u128::from(base + 10 + ordinal as u64));
            assert!(matches!(native.commit_source_issued_finite655(tx, &effect).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
            intents.push((tx, effect));
            let snap = native.snapshot().unwrap();
            let new = cont1131_tree_coordinates(snap.physical_direct_root(), left, right, 0, true);
            for (_, value) in cont1127_coordinate_surplus(&old, &new) {
                let pos = oracle.iter().position(|v| v.1 == value).unwrap(); oracle.remove(pos);
            }
            oracle.extend(cont1127_coordinate_surplus(&new, &old));
            cont1127_check_coordinates(snap.materialization(id).unwrap(), &oracle);
            drop(snap);
            if archived && ordinal < 2 {
                native.checkpoint_rowless458().unwrap();
                native.compact_obsolete_generations_rowless456().unwrap();
                drop(native);
                native = cont1115_bootstrap_open(&path, mode);
            }
        }
        let snap = native.snapshot().unwrap(); let target = snap.revision_id();
        let physical = kernel_durability::DurablePhysicalCheckpointImage { revision: target,
            schema_revision: context.schema.revision, relations: snap.physical_direct_root().durable_physical_images324().unwrap() };
        let candidate = snap.root().durable_causal_checkpoint416(&physical, &registry).unwrap().unwrap();
        drop(snap); drop(native);
        let (store, scan) = parallel_history_h0001_store(&path, mode);
        let generation = store.generation(); assert_eq!(scan.committed().len(), if archived {1} else {3});
        let active = store.current_persisted_material1047().unwrap();
        let original = if archived {
            assert_eq!(store.early_source_segments1034().unwrap().iter().map(|s| s.source_generations).sum::<u64>(), 2);
            store.early_source_transcript1034().unwrap().unwrap().append_contiguous1109(active).unwrap()
        } else { active };
        assert!(original.replay_cut_authority_h0001().is_none());
        assert_eq!(crate::runtime_impl::certify_archived_replayed_causal_head788(&original, &candidate), Ok(1));
        drop(original); drop(store);
        if compact {
            let native = cont1115_bootstrap_open(&path, mode);
            assert!(native.release_causal_history_rowless938().unwrap().is_some());
            drop(native);
        }
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "tests::parallel_history_h0002_cut_crash_worker", "--nocapture"])
            .env("CFMD_H0012_STAGE_CRASH", if reservation { point.to_string() } else { String::new() })
            .env("CFMD_H0002_CUT_WORKER", &path).env("CFMD_H0002_MODE", mode.to_string())
            .env("CFMD_H0002_POINT", point.to_string()).env("CFMD_H0002_MARKER", &marker).spawn().unwrap();
        let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while !marker.is_file() {
            if let Some(status) = child.try_wait().unwrap() { panic!("H0002 child exited before {mode}/{point}: {status}"); }
            if std::time::Instant::now() >= until { child.kill().unwrap(); child.wait().unwrap(); panic!("H0002 killpoint timeout {mode}/{point}"); }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        child.kill().unwrap(); assert_eq!(child.wait().unwrap().signal(), Some(9));
        std::fs::remove_file(marker).unwrap();
        if mode == 0 && !compact {
            assert!(path.join(format!("replay-stage-{:020}.tmp", generation + 1)).is_file());
            assert!(path.join(format!("checkpoint-{:020}.cfcp", generation + 1)).is_file());
            if point < 5 { assert!(!path.join(format!("manifest-{:020}.cfmf", generation + 1)).exists()); }
        }
        let (store, scan) = parallel_history_h0001_store(&path, mode);
        if mode == 0 { assert!(!path.join(format!("replay-stage-{:020}.tmp", generation + 1)).exists()); }
        let published = store.generation() == generation + 1;
        if reservation {
            let debt = store.replay_cut_scratch_debt_h0012().expect("single-file active CFNA");
            if point >= 24 {
                assert_eq!(debt.active_reservations, 1);
                assert!(debt.active_reserved_bytes >= debt.reusable_tail_bytes && debt.reusable_tail_bytes >= 4096);
            } else { assert_eq!(debt, Default::default()); }
        }
        assert!(published || store.generation() == generation);
        if point < 5 || reservation { assert!(!published); }
        if point == 6 || compact { assert!(published); }
        // Root written/renamed but not yet synced: process kill (not power loss)
        // permits either root, but never partial checkpoint/retry publication.
        let material = store.current_persisted_material1047().unwrap();
        assert_eq!(scan.durable_revision(), target);
        if published {
            assert_eq!(store.causal_coverage_root(), target);
            assert!(scan.committed().is_empty());
            assert_eq!(material.certify_replay_cut_h0001(&candidate), Ok(1));
            assert!(store.early_source_segments1034().unwrap().is_empty());
        } else {
            assert_eq!(store.causal_coverage_root(), RevisionId::new(base));
            assert_eq!(scan.committed().len(), if archived {1} else {3});
            assert!(material.replay_cut_authority_h0001().is_none());
            let original = if archived { store.early_source_transcript1034().unwrap().unwrap().append_contiguous1109(material).unwrap() } else { material };
            assert_eq!(crate::runtime_impl::certify_archived_replayed_causal_head788(&original, &candidate), Ok(1));
        }
        drop(store);
        let cold = cont1115_bootstrap_open(&path, mode);
        let snap = cold.snapshot().unwrap(); assert_eq!(snap.revision_id(), target);
        cont1127_check_coordinates(snap.materialization(id).unwrap(), &oracle); drop(snap);
        for (tx, effect) in &intents { parallel_history_h0002_check_retry(&cold, *tx, effect, target); }
        if published { assert!(cold.release_causal_history_rowless938().unwrap().is_none()); }
        else if reservation && point >= 24 {
            let len = std::fs::metadata(&path).unwrap().len();
            let mut seen = false;
            assert!(cold.test_release_causal_history_after_stage_h0010(&mut || {
                assert_eq!(std::fs::metadata(&path).unwrap().len(), len, "abandoned exact tail is reused");
                seen = true;
            }).unwrap().is_some());
            assert!(seen);
        } else { assert!(cold.release_causal_history_rowless938().unwrap().is_some()); }
        cold.compact_obsolete_generations_rowless456().unwrap(); drop(cold);
        let (store, scan) = parallel_history_h0001_store(&path, mode);
        assert_eq!(scan.base_revision(), target); assert!(scan.committed().is_empty());
        if reservation { assert_eq!(store.replay_cut_scratch_debt_h0012(), Some(Default::default())); }
        assert!(store.early_source_segments1034().unwrap().is_empty());
        assert_eq!(store.current_persisted_material1047().unwrap().certify_replay_cut_h0001(&candidate), Ok(1));
        drop(store);
        let cold = cont1115_bootstrap_open(&path, mode);
        for (tx, effect) in &intents { parallel_history_h0002_check_retry(&cold, *tx, effect, target); }
        let snap = cold.snapshot().unwrap(); cont1127_check_coordinates(snap.materialization(id).unwrap(), &oracle);
        drop(snap); drop(cold);
        if mode == 0 { assert!(!path.join(format!("causal-{generation:020}.cfna")).exists()); std::fs::remove_dir_all(&path).unwrap(); }
        else { std::fs::remove_file(&path).unwrap(); }
        println!("H0002_CUT_CRASH archived={archived} compact={compact} profile={mode} point={point} recovered_published={published} PASS");
    }}
}

#[test]
fn parallel_history_h0002_directory_archived_cut() { parallel_history_h0001_case(0, true, false); }
#[test]
fn parallel_history_h0002_plain_archived_cut() { parallel_history_h0001_case(1, true, false); }
#[test]
fn parallel_history_h0002_encrypted_archived_cut() { parallel_history_h0001_case(2, true, false); }

fn parallel_history_h0003_backup(
    native: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>,
    path: &std::path::Path, mode: u64,
    issued: &kernel_durability::DurableCausalCheckpoint416, id: MaterializationId,
    oracle: &[ProductCoordinate1127],
    intents: &[(ClientTransactionId, kernel_semantics::CarrierCommitEffect)],
    proof: Option<kernel_durability::ReplayCutAuthorityH0001>, recut: bool,
) {
    let encryption = cont1115_bootstrap_encryption(mode);
    let head = issued.revision;
    assert_eq!(native.backup_source_native_to_single_file613(path, &encryption).unwrap(), head);
    let (store, scan) = kernel_durability::DurableRevisionStore::open_single_file_with_encryption(path, &encryption).unwrap();
    assert_eq!(scan.base_revision(), head);
    assert!(scan.committed().is_empty());
    let material = store.current_persisted_material1047().unwrap();
    if let Some(proof) = proof {
        assert_eq!(material.replay_cut_authority_h0001(), Some(&proof));
        assert_eq!(material.certify_replay_cut_h0001(issued), Ok(1));
        assert!(store.early_source_segments1034().unwrap().is_empty());
    } else {
        let archive = store.early_source_transcript1034().unwrap().unwrap();
        let segments = store.early_source_segments1034().unwrap();
        assert!(segments.last().unwrap().last_generation < store.generation());
        let origin = archive.replay_cut_authority_h0001().unwrap();
        assert!(origin.target_revision() < head);
        assert_eq!(crate::runtime_impl::certify_archived_replayed_causal_head788(&archive, issued), Ok(1));
    }
    let physical = material.exact_physical_checkpoint721().unwrap();
    let specs = material.materializations721();
    let index = issued.images.iter().position(|entry| entry.materialization == id).unwrap();
    let query = &specs.iter().find(|spec| spec.id == id).unwrap().query;
    let bytes = &issued.images[index].bytes;
    let frontier = u64::from_le_bytes(bytes[32..40].try_into().unwrap());
    let payload = &bytes[72..bytes.len()-32];
    let mut changed = payload.to_vec();
    let generation = u64::from_le_bytes(changed[40..48].try_into().unwrap());
    changed[40..48].copy_from_slice(&(generation+1).to_le_bytes());
    let mut handle = payload.to_vec(); handle[32..40].copy_from_slice(&u64::MAX.to_le_bytes());
    let mut cases = Vec::new();
    for (f, p) in [(frontier, changed.as_slice()), (frontier, handle.as_slice()),
        (frontier+1, payload), (frontier, &payload[..payload.len()-1])] {
        let mut bad = issued.clone();
        bad.images[index] = kernel_durability::DurableCausalCheckpoint416::encode_key_product1187(physical, id, query, f, p).unwrap();
        assert!(bad.validate416(physical, specs).is_ok());
        cases.push(bad);
    }
    let control = path.with_extension("hostile-control.cfmd");
    store.test_write_replay_import_fixture_h0003(&control, &encryption, Some(issued)).unwrap();
    let control_runtime = DurableRuntime::open_single_file_rowless_authority558(&control, &encryption).unwrap();
    drop(control_runtime);
    std::fs::remove_file(control).unwrap();
    for (ordinal, candidate) in cases.iter().map(Some).chain(std::iter::once(None)).enumerate() {
        let forged = path.with_extension(format!("hostile-{ordinal}.cfmd"));
        store.test_write_replay_import_fixture_h0003(&forged, &encryption, candidate).unwrap();
        if proof.is_none() && candidate.is_some() {
            let (raw, _) = kernel_durability::DurableRevisionStore::open_single_file_with_encryption(&forged, &encryption).unwrap();
            drop(raw);
        }
        assert!(DurableRuntime::open_single_file_rowless_authority558(&forged, &encryption).is_err(),
            "actual importer accepted hostile image: {mode}/{recut}/{ordinal}");
        std::fs::remove_file(forged).unwrap();
    }
    if proof.is_some() {
        let alternate_id = MaterializationId::new(id.raw() + 1);
        let alternate_query = match query {
            RelExpr::Project { input, columns } => {
                let mut columns = columns.clone(); columns.reverse();
                RelExpr::Project { input: input.clone(), columns }
            },
            _ => panic!("H0004 expected projected query for semantic substitution"),
        };
        assert_ne!(&alternate_query, query);
        for (ordinal, (sub_id, sub_query)) in [(alternate_id, query.clone()), (id, alternate_query)].into_iter().enumerate() {
            let mut sub_specs = specs.to_vec();
            let spec = sub_specs.iter_mut().find(|spec| spec.id == id).unwrap();
            spec.id = sub_id; spec.query = sub_query.clone();
            let mut candidate = issued.clone();
            candidate.images[index] = kernel_durability::DurableCausalCheckpoint416::encode_key_product1187(physical, sub_id, &sub_query, frontier, payload).unwrap();
            assert!(candidate.validate416(physical, &sub_specs).is_ok());
            let forged = path.with_extension(format!("h0004-substituted-{ordinal}.cfmd"));
            store.test_write_replay_import_specs_h0004(&forged, &encryption, Some(&candidate), Some(&sub_specs)).unwrap();
            assert!(DurableRuntime::open_single_file_rowless_authority558(&forged, &encryption).is_err());
            std::fs::remove_file(forged).unwrap();
        }
        println!("H0004_HOSTILE_SUBSTITUTED profile={mode} cases=2 PASS");
    }
    println!("H0003_HOSTILE actual_import profile={mode} archived={recut} cases=5 PASS");
    drop(material); drop(store);
    parallel_history_h0014_freshness_rebind(path, mode, issued, proof);
    parallel_history_h0003_stream(path, if mode == 2 { 2 } else { 1 }, issued, proof);
    let restored_path = path.with_extension("h0003-restore.cfmd");
    let restored = kernel_durability::DurableRevisionStore::restore_single_file_backup(path, &encryption, &restored_path, &encryption).unwrap();
    assert_eq!(restored.causal_output_checkpoint416(), Some(issued));
    let restored_material = restored.current_persisted_material1047().unwrap();
    assert_eq!(restored_material.replay_cut_authority_h0001(), proof.as_ref());
    if recut { assert!(restored.early_source_transcript1034().unwrap().unwrap().replay_cut_authority_h0001().is_some()); }
    drop(restored_material); drop(restored);
    let restored = DurableRuntime::open_quiescent_native_backup1027(&restored_path, &encryption).unwrap();
    for (tx, effect) in intents { parallel_history_h0002_check_retry(&restored, *tx, effect, head); }
    if recut { assert!(restored.release_causal_history_rowless938().unwrap().is_some()); }
    let snapshot = restored.snapshot().unwrap(); cont1127_check_coordinates(snapshot.materialization(id).unwrap(), oracle);
    drop(snapshot); drop(restored); std::fs::remove_file(restored_path).unwrap();
    println!("H0003_RESTORE profile={mode} archive={recut} PASS");
    let copy = DurableRuntime::open_quiescent_native_backup1027(path, &encryption).unwrap();
    let snapshot = copy.snapshot().unwrap();
    assert_eq!(snapshot.revision_id(), head);
    cont1127_check_coordinates(snapshot.materialization(id).unwrap(), oracle);
    drop(snapshot);
    for (tx, effect) in intents { parallel_history_h0002_check_retry(&copy, *tx, effect, head); }
    if recut { assert_eq!(copy.release_causal_history_rowless938().unwrap().unwrap().base_revision, head); }
    else { assert!(copy.release_causal_history_rowless938().unwrap().is_none()); }
    copy.checkpoint_rowless458().unwrap();
    copy.compact_obsolete_generations_rowless456().unwrap();
    drop(copy);
    let (store, scan) = kernel_durability::DurableRevisionStore::open_single_file_with_encryption(path, &encryption).unwrap();
    assert!(scan.committed().is_empty());
    assert!(store.early_source_segments1034().unwrap().is_empty());
    let material = store.current_persisted_material1047().unwrap();
    assert_eq!(material.certify_replay_cut_h0001(issued), Ok(1));
    if let Some(proof) = proof { assert_eq!(material.replay_cut_authority_h0001(), Some(&proof)); }
    drop(material); drop(store);
    let copy = DurableRuntime::open_quiescent_native_backup1027(path, &encryption).unwrap();
    for (tx, effect) in intents { parallel_history_h0002_check_retry(&copy, *tx, effect, head); }
    let snapshot = copy.snapshot().unwrap();
    cont1127_check_coordinates(snapshot.materialization(id).unwrap(), oracle);
    drop(snapshot); drop(copy);
    std::fs::remove_file(path).unwrap();
    println!("H0003_BACKUP source_profile={mode} recut={recut} revision={} PASS", head.raw());
}

#[test]
fn parallel_history_h0003_directory_backup() { parallel_history_h0001_case(0, true, true); }
#[test]
fn parallel_history_h0003_plain_backup() { parallel_history_h0001_case(1, true, true); }
#[test]
fn parallel_history_h0003_encrypted_backup() { parallel_history_h0001_case(2, true, true); }

fn parallel_history_h0003_stream(path: &std::path::Path, mode: u64,
    expected: &kernel_durability::DurableCausalCheckpoint416,
    proof: Option<kernel_durability::ReplayCutAuthorityH0001>) {
    let (mut store, scan) = parallel_history_h0001_store(path, mode);
    assert_eq!(scan.base_revision(), expected.revision);
    assert!(scan.committed().is_empty());
    let original = store.current_persisted_material1047().unwrap();
    let segments = store.early_source_segments1034().unwrap();
    let generation = store.generation();
    let revision = original.checkpoint().clone();
    let started = store.begin_streaming_checkpoint_with_chunk_size(&revision, 256).unwrap();
    assert!(started.generation > generation);
    assert!(store.write_streaming_checkpoint_chunks(usize::MAX).unwrap().ready_to_publish);
    assert_eq!(store.finalize_streaming_checkpoint().unwrap().base_revision, expected.revision);
    assert_eq!(store.causal_output_checkpoint416(), Some(expected));
    assert_eq!(store.early_source_segments1034().unwrap(), segments);
    drop(store);
    let (store, scan) = parallel_history_h0001_store(path, mode);
    assert!(scan.committed().is_empty());
    let current = store.current_persisted_material1047().unwrap();
    assert_eq!(current.replay_cut_authority_h0001(), proof.as_ref());
    assert_eq!(current.causal_output_checkpoint416(), Some(expected));
    assert_eq!(store.early_source_segments1034().unwrap(), segments);
    if proof.is_some() { assert_eq!(current.certify_replay_cut_h0001(expected), Ok(expected.images.len())); }
    drop(current); drop(store);
    println!("H0003_STREAM profile={mode} archive_segments={} PASS", segments.len());
}

#[test]
fn parallel_history_h0004_direct_union_pruning() { parallel_history_h0004_direct_union(false); }

#[test]
fn parallel_history_h0004_union_checkpoint_epoch_blocker() { parallel_history_h0004_direct_union(true); }

fn parallel_history_h0004_direct_union(archived: bool) {
    use crate::SourceIssuedFiniteRelationEdit657;
    use sha2::Digest as _;
    for mode in 0..if archived {1u64} else {3u64} {
        let base = 1_850_000 + mode * 100;
        let (context, registry, left, right, _) = two_relation_context();
        let row = |key| vec![Value::I64(key)];
        let id = MaterializationId::new(u128::from(base+1));
        let query = RelExpr::Union { left: Box::new(RelExpr::Scan(left)), right: Box::new(RelExpr::Scan(right)) };
        let mut model = kernel_model::FiniteModel::default();
        let mut physical = PhysicalStore::default();
        let mut layouts = BTreeMap::new();
        for (relation, values) in [(left, [7,8,7]), (right,[7,9,10])] {
            let rows = values.into_iter().map(row).collect::<Vec<_>>();
            model.relations.insert(relation, rows.clone());
            physical.install(relation, LayoutBinding::RECOVERY_ROW_STORE, NativeRelation::row_store(rows)).unwrap();
            layouts.insert(relation, LayoutBinding::RECOVERY_ROW_STORE);
        }
        let revision = kernel_revision::Revision::build(RevisionId::new(base), &context, &registry,
            kernel_model::DatabaseState { model, ..Default::default() }).unwrap();
        let bundle = RuntimeRevisionBundle::build(revision, physical, layouts,
            &[RuntimeMaterializationSpec { id, query: query.clone() }], &registry).unwrap();
        let dir = durable_test_dir(&format!("parallel-history-h0004-union-{mode}-{archived}"));
        let path = if mode == 0 { dir.clone() } else { dir.with_extension("cfmd") };
        let storage = RuntimeStorageOptions::new(if mode == 0 { RuntimeDurabilityBackend::Directory }
            else { RuntimeDurabilityBackend::SingleFile }).with_encryption(cont1115_bootstrap_encryption(mode));
        let full = DurableRuntime::create_with_storage_options(bundle, &path, &registry, &storage).unwrap();
        full.checkpoint().unwrap();
        let mut native = full.into_rowless_authority().unwrap();
        let mut expected = [7,8,7,7,9,10].into_iter().map(row).collect::<Vec<_>>();
        let mut intents = Vec::new();
        for (step, (relation,key,insert)) in [(right,7,false),(left,11,true),(right,9,false),(right,7,true),(left,8,false),(left,8,true)].into_iter().enumerate() {
            let snap = native.snapshot().unwrap();
            let leaf = snap.physical_direct_root().relation(relation).unwrap();
            let removed = if insert { vec![] } else { vec![(leaf.occurrence().iter_occurrence_handles_in_logical_order().find(|h| leaf.row(*h) == Some(row(key))).unwrap(), row(key))] };
            let edit = SourceIssuedFiniteRelationEdit657 { relation, removed, updated: vec![], created: if insert { vec![row(key)] } else { vec![] } };
            let rev = snap.revision_id();
            let effect = native.issue_source_issued_finite_effect657(rev, RevisionId::new(rev.raw()+1), &[edit]).unwrap();
            drop(snap);
            let tx = ClientTransactionId::new(u128::from(base+10+step as u64));
            assert!(matches!(native.commit_source_issued_finite655(tx,&effect).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
            intents.push((tx,effect));
            if insert { expected.push(row(key)); } else { let first = expected.iter().position(|v| *v == row(key)).unwrap(); expected.remove(first); }
            let snap = native.snapshot().unwrap();
            assert_eq!(snap.materialization(id).unwrap().output_value(&context,&registry).unwrap().rows(), expected, "profile={mode} step={step}");
            if step % 3 != 2 {
                drop(snap);
                if archived {
                    native.checkpoint_rowless458().unwrap(); native.compact_obsolete_generations_rowless456().unwrap();
                    drop(native); native = cont1115_bootstrap_open(&path,mode);
                }
                continue;
            }
            let head = snap.revision_id();
            let physical = kernel_durability::DurablePhysicalCheckpointImage { revision: head, schema_revision: context.schema.revision, relations: snap.physical_direct_root().durable_physical_images324().unwrap() };
            let issued = snap.root().durable_causal_checkpoint416(&physical,&registry).unwrap().unwrap();
            assert!(issued.images[0].bytes.starts_with(b"CFCO1123"));
            let specs = vec![kernel_durability::DurableMaterializationSpec { id, query: query.clone() }];
            let mut forged = issued.clone();
            let bytes = &mut forged.images[0].bytes;
            // Rehash an altered source-relative occurrence generation. It passes the
            // envelope validator but must not match the independently replayed cut.
            let generation = u64::from_le_bytes(bytes[120..128].try_into().unwrap());
            bytes[120..128].copy_from_slice(&(generation+1).to_le_bytes());
            let result_type = query.typecheck(&context,&registry).unwrap();
            let binding = format!("{:?}", (&query,&result_type));
            let mut hash = sha2::Sha256::new();
            hash.update(b"CFMD/causal-order-checkpoint/1123/v1");
            hash.update(kernel_durability::DurableCausalCheckpoint416::domain416(&physical));
            hash.update(id.raw().to_le_bytes()); hash.update(head.raw().to_le_bytes());
            hash.update(&bytes[32..40]); hash.update((binding.len() as u64).to_le_bytes()); hash.update(binding.as_bytes());
            let len = bytes.len(); hash.update(&bytes[72..len-32]); bytes[len-32..].copy_from_slice(&hash.finalize());
            assert!(forged.validate416(&physical,&specs).is_ok());
            drop(snap); drop(native);
            let (store, _) = parallel_history_h0001_store(&path,mode);
            let active = store.current_persisted_material1047().unwrap();
            let archive = if archived {
                match store.early_source_transcript1034().unwrap() {
                    Some(prefix) => prefix.append_contiguous1109(active).unwrap(),
                    None => panic!("directory archived source missing"),
                }
            } else { active };
            if archived {
                let replay = crate::runtime_impl::replay_archived_native_head789(&archive, head).unwrap();
                let replay_physical = kernel_durability::DurablePhysicalCheckpointImage { revision: head, schema_revision: context.schema.revision, relations: replay.physical_direct_root().durable_physical_images324().unwrap() };
                let replayed = replay.durable_causal_checkpoint416(&replay_physical,&registry).unwrap().unwrap();
                assert_eq!(replay_physical, physical);
                assert_eq!(replay.materialization(id).unwrap().output_value(&context,&registry).unwrap().rows(),expected);
                assert_ne!(replayed,issued,"if canonical chronology becomes stable, replace this blocker fixture with positive archive pruning");
                let differences = replayed.images[0].bytes.iter().zip(&issued.images[0].bytes).enumerate().filter_map(|(i,(a,b))| (a!=b).then_some(i)).take(20).collect::<Vec<_>>();
                println!("H0004_UNION_BLOCKER profile={mode} replay_bytes={} live_bytes={} first_differences={differences:?}",replayed.images[0].bytes.len(),issued.images[0].bytes.len());
                drop(archive); drop(store);
                native = cont1115_bootstrap_open(&path,mode);
                assert!(native.test_release_causal_history_replayed_h0004().is_err());
                assert_eq!(native.snapshot().unwrap().revision_id(),head);
                drop(native);
                let (store,scan) = parallel_history_h0001_store(&path,mode);
                assert_eq!(scan.durable_revision(),head);
                assert_eq!(store.causal_coverage_root(),RevisionId::new(base));
                drop(store);
                native = cont1115_bootstrap_open(&path,mode);
                break;
            }
            assert_eq!(crate::runtime_impl::certify_archived_replayed_causal_head788(&archive,&issued),Ok(1));
            assert!(crate::runtime_impl::certify_archived_replayed_causal_head788(&archive,&forged).is_err());
            let generation = store.generation(); drop(archive); drop(store);
            native = cont1115_bootstrap_open(&path,mode);
            assert!(native.test_release_causal_history_replayed_h0004().unwrap().is_some());
            native.compact_obsolete_generations_rowless456().unwrap(); drop(native);
            let (store,scan) = parallel_history_h0001_store(&path,mode);
            assert!(scan.committed().is_empty()); assert_eq!(scan.base_revision(),head);
            assert!(store.early_source_segments1034().unwrap().is_empty());
            let cold = store.current_persisted_material1047().unwrap();
            assert_eq!(cold.certify_replay_cut_h0001(&issued),Ok(1));
            assert!(cold.certify_replay_cut_h0001(&forged).is_err());
            assert_eq!(cold.replay_cut_authority_h0001().unwrap().source_generation(),generation);
            let hostile = dir.with_extension("h0004-hostile.cfmd");
            let encryption = cont1115_bootstrap_encryption(mode);
            store.test_write_replay_import_fixture_h0003(&hostile,&encryption,Some(&forged)).unwrap();
            assert!(DurableRuntime::open_single_file_rowless_authority558(&hostile,&encryption).is_err());
            std::fs::remove_file(hostile).unwrap(); drop(cold); drop(store);
            native = cont1115_bootstrap_open(&path,mode);
            assert_eq!(native.snapshot().unwrap().materialization(id).unwrap().output_value(&context,&registry).unwrap().rows(),expected);
            for (tx,effect) in &intents { parallel_history_h0002_check_retry(&native,*tx,effect,head); }
            println!("H0004_UNION profile={mode} step={step} mass={} PASS",expected.len());
        }
        drop(native); if mode == 0 { std::fs::remove_dir_all(path).unwrap(); } else { std::fs::remove_file(path).unwrap(); }
    }
}

#[test]
fn parallel_history_h0005_directory_interleaved_replay() { parallel_history_h0005_case(0, true, false, true); }
#[test]
fn parallel_history_h0005_plain_interleaved_replay() { parallel_history_h0005_case(1, true, false, true); }
#[test]
fn parallel_history_h0005_encrypted_interleaved_replay() { parallel_history_h0005_case(2, true, false, true); }

#[cfg(target_os="linux")]
#[test]
fn parallel_history_h0010_directory_staged_generation_conflicts() {
    use crate::SourceIssuedFiniteRelationEdit657;
    use std::fs;
    let (mut context, registry, left, right, eq) = two_relation_context();
    context.schema = Schema::new(context.schema.revision);
    for relation in [left, right] {
        context.schema.define_relation(RelationDef { id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::I64); 2],
            semantics: RelationSemantics::Bag { column_equivalences: vec![eq; 2] },
        }).unwrap();
    }
    let base = 1_910_000;
    let id = MaterializationId::new(u128::from(base + 1));
    let query = cont1131_tree_queries(left, right, eq, true)[0].clone();
    let row = |key| vec![Value::I64(key % 2), Value::I64(key)];
    let mut model = kernel_model::FiniteModel::default();
    let mut physical = PhysicalStore::default();
    let mut layouts = BTreeMap::new();
    for relation in [left, right] {
        let rows = [7, 8, 7, 9].into_iter().map(row).collect::<Vec<_>>();
        model.relations.insert(relation, rows.clone());
        physical.install(relation, LayoutBinding::RECOVERY_ROW_STORE, NativeRelation::row_store(rows)).unwrap();
        layouts.insert(relation, LayoutBinding::RECOVERY_ROW_STORE);
    }
    let revision = kernel_revision::Revision::build(RevisionId::new(base), &context, &registry,
        kernel_model::DatabaseState { model, ..Default::default() }).unwrap();
    let bundle = RuntimeRevisionBundle::build(revision, physical, layouts,
        &[RuntimeMaterializationSpec { id, query }], &registry).unwrap();
    let mut oracle = cont1131_tree_coordinates(bundle.physical_direct_root(), left, right, 0, true);
    let path = durable_test_dir("parallel-history-h0010-directory-stage");
    let storage = RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory);
    let full = DurableRuntime::create_with_storage_options(bundle, &path, &registry, &storage).unwrap();
    full.checkpoint().unwrap();
    let native = full.into_rowless_authority().unwrap();
    let mut intents = Vec::new();
    let stage_generation = || {
        let markers = fs::read_dir(&path).unwrap().filter_map(Result::ok).filter_map(|entry| {
            entry.file_name().to_str()?.strip_prefix("replay-stage-")?.strip_suffix(".tmp")?.parse::<u64>().ok()
        }).collect::<Vec<_>>();
        assert_eq!(markers.len(), 1, "exactly one outer reserved generation");
        let generation = markers[0];
        for name in [format!("checkpoint-{generation:020}.cfcp"), format!("checkpoint-{generation:020}-chunk-00000000.cfck"),
            format!("metadata-{generation:020}.cfdm"), format!("causal-{generation:020}.cfna"), format!("pending-manifest-{generation:020}.tmp")] {
            assert!(path.join(name).is_file(), "fully staged immutable artifacts");
        }
        assert!(!path.join(format!("manifest-{generation:020}.cfmf")).exists());
        generation
    };
    for (ordinal, scenario) in ["rotation", "tamper", "nested"].into_iter().enumerate() {
        let snap = native.snapshot().unwrap();
        let old = cont1131_tree_coordinates(snap.physical_direct_root(), left, right, 0, true);
        let source = snap.revision_id(); let target = RevisionId::new(source.raw() + 1);
        let edit = SourceIssuedFiniteRelationEdit657 { relation: right, removed: vec![], updated: vec![], created: vec![row(7)] };
        let effect = native.issue_source_issued_finite_effect657(source, target, &[edit]).unwrap();
        drop(snap);
        let tx = ClientTransactionId::new(u128::from(base + 10 + ordinal as u64));
        assert!(matches!(native.commit_source_issued_finite655(tx, &effect).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
        intents.push((tx, effect));
        let snap = native.snapshot().unwrap();
        let new = cont1131_tree_coordinates(snap.physical_direct_root(), left, right, 0, true);
        oracle.extend(cont1127_coordinate_surplus(&new, &old));
        cont1127_check_coordinates(snap.materialization(id).unwrap(), &oracle);
        drop(snap);
        let mut outer = None;
        let result = native.test_release_causal_history_after_stage_h0010(&mut || {
            let generation = stage_generation(); outer = Some(generation);
            match scenario {
                "rotation" => {
                    let receipt = native.checkpoint_rowless458().unwrap();
                    assert!(receipt.generation > generation);
                    native.compact_obsolete_generations_rowless456().unwrap();
                    assert_eq!(stage_generation(), generation);
                }
                "tamper" => {
                    let checkpoint = path.join(format!("checkpoint-{generation:020}-chunk-00000000.cfck"));
                    let replacement = path.join("hostile-replacement");
                    fs::copy(&checkpoint, &replacement).unwrap();
                    fs::rename(replacement, checkpoint).unwrap();
                }
                "nested" => {
                    let receipt = native.release_causal_history_rowless938().unwrap().unwrap();
                    assert!(receipt.generation > generation);
                    native.compact_obsolete_generations_rowless456().unwrap();
                    assert_eq!(stage_generation(), generation);
                }
                _ => unreachable!(),
            }
        });
        let generation = outer.unwrap();
        assert!(matches!(result, Err(DurableRuntimeCheckpointError::Durability(kernel_durability::DurabilityError::Protocol { .. }))), "{scenario} {result:?}");
        assert!(!path.join(format!("manifest-{generation:020}.cfmf")).exists());
        assert!(!path.join(format!("replay-stage-{generation:020}.tmp")).exists());
        assert_eq!(native.snapshot().unwrap().revision_id(), target);
        native.compact_obsolete_generations_rowless456().unwrap();
        assert!(!path.join(format!("checkpoint-{generation:020}.cfcp")).exists());
        assert!(!path.join(format!("pending-manifest-{generation:020}.tmp")).exists());
        if scenario != "nested" { assert!(native.release_causal_history_rowless938().unwrap().is_some()); }
        else { assert!(native.release_causal_history_rowless938().unwrap().is_none()); }
        for (tx, effect) in &intents { parallel_history_h0002_check_retry(&native, *tx, effect, target); }
        native.compact_obsolete_generations_rowless456().unwrap();
        println!("H0010_STAGE_CONFLICT scenario={scenario} stale_generation={generation} PASS");
    }
    let target = native.snapshot().unwrap().revision_id();
    drop(native);
    let (store, scan) = parallel_history_h0001_store(&path, 0);
    assert_eq!(scan.durable_revision(), target);
    assert!(scan.committed().is_empty());
    assert!(store.current_persisted_material1047().unwrap().replay_cut_authority_h0001().is_some());
    assert!(store.early_source_segments1034().unwrap().is_empty());
    drop(store);
    let cold = cont1115_bootstrap_open(&path, 0);
    let snap = cold.snapshot().unwrap();
    cont1127_check_coordinates(snap.materialization(id).unwrap(), &oracle);
    drop(snap);
    for (tx, effect) in &intents { parallel_history_h0002_check_retry(&cold, *tx, effect, target); }
    drop(cold);
    fs::remove_dir_all(path).unwrap();
}

#[cfg(target_os="linux")]
#[test]
fn parallel_history_h0011_single_file_staged_extent_conflicts() {
    use crate::SourceIssuedFiniteRelationEdit657;
    use std::fs;
    for mode in [1u64, 2] {
    let (mut context, registry, left, right, eq) = two_relation_context();
    context.schema = Schema::new(context.schema.revision);
    for relation in [left, right] {
        context.schema.define_relation(RelationDef { id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::I64); 2],
            semantics: RelationSemantics::Bag { column_equivalences: vec![eq; 2] },
        }).unwrap();
    }
    let base = 1_920_000 + mode * 100;
    let id = MaterializationId::new(u128::from(base + 1));
    let query = cont1131_tree_queries(left, right, eq, true)[0].clone();
    let row = |key| vec![Value::I64(key % 2), Value::I64(key)];
    let mut model = kernel_model::FiniteModel::default();
    let mut physical = PhysicalStore::default();
    let mut layouts = BTreeMap::new();
    for relation in [left, right] {
        let rows = [7, 8, 7, 9].into_iter().map(row).collect::<Vec<_>>();
        model.relations.insert(relation, rows.clone());
        physical.install(relation, LayoutBinding::RECOVERY_ROW_STORE, NativeRelation::row_store(rows)).unwrap();
        layouts.insert(relation, LayoutBinding::RECOVERY_ROW_STORE);
    }
    let revision = kernel_revision::Revision::build(RevisionId::new(base), &context, &registry,
        kernel_model::DatabaseState { model, ..Default::default() }).unwrap();
    let bundle = RuntimeRevisionBundle::build(revision, physical, layouts,
        &[RuntimeMaterializationSpec { id, query }], &registry).unwrap();
    let mut oracle = cont1131_tree_coordinates(bundle.physical_direct_root(), left, right, 0, true);
    let path = durable_test_dir(&format!("parallel-history-h0011-stage-{mode}")).with_extension("cfmd");
    let storage = RuntimeStorageOptions::new(RuntimeDurabilityBackend::SingleFile).with_encryption(cont1115_bootstrap_encryption(mode));
    let full = DurableRuntime::create_with_storage_options(bundle, &path, &registry, &storage).unwrap();
    full.checkpoint().unwrap();
    let native = full.into_rowless_authority().unwrap();
    let mut intents = Vec::new();
    for (ordinal, scenario) in ["rotation", "append", "nested"].into_iter().enumerate() {
        let snap = native.snapshot().unwrap();
        let old = cont1131_tree_coordinates(snap.physical_direct_root(), left, right, 0, true);
        let source = snap.revision_id(); let target = RevisionId::new(source.raw() + 1);
        let edit = SourceIssuedFiniteRelationEdit657 { relation: right, removed: vec![], updated: vec![], created: vec![row(7)] };
        let effect = native.issue_source_issued_finite_effect657(source, target, &[edit]).unwrap();
        drop(snap);
        let tx = ClientTransactionId::new(u128::from(base + 10 + ordinal as u64));
        assert!(matches!(native.commit_source_issued_finite655(tx, &effect).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
        intents.push((tx, effect));
        let snap = native.snapshot().unwrap();
        let new = cont1131_tree_coordinates(snap.physical_direct_root(), left, right, 0, true);
        oracle.extend(cont1127_coordinate_surplus(&new, &old));
        cont1127_check_coordinates(snap.materialization(id).unwrap(), &oracle);
        drop(snap);
        let before_stage = fs::metadata(&path).unwrap().len();
        let mut staged_end = None;
        let mut target = target;
        let result = native.test_release_causal_history_after_stage_h0010(&mut || {
            let end = fs::metadata(&path).unwrap().len();
            assert!(end > before_stage, "stage occupies a real CFNA extent");
            staged_end = Some(end);
            match scenario {
                "rotation" => {
                    native.checkpoint_rowless458().unwrap();
                    let rotated = fs::metadata(&path).unwrap().len();
                    native.compact_obsolete_generations_rowless456().unwrap();
                    assert_eq!(fs::metadata(&path).unwrap().len(), rotated, "stage pin prevents relocation");
                }
                "append" => {
                    let snap = native.snapshot().unwrap();
                    let old = cont1131_tree_coordinates(snap.physical_direct_root(), left, right, 0, true);
                    let next = RevisionId::new(target.raw()+1);
                    let edit = SourceIssuedFiniteRelationEdit657 { relation: left, removed: vec![], updated: vec![], created: vec![row(7)] };
                    let effect = native.issue_source_issued_finite_effect657(target, next, &[edit]).unwrap();
                    drop(snap);
                    let tx = ClientTransactionId::new(u128::from(base+99));
                    assert!(matches!(native.commit_source_issued_finite655(tx, &effect).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
                    assert!(fs::metadata(&path).unwrap().len() > end, "append lands beyond the stage");
                    intents.push((tx,effect)); target = next;
                    let snap = native.snapshot().unwrap();
                    let new = cont1131_tree_coordinates(snap.physical_direct_root(), left, right, 0, true);
                    oracle.extend(cont1127_coordinate_surplus(&new, &old));
                    cont1127_check_coordinates(snap.materialization(id).unwrap(), &oracle);
                }
                "nested" => {
                    native.release_causal_history_rowless938().unwrap().unwrap();
                    assert!(fs::metadata(&path).unwrap().len() > end, "nested cut has a disjoint reservation");
                    let nested = fs::metadata(&path).unwrap().len();
                    native.compact_obsolete_generations_rowless456().unwrap();
                    assert_eq!(fs::metadata(&path).unwrap().len(), nested, "outer stage pin prevents relocation");
                }
                _ => unreachable!(),
            }
        });
        let end = staged_end.unwrap();
        assert!(matches!(result, Err(DurableRuntimeCheckpointError::Durability(kernel_durability::DurabilityError::Protocol { .. }))), "{scenario} {result:?}");
        assert_eq!(native.snapshot().unwrap().revision_id(), target);
        if scenario != "nested" { assert!(native.release_causal_history_rowless938().unwrap().is_some()); }
        else { assert!(native.release_causal_history_rowless938().unwrap().is_none()); }
        for (tx, effect) in &intents { parallel_history_h0002_check_retry(&native, *tx, effect, target); }
        native.compact_obsolete_generations_rowless456().unwrap();
        println!("H0011_STAGE_CONFLICT profile={mode} scenario={scenario} stale_end={end} PASS");
    }
    let target = native.snapshot().unwrap().revision_id();
    drop(native);
    let (store, scan) = parallel_history_h0001_store(&path, mode);
    assert_eq!(scan.durable_revision(), target);
    assert!(scan.committed().is_empty());
    assert!(store.current_persisted_material1047().unwrap().replay_cut_authority_h0001().is_some());
    assert!(store.early_source_segments1034().unwrap().is_empty());
    drop(store);
    let cold = cont1115_bootstrap_open(&path, mode);
    let snap = cold.snapshot().unwrap();
    cont1127_check_coordinates(snap.materialization(id).unwrap(), &oracle);
    drop(snap);
    for (tx, effect) in &intents { parallel_history_h0002_check_retry(&cold, *tx, effect, target); }
    drop(cold);
    fs::remove_file(path).unwrap();
    }
}

fn parallel_history_h0013_native_successor_stream(mode: u64, abort_first: bool) {
    use crate::SourceIssuedFiniteRelationEdit657;
    let base = 1_930_000 + mode * 100 + if abort_first { 1000 } else { 0 };
    let (mut context, registry, left, right, eq) = two_relation_context();
    context.schema = Schema::new(context.schema.revision);
    for relation in [left, right] {
        context.schema.define_relation(RelationDef { id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::I64); 2],
            semantics: RelationSemantics::Bag { column_equivalences: vec![eq; 2] },
        }).unwrap();
    }
    let id = MaterializationId::new(u128::from(base + 1));
    let query = cont1131_tree_queries(left, right, eq, true)[0].clone();
    let row = |key| vec![Value::I64(key % 2), Value::I64(key)];
    let mut model = kernel_model::FiniteModel::default();
    let mut physical = PhysicalStore::default();
    let mut layouts = BTreeMap::new();
    for relation in [left, right] {
        let rows = [7, 8, 7, 9].into_iter().map(row).collect::<Vec<_>>();
        model.relations.insert(relation, rows.clone());
        physical.install(relation, LayoutBinding::RECOVERY_ROW_STORE, NativeRelation::row_store(rows)).unwrap();
        layouts.insert(relation, LayoutBinding::RECOVERY_ROW_STORE);
    }
    let revision = kernel_revision::Revision::build(RevisionId::new(base), &context, &registry,
        kernel_model::DatabaseState { model, ..Default::default() }).unwrap();
    let bundle = RuntimeRevisionBundle::build(revision, physical, layouts,
        &[RuntimeMaterializationSpec { id, query }], &registry).unwrap();
    let mut oracle = cont1131_tree_coordinates(bundle.physical_direct_root(), left, right, 0, true);
    let dir = durable_test_dir(&format!("parallel-history-h0013-{mode}-{abort_first}"));
    let path = if mode == 0 { dir.clone() } else { dir.with_extension("cfmd") };
    let storage = RuntimeStorageOptions::new(if mode == 0 { RuntimeDurabilityBackend::Directory }
        else { RuntimeDurabilityBackend::SingleFile }).with_encryption(cont1115_bootstrap_encryption(mode));
    let full = DurableRuntime::create_with_storage_options(bundle, &path, &registry, &storage).unwrap();
    full.checkpoint().unwrap();
    let mut native = full.into_rowless_authority().unwrap();
    let mut intents = Vec::new();
    let mut commit = |native: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>, relation, key, insert| {
        let snap = native.snapshot().unwrap();
        let old = cont1131_tree_coordinates(snap.physical_direct_root(), left, right, 0, true);
        let leaf = snap.physical_direct_root().relation(relation).unwrap();
        let removed = if insert { vec![] } else { vec![(leaf.occurrence().iter_occurrence_handles_in_logical_order()
            .find(|h| leaf.row(*h) == Some(row(key))).unwrap(), row(key))] };
        let edit = SourceIssuedFiniteRelationEdit657 { relation, removed, updated: vec![], created: if insert { vec![row(key)] } else { vec![] } };
        let source = snap.revision_id();
        let target = RevisionId::new(source.raw()+1);
        let effect = native.issue_source_issued_finite_effect657(source, target, &[edit]).unwrap();
        drop(snap);
        let tx = ClientTransactionId::new(u128::from(base+100+target.raw()));
        assert!(matches!(native.commit_source_issued_finite655(tx, &effect).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
        intents.push((tx, effect));
        let snap = native.snapshot().unwrap();
        let new = cont1131_tree_coordinates(snap.physical_direct_root(), left, right, 0, true);
        for (_, value) in cont1127_coordinate_surplus(&old, &new) {
            let pos = oracle.iter().position(|v| v.1 == value).unwrap(); oracle.remove(pos);
        }
        oracle.extend(cont1127_coordinate_surplus(&new, &old));
        cont1127_check_coordinates(snap.materialization(id).unwrap(), &oracle);
        target
    };
    for (relation,key,insert) in [(right,7,true),(left,8,true),(right,9,false)] { commit(&native,relation,key,insert); }
    let origin = native.release_causal_history_rowless938().unwrap().unwrap().base_revision;
    native.compact_obsolete_generations_rowless456().unwrap();
    drop(native);
    let (store, scan) = parallel_history_h0001_store(&path, mode);
    assert_eq!(scan.base_revision(), origin);
    let original = store.current_persisted_material1047().unwrap();
    let proof = *original.replay_cut_authority_h0001().unwrap();
    drop(original); drop(store);
    native = cont1115_bootstrap_open(&path, mode);
    let first = commit(&native,right,9,true);
    let started = native.begin_replay_successor_stream_h0013(256).unwrap();
    assert!(!started.ready_to_publish);
    assert!(native.begin_replay_successor_stream_h0013(256).is_err());
    assert!(native.finalize_replay_successor_stream_h0013().is_err());
    assert!(native.write_replay_successor_stream_h0013(1).unwrap().chunks_written > 0);
    if abort_first {
        native.test_advance_stream_epoch_h0013();
        assert!(native.write_replay_successor_stream_h0013(usize::MAX).unwrap().ready_to_publish);
        assert!(matches!(native.finalize_replay_successor_stream_h0013(), Err(kernel_durability::DurabilityError::Protocol {
            reason: "native successor stream administrative authority changed", .. })));
        assert!(native.write_replay_successor_stream_h0013(1).is_err());
        drop(native);
        let (store, scan) = parallel_history_h0001_store(&path, mode);
        assert_eq!(scan.base_revision(), origin);
        assert_eq!(scan.durable_revision(), first);
        assert_eq!(store.current_persisted_material1047().unwrap().replay_cut_authority_h0001(), Some(&proof));
        drop(store);
        native = cont1115_bootstrap_open(&path, mode);
        native.begin_replay_successor_stream_h0013(256).unwrap();
    }
    let second = commit(&native,left,7,false);
    assert!(native.write_replay_successor_stream_h0013(usize::MAX).unwrap().ready_to_publish);
    assert_eq!(native.finalize_replay_successor_stream_h0013().unwrap().base_revision, first);
    native.compact_obsolete_generations_rowless456().unwrap();
    drop(native);
    let (store, scan) = parallel_history_h0001_store(&path, mode);
    assert_eq!(scan.base_revision(), first);
    assert_eq!(scan.durable_revision(), second);
    assert_eq!(scan.committed().len(), 1);
    assert!(store.current_persisted_material1047().unwrap().replay_cut_authority_h0001().is_none());
    let retained = store.early_source_transcript1034().unwrap().unwrap();
    assert_eq!(retained.replay_cut_authority_h0001(), Some(&proof));
    assert_eq!(retained.recovery_scan().durable_revision(), first);
    assert_eq!(retained.recovery_scan().committed().len(), 1);
    drop(retained); drop(store);
    native = cont1115_bootstrap_open(&path, mode);
    let third = commit(&native,left,7,true);
    native.begin_replay_successor_stream_h0013(256).unwrap();
    assert!(native.write_replay_successor_stream_h0013(usize::MAX).unwrap().ready_to_publish);
    assert_eq!(native.finalize_replay_successor_stream_h0013().unwrap().base_revision, third);
    native.compact_obsolete_generations_rowless456().unwrap();
    drop(native);
    let (store, scan) = parallel_history_h0001_store(&path, mode);
    assert_eq!(scan.base_revision(), third);
    assert!(scan.committed().is_empty());
    let retained = store.early_source_transcript1034().unwrap().unwrap();
    assert_eq!(retained.replay_cut_authority_h0001(), Some(&proof));
    assert_eq!(retained.recovery_scan().committed().len(), 3);
    assert_eq!(store.early_source_segments1034().unwrap().iter().map(|s| s.source_generations).sum::<u64>(), 2);
    drop(retained); drop(store);
    native = cont1115_bootstrap_open(&path, mode);
    drop(commit);
    let snap = native.snapshot().unwrap();
    cont1127_check_coordinates(snap.materialization(id).unwrap(), &oracle);
    drop(snap);
    for (tx,effect) in &intents { parallel_history_h0002_check_retry(&native, *tx, effect, third); }
    assert_eq!(native.release_causal_history_rowless938().unwrap().unwrap().base_revision, third);
    native.compact_obsolete_generations_rowless456().unwrap();
    drop(native);
    let (store, scan) = parallel_history_h0001_store(&path, mode);
    assert_eq!(scan.base_revision(), third);
    assert!(scan.committed().is_empty());
    assert!(store.early_source_segments1034().unwrap().is_empty());
    let renewed = store.current_persisted_material1047().unwrap();
    assert_eq!(renewed.replay_cut_authority_h0001().unwrap().source_revision(), origin);
    assert_eq!(renewed.replay_cut_authority_h0001().unwrap().commits(), 3);
    drop(renewed); drop(store);
    native = cont1115_bootstrap_open(&path, mode);
    let snap = native.snapshot().unwrap();
    cont1127_check_coordinates(snap.materialization(id).unwrap(), &oracle);
    drop(snap);
    for (tx,effect) in &intents { parallel_history_h0002_check_retry(&native, *tx, effect, third); }
    drop(native);
    if mode == 0 { std::fs::remove_dir_all(&path).unwrap(); } else { std::fs::remove_file(&path).unwrap(); }
    println!("H0013_NATIVE_STREAM profile={mode} abandoned_partial={abort_first} two_successors=2 recut=PASS");
}

#[test]
fn parallel_history_h0013_native_successor_stream_all_profiles() {
    for mode in 0..3 { for abandoned in [false,true] { parallel_history_h0013_native_successor_stream(mode,abandoned); } }
}

#[derive(Clone, Debug)]
struct ReplayFreshnessFixtureH0014 {
    signing: ed25519_dalek::SigningKey,
    state: std::sync::Arc<std::sync::Mutex<Option<kernel_auth::SignedFreshnessAuthority>>>,
    fault: std::sync::Arc<std::sync::atomic::AtomicU8>,
}
impl ReplayFreshnessFixtureH0014 {
    fn new() -> Self {
        Self { signing: ed25519_dalek::SigningKey::from_bytes(&[0x6a; 32]),
            state: Default::default(), fault: Default::default() }
    }
    fn boxed(&self) -> Box<dyn kernel_durability::ExternalFreshnessAuthority> { Box::new(self.clone()) }
}
impl kernel_durability::ExternalFreshnessAuthority for ReplayFreshnessFixtureH0014 {
    fn read_signed(&mut self, lineage: [u8; 32]) -> Result<Option<kernel_auth::SignedFreshnessAuthority>, kernel_durability::DurabilityError> {
        Ok(self.state.lock().unwrap().clone().filter(|signed| signed.state.lineage_id() == lineage))
    }
    fn compare_and_set_signed(&mut self, expected: Option<kernel_auth::AuthorityDigest>, next: kernel_auth::FreshnessAuthorityState)
        -> Result<kernel_auth::SignedFreshnessAuthority, kernel_durability::DurabilityError> {
        let mut state = self.state.lock().unwrap();
        assert_eq!(state.as_ref().map(kernel_auth::freshness_authority_record_digest), expected);
        let signed = kernel_auth::sign_freshness_authority(&self.signing, next);
        *state = Some(signed.clone());
        Ok(signed)
    }
    fn compare_and_rebind_signed(&mut self, source: [u8; 32], expected: kernel_auth::AuthorityDigest,
        next: kernel_auth::FreshnessAuthorityState) -> Result<kernel_auth::SignedFreshnessAuthority, kernel_durability::DurabilityError> {
        use std::sync::atomic::Ordering;
        let fault = self.fault.swap(0, Ordering::SeqCst);
        if fault == 1 { return Err(kernel_durability::DurabilityError::Io(std::io::Error::other("H0014 before CAS"))); }
        let mut state = self.state.lock().unwrap();
        let old = state.as_ref().unwrap();
        let previous = old.durable_cut().unwrap();
        let kernel_auth::FreshnessAuthorityState::DurableCut(cut) = next else { panic!("expected durable rebind") };
        assert_eq!(previous.store_id, source);
        assert_eq!(kernel_auth::freshness_authority_record_digest(old), expected);
        assert_eq!(cut.previous_generation, Some(previous.generation_digest));
        assert_ne!(cut.store_id, source);
        let signed = kernel_auth::sign_freshness_authority(&self.signing, next);
        *state = Some(signed.clone());
        if fault == 2 { return Err(kernel_durability::DurabilityError::Io(std::io::Error::other("H0014 lost CAS response"))); }
        Ok(signed)
    }
}

fn parallel_history_h0014_freshness_rebind(path: &std::path::Path, mode: u64,
    issued: &kernel_durability::DurableCausalCheckpoint416,
    proof: Option<kernel_durability::ReplayCutAuthorityH0001>) {
    use kernel_durability::{DurableRevisionStore, ExternalFreshnessConfig};
    use std::sync::atomic::Ordering;
    let encryption = cont1115_bootstrap_encryption(mode);
    let source_path = path.with_extension("h0014-fresh-source.cfmd");
    let failed_path = path.with_extension("h0014-fresh-failed.cfmd");
    let target_path = path.with_extension("h0014-fresh-target.cfmd");
    let mut source = DurableRevisionStore::restore_single_file_backup(path, &encryption, &source_path, &encryption).unwrap();
    let revision = source.checkpoint_revision().unwrap().clone();
    let authority = ReplayFreshnessFixtureH0014::new();
    let source_config = ExternalFreshnessConfig::bootstrap([0x31; 32], 1,
        &[authority.signing.verifying_key().to_bytes()], 1).unwrap();
    let mut target_config = source_config.clone(); target_config.store_id = [0x32; 32];
    source.adopt_external_freshness(source_config.clone(), authority.boxed()).unwrap();
    let image = source.canonical_persistence_image(&revision).unwrap();
    let expected = source.current_persisted_material1047().unwrap();
    assert_eq!(expected.replay_cut_authority_h0001(), proof.as_ref());
    assert_eq!(source.causal_output_checkpoint416(), Some(issued));
    assert!(DurableRevisionStore::stage_single_file_from_persistence_image(&target_path, &encryption, &image).is_err());
    assert!(DurableRevisionStore::stage_single_file_from_persistence_image_with_external_freshness_rebind(
        &target_path, &encryption, &image, source_config.clone(), authority.boxed()).is_err());
    assert!(!target_path.exists());
    if mode == 2 {
        assert!(DurableRevisionStore::stage_single_file_from_persistence_image_with_external_freshness_rebind(
            &target_path, &kernel_durability::StorageEncryption::None, &image, target_config.clone(), authority.boxed()).is_err());
        assert!(!target_path.exists());
    }
    authority.fault.store(1, Ordering::SeqCst);
    assert!(DurableRevisionStore::stage_single_file_from_persistence_image_with_external_freshness_rebind(
        &failed_path, &encryption, &image, target_config.clone(), authority.boxed()).is_err());
    assert!(failed_path.exists());
    assert!(DurableRevisionStore::open_single_file_with_encryption(&failed_path, &encryption).is_err());
    assert!(DurableRevisionStore::open_single_file_with_external_freshness_and_encryption(&failed_path,
        target_config.clone(), authority.boxed(), &encryption).is_err());
    drop(expected);
    drop(source);
    let (mut source, _) = DurableRevisionStore::open_single_file_with_external_freshness_and_encryption(&source_path,
        source_config.clone(), authority.boxed(), &encryption).unwrap();
    authority.fault.store(2, Ordering::SeqCst);
    let target = source.transfer_external_freshness_to_single_file(&revision, &target_path, &encryption,
        target_config.clone(), authority.boxed()).unwrap();
    assert!(source.requires_recovery());
    assert_eq!(target.causal_output_checkpoint416(), Some(issued));
    drop(target); drop(source);
    assert!(DurableRevisionStore::open_single_file_with_external_freshness_and_encryption(&source_path,
        source_config, authority.boxed(), &encryption).is_err());
    assert!(DurableRevisionStore::open_single_file_with_encryption(&target_path, &encryption).is_err());
    let (target, scan) = DurableRevisionStore::open_single_file_with_external_freshness_and_encryption(&target_path,
        target_config.clone(), authority.boxed(), &encryption).unwrap();
    assert_eq!(scan.durable_revision(), revision.id());
    assert!(scan.committed().is_empty());
    let material = target.current_persisted_material1047().unwrap();
    assert_eq!(material.replay_cut_authority_h0001(), proof.as_ref());
    if proof.is_some() {
        assert_eq!(material.certify_replay_cut_h0001(issued), Ok(1));
    } else {
        let archive = target.early_source_transcript1034().unwrap().unwrap();
        assert_eq!(crate::runtime_impl::certify_archived_replayed_causal_head788(&archive, issued), Ok(1));
    }
    drop(material); drop(target);
    assert!(DurableRevisionStore::open_single_file_with_external_freshness_and_encryption(&failed_path,
        target_config, authority.boxed(), &encryption).is_err());
    for p in [source_path, failed_path, target_path] { std::fs::remove_file(p).unwrap(); }
    println!("H0014_FRESHNESS_REBIND source_profile={mode} direct={} fail_before_and_lost_response PASS", proof.is_some());
}

fn parallel_history_h0014_authenticated_fork(
    source: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>, path: &std::path::Path,
    mode: u64, id: MaterializationId, left: SemanticId, right: SemanticId,
    oracle: &[ProductCoordinate1127], proof: kernel_durability::ReplayCutAuthorityH0001,
    parent_intent: &(ClientTransactionId, kernel_semantics::CarrierCommitEffect),
) {
    use ed25519_dalek::Signer as _;
    use kernel_durability::{ReplicaId, ReplicationBranchId, ReplicationMembership, ReplicationMembershipChange,
        ReplicationClusterId, ReplicationPeerAuthPolicy, DurableRevisionStore};
    use crate::SourceIssuedFiniteRelationEdit657;
    let origin = ReplicaId::new(1);
    let branch = ReplicationBranchId::new(1414);
    let key = ed25519_dalek::SigningKey::from_bytes(&[0x6b; 32]);
    let trust = kernel_auth::TrustRootSet::bootstrap(1, &[key.verifying_key().to_bytes()]).unwrap();
    source.install_replication_membership562(ReplicationMembershipChange { next: ReplicationMembership {
        epoch: 1, members: [origin].into_iter().collect(), quorum_size: 1,
    }, acknowledged_by_previous: BTreeSet::new() }).unwrap();
    source.install_replication_peer_auth_policy563(ReplicationPeerAuthPolicy {
        cluster: ReplicationClusterId([0x6b; 32]), trust_epoch: 1,
        peer_keys: [(origin, kernel_auth::key_id(key.verifying_key().as_bytes()))].into_iter().collect(),
    }, &trust).unwrap();
    let issue = source.replication_issue_and_admit_native_source847(&trust, origin, branch,
        |message| key.sign(message).to_bytes()).unwrap().expect("original proof-bearing first issue");
    let child_path = path.with_extension("h0014-fork.cfmd");
    let denied = path.with_extension("h0014-fork-denied.cfmd");
    let encryption = cont1115_bootstrap_encryption(mode);
    assert!(source.fork_authenticated_rowless_to_single_file849(&denied, &encryption, &trust,
        ReplicaId::new(2), branch).is_err());
    assert!(!denied.exists());
    let child = source.fork_authenticated_rowless_to_single_file849(&child_path, &encryption, &trust, origin, branch).unwrap();
    let parent = child.authenticated_fork_parent849().unwrap().unwrap();
    assert_eq!(parent.source(), Some(issue));
    assert!(parent.verify_origin(&trust));
    let head = issue.checkpoint_revision;
    let snap = child.snapshot().unwrap();
    cont1127_check_coordinates(snap.materialization(id).unwrap(), oracle);
    let before = cont1131_tree_coordinates(snap.physical_direct_root(), left, right, 0, true);
    drop(snap);
    assert!(child.replication_native_source_issue834(origin, branch).unwrap().is_none());
    drop(child);
    let (store, _) = DurableRevisionStore::open_single_file_with_encryption(&child_path, &encryption).unwrap();
    let material = store.current_persisted_material1047().unwrap();
    assert_eq!(material.replay_cut_authority_h0001(), Some(&proof));
    assert_eq!(material.certify_replay_cut_h0001(store.causal_output_checkpoint416().unwrap()), Ok(1));
    assert_eq!(store.published_fork_parent845(), Some(&parent));
    drop(material); drop(store);
    let child = DurableRuntime::open_single_file_rowless_authority558(&child_path, &encryption).unwrap();
    let target = RevisionId::new(head.raw() + 1);
    let edit = SourceIssuedFiniteRelationEdit657 { relation: right, removed: vec![], updated: vec![],
        created: vec![vec![Value::I64(1), Value::I64(11)]] };
    let effect = child.issue_source_issued_finite_effect657(head, target, &[edit]).unwrap();
    assert!(matches!(child.commit_source_issued_finite655(parent_intent.0, &effect).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
    parallel_history_h0002_check_retry(source, parent_intent.0, &parent_intent.1, head);
    let snap = child.snapshot().unwrap();
    let after = cont1131_tree_coordinates(snap.physical_direct_root(), left, right, 0, true);
    let mut expected = oracle.to_vec();
    for (_, value) in cont1127_coordinate_surplus(&before, &after) {
        let pos = expected.iter().position(|v| v.1 == value).unwrap(); expected.remove(pos);
    }
    expected.extend(cont1127_coordinate_surplus(&after, &before));
    cont1127_check_coordinates(snap.materialization(id).unwrap(), &expected);
    drop(snap);
    assert_eq!(child.release_causal_history_rowless938().unwrap().unwrap().base_revision, target);
    child.compact_obsolete_generations_rowless456().unwrap();
    drop(child);
    let (store, _) = DurableRevisionStore::open_single_file_with_encryption(&child_path, &encryption).unwrap();
    let material = store.current_persisted_material1047().unwrap();
    let renewed = material.replay_cut_authority_h0001().unwrap();
    assert_eq!(renewed.source_revision(), proof.target_revision());
    assert_eq!(renewed.target_revision(), target);
    assert_eq!(store.published_fork_parent845(), Some(&parent));
    assert!(store.early_source_segments1034().unwrap().is_empty());
    drop(material); drop(store);
    let child = DurableRuntime::open_single_file_rowless_authority558(&child_path, &encryption).unwrap();
    cont1127_check_coordinates(child.snapshot().unwrap().materialization(id).unwrap(), &expected);
    parallel_history_h0002_check_retry(&child, parent_intent.0, &effect, target);
    assert_eq!(child.authenticated_fork_parent849().unwrap(), Some(parent));
    assert_eq!(source.snapshot().unwrap().revision_id(), head);
    cont1127_check_coordinates(source.snapshot().unwrap().materialization(id).unwrap(), oracle);
    drop(child);
    std::fs::remove_file(child_path).unwrap();
    println!("H0014_FORK profile={mode} parent_proof_and_independent_retry_and_child_recut PASS");
}

#[cfg(target_os="linux")]
#[test]
fn cont1155_replay_scratch_budget_rotation_maintenance() {
    use crate::SourceIssuedFiniteRelationEdit657;
    use kernel_durability::ReplayCutScratchDebtH0012;
    for mode in [1u64, 2] {
        let (mut context, registry, left, right, eq) = two_relation_context();
        context.schema = Schema::new(context.schema.revision);
        for relation in [left, right] {
            context.schema.define_relation(RelationDef { id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64); 2],
                semantics: RelationSemantics::Bag { column_equivalences: vec![eq; 2] },
            }).unwrap();
        }
        let base = 2_320_000 + mode * 1000;
        let id = MaterializationId::new(u128::from(base + 1));
        let query = cont1131_tree_queries(left, right, eq, true)[0].clone();
        let row = |n| vec![Value::I64(n % 2), Value::I64(n)];
        let mut model = kernel_model::FiniteModel::default();
        let mut physical = PhysicalStore::default();
        let mut layouts = BTreeMap::new();
        for relation in [left, right] {
            let rows = [7, 8, 7, 9].into_iter().map(row).collect::<Vec<_>>();
            model.relations.insert(relation, rows.clone());
            physical.install(relation, LayoutBinding::RECOVERY_ROW_STORE, NativeRelation::row_store(rows)).unwrap();
            layouts.insert(relation, LayoutBinding::RECOVERY_ROW_STORE);
        }
        let revision = kernel_revision::Revision::build(RevisionId::new(base), &context, &registry,
            kernel_model::DatabaseState { model, ..Default::default() }).unwrap();
        let bundle = RuntimeRevisionBundle::build(revision, physical, layouts,
            &[RuntimeMaterializationSpec { id, query }], &registry).unwrap();
        let mut oracle = cont1131_tree_coordinates(bundle.physical_direct_root(), left, right, 0, true);
        let path = durable_test_dir(&format!("cont1155-scratch-maintenance-{mode}")).with_extension("cfmd");
        let storage = RuntimeStorageOptions::new(RuntimeDurabilityBackend::SingleFile).with_encryption(cont1115_bootstrap_encryption(mode));
        let full = DurableRuntime::create_with_storage_options(bundle, &path, &registry, &storage).unwrap();
        full.checkpoint().unwrap();
        let native = full.into_rowless_authority().unwrap();
        let mut intents = Vec::new();
        let mut append = |native: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>, insert: bool| {
            let snap = native.snapshot().unwrap();
            let old = cont1131_tree_coordinates(snap.physical_direct_root(), left, right, 0, true);
            let leaf = snap.physical_direct_root().relation(right).unwrap();
            let removed = if insert { vec![] } else { vec![(leaf.occurrence().iter_occurrence_handles_in_logical_order()
                .find(|h| leaf.row(*h) == Some(row(11))).unwrap(), row(11))] };
            let source = snap.revision_id(); let target = RevisionId::new(source.raw() + 1);
            let edit = SourceIssuedFiniteRelationEdit657 { relation: right, removed, updated: vec![],
                created: if insert { vec![row(11)] } else { vec![] } };
            let effect = native.issue_source_issued_finite_effect657(source, target, &[edit]).unwrap();
            drop(snap);
            let tx = ClientTransactionId::new(u128::from(target.raw()+100));
            assert!(matches!(native.commit_source_issued_finite655(tx, &effect).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
            intents.push((tx,effect));
            let snap = native.snapshot().unwrap();
            let new = cont1131_tree_coordinates(snap.physical_direct_root(), left, right, 0, true);
            for (_, value) in cont1127_coordinate_surplus(&old, &new) {
                let pos = oracle.iter().position(|v| v.1 == value).unwrap(); oracle.remove(pos);
            }
            oracle.extend(cont1127_coordinate_surplus(&new, &old));
            cont1127_check_coordinates(snap.materialization(id).unwrap(), &oracle);
        };
        append(&native, true);
        for n in 0..ReplayCutScratchDebtH0012::MAX_RESERVATIONS1155 {
            let before = std::fs::metadata(&path).unwrap().len();
            let mut ran = false;
            let result = native.test_release_causal_history_after_stage_h0010(&mut || {
                ran = true;
                assert!(std::fs::metadata(&path).unwrap().len() > before);
                append(&native, n % 2 != 0);
            });
            assert!(ran, "reservation {n} failed prematurely: {result:?}");
            assert!(matches!(result, Err(DurableRuntimeCheckpointError::Durability(kernel_durability::DurabilityError::Protocol { .. }))));
        }
        let target = native.snapshot().unwrap().revision_id();
        let len = std::fs::metadata(&path).unwrap().len();
        let budget_error = |result| assert!(matches!(result, Err(DurableRuntimeCheckpointError::Durability(
            kernel_durability::DurabilityError::Protocol { reason: "native checkpoint scratch budget exhausted; rotate checkpoint required", .. }))));
        budget_error(native.release_causal_history_rowless938());
        assert_eq!(std::fs::metadata(&path).unwrap().len(), len);
        drop(native);
        let (store, scan) = parallel_history_h0001_store(&path, mode);
        let debt = store.replay_cut_scratch_debt_h0012().unwrap();
        assert_eq!(debt.active_reservations, ReplayCutScratchDebtH0012::MAX_RESERVATIONS1155);
        assert_eq!(debt.reusable_tail_bytes, 0);
        assert!(!debt.allows_fresh_reservation1155());
        assert_eq!(scan.durable_revision(), target);
        drop(store);
        let native = cont1115_bootstrap_open(&path, mode);
        budget_error(native.release_causal_history_rowless938());
        assert_eq!(std::fs::metadata(&path).unwrap().len(), len);
        // The scratch budget restricts only fresh checkpoint reservations,
        // never a legal finite writer or the existing ordinary rotation.
        append(&native, false);
        let target = native.snapshot().unwrap().revision_id();
        native.checkpoint_rowless458().unwrap();
        native.compact_obsolete_generations_rowless456().unwrap();
        let compacted = std::fs::metadata(&path).unwrap().len();
        assert!(compacted < len);
        drop(native);
        let (store, scan) = parallel_history_h0001_store(&path, mode);
        assert_eq!(store.replay_cut_scratch_debt_h0012(), Some(Default::default()));
        assert_eq!(scan.durable_revision(), target);
        drop(store);
        let native = cont1115_bootstrap_open(&path, mode);
        assert_eq!(native.release_causal_history_rowless938().unwrap().unwrap().base_revision, target);
        native.compact_obsolete_generations_rowless456().unwrap();
        drop(native);
        let cold = cont1115_bootstrap_open(&path, mode);
        cont1127_check_coordinates(cold.snapshot().unwrap().materialization(id).unwrap(), &oracle);
        for (tx, effect) in &intents { parallel_history_h0002_check_retry(&cold, *tx, effect, target); }
        drop(cold);
        std::fs::remove_file(&path).unwrap();
        println!("CONT1155_NATIVE_SCRATCH profile={mode} reservations={} reserved_bytes={} before={} compacted={} intents={} PASS",
            debt.active_reservations, debt.active_reserved_bytes, len, compacted, intents.len());
    }
}

include!("parallel_history_h0016.rs");
