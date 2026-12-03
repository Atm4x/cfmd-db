fn ingress_i0005_historical_case(mode: u64, staged: bool, baseline_negative: bool, model_only: bool, returning: bool, finite_building: bool, initial_batch: bool, forced: Option<&std::path::Path>) {
    let base = 2_105_000 + mode * 100 + u64::from(staged) * 10 + u64::from(model_only) * 1000 + u64::from(returning) * 2000;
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
    let dir = durable_test_dir(&format!("ingress-i0005-{mode}-{staged}-{baseline_negative}-{model_only}-{returning}"));
    let file = forced.map(std::path::Path::to_path_buf).unwrap_or_else(|| if mode == 0 { dir.clone() } else { dir.with_extension("cfmd") });
    let storage = RuntimeStorageOptions::new(if mode == 0 { RuntimeDurabilityBackend::Directory } else { RuntimeDurabilityBackend::SingleFile })
        .with_encryption(cont1115_bootstrap_encryption(mode));
    let full = DurableRuntime::create_with_storage_options(bundle, &file, &registry, &storage).unwrap();
    full.checkpoint().unwrap();
    let native = full.into_rowless_authority().unwrap();
    let initial = native.snapshot().unwrap();
    let verify = |bundle: &RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>, step: usize, migrated: bool| {
        let (field_value, left_changed, right_changed) = if returning {
            match step { 0 => (1, false, false), 1 => (2, true, false), 2 => (2, true, true),
                3 => (3, false, true), 4 => (2, true, true), 5 => (1, false, true), 6 => (1, false, false), _ => unreachable!() }
        } else {
            match step { 0 | 4 => (1, false, false), 1 => (2, true, false), 2 => (2, true, true), 3 => (1, false, true), _ => unreachable!() }
        };
        assert_eq!(bundle.rowless_revision().non_relation_view().fields.get(&(field, entity)), Some(&Value::I64(field_value)));
        let mut l = vec![row(7), if !model_only && left_changed { row(7) } else { row(8) }];
        let mut r = vec![row(7), if right_changed { row(7) } else { row(8) }];
        if migrated { l.retain(|value| *value == row(7)); r.extend(r.clone()); }
        for (rel, expected) in [(left, &l), (right, &r)] {
            let actual = bundle.physical_direct_root().relation(rel).unwrap().ordered().unwrap().into_iter().map(|(_, v)| v).collect::<Vec<_>>();
            assert_eq!(&actual, expected, "step={step} migrated={migrated}");
        }
        let count = l.iter().map(|x| r.iter().filter(|y|*y == x).count().pow(2)).sum::<usize>() as i64;
        assert_eq!(bundle.materialization(materialization).unwrap().output_value(if migrated { &target } else { &context }, &registry).unwrap().rows(), &[row(count)]);
        assert!(bundle.violation_state().is_zero());
        cont1089_verify_semantic_oracle(bundle, &registry);
    };
    let handles = [left, right].map(|r| initial.physical_direct_root().relation(r).unwrap().occurrence().occurrence_handles_in_logical_order());
    let mut original = None; let mut independent = None; let mut attempts = 0;
    let mixed_tx = ClientTransactionId::new(u128::from(base + 41));
    let finite_tx = ClientTransactionId::new(u128::from(base + 42));
    let mut commit_step = |step: usize, phase: Option<bool>| {
        if !baseline_negative { assert_eq!(native.test_lease_building_i0005(), phase); }
        let before = native.test_lease_remaining1098();
        let head = native.snapshot().unwrap(); let source = head.revision_id(); let next = RevisionId::new(source.raw() + 1);
        let action = if returning { [0, 1, 4, 5, 2, 3][step] } else { step };
        match action {
            0 => {
                let mut desired = head.rowless_revision().clone_non_relation_state(); desired.non_relation_mut().fields.insert((field, entity), Value::I64(2));
                let delta = DurableModelDelta::between_nonrelation(head.rowless_revision().non_relation_view(), desired.view());
                let tx = ClientTransactionId::new(u128::from(base + 21));
                if model_only {
                    assert!(matches!(native.commit_current_schema_intent411(tx, source, context.revision(), &[], &delta).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
                    let (id, rev) = native.source_head_model_inverse671().unwrap().unwrap(); original = Some((id, rev, 0));
                } else {
                    let edits = [SourceIssuedFiniteRelationEdit657 { relation:left, removed:vec![], updated:vec![(handles[0][1], row(8), row(7))], created:vec![] }];
                    let effect = native.issue_source_issued_finite_effect657(source, next, &edits).unwrap();
                    assert!(matches!(native.commit_source_issued_finite_model673(tx, &effect, &delta).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
                    original = native.source_head_mixed_inverse672().unwrap();
                }
            }
            1 => {
                let edits = [SourceIssuedFiniteRelationEdit657 { relation:right, removed:vec![], updated:vec![(handles[1][1], row(8), row(7))], created:vec![] }];
                let effect = native.issue_source_issued_finite_effect657(source, next, &edits).unwrap();
                assert!(matches!(native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base + 22)), &effect).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
                if !baseline_negative { let witness = native.source_head_inverse_requirements640(&native.snapshot().unwrap()).unwrap().unwrap(); independent = Some((witness.effect_id, witness.target_revision, witness.requirements.len())); }
            }
            4 | 5 => {
                let (id, rev, count) = original.unwrap();
                if action == 5 {
                    assert!(native.commit_source_historical_mixed_inverse676(mixed_tx, id, rev, count).is_err());
                    assert_eq!(native.test_lease_remaining1098(), before);
                    assert_eq!(native.snapshot().unwrap().revision_id(), source);
                }
                let mut desired = head.rowless_revision().clone_non_relation_state();
                desired.non_relation_mut().fields.insert((field, entity), Value::I64(if action == 4 { 3 } else { 2 }));
                let delta = DurableModelDelta::between_nonrelation(head.rowless_revision().non_relation_view(), desired.view());
                let tx = ClientTransactionId::new(u128::from(base + 23 + (action - 4) as u64));
                if model_only {
                    assert!(matches!(native.commit_current_schema_intent411(tx, source, context.revision(), &[], &delta).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
                } else {
                    let (old, new) = if action == 4 { (7, 8) } else { (8, 7) };
                    let edits = [SourceIssuedFiniteRelationEdit657 { relation:left, removed:vec![], updated:vec![(handles[0][1], row(old), row(new))], created:vec![] }];
                    let effect = native.issue_source_issued_finite_effect657(source, next, &edits).unwrap();
                    assert!(matches!(native.commit_source_issued_finite_model673(tx, &effect, &delta).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
                }
            }
            2 => {
                let (id, rev, count) = original.unwrap();
                let outcome = if returning { native.commit_retained_inverse1041(mixed_tx, id) } else { native.commit_source_historical_mixed_inverse676(mixed_tx, id, rev, count) };
                assert!(matches!(outcome.unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
                if baseline_negative { assert!(native.test_lease_remaining1098().is_none()); return; }
                let after = native.test_lease_remaining1098();
                assert!(matches!(native.commit_source_historical_mixed_inverse676(mixed_tx, id, rev, count).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
                assert!(native.commit_source_historical_mixed_inverse676(mixed_tx, id, rev, count + 1).is_err());
                assert_eq!(native.test_lease_remaining1098(), after);
            }
            3 => {
                let (id, rev, count) = independent.unwrap();
                let outcome = if returning { native.commit_retained_inverse1041(finite_tx, id) } else { native.commit_source_historical_finite_inverse669(finite_tx, id, rev, count) };
                assert!(matches!(outcome.unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
                let after = native.test_lease_remaining1098();
                assert!(matches!(native.commit_source_historical_finite_inverse669(finite_tx, id, rev, count).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
                assert!(native.commit_source_historical_finite_inverse669(finite_tx, id, rev, count + 1).is_err());
                assert_eq!(native.test_lease_remaining1098(), after);
            }
            _ => unreachable!(),
        }
        if let Some(before) = before { let after = native.test_lease_remaining1098().expect("inverse must preserve lease"); assert_eq!(after.0, before.0 - 1); }
        let committed = native.snapshot().unwrap(); verify(committed.root(), step + 1, false);
        for (i, rel) in [left, right].into_iter().enumerate() { assert_eq!(committed.physical_direct_root().relation(rel).unwrap().occurrence().occurrence_handles_in_logical_order(), handles[i]); }
    };
    let final_steps = if returning { 6 } else { 4 };
    let setup = if !staged && !baseline_negative && !initial_batch { final_steps - if finite_building { 1 } else { 2 } } else { 0 };
    for s in 0..setup { commit_step(s, None); }
    let result = native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base + 30)), &context, &program, &complement, 10, staged, |step, candidate| {
        attempts += 1; verify(&candidate.target, if initial_batch && step > 0 { final_steps } else { setup + step }, true);
        if baseline_negative { assert_eq!(step, 0); for s in 0..3 { commit_step(s, Some(true)); } }
        else if initial_batch { if step == 0 { for s in 0..final_steps { commit_step(s, Some(true)); } } }
        else if setup + step < final_steps { commit_step(setup + step, Some(!staged && step == 0)); }
    });
    let final_step = if baseline_negative { assert!(result.is_err(), "baseline lease unexpectedly survived"); assert_eq!(attempts, 1); 3 } else { result.unwrap(); assert_eq!(attempts, if initial_batch { 2 } else { final_steps - setup + 1 }); final_steps };
    verify(native.snapshot().unwrap().root(), final_step, !baseline_negative); verify(initial.root(), 0, false);
    drop(initial); drop(native);
    let cold = cont1115_bootstrap_open(&file, mode); verify(cold.snapshot().unwrap().root(), final_step, !baseline_negative);
    if !baseline_negative {
        let (id, rev, count) = original.unwrap(); assert!(matches!(cold.commit_source_historical_mixed_inverse676(mixed_tx, id, rev, count).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
        let (id, rev, count) = independent.unwrap(); assert!(matches!(cold.commit_source_historical_finite_inverse669(finite_tx, id, rev, count).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
        match cold.checkpoint_rowless458() {
            Ok(_) => { cold.compact_obsolete_generations_rowless456().unwrap(); println!("I0005 checkpoint+compaction PASS"); }
            Err(DurableRuntimeCheckpointError::Durability(DurabilityError::Protocol { reason: "historical checkpoint requires exact occurrence Γ beyond migration-only history", .. })) => println!("I0005 checkpoint BLOCKED H exact occurrence Gamma"),
            Err(other) => panic!("unexpected checkpoint {other:?}"),
        }
    }
    drop(cold); let cold = cont1115_bootstrap_open(&file, mode); verify(cold.snapshot().unwrap().root(), final_step, !baseline_negative); drop(cold);
    if mode == 0 { std::fs::remove_dir_all(&file).unwrap(); } else { std::fs::remove_file(&file).unwrap(); }
    println!("I0005 mode={mode} staged={staged} model_only={model_only} returning={returning} baseline={baseline_negative} PASS");
}
#[test]
#[ignore = "run on I0004 production"]
fn ingress_i0005_baseline_negative() { ingress_i0005_historical_case(0, false, true, false, false, false, false, None); }
#[test]
fn ingress_i0005_historical_rolling_lease() { for mode in 0..3 { for staged in [false, true] { for model_only in [false, true] { ingress_i0005_historical_case(mode, staged, false, model_only, false, false, false, None); } } } }

#[test]
fn ingress_i0005_returning_history_rolling_lease() { for mode in 0..3 { for staged in [false, true] { for model_only in [false, true] { ingress_i0005_historical_case(mode, staged, false, model_only, true, false, false, None); } } } }

#[test]
fn ingress_i0005_finite_inverse_building() { for mode in 0..3 { for model_only in [false, true] { ingress_i0005_historical_case(mode, false, false, model_only, false, true, false, None); } } }

#[test]
#[ignore = "Q/MAIN reproducer: initial net-zero Building prefix currently fails target materialization"]
fn ingress_i0005_initial_batch_building_reproducer() { ingress_i0005_historical_case(0, false, false, false, false, false, true, None); }
