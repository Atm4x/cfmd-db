fn cont1162_stale_cohort_case(mode:u64,n:usize) {
    let base=2_162_000+mode*100;
    let (context,registry,relations,roots,bundle)=cont1159_mixed_bundle(base,n,1);
    let queries=cont1160_cohort_queries(&roots);let ids=[1,3,4,9,11];let relation=relations[2];
    let dir=durable_test_dir(&format!("cont1162-stale-{mode}-{n}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};
    let options=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&options).unwrap();full.checkpoint().unwrap();
    let native=full.into_rowless_authority().unwrap();let initial=native.snapshot().unwrap();
    let issued=RuntimeRelationalCausalObservation::issue_source_native_cohort1160(&ids,&queries,&initial,&registry).unwrap();
    let ty=RelExpr::Scan(relation).typecheck(&context,&registry).unwrap();let model=DurableModelDelta::default();
    let edit_head=|tx:u64,key:i64,remove:bool|{
        let row=vec![Value::I64(key),Value::I64(999)];let delta=RelationDelta{inserted:if remove{vec![]}else{vec![row.clone()]},removed:if remove{vec![row]}else{vec![]},result_type:ty.clone()};
        let head=native.snapshot().unwrap();native.commit_current_schema_intent_guarded432(ClientTransactionId::new(u128::from(base+tx)),head.revision_id(),context.revision(),&[cont1154_edit(relation,&delta)],&model,None,None,&[]).unwrap();
    };
    edit_head(1,99,false);
    let delta=RelationDelta{inserted:vec![vec![Value::I64(98),Value::I64(999)]],removed:vec![],result_type:ty.clone()};let edits=[cont1154_edit(relation,&delta)];
    let commit=|tx:u64,obs:&[RuntimeRelationalCausalObservation]|native.commit_mixed_revision_source_issued465(ClientTransactionId::new(u128::from(base+tx)),&RowlessMixedRevisionTransitionRequest465{source_revision:initial.revision_id(),source_semantic_revision:context.revision(),target_revision:RevisionId::new(base+1),mutations:&edits,model_delta:&model,client_guard_digest:None,guard_observation:None,relational_observations:obs,source_handle_transport:Some(crate::runtime_impl::SourceHandleTransport508{formation:&initial,coordinates:&[]})});
    assert!(commit(2,&issued[..4]).is_err());
    let separate=RuntimeRelationalCausalObservation::issue_source_native_cohort1160(&ids,&queries,&initial,&registry).unwrap();let mut split=issued.clone();split[4]=separate[4].clone();assert!(commit(2,&split).is_err());
    let start=std::time::Instant::now();let committed=commit(2,&issued);assert!(matches!(committed,Ok(DurableRuntimeCommitOutcome::Committed(_))),"stale commit: {committed:?}");let elapsed=start.elapsed();
    assert!(matches!(commit(2,&issued).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));
    assert!(commit(2,&[]).is_err());assert!(commit(2,&issued[..4]).is_err());
    let head=native.snapshot().unwrap();assert_eq!(head.revision_id(),RevisionId::new(base+2));cont1160_check_cohort(&head,head.revision_id(),&issued,&registry);
    let aba_issued=RuntimeRelationalCausalObservation::issue_source_native_cohort1160(&ids,&queries,&head,&registry).unwrap();
    edit_head(3,20,false);edit_head(4,20,true);
    let aba_delta=RelationDelta{inserted:vec![vec![Value::I64(97),Value::I64(999)]],removed:vec![],result_type:ty};
    let before=native.snapshot().unwrap().revision_id();let rejected=native.commit_mixed_revision_source_issued465(ClientTransactionId::new(u128::from(base+5)),&RowlessMixedRevisionTransitionRequest465{source_revision:head.revision_id(),source_semantic_revision:context.revision(),target_revision:RevisionId::new(base+3),mutations:&[cont1154_edit(relation,&aba_delta)],model_delta:&model,client_guard_digest:None,guard_observation:None,relational_observations:&aba_issued,source_handle_transport:Some(crate::runtime_impl::SourceHandleTransport508{formation:&head,coordinates:&[]})});
    assert!(matches!(rejected,Err(DurableRuntimeCommitError::GuardDependencyConflict(_))),"ABA did not reach guard suffix: {rejected:?}");assert_eq!(native.snapshot().unwrap().revision_id(),before);
    let expected=native.snapshot().unwrap().physical_direct_root().relation(relation).unwrap().ordered().unwrap();assert_eq!(expected.len(),n+2);
    drop(head);drop(initial);drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);let head=cold.snapshot().unwrap();cont1160_check_cohort(&head,RevisionId::new(base+2),&issued,&registry);assert_eq!(head.physical_direct_root().relation(relation).unwrap().ordered().unwrap(),expected);cold.cont691_certify_cold_observations().unwrap();drop(head);drop(cold);
    if mode==0{std::fs::remove_dir_all(&file).unwrap()}else{std::fs::remove_file(&file).unwrap()};
    println!("CONT1162_STALE mode={mode} n={n} stale_commit_ms={:.3} retry=1 aba_rejected=1 cold=1 PASS",elapsed.as_secs_f64()*1000.);
}
#[test]
fn cont1162_stale_cohort_matrix(){for mode in 0..3{cont1162_stale_cohort_case(mode,4);}}
#[test]
fn cont1162_stale_cohort_n4096(){cont1162_stale_cohort_case(0,4096);}

fn cont1162_stale_lease_case(mode: u64, staged: bool, duplicate: bool) {
    let base = 2_162_200 + 100*mode + 10*u64::from(staged) + u64::from(duplicate);
    let (context,registry,relations,roots,bundle)=cont1159_mixed_bundle(base,4,1);
    let [a,left,right]=relations; let eq=sid(base+1);
    let mut queries=cont1160_cohort_queries(&roots);
    if !duplicate { queries.pop(); }
    let ids=(1..=queries.len() as u32).collect::<Vec<_>>();
    let dir=durable_test_dir(&format!("cont1162-lease-{mode}-{staged}-{duplicate}"));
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
        if attempt==0 {
            let head=native.snapshot().unwrap();
            native.commit_current_schema_intent_guarded432(ClientTransactionId::new(u128::from(base+21)),head.revision_id(),context.revision(),&edits,&model,None,None,&[]).unwrap();
        } else if attempt==1 {
            let delta=RelationDelta{inserted:vec![vec![Value::I64(98),Value::I64(98)]],removed:vec![],result_type:RelExpr::Scan(right).typecheck(&context,&registry).unwrap()};
            let edits=[cont1154_edit(right,&delta)];
            let tx=ClientTransactionId::new(u128::from(base+22));
            let commit=|obs:&[RuntimeRelationalCausalObservation]|native.commit_mixed_revision_source_issued465(tx,&RowlessMixedRevisionTransitionRequest465{source_revision:initial.revision_id(),source_semantic_revision:context.revision(),target_revision:RevisionId::new(base+1),mutations:&edits,model_delta:&model,client_guard_digest:None,guard_observation:None,relational_observations:obs,source_handle_transport:Some(crate::runtime_impl::SourceHandleTransport508{formation:&initial,coordinates:&[]})});
            assert!(commit(&original[..original.len()-1]).is_err());assert_eq!(native.test_lease_remaining1098(),Some(before));
            let result=commit(&original);assert!(matches!(result,Ok(DurableRuntimeCommitOutcome::Committed(_))),"stale lease: {result:?}");
            let after=native.test_lease_remaining1098().expect("stale cohort lease retained");assert_eq!(after.0,before.0-1);assert!(after.2<before.2&&after.3<before.3);
            charges.push((before.2-after.2,before.3-after.3));
            assert!(matches!(commit(&original).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(native.test_lease_remaining1098(),Some(after));
            cont1160_check_cohort(&native.snapshot().unwrap(),RevisionId::new(base+2),&original,&registry);
        }

    }).unwrap();
    assert_eq!(attempts,3);assert_eq!(charges.len(),1);
    let head=native.snapshot().unwrap();assert_eq!(head.source_semantic_context460(),&target);
    let rows=head.physical_direct_root().relation(right).unwrap().ordered().unwrap();assert_eq!(rows.len(),12);
    drop(head);drop(initial);drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);cold.cont691_certify_cold_observations().unwrap();assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(right).unwrap().ordered().unwrap(),rows);drop(cold);
    if mode==0{std::fs::remove_dir_all(&file).unwrap()}else{std::fs::remove_file(&file).unwrap()};
    println!("CONT1162_STALE_LEASE mode={mode} staged={staged} duplicate={duplicate} charges={charges:?} PASS");
}
#[test]
fn cont1162_stale_lease_matrix(){for mode in 0..3{for staged in [false,true]{for duplicate in [false,true]{cont1162_stale_lease_case(mode,staged,duplicate);}}}}


#[cfg(target_os="linux")]
fn cont1162_stale_crash_commit(native:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,base:u64,formation:&RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,issued:&[RuntimeRelationalCausalObservation])->Result<DurableRuntimeCommitOutcome,DurableRuntimeCommitError> {
    let (context,registry,relations,_,_)=cont1159_mixed_bundle(base,4,1);let right=relations[2];
    let delta=RelationDelta{inserted:vec![vec![Value::I64(98),Value::I64(98)]],removed:vec![],result_type:RelExpr::Scan(right).typecheck(&context,&registry).unwrap()};
    native.commit_mixed_revision_source_issued465(ClientTransactionId::new(u128::from(base+2)),&RowlessMixedRevisionTransitionRequest465{source_revision:formation.revision_id(),source_semantic_revision:context.revision(),target_revision:RevisionId::new(base+1),mutations:&[cont1154_edit(right,&delta)],model_delta:&DurableModelDelta::default(),client_guard_digest:None,guard_observation:None,relational_observations:issued,source_handle_transport:Some(crate::runtime_impl::SourceHandleTransport508{formation,coordinates:&[]})})
}
#[test]
#[cfg(target_os="linux")]
fn cont1162_stale_crash_worker(){
    let Some(file)=std::env::var_os("CONT1162_CRASH_FILE") else{return;};let mode=std::env::var("CONT1162_CRASH_MODE").unwrap().parse().unwrap();let base=std::env::var("CONT1162_CRASH_BASE").unwrap().parse::<u64>().unwrap();
    let (context,registry,relations,roots,_)=cont1159_mixed_bundle(base,4,1);let right=relations[2];
    let native=cont1115_bootstrap_open(std::path::Path::new(&file),mode);let initial=native.snapshot().unwrap();
    let issued=RuntimeRelationalCausalObservation::issue_source_native_cohort1160(&[1,3,4,9,11],&cont1160_cohort_queries(&roots),&initial,&registry).unwrap();
    let delta=RelationDelta{inserted:vec![vec![Value::I64(99),Value::I64(99)]],removed:vec![],result_type:RelExpr::Scan(right).typecheck(&context,&registry).unwrap()};
    native.commit_current_schema_intent_guarded432(ClientTransactionId::new(u128::from(base+1)),initial.revision_id(),context.revision(),&[cont1154_edit(right,&delta)],&DurableModelDelta::default(),None,None,&[]).unwrap();
    cont1162_stale_crash_commit(&native,base,&initial,&issued).unwrap();panic!("stale native crash point not reached");
}
#[test]
#[cfg(target_os="linux")]
fn cont1162_stale_crash_matrix(){for mode in 0..3u64{for point in ["before_prepare","after_prepare","after_commit"]{
    let base=2_162_600+mode*10;let (_,registry,relations,roots,bundle)=cont1159_mixed_bundle(base,4,1);let right=relations[2];
    let dir=durable_test_dir(&format!("cont1162-crash-{mode}-{point}"));let file=if mode==0{dir.join("db")}else{dir.join("db.cfmd")};let marker=dir.join("marker");
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();let initial=native.snapshot().unwrap();
    let issued=RuntimeRelationalCausalObservation::issue_source_native_cohort1160(&[1,3,4,9,11],&cont1160_cohort_queries(&roots),&initial,&registry).unwrap();let old=initial.physical_direct_root().relation(right).unwrap().ordered().unwrap();drop(native);
    let tx=ClientTransactionId::new(u128::from(base+2));let child=std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact","tests::cont1162_stale_crash_worker","--nocapture"]).env("CONT1162_CRASH_FILE",&file).env("CONT1162_CRASH_MODE",mode.to_string()).env("CONT1162_CRASH_BASE",base.to_string()).env("CFMD_CONT1154_CRASH_TX",tx.raw().to_string()).env("CFMD_CONT1152_RELATION_ONLY","1").env("CFMD_CONT1118_MIXED_FAULT",point).env("CFMD_CONT1118_MIXED_MARKER",&marker).spawn().unwrap();
    cont1152_wait_kill(child,&marker,point);let cold=cont1115_bootstrap_open(&file,mode);let head=cold.snapshot().unwrap();let published=point=="after_commit";
    assert_eq!(head.revision_id(),RevisionId::new(base+1+u64::from(published)));let rows=head.physical_direct_root().relation(right).unwrap().ordered().unwrap();assert_eq!(&rows[..4],old.as_slice());assert_eq!(rows.len(),5+usize::from(published));assert_eq!(rows[4].1,vec![Value::I64(99),Value::I64(99)]);
    if published{assert_eq!(rows[5].1,vec![Value::I64(98),Value::I64(98)]);cont1160_check_cohort(&head,head.revision_id(),&issued,&registry);assert!(matches!(cont1162_stale_crash_commit(&cold,base,&initial,&issued).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert!(cont1162_stale_crash_commit(&cold,base,&initial,&[]).is_err());}
    else{assert!(cont1162_stale_crash_commit(&cold,base,&initial,&issued).is_err(),"process-loss live formation must not be substituted");}
    cold.cont691_certify_cold_observations().unwrap();assert_eq!(cold.snapshot().unwrap().revision_id(),head.revision_id());drop(head);drop(cold);drop(initial);std::fs::remove_dir_all(dir).unwrap();println!("CONT1162_STALE_CRASH mode={mode} point={point} published={published} PASS");
}}}
