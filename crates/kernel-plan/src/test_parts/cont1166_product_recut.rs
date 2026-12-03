fn cont1166_product_recut_case(mode:u64,n:usize,canonical:bool,crash:Option<u8>,overlap:bool) {
    use kernel_durability::{RelationDataRetention805,NativeBoundaryPinRequest1156,NativeCarrierPinEdit1156};
    let base=2_167_000+mode*100;
    let (mut context,registry,a,b,eq)=two_relation_context();
    context.schema=Schema::new(context.schema.revision);
    for relation in [a,b] {context.schema.define_relation(RelationDef{id:relation,columns:vec![TypeExpr::Scalar(ScalarType::I64);2],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;2]}}).unwrap();}
    let id=MaterializationId::new(u128::from(base+1));
    let query=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:0,right_column:0,equivalence:eq};
    let row=|key,payload|vec![Value::I64(key),Value::I64(payload)];let ra=row(7,9);let ra2=row(7,10);let rb=row(7,11);
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (r,rows) in [(a,vec![row(99,1)]),(b,vec![rb.clone();n])] {model.relations.insert(r,rows.clone());physical.install(r,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(r,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec{id,query}],&registry).unwrap();
    let dir=durable_test_dir(&format!("cont1166-recut-{mode}-{n}-{canonical}-{crash:?}"));let file=if mode==0{dir}else{dir.with_extension("cfmd")};
    let options=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&options).unwrap();full.checkpoint().unwrap();let mut native=full.into_rowless_authority().unwrap();
    let commit=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,ordinal:u64,relation:SemanticId,row:&kernel_query::Row,add:usize,remove:usize|{
        let delta=RelationDelta{inserted:vec![row.clone();add],removed:vec![row.clone();remove],result_type:RelExpr::Scan(relation).typecheck(&context,&registry).unwrap()};
        rt.commit_relation_data_with_retention807(ClientTransactionId::new(u128::from(base+ordinal)),&[RevisionRelationMutation{relation,delta:&delta,object_field_writes:&[],authorization:kernel_durability::DurableRelationAuthorization::default()}],RevisionId::new(base+ordinal),RelationDataRetention805::UntilEpoch(ordinal*10)).unwrap();
    };
    let coords=|head:&RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>|{let RuntimeMaterializationState::DeferredPhysicalObservation(v)=head.materialization(id).unwrap()else{panic!("payload owner required")};v.test_key_product_coordinates1127(n*3).unwrap()};
    commit(&native,1,a,&ra,2,0);let boundary1=native.snapshot().unwrap();let all=coords(&boundary1);
    if overlap {commit(&native,2,a,&row(99,1),1,0);}else{commit(&native,2,b,&rb,0,n/2);}let head1=native.snapshot().unwrap();let live1=coords(&head1);assert_eq!(live1,if overlap{all.clone()}else{all[n..].to_vec()});let m=if overlap{n}else{n/2};
    let manual=NativeBoundaryPinRequest1156{relation:b,handle:live1[0].0[1],consumer:MaterializationId::new(id.raw()+1),role:77};
    let (_,pins)=native.publish_partial_replay_cut_with_product_and_manual_pins1165(10,&[id],if canonical{&[]}else{std::slice::from_ref(&manual)}).unwrap();
    let origin1=pins[0].generation();let manual_pin=pins.iter().find(|p|!p.query_managed1161()).copied();
    let old=pins.iter().filter(|p|p.query_managed1161()).copied().collect::<Vec<_>>();assert_eq!(old.len(),if overlap{n+2}else{n+1});
    if canonical {assert_eq!(native.replace_product_query_boundary_pins1165(origin1).unwrap().1.len(),old.len());}
    commit(&native,3,a,&ra2,1,0);let boundary3=native.snapshot().unwrap();
    commit(&native,4,a,&ra,0,1);let head4=native.snapshot().unwrap();let live4=coords(&head4);assert_eq!(live4.len(),2*m);
    let all_old=|entries:&[ProductCoordinate1127],payload:i64|entries.iter().filter(|(_,row)|row[1]==Value::I64(payload)).flat_map(|(h,_)|[(0,a,h[0]),(1,b,h[1])]).collect::<BTreeSet<_>>();
    let before=native.historical_carrier_pins1156().unwrap();
    assert!(native.publish_partial_replay_cut_h0016(30).is_err());
    assert!(native.publish_partial_replay_cut_with_product_query_pins1165(30,&[MaterializationId::new(id.raw()+1)]).is_err());
    assert_eq!(native.historical_carrier_pins1156().unwrap(),before);
    let head=native.snapshot().unwrap();let live=coords(&head);let expected_old=all_old(&live,9);let expected_new=all_old(&live,10);
    assert_eq!(expected_old.len(),m+1);assert_eq!(expected_new.len(),m+1);
    assert!(!expected_new.is_empty());if overlap {assert_eq!(expected_old.intersection(&expected_new).count(),n);}
    let check_pins=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{
        let refs=rt.historical_carrier_pins1156().unwrap();
        let old_refs=refs.iter().filter(|p|p.query_managed1161()&&p.boundary()==RevisionId::new(base+1)).copied().collect::<Vec<_>>();
        let new_refs=refs.iter().filter(|p|p.query_managed1161()&&p.boundary()==RevisionId::new(base+3)).copied().collect::<Vec<_>>();
        assert_eq!(old_refs.iter().map(|p|(p.role(),p.relation(),p.handle())).collect::<BTreeSet<_>>(),expected_old);
        assert_eq!(new_refs.iter().map(|p|(p.role(),p.relation(),p.handle())).collect::<BTreeSet<_>>(),expected_new);
        assert!(old_refs.iter().all(|p|before.contains(p)));
        assert!(new_refs.iter().all(|p|!p.is_boundary_replacement1164()&&p.generation()!=origin1));
        assert_eq!(refs.len(),expected_old.len()+expected_new.len()+usize::from(manual_pin.is_some()));
        if let Some(pin)=manual_pin {assert!(refs.contains(&pin));}
        new_refs[0].generation()
    };
    let before_recut=native.historical_carrier_pins1156().unwrap();
    let start=std::time::Instant::now();let mut published=false;
    if let Some(point)=crash {
        drop(native);let marker=file.with_extension("recut-marker");
        let mut child=std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact","tests::cont1166_product_recut_worker","--nocapture"])
            .env("CONT1166_PATH",&file).env("CONT1166_MODE",mode.to_string()).env("CONT1166_ID",id.raw().to_string()).env("CONT1166_POINT",point.to_string()).env("CONT1166_MARKER",&marker).spawn().unwrap();
        let until=std::time::Instant::now()+std::time::Duration::from_secs(30);
        while !marker.is_file(){if let Some(status)=child.try_wait().unwrap(){panic!("recut child exited {mode}/{point}: {status}");}if std::time::Instant::now()>=until{child.kill().unwrap();child.wait().unwrap();panic!("recut marker timeout");}std::thread::sleep(std::time::Duration::from_millis(5));}
        child.kill().unwrap();let status=child.wait().unwrap();#[cfg(unix)]{use std::os::unix::process::ExitStatusExt;assert_eq!(status.signal(),Some(9));}assert!(!status.success());std::fs::remove_file(marker).unwrap();
        native=cont1115_bootstrap_open(&file,mode);published=native.source_watch_causal_floor935(&native.snapshot().unwrap()).unwrap()==RevisionId::new(base+3);
        cont1156_assert_pin_publication(point,published);
        if published{check_pins(&native);}else{assert_eq!(native.historical_carrier_pins1156().unwrap(),before_recut);}
        assert_eq!(coords(&native.snapshot().unwrap()),live);
    }
    if !published {let (_,new)=native.publish_partial_replay_cut_with_product_query_pins1165(30,&[id]).unwrap();assert_eq!(new.len(),expected_new.len());}
    let elapsed=start.elapsed();let origin2=check_pins(&native);assert_eq!(native.source_watch_causal_floor935(&native.snapshot().unwrap()).unwrap(),RevisionId::new(base+3));
    assert_eq!(coords(&native.snapshot().unwrap()),live);assert_eq!(coords(&boundary1),all);assert_eq!(coords(&head1),live1);
    drop(boundary1);drop(head1);drop(boundary3);drop(head4);drop(head);
    native.compact_obsolete_generations_rowless456().unwrap();drop(native);
    let (mut store,_)=parallel_history_h0001_store(&file,mode);assert_eq!(store.test_historical_carrier_generation_exists1164(origin1).unwrap(),!canonical);assert!(store.test_historical_carrier_generation_exists1164(origin2).unwrap());if canonical {store.test_carried_pin_proof_negatives1166().unwrap();}drop(store);
    let native=cont1115_bootstrap_open(&file,mode);assert_eq!(coords(&native.snapshot().unwrap()),live);assert_eq!(check_pins(&native),origin2);
    assert_eq!(native.replace_product_query_boundary_pins1165(origin2).unwrap().1.len(),expected_new.len());
    {commit(&native,5,a,&ra,0,1);let (_,retired)=native.retire_dead_product_query_pins1165().unwrap();assert_eq!(retired.len(),expected_old.len());assert!(retired.iter().all(|p|p.boundary()==RevisionId::new(base+1)));if let Some(pin)=manual_pin {native.edit_historical_carrier_pins1156(&[NativeCarrierPinEdit1156::Release(pin)]).unwrap();}}
    native.compact_obsolete_generations_rowless456().unwrap();drop(native);let (mut store,_)=parallel_history_h0001_store(&file,mode);assert!(!store.test_historical_carrier_generation_exists1164(origin1).unwrap());assert!(!store.test_historical_carrier_generation_exists1164(origin2).unwrap());drop(store);
    let native=cont1115_bootstrap_open(&file,mode);assert_eq!(native.historical_carrier_pins1156().unwrap().len(),expected_new.len());commit(&native,6,a,&ra2,0,1);assert!(coords(&native.snapshot().unwrap()).is_empty());assert_eq!(native.retire_dead_product_query_pins1165().unwrap().1.len(),expected_new.len());native.compact_obsolete_generations_rowless456().unwrap();drop(native);
    let (mut store,_)=parallel_history_h0001_store(&file,mode);assert!(!store.test_historical_carrier_generation_exists1164(origin2).unwrap());drop(store);
    let cold=cont1115_bootstrap_open(&file,mode);assert!(coords(&cold.snapshot().unwrap()).is_empty());assert!(cold.historical_carrier_pins1156().unwrap().is_empty());drop(cold);
    if mode==0{std::fs::remove_dir_all(&file).unwrap()}else{std::fs::remove_file(&file).unwrap()};
    println!("CONT1166_RECUT mode={mode} n={n} canonical={canonical} overlap={overlap} crash={crash:?} old={} new={} recut_ms={:.3} PASS",expected_old.len(),expected_new.len(),elapsed.as_secs_f64()*1000.0);
}
#[test]
fn cont1166_product_recut_matrix(){for mode in 0..3{for canonical in [false,true]{cont1166_product_recut_case(mode,4,canonical,None,false);}}}
#[test]
fn cont1166_product_recut_n4096(){cont1166_product_recut_case(1,4096,true,None,false);}
#[test]
#[cfg(target_os="linux")]
fn cont1166_product_recut_crash_matrix(){for mode in 0..3{for canonical in [false,true]{for point in 0..7{cont1166_product_recut_case(mode,4,canonical,Some(point),false);}}}}
#[test]
fn cont1166_product_recut_worker(){let Some(file)=std::env::var_os("CONT1166_PATH")else{return;};let mode=std::env::var("CONT1166_MODE").unwrap().parse().unwrap();let id=MaterializationId::new(std::env::var("CONT1166_ID").unwrap().parse().unwrap());let point=std::env::var("CONT1166_POINT").unwrap().parse().unwrap();let marker=std::path::PathBuf::from(std::env::var_os("CONT1166_MARKER").unwrap());let native=cont1115_bootstrap_open(std::path::Path::new(&file),mode);native.test_publish_partial_product_recut_crash1166(30,&[id],point,&marker).unwrap();panic!("missed product recut crash boundary");}

#[test]
fn cont1166_product_recut_overlapping_origins(){for mode in 0..3{cont1166_product_recut_case(mode,4,true,None,true);}}
