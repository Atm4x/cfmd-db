from pathlib import Path
import hashlib, zipfile, shutil, subprocess, difflib, datetime
BASE=Path('/mnt/data/CFMD_PASS653_CONT760_SOURCE_ONLY_2026-11-04.zip')
root=Path('/mnt/data/cont761_replay_source')
if root.exists(): shutil.rmtree(root)
root.mkdir(parents=True)
with zipfile.ZipFile(BASE) as z: z.extractall(root)
source_hash=hashlib.sha256(BASE.read_bytes()).hexdigest()
assert source_hash=='94c96b87e0fd1a46cfde7a46324bded901233a6b54185b68291d2ad542d91693'
subprocess.run(['git','init','-q'],cwd=root,check=True)
subprocess.run(['git','-c','user.name=Recovery','-c','user.email=local@example.invalid','add','-A'],cwd=root,check=True)
subprocess.run(['git','-c','user.name=Recovery','-c','user.email=local@example.invalid','commit','-qm','CONT760 exact source authority'],cwd=root,check=True)
def change(path,old,new):
    p=root/path;s=p.read_text()
    assert s.count(old)==1, (path,s.count(old),old[:50])
    p.write_text(s.replace(old,new,1))

# Recovered command 1: initial recognizer, replay admission and independent B1 order/row check.
change('crates/kernel-durability/src/descriptor/causal_checkpoint416.rs',
'''    #[must_use]
    pub fn requires_output_image_for_query416(''',
'''    /// A direct Bag scan has one source-issued B1 occurrence ordering. It may
    /// be rebound across a selective cut only after the caller certifies that
    /// the source and retained head have exactly the same ordered B1 handles
    /// and rows. This is not general Bag/Union chronological reconstruction.
    #[must_use]
    pub fn b1_identity_scan_source761(
        query: &kernel_query::RelExpr,
        context: &kernel_schema::SemanticContext,
    ) -> Option<kernel_types::SemanticId> {
        match query {
            kernel_query::RelExpr::Scan(relation)
                if context.schema.relation(*relation).is_some_and(|definition| {
                    matches!(definition.semantics, kernel_schema::RelationSemantics::Bag { .. })
                }) => Some(*relation),
            _ => None,
        }
    }

    #[must_use]
    pub fn requires_output_image_for_query416(''')
change('crates/kernel-durability/src/store/retention_cut748.rs',
'''        let mut scan_set_definitions = BTreeMap::new();''',
'''        let mut scan_set_definitions = BTreeMap::new();
        let mut b1_identity_scans = BTreeSet::new();''')
change('crates/kernel-durability/src/store/retention_cut748.rs',
'''            let relation = crate::DurableCausalCheckpoint416::head_owned_set_source416(
                &spec.query, source_context,
            ).ok_or_else(invalid)?;
            let result_type = spec.query.typecheck(source_context, &self.semantic_registry)
                .map_err(|_| invalid())?;
            if !matches!(result_type.semantics, kernel_schema::RelationSemantics::Set { .. }) {
                return Err(invalid());
            }''',
'''            let set = crate::DurableCausalCheckpoint416::head_owned_set_source416(
                &spec.query, source_context,
            );
            let b1 = crate::DurableCausalCheckpoint416::b1_identity_scan_source761(
                &spec.query, source_context,
            );
            let relation = set.or(b1).ok_or_else(invalid)?;
            let result_type = spec.query.typecheck(source_context, &self.semantic_registry)
                .map_err(|_| invalid())?;
            if (set.is_some() && !matches!(result_type.semantics, kernel_schema::RelationSemantics::Set { .. }))
                || (b1.is_some() && !matches!(result_type.semantics, kernel_schema::RelationSemantics::Bag { .. }))
            {
                return Err(invalid());
            }
            if b1.is_some() { b1_identity_scans.insert(relation); }''')
change('crates/kernel-durability/src/store/retention_cut748.rs',
'''                || (expired.contains(&id) && (!program.field_rewrites().is_empty()
                    || !program.relation_rewrites().is_empty()))''',
'''                || (expired.contains(&id) && (!program.field_rewrites().is_empty()
                    || !program.relation_rewrites().is_empty()))
                || (!b1_identity_scans.is_empty() && (!program.field_rewrites().is_empty()
                    || !program.relation_rewrites().is_empty()))''')
change('crates/kernel-plan/src/recovery.rs',
'''    original_head.certify_revision(head, &candidate.semantic_registry)?;
    if b1_frontiers740(&original_head)? != candidate.head_b1_frontiers {''',
'''    original_head.certify_revision(head, &candidate.semantic_registry)?;
    // Direct Bag Scan's chronological identity is exactly its pinned B1
    // occurrence sequence, but only while that sequence and every source row
    // remain unchanged throughout the erased/retained migration chain.
    let identity_scans = store.materialization_specs().iter().filter_map(|spec| {
        kernel_durability::DurableCausalCheckpoint416::b1_identity_scan_source761(
            &spec.query, original.checkpoint().semantic_context(),
        )
    }).collect::<std::collections::BTreeSet<_>>();
    if !identity_scans.is_empty() {
        let original_source = crate::runtime_impl::recover_cold_historical_physical_source721(
            &original, original.checkpoint(),
        )?;
        for relation in identity_scans {
            let source = original_source.relation(relation).ok_or_else(invalid)?;
            let target = original_head.relation(relation).ok_or_else(invalid)?;
            let old_order = source.occurrence().occurrence_handles_in_logical_order();
            let new_order = target.occurrence().occurrence_handles_in_logical_order();
            if old_order != new_order || old_order.iter().any(|handle| {
                source.row(*handle) != target.row(*handle)
            }) {
                return Err(invalid());
            }
        }
    }
    if b1_frontiers740(&original_head)? != candidate.head_b1_frontiers {''')

# Recovered command 2: causal B1 identity issuer verification; guards and rollback.
change('crates/kernel-durability/src/descriptor/causal_checkpoint416.rs',
'''    #[must_use]
    pub fn requires_output_image_for_query416(''',
'''    /// An identity Bag scan issued from B1 carries no historical raw row:
    /// every event is an ordered current B1 handle at the archived checkpoint.
    /// A higher layer must independently compare exact source/head B1 owners
    /// before using this as a selective retention admission certificate.
    pub fn certify_b1_identity_checkpoint761(
        &self,
        physical: &DurablePhysicalCheckpointImage,
        specs: &[DurableMaterializationSpec],
        context: &kernel_schema::SemanticContext,
    ) -> Result<(), &'static str> {
        self.validate416(physical, specs)?;
        if specs.len() != self.images.len() || specs.is_empty() {
            return Err("B1 identity coverage must be complete");
        }
        for (spec, image) in specs.iter().zip(&self.images) {
            let relation = Self::b1_identity_scan_source761(&spec.query, context)
                .ok_or("not an identity Bag scan")?;
            if spec.id != image.materialization || image.bytes.len() < 112 {
                return Err("B1 identity issuer does not match its registered scan");
            }
            let bytes = &image.bytes;
            let count = u64::from_le_bytes(bytes[72..80].try_into().map_err(|_| "bad image count")?);
            let count = usize::try_from(count).map_err(|_| "image count overflow")?;
            if count.checked_mul(49).and_then(|n| n.checked_add(112)) != Some(bytes.len())
                || u64::from_le_bytes(bytes[32..40].try_into().map_err(|_| "bad next event")?) != count as u64
            {
                return Err("B1 issuer contains historical payload or missing events");
            }
            for (index, event) in bytes[80..bytes.len()-32].chunks_exact(49).enumerate() {
                if u64::from_le_bytes(event[0..8].try_into().map_err(|_| "bad sequence")?) != index as u64
                    || u128::from_le_bytes(event[8..24].try_into().map_err(|_| "bad source relation")?) != relation.raw()
                    || u64::from_le_bytes(event[24..32].try_into().map_err(|_| "bad source epoch")?) != self.revision.raw()
                    || event[48] != 0
                {
                    return Err("B1 identity image has noncurrent or historical events");
                }
            }
        }
        Ok(())
    }

    #[must_use]
    pub fn requires_output_image_for_query416(''')
change('crates/kernel-durability/src/store/retention_partition736.rs',
'''            || self.causal_checkpoint416.is_some()
            || self.replication.has_retention_dependents734()''',
'''            || self.causal_checkpoint416.as_ref().is_some_and(|causal| {
                self.physical_checkpoint.as_ref().is_none_or(|physical| {
                    causal.certify_b1_identity_checkpoint761(
                        physical, &self.materialization_specs, revision.semantic_context(),
                    ).is_err()
                })
            })
            || self.replication.has_retention_dependents734()''')
change('crates/kernel-durability/src/store/retention_cut748.rs',
'''            || self.early_source687.is_some()
            || self.causal_checkpoint416.is_some()
            || !self.checkpoint_adoptions568.is_empty()''',
'''            || self.early_source687.is_some()
            || self.causal_checkpoint416.as_ref().is_some_and(|causal| {
                self.physical_checkpoint.as_ref().is_none_or(|physical| {
                    causal.certify_b1_identity_checkpoint761(
                        physical, &self.materialization_specs, head.semantic_context(),
                    ).is_err()
                })
            })
            || !self.checkpoint_adoptions568.is_empty()''')
change('crates/kernel-durability/src/store/retention_cut748.rs',
'''        let saved_physical = self.physical_checkpoint.clone();

        for complement''',
'''        let saved_physical = self.physical_checkpoint.clone();
        let saved_causal = self.causal_checkpoint416.clone();
        if !b1_identity_scans.is_empty() {
            // The source B1 identity order was proved stable by the issuing
            // kernel-plan path. The old generation-bound image must not be
            // republished under a different physical checkpoint domain.
            self.causal_checkpoint416 = None;
        }

        for complement''')
change('crates/kernel-durability/src/store/retention_cut748.rs',
'''                self.migration_complements = saved_complements;
                return Err(invalid());''',
'''                self.migration_complements = saved_complements;
                self.causal_checkpoint416 = saved_causal;
                return Err(invalid());''')
change('crates/kernel-durability/src/store/retention_cut748.rs',
'''            store.physical_checkpoint = saved_physical;
        };''',
'''            store.physical_checkpoint = saved_physical;
            store.causal_checkpoint416 = saved_causal;
        };''')

# Recovered command 3: test fixture edit and full positive test.
p=root/'crates/kernel-plan/tests/cont748_selective_publication.rs';s=p.read_text()
old='#[test]\nfn cont758_stateful_bag_scan_cannot_use_head_only_retention_admission() {'
assert s.count(old)==1
s=s.replace(old,'#[test]\nfn cont758_bag_predicate_cannot_use_b1_identity_retention_admission() {',1)
start=s.index('fn cont758_bag_predicate_cannot_use_b1_identity_retention_admission()');end=s.index('#[test]',start)
s=s[:start]+s[start:end].replace('MaintainedScanFixture758::BagScan','MaintainedScanFixture758::BagPredicate')+s[end:]
positive='''#[test]
fn cont761_b1_identity_bag_scan_publishes_without_losing_occurrence_multiplicity() {
    for expired_count in [1_u64, 2] {
        for profile in 0..3 {
            let path = std::env::temp_dir().join(format!(
                "cfmd-cont761-b1-identity-{expired_count}-{profile}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
                    .unwrap().as_nanos(),
            ));
            let encryption = if profile == 2 {
                kernel_durability::StorageEncryption::aes256_gcm_siv(
                    kernel_durability::StorageEncryptionKey::try_new([0x75; 32]).unwrap(),
                )
            } else { kernel_durability::StorageEncryption::None };
            let (head, _, _, txids, expired_markers, _) = seed_mixed_retention_case_with_set_scan757(
                &path, expired_count, (profile != 0).then_some(&encryption),
                false, false, false, MaintainedScanFixture758::BagScan,
            );
            let open = || if profile == 0 {
                DurableRevisionStore::open(&path)
            } else {
                DurableRevisionStore::open_single_file_with_encryption(&path, &encryption)
            };
            let (mut store, _) = open().unwrap();
            assert!(kernel_durability::DurableCausalCheckpoint416::requires_output_image_for_query416(
                &store.materialization_specs()[0].query, head.semantic_context(),
            ));
            publish_selective_migration_retention748(&mut store, &head, 10).unwrap();
            store.compact_obsolete_generations().unwrap();
            drop(store);
            for _ in 0..2 {
                let (reopened, scan) = open().unwrap();
                assert_eq!(scan.durable_revision(), head.id());
                assert_eq!(reopened.checkpoint_revision().unwrap(), &head);
                assert_eq!(reopened.materialization_specs().len(), 1);
                assert_eq!(reopened.revision_effect_ideal(head.id()).unwrap().unwrap().events().len(), 1);
                assert_eq!(reopened.transaction_outcome_at(IdempotencyEpoch::ZERO, txids[0]),
                    DurableTransactionOutcome::RetryHistoryExpired);
                assert_eq!(reopened.transaction_outcome_at(IdempotencyEpoch::ZERO, *txids.last().unwrap()),
                    DurableTransactionOutcome::Committed {target_revision: head.id()});
                assert_eq!(head.state().model.relations.get(&SemanticId::new(99_941)).unwrap().to_vec(),
                    vec![vec![Value::I64(1)], vec![Value::I64(2)], vec![Value::I64(2)]]);
            }
            let contents = if profile == 0 {
                let contents = std::fs::read_dir(&path).unwrap().filter_map(Result::ok)
                    .filter(|entry| entry.path().is_file())
                    .map(|entry| std::fs::read(entry.path()).unwrap()).collect::<Vec<_>>();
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

'''
marker='#[test]\nfn cont757_head_only_set_scan_plan_survives_selective_publication()'
assert s.count(marker)==1;s=s.replace(marker,positive+marker,1);p.write_text(s)

out=Path('/mnt/data')
text='''# CFMD PASS653 — CONT761 reconstruction from command journal

Recovered against SHA-256-pinned CONT760. Applied original recorded code-edit operations in sequence: first B1 Scan(Bag) recognizer and exact native source/head order comparison; second causal image validation/admission and rollback; third integration fixture and negative Bag-filter check.

The former session reported Rust 1.98.1 `cargo check` PASS for kernel-plan/kernel-durability and one B1 Scan(Bag) integration test PASS; those historical logs are not a substitute for fresh reruns. The current session's tool/runtime reset may require rerunning them.

**Safety boundary:** This is a narrow B1-identity Bag Scan with no row/field rewrites. It intentionally does not admit Bag predicates, Union, AntiJoin, stateful chronological outputs, ownership changes, or arbitrary Γ/pins. The source-issued causal image is generation-bound; the recovered code drops that image on publication. It does not yet prove a general durable chronological image carrying over to new authority. Publication gate R10 remains PARTIAL. Recovery remains 1/2.

WARNING: The reconstructed low-level causal certificate checks structural event format but not complete independent event-to-physical-B1 binding. The high-level publisher checks source/head ordered handles and rows. Additional hostile evidence and precise authorization coupling are required before promoting to general stateful publication.
'''
(out/'CONT761_RECOVERY_JOURNAL.md').write_text(text)
# keep a full reproduction script outside source; include copy in source docs
(root/'docs/status/pass653/CONT761_RECOVERY_JOURNAL.md').write_text(text)
report='''# CONT761 — recovery of interrupted work

## СЛЕДОВАТЬ ПЛАНАМ
Recovery R01/R10 first, no GitHub, no Legacy/Obsolete. Read PASS653_START_HERE.md, global roadmap, segmented tracker, previous CONT760 handoff.

## ТЕКУЩИЙ ПЛАН
Recover ordered recorded edits; verify source, compile, test actual selective B1 identity publication and persisted chronology, then broaden evidence and enter R11/R12 only after independent proofs.

## ПРОГРЕСС
Recovered exact ordered edits for the narrow B1 identity Bag scan from available command journal. A replay script and reverse patch form recovery evidence. The original run showed one directed test PASS after intermediate failed guard checks; no complete regression had been finished in the interrupted CONT761. No official gate changes.

## Seven official gates
Finite Ingress 6/7; Recovery 1/2; Native Serving 2/3; Native Inverse 10/11; Replication 3/4; Default Database 0/1; SQLite <=1.5x 0/1.

## Recovery R00–R12
R00 DONE, R01-R07 PARTIAL, R08 bounded DONE, R09-R10 PARTIAL, R11-R12 OPEN (`■◩◩◩◩◩◩◩■◩◩□□`).

## Known risks and open tests
The image dropped during recheckpoint is generation-bound; the new root has no independent chronological image. At low level certificate and high-level B1 identity compare are separate methods, so this does NOT certify general stateful Plan/Forest output. Test negative tampered images, original source vs head and true cold runtime materialization before admission can be generalized.
'''
(out/'CONT761_REPORT.md').write_text(report)
(out/'CONT761_NEXT_AGENT_PROMPT.md').write_text('CONT761 recovered from command journal against CONT760. Focus first on B1 identity/certificate coupling and actual cold materialization; then independently prove stateful source-issued chronological images. Do not claim R10 full or Recovery 2/2. No GitHub/Legacy edits.\n')
(root/'reports/CONT761_REPORT.md').write_text(report)
(root/'reports/CONT761_NEXT_AGENT_PROMPT.md').write_text((out/'CONT761_NEXT_AGENT_PROMPT.md').read_text())
(root/'PASS653_START_HERE.md').write_text((root/'PASS653_START_HERE.md').read_text()+ '\n\nCONT761: recovery details in reports/CONT761_REPORT.md and docs/status/pass653/CONT761_RECOVERY_JOURNAL.md.\n')
patch=out/'CFMD_PASS653_CONT761_FROM_CONT760.patch'
subprocess.run(['git','add','-N','.'],cwd=root,check=True)
with patch.open('w') as f:
    subprocess.run(['git','diff','--binary','HEAD'],cwd=root,check=True,stdout=f)
assert subprocess.run(['git','apply','--reverse','--check',str(patch)],cwd=root).returncode==0
with zipfile.ZipFile(BASE) as z: orig=set(z.namelist())
name='CFMD_PASS653_CONT761_SOURCE_ONLY_2026-11-05.zip'
archive=out/name
with zipfile.ZipFile(archive,'w',compression=zipfile.ZIP_DEFLATED,compresslevel=6) as z:
    for p in sorted(root.rglob('*')):
        if p.is_file() and '.git' not in p.relative_to(root).parts:
            z.write(p,p.relative_to(root).as_posix())
with zipfile.ZipFile(archive) as z:
    assert z.testzip() is None
    files=z.namelist()
    assert all((root/k).read_bytes()==z.read(k) for k in files)
manifest='''INPUT_SHA256={}\nOUTPUT_SHA256={}\nPATCH_SHA256={}\nFILES={}\nPATCH_FORWARD_REVERSE_CHECK=REVERSE_CHECK_PASS\nZIP_CRC_AND_BYTES=PASS\n'''.format(source_hash,hashlib.sha256(archive.read_bytes()).hexdigest(),hashlib.sha256(patch.read_bytes()).hexdigest(),len(files))
(out/'CONT761_ARTIFACT_MANIFEST.txt').write_text(manifest)
print('REPLAY_OK',name,'files',len(files),'zip bytes',archive.stat().st_size,'patch bytes',patch.stat().st_size)
print(manifest)
