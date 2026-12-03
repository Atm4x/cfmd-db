fn cont1159_mixed_bundle(base:u64, count:usize, group_column:usize) -> (SemanticContext,SemanticRegistry,[SemanticId;3],[RelExpr;2],RuntimeRevisionBundle) {
    cont1159_mixed_bundle_with_materialization1163(base,count,group_column,false)
}

fn cont1159_mixed_bundle_with_materialization1163(base:u64,count:usize,group_column:usize,materialized:bool) -> (SemanticContext,SemanticRegistry,[SemanticId;3],[RelExpr;2],RuntimeRevisionBundle) {
    let relations=[sid(base+10),sid(base+11),sid(base+12)];let eq=sid(base+1);let f64_eq=sid(base+2);
    let mut registry=SemanticRegistry::default();let mut environment=SemanticEnvironment::new(SemanticEnvId::new(base));
    environment.pin_module(eq,registry.install_equivalence(EquivalenceModule::I64Exact));
    environment.pin_module(f64_eq,registry.install_equivalence(EquivalenceModule::F64Bitwise));
    let mut schema=Schema::new(SchemaRevisionId::new(base));
    for (i,relation) in relations.iter().enumerate() {
        schema.define_relation(RelationDef{id:*relation,columns:if i==0{vec![TypeExpr::Scalar(ScalarType::I64),TypeExpr::Scalar(ScalarType::I64),TypeExpr::Scalar(ScalarType::F64)]}else{vec![TypeExpr::Scalar(ScalarType::I64);2]},
            semantics:RelationSemantics::Bag{column_equivalences:if i==0{vec![eq,eq,f64_eq]}else{vec![eq,eq]}}}).unwrap();
    }
    let context=SemanticContext{schema,environment};let mut state=kernel_model::DatabaseState::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    let rows=[(0..count).map(|i|vec![Value::I64(100+(i%2)as i64),Value::I64(10+(i%2)as i64),Value::F64Bits((if i%4<2{1.5_f64}else{-0.5_f64}).to_bits())]).collect::<Vec<_>>(),
        (0..count).map(|i|vec![Value::I64(10+(i%2)as i64),Value::I64(20+(i%2)as i64)]).collect(),
        (0..count).map(|i|vec![Value::I64(20+(i%2)as i64),Value::I64(30+(i%3)as i64)]).collect()];
    for (relation,rows) in relations.into_iter().zip(rows){state.model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,state).unwrap();
    let specs = if materialized { vec![RuntimeMaterializationSpec { id:MaterializationId::new(u128::from(base+80)), query:RelExpr::JoinEq { left:Box::new(RelExpr::Scan(relations[1])),right:Box::new(RelExpr::Scan(relations[2])),left_column:1,right_column:0,equivalence:eq } }] } else { Vec::new() };
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let joined=RelExpr::JoinEq{left:Box::new(RelExpr::JoinEq{left:Box::new(RelExpr::Scan(relations[0])),right:Box::new(RelExpr::Scan(relations[1])),left_column:1,right_column:0,equivalence:eq}),right:Box::new(RelExpr::Scan(relations[2])),left_column:4,right_column:0,equivalence:eq};
    let roots=[RelExpr::Group{input:Box::new(joined.clone()),group_columns:vec![group_column],group_equivalences:vec![eq],aggregate:AggregateSpec::Count{result_equivalence:eq}},RelExpr::Group{input:Box::new(joined),group_columns:vec![group_column],group_equivalences:vec![eq],aggregate:AggregateSpec::ExactF64Sum{value_column:2,result_equivalence:f64_eq}}];
    (context,registry,relations,roots,bundle)
}

fn cont1159_check_mixed(pair:&[RuntimeRelationalCausalObservation;2],context:&SemanticContext,registry:&SemanticRegistry,count:i64,sum:f64,key:i64){
    let routes=pair.each_ref().map(|p|p.capsule.forest_source_route732().unwrap());assert_eq!(routes[0].0,routes[1].0);assert_eq!((routes[0].1,routes[1].1,routes[0].2,routes[0].4),(0,1,2,3));
    assert_eq!(cont1157_count_rows(&pair[0].capsule,context,registry),vec![vec![Value::I64(key),Value::I64(count)],vec![Value::I64(key+1),Value::I64(count)]]);
    assert_eq!(cont1157_count_rows(&pair[1].capsule,context,registry),vec![vec![Value::I64(key),Value::F64Bits(sum.to_bits())],vec![Value::I64(key+1),Value::F64Bits(sum.to_bits())]]);
}

fn cont1159_native_mixed_case(mode:u64,n:usize,group_column:usize){
    let base=2_159_000+mode*100+group_column as u64;
    let (context,registry,relations,roots,bundle)=cont1159_mixed_bundle(base,n,group_column);
    let dir=durable_test_dir(&format!("cont1159-native-mixed-{mode}-{n}-{group_column}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();let initial=native.snapshot().unwrap();
    let census_before=cfmd_allocator::KernelAllocationCensus::snapshot();let start=std::time::Instant::now();let pair=RuntimeRelationalCausalObservation::issue_source_native_mixed1159([1,2],&roots,&initial,&registry).unwrap();let issuance=start.elapsed();let census_after=cfmd_allocator::KernelAllocationCensus::snapshot();
    let mass=(n as i64/2).pow(3);cont1159_check_mixed(&pair,&context,&registry,mass,mass as f64*0.5,if group_column==4{20}else{10});
    assert!(RuntimeRelationalCausalObservation::issue_source_native_mixed1159([2,1],&roots,&initial,&registry).is_err());
    assert!(RuntimeRelationalCausalObservation::issue_source_native_mixed1159([1,2],&[roots[1].clone(),roots[0].clone()],&initial,&registry).is_err());
    let relation=relations[2];let delta=RelationDelta{inserted:vec![vec![Value::I64(999),Value::I64(999)]],removed:vec![],result_type:RelExpr::Scan(relation).typecheck(&context,&registry).unwrap()};
    let edits=[cont1154_edit(relation,&delta)];let model=DurableModelDelta::default();let tx=ClientTransactionId::new(u128::from(base+1));
    let commit=|observations:&[RuntimeRelationalCausalObservation]|native.commit_current_schema_intent_guarded432(tx,initial.revision_id(),context.revision(),&edits,&model,None,None,observations);
    assert!(commit(&pair[..1]).is_err());let separate=RuntimeRelationalCausalObservation::issue_source_native_mixed1159([1,2],&roots,&initial,&registry).unwrap();assert!(commit(&[pair[0].clone(),separate[1].clone()]).is_err());
    let mut bad=pair.clone();bad[0].mixed_count_sum_proof707.as_mut().unwrap().receipt.operator_chain[0]^=1;assert!(commit(&bad).is_err());
    let mut foreign=kernel_model::FiniteModel::default();for r in relations{foreign.relations.insert(r,initial.physical_direct_root().relation(r).unwrap().ordered().unwrap().into_iter().map(|(_,row)|row).collect::<Vec<_>>());}
    foreign.relations.get_mut(&relation).unwrap().push(vec![Value::I64(999),Value::I64(999)]);
    let (mut forest,_)=kernel_query::RelObservationForest::build_with_stats_source(&roots,&foreign,&context,&registry).unwrap();forest.bind_revision(initial.revision_id()).unwrap();let forest=Arc::new(forest);
    let mut forged=pair.clone();for i in 0..2{forged[i].capsule=kernel_query::RelCausalCapsule::capture_forest_root(Arc::clone(&forest),i).unwrap();}
    cont1159_check_mixed(&forged,&context,&registry,mass,mass as f64*0.5,if group_column==4{20}else{10});assert!(commit(&forged).is_err());
    let start=std::time::Instant::now();assert!(matches!(commit(&pair).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));let committed=start.elapsed();
    let head=native.snapshot().unwrap();cont1158_check_recovered(&head,RevisionId::new(base+1),&pair,&registry);let expected=head.physical_direct_root().relation(relation).unwrap().ordered().unwrap();assert_eq!(expected.len(),n+1);assert_eq!(&expected[..n],initial.physical_direct_root().relation(relation).unwrap().ordered().unwrap().as_slice());
    drop(head);drop(initial);drop(native);let cold=cont1115_bootstrap_open(&file,mode);cold.cont691_certify_cold_observations().unwrap();let head=cold.snapshot().unwrap();cont1158_check_recovered(&head,RevisionId::new(base+1),&pair,&registry);assert_eq!(head.physical_direct_root().relation(relation).unwrap().ordered().unwrap(),expected);drop(head);drop(cold);
    if mode==0{std::fs::remove_dir_all(&file).unwrap()}else{std::fs::remove_file(&file).unwrap()};
    println!("CONT1159_PFC3 mode={mode} n={n} group={group_column} mass={} issuance_ms={:.3} commit_ms={:.3} scratch_requested={} scratch_live_before={} scratch_live_after={} PASS",2*mass,issuance.as_secs_f64()*1000.,committed.as_secs_f64()*1000.,census_after.history_scratch.requested_bytes-census_before.history_scratch.requested_bytes,census_before.history_scratch.live_bytes,census_after.history_scratch.live_bytes);
    for (domain,before,after) in [("persistent",census_before.persistent,census_after.persistent),("native",census_before.native,census_after.native),("physical",census_before.physical,census_after.physical),("metadata",census_before.metadata,census_after.metadata),("value",census_before.value,census_after.value)] {
        println!("CONT1159_ALLOC mode={mode} n={n} group={group_column} domain={domain} requested={} live_delta={} allocations={} grows={} peak_live_process={}",after.requested_bytes-before.requested_bytes,after.live_bytes as i128-before.live_bytes as i128,after.allocations-before.allocations,after.grows-before.grows,after.peak_live_bytes);
    }
}

#[test]
fn cont1159_native_mixed_n4096(){for group in [1,4]{cont1159_native_mixed_case(0,4096,group);}}
#[test]
fn cont1159_native_mixed_storage_matrix(){for mode in 0..3{for group in [1,4]{cont1159_native_mixed_case(mode,4,group);}}}

#[cfg(target_os="linux")]
fn cont1159_mixed_crash_commit(native: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>, group: usize,
    base: u64, tx: ClientTransactionId, original: Option<&[RuntimeRelationalCausalObservation;2]>) -> DurableRuntimeCommitOutcome {
    let (context, registry, relations, roots, _) = cont1159_mixed_bundle(base,4,group); let right=relations[2];
    let source = native.snapshot().unwrap();
    let issued;
    let observation = if let Some(original) = original { original } else {
        issued = RuntimeRelationalCausalObservation::issue_source_native_mixed1159([1,2],&roots,&source,&registry).unwrap();
        &issued
    };
    let delta = RelationDelta { inserted: vec![vec![Value::I64(99),Value::I64(99)]], removed: vec![], result_type: RelExpr::Scan(right).typecheck(&context,&registry).unwrap() };
    native.commit_current_schema_intent_guarded432(tx,observation[0].observed_revision,context.revision(),&[cont1154_edit(right,&delta)],&DurableModelDelta::default(),None,None,observation).unwrap()
}

#[test]
#[cfg(target_os="linux")]
fn cont1159_native_mixed_crash_worker() {
    let Some(file) = std::env::var_os("CFMD_CONT1159_FILE") else { return; };
    let mode = std::env::var("CFMD_CONT1159_MODE").unwrap().parse::<u64>().unwrap();
    let group = std::env::var("CFMD_CONT1159_GROUP").unwrap().parse::<usize>().unwrap();
    let base = std::env::var("CFMD_CONT1159_BASE").unwrap().parse::<u64>().unwrap();
    let tx = ClientTransactionId::new(std::env::var("CFMD_CONT1154_CRASH_TX").unwrap().parse::<u128>().unwrap());
    let native = cont1115_bootstrap_open(std::path::Path::new(&file),mode);
    let _ = cont1159_mixed_crash_commit(&native,group,base,tx,None);
    panic!("missed native PFC3 crash boundary");
}

#[test]
#[cfg(target_os="linux")]
fn cont1159_native_mixed_crash_matrix() {
    for mode in 0..3u64 { for group in [1,4] { for point in ["before_prepare","after_prepare","after_commit"] {
        let base = 2_159_500 + 10*mode + group as u64;
        let (_,registry,relations,roots,bundle) = cont1159_mixed_bundle(base,4,group);let right=relations[2];
        let dir = durable_test_dir(&format!("cont1159-crash-{mode}-{group}-{point}"));
        let file = if mode==0 { dir.join("db") } else { dir.join("db.cfmd") };
        let marker = dir.join("marker");
        let storage=RuntimeStorageOptions::new(if mode==0 { RuntimeDurabilityBackend::Directory } else { RuntimeDurabilityBackend::SingleFile }).with_encryption(cont1115_bootstrap_encryption(mode));
        let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();
        let native=full.into_rowless_authority().unwrap();let initial=native.snapshot().unwrap();
        let observation=RuntimeRelationalCausalObservation::issue_source_native_mixed1159([1,2],&roots,&initial,&registry).unwrap();
        let original_rows=initial.physical_direct_root().relation(right).unwrap().ordered().unwrap();
        drop(initial);drop(native);
        let tx=ClientTransactionId::new(u128::from(base+1));
        let child=std::process::Command::new(std::env::current_exe().unwrap()).arg("--exact").arg("tests::cont1159_native_mixed_crash_worker").arg("--nocapture")
            .env("CFMD_CONT1159_FILE",&file).env("CFMD_CONT1159_MODE",mode.to_string()).env("CFMD_CONT1159_GROUP",group.to_string()).env("CFMD_CONT1159_BASE",base.to_string())
            .env("CFMD_CONT1154_CRASH_TX",tx.raw().to_string()).env("CFMD_CONT1152_RELATION_ONLY","1").env("CFMD_CONT1118_MIXED_FAULT",point).env("CFMD_CONT1118_MIXED_MARKER",&marker).spawn().unwrap();
        cont1152_wait_kill(child,&marker,point);
        let cold=cont1115_bootstrap_open(&file,mode);
        assert_eq!(cold.snapshot().unwrap().revision_id(),RevisionId::new(base+u64::from(point=="after_commit")));
        let outcome=cont1159_mixed_crash_commit(&cold,group,base,tx,Some(&observation));
        assert_eq!(matches!(outcome,DurableRuntimeCommitOutcome::AlreadyCommitted{..}),point=="after_commit");
        assert!(matches!(cont1159_mixed_crash_commit(&cold,group,base,tx,Some(&observation)),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));
        cold.cont691_certify_cold_observations().unwrap();let head=cold.snapshot().unwrap();
        cont1158_check_recovered(&head,RevisionId::new(base+1),&observation,&registry);
        let rows=head.physical_direct_root().relation(right).unwrap().ordered().unwrap();assert_eq!(&rows[..4],original_rows.as_slice());assert_eq!(rows.len(),5);assert_eq!(rows[4].1,vec![Value::I64(99),Value::I64(99)]);
        drop(head);drop(cold);let cold=cont1115_bootstrap_open(&file,mode);cold.cont691_certify_cold_observations().unwrap();assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(right).unwrap().ordered().unwrap(),rows);drop(cold);
        std::fs::remove_dir_all(dir).unwrap();println!("CONT1159_PFC3_CRASH mode={mode} group={group} point={point} PASS");
    } } }
}

#[test]
fn cont1159_multi_axis_fifo_runtime_matrix() {
    use crate::SourceIssuedFiniteRelationEdit657;
    for mode in 0..3u64 {
        let base=2_159_700+mode*10;
        let (mut context,registry,a,b,eq)=two_relation_context();let c=sid(203);
        context.schema.define_relation(RelationDef{id:c,columns:vec![TypeExpr::Scalar(ScalarType::I64)],semantics:RelationSemantics::Bag{column_equivalences:vec![eq]}}).unwrap();
        let id=MaterializationId::new(u128::from(base+1));
        let query=RelExpr::JoinEq{left:Box::new(RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:0,right_column:0,equivalence:eq}),right:Box::new(RelExpr::Scan(c)),left_column:0,right_column:0,equivalence:eq};
        let row=vec![Value::I64(7)];let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
        for (r,n) in [(a,1),(b,4096),(c,2)] {let rows=vec![row.clone();n];model.relations.insert(r,rows.clone());physical.install(r,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(r,LayoutBinding::RECOVERY_ROW_STORE);}
        let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
        let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec{id,query}],&registry).unwrap();
        let dir=durable_test_dir(&format!("cont1159-multi-axis-{mode}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};
        let options=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
        let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&options).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();let initial=native.snapshot().unwrap();
        let coords=|head:&RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>|{let RuntimeMaterializationState::DeferredPhysicalObservation(v)=head.materialization(id).unwrap()else{panic!("native product required")};(v.test_key_product_coordinates1127(8192).unwrap(),v.test_join_runs1126().unwrap())};
        let (old,stats)=coords(&initial);assert_eq!(stats.1,8192);
        let handles=|r|initial.physical_direct_root().relation(r).unwrap().occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>();let bh=handles(b);let ch=handles(c);
        let edit=|relation,hs:&[kernel_types::StableRowHandle]| SourceIssuedFiniteRelationEdit657{relation,removed:hs.iter().map(|h|(*h,row.clone())).collect(),updated:vec![],created:vec![]};
        let commit=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,edits:&[SourceIssuedFiniteRelationEdit657],tx:u64,expected:u64|{let rev=rt.snapshot().unwrap().revision_id();let effect=rt.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),edits).unwrap();let DurableRuntimeCommitOutcome::Committed(receipt)=rt.commit_source_issued_finite655(ClientTransactionId::new(u128::from(tx)),&effect).unwrap()else{panic!("commit required")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("native delta required")};let mut retired=0;assert!(delta.visit_weighted_rows(id,true,|n,_|retired+=n));assert_eq!(retired,expected);};
        commit(&native,&[edit(b,&bh[2048..])],base+2,4096);let (half,mid)=coords(&native.snapshot().unwrap());assert_eq!(half,old[4096..]);assert_eq!(stats.2-mid.2,2048*16);assert_eq!(coords(&initial),(old.clone(),stats));drop(initial);drop(native);
        let cold=cont1115_bootstrap_open(&file,mode);assert_eq!(coords(&cold.snapshot().unwrap()),(half.clone(),mid));cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);
        let cold=cont1115_bootstrap_open(&file,mode);assert_eq!(coords(&cold.snapshot().unwrap()),(half,mid));
        commit(&cold,&[edit(b,&bh[1..2048]),edit(c,&ch[1..])],base+3,4095);let (last,one)=coords(&cold.snapshot().unwrap());assert_eq!(last,old[8191..]);assert_eq!(one.1,1);assert_eq!(mid.2-one.2,2048*16);assert_eq!(one.3,stats.3);drop(cold);
        let cold=cont1115_bootstrap_open(&file,mode);assert_eq!(coords(&cold.snapshot().unwrap()),(last,one));cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);
        let cold=cont1115_bootstrap_open(&file,mode);commit(&cold,&[edit(b,&bh[..1])],base+4,1);let (empty,end)=coords(&cold.snapshot().unwrap());assert!(empty.is_empty());assert_eq!((end.1,end.2,end.3),(0,120,stats.3));drop(cold);
        let cold=cont1115_bootstrap_open(&file,mode);assert_eq!(coords(&cold.snapshot().unwrap()),(vec![],end));drop(cold);
        if mode==0{std::fs::remove_dir_all(&file).unwrap()}else{std::fs::remove_file(&file).unwrap()};println!("CONT1159_MULTI_AXIS mode={mode} bytes={}/{}/{}/{} mass=8192/4096/1/0 PASS",stats.2,mid.2,one.2,end.2);
    }
}

fn cont1159_mixed_live(mode: u64, staged: bool, group: usize) {
    let base = 2_159_200 + 100*mode + 10*u64::from(staged) + group as u64;
    let (context, registry, relations, queries, bundle) = cont1159_mixed_bundle(base,4,group); let [a,left,right]=relations;let eq=sid(base+1);
    let dir = durable_test_dir(&format!("cont1159-mixed-{mode}-{staged}-{group}"));
    let file = if mode == 0 { dir.clone() } else { dir.with_extension("cfmd") };
    let storage = RuntimeStorageOptions::new(if mode == 0 { RuntimeDurabilityBackend::Directory } else { RuntimeDurabilityBackend::SingleFile }).with_encryption(cont1115_bootstrap_encryption(mode));
    let full = DurableRuntime::create_with_storage_options(bundle, &file, &registry, &storage).unwrap();
    full.checkpoint().unwrap();
    let native = full.into_rowless_authority().unwrap();
    let initial = native.snapshot().unwrap();
    let observations = RuntimeRelationalCausalObservation::issue_source_native_mixed1159([1,2],&queries,&initial,&registry).unwrap();
    cont1159_check_mixed(&observations, &context, &registry, 8, 4.0, if group==1 {10} else {20});
    let mut target = context.clone(); target.schema = Schema::new(SchemaRevisionId::new(base+1));
    for (index, relation) in relations.into_iter().enumerate() {
        let def=context.schema.relation(relation).unwrap().clone();let ids=(0..def.columns.len()).map(|column|sid(base+30+index as u64*4+column as u64)).collect();
        target.schema.define_relation_with_column_ids(def,ids).unwrap();
    }
    let program = kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],vec![
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite {target_relation:a, transform:RelExpr::Scan(a)}),
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite {target_relation:left, transform:RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(left)),column:0,value:Value::I64(10),equivalence:eq}}),
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite {target_relation:right, transform:RelExpr::Union{left:Box::new(RelExpr::Scan(right)),right:Box::new(RelExpr::Scan(right))}}),
    ]);
    let complement = DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule { source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+2)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+3)),encoding_version:1,complement:Value::Unit },kernel_lens::ComplementRetention::Forever);
    let edit = |relation, n| RelationDelta { inserted:vec![vec![Value::I64(n),Value::I64(if relation==left {21} else {99})]],removed:vec![],result_type:RelExpr::Scan(relation).typecheck(&context,&registry).unwrap() };
    let first = edit(right,99); let second = edit(left,11); let third = edit(left,101);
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
            println!("CONT1159_CHARGE head bytes={} work={}",before.2-after.2,before.3-after.3);
            assert!(matches!(native.commit_current_schema_intent_guarded432(tx1,initial.revision_id(),context.revision(),&first_edits,&model,None,None,&observations).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));
            assert_eq!(native.test_lease_remaining1098(),Some(after));
        } else if attempt == 1 {
            assert!(matches!(native.commit_mixed_revision_source_issued465(tx2,&request).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
            let after = native.test_lease_remaining1098().expect("native stale factor must retain lease");
            assert_eq!(after.0,before.0-1);assert!(after.2<before.2&&after.3<before.3);
            println!("CONT1159_CHARGE stale bytes={} work={}",before.2-after.2,before.3-after.3);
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
    assert_eq!(final_left.iter().map(|(_,row)|row.clone()).collect::<Vec<_>>(),vec![vec![Value::I64(10),Value::I64(20)];2]);
    assert_eq!(final_right.len(),10);
    assert_eq!(head.physical_direct_root().relation(a).unwrap().ordered().unwrap().len(),4);
    drop(head);drop(native);
    let cold = cont1115_bootstrap_open(&file,mode);
    let head = cold.snapshot().unwrap();
    assert_eq!(head.physical_direct_root().relation(left).unwrap().ordered().unwrap(),final_left);
    assert_eq!(head.physical_direct_root().relation(right).unwrap().ordered().unwrap(),final_right);
    assert!(matches!(cold.commit_mixed_revision_source_issued465(tx2,&request).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));
    cold.cont691_certify_cold_observations().unwrap();
    drop(head);drop(cold);drop(initial);
    if mode==0 {std::fs::remove_dir_all(file).unwrap();} else {std::fs::remove_file(file).unwrap();}
    println!("CONT1159_PFC3_LEASE mode={mode} staged={staged} group={group} PASS");
}

#[test]
fn cont1159_native_mixed_rolling_lease_matrix() {
    for mode in 0..3 { for staged in [false,true] { for group in [1,4] { cont1159_mixed_live(mode,staged,group); } } }
}

