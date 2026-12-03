fn cont1160_cohort_queries(roots: &[RelExpr;2]) -> Vec<RelExpr> {
    let other = |expr: &RelExpr| {
        let mut expr = expr.clone();
        let RelExpr::Group { group_columns, .. } = &mut expr else { unreachable!() };
        group_columns[0] = 4;
        expr
    };
    vec![other(&roots[1]),roots[0].clone(),other(&roots[0]),roots[1].clone(),roots[0].clone()]
}

fn cont1160_check_cohort(head: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>, commit: RevisionId,
    issued: &[RuntimeRelationalCausalObservation], registry: &SemanticRegistry) {
    let mut owner = None;
    for (root,item) in issued.iter().enumerate() {
        let capsule = head.root().cont664_relational_capsule_at(commit,item.observation_id).unwrap();
        let route = capsule.forest_source_route732().unwrap();
        if let Some(owner) = owner { assert_eq!(route.0,owner); } else { owner = Some(route.0); }
        assert_eq!((route.1,route.2),(root,issued.len()));
        assert!(item.capsule.certifies_exact_shared_continuation691(&capsule,registry));
    }
}

fn cont1160_native_cohort_case(mode:u64,n:usize) {
    let base=2_160_000+mode*100;
    let (context,registry,relations,roots,bundle)=cont1159_mixed_bundle(base,n,1);
    let queries=cont1160_cohort_queries(&roots);
    let ids=[1,3,4,9,11];
    let dir=durable_test_dir(&format!("cont1160-cohort-{mode}-{n}"));
    let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};
    let options=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&options).unwrap();
    full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();let initial=native.snapshot().unwrap();
    let before=cfmd_allocator::KernelAllocationCensus::snapshot();let start=std::time::Instant::now();
    let issued=RuntimeRelationalCausalObservation::issue_source_native_cohort1160(&ids,&queries,&initial,&registry).unwrap();
    let issuance=start.elapsed();let after=cfmd_allocator::KernelAllocationCensus::snapshot();
    let owner=issued[0].capsule.forest_source_route732().unwrap().0;
    let mass=(n as i64/2).pow(3);
    for (root,item) in issued.iter().enumerate() {
        let route=item.capsule.forest_source_route732().unwrap();assert_eq!((route.0,route.1,route.2),(owner,root,5));
        let key=if [0,2].contains(&root){20}else{10};
        let value=if [0,3].contains(&root){Value::F64Bits((mass as f64*0.5).to_bits())}else{Value::I64(mass)};
        assert_eq!(cont1157_count_rows(&item.capsule,&context,&registry),vec![vec![Value::I64(key),value.clone()],vec![Value::I64(key+1),value]]);
        assert!(item.forest_cohort_receipt732.unwrap().native_source1160.is_some());
    }
    let relation=relations[2];let delta=RelationDelta{inserted:vec![vec![Value::I64(999),Value::I64(999)]],removed:vec![],result_type:RelExpr::Scan(relation).typecheck(&context,&registry).unwrap()};
    let edits=[cont1154_edit(relation,&delta)];let model=DurableModelDelta::default();let tx=ClientTransactionId::new(u128::from(base+1));
    let commit=|observations:&[RuntimeRelationalCausalObservation]|native.commit_current_schema_intent_guarded432(tx,initial.revision_id(),context.revision(),&edits,&model,None,None,observations);
    assert!(commit(&issued[..4]).is_err());
    let separate=RuntimeRelationalCausalObservation::issue_source_native_cohort1160(&ids,&queries,&initial,&registry).unwrap();
    let mut split=issued.clone();split[4]=separate[4].clone();assert!(commit(&split).is_err());
    let mut forged=issued.clone();for item in &mut forged {
        let receipt=item.forest_cohort_receipt732.as_mut().unwrap();receipt.native_source1160.as_mut().unwrap()[0]^=1;
        let roots=issued.iter().map(|x|(x.observation_id,x.forest_cohort_receipt732.unwrap().root_node,x.capsule.query().clone())).collect::<Vec<_>>();
        let manifest=kernel_durability::canonical_forest_cohort_commitment732(initial.revision_id(),context.revision(),1,receipt.node_count,&roots).unwrap();
        receipt.group_commitment=kernel_durability::native_forest_cohort_commitment1160(manifest,receipt.native_source1160.unwrap());
    }
    assert!(commit(&forged).is_err(),"self-consistent manifest with false B1 seal");
    let mut foreign=kernel_model::FiniteModel::default();for r in relations{foreign.relations.insert(r,initial.physical_direct_root().relation(r).unwrap().ordered().unwrap().into_iter().map(|(_,row)|row).collect::<Vec<_>>());}
    foreign.relations.get_mut(&relation).unwrap().push(vec![Value::I64(999),Value::I64(999)]);
    let foreign_forest=Arc::new(kernel_query::RelObservationForest::build_source_native_cohort1160(&queries,&foreign,initial.rowless_revision().schema_binding(),&registry,initial.revision_id()).unwrap());
    let mut forged=issued.clone();for (index,item) in forged.iter_mut().enumerate(){item.capsule=kernel_query::RelCausalCapsule::capture_forest_root(Arc::clone(&foreign_forest),index).unwrap();assert_eq!(cont1157_count_rows(&item.capsule,&context,&registry),cont1157_count_rows(&issued[index].capsule,&context,&registry));}
    assert!(commit(&forged).is_err(),"equal output but foreign factor support");
    assert_eq!(native.snapshot().unwrap().revision_id(),initial.revision_id());
    let start=std::time::Instant::now();assert!(matches!(commit(&issued).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));let committed=start.elapsed();
    let head=native.snapshot().unwrap();cont1160_check_cohort(&head,RevisionId::new(base+1),&issued,&registry);
    let expected=head.physical_direct_root().relation(relation).unwrap().ordered().unwrap();assert_eq!(expected.len(),n+1);
    drop(head);drop(initial);drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);let head=cold.snapshot().unwrap();cont1160_check_cohort(&head,RevisionId::new(base+1),&issued,&registry);
    assert_eq!(head.physical_direct_root().relation(relation).unwrap().ordered().unwrap(),expected);drop(head);
    cold.cont691_certify_cold_observations().unwrap();
    drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap()}else{std::fs::remove_file(&file).unwrap()};
    println!("CONT1160_COHORT mode={mode} n={n} roots=5 mass={} issuance_ms={:.3} commit_ms={:.3} scratch_requested={} PASS",2*mass,issuance.as_secs_f64()*1000.,committed.as_secs_f64()*1000.,after.history_scratch.requested_bytes-before.history_scratch.requested_bytes);
}

#[test]
fn cont1160_native_cohort_storage_matrix(){for mode in 0..3{cont1160_native_cohort_case(mode,4);}}
#[test]
fn cont1160_native_cohort_n4096(){cont1160_native_cohort_case(0,4096);}

#[test]
fn cont1160_uniform_query_pin_matrix() {
    use kernel_durability::RelationDataRetention805;
    for mode in 0..3u64 {
        let base=2_160_700+mode*10;
        let (mut context,registry,a,b,eq)=two_relation_context();let c=sid(203);
        context.schema.define_relation(RelationDef{id:c,columns:vec![TypeExpr::Scalar(ScalarType::I64)],semantics:RelationSemantics::Bag{column_equivalences:vec![eq]}}).unwrap();
        let id=MaterializationId::new(u128::from(base+1));
        let query=RelExpr::JoinEq{left:Box::new(RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:0,right_column:0,equivalence:eq}),right:Box::new(RelExpr::Scan(c)),left_column:0,right_column:0,equivalence:eq};
        let row=vec![Value::I64(7)];let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
        for (r,rows) in [(a,vec![row.clone()]),(b,vec![row.clone();4]),(c,vec![vec![Value::I64(8)]])] {model.relations.insert(r,rows.clone());physical.install(r,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(r,LayoutBinding::RECOVERY_ROW_STORE);}
        let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
        let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec{id,query}],&registry).unwrap();
        let dir=durable_test_dir(&format!("cont1160-query-pin-{mode}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};
        let options=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
        let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&options).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
        let commit=|ordinal:u64, changes:&[(SemanticId,usize,usize)],retention| {
            let ds=changes.iter().map(|&(relation,add,remove)|RelationDelta{inserted:vec![row.clone();add],removed:vec![row.clone();remove],result_type:RelExpr::Scan(relation).typecheck(&context,&registry).unwrap()}).collect::<Vec<_>>();
            let mutations=changes.iter().zip(&ds).map(|(&(relation,_,_),delta)|RevisionRelationMutation{relation,delta,object_field_writes:&[],authorization:kernel_durability::DurableRelationAuthorization::default()}).collect::<Vec<_>>();
            native.commit_relation_data_with_retention807(ClientTransactionId::new(u128::from(base+ordinal)),&mutations,RevisionId::new(base+ordinal),retention).unwrap();
        };
        commit(1,&[(c,2,0)],RelationDataRetention805::UntilEpoch(10));
        let boundary=native.snapshot().unwrap();
        let coords=|head:&RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>|{let RuntimeMaterializationState::DeferredPhysicalObservation(v)=head.materialization(id).unwrap()else{panic!("native product required")};v.test_key_product_coordinates1127(16).unwrap()};
        let old=coords(&boundary);assert_eq!(old.len(),8);
        commit(2,&[(b,0,2)],RelationDataRetention805::UntilEpoch(20));
        let head=native.snapshot().unwrap();let live=coords(&head);assert_eq!(live,old[4..]);
        let expected=live.iter().flat_map(|(handles,_)|handles.iter().enumerate().map(|(role,&handle)|(role as u64,[a,b,c][role],handle))).collect::<BTreeSet<_>>();assert_eq!(expected.len(),5);
        assert!(native.publish_partial_replay_cut_with_product_query_pins1165(10,&[id,id]).is_err());
        assert!(native.publish_partial_replay_cut_with_product_query_pins1165(10,&[MaterializationId::new(1)]).is_err());
        assert!(native.historical_carrier_pins1156().unwrap().is_empty());
        let (receipt,pins)=native.publish_partial_replay_cut_with_product_query_pins1165(10,&[id]).unwrap();
        assert_eq!(receipt.base_revision,RevisionId::new(base+1));
        assert_eq!(pins.iter().map(|p|(p.role(),p.relation(),p.handle())).collect::<BTreeSet<_>>(),expected);
        assert!(pins.iter().all(|p|p.boundary()==RevisionId::new(base+1)&&p.consumer()==id));
        assert_eq!(coords(&boundary),old);drop(head);drop(boundary);drop(native);
        let cold=cont1115_bootstrap_open(&file,mode);assert_eq!(coords(&cold.snapshot().unwrap()),live);
        let mut persisted=cold.historical_carrier_pins1156().unwrap();persisted.sort_by_key(|p|p.id());let mut pins=pins;pins.sort_by_key(|p|p.id());assert_eq!(persisted,pins);
        cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);
        let cold=cont1115_bootstrap_open(&file,mode);assert_eq!(coords(&cold.snapshot().unwrap()),live);assert_eq!(cold.historical_carrier_pins1156().unwrap().len(),5);drop(cold);
        if mode==0{std::fs::remove_dir_all(&file).unwrap()}else{std::fs::remove_file(&file).unwrap()};
        println!("CONT1160_QUERY_PIN mode={mode} mass=8/4 pins=5 PASS");
    }
}

#[cfg(target_os="linux")]
fn cont1160_cohort_crash_commit(native: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>, group: usize,
    base: u64, tx: ClientTransactionId, original: Option<&[RuntimeRelationalCausalObservation]>) -> DurableRuntimeCommitOutcome {
    let (context, registry, relations, roots, _) = cont1159_mixed_bundle(base,4,group); let right=relations[2];
    let source = native.snapshot().unwrap();
    let issued;
    let observation = if let Some(original) = original { original } else {
        issued = RuntimeRelationalCausalObservation::issue_source_native_cohort1160(&[1,3,4,9,11],&cont1160_cohort_queries(&roots),&source,&registry).unwrap();
        &issued
    };
    let delta = RelationDelta { inserted: vec![vec![Value::I64(99),Value::I64(99)]], removed: vec![], result_type: RelExpr::Scan(right).typecheck(&context,&registry).unwrap() };
    native.commit_current_schema_intent_guarded432(tx,observation[0].observed_revision,context.revision(),&[cont1154_edit(right,&delta)],&DurableModelDelta::default(),None,None,observation).unwrap()
}

#[test]
#[cfg(target_os="linux")]
fn cont1160_native_cohort_crash_worker() {
    let Some(file) = std::env::var_os("CFMD_CONT1160_FILE") else { return; };
    let mode = std::env::var("CFMD_CONT1160_MODE").unwrap().parse::<u64>().unwrap();
    let group = std::env::var("CFMD_CONT1160_GROUP").unwrap().parse::<usize>().unwrap();
    let base = std::env::var("CFMD_CONT1160_BASE").unwrap().parse::<u64>().unwrap();
    let tx = ClientTransactionId::new(std::env::var("CFMD_CONT1154_CRASH_TX").unwrap().parse::<u128>().unwrap());
    let native = cont1115_bootstrap_open(std::path::Path::new(&file),mode);
    let _ = cont1160_cohort_crash_commit(&native,group,base,tx,None);
    panic!("missed native cohort crash boundary");
}

#[test]
#[cfg(target_os="linux")]
fn cont1160_native_cohort_crash_matrix() {
    for mode in 0..3u64 { for group in [1,4] { for point in ["before_prepare","after_prepare","after_commit"] {
        let base = 2_160_500 + 10*mode + group as u64;
        let (_,registry,relations,roots,bundle) = cont1159_mixed_bundle(base,4,group);let right=relations[2];
        let dir = durable_test_dir(&format!("cont1160-crash-{mode}-{group}-{point}"));
        let file = if mode==0 { dir.join("db") } else { dir.join("db.cfmd") };
        let marker = dir.join("marker");
        let storage=RuntimeStorageOptions::new(if mode==0 { RuntimeDurabilityBackend::Directory } else { RuntimeDurabilityBackend::SingleFile }).with_encryption(cont1115_bootstrap_encryption(mode));
        let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();
        let native=full.into_rowless_authority().unwrap();let initial=native.snapshot().unwrap();
        let observation=RuntimeRelationalCausalObservation::issue_source_native_cohort1160(&[1,3,4,9,11],&cont1160_cohort_queries(&roots),&initial,&registry).unwrap();
        let original_rows=initial.physical_direct_root().relation(right).unwrap().ordered().unwrap();
        drop(initial);drop(native);
        let tx=ClientTransactionId::new(u128::from(base+1));
        let child=std::process::Command::new(std::env::current_exe().unwrap()).arg("--exact").arg("tests::cont1160_native_cohort_crash_worker").arg("--nocapture")
            .env("CFMD_CONT1160_FILE",&file).env("CFMD_CONT1160_MODE",mode.to_string()).env("CFMD_CONT1160_GROUP",group.to_string()).env("CFMD_CONT1160_BASE",base.to_string())
            .env("CFMD_CONT1154_CRASH_TX",tx.raw().to_string()).env("CFMD_CONT1152_RELATION_ONLY","1").env("CFMD_CONT1118_MIXED_FAULT",point).env("CFMD_CONT1118_MIXED_MARKER",&marker).spawn().unwrap();
        cont1152_wait_kill(child,&marker,point);
        let cold=cont1115_bootstrap_open(&file,mode);
        assert_eq!(cold.snapshot().unwrap().revision_id(),RevisionId::new(base+u64::from(point=="after_commit")));
        let outcome=cont1160_cohort_crash_commit(&cold,group,base,tx,Some(&observation));
        assert_eq!(matches!(outcome,DurableRuntimeCommitOutcome::AlreadyCommitted{..}),point=="after_commit");
        assert!(matches!(cont1160_cohort_crash_commit(&cold,group,base,tx,Some(&observation)),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));
        cold.cont691_certify_cold_observations().unwrap();let head=cold.snapshot().unwrap();
        cont1160_check_cohort(&head,RevisionId::new(base+1),&observation,&registry);
        let rows=head.physical_direct_root().relation(right).unwrap().ordered().unwrap();assert_eq!(&rows[..4],original_rows.as_slice());assert_eq!(rows.len(),5);assert_eq!(rows[4].1,vec![Value::I64(99),Value::I64(99)]);
        drop(head);drop(cold);let cold=cont1115_bootstrap_open(&file,mode);cold.cont691_certify_cold_observations().unwrap();assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(right).unwrap().ordered().unwrap(),rows);drop(cold);
        std::fs::remove_dir_all(dir).unwrap();println!("CONT1160_COHORT_CRASH mode={mode} group={group} point={point} PASS");
    } } }
}
