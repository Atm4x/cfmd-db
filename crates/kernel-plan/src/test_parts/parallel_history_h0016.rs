#[test]
fn parallel_history_h0016_native_partial_cut() {
    for mode in 0..3 { parallel_history_h0017_partial_profile(mode, None, false, false); }
}

fn parallel_history_h0017_partial_profile(mode: u64, crash: Option<u8>, successor: bool, archived: bool) {
    use kernel_durability::{RelationDataRetention805, DurableTransactionOutcome};
    let base = 1_960_000 + mode * 100;
    let (mut context, registry, left, right, eq) = two_relation_context();
    context.schema = Schema::new(context.schema.revision);
    for relation in [left,right] {
        context.schema.define_relation(RelationDef { id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::I64); 2],
            semantics: RelationSemantics::Bag { column_equivalences: vec![eq; 2] },
        }).unwrap();
    }
    let id = MaterializationId::new(u128::from(base + 1_u64));
    let query = cont1131_tree_queries(left,right,eq,true)[0].clone();
    let row = |key| vec![Value::I64(key % 2), Value::I64(key)];
    let mut model = kernel_model::FiniteModel::default();
    let mut physical = PhysicalStore::default();
    let mut layouts = BTreeMap::new();
    for relation in [left,right] {
        let rows = [7,8,7,9].into_iter().map(row).collect::<Vec<_>>();
        model.relations.insert(relation,rows.clone());
        physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();
        layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);
    }
    let revision = kernel_revision::Revision::build(RevisionId::new(base), &context, &registry,
        kernel_model::DatabaseState {model,..Default::default()}).unwrap();
    let bundle = RuntimeRevisionBundle::build(revision,physical,layouts,
        &[RuntimeMaterializationSpec{id,query:query.clone()}], &registry).unwrap();
    let mut oracle = cont1131_tree_coordinates(bundle.physical_direct_root(),left,right,0,true);
    let dir = durable_test_dir(&format!("h0017-native-partial-cut-{mode}"));
    let path = if mode == 0 { dir.clone() } else { dir.with_extension("cfmd") };
    let full = DurableRuntime::create_with_storage_options(bundle,&path,&registry,
        &RuntimeStorageOptions::new(if mode == 0 { RuntimeDurabilityBackend::Directory } else { RuntimeDurabilityBackend::SingleFile })
            .with_encryption(cont1115_bootstrap_encryption(mode))).unwrap();
    full.checkpoint().unwrap();
    let mut native = full.into_rowless_authority().unwrap();
    let mut saved_boundary = None;
    for (ordinal,(relation,key,insert,retention)) in [
        (right,7,true,RelationDataRetention805::UntilEpoch(10)),
        (left,8,true,RelationDataRetention805::UntilEpoch(10)),
        (right,7,false,RelationDataRetention805::UntilEpoch(20)),
    ].into_iter().enumerate() {
        let before = native.snapshot().unwrap();
        let old = cont1131_tree_coordinates(before.physical_direct_root(),left,right,0,true);
        let target=RevisionId::new(base+ordinal as u64+1);
        let delta=RelationDelta { inserted: if insert { vec![row(key)] } else { vec![] },
            removed: if insert { vec![] } else { vec![row(key)] },
            result_type: RelExpr::Scan(relation).typecheck(&context,&registry).unwrap() };
        drop(before);
        native.commit_relation_data_with_retention807(ClientTransactionId::new(u128::from(base+10+ordinal as u64)),
            &[RevisionRelationMutation{relation,delta:&delta,object_field_writes:&[],authorization:kernel_durability::DurableRelationAuthorization::default()}],
            target,retention).unwrap();
        let snap=native.snapshot().unwrap();
        let new=cont1131_tree_coordinates(snap.physical_direct_root(),left,right,0,true);
        for (_,value) in cont1127_coordinate_surplus(&old,&new) {
            let pos=oracle.iter().position(|v|v.1==value).unwrap(); oracle.remove(pos);
        }
        oracle.extend(cont1127_coordinate_surplus(&new,&old));
        cont1127_check_coordinates(snap.materialization(id).unwrap(),&oracle);
        if ordinal == 1 {
            let physical=kernel_durability::DurablePhysicalCheckpointImage{revision:target,schema_revision:context.schema.revision,
                relations:snap.physical_direct_root().durable_physical_images324().unwrap()};
            let causal=snap.root().durable_causal_checkpoint416(&physical,&registry).unwrap().unwrap();
            assert!(causal.images[0].is_key_product1136());
            saved_boundary=Some((physical,causal));
        }
        drop(snap);
        if archived {
            native.checkpoint_rowless458().unwrap();
            native.compact_obsolete_generations_rowless456().unwrap();
            drop(native);
            native=cont1115_bootstrap_open(&path,mode);
        }
    }
    let head=RevisionId::new(base+3); let boundary=RevisionId::new(base+2);
    drop(native);
    let (store,scan)=parallel_history_h0001_store(&path,mode);
    let old_generation=store.generation();
    let original_suffix=if archived {
        let source=store.early_source_transcript1034().unwrap().unwrap();
        assert_eq!(source.recovery_scan().committed().len(),3);
        assert_eq!(store.early_source_segments1034().unwrap().iter().map(|s|s.source_generations).sum::<u64>(),3);
        source.recovery_scan().committed()[2].descriptor.clone()
    } else {scan.committed()[2].descriptor.clone()};
    drop(store);
    let mut native=cont1115_bootstrap_open(&path,mode);
    assert!(native.publish_partial_replay_cut_h0016(9).is_err());
    let published = if let Some(point) = crash {
        drop(native);
        let marker=path.with_extension("h0017-crash-marker");
        let mut child=std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact","tests::parallel_history_h0017_partial_crash_worker","--nocapture"])
            .env("CFMD_H0017_PARTIAL_PATH",&path).env("CFMD_H0017_PARTIAL_MODE",mode.to_string())
            .env("CFMD_H0017_PARTIAL_POINT",point.to_string()).env("CFMD_H0017_PARTIAL_MARKER",&marker)
            .spawn().unwrap();
        let until=std::time::Instant::now()+std::time::Duration::from_secs(30);
        while !marker.is_file() {
            if let Some(status)=child.try_wait().unwrap(){panic!("partial crash child exited {mode}/{point}: {status}");}
            if std::time::Instant::now()>=until {child.kill().unwrap();child.wait().unwrap();panic!("partial crash marker timeout {mode}/{point}");}
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        child.kill().unwrap();
        let status=child.wait().unwrap();
        #[cfg(unix)] { use std::os::unix::process::ExitStatusExt; assert_eq!(status.signal(),Some(9)); }
        assert!(!status.success());
        std::fs::remove_file(marker).unwrap();
        let (store,scan)=parallel_history_h0001_store(&path,mode);
        let published=store.generation()==old_generation+1;
        assert!(published || store.generation()==old_generation);
        if point<5 {assert!(!published);} if point==6 {assert!(published);}
        assert_eq!(scan.durable_revision(),head);
        if archived && !published {
            assert!(scan.committed().is_empty());
            let source=store.early_source_transcript1034().unwrap().unwrap();
            assert_eq!(source.recovery_scan().committed().len(),3);
            assert_eq!(source.recovery_scan().committed().last().unwrap().descriptor,original_suffix);
        } else {
            assert_eq!(scan.committed().last().unwrap().descriptor, original_suffix);
            assert_eq!(scan.committed().len(),if published{1}else{3});
        }
        assert_eq!(store.causal_coverage_root(),if published{boundary}else{RevisionId::new(base)});
        assert_eq!(store.transaction_outcome(ClientTransactionId::new(u128::from(base+10))),if published{
            DurableTransactionOutcome::RetryHistoryExpired}else{DurableTransactionOutcome::Committed{target_revision:RevisionId::new(base+1)}});
        assert_eq!(store.current_persisted_material1047().unwrap().replay_cut_authority_h0001().is_some(),published);
        drop(store);
        native=cont1115_bootstrap_open(&path,mode);
        cont1127_check_coordinates(native.snapshot().unwrap().materialization(id).unwrap(),&oracle);
        println!("H0017_PARTIAL_CRASH profile={mode} archived={archived} point={point} published={published} PASS");
        published
    } else {false};
    let receipt=if published {kernel_durability::DurableGenerationReceipt{base_revision:boundary,generation:old_generation+1}}
        else {native.publish_partial_replay_cut_h0016(10).unwrap()};
    assert_eq!(receipt.base_revision,boundary);
    let before_compaction = std::fs::metadata(&path).unwrap().len();
    native.compact_obsolete_generations_rowless456().unwrap();
    if mode == 0 { assert!(!path.join(format!("causal-{old_generation:020}.cfna")).exists()); }
    else { assert!(std::fs::metadata(&path).unwrap().len() < before_compaction); }
    drop(native);
    let (physical,causal)=saved_boundary.unwrap();
    for _ in 0..2 {
        let (store,scan)=parallel_history_h0001_store(&path,mode);
        assert_eq!(store.causal_coverage_root(),boundary);
        assert_eq!(scan.base_revision(),boundary); assert_eq!(scan.durable_revision(),head);
        assert_eq!(scan.committed().len(),1); assert_eq!(scan.committed()[0].descriptor,original_suffix);
        assert_eq!(store.transaction_outcome(ClientTransactionId::new(u128::from(base+10))),DurableTransactionOutcome::RetryHistoryExpired);
        assert_eq!(store.transaction_outcome(ClientTransactionId::new(u128::from(base+12))),DurableTransactionOutcome::Committed{target_revision:head});
        let material=store.current_persisted_material1047().unwrap();
        assert_eq!(material.exact_physical_checkpoint721(),Some(&physical));
        assert_eq!(material.certify_replay_cut_h0001(&causal),Ok(1));
        let proof=material.replay_cut_authority_h0001().unwrap();
        assert_eq!(proof.source_generation(),old_generation);assert_eq!(proof.target_revision(),boundary);assert_eq!(proof.commits(),2);assert!(proof.is_partial_h0016());
        let bytes=&causal.images[0].bytes;
        let frontier=u64::from_le_bytes(bytes[32..40].try_into().unwrap());
        let mut forged=causal.clone();
        forged.images[0]=kernel_durability::DurableCausalCheckpoint416::encode_key_product1187(&physical,id,&query,frontier+1,&bytes[72..bytes.len()-32]).unwrap();
        assert!(forged.validate416(&physical,material.materializations721()).is_ok());
        assert!(material.certify_replay_cut_h0001(&forged).is_err());
        assert!(store.early_source_transcript1034().unwrap().is_none());
        drop(material);drop(store);
        let cold=cont1115_bootstrap_open(&path,mode);
        let snap=cold.snapshot().unwrap();assert_eq!(snap.revision_id(),head);
        cont1127_check_coordinates(snap.materialization(id).unwrap(),&oracle);
        let inverse=cold.source_head_inverse_requirements640(&snap).unwrap().unwrap();
        assert_eq!(inverse.target_revision,head);assert_eq!(inverse.requirements.len(),1);
    }
    println!("H0017_PARTIAL profile={} archived={} prefix=2 retained=1 mass={} PASS",mode,archived,oracle.len());
    let native=cont1115_bootstrap_open(&path,mode);
    let before=native.snapshot().unwrap();
    let second_physical=kernel_durability::DurablePhysicalCheckpointImage{revision:head,schema_revision:context.schema.revision,
        relations:before.physical_direct_root().durable_physical_images324().unwrap()};
    let second_causal=before.root().durable_causal_checkpoint416(&second_physical,&registry).unwrap().unwrap();
    let old=cont1131_tree_coordinates(before.physical_direct_root(),left,right,0,true);
    drop(before);
    let target=RevisionId::new(base+4);
    let delta=RelationDelta{inserted:vec![row(9)],removed:vec![],result_type:RelExpr::Scan(left).typecheck(&context,&registry).unwrap()};
    native.commit_relation_data_with_retention807(ClientTransactionId::new(u128::from(base+13)),
        &[RevisionRelationMutation{relation:left,delta:&delta,object_field_writes:&[],authorization:kernel_durability::DurableRelationAuthorization::default()}],target,RelationDataRetention805::Forever).unwrap();
    let after=native.snapshot().unwrap();
    let new=cont1131_tree_coordinates(after.physical_direct_root(),left,right,0,true);
    for (_,value) in cont1127_coordinate_surplus(&old,&new) {let pos=oracle.iter().position(|v|v.1==value).unwrap();oracle.remove(pos);}
    oracle.extend(cont1127_coordinate_surplus(&new,&old));
    drop(after);
    if archived {
        native.checkpoint_rowless458().unwrap();
        native.compact_obsolete_generations_rowless456().unwrap();
    }
    let second=native.publish_partial_replay_cut_h0016(20).unwrap();
    assert_eq!(second.base_revision,head);
    let before_compaction = std::fs::metadata(&path).unwrap().len();
    native.compact_obsolete_generations_rowless456().unwrap();
    if mode == 0 { assert!(!path.join(format!("causal-{:020}.cfna",receipt.generation)).exists()); }
    else { assert!(std::fs::metadata(&path).unwrap().len() < before_compaction); }
    drop(native);
    let (store,scan)=parallel_history_h0001_store(&path,mode);
    assert_eq!(scan.base_revision(),head);assert_eq!(scan.durable_revision(),target);assert_eq!(scan.committed().len(),1);
    let material=store.current_persisted_material1047().unwrap();
    assert_eq!(material.exact_physical_checkpoint721(),Some(&second_physical));
    assert_eq!(material.certify_replay_cut_h0001(&second_causal),Ok(1));
    assert!(material.replay_cut_authority_h0001().unwrap().is_partial_h0016());
    assert_eq!(store.transaction_outcome(ClientTransactionId::new(u128::from(base+12))),DurableTransactionOutcome::RetryHistoryExpired);
    drop(material);drop(store);
    let cold=cont1115_bootstrap_open(&path,mode);
    cont1127_check_coordinates(cold.snapshot().unwrap().materialization(id).unwrap(),&oracle);
    if successor {
        cold.checkpoint_rowless458().unwrap();
        cold.compact_obsolete_generations_rowless456().unwrap();
        drop(cold);
        let (store,scan)=parallel_history_h0001_store(&path,mode);
        assert_eq!(scan.base_revision(),target);
        assert!(scan.committed().is_empty());
        let archive=store.early_source_transcript1034().unwrap().unwrap();
        assert!(archive.replay_cut_authority_h0001().unwrap().is_partial_h0016());
        assert_eq!(archive.recovery_scan().committed().len(),1);
        drop(store);
        let cold=cont1115_bootstrap_open(&path,mode);
        cont1127_check_coordinates(cold.snapshot().unwrap().materialization(id).unwrap(),&oracle);
        assert_eq!(cold.release_causal_history_rowless938().unwrap().unwrap().base_revision,target);
        cold.compact_obsolete_generations_rowless456().unwrap();
        drop(cold);
        let (store,scan)=parallel_history_h0001_store(&path,mode);
        assert_eq!(scan.base_revision(),target);
        assert!(store.early_source_transcript1034().unwrap().is_none());
        assert!(!store.current_persisted_material1047().unwrap().replay_cut_authority_h0001().unwrap().is_partial_h0016());
        assert_eq!(store.transaction_outcome(ClientTransactionId::new(u128::from(base+12))),DurableTransactionOutcome::RetryHistoryExpired);
        drop(store);
        let cold=cont1115_bootstrap_open(&path,mode);
        cont1127_check_coordinates(cold.snapshot().unwrap().materialization(id).unwrap(),&oracle);
        drop(cold);
        println!("H0017_PARTIAL_SUCCESSOR profile={mode} PASS");
    } else {drop(cold);}
    println!("H0017_PARTIAL_RECUT profile={} archived={} prefix=1 retained=1 mass={} PASS",mode,archived,oracle.len());
    if mode == 0 { std::fs::remove_dir_all(path).unwrap(); } else { std::fs::remove_file(path).unwrap(); }
}

#[cfg(target_os="linux")]
#[test]
fn parallel_history_h0017_partial_crash_worker() {
    let Some(path)=std::env::var_os("CFMD_H0017_PARTIAL_PATH") else {return;};
    let mode=std::env::var("CFMD_H0017_PARTIAL_MODE").unwrap().parse().unwrap();
    let point=std::env::var("CFMD_H0017_PARTIAL_POINT").unwrap().parse().unwrap();
    let marker=std::path::PathBuf::from(std::env::var_os("CFMD_H0017_PARTIAL_MARKER").unwrap());
    let native=cont1115_bootstrap_open(std::path::Path::new(&path),mode);
    native.test_publish_partial_replay_cut_crash_h0017(10,point,&marker).unwrap();
    panic!("partial publication missed killpoint {point}");
}

#[cfg(target_os="linux")]
#[test]
fn parallel_history_h0017_partial_crash_matrix() {
    for mode in 0..3 {for point in 0..7 {parallel_history_h0017_partial_profile(mode,Some(point),false,false);}}
}

#[test]
fn parallel_history_h0017_partial_successor() {
    for mode in 0..3 {parallel_history_h0017_partial_profile(mode,None,true,false);}
}

#[test]
fn parallel_history_h0017_archived_partial_cut() {
    for mode in 0..3 {parallel_history_h0017_partial_profile(mode,None,true,true);}
}

#[cfg(target_os="linux")]
#[test]
fn parallel_history_h0017_archived_partial_crash_matrix() {
    for mode in 0..3 {for point in 0..7 {parallel_history_h0017_partial_profile(mode,Some(point),false,true);}}
}

#[test]
fn cont1156_native_carrier_pin_matrix() {
    for mode in 0..3 { for archived in [false,true] { cont1156_native_pin_profile(mode,archived,None); } }
}

fn cont1156_native_pin_profile(mode: u64, archived: bool, crash: Option<(u8,u8)>) {
    use kernel_durability::{RelationDataRetention805, NativeBoundaryPinRequest1156, NativeCarrierPinEdit1156};
    let base = 2_156_000 + mode * 100;
    let (mut context, registry, left, right, eq) = two_relation_context();
    context.schema = Schema::new(context.schema.revision);
    for relation in [left,right] {
        context.schema.define_relation(RelationDef { id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::I64); 2],
            semantics: RelationSemantics::Bag { column_equivalences: vec![eq; 2] },
        }).unwrap();
    }
    let id = MaterializationId::new(u128::from(base + 1_u64));
    let query = cont1131_tree_queries(left,right,eq,true)[0].clone();
    let row = |key| vec![Value::I64(key % 2), Value::I64(key)];
    let mut model = kernel_model::FiniteModel::default();
    let mut physical = PhysicalStore::default();
    let mut layouts = BTreeMap::new();
    for relation in [left,right] {
        let rows = [7,8,7,9].into_iter().map(row).collect::<Vec<_>>();
        model.relations.insert(relation,rows.clone());
        physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();
        layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);
    }
    let revision = kernel_revision::Revision::build(RevisionId::new(base), &context, &registry,
        kernel_model::DatabaseState {model,..Default::default()}).unwrap();
    let bundle = RuntimeRevisionBundle::build(revision,physical,layouts,
        &[RuntimeMaterializationSpec{id,query:query.clone()}], &registry).unwrap();
    let mut oracle = cont1131_tree_coordinates(bundle.physical_direct_root(),left,right,0,true);
    let dir = durable_test_dir(&format!("cont1156-native-carrier-pin-{mode}"));
    let path = if mode == 0 { dir.clone() } else { dir.with_extension("cfmd") };
    let full = DurableRuntime::create_with_storage_options(bundle,&path,&registry,
        &RuntimeStorageOptions::new(if mode == 0 { RuntimeDurabilityBackend::Directory } else { RuntimeDurabilityBackend::SingleFile })
            .with_encryption(cont1115_bootstrap_encryption(mode))).unwrap();
    full.checkpoint().unwrap();
    let mut native = full.into_rowless_authority().unwrap();
    for (ordinal,(relation,key,insert,retention)) in [
        (right,7,true,RelationDataRetention805::UntilEpoch(10)),
        (left,8,true,RelationDataRetention805::UntilEpoch(10)),
        (right,7,false,RelationDataRetention805::UntilEpoch(20)),
    ].into_iter().enumerate() {
        let before = native.snapshot().unwrap();
        let old = cont1131_tree_coordinates(before.physical_direct_root(),left,right,0,true);
        let target=RevisionId::new(base+ordinal as u64+1);
        let delta=RelationDelta { inserted: if insert { vec![row(key)] } else { vec![] },
            removed: if insert { vec![] } else { vec![row(key)] },
            result_type: RelExpr::Scan(relation).typecheck(&context,&registry).unwrap() };
        drop(before);
        native.commit_relation_data_with_retention807(ClientTransactionId::new(u128::from(base+10+ordinal as u64)),
            &[RevisionRelationMutation{relation,delta:&delta,object_field_writes:&[],authorization:kernel_durability::DurableRelationAuthorization::default()}],
            target,retention).unwrap();
        let snap=native.snapshot().unwrap();
        let new=cont1131_tree_coordinates(snap.physical_direct_root(),left,right,0,true);
        for (_,value) in cont1127_coordinate_surplus(&old,&new) {
            let pos=oracle.iter().position(|v|v.1==value).unwrap(); oracle.remove(pos);
        }
        oracle.extend(cont1127_coordinate_surplus(&new,&old));
        cont1127_check_coordinates(snap.materialization(id).unwrap(),&oracle);
        drop(snap);
        if archived {
            native.checkpoint_rowless458().unwrap();
            native.compact_obsolete_generations_rowless456().unwrap();
            drop(native);
            native=cont1115_bootstrap_open(&path,mode);
        }
    }
    let head=RevisionId::new(base+3); let boundary=RevisionId::new(base+2);
    drop(native);
    let (store,_scan)=parallel_history_h0001_store(&path,mode);
    let old_generation=store.generation();
    drop(store);
    let mut native=cont1115_bootstrap_open(&path,mode);
    let dependencies=native.audit_original_relation_carrier_dependencies807(10).unwrap();
    let crossing=&dependencies.crossing_inverse_preimages[0];
    let birth=dependencies.boundary_carriers_h0015().iter().find(|x| x.owner()==kernel_model::CarrierOwner::Relation(left) && x.source_revision()==boundary).unwrap();
    let requests=[NativeBoundaryPinRequest1156{relation:right,handle:crossing.occurrence(),consumer:id,role:1},
        NativeBoundaryPinRequest1156{relation:left,handle:birth.occurrence(),consumer:id,role:2}];
    let mut forged=requests[0]; forged.handle.generation+=1_000;
    assert!(native.publish_partial_replay_cut_with_pins1156(10,&[requests[0],forged]).is_err());
    assert!(native.historical_carrier_pins1156().unwrap().is_empty());
    let acquired=if let Some((0,point))=crash {
        drop(native);
        cont1156_native_pin_kill(&path,mode,0,point);
        let (store,scan)=parallel_history_h0001_store(&path,mode);
        let published=store.generation()==old_generation+1;
        assert!(published || store.generation()==old_generation);
        assert_eq!(scan.durable_revision(),head);
        assert_eq!(store.causal_coverage_root(),if published {boundary} else {RevisionId::new(base)});
        cont1156_assert_pin_publication(point,published);
        drop(store);
        native=cont1115_bootstrap_open(&path,mode);
        let mut pins=native.historical_carrier_pins1156().unwrap();
        pins.sort_by_key(|p|p.role());
        assert_eq!(pins.len(),if published {2} else {0});
        if published { Some((kernel_durability::DurableGenerationReceipt {base_revision:boundary,generation:old_generation+1},pins)) } else {None}
    } else {None};
    let (receipt,pins)=acquired.unwrap_or_else(||native.publish_partial_replay_cut_with_pins1156(10,&requests).unwrap());
    assert_eq!(receipt.base_revision,boundary);
    if crash.is_none() {assert_eq!(receipt.generation,old_generation+1);} else {assert!(receipt.generation>old_generation);}
    assert_eq!(pins.len(),2);
    for (pin,request) in pins.iter().zip(requests) {
        assert_eq!(pin.generation(),old_generation); assert_eq!(pin.boundary(),boundary);
        assert_eq!(pin.handle(),request.handle); assert_eq!(pin.relation(),request.relation);
        assert_eq!(pin.consumer(),id); assert_eq!(pin.role(),request.role);
    }
    assert_eq!(pins[0].birth(),crossing.source_revision()); assert_eq!(pins[1].birth(),boundary);
    native.compact_obsolete_generations_rowless456().unwrap();
    drop(native);
    let mut native=cont1115_bootstrap_open(&path,mode);
    cont1127_check_coordinates(native.snapshot().unwrap().materialization(id).unwrap(),&oracle);
    assert_eq!(native.snapshot().unwrap().revision_id(),head);
    let actual=native.historical_carrier_pins1156().unwrap(); assert_eq!(actual.len(),2); assert!(pins.iter().all(|p|actual.contains(p)));
    if mode==0 { assert!(path.join(format!("causal-{old_generation:020}.cfna")).exists()); }
    let new_consumer=MaterializationId::new(id.raw()+1);
    let edited=if let Some((1,point))=crash {
        drop(native);
        cont1156_native_pin_kill(&path,mode,1,point);
        let (store,scan)=parallel_history_h0001_store(&path,mode);
        let published=store.generation()==receipt.generation+1;
        assert!(published || store.generation()==receipt.generation);
        assert_eq!(scan.durable_revision(),head);
        cont1156_assert_pin_publication(point,published);
        drop(store);
        native=cont1115_bootstrap_open(&path,mode);
        let refs=native.historical_carrier_pins1156().unwrap();
        assert!(refs.contains(&pins[1]));
        assert_eq!(refs.contains(&pins[0]),!published);
        assert_eq!(refs.len(),if published {3} else {2});
        if published {let mut new=refs.into_iter().filter(|p|p.role()>2).collect::<Vec<_>>();new.sort_by_key(|p|p.role());Some(new)} else {None}
    } else {None};
    let next=edited.unwrap_or_else(||native.edit_historical_carrier_pins1156(&[
        NativeCarrierPinEdit1156::Transfer{source:pins[0],consumer:new_consumer,role:3},
        NativeCarrierPinEdit1156::Copy{source:pins[1],consumer:new_consumer,role:4},
    ]).unwrap().1);
    assert_eq!(next.len(),2);
    for (p,old) in next.iter().zip(&pins) { assert_ne!(p.id(),old.id());assert_eq!(p.generation(),old_generation);assert_eq!(p.handle(),old.handle());assert_eq!(p.birth(),old.birth()); }
    assert!(native.edit_historical_carrier_pins1156(&[NativeCarrierPinEdit1156::Release(pins[0])]).is_err());
    assert!(native.edit_historical_carrier_pins1156(&[NativeCarrierPinEdit1156::Release(next[0]),NativeCarrierPinEdit1156::Release(next[0])]).is_err());
    assert!(native.publish_partial_replay_cut_h0016(20).is_err());
    let before=native.snapshot().unwrap();
    let old=cont1131_tree_coordinates(before.physical_direct_root(),left,right,0,true);
    drop(before);
    let head=RevisionId::new(base+4);
    let delta=RelationDelta{inserted:vec![row(9)],removed:vec![],result_type:RelExpr::Scan(left).typecheck(&context,&registry).unwrap()};
    native.commit_relation_data_with_retention807(ClientTransactionId::new(u128::from(base+13)),
        &[RevisionRelationMutation{relation:left,delta:&delta,object_field_writes:&[],authorization:kernel_durability::DurableRelationAuthorization::default()}],head,RelationDataRetention805::Forever).unwrap();
    let after=native.snapshot().unwrap();
    let new=cont1131_tree_coordinates(after.physical_direct_root(),left,right,0,true);
    for (_,value) in cont1127_coordinate_surplus(&old,&new) {let pos=oracle.iter().position(|v|v.1==value).unwrap();oracle.remove(pos);}
    oracle.extend(cont1127_coordinate_surplus(&new,&old));
    cont1127_check_coordinates(after.materialization(id).unwrap(),&oracle);drop(after);
    assert_eq!(native.historical_carrier_pins1156().unwrap().len(),3);
    native.checkpoint_rowless458().unwrap(); native.compact_obsolete_generations_rowless456().unwrap(); drop(native);
    let native=cont1115_bootstrap_open(&path,mode);
    let actual=native.historical_carrier_pins1156().unwrap(); assert_eq!(actual.len(),3); assert!(actual.contains(&pins[1])); assert!(next.iter().all(|p|actual.contains(p)));
    cont1127_check_coordinates(native.snapshot().unwrap().materialization(id).unwrap(),&oracle);
    native.edit_historical_carrier_pins1156(&[NativeCarrierPinEdit1156::Release(pins[1]),NativeCarrierPinEdit1156::Release(next[0])]).unwrap();
    native.compact_obsolete_generations_rowless456().unwrap(); drop(native);
    let mut native=cont1115_bootstrap_open(&path,mode);
    assert_eq!(native.historical_carrier_pins1156().unwrap(),vec![next[1]]);
    if mode==0 { assert!(path.join(format!("causal-{old_generation:020}.cfna")).exists()); }
    let before=std::fs::metadata(&path).unwrap().len();
    let released=if let Some((2,point))=crash {
        drop(native);
        let (store,_)=parallel_history_h0001_store(&path,mode);
        let generation=store.generation();drop(store);
        cont1156_native_pin_kill(&path,mode,2,point);
        let (store,scan)=parallel_history_h0001_store(&path,mode);
        let published=store.generation()==generation+1;
        assert!(published || store.generation()==generation);
        assert_eq!(scan.durable_revision(),head);
        cont1156_assert_pin_publication(point,published);
        drop(store);
        native=cont1115_bootstrap_open(&path,mode);
        assert_eq!(native.historical_carrier_pins1156().unwrap(),if published {vec![]} else {vec![next[1]]});
        published
    } else {false};
    if !released {native.edit_historical_carrier_pins1156(&[NativeCarrierPinEdit1156::Release(next[1])]).unwrap();}
    native.compact_obsolete_generations_rowless456().unwrap();
    if mode==0 { assert!(!path.join(format!("causal-{old_generation:020}.cfna")).exists()); } else { assert!(std::fs::metadata(&path).unwrap().len()<before); }
    drop(native);
    let cold=cont1115_bootstrap_open(&path,mode); assert!(cold.historical_carrier_pins1156().unwrap().is_empty());
    cont1127_check_coordinates(cold.snapshot().unwrap().materialization(id).unwrap(),&oracle);
    println!("CONT1156_NATIVE_PIN profile={mode} archived={archived} crash={crash:?} exact_handles=2 transfer=1 copy=1 release=3 PASS");
    drop(cold);
    if mode==0 {std::fs::remove_dir_all(path).unwrap();} else {std::fs::remove_file(path).unwrap();}
}

fn cont1156_assert_pin_publication(point:u8,published:bool) {
    if point<5 {assert!(!published);} if point==6 {assert!(published);}
}

fn cont1156_native_pin_kill(path:&std::path::Path,mode:u64,stage:u8,point:u8) {
    let marker=path.with_extension("cont1156-pin-crash-marker");
    let mut child=std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact","tests::cont1156_native_pin_crash_worker","--nocapture"])
        .env("CONT1156_PIN_PATH",path).env("CONT1156_PIN_MODE",mode.to_string())
        .env("CONT1156_PIN_STAGE",stage.to_string()).env("CONT1156_PIN_POINT",point.to_string())
        .env("CONT1156_PIN_MARKER",&marker).spawn().unwrap();
    let until=std::time::Instant::now()+std::time::Duration::from_secs(30);
    while !marker.is_file() {
        if let Some(status)=child.try_wait().unwrap(){panic!("pin crash child exited {mode}/{stage}/{point}: {status}");}
        if std::time::Instant::now()>=until {child.kill().unwrap();child.wait().unwrap();panic!("pin crash marker timeout {mode}/{stage}/{point}");}
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    child.kill().unwrap();let status=child.wait().unwrap();
    #[cfg(unix)] {use std::os::unix::process::ExitStatusExt;assert_eq!(status.signal(),Some(9));}
    assert!(!status.success());std::fs::remove_file(marker).unwrap();
}

#[test]
fn cont1156_native_pin_crash_worker() {
    use kernel_durability::{NativeBoundaryPinRequest1156,NativeCarrierPinEdit1156};
    let Some(path)=std::env::var_os("CONT1156_PIN_PATH") else {return;};
    let path=std::path::PathBuf::from(path);
    let mode:u64=std::env::var("CONT1156_PIN_MODE").unwrap().parse().unwrap();
    let stage:u8=std::env::var("CONT1156_PIN_STAGE").unwrap().parse().unwrap();
    let point:u8=std::env::var("CONT1156_PIN_POINT").unwrap().parse().unwrap();
    let marker=std::path::PathBuf::from(std::env::var_os("CONT1156_PIN_MARKER").unwrap());
    let native=cont1115_bootstrap_open(&path,mode);
    let base=2_156_000+mode*100;
    let id=MaterializationId::new(u128::from(base+1));
    if stage==0 {
        let deps=native.audit_original_relation_carrier_dependencies807(10).unwrap();
        let crossing=&deps.crossing_inverse_preimages[0];
        let birth=deps.boundary_carriers_h0015().iter().find(|x|x.source_revision()==RevisionId::new(base+2)).unwrap();
        let request=|carrier:&kernel_model::Carrier,role| {
            let kernel_model::CarrierOwner::Relation(relation)=carrier.owner() else {panic!("not relation")};
            NativeBoundaryPinRequest1156{relation,handle:carrier.occurrence(),consumer:id,role}
        };
        native.test_publish_partial_replay_cut_with_pins_crash1156(10,&[request(crossing,1),request(birth,2)],point,&marker).unwrap();
    } else {
        let mut refs=native.historical_carrier_pins1156().unwrap();refs.sort_by_key(|p|p.role());
        let consumer=MaterializationId::new(id.raw()+1);
        let edits=if stage==1 {assert_eq!(refs.len(),2);vec![NativeCarrierPinEdit1156::Transfer{source:refs[0],consumer,role:3},NativeCarrierPinEdit1156::Copy{source:refs[1],consumer,role:4}]}
        else {assert_eq!(refs.len(),1);vec![NativeCarrierPinEdit1156::Release(refs[0])]};
        native.test_edit_historical_carrier_pins_crash1156(&edits,point,&marker).unwrap();
    }
    panic!("native pin publication did not hit crash marker");
}

#[test]
fn cont1156_native_pin_acquire_crash_matrix() {
    for mode in 0..3 {for archived in [false,true] {for point in 0..7 {cont1156_native_pin_profile(mode,archived,Some((0,point)));}}}
}
#[test]
fn cont1156_native_pin_edit_crash_matrix() {
    for mode in 0..3 {for archived in [false,true] {for stage in 1..3 {for point in 0..7 {cont1156_native_pin_profile(mode,archived,Some((stage,point)));}}}}
}
