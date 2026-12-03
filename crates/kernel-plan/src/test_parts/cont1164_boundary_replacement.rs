fn cont1164_boundary_replacement_case(mode:u64,n:usize,manual:bool,crash:Option<u8>,late:bool) {
    use kernel_durability::{RelationDataRetention805,NativeBoundaryPinRequest1156,NativeCarrierPinEdit1156};
    let base=2_164_000+mode*100;
    let (mut context,registry,a,b,eq)=two_relation_context();let c=sid(203);
    context.schema.define_relation(RelationDef{id:c,columns:vec![TypeExpr::Scalar(ScalarType::I64)],semantics:RelationSemantics::Bag{column_equivalences:vec![eq]}}).unwrap();
    let id=MaterializationId::new(u128::from(base+1));
    let query=RelExpr::JoinEq{left:Box::new(RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:0,right_column:0,equivalence:eq}),right:Box::new(RelExpr::Scan(c)),left_column:0,right_column:0,equivalence:eq};
    let row=vec![Value::I64(7)];let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (r,count) in [(a,1),(b,1),(c,n)] {let rows=vec![row.clone();count];model.relations.insert(r,rows.clone());physical.install(r,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(r,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec{id,query}],&registry).unwrap();
    let dir=durable_test_dir(&format!("cont1164-boundary-{mode}-{n}-{manual}-{crash:?}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};
    let options=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&options).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let commit=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,ordinal:u64,relation:SemanticId,add:usize,remove:usize,epoch:u64| {
        let delta=RelationDelta{inserted:vec![row.clone();add],removed:vec![row.clone();remove],result_type:RelExpr::Scan(relation).typecheck(&context,&registry).unwrap()};
        rt.commit_relation_data_with_retention807(ClientTransactionId::new(u128::from(base+ordinal)),&[RevisionRelationMutation{relation,delta:&delta,object_field_writes:&[],authorization:kernel_durability::DurableRelationAuthorization::default()}],RevisionId::new(base+ordinal),RelationDataRetention805::UntilEpoch(epoch)).unwrap();
    };
    let coords=|head:&RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>|{let RuntimeMaterializationState::DeferredPhysicalObservation(v)=head.materialization(id).unwrap()else{panic!("uniform owner required")};v.test_key_product_coordinates1127(n*2).unwrap()};
    let initial=coords(&native.snapshot().unwrap());assert_eq!(initial.len(),n);
    commit(&native,1,b,1,0,10);let boundary=native.snapshot().unwrap();let all=coords(&boundary);assert_eq!(all.len(),2*n);assert_eq!(&all[..n],initial.as_slice());
    commit(&native,2,c,0,n/2,20);let head=native.snapshot().unwrap();let live=coords(&head);assert_eq!(live,all[n..]);
    let b1=head.physical_direct_root().relation(c).unwrap().occurrence().iter_occurrence_handles_in_logical_order().collect::<BTreeSet<_>>();
    let absent=live.iter().map(|(h,_)|h[2]).filter(|h|!b1.contains(h)).collect::<BTreeSet<_>>();assert_eq!(absent.len(),n/2);
    let request=NativeBoundaryPinRequest1156{relation:c,handle:*absent.iter().next().unwrap(),consumer:MaterializationId::new(id.raw()+1),role:77};
    let manual_requests=if manual{std::slice::from_ref(&request)}else{&[]};
    let (cut,pins)=native.publish_partial_replay_cut_with_product_and_manual_pins1165(10,&[id],manual_requests).unwrap();
    let original=pins.iter().find(|p|p.query_managed1161()).unwrap().generation();
    assert_eq!(cut.generation,original+1);assert_eq!(pins.len(),n+2+usize::from(manual));
    assert!(pins.iter().all(|p|p.origin_generation1164()==original&&!p.is_boundary_replacement1164()));
    let managed=pins.iter().filter(|p|p.query_managed1161()).copied().collect::<Vec<_>>();
    let manual_pin=pins.iter().find(|p|!p.query_managed1161()).copied();
    native.compact_obsolete_generations_rowless456().unwrap();
    let disk_bytes=||if mode==0{std::fs::read_dir(&file).unwrap().map(|entry|entry.unwrap().metadata().unwrap().len()).sum::<u64>()}else{std::fs::metadata(&file).unwrap().len()};
    let before=disk_bytes();
    drop(native);let (mut store,_)=parallel_history_h0001_store(&file,mode);assert!(store.test_historical_carrier_generation_exists1164(original).unwrap());store.test_replacement_proof_negatives1164(managed[0]).unwrap();drop(store);
    let mut native=cont1115_bootstrap_open(&file,mode);
    if late {native.checkpoint_rowless458().unwrap();native.compact_obsolete_generations_rowless456().unwrap();}
    let published=if let Some(point)=crash {
        let marker=file.with_extension("replace-marker");drop(native);
        let mut child=std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact","tests::cont1164_boundary_replacement_worker","--nocapture"])
            .env("CONT1164_PATH",&file).env("CONT1164_MODE",mode.to_string()).env("CONT1164_ORIGIN",original.to_string()).env("CONT1164_POINT",point.to_string()).env("CONT1164_MARKER",&marker).spawn().unwrap();
        let until=std::time::Instant::now()+std::time::Duration::from_secs(30);
        while !marker.is_file(){if let Some(status)=child.try_wait().unwrap(){panic!("replacement child exited {mode}/{point}: {status}");}if std::time::Instant::now()>=until{child.kill().unwrap();child.wait().unwrap();panic!("replacement marker timeout");}std::thread::sleep(std::time::Duration::from_millis(5));}
        child.kill().unwrap();let status=child.wait().unwrap();#[cfg(unix)]{use std::os::unix::process::ExitStatusExt;assert_eq!(status.signal(),Some(9));}assert!(!status.success());std::fs::remove_file(marker).unwrap();
        native=cont1115_bootstrap_open(&file,mode);let refs=native.historical_carrier_pins1156().unwrap();
        let published=refs.iter().filter(|p|p.query_managed1161()).all(|p|p.is_boundary_replacement1164());
        assert!(published||refs.iter().filter(|p|p.query_managed1161()).all(|p|!p.is_boundary_replacement1164()));
        cont1156_assert_pin_publication(point,published);published
    }else{false};
    let start=std::time::Instant::now();let (receipt,replaced)=native.replace_product_query_boundary_pins1165(original).unwrap();let elapsed=start.elapsed();
    assert_eq!(receipt.is_some(),!published);assert_eq!(replaced.len(),if published{0}else{managed.len()});
    let actual=native.historical_carrier_pins1156().unwrap();assert_eq!(actual.len(),pins.len());
    for old in &managed {let new=actual.iter().find(|p|p.id()==old.id()).unwrap();assert!(new.is_boundary_replacement1164());assert_eq!(new.generation(),original);assert_eq!(new.retained_generation1164(),None);assert_eq!(new.origin_generation1164(),old.origin_generation1164());assert_eq!(new.origin_checkpoint1164(),old.origin_checkpoint1164());assert_eq!(new.origin_head1164(),old.origin_head1164());assert_eq!((new.boundary(),new.birth(),new.relation(),new.handle(),new.consumer(),new.role()),(old.boundary(),old.birth(),old.relation(),old.handle(),old.consumer(),old.role()));}
    if let Some(pin)=manual_pin {assert!(actual.contains(&pin));}
    assert_eq!(native.replace_product_query_boundary_pins1165(original).unwrap(),(None,vec![]));
    assert_eq!(coords(&native.snapshot().unwrap()),live);assert_eq!(coords(&boundary),all);assert_eq!(coords(&head),live);
    drop(boundary);drop(head);native.compact_obsolete_generations_rowless456().unwrap();drop(native);
    let (mut store,_)=parallel_history_h0001_store(&file,mode);assert_eq!(store.test_historical_carrier_generation_exists1164(original).unwrap(),manual);assert!(!store.test_historical_carrier_generation_exists1164(cut.generation).unwrap());drop(store);
    let native=cont1115_bootstrap_open(&file,mode);assert_eq!(coords(&native.snapshot().unwrap()),live);
    if let Some(pin)=manual_pin {native.edit_historical_carrier_pins1156(&[NativeCarrierPinEdit1156::Release(pin)]).unwrap();native.compact_obsolete_generations_rowless456().unwrap();}
    drop(native);let (mut store,_)=parallel_history_h0001_store(&file,mode);assert!(!store.test_historical_carrier_generation_exists1164(original).unwrap());assert!(!store.test_historical_carrier_generation_exists1164(cut.generation).unwrap());drop(store);
    let after=disk_bytes();
    let native=cont1115_bootstrap_open(&file,mode);assert_eq!(coords(&native.snapshot().unwrap()),live);
    commit(&native,3,c,0,n/2,30);assert!(coords(&native.snapshot().unwrap()).is_empty());
    let (_,retired)=native.retire_dead_product_query_pins1165().unwrap();assert_eq!(retired.len(),managed.len());
    native.compact_obsolete_generations_rowless456().unwrap();drop(native);
    let (mut store,_)=parallel_history_h0001_store(&file,mode);assert!(!store.test_historical_carrier_generation_exists1164(cut.generation).unwrap());drop(store);
    let cold=cont1115_bootstrap_open(&file,mode);assert!(coords(&cold.snapshot().unwrap()).is_empty());assert!(cold.historical_carrier_pins1156().unwrap().is_empty());drop(cold);
    if mode==0{std::fs::remove_dir_all(&file).unwrap()}else{std::fs::remove_file(&file).unwrap()};
    println!("CONT1164_REPLACE mode={mode} n={n} manual={manual} late={late} crash={crash:?} absent_head={} managed={} before_bytes={before} after_bytes={after} replace_ms={:.3} PASS",absent.len(),managed.len(),elapsed.as_secs_f64()*1000.0);
}
#[test]
fn cont1164_boundary_replacement_matrix(){for mode in 0..3{for manual in [false,true]{cont1164_boundary_replacement_case(mode,4,manual,None,false);}}}
#[test]
fn cont1164_boundary_replacement_late_matrix(){for mode in 0..3{cont1164_boundary_replacement_case(mode,4,true,None,true);}}
#[test]
fn cont1164_boundary_replacement_n4096(){cont1164_boundary_replacement_case(1,4096,false,None,false);}
#[test]
#[cfg(target_os="linux")]
fn cont1164_boundary_replacement_crash_matrix(){for mode in 0..3{for point in 0..7{cont1164_boundary_replacement_case(mode,4,false,Some(point),false);}}}
#[test]
fn cont1164_boundary_replacement_worker(){
    let Some(file)=std::env::var_os("CONT1164_PATH") else{return;};
    let mode=std::env::var("CONT1164_MODE").unwrap().parse().unwrap();let origin=std::env::var("CONT1164_ORIGIN").unwrap().parse().unwrap();let point=std::env::var("CONT1164_POINT").unwrap().parse().unwrap();let marker=std::path::PathBuf::from(std::env::var_os("CONT1164_MARKER").unwrap());
    let native=cont1115_bootstrap_open(std::path::Path::new(&file),mode);native.test_replace_product_query_boundary_pins_crash1165(origin,point,&marker).unwrap();panic!("missed replacement crash boundary");
}
