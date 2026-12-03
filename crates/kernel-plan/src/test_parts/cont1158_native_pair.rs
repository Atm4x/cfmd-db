fn cont1158_check_pair(observations: &[RuntimeRelationalCausalObservation;2], context: &SemanticContext, registry: &SemanticRegistry, grouped_first: bool, total:i64, seven:i64, eight:i64) {
    let a = observations[0].capsule.forest_source_route732().unwrap();
    let b = observations[1].capsule.forest_source_route732().unwrap();
    assert_eq!(a.0,b.0);
    assert_eq!((a.1,b.1,a.2,b.2,a.4,b.4),(0,1,2,2,3,3));
    for (root, obs) in observations.iter().enumerate() {
        let grouped = if root == 0 { grouped_first } else { !grouped_first };
        let expected = if grouped { vec![vec![Value::I64(7),Value::I64(seven)],vec![Value::I64(8),Value::I64(eight)]] } else { vec![vec![Value::I64(total)]] };
        assert_eq!(cont1157_count_rows(&obs.capsule,context,registry),expected);
    }
}

fn cont1158_check_recovered(head: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>, commit:RevisionId, original:&[RuntimeRelationalCausalObservation;2], registry:&SemanticRegistry) {
    let capsules = [1,2].map(|id| head.root().cont664_relational_capsule_at(commit,id).unwrap());
    let routes = capsules.each_ref().map(|c|c.forest_source_route732().unwrap());
    assert_eq!(routes[0].0,routes[1].0,"one recovered owner for both roots");
    for (root,capsule) in capsules.iter().enumerate() {
        assert!(original[root].capsule.certifies_exact_shared_continuation691(capsule,registry));
    }
}

#[test]
fn cont1158_native_pair_n4096() {
    let base=2_158_900;
    let values=(0..4096).map(|n|if n%2==0 {7} else {8}).collect::<Vec<_>>();
    let (context,registry,left,right,eq,bundle)=cont1157_count_bundle(base,&values);
    let dir=durable_test_dir("cont1158-pair-n4096");
    let full=DurableRuntime::create(bundle,&dir,&registry).unwrap();full.checkpoint().unwrap();
    let native=full.into_rowless_authority().unwrap();let initial=native.snapshot().unwrap();
    let queries=[cont1157_count_query(left,right,eq,false),cont1157_count_query(left,right,eq,true)];
    let before=cfmd_allocator::HistoryScratchAllocation::snapshot();let start=std::time::Instant::now();
    let pair=RuntimeRelationalCausalObservation::issue_source_native_count_pair1158([1,2],&queries,&initial,&registry).unwrap();
    let issued=start.elapsed();let after=cfmd_allocator::HistoryScratchAllocation::snapshot();
    cont1158_check_pair(&pair,&context,&registry,false,8_388_608,4_194_304,4_194_304);
    assert!(RuntimeRelationalCausalObservation::issue_source_native_count_pair1158([2,1],&queries,&initial,&registry).is_err());
    assert!(RuntimeRelationalCausalObservation::issue_source_native_count_pair1158([1,2],&[queries[0].clone(),queries[0].clone()],&initial,&registry).is_err());
    let delta=RelationDelta{inserted:vec![vec![Value::I64(99)]],removed:vec![],result_type:RelExpr::Scan(right).typecheck(&context,&registry).unwrap()};
    let edits=[cont1154_edit(right,&delta)];let model=DurableModelDelta::default();let tx=ClientTransactionId::new(u128::from(base+1));
    let commit=|observations:&[RuntimeRelationalCausalObservation]|native.commit_current_schema_intent_guarded432(tx,initial.revision_id(),context.revision(),&edits,&model,None,None,observations);
    assert!(commit(&pair[..1]).is_err(),"missing root");
    let separate=RuntimeRelationalCausalObservation::issue_source_native_count_pair1158([1,2],&queries,&initial,&registry).unwrap();
    let split=[pair[0].clone(),separate[1].clone()];assert!(commit(&split).is_err(),"independently issued owners cannot be spliced");
    let mut foreign=kernel_model::FiniteModel::default();
    foreign.relations.insert(left,values.iter().map(|&n|vec![Value::I64(n)]).collect());
    foreign.relations.insert(right,values.iter().map(|&n|vec![Value::I64(n)]).chain(std::iter::once(vec![Value::I64(99)])).collect());
    let (mut forest,_)=kernel_query::RelObservationForest::build_with_stats_source(&queries,&foreign,&context,&registry).unwrap();forest.bind_revision(initial.revision_id()).unwrap();
    let forest=Arc::new(forest);let mut forged=pair.clone();
    for root in 0..2 {forged[root].capsule=kernel_query::RelCausalCapsule::capture_forest_root(Arc::clone(&forest),root).unwrap();}
    cont1158_check_pair(&forged,&context,&registry,false,8_388_608,4_194_304,4_194_304);
    assert!(commit(&forged).is_err(),"equal outputs with altered input support");
    assert_eq!(native.snapshot().unwrap().revision_id(),initial.revision_id());
    let start=std::time::Instant::now();commit(&pair).unwrap();let committed=start.elapsed();
    let head=native.snapshot().unwrap();cont1158_check_recovered(&head,RevisionId::new(base+1),&pair,&registry);
    let before_rows=initial.physical_direct_root().relation(right).unwrap().ordered().unwrap();
    let after_rows=head.physical_direct_root().relation(right).unwrap().ordered().unwrap();assert_eq!(&after_rows[..4096],before_rows.as_slice());assert_eq!(after_rows.len(),4097);
    drop(head);drop(initial);drop(native);
    let cold=DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&dir).unwrap();cold.cont691_certify_cold_observations().unwrap();
    let head=cold.snapshot().unwrap();cont1158_check_recovered(&head,RevisionId::new(base+1),&pair,&registry);
    assert_eq!(head.physical_direct_root().relation(right).unwrap().ordered().unwrap(),after_rows);
    drop(head);drop(cold);std::fs::remove_dir_all(dir).unwrap();
    println!("CONT1158_N4096 mass=8388608 roots=2 issuance_ms={:.3} commit_ms={:.3} scratch_requested={} scratch_live_before={} scratch_live_after={} PASS",issued.as_secs_f64()*1000.,committed.as_secs_f64()*1000.,after.requested_bytes-before.requested_bytes,before.live_bytes,after.live_bytes);
}

fn cont1158_pair_live(mode: u64, staged: bool, grouped: bool) {
    let base = 2_158_000 + 100*mode + 10*u64::from(staged) + u64::from(grouped);
    let (context, registry, left, right, eq, bundle) = cont1157_count_bundle(base, &[7,7,8]);
    let dir = durable_test_dir(&format!("cont1158-pair-{mode}-{staged}-{grouped}"));
    let file = if mode == 0 { dir.clone() } else { dir.with_extension("cfmd") };
    let storage = RuntimeStorageOptions::new(if mode == 0 { RuntimeDurabilityBackend::Directory } else { RuntimeDurabilityBackend::SingleFile }).with_encryption(cont1115_bootstrap_encryption(mode));
    let full = DurableRuntime::create_with_storage_options(bundle, &file, &registry, &storage).unwrap();
    full.checkpoint().unwrap();
    let native = full.into_rowless_authority().unwrap();
    let initial = native.snapshot().unwrap();
    let queries = [cont1157_count_query(left,right,eq,grouped),cont1157_count_query(left,right,eq,!grouped)];
    let observations = RuntimeRelationalCausalObservation::issue_source_native_count_pair1158([1,2],&queries,&initial,&registry).unwrap();
    cont1158_check_pair(&observations, &context, &registry, grouped, 5, 4, 1);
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
            println!("CONT1158_CHARGE head bytes={} work={}",before.2-after.2,before.3-after.3);
            assert!(matches!(native.commit_current_schema_intent_guarded432(tx1,initial.revision_id(),context.revision(),&first_edits,&model,None,None,&observations).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));
            assert_eq!(native.test_lease_remaining1098(),Some(after));
        } else if attempt == 1 {
            assert!(matches!(native.commit_mixed_revision_source_issued465(tx2,&request).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
            let after = native.test_lease_remaining1098().expect("native stale factor must retain lease");
            assert_eq!(after.0,before.0-1);assert!(after.2<before.2&&after.3<before.3);
            println!("CONT1158_CHARGE stale bytes={} work={}",before.2-after.2,before.3-after.3);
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
    println!("CONT1158_NATIVE_PAIR mode={mode} staged={staged} grouped={grouped} PASS");
}

#[test]
fn cont1158_native_pair_rolling_lease_matrix() {
    for mode in 0..3 { for staged in [false,true] { for grouped in [false,true] { cont1158_pair_live(mode,staged,grouped); } } }
}

#[cfg(target_os="linux")]
fn cont1158_pair_crash_commit(native: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>, grouped: bool,
    tx: ClientTransactionId, original: Option<&[RuntimeRelationalCausalObservation;2]>) -> DurableRuntimeCommitOutcome {
    let (context, registry, left, right, eq) = two_relation_context();
    let source = native.snapshot().unwrap();
    let issued;
    let observation = if let Some(original) = original { original } else {
        issued = RuntimeRelationalCausalObservation::issue_source_native_count_pair1158([1,2],&[cont1157_count_query(left,right,eq,grouped),cont1157_count_query(left,right,eq,!grouped)],&source,&registry).unwrap();
        &issued
    };
    let delta = RelationDelta { inserted: vec![vec![Value::I64(99)]], removed: vec![], result_type: RelExpr::Scan(right).typecheck(&context,&registry).unwrap() };
    native.commit_current_schema_intent_guarded432(tx,observation[0].observed_revision,context.revision(),&[cont1154_edit(right,&delta)],&DurableModelDelta::default(),None,None,observation).unwrap()
}

#[test]
#[cfg(target_os="linux")]
fn cont1158_native_pair_crash_worker() {
    let Some(file) = std::env::var_os("CFMD_CONT1158_FILE") else { return; };
    let mode = std::env::var("CFMD_CONT1158_MODE").unwrap().parse::<u64>().unwrap();
    let grouped = std::env::var("CFMD_CONT1158_GROUPED").unwrap()=="1";
    let tx = ClientTransactionId::new(std::env::var("CFMD_CONT1154_CRASH_TX").unwrap().parse::<u128>().unwrap());
    let native = cont1115_bootstrap_open(std::path::Path::new(&file),mode);
    let _ = cont1158_pair_crash_commit(&native,grouped,tx,None);
    panic!("missed native COUNT crash boundary");
}

#[test]
#[cfg(target_os="linux")]
fn cont1158_native_pair_crash_matrix() {
    for mode in 0..3u64 { for grouped in [false,true] { for point in ["before_prepare","after_prepare","after_commit"] {
        let base = 2_158_500 + 10*mode + u64::from(grouped);
        let (_,registry,left,right,eq,bundle) = cont1157_count_bundle(base,&[7,7,8]);
        let dir = durable_test_dir(&format!("cont1158-crash-{mode}-{grouped}-{point}"));
        let file = if mode==0 { dir.join("db") } else { dir.join("db.cfmd") };
        let marker = dir.join("marker");
        let storage=RuntimeStorageOptions::new(if mode==0 { RuntimeDurabilityBackend::Directory } else { RuntimeDurabilityBackend::SingleFile }).with_encryption(cont1115_bootstrap_encryption(mode));
        let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();
        let native=full.into_rowless_authority().unwrap();let initial=native.snapshot().unwrap();
        let observation=RuntimeRelationalCausalObservation::issue_source_native_count_pair1158([1,2],&[cont1157_count_query(left,right,eq,grouped),cont1157_count_query(left,right,eq,!grouped)],&initial,&registry).unwrap();
        let original_rows=initial.physical_direct_root().relation(right).unwrap().ordered().unwrap();
        drop(initial);drop(native);
        let tx=ClientTransactionId::new(u128::from(base+1));
        let child=std::process::Command::new(std::env::current_exe().unwrap()).arg("--exact").arg("tests::cont1158_native_pair_crash_worker").arg("--nocapture")
            .env("CFMD_CONT1158_FILE",&file).env("CFMD_CONT1158_MODE",mode.to_string()).env("CFMD_CONT1158_GROUPED",if grouped {"1"}else{"0"})
            .env("CFMD_CONT1154_CRASH_TX",tx.raw().to_string()).env("CFMD_CONT1152_RELATION_ONLY","1").env("CFMD_CONT1118_MIXED_FAULT",point).env("CFMD_CONT1118_MIXED_MARKER",&marker).spawn().unwrap();
        cont1152_wait_kill(child,&marker,point);
        let cold=cont1115_bootstrap_open(&file,mode);
        assert_eq!(cold.snapshot().unwrap().revision_id(),RevisionId::new(base+u64::from(point=="after_commit")));
        let outcome=cont1158_pair_crash_commit(&cold,grouped,tx,Some(&observation));
        assert_eq!(matches!(outcome,DurableRuntimeCommitOutcome::AlreadyCommitted{..}),point=="after_commit");
        assert!(matches!(cont1158_pair_crash_commit(&cold,grouped,tx,Some(&observation)),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));
        cold.cont691_certify_cold_observations().unwrap();let head=cold.snapshot().unwrap();
        cont1158_check_recovered(&head,RevisionId::new(base+1),&observation,&registry);
        let rows=head.physical_direct_root().relation(right).unwrap().ordered().unwrap();assert_eq!(&rows[..3],original_rows.as_slice());assert_eq!(rows.len(),4);assert_eq!(rows[3].1,vec![Value::I64(99)]);
        drop(head);drop(cold);let cold=cont1115_bootstrap_open(&file,mode);cold.cont691_certify_cold_observations().unwrap();assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(right).unwrap().ordered().unwrap(),rows);drop(cold);
        std::fs::remove_dir_all(dir).unwrap();println!("CONT1158_CRASH mode={mode} grouped={grouped} point={point} PASS");
    } } }
}
#[test]
fn cont1158_fifo_erasure_runtime_matrix() {
    use crate::SourceIssuedFiniteRelationEdit657;
    for mode in 0..3u64 {
        let base=2_158_600+mode*100;
        let (context,registry,left,right,eq)=two_relation_context();
        let id=MaterializationId::new(u128::from(base+1));
        let query=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(left)),right:Box::new(RelExpr::Scan(right)),left_column:0,right_column:0,equivalence:eq};
        let row=vec![Value::I64(7)];
        let mut model=kernel_model::FiniteModel::default();
        let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
        for (relation,count) in [(left,1),(right,4096)] {
            let rows=vec![row.clone();count];model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);
        }
        let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
        let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec{id,query}],&registry).unwrap();
        let dir=durable_test_dir(&format!("cont1158-erasure-{mode}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};
        let options=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
        let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&options).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
        let snapshot=native.snapshot().unwrap();
        let coordinates=|head:&RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>|{
            let RuntimeMaterializationState::DeferredPhysicalObservation(v)=head.materialization(id).unwrap()else{panic!("uniform owner required")};
            (v.test_key_product_coordinates1127(4096).unwrap(),v.test_join_runs1126().unwrap())
        };
        let (before,stats)=coordinates(&snapshot);assert_eq!(stats.1,4096);assert_eq!(before.len(),4096);
        let right_handles=snapshot.physical_direct_root().relation(right).unwrap().occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>();
        assert_eq!(before.iter().map(|(h,_)|h[1]).collect::<Vec<_>>(),right_handles);
        let commit=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,handles:&[kernel_types::StableRowHandle],tx:u64| {
            let rev=rt.snapshot().unwrap().revision_id();
            let edit=SourceIssuedFiniteRelationEdit657{relation:right,removed:handles.iter().map(|h|(*h,row.clone())).collect(),updated:vec![],created:vec![]};
            let effect=rt.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[edit]).unwrap();
            let DurableRuntimeCommitOutcome::Committed(receipt)=rt.commit_source_issued_finite655(ClientTransactionId::new(u128::from(tx)),&effect).unwrap()else{panic!("expected commit")};
            let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("expected native delta")};
            let mut retired=0;assert!(delta.visit_weighted_rows(id,true,|n,_|retired+=n));assert_eq!(retired,handles.len() as u64);
        };
        commit(&native,&right_handles[2048..],base+10);
        let (after,retained)=coordinates(&native.snapshot().unwrap());
        assert_eq!(after,before[2048..]);assert_eq!(retained.1,2048);assert_eq!(retained.3,stats.3);assert_eq!(stats.2-retained.2,2048*16);
        assert_eq!(coordinates(&snapshot),(before.clone(),stats));drop(snapshot);drop(native);
        let cold=cont1115_bootstrap_open(&file,mode);assert_eq!(coordinates(&cold.snapshot().unwrap()),(after.clone(),retained));
        cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);
        let cold=cont1115_bootstrap_open(&file,mode);assert_eq!(coordinates(&cold.snapshot().unwrap()),(after,retained));
        commit(&cold,&right_handles[..2048],base+11);let (empty,final_stats)=coordinates(&cold.snapshot().unwrap());assert!(empty.is_empty());assert_eq!((final_stats.1,final_stats.3),(0,stats.3));assert_eq!(final_stats.2,120);drop(cold);
        let cold=cont1115_bootstrap_open(&file,mode);assert_eq!(coordinates(&cold.snapshot().unwrap()),(vec![],final_stats));cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);
        let cold=cont1115_bootstrap_open(&file,mode);assert_eq!(coordinates(&cold.snapshot().unwrap()),(vec![],final_stats));drop(cold);
        if mode==0{std::fs::remove_dir_all(&file).unwrap()}else{std::fs::remove_file(&file).unwrap()};
        println!("CONT1158_ERASURE_RUNTIME mode={mode} initial={} retained={} empty={} old_snapshot_exact=1 surviving=2048 PASS",stats.2,retained.2,final_stats.2);
    }
}
