fn cont1157_count_query(left: SemanticId, right: SemanticId, eq: SemanticId, grouped: bool) -> RelExpr {
    RelExpr::Group { input: Box::new(RelExpr::JoinEq {
        left: Box::new(RelExpr::Scan(left)), right: Box::new(RelExpr::Scan(right)),
        left_column: 0, right_column: 0, equivalence: eq,
    }), group_columns: if grouped { vec![0] } else { vec![] },
        group_equivalences: if grouped { vec![eq] } else { vec![] },
        aggregate: AggregateSpec::Count { result_equivalence: eq } }
}

fn cont1157_count_bundle(base: u64, values: &[i64]) -> (SemanticContext, SemanticRegistry, SemanticId, SemanticId, SemanticId, RuntimeRevisionBundle) {
    let (context, registry, left, right, eq) = two_relation_context();
    let mut state = kernel_model::DatabaseState::default();
    let mut physical = PhysicalStore::default();
    let mut layouts = BTreeMap::new();
    for relation in [left, right] {
        let rows = values.iter().map(|&n| vec![Value::I64(n)]).collect::<Vec<_>>();
        state.model.relations.insert(relation, rows.clone());
        physical.install(relation, LayoutBinding::RECOVERY_ROW_STORE, NativeRelation::row_store(rows)).unwrap();
        layouts.insert(relation, LayoutBinding::RECOVERY_ROW_STORE);
    }
    let revision = kernel_revision::Revision::build(RevisionId::new(base), &context, &registry, state).unwrap();
    let bundle = RuntimeRevisionBundle::build(revision, physical, layouts, &[], &registry).unwrap();
    (context, registry, left, right, eq, bundle)
}

fn cont1157_count_rows(capsule: &kernel_query::RelCausalCapsule, context: &SemanticContext, registry: &SemanticRegistry) -> Vec<kernel_query::Row> {
    let mut rows = capsule.observed_value683(context, registry).unwrap().into_rows();
    rows.sort_unstable_by_key(|row| match row[0] { Value::I64(n) => n, _ => panic!("I64 count") });
    rows
}

fn cont1157_count_live(mode: u64, staged: bool, grouped: bool) {
    let base = 2_157_000 + 100*mode + 10*u64::from(staged) + u64::from(grouped);
    let (context, registry, left, right, eq, bundle) = cont1157_count_bundle(base, &[7,7,8]);
    let dir = durable_test_dir(&format!("cont1157-count-{mode}-{staged}-{grouped}"));
    let file = if mode == 0 { dir.clone() } else { dir.with_extension("cfmd") };
    let storage = RuntimeStorageOptions::new(if mode == 0 { RuntimeDurabilityBackend::Directory } else { RuntimeDurabilityBackend::SingleFile }).with_encryption(cont1115_bootstrap_encryption(mode));
    let full = DurableRuntime::create_with_storage_options(bundle, &file, &registry, &storage).unwrap();
    full.checkpoint().unwrap();
    let native = full.into_rowless_authority().unwrap();
    let initial = native.snapshot().unwrap();
    let query = cont1157_count_query(left, right, eq, grouped);
    let observation = RuntimeRelationalCausalObservation::issue_source_native_count1157(1, &query, &initial, &registry).unwrap();
    let expected = if grouped { vec![vec![Value::I64(7),Value::I64(4)],vec![Value::I64(8),Value::I64(1)]] } else { vec![vec![Value::I64(5)]] };
    assert_eq!(cont1157_count_rows(&observation.capsule, &context, &registry), expected);
    assert!(observation.capsule.forest_source_route732().is_some_and(|(_,root,count,_,nodes)| root == 0 && count == 1 && nodes == 2));
    let observations = [observation.clone()];
    let mut target = context.clone(); target.schema = Schema::new(SchemaRevisionId::new(base+1));
    for (index, relation) in [left,right].into_iter().enumerate() {
        target.schema.define_relation_with_column_ids(context.schema.relation(relation).unwrap().clone(),vec![sid(base+5+index as u64)]).unwrap();
    }
    let program = kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],vec![
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite {target_relation:left, transform:RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(left)),column:0,value:Value::I64(7),equivalence:eq}}),
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite {target_relation:right, transform:RelExpr::Union{left:Box::new(RelExpr::Scan(right)),right:Box::new(RelExpr::Scan(right))}}),
    ]);
    let complement = DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule { source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+2)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+3)),encoding_version:1,complement:Value::Unit },kernel_lens::ComplementRetention::Forever);
    let edit = |relation, n| RelationDelta { inserted:vec![vec![Value::I64(n)]],removed:vec![],result_type:RelExpr::Scan(relation).typecheck(&context,&registry).unwrap() };
    let first = edit(right,99); let second = edit(left,8); let third = edit(left,101);
    let first_edits = [cont1154_edit(right,&first)]; let second_edits = [cont1154_edit(left,&second)]; let third_edits = [cont1154_edit(left,&third)];
    let model = DurableModelDelta::default();
    let request = RowlessMixedRevisionTransitionRequest465 {source_revision:initial.revision_id(),source_semantic_revision:context.revision(),target_revision:RevisionId::new(base+1),mutations:&second_edits,model_delta:&model,client_guard_digest:None,guard_observation:None,relational_observations:&observations,source_handle_transport:Some(crate::runtime_impl::SourceHandleTransport508{formation:&initial,coordinates:&[]})};
    let tx1 = ClientTransactionId::new(u128::from(base+21)); let tx2 = ClientTransactionId::new(u128::from(base+22));
    let mut attempts = 0;
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+40)),&context,&program,&complement,5,staged,|attempt,_| {
        attempts += 1;
        let before = native.test_lease_remaining1098().unwrap();
        if attempt == 0 {
            assert_eq!(native.test_lease_building_i0005(),Some(!staged));
            assert!(matches!(native.commit_current_schema_intent_guarded432(tx1,initial.revision_id(),context.revision(),&first_edits,&model,None,None,&observations).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
            let after = native.test_lease_remaining1098().expect("native factor must retain lease");
            assert_eq!(after.0,before.0-1);assert!(after.2<before.2&&after.3<before.3);
            println!("CONT1157_CHARGE head bytes={} work={}",before.2-after.2,before.3-after.3);
            assert!(matches!(native.commit_current_schema_intent_guarded432(tx1,initial.revision_id(),context.revision(),&first_edits,&model,None,None,&observations).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));
            assert_eq!(native.test_lease_remaining1098(),Some(after));
        } else if attempt == 1 {
            assert!(matches!(native.commit_mixed_revision_source_issued465(tx2,&request).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
            let after = native.test_lease_remaining1098().expect("native stale factor must retain lease");
            assert_eq!(after.0,before.0-1);assert!(after.2<before.2&&after.3<before.3);
            println!("CONT1157_CHARGE stale bytes={} work={}",before.2-after.2,before.3-after.3);
            assert!(matches!(native.commit_mixed_revision_source_issued465(tx2,&request).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));
            assert_eq!(native.test_lease_remaining1098(),Some(after));
        } else {
            let bad = RowlessMixedRevisionTransitionRequest465 {mutations:&third_edits,..request};
            assert!(matches!(native.commit_mixed_revision_source_issued465(ClientTransactionId::new(u128::from(base+23)),&bad),Err(DurableRuntimeCommitError::GuardDependencyConflict(_))));
            assert_eq!(native.test_lease_remaining1098(),Some(before));
        }
    }).unwrap();
    assert_eq!(attempts,3);
    let head = native.snapshot().unwrap();
    assert_eq!(head.source_semantic_context460(),&target);
    let final_left = head.physical_direct_root().relation(left).unwrap().ordered().unwrap();
    let final_right = head.physical_direct_root().relation(right).unwrap().ordered().unwrap();
    assert_eq!(final_left.iter().map(|(_,row)|row.clone()).collect::<Vec<_>>(),vec![vec![Value::I64(7)];2]);
    assert_eq!(final_right.len(),8);
    drop(head);drop(native);
    let cold = cont1115_bootstrap_open(&file,mode);
    let head = cold.snapshot().unwrap();
    assert_eq!(head.physical_direct_root().relation(left).unwrap().ordered().unwrap(),final_left);
    assert_eq!(head.physical_direct_root().relation(right).unwrap().ordered().unwrap(),final_right);
    assert!(matches!(cold.commit_mixed_revision_source_issued465(tx2,&request).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));
    cold.cont691_certify_cold_observations().unwrap();
    drop(head);drop(cold);drop(initial);
    if mode==0 {std::fs::remove_dir_all(file).unwrap();} else {std::fs::remove_file(file).unwrap();}
    println!("CONT1157_NATIVE_COUNT mode={mode} staged={staged} grouped={grouped} PASS");
}

#[test]
fn cont1157_native_count_rolling_lease_matrix() {
    for mode in 0..3 { for staged in [false,true] { for grouped in [false,true] { cont1157_count_live(mode,staged,grouped); } } }
}

#[test]
fn cont1157_native_count_n4096() {
    let base = 2_157_900;
    let values = (0..4096).map(|n| if n%2==0 {7} else {8}).collect::<Vec<_>>();
    let (context,registry,left,right,eq,bundle) = cont1157_count_bundle(base,&values);
    let dir = durable_test_dir("cont1157-n4096");
    let full = DurableRuntime::create(bundle,&dir,&registry).unwrap();full.checkpoint().unwrap();
    let native = full.into_rowless_authority().unwrap();let initial = native.snapshot().unwrap();
    let query = cont1157_count_query(left,right,eq,true);
    let before = cfmd_allocator::HistoryScratchAllocation::snapshot();let start = std::time::Instant::now();
    let observation = RuntimeRelationalCausalObservation::issue_source_native_count1157(1,&query,&initial,&registry).unwrap();
    let issuance = start.elapsed(); let after = cfmd_allocator::HistoryScratchAllocation::snapshot();
    let expected = vec![vec![Value::I64(7),Value::I64(4_194_304)],vec![Value::I64(8),Value::I64(4_194_304)]];
    assert_eq!(cont1157_count_rows(&observation.capsule,&context,&registry),expected);
    assert!(observation.capsule.forest_source_route732().is_some_and(|(_,_,_,_,nodes)|nodes==2));
    let mut foreign = kernel_model::FiniteModel::default();
    foreign.relations.insert(left,values.iter().map(|&n|vec![Value::I64(n)]).collect::<Vec<_>>());
    foreign.relations.insert(right,values.iter().map(|&n|vec![Value::I64(n)]).chain(std::iter::once(vec![Value::I64(99)])).collect::<Vec<_>>());
    let (mut foreign_forest,_) = kernel_query::RelObservationForest::build_with_stats_source(std::slice::from_ref(&query),&foreign,&context,&registry).unwrap();
    foreign_forest.bind_revision(initial.revision_id()).unwrap();
    let mut forged = observation.clone();forged.capsule = kernel_query::RelCausalCapsule::capture_forest_root(Arc::new(foreign_forest),0).unwrap();
    assert_eq!(cont1157_count_rows(&forged.capsule,&context,&registry),expected);
    let delta = RelationDelta {inserted:vec![vec![Value::I64(99)]],removed:vec![],result_type:RelExpr::Scan(right).typecheck(&context,&registry).unwrap()};
    let edits=[cont1154_edit(right,&delta)];let model=DurableModelDelta::default();let tx=ClientTransactionId::new(u128::from(base+1));
    assert!(native.commit_current_schema_intent_guarded432(tx,initial.revision_id(),context.revision(),&edits,&model,None,None,&[forged]).is_err());
    assert_eq!(native.snapshot().unwrap().revision_id(),initial.revision_id());
    let start=std::time::Instant::now();native.commit_current_schema_intent_guarded432(tx,initial.revision_id(),context.revision(),&edits,&model,None,None,&[observation.clone()]).unwrap();let committed=start.elapsed();
    let head=native.snapshot().unwrap();let final_rows=head.physical_direct_root().relation(right).unwrap().ordered().unwrap();
    assert_eq!(final_rows.len(),4097);assert_eq!(&final_rows[4096].1,&vec![Value::I64(99)]);
    let original=initial.physical_direct_root().relation(right).unwrap().ordered().unwrap();assert_eq!(&final_rows[..4096],original.as_slice());
    let recovered=head.root().cont664_relational_capsule_at(RevisionId::new(base+1),1).unwrap();assert!(observation.capsule.certifies_exact_shared_continuation691(&recovered,&registry));
    drop(head);drop(initial);drop(native);
    let cold=DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&dir).unwrap();cold.cont691_certify_cold_observations().unwrap();
    let head=cold.snapshot().unwrap();assert_eq!(head.physical_direct_root().relation(right).unwrap().ordered().unwrap(),final_rows);
    let recovered=head.root().cont664_relational_capsule_at(RevisionId::new(base+1),1).unwrap();assert!(observation.capsule.certifies_exact_shared_continuation691(&recovered,&registry));
    drop(head);drop(cold);std::fs::remove_dir_all(dir).unwrap();
    println!("CONT1157_N4096 mass=8388608 groups=2 issuance_ms={:.3} commit_ms={:.3} scratch_requested={} scratch_live_before={} scratch_live_after={} PASS",issuance.as_secs_f64()*1000.,committed.as_secs_f64()*1000.,after.requested_bytes-before.requested_bytes,before.live_bytes,after.live_bytes);
}

#[cfg(target_os="linux")]
fn cont1157_crash_commit(native: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>, grouped: bool,
    tx: ClientTransactionId, original: Option<&RuntimeRelationalCausalObservation>) -> DurableRuntimeCommitOutcome {
    let (context, registry, left, right, eq) = two_relation_context();
    let source = native.snapshot().unwrap();
    let issued;
    let observation = if let Some(original) = original { original } else {
        issued = RuntimeRelationalCausalObservation::issue_source_native_count1157(1,&cont1157_count_query(left,right,eq,grouped),&source,&registry).unwrap();
        &issued
    };
    let delta = RelationDelta { inserted: vec![vec![Value::I64(99)]], removed: vec![], result_type: RelExpr::Scan(right).typecheck(&context,&registry).unwrap() };
    native.commit_current_schema_intent_guarded432(tx,observation.observed_revision,context.revision(),&[cont1154_edit(right,&delta)],&DurableModelDelta::default(),None,None,std::slice::from_ref(observation)).unwrap()
}

#[test]
#[cfg(target_os="linux")]
fn cont1157_native_count_crash_worker() {
    let Some(file) = std::env::var_os("CFMD_CONT1157_FILE") else { return; };
    let mode = std::env::var("CFMD_CONT1157_MODE").unwrap().parse::<u64>().unwrap();
    let grouped = std::env::var("CFMD_CONT1157_GROUPED").unwrap()=="1";
    let tx = ClientTransactionId::new(std::env::var("CFMD_CONT1154_CRASH_TX").unwrap().parse::<u128>().unwrap());
    let native = cont1115_bootstrap_open(std::path::Path::new(&file),mode);
    let _ = cont1157_crash_commit(&native,grouped,tx,None);
    panic!("missed native COUNT crash boundary");
}

#[test]
#[cfg(target_os="linux")]
fn cont1157_native_count_crash_matrix() {
    for mode in 0..3u64 { for grouped in [false,true] { for point in ["before_prepare","after_prepare","after_commit"] {
        let base = 2_157_500 + 10*mode + u64::from(grouped);
        let (_,registry,left,right,eq,bundle) = cont1157_count_bundle(base,&[7,7,8]);
        let dir = durable_test_dir(&format!("cont1157-crash-{mode}-{grouped}-{point}"));
        let file = if mode==0 { dir.join("db") } else { dir.join("db.cfmd") };
        let marker = dir.join("marker");
        let storage=RuntimeStorageOptions::new(if mode==0 { RuntimeDurabilityBackend::Directory } else { RuntimeDurabilityBackend::SingleFile }).with_encryption(cont1115_bootstrap_encryption(mode));
        let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();
        let native=full.into_rowless_authority().unwrap();let initial=native.snapshot().unwrap();
        let observation=RuntimeRelationalCausalObservation::issue_source_native_count1157(1,&cont1157_count_query(left,right,eq,grouped),&initial,&registry).unwrap();
        let original_rows=initial.physical_direct_root().relation(right).unwrap().ordered().unwrap();
        drop(initial);drop(native);
        let tx=ClientTransactionId::new(u128::from(base+1));
        let child=std::process::Command::new(std::env::current_exe().unwrap()).arg("--exact").arg("tests::cont1157_native_count_crash_worker").arg("--nocapture")
            .env("CFMD_CONT1157_FILE",&file).env("CFMD_CONT1157_MODE",mode.to_string()).env("CFMD_CONT1157_GROUPED",if grouped {"1"}else{"0"})
            .env("CFMD_CONT1154_CRASH_TX",tx.raw().to_string()).env("CFMD_CONT1152_RELATION_ONLY","1").env("CFMD_CONT1118_MIXED_FAULT",point).env("CFMD_CONT1118_MIXED_MARKER",&marker).spawn().unwrap();
        cont1152_wait_kill(child,&marker,point);
        let cold=cont1115_bootstrap_open(&file,mode);
        assert_eq!(cold.snapshot().unwrap().revision_id(),RevisionId::new(base+u64::from(point=="after_commit")));
        let outcome=cont1157_crash_commit(&cold,grouped,tx,Some(&observation));
        assert_eq!(matches!(outcome,DurableRuntimeCommitOutcome::AlreadyCommitted{..}),point=="after_commit");
        assert!(matches!(cont1157_crash_commit(&cold,grouped,tx,Some(&observation)),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));
        cold.cont691_certify_cold_observations().unwrap();let head=cold.snapshot().unwrap();
        let rows=head.physical_direct_root().relation(right).unwrap().ordered().unwrap();assert_eq!(&rows[..3],original_rows.as_slice());assert_eq!(rows.len(),4);assert_eq!(rows[3].1,vec![Value::I64(99)]);
        drop(head);drop(cold);let cold=cont1115_bootstrap_open(&file,mode);cold.cont691_certify_cold_observations().unwrap();assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(right).unwrap().ordered().unwrap(),rows);drop(cold);
        std::fs::remove_dir_all(dir).unwrap();println!("CONT1157_CRASH mode={mode} grouped={grouped} point={point} PASS");
    } } }
}
