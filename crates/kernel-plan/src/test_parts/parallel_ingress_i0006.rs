struct IngressEpochSeedI0006 {
    native: DurableRuntime<kernel_revision::RowlessRevisionCandidate>,
    original_id: u128,
    handle: kernel_types::StableRowHandle,
}

fn ingress_i0006_epoch_seed(mode: u64, file: &std::path::Path) -> IngressEpochSeedI0006 {
    use crate::SourceIssuedFiniteRelationEdit657;
    let base = 866_100_u64;
    let relation = sid(866_110);
    let equivalence = sid(866_111);
    let owner_type = sid(866_112);
    let source_fields = [sid(866_113), sid(866_114), sid(866_115)];
    let target_fields = [sid(866_116), sid(866_117), sid(866_118)];
    let entity = EntityId::new(866_119);
    let mut registry = SemanticRegistry::default();
    let (source_context, target_context, program) = p465_security_contexts(
        base, base + 1, relation, equivalence, owner_type,
        source_fields, target_fields, &mut registry,
    );
    let state = p465_security_state(
        owner_type, source_fields, relation, entity, [100, 0, 7],
    );
    let source = kernel_revision::Revision::build(
        RevisionId::new(base), &source_context, &registry, state.clone(),
    ).unwrap();
    let mut physical = PhysicalStore::default();
    physical.install(relation, LayoutBinding::RECOVERY_ROW_STORE, NativeRelation::row_store(vec![vec![Value::Text("security-anchor".into())]])).unwrap();
    let bundle = RuntimeRevisionBundle::build(source, physical, BTreeMap::from([(relation, LayoutBinding::RECOVERY_ROW_STORE)]), &[RuntimeMaterializationSpec { id: test_materialization_id(), query: RelExpr::Scan(relation) }], &registry).unwrap();
    let storage = RuntimeStorageOptions::new(if mode == 0 { RuntimeDurabilityBackend::Directory } else { RuntimeDurabilityBackend::SingleFile }).with_encryption(cont1115_bootstrap_encryption(mode));
    let runtime = DurableRuntime::create_with_storage_options(bundle, &file, &registry, &storage).unwrap();
    runtime.checkpoint().unwrap();
    let native = runtime.into_rowless_authority().unwrap();
    let handle = native.snapshot().unwrap().physical_direct_root()
        .relation(relation).unwrap().occurrence()
        .occurrence_handles_in_logical_order()[0];
    let first = RevisionId::new(base + 1);
    let carrier = native.issue_source_issued_finite_effect657(
        RevisionId::new(base), first,
        &[SourceIssuedFiniteRelationEdit657 {
            relation, removed: vec![], created: vec![],
            updated: vec![(
                handle, vec![Value::Text("security-anchor".into())],
                vec![Value::Text("security-target".into())],
            )],
        }],
    ).unwrap();
    let mut changed = state;
    changed.model.fields.insert((source_fields[0], entity), Value::I64(200));
    let delta = DurableModelDelta::between_nonrelation(
        native.snapshot().unwrap().rowless_revision().non_relation_view(),
        changed.non_relation_view(),
    );
    native.commit_source_issued_finite_model673(
        ClientTransactionId::new(866_120), &carrier, &delta,
    ).unwrap();
    let (original_id, original_target, count) =
        native.source_head_mixed_inverse672().unwrap().unwrap();
    assert_eq!(original_target, first);
    assert_eq!(count, 1);
    native.checkpoint_rowless458().unwrap();
    let migration_target = RevisionId::new(base + 2);
    let complement = DurableMigrationComplement::from_capsule(
        kernel_lens::ComplementCapsule {
            source_schema: source_context.schema.revision,
            target_schema: target_context.schema.revision,
            lens_spec: kernel_lens::LensSpecId(sid(866_121)),
            semantic_pins: kernel_lens::SemanticManifestId(sid(866_122)),
            encoding_version: 1, complement: Value::Unit,
        }, kernel_lens::ComplementRetention::Forever,
    );
    assert!(matches!(native.migrate_schema_source_native621(
        ClientTransactionId::new(866_123), migration_target, &program, &complement,
    ).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
    IngressEpochSeedI0006 { native, original_id, handle }
}

fn ingress_i0006_epoch_next() -> (SemanticRegistry, SemanticContext, SemanticContext, kernel_transport::SchemaMigrationProgram, DurableMigrationComplement) {
    let base = 866_100_u64;
    let (relation, equivalence, owner_type) = (sid(866_110), sid(866_111), sid(866_112));
    let target_fields = [sid(866_116), sid(866_117), sid(866_118)];
    let next_fields = [sid(866_130), sid(866_131), sid(866_132)];
    let mut registry = SemanticRegistry::default();
    let (middle, final_context, next_program) = p465_security_contexts(base + 1, base + 2, relation, equivalence, owner_type, target_fields, next_fields, &mut registry);
    let next_complement = DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule {
        source_schema: middle.schema.revision, target_schema: final_context.schema.revision,
        lens_spec: kernel_lens::LensSpecId(sid(866_133)), semantic_pins: kernel_lens::SemanticManifestId(sid(866_134)),
        encoding_version: 1, complement: Value::Unit,
    }, kernel_lens::ComplementRetention::Forever);
    (registry, middle, final_context, next_program, next_complement)
}

fn ingress_i0006_epoch_verify(bundle: &RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>, ctx: &SemanticContext, fields: [SemanticId; 3], inverted: bool, handle: kernel_types::StableRowHandle, registry: &SemanticRegistry) {
    let view = bundle.rowless_revision().non_relation_view();
    let entity = EntityId::new(866_119);
    let relation = sid(866_110);
    for (field, value) in fields.into_iter().zip([if inverted { 100 } else { 200 }, 0, 7]) { assert_eq!(view.fields.get(&(field, entity)), Some(&Value::I64(value))); }
    let expected = vec![Value::Text(if inverted { "security-anchor" } else { "security-target" }.into())];
    assert_eq!(bundle.physical_direct_root().relation(relation).unwrap().row(handle), Some(expected.clone()));
    assert_eq!(bundle.materialization(test_materialization_id()).unwrap().output_value(ctx, registry).unwrap().rows(), &[expected]);
    assert!(bundle.violation_state().is_zero());
    cont1089_verify_semantic_oracle(bundle, registry);
}

fn ingress_i0006_epoch_case(mode: u64, staged: bool, baseline: bool) {
    let dir = durable_test_dir(&format!("ingress-i0006-{mode}-{staged}-{baseline}"));
    let file = if mode == 0 { dir.clone() } else { dir.with_extension("cfmd") };
    let IngressEpochSeedI0006 { native, original_id, handle } = ingress_i0006_epoch_seed(mode, &file);
    let (registry, middle, final_context, next_program, next_complement) = ingress_i0006_epoch_next();
    let (first, migration_target, count) = (RevisionId::new(866_101), RevisionId::new(866_102), 1);
    let target_fields = [sid(866_116), sid(866_117), sid(866_118)];
    let next_fields = [sid(866_130), sid(866_131), sid(866_132)];
    let verify = |bundle: &RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>, ctx: &SemanticContext, fields: [SemanticId; 3], inverted: bool| ingress_i0006_epoch_verify(bundle, ctx, fields, inverted, handle, &registry);
    verify(native.snapshot().unwrap().root(), &middle, target_fields, false);
    let inverse_tx = ClientTransactionId::new(866_124);
    let mut calls = 0;
    let result = native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(866_135), &middle, &next_program, &next_complement, 6, staged, |step, candidate| {
        calls += 1;
        verify(&candidate.target, &final_context, next_fields, step > 0);
        if step != 0 { return; }
        assert_eq!(native.test_lease_building_i0005(), Some(!staged));
        let before = native.test_lease_remaining1098().unwrap();
        if !baseline {
            assert!(native.commit_source_mixed_epoch_inverse865(inverse_tx, original_id + 1, first, migration_target, count).is_err());
            assert_eq!(native.test_lease_remaining1098(), Some(before));
            assert_eq!(native.snapshot().unwrap().revision_id(), migration_target);
        }
        assert!(matches!(native.commit_source_mixed_epoch_inverse865(inverse_tx, original_id, first, migration_target, count).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
        verify(native.snapshot().unwrap().root(), &middle, target_fields, true);
        if baseline { assert!(native.test_lease_remaining1098().is_none()); return; }
        let after = native.test_lease_remaining1098().expect("epoch inverse must retain lease");
        assert_eq!(after.0, before.0 - 1);
        assert!(matches!(native.commit_source_mixed_epoch_inverse865(inverse_tx, original_id, first, migration_target, count).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
        assert!(native.commit_source_mixed_epoch_inverse865(inverse_tx, original_id, first, migration_target, count + 1).is_err());
        assert_eq!(native.test_lease_remaining1098(), Some(after));
    });
    if baseline { assert!(result.is_err()); assert_eq!(calls, 1); verify(native.snapshot().unwrap().root(), &middle, target_fields, true); }
    else { result.unwrap(); assert_eq!(calls, 2); verify(native.snapshot().unwrap().root(), &final_context, next_fields, true); }
    drop(native);
    let cold = cont1115_bootstrap_open(&file, mode);
    if baseline { verify(cold.snapshot().unwrap().root(), &middle, target_fields, true); }
    else {
        verify(cold.snapshot().unwrap().root(), &final_context, next_fields, true);
        assert!(matches!(cold.commit_source_mixed_epoch_inverse865(inverse_tx, original_id, first, migration_target, count).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
        match cold.checkpoint_rowless458() {
            Ok(_) => { cold.compact_obsolete_generations_rowless456().unwrap(); println!("I0006 epoch checkpoint+compaction PASS mode={mode} staged={staged}"); }
            Err(DurableRuntimeCheckpointError::Durability(DurabilityError::Protocol { reason: "historical checkpoint requires exact occurrence Γ beyond migration-only history", .. })) => println!("I0006 epoch checkpoint BLOCKED H mode={mode} staged={staged}"),
            Err(DurableRuntimeCheckpointError::Durability(DurabilityError::Protocol { reason: "retained schema epoch lacks a contiguous certified archival source", .. })) => println!("I0006 epoch checkpoint BLOCKED H archive mode={mode} staged={staged}"),
            Err(other) => panic!("unexpected epoch checkpoint {other:?}"),
        }
    }
    drop(cold);
    let cold = cont1115_bootstrap_open(&file, mode);
    if baseline { verify(cold.snapshot().unwrap().root(), &middle, target_fields, true); } else { verify(cold.snapshot().unwrap().root(), &final_context, next_fields, true); }
    drop(cold);
    if mode == 0 { std::fs::remove_dir_all(file).unwrap(); } else { std::fs::remove_file(file).unwrap(); }
    println!("I0006 epoch mode={mode} staged={staged} baseline={baseline} PASS");
}

#[test]
fn ingress_i0006_epoch_inverse_rolling_lease() { for mode in 0..3 { for staged in [false, true] { ingress_i0006_epoch_case(mode, staged, false); } } }

#[test]
#[ignore = "run on I0005 production"]
fn ingress_i0006_epoch_baseline_negative() { ingress_i0006_epoch_case(0, false, true); }

#[test]
#[cfg(target_os = "linux")]
fn ingress_i0006_epoch_crash_worker() {
    let Some(file) = std::env::var_os("CFMD_INGRESS_I0006_FILE") else { return; };
    let mode = std::env::var("CFMD_INGRESS_I0006_MODE").unwrap().parse().unwrap();
    let staged = std::env::var("CFMD_INGRESS_I0006_STAGED").unwrap() == "1";
    let original_id = std::env::var("CFMD_INGRESS_I0006_EFFECT").unwrap().parse().unwrap();
    let native = cont1115_bootstrap_open(std::path::Path::new(&file), mode);
    let (_, middle, _, next_program, next_complement) = ingress_i0006_epoch_next();
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(866_135), &middle, &next_program, &next_complement, 6, staged, |step, _| {
        assert_eq!(step, 0);
        assert_eq!(native.test_lease_building_i0005(), Some(!staged));
        native.commit_retained_inverse1041(ClientTransactionId::new(866_124), original_id).unwrap();
    }).unwrap();
    panic!("missed epoch inverse crash boundary");
}

#[test]
#[cfg(target_os = "linux")]
fn ingress_i0006_epoch_inverse_crash_matrix() {
    for mode in 0..3 { for staged in [false, true] { for point in ["before_prepare", "after_prepare", "after_commit"] {
        let dir = durable_test_dir(&format!("ingress-i0006-crash-{mode}-{staged}-{point}"));
        let file = if mode == 0 { dir.clone() } else { dir.with_extension("cfmd") };
        let marker = dir.with_extension("marker");
        let IngressEpochSeedI0006 { native, original_id, handle } = ingress_i0006_epoch_seed(mode, &file);
        drop(native);
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .arg("--exact").arg("tests::ingress_i0006_epoch_crash_worker").arg("--nocapture")
            .env("CFMD_INGRESS_I0006_FILE", &file).env("CFMD_INGRESS_I0006_MODE", mode.to_string())
            .env("CFMD_INGRESS_I0006_STAGED", if staged { "1" } else { "0" })
            .env("CFMD_INGRESS_I0006_EFFECT", original_id.to_string())
            .env("CFMD_CONT1118_MIXED_FAULT", point).env("CFMD_CONT1118_MIXED_MARKER", &marker)
            .env_remove("CFMD_ALLOC_PHASES").spawn().unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while !marker.is_file() {
            if let Some(status) = child.try_wait().unwrap() { panic!("child exited before {mode}/{staged}/{point}: {status}"); }
            if std::time::Instant::now() >= deadline { child.kill().unwrap(); child.wait().unwrap(); panic!("killpoint timeout {point}"); }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        child.kill().unwrap(); child.wait().unwrap(); std::fs::remove_file(marker).unwrap();
        let cold = cont1115_bootstrap_open(&file, mode);
        let (registry, middle, _, _, _) = ingress_i0006_epoch_next();
        let fields = [sid(866_116), sid(866_117), sid(866_118)];
        let committed = point == "after_commit";
        assert_eq!(cold.snapshot().unwrap().revision_id(), RevisionId::new(866_102 + u64::from(committed)));
        ingress_i0006_epoch_verify(cold.snapshot().unwrap().root(), &middle, fields, committed, handle, &registry);
        let tx = ClientTransactionId::new(866_124);
        assert!(cold.commit_retained_inverse1041(tx, original_id + 1).is_err());
        assert_eq!(cold.snapshot().unwrap().revision_id(), RevisionId::new(866_102 + u64::from(committed)));
        let retry = cold.commit_retained_inverse1041(tx, original_id).unwrap();
        assert_eq!(matches!(retry, DurableRuntimeCommitOutcome::AlreadyCommitted { .. }), committed);
        assert_eq!(cold.snapshot().unwrap().revision_id(), RevisionId::new(866_103));
        ingress_i0006_epoch_verify(cold.snapshot().unwrap().root(), &middle, fields, true, handle, &registry);
        assert!(matches!(cold.commit_retained_inverse1041(tx, original_id).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
        drop(cold);
        let cold = cont1115_bootstrap_open(&file, mode);
        ingress_i0006_epoch_verify(cold.snapshot().unwrap().root(), &middle, fields, true, handle, &registry);
        assert!(matches!(cold.commit_retained_inverse1041(tx, original_id).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
        drop(cold);
        if mode == 0 { std::fs::remove_dir_all(file).unwrap(); } else { std::fs::remove_file(file).unwrap(); }
        println!("I0006 retained inverse crash mode={mode} staged={staged} point={point} recovery+retry PASS");
    }}}
}

fn ingress_i0006_specialized_case(mode: u64, staged: bool, form: usize, baseline: bool) {
    let base = 2_106_000u64;
    let relation = sid(base + 10);
    let equivalence = sid(base + 11);
    let owner_type = sid(base + 12);
    let fields = [sid(base + 13), sid(base + 14), sid(base + 15)];
    let next_fields = [sid(base + 16), sid(base + 17), sid(base + 18)];
    let mut registry = SemanticRegistry::default();
    let (source, target, program) = p465_security_contexts(base, base + 1, relation, equivalence, owner_type, fields, next_fields, &mut registry);
    let entity = EntityId::new(u128::from(base + 19));
    let mut state = p465_security_state(owner_type, fields, relation, entity, [100, 0, 7]);
    let row = |text: &str| vec![Value::Text(text.into())];
    let old_row = row("equal"); let other_row = row("other");
    let original = vec![old_row.clone(), old_row.clone()];
    state.model.relations.insert(relation, original.clone());
    let revision = kernel_revision::Revision::build(RevisionId::new(base), &source, &registry, state).unwrap();
    let mut physical = PhysicalStore::default();
    physical.install(relation, LayoutBinding::RECOVERY_ROW_STORE, NativeRelation::row_store(original.clone())).unwrap();
    let bundle = RuntimeRevisionBundle::build(revision, physical, BTreeMap::from([(relation, LayoutBinding::RECOVERY_ROW_STORE)]), &[RuntimeMaterializationSpec { id: test_materialization_id(), query: RelExpr::Scan(relation) }], &registry).unwrap();
    let dir = durable_test_dir(&format!("ingress-i0006-special-{mode}-{staged}-{form}"));
    let file = if mode == 0 { dir.clone() } else { dir.with_extension("cfmd") };
    let storage = RuntimeStorageOptions::new(if mode == 0 { RuntimeDurabilityBackend::Directory } else { RuntimeDurabilityBackend::SingleFile }).with_encryption(cont1115_bootstrap_encryption(mode));
    let full = DurableRuntime::create_with_storage_options(bundle, &file, &registry, &storage).unwrap();
    full.checkpoint().unwrap(); let native = full.into_rowless_authority().unwrap();
    let snapshot = native.snapshot().unwrap();
    let handles = snapshot.physical_direct_root().relation(relation).unwrap().occurrence().occurrence_handles_in_logical_order();
    let edit = SourceIssuedFiniteRelationEdit657 { relation,
        removed: if form != 0 { vec![(handles[0], old_row.clone())] } else { vec![] },
        created: if form != 1 { vec![if form == 0 { old_row.clone() } else { other_row.clone() }] } else { vec![] }, updated: vec![] };
    let effect = native.issue_source_issued_finite_effect657(RevisionId::new(base), RevisionId::new(base + 1), &[edit]).unwrap();
    native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base + 21)), &effect).unwrap();
    let head = native.snapshot().unwrap();
    let ticket = native.source_head_inverse_requirements640(&head).unwrap().unwrap();
    let before_handles = head.physical_direct_root().relation(relation).unwrap().occurrence().occurrence_handles_in_logical_order();
    let tx = ClientTransactionId::new(u128::from(base + 22));
    let apply = |native: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>, form: usize| match form {
        0 => native.commit_source_head_create_inverse642(tx, ticket.effect_id, ticket.target_revision, ticket.requirements.len()),
        1 => native.commit_source_head_delete_inverse643(tx, ticket.effect_id, ticket.target_revision, ticket.requirements.len()),
        2 => native.commit_source_head_mixed_inverse965(tx, ticket.effect_id, ticket.target_revision, ticket.requirements.len()),
        _ => unreachable!(),
    };
    let complement = DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule { source_schema: source.schema.revision, target_schema: target.schema.revision, lens_spec: kernel_lens::LensSpecId(sid(base + 23)), semantic_pins: kernel_lens::SemanticManifestId(sid(base + 24)), encoding_version: 1, complement: Value::Unit }, kernel_lens::ComplementRetention::Forever);
    let verify = |bundle: &RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>, context: &SemanticContext| {
        let physical = bundle.physical_direct_root();
        let root = physical.relation(relation).unwrap();
        let actual = root.ordered().unwrap().into_iter().map(|(_, v)| v).collect::<Vec<_>>();
        assert_eq!(actual, original);
        assert_eq!(bundle.materialization(test_materialization_id()).unwrap().output_value(context, &registry).unwrap().rows(), &original);
        assert!(bundle.violation_state().is_zero());
        cont1089_verify_semantic_oracle(bundle, &registry);
        root.occurrence().occurrence_handles_in_logical_order()
    };
    let mut restored = None;
    let migration = native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base + 25)), &source, &program, &complement, 6, staged, |step, candidate| {
        if step != 0 { verify(&candidate.target, &target); return; }
        assert_eq!(native.test_lease_building_i0005(), Some(!staged));
        let before = native.test_lease_remaining1098().unwrap();
        if !baseline {
            assert!(apply(&native, (form + 1) % 3).is_err());
            assert_eq!(native.test_lease_remaining1098(), Some(before));
        }
        assert!(matches!(apply(&native, form).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
        let current = verify(native.snapshot().unwrap().root(), &source);
        if form == 0 { assert_eq!(current, handles); } else {
            assert_eq!(current[0], handles[1]); assert!(current[1].slot > handles[0].slot); assert!(!before_handles.contains(&current[1]));
        }
        restored = Some(current);
        if baseline { assert!(native.test_lease_remaining1098().is_none()); return; }
        let after = native.test_lease_remaining1098().unwrap(); assert_eq!(after.0, before.0 - 1);
        assert!(matches!(apply(&native, form).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
        assert!(apply(&native, (form + 1) % 3).is_err());
        assert_eq!(native.test_lease_remaining1098(), Some(after));
    });
    if baseline { assert!(migration.is_err()); } else { migration.unwrap(); }
    let final_context = if baseline { &source } else { &target };
    verify(native.snapshot().unwrap().root(), final_context); assert!(restored.is_some());
    drop(native);
    let cold = cont1115_bootstrap_open(&file, mode); verify(cold.snapshot().unwrap().root(), final_context);
    assert!(matches!(apply(&cold, form).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
    if !baseline { match cold.checkpoint_rowless458() {
        Ok(_) => { cold.compact_obsolete_generations_rowless456().unwrap(); println!("I0006 specialized checkpoint+compaction PASS mode={mode} staged={staged} form={form}"); }
        Err(DurableRuntimeCheckpointError::Durability(DurabilityError::Protocol { reason: "historical checkpoint requires exact occurrence Γ beyond migration-only history", .. })) => println!("I0006 specialized checkpoint BLOCKED H mode={mode} staged={staged} form={form}"),
        Err(DurableRuntimeCheckpointError::Durability(DurabilityError::Protocol { reason: "retained schema epoch lacks a contiguous certified archival source", .. })) => println!("I0006 specialized checkpoint BLOCKED H archive mode={mode} staged={staged} form={form}"),
        Err(other) => panic!("unexpected specialized checkpoint {other:?}"),
    }
    }
    drop(cold); let cold = cont1115_bootstrap_open(&file, mode); verify(cold.snapshot().unwrap().root(), final_context); drop(cold);
    if mode == 0 { std::fs::remove_dir_all(file).unwrap(); } else { std::fs::remove_file(file).unwrap(); }
    println!("I0006 specialized mode={mode} staged={staged} form={form} baseline={baseline} PASS");
}

#[test]
fn ingress_i0006_specialized_head_rolling_lease() { for mode in 0..3 { for staged in [false, true] { for form in 0..3 { ingress_i0006_specialized_case(mode, staged, form, false); } } } }

#[test]
fn ingress_i0006_epoch_duplicate_writers() {
    for mode in 0..3 { for staged in [false, true] { for writers in [1, 4, 16] {
        let dir = durable_test_dir(&format!("ingress-i0006-writers-{mode}-{staged}-{writers}"));
        let file = if mode == 0 { dir.clone() } else { dir.with_extension("cfmd") };
        let IngressEpochSeedI0006 { native, original_id, handle } = ingress_i0006_epoch_seed(mode, &file);
        let (registry, middle, final_context, next_program, next_complement) = ingress_i0006_epoch_next();
        let inverse_tx = ClientTransactionId::new(866_124);
        let fields = [sid(866_116), sid(866_117), sid(866_118)];
        let next_fields = [sid(866_130), sid(866_131), sid(866_132)];
        let mut stale = 0;
        native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(866_135), &middle, &next_program, &next_complement, 6, staged, |step, _| {
            if step != 0 { return; }
            assert_eq!(native.test_lease_building_i0005(), Some(!staged));
            let before = native.test_lease_remaining1098().unwrap();
            let start = std::sync::Barrier::new(writers);
            let outcomes = std::thread::scope(|scope| {
                let mut workers = Vec::with_capacity(writers);
                for _ in 0..writers {
                    let native = &native; let start = &start;
                    workers.push(scope.spawn(move || {
                        start.wait();
                        native.commit_source_mixed_epoch_inverse865(inverse_tx, original_id, RevisionId::new(866_101), RevisionId::new(866_102), 1)
                    }));
                }
                workers.into_iter().map(|worker| worker.join().unwrap()).collect::<Vec<_>>()
            });
            let mut committed = 0;
            for outcome in outcomes {
                match outcome {
                    Ok(DurableRuntimeCommitOutcome::Committed(_)) => committed += 1,
                    Ok(DurableRuntimeCommitOutcome::AlreadyCommitted { .. }) => {},
                    Err(DurableRuntimeCommitError::Runtime(PhysicalExecutionError::StalePreparedTransition)) => {
                        stale += 1;
                        assert!(matches!(native.commit_source_mixed_epoch_inverse865(inverse_tx, original_id, RevisionId::new(866_101), RevisionId::new(866_102), 1).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
                    },
                    other => panic!("unexpected concurrent inverse result {other:?}"),
                }
            }
            assert_eq!(committed, 1);
            assert_eq!(native.snapshot().unwrap().revision_id(), RevisionId::new(866_103));
            assert_eq!(native.test_lease_remaining1098().unwrap().0, before.0 - 1);
            let after = native.test_lease_remaining1098();
            assert!(native.commit_source_mixed_epoch_inverse865(inverse_tx, original_id, RevisionId::new(866_101), RevisionId::new(866_102), 2).is_err());
            assert_eq!(native.test_lease_remaining1098(), after);
            ingress_i0006_epoch_verify(native.snapshot().unwrap().root(), &middle, fields, true, handle, &registry);
        }).unwrap();
        ingress_i0006_epoch_verify(native.snapshot().unwrap().root(), &final_context, next_fields, true, handle, &registry);
        drop(native);
        let cold = cont1115_bootstrap_open(&file, mode);
        ingress_i0006_epoch_verify(cold.snapshot().unwrap().root(), &final_context, next_fields, true, handle, &registry);
        assert!(matches!(cold.commit_source_mixed_epoch_inverse865(inverse_tx, original_id, RevisionId::new(866_101), RevisionId::new(866_102), 1).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
        drop(cold);
        if mode == 0 { std::fs::remove_dir_all(file).unwrap(); } else { std::fs::remove_file(file).unwrap(); }
        println!("I0006 concurrent mode={mode} staged={staged} writers={writers} stale={stale} PASS");
    }}}
}

#[test]
#[ignore = "run on I0005 production"]
fn ingress_i0006_specialized_baseline_negative() { for form in 0..3 { ingress_i0006_specialized_case(0, false, form, true); } }

fn cont1224_epoch_group_submit(native: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>, semantic: kernel_types::SemanticRevision, original_id: u128, wrong_second: bool) -> Result<Vec<DurableRuntimeCommitOutcome>, DurableRuntimeCommitError> {
    let patch = DurableModelDelta::from_parts(kernel_durability::DurableModelDeltaFields { fields: vec![kernel_durability::DurableFieldPatch {
        field: sid(866_117), owner: EntityId::new(866_119),
        value: Some(if wrong_second { Value::Text("not-an-i64".into()) } else { Value::I64(5) }),
    }], ..Default::default() });
    native.commit_revision_group1214(RevisionId::new(866_102), semantic, &[
        RevisionGroupMember1214 { transaction_id: ClientTransactionId::new(866_140), target_revision: RevisionId::new(866_103),
            mutations: &[], model_delta: None, cascade: false, historical_inverse1217: Some((original_id, RevisionId::new(866_101))), guard1219: None, relational1219: &[], observation_formation1227: None},
        RevisionGroupMember1214 { transaction_id: ClientTransactionId::new(866_141), target_revision: RevisionId::new(866_104),
            mutations: &[], model_delta: Some(&patch), cascade: false, historical_inverse1217: None, guard1219: None, relational1219: &[], observation_formation1227: None},
    ], RevisionGroupAdmission1215::Reject)
}

fn cont1224_epoch_checkpoint_result(db: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>, require_checkpoint: bool, mode: u64, next_rename: bool) -> bool {
    let checkpoint = db.checkpoint_rowless458();
    match checkpoint {
        Ok(_) => { db.compact_obsolete_generations_rowless456().unwrap(); true }
        Err(DurableRuntimeCheckpointError::Durability(DurabilityError::Protocol { reason: "historical checkpoint requires exact occurrence Γ beyond migration-only history", .. })) if !require_checkpoint && next_rename => false,
        Err(DurableRuntimeCheckpointError::Durability(DurabilityError::Protocol { reason: "retained schema epoch lacks a contiguous certified archival source", .. })) if !require_checkpoint && mode != 0 => false,
        Err(other) => panic!("unexpected epoch group checkpoint {other:?}"),
    }
}

fn cont1224_epoch_group_case(mode: u64, lease: Option<bool>, next_rename: bool, require_checkpoint: bool) {
    let dir = durable_test_dir(&format!("cont1224-epoch-group-{mode}-{lease:?}"));
    let path = if mode == 0 { dir } else { dir.with_extension("cfmd") };
    let IngressEpochSeedI0006 { native, original_id, handle } = ingress_i0006_epoch_seed(mode, &path);
    let (mut registry, middle, mut final_context, mut next_program, next_complement) = ingress_i0006_epoch_next();
    if !next_rename {
        let fields = [sid(866_116), sid(866_117), sid(866_118)];
        let (source, target, _) = p465_security_contexts(866_101, 866_102, sid(866_110), sid(866_111), sid(866_112), fields, fields, &mut registry);
        assert_eq!(source, middle);
        final_context = target;
        next_program = kernel_transport::SchemaMigrationProgram::new(final_context.clone(), vec![], vec![]);
    }
    let original = native.snapshot().unwrap();
    let check = |bundle: &RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>, context: &SemanticContext, migrated: bool, applied: bool| {
        let fields = if migrated && next_rename { [sid(866_130), sid(866_131), sid(866_132)] } else { [sid(866_116), sid(866_117), sid(866_118)] };
        let view = bundle.rowless_revision().non_relation_view();
        for (field, value) in fields.into_iter().zip(if applied { [100, 5, 7] } else { [200, 0, 7] }) {
            assert_eq!(view.fields.get(&(field, EntityId::new(866_119))), Some(&Value::I64(value)));
        }
        let row = vec![Value::Text(if applied { "security-anchor" } else { "security-target" }.into())];
        assert_eq!(bundle.physical_direct_root().relation(sid(866_110)).unwrap().row(handle), Some(row.clone()));
        assert_eq!(bundle.materialization(test_materialization_id()).unwrap().output_value(context, &registry).unwrap().rows(), &[row]);
        assert!(bundle.violation_state().is_zero());
        cont1089_verify_semantic_oracle(bundle, &registry);
    };
    let submit = |db: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>, id, wrong| cont1224_epoch_group_submit(db, middle.revision(), id, wrong);
    let issue = || {
        let before = native.test_lease_remaining1098();
        assert!(submit(&native, original_id + 1, false).is_err());
        assert!(submit(&native, original_id, true).is_err());
        assert_eq!(native.snapshot().unwrap().revision_id(), RevisionId::new(866_102));
        assert_eq!(native.test_lease_remaining1098(), before);
        check(native.snapshot().unwrap().root(), &middle, false, false);
        let outcomes = submit(&native, original_id, false).unwrap();
        assert_eq!(outcomes.len(), 2);
        assert!(outcomes.iter().all(|outcome| matches!(outcome, DurableRuntimeCommitOutcome::Committed(_))));
        check(native.snapshot().unwrap().root(), &middle, false, true);
        assert!(submit(&native, original_id, false).unwrap().iter().all(|outcome| matches!(outcome, DurableRuntimeCommitOutcome::AlreadyCommitted { .. })));
        assert!(submit(&native, original_id + 1, false).is_err());
        assert!(submit(&native, original_id, true).is_err());
        if let Some(before) = before {
            let after = native.test_lease_remaining1098().expect("group must retain lease");
            assert_eq!(before.0 - after.0, 2);
            println!("CONT1224_EPOCH_GROUP_CREDIT mode={mode} lease={lease:?} before={before:?} after={after:?}");
        }
    };
    if let Some(staged) = lease {
        let mut calls = 0;
        native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(866_142), &middle, &next_program, &next_complement, 6, staged, |step, candidate| {
            calls += 1;
            check(&candidate.target, &final_context, true, step > 0);
            if step == 0 { issue(); }
        }).unwrap();
        assert_eq!(calls, 2);
    } else { issue(); }
    check(original.root(), &middle, false, false);
    drop(original);
    let verify = |db: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>| {
        let head = db.snapshot().unwrap();
        assert_eq!(head.revision_id(), RevisionId::new(if lease.is_some() {866_105} else {866_104}));
        check(head.root(), if lease.is_some() { &final_context } else { &middle }, lease.is_some(), true);
        assert!(submit(db, original_id, false).unwrap().iter().all(|outcome| matches!(outcome, DurableRuntimeCommitOutcome::AlreadyCommitted { .. })));
        assert!(submit(db, original_id + 1, false).is_err());
    };
    verify(&native); drop(native);
    let cold = cont1115_bootstrap_open(&path, mode); verify(&cold);
    let checkpoint_passed = cont1224_epoch_checkpoint_result(&cold, require_checkpoint, mode, lease.is_some() && next_rename);
    verify(&cold);
    drop(cold);
    let cold = cont1115_bootstrap_open(&path, mode); verify(&cold); drop(cold);
    cont1168_group_cleanup(&path, mode);
    println!("CONT1224_EPOCH_GROUP mode={mode} lease={lease:?} next_rename={next_rename} exact_handle=true private_rollback=true checkpoint={checkpoint_passed} PASS");
}

#[test]
fn cont1224_epoch_group_storage_matrix() { for mode in 0..3 { cont1224_epoch_group_case(mode, None, true, false); } }
#[test]
fn cont1224_epoch_group_storage_acceptance() { for mode in 0..3 { cont1224_epoch_group_case(mode, None, true, true); } }
#[test]
fn cont1224_epoch_group_lease_matrix() { for mode in 0..3 { for staged in [false, true] { cont1224_epoch_group_case(mode, Some(staged), false, false); } } }
#[test]
fn cont1224_epoch_group_lease_acceptance() { for mode in 0..3 { for staged in [false, true] { cont1224_epoch_group_case(mode, Some(staged), false, true); } } }
#[test]
fn cont1224_epoch_group_field_lease_blocker() { for mode in 0..3 { for staged in [false, true] { cont1224_epoch_group_case(mode, Some(staged), true, false); } } }
#[test]
fn cont1224_epoch_group_field_lease_acceptance() { for mode in 0..3 { for staged in [false, true] { cont1224_epoch_group_case(mode, Some(staged), true, true); } } }

#[test]
fn cont1224_epoch_group_suffix_matrix() { cont1224_epoch_group_suffix_case(false); }
#[test]
fn cont1224_epoch_group_suffix_acceptance() { cont1224_epoch_group_suffix_case(true); }
fn cont1224_epoch_group_suffix_case(require_checkpoint: bool) {
    for mode in 0..3 {
        let dir = durable_test_dir(&format!("cont1224-epoch-suffix-{mode}"));
        let path = if mode == 0 { dir } else { dir.with_extension("cfmd") };
        let IngressEpochSeedI0006 { native, original_id, handle } = ingress_i0006_epoch_seed(mode, &path);
        let (registry, middle, _, _, _) = ingress_i0006_epoch_next();
        let patch = |field, n| DurableModelDelta::from_parts(kernel_durability::DurableModelDeltaFields { fields: vec![kernel_durability::DurableFieldPatch { field: sid(field), owner: EntityId::new(866_119), value: Some(Value::I64(n)) }], ..Default::default() });
        let unrelated = patch(866_118, 8);
        native.commit_revision_group1214(RevisionId::new(866_102), middle.revision(), &[
            RevisionGroupMember1214 { transaction_id: ClientTransactionId::new(866_150), target_revision: RevisionId::new(866_103), mutations: &[], model_delta: Some(&unrelated), cascade: false, historical_inverse1217: None, guard1219: None, relational1219: &[], observation_formation1227: None},
        ], RevisionGroupAdmission1215::Reject).unwrap();
        let submit = |db: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>, id, conflict| {
            let private = if conflict { patch(866_116, 300) } else { patch(866_117, 5) };
            db.commit_revision_group1214(RevisionId::new(866_103), middle.revision(), &[
                RevisionGroupMember1214 { transaction_id: ClientTransactionId::new(866_151), target_revision: RevisionId::new(866_104), mutations: &[], model_delta: Some(&private), cascade: false, historical_inverse1217: None, guard1219: None, relational1219: &[], observation_formation1227: None},
                RevisionGroupMember1214 { transaction_id: ClientTransactionId::new(866_152), target_revision: RevisionId::new(866_105), mutations: &[], model_delta: None, cascade: false, historical_inverse1217: Some((id, RevisionId::new(866_101))), guard1219: None, relational1219: &[], observation_formation1227: None},
            ], RevisionGroupAdmission1215::Reject)
        };
        let check = |db: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>, applied| {
            let head = db.snapshot().unwrap();
            assert_eq!(head.revision_id(), RevisionId::new(if applied {866_105} else {866_103}));
            for (field, n) in [sid(866_116),sid(866_117),sid(866_118)].into_iter().zip(if applied {[100,5,8]} else {[200,0,8]}) {
                assert_eq!(head.rowless_revision().non_relation_view().fields.get(&(field,EntityId::new(866_119))), Some(&Value::I64(n)));
            }
            assert_eq!(head.physical_direct_root().relation(sid(866_110)).unwrap().row(handle), Some(vec![Value::Text(if applied {"security-anchor"} else {"security-target"}.into())]));
            cont1089_verify_semantic_oracle(head.root(), &registry);
        };
        assert!(submit(&native, original_id, true).is_err());
        assert!(submit(&native, original_id+1, false).is_err());
        check(&native, false);
        assert!(submit(&native, original_id, false).unwrap().iter().all(|o| matches!(o, DurableRuntimeCommitOutcome::Committed(_))));
        check(&native, true); drop(native);
        let cold = cont1115_bootstrap_open(&path, mode); check(&cold, true);
        let checkpoint_passed = cont1224_epoch_checkpoint_result(&cold, require_checkpoint, mode, false);
        check(&cold, true); drop(cold);
        let cold = cont1115_bootstrap_open(&path, mode); check(&cold, true);
        assert!(submit(&cold, original_id, false).unwrap().iter().all(|o| matches!(o, DurableRuntimeCommitOutcome::AlreadyCommitted { .. })));
        assert!(submit(&cold, original_id+1, false).is_err());
        drop(cold); cont1168_group_cleanup(&path, mode);
        println!("CONT1224_EPOCH_SUFFIX mode={mode} committed_suffix=true private_prefix=true conflict_rollback=true checkpoint={checkpoint_passed} PASS");
    }
}

#[cfg(target_os = "linux")]
#[test]
fn cont1224_epoch_group_crash_worker() {
    let Some(path) = std::env::var_os("CONT1224_GROUP_PATH") else { return; };
    let mode = std::env::var("CONT1224_GROUP_MODE").unwrap().parse().unwrap();
    let original_id = std::env::var("CONT1224_GROUP_ORIGIN").unwrap().parse().unwrap();
    let (_, middle, _, _, _) = ingress_i0006_epoch_next();
    let db = cont1115_bootstrap_open(std::path::Path::new(&path), mode);
    let result = cont1224_epoch_group_submit(&db, middle.revision(), original_id, false);
    if std::env::var("CFMD_CONT1168_GROUP_FAULT").unwrap() == "uncertain" {
        assert!(matches!(result, Err(DurableRuntimeCommitError::CommitDurabilityUncertain(_))), "{result:?}");
        assert!(db.snapshot().is_err());
        return;
    }
    panic!("missed epoch historical crash boundary: {result:?}");
}

#[cfg(target_os = "linux")]
#[test]
fn cont1224_epoch_group_crash_matrix() {
    for mode in 0..3 {
        for point in ["before_write", "torn_body", "torn_root", "after_sync", "uncertain"] {
            let dir = durable_test_dir(&format!("cont1224-epoch-crash-{mode}-{point}"));
            let path = if mode == 0 { dir } else { dir.with_extension("cfmd") };
            let IngressEpochSeedI0006 { native, original_id, handle } = ingress_i0006_epoch_seed(mode, &path);
            let (registry, middle, _, _, _) = ingress_i0006_epoch_next();
            drop(native);
            let marker = path.with_extension("group1224-marker");
            let mut child = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "tests::cont1224_epoch_group_crash_worker", "--nocapture"])
                .env("CONT1224_GROUP_PATH", &path).env("CONT1224_GROUP_MODE", mode.to_string())
                .env("CONT1224_GROUP_ORIGIN", original_id.to_string()).env("CFMD_CONT1168_GROUP_FAULT", point)
                .env("CFMD_CONT1168_GROUP_MARKER", &marker).spawn().unwrap();
            if point == "uncertain" { assert!(child.wait().unwrap().success()); } else {
                let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
                while !marker.is_file() {
                    if let Some(status) = child.try_wait().unwrap() { panic!("epoch group child exited {mode}/{point}: {status}"); }
                    if std::time::Instant::now() >= until { child.kill().unwrap(); child.wait().unwrap(); panic!("epoch group marker timeout"); }
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                child.kill().unwrap();
                use std::os::unix::process::ExitStatusExt;
                assert_eq!(child.wait().unwrap().signal(), Some(9));
                std::fs::remove_file(marker).unwrap();
            }
            let cold = cont1115_bootstrap_open(&path, mode);
            let committed = matches!(point, "after_sync" | "uncertain");
            let verify = |db: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>, applied| {
                let head = db.snapshot().unwrap();
                assert_eq!(head.revision_id(), RevisionId::new(if applied {866_104} else {866_102}));
                for (field, n) in [sid(866_116),sid(866_117),sid(866_118)].into_iter().zip(if applied {[100,5,7]} else {[200,0,7]}) {
                    assert_eq!(head.rowless_revision().non_relation_view().fields.get(&(field,EntityId::new(866_119))), Some(&Value::I64(n)));
                }
                assert_eq!(head.physical_direct_root().relation(sid(866_110)).unwrap().row(handle), Some(vec![Value::Text(if applied {"security-anchor"} else {"security-target"}.into())]));
                cont1089_verify_semantic_oracle(head.root(), &registry);
            };
            verify(&cold, committed);
            let outcomes = cont1224_epoch_group_submit(&cold, middle.revision(), original_id, false).unwrap();
            assert_eq!(outcomes.len(), 2);
            assert!(outcomes.iter().all(|o| if committed {matches!(o, DurableRuntimeCommitOutcome::AlreadyCommitted {..})} else {matches!(o, DurableRuntimeCommitOutcome::Committed(_))}));
            verify(&cold, true);
            assert!(cont1224_epoch_group_submit(&cold, middle.revision(), original_id + 1, false).is_err());
            let checkpoint_passed = cont1224_epoch_checkpoint_result(&cold, false, mode, false);
            verify(&cold, true); drop(cold);
            let cold = cont1115_bootstrap_open(&path, mode); verify(&cold, true);
            assert!(cont1224_epoch_group_submit(&cold, middle.revision(), original_id, false).unwrap().iter().all(|o| matches!(o, DurableRuntimeCommitOutcome::AlreadyCommitted {..})));
            drop(cold); cont1168_group_cleanup(&path, mode);
            println!("CONT1224_EPOCH_GROUP_CRASH mode={mode} point={point} committed={committed} checkpoint={checkpoint_passed} PASS");
        }
    }
}

#[test]
fn cont1225_field_permutation_exact_domain() {
    let (registry, middle, final_context, program, _) = ingress_i0006_epoch_next();
    assert!(program.verify(&middle, &registry).unwrap().certifies_bijective_field_rename1225());
    let mut rewrites = program.field_rewrites().to_vec();
    let source = rewrites[0].source_fields[0];
    rewrites[1].source_fields = vec![source];
    rewrites[1].transform = kernel_query::ExactQuery::new(kernel_query::Expr::ProductField {
        input: Box::new(kernel_query::Expr::Input), field: source,
    });
    let duplicate = kernel_transport::SchemaMigrationProgram::new(final_context.clone(), rewrites, vec![]);
    assert!(!duplicate.verify(&middle, &registry).unwrap().certifies_bijective_field_rename1225());
    let mut rewrites = program.field_rewrites().to_vec();
    let source = rewrites[0].source_fields[0];
    rewrites[0].transform = kernel_query::ExactQuery::new(kernel_query::Expr::AddI64(
        Box::new(kernel_query::Expr::ProductField { input: Box::new(kernel_query::Expr::Input), field: source }),
        Box::new(kernel_query::Expr::Const(Value::I64(1))),
    ));
    let changed = kernel_transport::SchemaMigrationProgram::new(final_context, rewrites, vec![]);
    assert!(!changed.verify(&middle, &registry).unwrap().certifies_bijective_field_rename1225());
}
