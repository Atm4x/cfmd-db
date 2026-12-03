fn cont1161_cohort_lease_case(mode: u64, staged: bool, duplicate: bool) {
    let base = 2_161_200 + 100*mode + 10*u64::from(staged) + u64::from(duplicate);
    let (context,registry,relations,roots,bundle)=cont1159_mixed_bundle(base,4,1);
    let [a,left,right]=relations; let eq=sid(base+1);
    let mut queries=cont1160_cohort_queries(&roots);
    if !duplicate { queries.pop(); }
    let ids=(1..=queries.len() as u32).collect::<Vec<_>>();
    let dir=durable_test_dir(&format!("cont1161-lease-{mode}-{staged}-{duplicate}"));
    let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();
    let native=full.into_rowless_authority().unwrap();let initial=native.snapshot().unwrap();
    let original=RuntimeRelationalCausalObservation::issue_source_native_cohort1160(&ids,&queries,&initial,&registry).unwrap();
    let mut target=context.clone();target.schema=Schema::new(SchemaRevisionId::new(base+1));
    for (index,relation) in relations.into_iter().enumerate(){let def=context.schema.relation(relation).unwrap().clone();let ids=(0..def.columns.len()).map(|column|sid(base+30+index as u64*4+column as u64)).collect();target.schema.define_relation_with_column_ids(def,ids).unwrap();}
    let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],vec![
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:a,transform:RelExpr::Scan(a)}),
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:left,transform:RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(left)),column:0,value:Value::I64(10),equivalence:eq}}),
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:right,transform:RelExpr::Union{left:Box::new(RelExpr::Scan(right)),right:Box::new(RelExpr::Scan(right))}}),
    ]);
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+2)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+3)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let delta=RelationDelta{inserted:vec![vec![Value::I64(99),Value::I64(99)]],removed:vec![],result_type:RelExpr::Scan(right).typecheck(&context,&registry).unwrap()};
    let edits=[cont1154_edit(right,&delta)];let model=DurableModelDelta::default();
    let mut attempts=0;let mut charges=Vec::new();
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+40)),&context,&program,&complement,5,staged,|attempt,_|{
        attempts+=1;
        let before=native.test_lease_remaining1098().unwrap();
        if attempt==0 { assert_eq!(native.test_lease_building_i0005(),Some(!staged)); }
        if attempt<2 {
            let source=native.snapshot().unwrap();
            let issued=RuntimeRelationalCausalObservation::issue_source_native_cohort1160(&ids,&queries,&source,&registry).unwrap();
            let tx=ClientTransactionId::new(u128::from(base+21+attempt as u64));
            let commit=|tx,obs:&[RuntimeRelationalCausalObservation]|native.commit_current_schema_intent_guarded432(tx,source.revision_id(),context.revision(),&edits,&model,None,None,obs);
            assert!(commit(ClientTransactionId::new(u128::from(base+30+attempt as u64)),&issued[..issued.len()-1]).is_err());
            assert_eq!(native.test_lease_remaining1098(),Some(before));
            assert!(matches!(commit(tx,&issued).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
            let after=native.test_lease_remaining1098().expect("HEAD cohort must retain lease");
            assert_eq!(after.0,before.0-1);assert!(after.2<before.2&&after.3<before.3);
            charges.push((before.2-after.2,before.3-after.3));
            assert!(matches!(commit(tx,&issued).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));
            assert_eq!(native.test_lease_remaining1098(),Some(after));
            cont1160_check_cohort(&native.snapshot().unwrap(),RevisionId::new(source.revision_id().raw()+1),&issued,&registry);
        } else {
            let stale=RowlessMixedRevisionTransitionRequest465{source_revision:initial.revision_id(),source_semantic_revision:context.revision(),target_revision:RevisionId::new(base+1),mutations:&edits,model_delta:&model,client_guard_digest:None,guard_observation:None,relational_observations:&original,source_handle_transport:Some(crate::runtime_impl::SourceHandleTransport508{formation:&initial,coordinates:&[]})};
            assert!(native.commit_mixed_revision_source_issued465(ClientTransactionId::new(u128::from(base+39)),&stale).is_err());
            assert_eq!(native.test_lease_remaining1098(),Some(before));
        }
    }).unwrap();
    assert_eq!(attempts,3);assert_eq!(charges.len(),2);
    let head=native.snapshot().unwrap();assert_eq!(head.source_semantic_context460(),&target);
    let rows=head.physical_direct_root().relation(right).unwrap().ordered().unwrap();assert_eq!(rows.len(),12);
    drop(head);drop(initial);drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);cold.cont691_certify_cold_observations().unwrap();assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(right).unwrap().ordered().unwrap(),rows);drop(cold);
    if mode==0{std::fs::remove_dir_all(&file).unwrap()}else{std::fs::remove_file(&file).unwrap()};
    println!("CONT1161_HEAD_LEASE mode={mode} staged={staged} duplicate={duplicate} charges={charges:?} PASS");
}
#[test]
fn cont1161_cohort_head_lease_matrix(){for mode in 0..3{for staged in [false,true]{for duplicate in [false,true]{cont1161_cohort_lease_case(mode,staged,duplicate);}}}}

fn cont1161_uniform_query_pin_retirement_case(mode:u64,crash:Option<u8>) {
    use kernel_durability::RelationDataRetention805;
    {
        let base=2_161_700+mode*10;
        let (mut context,registry,a,b,eq)=two_relation_context();let c=sid(203);
        context.schema.define_relation(RelationDef{id:c,columns:vec![TypeExpr::Scalar(ScalarType::I64)],semantics:RelationSemantics::Bag{column_equivalences:vec![eq]}}).unwrap();
        let id=MaterializationId::new(u128::from(base+1));
        let query=RelExpr::JoinEq{left:Box::new(RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:0,right_column:0,equivalence:eq}),right:Box::new(RelExpr::Scan(c)),left_column:0,right_column:0,equivalence:eq};
        let row=vec![Value::I64(7)];let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
        for (r,rows) in [(a,vec![row.clone()]),(b,vec![row.clone();4]),(c,vec![vec![Value::I64(8)]])] {model.relations.insert(r,rows.clone());physical.install(r,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(r,LayoutBinding::RECOVERY_ROW_STORE);}
        let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
        let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec{id,query}],&registry).unwrap();
        let dir=durable_test_dir(&format!("cont1161-query-pin-{mode}-{crash:?}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};
        let options=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
        let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&options).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
        let commit=|native:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,ordinal:u64, changes:&[(SemanticId,usize,usize)],retention| {
            let ds=changes.iter().map(|&(relation,add,remove)|RelationDelta{inserted:vec![row.clone();add],removed:vec![row.clone();remove],result_type:RelExpr::Scan(relation).typecheck(&context,&registry).unwrap()}).collect::<Vec<_>>();
            let mutations=changes.iter().zip(&ds).map(|(&(relation,_,_),delta)|RevisionRelationMutation{relation,delta,object_field_writes:&[],authorization:kernel_durability::DurableRelationAuthorization::default()}).collect::<Vec<_>>();
            native.commit_relation_data_with_retention807(ClientTransactionId::new(u128::from(base+ordinal)),&mutations,RevisionId::new(base+ordinal),retention).unwrap();
        };
        commit(&native,1,&[(c,2,0)],RelationDataRetention805::UntilEpoch(10));
        let boundary=native.snapshot().unwrap();
        let coords=|head:&RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>|{let RuntimeMaterializationState::DeferredPhysicalObservation(v)=head.materialization(id).unwrap()else{panic!("native product required")};v.test_key_product_coordinates1127(16).unwrap()};
        let old=coords(&boundary);assert_eq!(old.len(),8);
        commit(&native,2,&[(b,0,2)],RelationDataRetention805::UntilEpoch(20));
        let head=native.snapshot().unwrap();let live=coords(&head);assert_eq!(live,old[4..]);
        let expected=live.iter().flat_map(|(handles,_)|handles.iter().enumerate().map(|(role,&handle)|(role as u64,[a,b,c][role],handle))).collect::<BTreeSet<_>>();assert_eq!(expected.len(),5);
        assert!(native.publish_partial_replay_cut_with_product_query_pins1165(10,&[id,id]).is_err());
        assert!(native.publish_partial_replay_cut_with_product_query_pins1165(10,&[MaterializationId::new(1)]).is_err());
        assert!(native.historical_carrier_pins1156().unwrap().is_empty());
        let (receipt,pins)=native.publish_partial_replay_cut_with_product_query_pins1165(10,&[id]).unwrap();
        assert_eq!(receipt.base_revision,RevisionId::new(base+1));
        assert_eq!(pins.iter().map(|p|(p.role(),p.relation(),p.handle())).collect::<BTreeSet<_>>(),expected);
        assert!(pins.iter().all(|p|p.boundary()==RevisionId::new(base+1)&&p.consumer()==id));
        assert!(pins.iter().all(|p|p.query_managed1161()));
        assert!(native.edit_historical_carrier_pins1156(&[kernel_durability::NativeCarrierPinEdit1156::Release(pins[0])]).is_err());
        let (receipt,retired)=native.retire_dead_product_query_pins1165().unwrap();assert!(receipt.is_none()&&retired.is_empty());
        assert_eq!(coords(&boundary),old);drop(head);drop(native);
        let mut cold=cont1115_bootstrap_open(&file,mode);assert_eq!(coords(&cold.snapshot().unwrap()),live);
        commit(&cold,3,&[(b,0,1)],RelationDataRetention805::UntilEpoch(30));
        let head=cold.snapshot().unwrap();let remaining=coords(&head);assert_eq!(remaining,old[6..]);
        let expected=remaining.iter().flat_map(|(handles,_)|handles.iter().enumerate().map(|(role,&handle)|(role as u64,[a,b,c][role],handle))).collect::<BTreeSet<_>>();assert_eq!(expected.len(),4);
        let published=if let Some(point)=crash {
            let marker=file.with_extension("retire-crash-marker");
            drop(cold);
            let mut child=std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact","tests::cont1161_pin_retirement_worker","--nocapture"])
                .env("CONT1161_RETIRE_PATH",&file).env("CONT1161_RETIRE_MODE",mode.to_string()).env("CONT1161_RETIRE_POINT",point.to_string()).env("CONT1161_RETIRE_MARKER",&marker).spawn().unwrap();
            let until=std::time::Instant::now()+std::time::Duration::from_secs(30);
            while !marker.is_file() {
                if let Some(status)=child.try_wait().unwrap(){panic!("retirement child exited {mode}/{point}: {status}");}
                if std::time::Instant::now()>=until{child.kill().unwrap();child.wait().unwrap();panic!("retirement marker timeout");}
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            child.kill().unwrap();let status=child.wait().unwrap();
            #[cfg(unix)] {use std::os::unix::process::ExitStatusExt;assert_eq!(status.signal(),Some(9));}
            assert!(!status.success());std::fs::remove_file(marker).unwrap();
            cold=cont1115_bootstrap_open(&file,mode);
            assert_eq!(coords(&cold.snapshot().unwrap()),remaining);
            let refs=cold.historical_carrier_pins1156().unwrap();
            assert!(refs.len()==4||refs.len()==5);
            let published=refs.len()==4;cont1156_assert_pin_publication(point,published);
            if !published{assert_eq!(refs.iter().map(|p|p.id()).collect::<BTreeSet<_>>(),pins.iter().map(|p|p.id()).collect());}
            published
        }else{false};
        let (receipt,retired)=cold.retire_dead_product_query_pins1165().unwrap();assert_eq!(receipt.is_some(),!published);assert_eq!(retired.len(),usize::from(!published));
        assert_eq!(cold.historical_carrier_pins1156().unwrap().iter().map(|p|(p.role(),p.relation(),p.handle())).collect::<BTreeSet<_>>(),expected);
        assert_eq!(coords(&boundary),old);assert_eq!(coords(&head),remaining);
        let (receipt,retired)=cold.retire_dead_product_query_pins1165().unwrap();assert!(receipt.is_none()&&retired.is_empty());
        drop(head);drop(boundary);cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);
        let cold=cont1115_bootstrap_open(&file,mode);assert_eq!(coords(&cold.snapshot().unwrap()),remaining);assert_eq!(cold.historical_carrier_pins1156().unwrap().len(),4);
        commit(&cold,4,&[(b,0,1)],RelationDataRetention805::UntilEpoch(40));assert!(coords(&cold.snapshot().unwrap()).is_empty());
        let (receipt,retired)=cold.retire_dead_product_query_pins1165().unwrap();assert!(receipt.is_some());assert_eq!(retired.len(),4);assert!(cold.historical_carrier_pins1156().unwrap().is_empty());
        cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);
        let cold=cont1115_bootstrap_open(&file,mode);assert!(coords(&cold.snapshot().unwrap()).is_empty());assert!(cold.historical_carrier_pins1156().unwrap().is_empty());drop(cold);
        if mode==0{std::fs::remove_dir_all(&file).unwrap()}else{std::fs::remove_file(&file).unwrap()};
        println!("CONT1161_QUERY_PIN_RETIRE mode={mode} crash={crash:?} mass=4/2/0 pins=5/4/0 PASS");
    }
}

#[test]
fn cont1161_uniform_query_pin_retirement_matrix(){for mode in 0..3{cont1161_uniform_query_pin_retirement_case(mode,None);}}
#[test]
#[cfg(target_os="linux")]
fn cont1161_uniform_query_pin_retirement_crash_matrix(){for mode in 0..3{for point in 0..7{cont1161_uniform_query_pin_retirement_case(mode,Some(point));}}}
#[test]
fn cont1161_pin_retirement_worker(){
    let Some(file)=std::env::var_os("CONT1161_RETIRE_PATH") else{return;};
    let mode=std::env::var("CONT1161_RETIRE_MODE").unwrap().parse().unwrap();let point=std::env::var("CONT1161_RETIRE_POINT").unwrap().parse().unwrap();
    let marker=std::path::PathBuf::from(std::env::var_os("CONT1161_RETIRE_MARKER").unwrap());
    let native=cont1115_bootstrap_open(std::path::Path::new(&file),mode);
    native.test_retire_dead_product_query_pins_crash1165(point,&marker).unwrap();panic!("missed retirement crash boundary");
}
