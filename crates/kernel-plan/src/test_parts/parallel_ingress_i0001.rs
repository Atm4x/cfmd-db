fn ingress_i0001_field_case(mode: u64, staged: bool, baseline_negative: bool, inverse_mode: bool, forced: Option<&std::path::Path>) {
    let base = 2_101_000 + mode * 100 + u64::from(staged) * 10;
    let (mut context, registry, left, right, eq) = two_relation_context();
    let (kind, field) = (sid(base + 1), sid(base + 2));
    let entity = EntityId::new(u128::from(base + 3));
    context.schema.define_field(FieldDef { id: field, owner: kind, value: TypeExpr::Scalar(ScalarType::I64) }).unwrap();
    context.schema.add_field_rule(field, kernel_schema::FieldRule::I64Range { min: Some(0), max: Some(100) }).unwrap();
    let row = |n| vec![Value::I64(n)];
    let mut target = context.clone();
    target.schema = Schema::new(SchemaRevisionId::new(base + 1));
    target.schema.define_field(context.schema.field(field).unwrap().clone()).unwrap();
    target.schema.add_field_rule(field, kernel_schema::FieldRule::I64Range { min: Some(0), max: Some(100) }).unwrap();
    for (index, relation) in [left, right].into_iter().enumerate() {
        target.schema.define_relation_with_column_ids(context.schema.relation(relation).unwrap().clone(), vec![sid(base + 7 + index as u64)]).unwrap();
    }
    let filter = RelExpr::FilterEqConst { input: Box::new(RelExpr::Scan(left)), column: 0, value: Value::I64(7), equivalence: eq };
    let union = RelExpr::Union { left: Box::new(RelExpr::Scan(right)), right: Box::new(RelExpr::Scan(right)) };
    let program = kernel_transport::SchemaMigrationProgram::new(target.clone(), vec![], vec![
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite { target_relation: left, transform: filter }),
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite { target_relation: right, transform: union }),
    ]);
    assert!(program.verify(&context, &registry).unwrap().preserves_field_coordinates1119());
    let complement = DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule {
        source_schema: context.schema.revision, target_schema: target.schema.revision,
        lens_spec: kernel_lens::LensSpecId(sid(base + 4)), semantic_pins: kernel_lens::SemanticManifestId(sid(base + 5)),
        encoding_version: 1, complement: Value::Unit,
    }, kernel_lens::ComplementRetention::Forever);
    let join = |a, b| RelExpr::JoinEq { left: Box::new(a), right: Box::new(b), left_column: 0, right_column: 0, equivalence: eq };
    let query = RelExpr::Group { input: Box::new(join(join(RelExpr::Scan(left), RelExpr::Scan(right)), RelExpr::Scan(right))),
        group_columns: vec![], group_equivalences: vec![], aggregate: AggregateSpec::Count { result_equivalence: eq } };
    let materialization = kernel_types::MaterializationId::new(u128::from(base + 6));
    let specs = [RuntimeMaterializationSpec { id: materialization, query }];
    let mut state = kernel_model::DatabaseState::default();
    state.lifecycle.entities.insert(entity); state.lifecycle.roots.insert(entity);
    state.model.carriers.entry(kind).or_default().insert(entity);
    state.model.fields.insert((field, entity), Value::I64(1));
    let mut physical = PhysicalStore::default();
    let mut layouts = BTreeMap::new();
    for relation in [left, right] {
        let rows = vec![row(7), row(8)];
        state.model.relations.insert(relation, rows.clone());
        physical.install(relation, LayoutBinding::RECOVERY_ROW_STORE, NativeRelation::row_store(rows)).unwrap();
        layouts.insert(relation, LayoutBinding::RECOVERY_ROW_STORE);
    }
    let revision = kernel_revision::Revision::build(RevisionId::new(base), &context, &registry, state).unwrap();
    let bundle = RuntimeRevisionBundle::build(revision, physical, layouts, &specs, &registry).unwrap();
    let dir = durable_test_dir(&format!("ingress-i0001-{mode}-{staged}-{baseline_negative}"));
    let file = forced.map(std::path::Path::to_path_buf).unwrap_or_else(|| if mode == 0 { dir.clone() } else { dir.with_extension("cfmd") });
    let storage = RuntimeStorageOptions::new(if mode == 0 { RuntimeDurabilityBackend::Directory } else { RuntimeDurabilityBackend::SingleFile })
        .with_encryption(cont1115_bootstrap_encryption(mode));
    let full = DurableRuntime::create_with_storage_options(bundle, &file, &registry, &storage).unwrap();
    full.checkpoint().unwrap();
    let native = full.into_rowless_authority().unwrap();
    let initial = native.snapshot().unwrap();
    let verify = |bundle: &RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>, step: usize, migrated: bool| {
        let field_value = if step == 0 { 1 } else if step == 1 { 2 } else { 3 };
        assert_eq!(bundle.rowless_revision().non_relation_view().fields.get(&(field, entity)), Some(&Value::I64(field_value)));
        let mut expected_left = if migrated { vec![row(7)] } else { vec![row(7), row(8)] };
        if step >= 2 { expected_left.push(row(7)); }
        let expected_right = if migrated { vec![row(7), row(8), row(7), row(8)] } else { vec![row(7), row(8)] };
        for (relation, rows) in [(left, &expected_left), (right, &expected_right)] {
            let actual = bundle.physical_direct_root().relation(relation).unwrap().ordered().unwrap().into_iter().map(|(_, r)| r).collect::<Vec<_>>();
            assert_eq!(&actual, rows);
        }
        let expected = expected_left.iter().map(|l| expected_right.iter().filter(|r| *r == l).count().pow(2)).sum::<usize>() as i64;
        let semantic = if migrated { &target } else { &context };
        assert_eq!(bundle.materialization(materialization).unwrap().output_value(semantic, &registry).unwrap().rows(), &[row(expected)]);
        assert!(bundle.violation_state().is_zero());
        cont1089_verify_semantic_oracle(bundle, &registry);
    };
    let commit = |step: usize| {
        let head = native.snapshot().unwrap();
        let source_revision = head.revision_id();
        let before = native.test_lease_remaining1098().expect("positive active lease");
        let mut updated = head.rowless_revision().clone_non_relation_state();
        updated.non_relation_mut().fields.insert((field, entity), Value::I64((step + 1) as i64));
        let relation_only1152 = forced.is_some() && std::env::var_os("CFMD_CONT1152_RELATION_ONLY").is_some();
        let delta = if relation_only1152 { DurableModelDelta::default() } else { DurableModelDelta::between_nonrelation(head.rowless_revision().non_relation_view(), updated.view()) };
        let inverse = delta.complement_from_nonrelation(head.rowless_revision().non_relation_view());
        assert!(delta.certifies_canonical_pair1063(&inverse, head.rowless_revision().non_relation_view()));
        let relation_delta = RelationDelta { inserted: vec![row(7)], removed: vec![], result_type: RelExpr::Scan(left).typecheck(&context, &registry).unwrap() };
        let edits = [RevisionRelationMutation { relation: left, delta: &relation_delta, object_field_writes: &[], authorization: kernel_durability::DurableRelationAuthorization::default() }];
        let crash_mixed1152 = forced.is_some() && std::env::var_os("CFMD_CONT1152_MIXED").is_some();
        let mutations = if step == 1 && !crash_mixed1152 { &[][..] } else { &edits[..] };
        let req = crate::RowlessMixedRevisionTransitionRequest465 { source_revision, source_semantic_revision: context.revision(), target_revision: RevisionId::new(source_revision.raw() + 1),
            mutations, model_delta: &delta, client_guard_digest: None, guard_observation: None, relational_observations: &[], source_handle_transport: None };
        let tx = ClientTransactionId::new(u128::from(base + 20 + step as u64));
        let old_left = head.physical_direct_root().relation(left).unwrap().revision();
        if !baseline_negative && !relation_only1152 {
            let mut invalid = updated.clone(); invalid.non_relation_mut().fields.insert((field, entity), Value::I64(101));
            let bad = DurableModelDelta::between_nonrelation(head.rowless_revision().non_relation_view(), invalid.view());
            let bad_req = crate::RowlessMixedRevisionTransitionRequest465 { model_delta: &bad, ..req };
            assert!(native.commit_mixed_revision_source_issued465(tx, &bad_req).is_err());
            assert_eq!(native.test_lease_remaining1098(), Some(before));
        }
        assert!(matches!(native.commit_mixed_revision_source_issued465(tx, &req).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
        if baseline_negative {
            assert!(native.test_lease_remaining1098().is_none(), "baseline should revoke Building lease");
            return;
        }
        let after = native.test_lease_remaining1098().expect("mixed COMMIT must preserve active lease");
        assert_eq!(after.0, before.0 - 1); assert!(after.1 < before.1 && after.2 < before.2 && after.3 < before.3);
        assert!(matches!(native.commit_mixed_revision_source_issued465(tx, &req).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
        assert_eq!(native.test_lease_remaining1098(), Some(after));
        let new = native.snapshot().unwrap();
        if step == 1 { assert_eq!(new.physical_direct_root().relation(left).unwrap().revision(), old_left); }
        verify(new.root(), step, false);
    };
    let inverse = |mixed: bool| {
        let before = native.test_lease_remaining1098().unwrap();
        let tx = ClientTransactionId::new(u128::from(base + if mixed { 42 } else { 41 }));
        let apply = if mixed {
            let (id, rev, count) = native.source_head_mixed_inverse672().unwrap().unwrap();
            assert_eq!(native.test_lease_remaining1098(), Some(before));
            let result = native.commit_source_head_mixed_inverse672(tx, id, rev, count).unwrap();
            let charged = native.test_lease_remaining1098().unwrap();
            assert_eq!(charged.0, before.0 - 1);
            assert!(matches!(native.commit_source_head_mixed_inverse672(tx, id, rev, count).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
            assert_eq!(native.test_lease_remaining1098(), Some(charged));
            result
        } else {
            let (id, rev) = native.source_head_model_inverse671().unwrap().unwrap();
            assert_eq!(native.test_lease_remaining1098(), Some(before));
            let result = native.commit_source_head_model_inverse671(tx, id, rev).unwrap();
            let charged = native.test_lease_remaining1098().unwrap();
            assert_eq!(charged.0, before.0 - 1);
            assert!(matches!(native.commit_source_head_model_inverse671(tx, id, rev).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
            assert_eq!(native.test_lease_remaining1098(), Some(charged));
            result
        };
        assert!(matches!(apply, DurableRuntimeCommitOutcome::Committed(_)));
        verify(native.snapshot().unwrap().root(), 0, false);
    };
    let mut attempts = 0;
    let result = native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base + 30)), &context, &program, &complement, 7, staged, |attempt, candidate| {
        attempts += 1;
        if baseline_negative { if attempt == 0 { commit(1); } return; }
        assert!(native.test_nonlinear_lease1107().unwrap().2);
        if inverse_mode {
            verify(&candidate.target, [0, 1, 0, 2, 0][attempt], true);
            match attempt { 0 => commit(1), 1 => inverse(false), 2 => commit(2), 3 => inverse(true), _ => {} }
        } else {
            verify(&candidate.target, attempt, true);
            if attempt < 2 { commit(attempt + 1); }
        }
    });
    if baseline_negative {
        assert!(attempts >= 1);
        drop(initial); drop(native);
        if mode == 0 { std::fs::remove_dir_all(&file).unwrap(); } else { std::fs::remove_file(&file).unwrap(); }
        println!("INGRESS_I0001 baseline Building lease revoked by lawful field-only COMMIT");
        return;
    }
    result.unwrap(); assert_eq!(attempts, if inverse_mode { 5 } else { 3 });
    let final_step = if inverse_mode { 0 } else { 2 };
    verify(native.snapshot().unwrap().root(), final_step, true);
    verify(initial.root(), 0, false);
    drop(initial); drop(native);
    let cold = cont1115_bootstrap_open(&file, mode);
    verify(cold.snapshot().unwrap().root(), final_step, true);
    match cold.checkpoint_rowless458() {
        Ok(_) => { cold.compact_obsolete_generations_rowless456().unwrap(); }
        Err(DurableRuntimeCheckpointError::Durability(DurabilityError::Protocol { reason: "historical checkpoint requires exact occurrence Γ beyond migration-only history", .. })) if inverse_mode => {
            println!("INGRESS_I0001 mode={mode} staged={staged} inverse historical checkpoint BLOCKED (H)");
        }
        Err(other) => panic!("unexpected checkpoint error: {other:?}"),
    }
    drop(cold);
    let cold = cont1115_bootstrap_open(&file, mode); verify(cold.snapshot().unwrap().root(), final_step, true); drop(cold);
    if mode == 0 { std::fs::remove_dir_all(&file).unwrap(); } else { std::fs::remove_file(&file).unwrap(); }
    println!("INGRESS_I0001 mode={mode} staged={staged} inverse={inverse_mode} field_only+mixed+factor_count+reopen PASS");
}

#[test]
fn ingress_i0001_field_only_and_mixed_rolling_lease() {
    for mode in 0..3 { for staged in [false, true] { ingress_i0001_field_case(mode, staged, false, false, None); } }
}

#[test]
#[ignore = "run only on unmodified CONT1131 to reproduce lease revocation"]
fn ingress_i0001_baseline_negative() { ingress_i0001_field_case(0, false, true, false, None); }

#[test]
fn ingress_i0001_exact_head_inverses_rolling_lease() {
    for mode in 0..3 { for staged in [false, true] { ingress_i0001_field_case(mode, staged, false, true, None); } }
}

#[test]
#[cfg(target_os = "linux")]
fn ingress_i0001_crash_worker() {
    if std::env::var_os("CFMD_INGRESS_I0001_WORKER").is_none() { return; }
    let mode = std::env::var("CFMD_INGRESS_I0001_MODE").unwrap().parse().unwrap();
    let staged = std::env::var("CFMD_INGRESS_I0001_STAGED").unwrap() == "1";
    let file = std::path::PathBuf::from(std::env::var_os("CFMD_INGRESS_I0001_FILE").unwrap());
    ingress_i0001_field_case(mode, staged, false, false, Some(&file));
    panic!("missed mixed publisher crash boundary");
}

#[test]
#[cfg(target_os = "linux")]
fn ingress_i0001_field_crash_matrix() { cont1152_ordinary_crash_matrix(false, false, None); }

#[test]
#[cfg(target_os = "linux")]
fn cont1152_mixed_bag_crash_retry() { cont1152_ordinary_crash_matrix(true, false, None); }

#[test]
#[cfg(target_os = "linux")]
fn cont1152_relation_bag_crash_retry() { cont1152_ordinary_crash_matrix(true, true, None); }

#[test]
#[cfg(target_os = "linux")]
fn cont1152_replacement_prepare_worker() {
    let Some(file) = std::env::var_os("CFMD_CONT1152_REPLACEMENT_FILE") else { return; };
    let mode: u64 = std::env::var("CFMD_INGRESS_I0001_MODE").unwrap().parse().unwrap();
    let base: u64 = std::env::var("CFMD_CONT1152_BASE").unwrap().parse().unwrap();
    let mixed = std::env::var_os("CFMD_CONT1152_MIXED").is_some();
    let relation_only = std::env::var_os("CFMD_CONT1152_RELATION_ONLY").is_some();
    let cold = cont1115_bootstrap_open(std::path::Path::new(&file), mode);
    let head = cold.snapshot().unwrap();
    assert_eq!(head.revision_id(), RevisionId::new(base));
    let field = sid(base + 2); let entity = EntityId::new(u128::from(base + 3));
    let (_, _, left, _, _) = two_relation_context();
    let mut next = head.rowless_revision().clone_non_relation_state();
    next.non_relation_mut().fields.insert((field, entity), Value::I64(2));
    let delta = if relation_only { DurableModelDelta::default() } else {
        DurableModelDelta::between_nonrelation(head.rowless_revision().non_relation_view(), next.view())
    };
    let relation_delta = RelationDelta { inserted: vec![vec![Value::I64(7)]], removed: vec![], result_type: RelExpr::Scan(left).typecheck(head.source_semantic_context460(), cold.semantic_registry()).unwrap() };
    let edits = [RevisionRelationMutation { relation: left, delta: &relation_delta, object_field_writes: &[], authorization: kernel_durability::DurableRelationAuthorization::default() }];
    let req = crate::RowlessMixedRevisionTransitionRequest465 { source_revision: RevisionId::new(base), source_semantic_revision: head.source_semantic_context460().revision(), target_revision: RevisionId::new(base + 1), mutations: if mixed { &edits } else { &[] }, model_delta: &delta, client_guard_digest: None, guard_observation: None, relational_observations: &[], source_handle_transport: None };
    cold.commit_mixed_revision_source_issued465(ClientTransactionId::new(u128::from(base + 21)), &req).unwrap();
    panic!("missed replacement PREPARE crash boundary");
}

#[cfg(target_os = "linux")]
fn cont1152_wait_kill(mut child: std::process::Child, marker: &std::path::Path, point: &str) {
    use std::os::unix::process::ExitStatusExt;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while !marker.is_file() {
        if let Some(status) = child.try_wait().unwrap() { panic!("child exited before {point}: {status}"); }
        if std::time::Instant::now() >= deadline { child.kill().unwrap(); child.wait().unwrap(); panic!("killpoint timeout {point}"); }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    child.kill().unwrap(); assert_eq!(child.wait().unwrap().signal(), Some(9)); std::fs::remove_file(marker).unwrap();
}

#[cfg(target_os = "linux")]
fn cont1152_ordinary_crash_matrix(mixed: bool, relation_only: bool, replacement_fault: Option<&str>) {
    for mode in 0..3_u64 { for staged in [false, true] { for point in ["before_prepare", "after_prepare", "after_commit"] {
        if replacement_fault.is_some() && point != "after_prepare" { continue; }
        let base = 2_101_000 + mode * 100 + u64::from(staged) * 10;
        let dir = durable_test_dir(&format!("cont1152-ordinary-{mixed}-{relation_only}-{mode}-{staged}-{point}"));
        let file = if mode == 0 { dir.clone() } else { dir.with_extension("cfmd") };
        let marker = dir.with_extension("marker");
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        if mixed { command.env("CFMD_CONT1152_MIXED", "1"); } else { command.env_remove("CFMD_CONT1152_MIXED"); }
        if relation_only { command.env("CFMD_CONT1152_RELATION_ONLY", "1"); } else { command.env_remove("CFMD_CONT1152_RELATION_ONLY"); }
        let child = command
            .arg("--exact").arg("tests::ingress_i0001_crash_worker").arg("--nocapture")
            .env("CFMD_INGRESS_I0001_WORKER", "1").env("CFMD_INGRESS_I0001_MODE", mode.to_string())
            .env("CFMD_INGRESS_I0001_STAGED", if staged { "1" } else { "0" }).env("CFMD_INGRESS_I0001_FILE", &file)
            .env("CFMD_CONT1118_MIXED_FAULT", point).env("CFMD_CONT1118_MIXED_MARKER", &marker).spawn().unwrap();
        cont1152_wait_kill(child, &marker, point);
        if point == "after_prepare" {
            let mut replacement = std::process::Command::new(std::env::current_exe().unwrap());
            if mixed { replacement.env("CFMD_CONT1152_MIXED", "1"); } else { replacement.env_remove("CFMD_CONT1152_MIXED"); }
            if relation_only { replacement.env("CFMD_CONT1152_RELATION_ONLY", "1"); } else { replacement.env_remove("CFMD_CONT1152_RELATION_ONLY"); }
            if let Some(fault) = replacement_fault {
                replacement.env("CFMD_CONT1153_REPREPARE_FAULT", fault)
                    .env("CFMD_CONT1153_REPREPARE_MARKER", &marker);
            }
            let child = replacement.arg("--exact").arg("tests::cont1152_replacement_prepare_worker").arg("--nocapture")
                .env("CFMD_CONT1152_REPLACEMENT_FILE", &file).env("CFMD_INGRESS_I0001_MODE", mode.to_string())
                .env("CFMD_CONT1152_BASE", base.to_string()).env("CFMD_CONT1118_MIXED_FAULT", if replacement_fault.is_some() { "disabled" } else { "after_prepare" })
                .env("CFMD_CONT1118_MIXED_MARKER", &marker).spawn().unwrap();
            cont1152_wait_kill(child, &marker, "replacement PREPARE");
            println!("CONT1152 replacement PREPARE SIGKILL mixed={mixed} relation_only={relation_only} mode={mode} staged={staged} fault={replacement_fault:?}");
        }
        let cold = cont1115_bootstrap_open(&file, mode);
        let head = cold.snapshot().unwrap();
        let committed = point == "after_commit";
        assert_eq!(head.revision_id(), RevisionId::new(base + u64::from(committed)));
        let field = sid(base + 2); let entity = EntityId::new(u128::from(base + 3));
        assert_eq!(head.rowless_revision().non_relation_view().fields.get(&(field, entity)), Some(&Value::I64(if committed && !relation_only { 2 } else { 1 })));
        let (_, _, left, right, _) = two_relation_context();
        let initial_left = head.physical_direct_root().relation(left).unwrap().ordered().unwrap();
        for relation in [left, right] {
            let rows = head.physical_direct_root().relation(relation).unwrap().ordered().unwrap().into_iter().map(|(_, r)| r).collect::<Vec<_>>();
            let mut expected = vec![vec![Value::I64(7)], vec![Value::I64(8)]];
            if mixed && committed && relation == left { expected.push(vec![Value::I64(7)]); }
            assert_eq!(rows, expected);
        }
        let id = kernel_types::MaterializationId::new(u128::from(base + 6));
        assert_eq!(head.materialization(id).unwrap().output_value(head.source_semantic_context460(), cold.semantic_registry()).unwrap().rows(), &[vec![Value::I64(if mixed && committed { 3 } else { 2 })]]);
        cont1089_verify_semantic_oracle(head.root(), cold.semantic_registry());
        let mut prior = head.rowless_revision().clone_non_relation_state(); prior.non_relation_mut().fields.insert((field, entity), Value::I64(1));
        let mut next = prior.clone(); next.non_relation_mut().fields.insert((field, entity), Value::I64(2));
        let delta = if relation_only { DurableModelDelta::default() } else { DurableModelDelta::between_nonrelation(prior.view(), next.view()) };
        let relation_delta = RelationDelta { inserted: vec![vec![Value::I64(7)]], removed: vec![], result_type: RelExpr::Scan(left).typecheck(head.source_semantic_context460(), cold.semantic_registry()).unwrap() };
        let edits = [RevisionRelationMutation { relation: left, delta: &relation_delta, object_field_writes: &[], authorization: kernel_durability::DurableRelationAuthorization::default() }];
        let req = crate::RowlessMixedRevisionTransitionRequest465 { source_revision: RevisionId::new(base), source_semantic_revision: head.source_semantic_context460().revision(), target_revision: RevisionId::new(base + 1), mutations: if mixed { &edits } else { &[] }, model_delta: &delta, client_guard_digest: None, guard_observation: None, relational_observations: &[], source_handle_transport: None };
        let tx = ClientTransactionId::new(u128::from(base + 21));
        if point == "after_prepare" {
            let mut wrong = prior.clone();
            wrong.non_relation_mut().fields.insert((field, entity), Value::I64(3));
            let wrong_delta = DurableModelDelta::between_nonrelation(prior.view(), wrong.view());
            let wrong_relation = RelationDelta { inserted: vec![vec![Value::I64(9)]], removed: vec![], result_type: relation_delta.result_type.clone() };
            let wrong_edits = [RevisionRelationMutation { relation: left, delta: &wrong_relation, object_field_writes: &[], authorization: kernel_durability::DurableRelationAuthorization::default() }];
            let wrong_req = if relation_only { crate::RowlessMixedRevisionTransitionRequest465 { mutations: &wrong_edits, ..req } } else { crate::RowlessMixedRevisionTransitionRequest465 { model_delta: &wrong_delta, ..req } };
            assert!(cold.commit_mixed_revision_source_issued465(tx, &wrong_req).is_err());
            assert_eq!(cold.snapshot().unwrap().revision_id(), RevisionId::new(base));
            let foreign = ClientTransactionId::new(u128::from(base + 99));
            assert!(cold.commit_mixed_revision_source_issued465(foreign, &req).is_err());
            assert_eq!(cold.snapshot().unwrap().revision_id(), RevisionId::new(base));
        }
        let outcome = cold.commit_mixed_revision_source_issued465(tx, &req).unwrap();
        assert_eq!(matches!(outcome, DurableRuntimeCommitOutcome::AlreadyCommitted { .. }), committed);
        assert_eq!(cold.snapshot().unwrap().rowless_revision().non_relation_view().fields.get(&(field, entity)), Some(&Value::I64(if relation_only { 1 } else { 2 })));
        assert!(matches!(cold.commit_mixed_revision_source_issued465(tx, &req).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
        assert_eq!(cold.snapshot().unwrap().revision_id(), RevisionId::new(base + 1));
        let final_head = cold.snapshot().unwrap();
        let final_rows = final_head.physical_direct_root().relation(left).unwrap().ordered().unwrap();
        assert_eq!(&final_rows[..initial_left.len()], &initial_left);
        assert_eq!(final_rows.len(), if mixed { 3 } else { 2 });
        if mixed { assert_eq!(final_rows[2].1, vec![Value::I64(7)]); assert_ne!(final_rows[0].0, final_rows[2].0); }
        assert_eq!(final_head.materialization(id).unwrap().output_value(final_head.source_semantic_context460(), cold.semantic_registry()).unwrap().rows(), &[vec![Value::I64(if mixed { 3 } else { 2 })]]);
        cont1089_verify_semantic_oracle(final_head.root(), cold.semantic_registry());
        drop(final_head); drop(head); drop(cold);
        let cold = cont1115_bootstrap_open(&file, mode);
        assert!(matches!(cold.commit_mixed_revision_source_issued465(tx, &req).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
        let final_head = cold.snapshot().unwrap();
        assert_eq!(final_head.revision_id(), RevisionId::new(base + 1));
        assert_eq!(final_head.physical_direct_root().relation(left).unwrap().ordered().unwrap(), final_rows);
        assert_eq!(final_head.rowless_revision().non_relation_view().fields.get(&(field, entity)), Some(&Value::I64(if relation_only { 1 } else { 2 })));
        cont1089_verify_semantic_oracle(final_head.root(), cold.semantic_registry());
        println!("CONT1152 exact native retry mixed={mixed} relation_only={relation_only} mode={mode} staged={staged} point={point} PASS");
        drop(final_head); drop(cold);
        if mode == 0 { std::fs::remove_dir_all(&file).unwrap(); } else { std::fs::remove_file(&file).unwrap(); }
        println!("INGRESS_I0001_CRASH mode={mode} staged={staged} point={point} recovery-state PASS");
    }}}
}

#[test]
#[cfg(target_os = "linux")]
fn cont1153_atomic_reprepare_crash_matrix() {
    for fault in ["before_write", "torn_body", "torn_root", "after_sync"] {
        for (mixed, relation_only) in [(false, false), (true, false), (true, true)] {
            cont1152_ordinary_crash_matrix(mixed, relation_only, Some(fault));
        }
    }
}

#[cfg(target_os = "linux")]
fn cont1154_edit<'a>(relation: SemanticId, delta: &'a RelationDelta) -> RevisionRelationMutation<'a> {
    RevisionRelationMutation { relation, delta, object_field_writes: &[], authorization: kernel_durability::DurableRelationAuthorization::default() }
}

#[test]
#[cfg(target_os = "linux")]
fn cont1154_original_stale_worker() {
    let Some(file) = std::env::var_os("CFMD_CONT1154_FILE") else { return; };
    let mode: u64 = std::env::var("CFMD_CONT1154_MODE").unwrap().parse().unwrap();
    let base = 2_154_000 + mode * 100;
    let folded = std::env::var_os("CFMD_CONT1154_FOLDED").is_some();
    let large = std::env::var_os("CFMD_CONT1154_LARGE").is_some();
    let (context, registry, relation, bundle) = if folded {
        let (mut context, mut registry, relation) = planning_context();
        let eq = sid(101);
        let digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        context.environment = SemanticEnvironment::new(SemanticEnvId::new(1));
        context.environment.pin_module(eq, digest);
        context.schema = Schema::new(SchemaRevisionId::new(1));
        context.schema.define_relation(RelationDef { id: relation, columns: vec![TypeExpr::Scalar(ScalarType::Text)],
            semantics: RelationSemantics::Bag { column_equivalences: vec![eq] } }).unwrap();
        let rows = ["A", "a", "B"].into_iter().map(|text| vec![Value::Text(text.into())]).collect::<Vec<_>>();
        let mut state = kernel_model::DatabaseState::default();
        state.model.relations.insert(relation, rows.clone());
        let mut physical = PhysicalStore::default();
        let layout = LayoutBinding::RECOVERY_ROW_STORE;
        physical.install(relation, layout, NativeRelation::row_store(rows)).unwrap();
        let revision = kernel_revision::Revision::build(RevisionId::new(base), &context, &registry, state).unwrap();
        let bundle = RuntimeRevisionBundle::build(revision, physical, BTreeMap::from([(relation, layout)]),
            &[RuntimeMaterializationSpec { id: test_materialization_id(), query: RelExpr::Scan(relation) }], &registry).unwrap();
        (context, registry, relation, bundle)
    } else {
        let values = if large { [vec![7; 2048], vec![8; 2048]].concat() } else { vec![7, 7, 8] };
        let (context, registry, relation, _, bundle) = scan_runtime_bundle(base, base, &values);
        (context, registry, relation, bundle)
    };
    let ty = RelExpr::Scan(relation).typecheck(&context, &registry).unwrap();
    let row = |n| vec![Value::I64(n)];
    let original = RelationDelta { removed: vec![if folded { vec![Value::Text("a".into())] } else { row(7) }],
        inserted: vec![if folded { vec![Value::Text("D".into())] } else { row(11) }], result_type: ty.clone() };
    let edit = [cont1154_edit(relation, &original)];
    let tx = ClientTransactionId::new(u128::from(base + 21));
    if std::env::var_os("CFMD_CONT1154_REPLACEMENT").is_some() {
        let cold = cont1115_bootstrap_open(std::path::Path::new(&file), mode);
        cold.retry_original_stale_relation_intent1154(tx, RevisionId::new(base), context.revision(), &edit).unwrap();
        panic!("missed original stale replacement boundary");
    }
    let storage = RuntimeStorageOptions::new(if mode == 0 { RuntimeDurabilityBackend::Directory } else { RuntimeDurabilityBackend::SingleFile })
        .with_encryption(cont1115_bootstrap_encryption(mode));
    let full = DurableRuntime::create_with_storage_options(bundle, std::path::Path::new(&file), &registry, &storage).unwrap();
    full.checkpoint().unwrap();
    let native = full.into_rowless_authority().unwrap();
    let formation = native.snapshot().unwrap();
    let independent = RelationDelta { removed: vec![if folded { vec![Value::Text("b".into())] } else { row(8) }],
        inserted: vec![if folded { vec![Value::Text("C".into())] } else { row(9) }], result_type: ty };
    native.commit_current_schema_intent411(ClientTransactionId::new(u128::from(base + 20)), RevisionId::new(base), context.revision(),
        &[cont1154_edit(relation, &independent)], &DurableModelDelta::default()).unwrap();
    let request = RowlessMixedRevisionTransitionRequest465 { source_revision: RevisionId::new(base), source_semantic_revision: context.revision(),
        target_revision: RevisionId::new(base + 1), mutations: &edit, model_delta: &DurableModelDelta::default(),
        client_guard_digest: None, guard_observation: None, relational_observations: &[],
        source_handle_transport: Some(crate::runtime_impl::SourceHandleTransport508 { formation: &formation, coordinates: &[] }) };
    native.commit_mixed_revision_source_issued465(tx, &request).unwrap();
    panic!("missed original stale PREPARE boundary");
}

#[test]
#[cfg(target_os = "linux")]
fn cont1154_original_stale_crash_matrix() {
    for mode in 0..3_u64 {
        let base = 2_154_000 + mode * 100;
        let tx = ClientTransactionId::new(u128::from(base + 21));
        for (point, replacement) in [("before_prepare", None), ("after_prepare", None), ("after_commit", None),
            ("after_prepare", Some("before_write")), ("after_prepare", Some("torn_body")),
            ("after_prepare", Some("torn_root")), ("after_prepare", Some("after_sync"))] {
            let dir = durable_test_dir(&format!("cont1154-stale-{mode}-{point}-{replacement:?}"));
            let file = if mode == 0 { dir.clone() } else { dir.with_extension("cfmd") };
            let marker = dir.with_extension("marker");
            let start = |replacement: Option<&str>| {
                let mut cmd = std::process::Command::new(std::env::current_exe().unwrap());
                cmd.arg("--exact").arg("tests::cont1154_original_stale_worker").arg("--nocapture")
                    .env("CFMD_CONT1154_MODE", mode.to_string()).env("CFMD_CONT1154_FILE", &file)
                    .env("CFMD_CONT1154_CRASH_TX", tx.raw().to_string()).env("CFMD_CONT1152_RELATION_ONLY", "1")
                    .env("CFMD_CONT1118_MIXED_FAULT", if replacement.is_some() { "disabled" } else { point })
                    .env("CFMD_CONT1118_MIXED_MARKER", &marker);
                if let Some(fault) = replacement { cmd.env("CFMD_CONT1154_REPLACEMENT", "1")
                    .env("CFMD_CONT1153_REPREPARE_FAULT", fault).env("CFMD_CONT1153_REPREPARE_MARKER", &marker); }
                cmd.spawn().unwrap()
            };
            cont1152_wait_kill(start(None), &marker, point);
            if let Some(fault) = replacement { cont1152_wait_kill(start(Some(fault)), &marker, fault); }
            let cold = cont1115_bootstrap_open(&file, mode);
            let (context, registry, relation) = planning_context();
            let row = |n| vec![Value::I64(n)];
            let ty = RelExpr::Scan(relation).typecheck(&context, &registry).unwrap();
            let original = RelationDelta { removed: vec![row(7)], inserted: vec![row(11)], result_type: ty.clone() };
            let edits = [cont1154_edit(relation, &original)];
            let before = cold.snapshot().unwrap();
            let old = before.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
            let already_committed = point == "after_commit";
            assert_eq!(before.revision_id(), RevisionId::new(base + if already_committed { 2 } else { 1 }));
            let wrong = RelationDelta { removed: vec![row(7)], inserted: vec![row(12)], result_type: ty };
            assert!(cold.retry_original_stale_relation_intent1154(tx, RevisionId::new(base), context.revision(), &[cont1154_edit(relation, &wrong)]).is_err());
            assert!(cold.retry_original_stale_relation_intent1154(tx, RevisionId::new(base - 1), context.revision(), &edits).is_err());
            assert!(cold.retry_original_stale_relation_intent1154(ClientTransactionId::new(tx.raw() + 99), RevisionId::new(base), context.revision(), &edits).is_err());
            assert_eq!(cold.snapshot().unwrap().revision_id(), before.revision_id());
            let outcome = cold.retry_original_stale_relation_intent1154(tx, RevisionId::new(base), context.revision(), &edits);
            if point == "before_prepare" {
                assert!(outcome.is_err(), "no durable source intent exists");
                assert_eq!(cold.snapshot().unwrap().revision_id(), before.revision_id());
                drop(before); drop(cold);
            } else {
                assert_eq!(matches!(outcome.unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }), already_committed);
                let head = cold.snapshot().unwrap();
                let actual = head.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
                assert_eq!(head.revision_id(), RevisionId::new(base + 2));
                assert_eq!(actual.iter().map(|(_, r)| r.clone()).collect::<Vec<_>>(), vec![row(7), row(9), row(11)]);
                if !already_committed { assert_eq!(&actual[..2], &old[1..]); }
                else { assert_eq!(actual, old); }
                cont1089_verify_semantic_oracle(head.root(), cold.semantic_registry());
                drop(head); drop(before); drop(cold);
                let cold = cont1115_bootstrap_open(&file, mode);
                assert!(matches!(cold.retry_original_stale_relation_intent1154(tx, RevisionId::new(base), context.revision(), &edits).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
                assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(relation).unwrap().ordered().unwrap(), actual);
                drop(cold);
            }
            if mode == 0 { std::fs::remove_dir_all(&file).unwrap(); } else { std::fs::remove_file(&file).unwrap(); }
            println!("CONT1154_STALE mode={mode} point={point} replacement={replacement:?} PASS");
        }
    }
}

#[test]
#[cfg(target_os = "linux")]
fn cont1154_retained_frame_rejects_absent_class_aba_and_reserved_digest_mismatch() {
    let base = 2_155_000;
    let (context, registry, relation, _, bundle) = scan_runtime_bundle(base, base, &[7, 7, 8]);
    let ty = RelExpr::Scan(relation).typecheck(&context, &registry).unwrap();
    let row = |n| vec![Value::I64(n)];
    let original = RelationDelta { removed: vec![row(7)], inserted: vec![row(11)], result_type: ty.clone() };
    let edits = [cont1154_edit(relation, &original)];
    let dir = durable_test_dir("cont1154-absent-class-aba");
    let full = DurableRuntime::create(bundle, &dir, &registry).unwrap();
    full.checkpoint().unwrap();
    let native = full.into_rowless_authority().unwrap();
    let commit = |step: u64, removed: Vec<Vec<Value>>, inserted: Vec<Vec<Value>>| {
        let d = RelationDelta { removed, inserted, result_type: ty.clone() };
        native.commit_current_schema_intent411(ClientTransactionId::new(u128::from(base + step)), RevisionId::new(base + step - 1), context.revision(),
            &[cont1154_edit(relation, &d)], &DurableModelDelta::default()).unwrap();
    };
    commit(1, vec![row(8)], vec![row(9)]);
    assert!(native.test_recovered_relation_frame1154(RevisionId::new(base), &edits).is_ok());
    let head = native.snapshot().unwrap();
    let before = head.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
    assert!(native.commit_current_schema_intent_guarded432(ClientTransactionId::new(u128::from(base + 20)), head.revision_id(),
        context.revision(), &edits, &DurableModelDelta::default(), Some(kernel_durability::native_unguarded_plan_guard1050(RevisionId::new(base))), None, &[]).is_err());
    assert_eq!(native.snapshot().unwrap().revision_id(), head.revision_id());
    assert!(native.test_recovered_relation_frame1154(RevisionId::new(base - 1), &edits).is_err());
    drop(head);
    commit(2, vec![], vec![row(11)]);
    commit(3, vec![row(11)], vec![]);
    let after = native.snapshot().unwrap();
    assert_eq!(after.physical_direct_root().relation(relation).unwrap().ordered().unwrap(), before);
    assert!(native.test_recovered_relation_frame1154(RevisionId::new(base), &edits).is_err(), "absent class ABA must conflict even when raw endpoints and live handles are unchanged");
    drop(after); drop(native);
    let cold = cont1115_bootstrap_open(&dir, 0);
    assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(relation).unwrap().ordered().unwrap(), before);
    assert!(cold.test_recovered_relation_frame1154(RevisionId::new(base), &edits).is_err());
    assert!(cold.test_recovered_relation_frame1154(RevisionId::new(base + 1), &edits).is_err());
    drop(cold); std::fs::remove_dir_all(dir).unwrap();
    println!("CONT1154_FRAME unchanged endpoints ABA, absent history, reserved digest mismatch PASS");
}

#[test]
#[cfg(target_os = "linux")]
fn cont1154_stale_retry_after_reopen_under_migration_lease() {
    for mode in 0..3_u64 { for staged in [false, true] {
        let base = 2_154_000 + mode * 100;
        let tx = ClientTransactionId::new(u128::from(base + 21));
        let dir = durable_test_dir(&format!("cont1154-stale-lease-{mode}-{staged}"));
        let file = if mode == 0 { dir.clone() } else { dir.with_extension("cfmd") };
        let marker = dir.with_extension("marker");
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .arg("--exact").arg("tests::cont1154_original_stale_worker").arg("--nocapture")
            .env("CFMD_CONT1154_MODE", mode.to_string()).env("CFMD_CONT1154_FILE", &file)
            .env("CFMD_CONT1154_CRASH_TX", tx.raw().to_string()).env("CFMD_CONT1152_RELATION_ONLY", "1")
            .env("CFMD_CONT1118_MIXED_FAULT", "after_prepare").env("CFMD_CONT1118_MIXED_MARKER", &marker).spawn().unwrap();
        cont1152_wait_kill(child, &marker, "original stale PREPARE");
        let cold = cont1115_bootstrap_open(&file, mode);
        let (context, registry, relation) = planning_context();
        let row = |n| vec![Value::I64(n)];
        let ty = RelExpr::Scan(relation).typecheck(&context, &registry).unwrap();
        let original = RelationDelta { removed: vec![row(7)], inserted: vec![row(11)], result_type: ty.clone() };
        let edits = [cont1154_edit(relation, &original)];
        let wrong = RelationDelta { removed: vec![row(7)], inserted: vec![row(12)], result_type: ty };
        let mut target = context.clone(); target.schema = Schema::new(SchemaRevisionId::new(base + 1));
        target.schema.define_relation_with_column_ids(context.schema.relation(relation).unwrap().clone(), vec![sid(base + 1)]).unwrap();
        let eq = sid(101);
        let program = kernel_transport::SchemaMigrationProgram::new(target.clone(), vec![], vec![
            kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite { target_relation: relation,
                transform: RelExpr::FilterEqConst { input: Box::new(RelExpr::Scan(relation)), column: 0, value: Value::I64(7), equivalence: eq } })]);
        let complement = DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule {
            source_schema: context.schema.revision, target_schema: target.schema.revision,
            lens_spec: kernel_lens::LensSpecId(sid(base + 2)), semantic_pins: kernel_lens::SemanticManifestId(sid(base + 3)), encoding_version: 1, complement: Value::Unit,
        }, kernel_lens::ComplementRetention::Forever);
        let mut attempts = 0;
        cold.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base + 40)), &context, &program, &complement, 5, staged, |attempt, candidate| {
            attempts += 1;
            let rows = candidate.target.physical_direct_root().relation(relation).unwrap().ordered().unwrap().into_iter().map(|(_, r)| r).collect::<Vec<_>>();
            assert_eq!(rows, vec![row(7); if attempt == 0 { 2 } else { 1 }]);
            if attempt != 0 { return; }
            let before = cold.test_lease_remaining1098().unwrap();
            assert_eq!(cold.test_lease_building_i0005(), Some(!staged));
            assert!(cold.retry_original_stale_relation_intent1154(tx, RevisionId::new(base), context.revision(), &[cont1154_edit(relation, &wrong)]).is_err());
            assert_eq!(cold.test_lease_remaining1098(), Some(before));
            assert!(matches!(cold.retry_original_stale_relation_intent1154(tx, RevisionId::new(base), context.revision(), &edits).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
            let after = cold.test_lease_remaining1098().unwrap();
            assert_eq!(after.0, before.0 - 1); assert!(after.1 < before.1 && after.2 < before.2 && after.3 < before.3);
            assert!(matches!(cold.retry_original_stale_relation_intent1154(tx, RevisionId::new(base), context.revision(), &edits).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
            assert_eq!(cold.test_lease_remaining1098(), Some(after));
        }).unwrap();
        assert_eq!(attempts, 2);
        let head = cold.snapshot().unwrap();
        assert_eq!(head.source_semantic_context460(), &target);
        let final_rows = head.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
        assert_eq!(final_rows.iter().map(|(_, r)| r.clone()).collect::<Vec<_>>(), vec![row(7)]);
        cont1089_verify_semantic_oracle(head.root(), cold.semantic_registry());
        drop(head); drop(cold);
        let cold = cont1115_bootstrap_open(&file, mode);
        assert!(matches!(cold.retry_original_stale_relation_intent1154(tx, RevisionId::new(base), context.revision(), &edits).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
        assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(relation).unwrap().ordered().unwrap(), final_rows);
        drop(cold);
        if mode == 0 { std::fs::remove_dir_all(&file).unwrap(); } else { std::fs::remove_file(&file).unwrap(); }
        println!("CONT1154_LEASE mode={mode} staged={staged} PASS");
    }}
}

#[cfg(target_os = "linux")]
fn cont1154_variant_retry(mode: u64, folded: bool) {
    let base = 2_154_000 + mode * 100;
    let tx = ClientTransactionId::new(u128::from(base + 21));
    let dir = durable_test_dir(&format!("cont1154-variant-{mode}-{folded}"));
    let file = if mode == 0 { dir.clone() } else { dir.with_extension("cfmd") };
    let marker = dir.with_extension("marker");
    let child = std::process::Command::new(std::env::current_exe().unwrap())
        .arg("--exact").arg("tests::cont1154_original_stale_worker").arg("--nocapture")
        .env("CFMD_CONT1154_MODE", mode.to_string()).env("CFMD_CONT1154_FILE", &file)
        .env(if folded { "CFMD_CONT1154_FOLDED" } else { "CFMD_CONT1154_LARGE" }, "1")
        .env("CFMD_CONT1154_CRASH_TX", tx.raw().to_string()).env("CFMD_CONT1152_RELATION_ONLY", "1")
        .env("CFMD_CONT1118_MIXED_FAULT", "after_prepare").env("CFMD_CONT1118_MIXED_MARKER", &marker).spawn().unwrap();
    cont1152_wait_kill(child, &marker, "variant original PREPARE");
    let cold = cont1115_bootstrap_open(&file, mode);
    let relation = sid(100);
    let before = cold.snapshot().unwrap();
    let context = before.source_semantic_context460().clone();
    let ty = RelExpr::Scan(relation).typecheck(&context, cold.semantic_registry()).unwrap();
    let original = RelationDelta { removed: vec![if folded { vec![Value::Text("a".into())] } else { vec![Value::I64(7)] }],
        inserted: vec![if folded { vec![Value::Text("D".into())] } else { vec![Value::I64(11)] }], result_type: ty };
    let edits = [cont1154_edit(relation, &original)];
    let old = before.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
    let timer = std::time::Instant::now();
    assert!(matches!(cold.retry_original_stale_relation_intent1154(tx, RevisionId::new(base), context.revision(), &edits).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
    let elapsed = timer.elapsed();
    let head = cold.snapshot().unwrap();
    let actual = head.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
    assert_eq!(head.revision_id(), RevisionId::new(base + 2));
    assert_eq!(actual.len(), if folded { 3 } else { 4096 });
    assert_eq!(&actual[..actual.len()-1], &old[1..]);
    assert_eq!(actual.last().unwrap().1, original.inserted[0]);
    if folded { assert_eq!(actual.iter().map(|(_, r)| r.clone()).collect::<Vec<_>>(), ["a", "C", "D"].into_iter().map(|s| vec![Value::Text(s.into())]).collect::<Vec<_>>()); }
    cont1089_verify_semantic_oracle(head.root(), cold.semantic_registry());
    drop(head); drop(before); drop(cold);
    let cold = cont1115_bootstrap_open(&file, mode);
    assert!(matches!(cold.retry_original_stale_relation_intent1154(tx, RevisionId::new(base), context.revision(), &edits).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
    assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(relation).unwrap().ordered().unwrap(), actual);
    drop(cold);
    if mode == 0 { std::fs::remove_dir_all(&file).unwrap(); } else { std::fs::remove_file(&file).unwrap(); }
    println!("CONT1154_VARIANT mode={mode} folded={folded} rows={} retry_ms={:.3} PASS", actual.len(), elapsed.as_secs_f64()*1000.0);
}

#[test]
#[cfg(target_os = "linux")]
fn cont1154_folded_alias_retry() { for mode in 0..3_u64 { cont1154_variant_retry(mode, true); } }

#[test]
#[cfg(target_os = "linux")]
fn cont1154_n4096_original_stale_retry() { cont1154_variant_retry(0, false); }
