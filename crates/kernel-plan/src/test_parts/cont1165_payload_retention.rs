fn cont1165_payload_retention_case(mode:u64,n:usize,crash:Option<(bool,u8)>){
    use kernel_durability::RelationDataRetention805;
    let base=2_165_000+mode*100;let (mut context,registry,a,b,eq)=two_relation_context();
    context.schema=Schema::new(context.schema.revision);
    for relation in [a,b]{context.schema.define_relation(RelationDef{id:relation,columns:vec![TypeExpr::Scalar(ScalarType::I64);2],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;2]}}).unwrap();}
    let id=MaterializationId::new(u128::from(base+1));let query=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:0,right_column:0,equivalence:eq};
    let plan=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&query,&context).unwrap();let projection=plan.payload_projection.as_ref().unwrap();assert!(projection.tree_edges.is_empty()&&projection.structural.is_none());
    let row=|key,payload|vec![Value::I64(key),Value::I64(payload)];let ra=row(7,9);let rb=row(7,11);
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (r,rows) in [(a,vec![row(99,1)]),(b,vec![rb.clone();n])]{model.relations.insert(r,rows.clone());physical.install(r,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(r,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec{id,query}],&registry).unwrap();
    let dir=durable_test_dir(&format!("cont1165-payload-{mode}-{n}-{crash:?}"));let file=if mode==0{dir}else{dir.with_extension("cfmd")};
    let options=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&options).unwrap();full.checkpoint().unwrap();let mut native=full.into_rowless_authority().unwrap();
    let commit=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,ordinal:u64,relation:SemanticId,row:&kernel_query::Row,add:usize,remove:usize|{
        let delta=RelationDelta{inserted:vec![row.clone();add],removed:vec![row.clone();remove],result_type:RelExpr::Scan(relation).typecheck(&context,&registry).unwrap()};
        rt.commit_relation_data_with_retention807(ClientTransactionId::new(u128::from(base+ordinal)),&[RevisionRelationMutation{relation,delta:&delta,object_field_writes:&[],authorization:kernel_durability::DurableRelationAuthorization::default()}],RevisionId::new(base+ordinal),RelationDataRetention805::UntilEpoch(ordinal*10)).unwrap();
    };
    let coords=|head:&RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>|{let RuntimeMaterializationState::DeferredPhysicalObservation(v)=head.materialization(id).unwrap()else{panic!("payload owner required")};v.test_key_product_coordinates1127(n*2).unwrap()};
    let stats=|head:&RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>|{let RuntimeMaterializationState::DeferredPhysicalObservation(v)=head.materialization(id).unwrap()else{panic!("payload owner required")};v.test_join_runs1126().unwrap()};
    let seed=native.snapshot().unwrap();assert!(coords(&seed).is_empty());assert_eq!(stats(&seed).0,n+1);
    commit(&native,1,a,&ra,2,0);let boundary=native.snapshot().unwrap();let all=coords(&boundary);assert_eq!(all.len(),2*n);assert_eq!(stats(&boundary).0,n+3);
    commit(&native,2,b,&rb,0,n/2);let head=native.snapshot().unwrap();let live=coords(&head);assert_eq!(live,all[n..]);assert_eq!(stats(&head).0,n+n/2+5);assert_eq!(stats(&head).3,(2*n) as u64);
    let b1=head.physical_direct_root().relation(b).unwrap().occurrence().iter_occurrence_handles_in_logical_order().collect::<BTreeSet<_>>();let absent=live.iter().map(|(h,_)|h[1]).filter(|h|!b1.contains(h)).collect::<BTreeSet<_>>();assert_eq!(absent.len(),n/2);
    let expected=|entries:&[ProductCoordinate1127]|entries.iter().flat_map(|(h,_)|[(0,a,h[0]),(1,b,h[1])]).collect::<BTreeSet<_>>();
    let (cut,pins)=native.publish_partial_replay_cut_with_product_query_pins1165(10,&[id]).unwrap();assert_eq!(pins.len(),n+1);let origin=pins[0].generation();assert_eq!(cut.generation,origin+1);
    assert_eq!(pins.iter().map(|p|(p.role(),p.relation(),p.handle())).collect::<BTreeSet<_>>(),expected(&live));
    let run_crash=|replace:bool,point:u8|{
        let marker=file.with_extension("payload-marker");let mut cmd=std::process::Command::new(std::env::current_exe().unwrap());
        if replace{cmd.args(["--exact","tests::cont1164_boundary_replacement_worker","--nocapture"]).env("CONT1164_PATH",&file).env("CONT1164_MODE",mode.to_string()).env("CONT1164_ORIGIN",origin.to_string()).env("CONT1164_POINT",point.to_string()).env("CONT1164_MARKER",&marker);}
        else{cmd.args(["--exact","tests::cont1161_pin_retirement_worker","--nocapture"]).env("CONT1161_RETIRE_PATH",&file).env("CONT1161_RETIRE_MODE",mode.to_string()).env("CONT1161_RETIRE_POINT",point.to_string()).env("CONT1161_RETIRE_MARKER",&marker);}
        let mut child=cmd.spawn().unwrap();let until=std::time::Instant::now()+std::time::Duration::from_secs(30);
        while !marker.is_file(){if let Some(status)=child.try_wait().unwrap(){panic!("payload pin child exited {mode}/{point}: {status}");}if std::time::Instant::now()>=until{child.kill().unwrap();child.wait().unwrap();panic!("payload pin marker timeout");}std::thread::sleep(std::time::Duration::from_millis(5));}
        child.kill().unwrap();let status=child.wait().unwrap();#[cfg(unix)]{use std::os::unix::process::ExitStatusExt;assert_eq!(status.signal(),Some(9));}assert!(!status.success());std::fs::remove_file(marker).unwrap();
    };
    let mut published=false;
    if let Some((true,point))=crash{drop(native);run_crash(true,point);native=cont1115_bootstrap_open(&file,mode);let refs=native.historical_carrier_pins1156().unwrap();assert_eq!(refs.len(),pins.len());published=refs.iter().all(|p|p.is_boundary_replacement1164());assert!(published||refs.iter().all(|p|!p.is_boundary_replacement1164()));cont1156_assert_pin_publication(point,published);}
    let (receipt,replaced)=native.replace_product_query_boundary_pins1165(origin).unwrap();assert_eq!(receipt.is_some(),!published);assert_eq!(replaced.len(),if published{0}else{pins.len()});
    assert_eq!(native.historical_carrier_pins1156().unwrap().iter().map(|p|(p.role(),p.relation(),p.handle())).collect::<BTreeSet<_>>(),expected(&live));
    assert_eq!(coords(&boundary),all);assert_eq!(coords(&head),live);assert!(coords(&seed).is_empty());drop(seed);drop(boundary);drop(head);
    native.compact_obsolete_generations_rowless456().unwrap();drop(native);
    let (mut store,_)=parallel_history_h0001_store(&file,mode);assert!(!store.test_historical_carrier_generation_exists1164(origin).unwrap());assert!(!store.test_historical_carrier_generation_exists1164(cut.generation).unwrap());drop(store);
    native=cont1115_bootstrap_open(&file,mode);assert_eq!(coords(&native.snapshot().unwrap()),live);
    commit(&native,3,b,&rb,0,n/4);let remaining=coords(&native.snapshot().unwrap());assert_eq!(remaining,live[n/2..]);
    published=false;
    if let Some((false,point))=crash{drop(native);run_crash(false,point);native=cont1115_bootstrap_open(&file,mode);let refs=native.historical_carrier_pins1156().unwrap();assert!(refs.len()==n+1||refs.len()==n/2+1);published=refs.len()==n/2+1;cont1156_assert_pin_publication(point,published);}
    let (receipt,retired)=native.retire_dead_product_query_pins1165().unwrap();assert_eq!(receipt.is_some(),!published);assert_eq!(retired.len(),if published{0}else{n/2});
    assert_eq!(native.historical_carrier_pins1156().unwrap().iter().map(|p|(p.role(),p.relation(),p.handle())).collect::<BTreeSet<_>>(),expected(&remaining));assert_eq!(native.retire_dead_product_query_pins1165().unwrap(),(None,vec![]));
    commit(&native,4,b,&rb,0,n/4);assert!(coords(&native.snapshot().unwrap()).is_empty());let (_,retired)=native.retire_dead_product_query_pins1165().unwrap();assert_eq!(retired.len(),n/2+1);
    native.compact_obsolete_generations_rowless456().unwrap();drop(native);let cold=cont1115_bootstrap_open(&file,mode);assert!(coords(&cold.snapshot().unwrap()).is_empty());assert!(cold.historical_carrier_pins1156().unwrap().is_empty());drop(cold);
    if mode==0{std::fs::remove_dir_all(&file).unwrap()}else{std::fs::remove_file(&file).unwrap()};
    println!("CONT1165_PAYLOAD_RETENTION mode={mode} n={n} crash={crash:?} absent={} pins={}/{}/0 PASS",absent.len(),n+1,n/2+1);
}
#[test]
fn cont1165_payload_retention_matrix(){for mode in 0..3{cont1165_payload_retention_case(mode,4,None);}}
#[test]
fn cont1165_payload_retention_n4096(){cont1165_payload_retention_case(1,4096,None);}
#[test]
#[cfg(target_os="linux")]
fn cont1165_payload_retention_crash_matrix(){for mode in 0..3{for replace in [true,false]{for point in 0..7{cont1165_payload_retention_case(mode,4,Some((replace,point)));}}}}
#[test]
fn cont1165_tree_retention_matrix(){
    use kernel_durability::RelationDataRetention805;
    for mode in 0..3u64{
        let base=2_166_000+mode*100;let (mut context,registry,a,b,eq)=two_relation_context();let c=SemanticId::new(u128::from(base+80));context.schema=Schema::new(context.schema.revision);
        for (relation,width) in [(a,2),(b,3),(c,2)]{context.schema.define_relation(RelationDef{id:relation,columns:vec![TypeExpr::Scalar(ScalarType::I64);width],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;width]}}).unwrap();}
        let id=MaterializationId::new(u128::from(base+1));let join=RelExpr::JoinEq{left:Box::new(RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:0,right_column:0,equivalence:eq}),right:Box::new(RelExpr::Scan(c)),left_column:3,right_column:0,equivalence:eq};
        let query=RelExpr::Project{input:Box::new(join),columns:vec![1,4,6]};
        let plan=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&query,&context).unwrap();assert!(!plan.payload_projection.as_ref().unwrap().tree_edges.is_empty());
        let row=|v:&[i64]|v.iter().copied().map(Value::I64).collect::<Vec<_>>();let ra=row(&[7,9]);let rc=row(&[8,13]);let n=4;
        let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
        for (r,rows) in [(a,vec![row(&[99,9])]),(b,vec![row(&[7,8,11])]),(c,vec![rc.clone();n])]{model.relations.insert(r,rows.clone());physical.install(r,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(r,LayoutBinding::RECOVERY_ROW_STORE);}
        let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec{id,query}],&registry).unwrap();
        let dir=durable_test_dir(&format!("cont1165-tree-{mode}"));let file=if mode==0{dir}else{dir.with_extension("cfmd")};let options=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
        let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&options).unwrap();full.checkpoint().unwrap();let mut native=full.into_rowless_authority().unwrap();
        let commit=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,ordinal:u64,relation:SemanticId,row:&kernel_query::Row,add:usize,remove:usize|{let delta=RelationDelta{inserted:vec![row.clone();add],removed:vec![row.clone();remove],result_type:RelExpr::Scan(relation).typecheck(&context,&registry).unwrap()};rt.commit_relation_data_with_retention807(ClientTransactionId::new(u128::from(base+ordinal)),&[RevisionRelationMutation{relation,delta:&delta,object_field_writes:&[],authorization:kernel_durability::DurableRelationAuthorization::default()}],RevisionId::new(base+ordinal),RelationDataRetention805::UntilEpoch(ordinal*10)).unwrap();};
        let coords=|head:&RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>|{let RuntimeMaterializationState::DeferredPhysicalObservation(v)=head.materialization(id).unwrap()else{panic!("tree owner required")};v.test_key_product_coordinates1127(n*2).unwrap()};
        commit(&native,1,a,&ra,2,0);let boundary=native.snapshot().unwrap();let all=coords(&boundary);assert_eq!(all.len(),2*n);commit(&native,2,c,&rc,0,n/2);let live=coords(&native.snapshot().unwrap());assert_eq!(live,all[n..]);
        let expected=|entries:&[ProductCoordinate1127]|entries.iter().flat_map(|(h,_)|[(0,a,h[0]),(1,b,h[1]),(2,c,h[2])]).collect::<BTreeSet<_>>();
        let (cut,pins)=native.publish_partial_replay_cut_with_product_query_pins1165(10,&[id]).unwrap();let origin=pins[0].generation();assert_eq!(pins.iter().map(|p|(p.role(),p.relation(),p.handle())).collect::<BTreeSet<_>>(),expected(&live));assert_eq!(pins.len(),n+2);assert_eq!(native.replace_product_query_boundary_pins1165(origin).unwrap().1.len(),n+2);assert_eq!(coords(&boundary),all);drop(boundary);
        native.compact_obsolete_generations_rowless456().unwrap();drop(native);let (mut store,_)=parallel_history_h0001_store(&file,mode);assert!(!store.test_historical_carrier_generation_exists1164(origin).unwrap());assert!(!store.test_historical_carrier_generation_exists1164(cut.generation).unwrap());drop(store);native=cont1115_bootstrap_open(&file,mode);assert_eq!(coords(&native.snapshot().unwrap()),live);
        commit(&native,3,c,&rc,0,n/2);assert!(coords(&native.snapshot().unwrap()).is_empty());assert_eq!(native.retire_dead_product_query_pins1165().unwrap().1.len(),n+2);native.compact_obsolete_generations_rowless456().unwrap();drop(native);let cold=cont1115_bootstrap_open(&file,mode);assert!(coords(&cold.snapshot().unwrap()).is_empty());assert!(cold.historical_carrier_pins1156().unwrap().is_empty());drop(cold);
        if mode==0{std::fs::remove_dir_all(&file).unwrap()}else{std::fs::remove_file(&file).unwrap()};println!("CONT1165_TREE_RETENTION mode={mode} pins={} PASS",n+2);
    }
}
