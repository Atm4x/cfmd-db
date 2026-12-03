#[test]
fn ingress_i0008_literal_cascade_rolling_lease() {
    for mode in 0..3 { for staged in [false,true] {
        ingress_i0007_object_cascade_case(mode,staged,false,true,true);
    }}
}

fn ingress_i0008_distinct_credit_case(mode:u64, staged:bool, writers:usize) {
    let base=2_110_000+mode*1000+u64::from(staged)*500+writers as u64*20;
    let (mut source,registry,left,right,eq)=two_relation_context();
    let (kind,field,renamed)=(sid(base+1),sid(base+2),sid(base+3));
    let ty=TypeExpr::Scalar(ScalarType::Text);
    source.schema.define_field(FieldDef{id:field,owner:kind,value:ty.clone()}).unwrap();
    let mut target=source.clone();target.schema=Schema::new(SchemaRevisionId::new(base+1));
    target.schema.define_field(FieldDef{id:renamed,owner:kind,value:ty}).unwrap();
    for rel in [left,right] {target.schema.define_relation_with_column_ids(source.schema.relation(rel).unwrap().clone(),source.schema.relation_column_ids(rel).unwrap().to_vec()).unwrap();}
    let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![kernel_transport::MigrationFieldRewrite{source_fields:vec![field],target_field:renamed,transform:kernel_query::ExactQuery::new(kernel_query::Expr::ProductField{input:Box::new(kernel_query::Expr::Input),field})}],vec![]);
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:source.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+4)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+5)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let owners=(0..writers).map(|i|EntityId::new(u128::from(base+100+i as u64))).collect::<Vec<_>>();
    let initial_value=Value::Text("initial".into());let mut state=kernel_model::DatabaseState::default();
    for &owner in &owners {state.lifecycle.entities.insert(owner);state.lifecycle.roots.insert(owner);state.model.carriers.entry(kind).or_default().insert(owner);state.model.fields.insert((field,owner),initial_value.clone());}
    let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for rel in [left,right] {let rows=vec![vec![Value::I64(7)]];state.model.relations.insert(rel,rows.clone());physical.install(rel,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(rel,LayoutBinding::RECOVERY_ROW_STORE);}
    let mat=kernel_types::MaterializationId::new(u128::from(base+6));let specs=[RuntimeMaterializationSpec{id:mat,query:RelExpr::Group{input:Box::new(RelExpr::JoinEq{left:Box::new(RelExpr::Scan(left)),right:Box::new(RelExpr::Scan(right)),left_column:0,right_column:0,equivalence:eq}),group_columns:vec![],group_equivalences:vec![],aggregate:AggregateSpec::Count{result_equivalence:eq}}}];
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&source,&registry,state).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let dir=durable_test_dir(&format!("ingress-i0008-distinct-{mode}-{staged}-{writers}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=Arc::new(full.into_rowless_authority().unwrap());
    let original=native.snapshot().unwrap();let original_handles=[left,right].map(|rel|original.physical_direct_root().relation(rel).unwrap().occurrence().occurrence_handles_in_logical_order());
    let delta_for=|head:&RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,f,owner,value|{let mut next=head.rowless_revision().clone_non_relation_state();next.non_relation_mut().fields.insert((f,owner),value);DurableModelDelta::between_nonrelation(head.rowless_revision().non_relation_view(),next.view())};
    let verify=|head:&RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,migrated:bool,round:usize|{
        let sem=head.rowless_revision();let field=if migrated{renamed}else{field};let view=sem.non_relation_view();assert_eq!(view.fields.len(),writers);
        for (i,&owner) in owners.iter().enumerate(){let value=if round==0{initial_value.clone()}else{Value::Text(format!("round-{round}-writer-{i}").into())};assert_eq!(view.fields.get(&(field,owner)),Some(&value));}
        for (i,rel) in [left,right].into_iter().enumerate(){assert_eq!(head.physical_direct_root().relation(rel).unwrap().occurrence().occurrence_handles_in_logical_order(),original_handles[i]);}
        assert_eq!(head.materialization(mat).unwrap().output_value(if migrated{&target}else{&source},&registry).unwrap().rows(),&[vec![Value::I64(1)]]);assert!(head.violation_state().is_zero());cont1089_verify_semantic_oracle(head,&registry);
    };
    let mut queued=Vec::new();let mut stale_count=0usize;let mut accepted_round=0;
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+10)),&source,&program,&complement,6,staged,|attempt,candidate|{
        if attempt==0 {
            verify(&candidate.target,true,0);assert_eq!(native.test_lease_building_i0005(),Some(!staged));let before=native.test_lease_remaining1098().unwrap();
            let barrier=std::sync::Barrier::new(writers);let ctx=source.revision();let native=&native;let delta_for=&delta_for;
            let outcomes=std::thread::scope(|scope|{
                let mut handles=Vec::new();for (i,&owner) in owners.iter().enumerate(){let barrier=&barrier;handles.push(scope.spawn(move||{
                    barrier.wait();let tx=ClientTransactionId::new(u128::from(base+200+i as u64));let mut stale=0;
                    loop {let head=native.snapshot().unwrap();let rev=head.revision_id();let delta=delta_for(&head,field,owner,Value::Text(format!("round-1-writer-{i}").into()));
                        match native.commit_current_schema_intent411(tx,rev,ctx,&[],&delta){
                            Ok(DurableRuntimeCommitOutcome::Committed(_))=>break (tx,rev,delta,stale),
                            Err(DurableRuntimeCommitError::Runtime(PhysicalExecutionError::StalePreparedTransition))|Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable{..})=>{stale+=1;assert!(stale<=writers*3);},
                            other=>panic!("unexpected distinct result {other:?}"),
                        }
                    }
                }));}handles.into_iter().map(|h|h.join().unwrap()).collect::<Vec<_>>()
            });
            let after=native.test_lease_remaining1098().unwrap();assert_eq!(after.0,before.0-writers);assert_eq!(native.snapshot().unwrap().revision_id(),RevisionId::new(base+writers as u64));
            for (tx,rev,delta,stale) in outcomes{stale_count+=stale;assert!(matches!(native.commit_current_schema_intent411(tx,rev,ctx,&[],&delta).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));}
            assert_eq!(native.test_lease_remaining1098(),Some(after));verify(native.snapshot().unwrap().root(),false,1);accepted_round=1;
        }else if attempt==1 {
            verify(&candidate.target,true,1);assert_eq!(native.test_lease_building_i0005(),Some(false));let before=native.test_lease_remaining1098().unwrap();let graph=native.test_nonlinear_lease1107();let pinned=native.snapshot().unwrap();let rev=pinned.revision_id();let ctx=source.revision();
            let until=std::time::Instant::now()+std::time::Duration::from_secs(30);
            let mut parked_ticket=None;
            for (i,&owner) in owners.iter().enumerate(){
                let value=if i==0{Value::Text("x".repeat(600*1024).into())}else{Value::Text(format!("round-2-writer-{i}").into())};let delta=delta_for(&pinned,field,owner,value);let rt=Arc::clone(&native);let tx=ClientTransactionId::new(u128::from(base+300+i as u64));
                queued.push(std::thread::spawn(move||rt.commit_current_schema_intent411(tx,rev,ctx,&[],&delta)));
                while if i==0{!native.test_lease_parked1098()}else{native.test_durable_queue_depth1091()<i as u64+1}{assert!(std::time::Instant::now()<until,"writer {i} did not park/queue");std::thread::yield_now();}
                let (serving,next)=native.test_fifo_tickets_i0008();let ticket=*parked_ticket.get_or_insert(serving);assert_eq!(serving,ticket);assert_eq!(next.wrapping_sub(ticket),i as u64+1);
                assert_eq!(native.test_durable_queue_depth1091(),i as u64+1);assert!(native.test_lease_parked1098());assert!(queued.iter().all(|w|!w.is_finished()));assert_eq!(native.test_lease_remaining1098(),Some(before));assert_eq!(native.test_nonlinear_lease1107(),graph);assert_eq!(native.snapshot().unwrap().revision_id(),rev);
            }
            println!("I0008 exhausted mode={mode} staged_initial={staged} writers={writers} queue={} positive_records={} remaining_work={}",native.test_durable_queue_depth1091(),before.0,before.3);
        }else{panic!("unexpected migration attempt {attempt}");}
    }).unwrap();assert_eq!(accepted_round,1);
    for handle in queued {let result=handle.join().unwrap();assert!(matches!(result,Err(DurableRuntimeCommitError::Runtime(PhysicalExecutionError::StalePreparedTransition))|Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable{..})),"unexpected parked result {result:?}");}
    assert!(native.test_lease_remaining1098().is_none());assert_eq!(native.test_durable_queue_depth1091(),0);let head=native.snapshot().unwrap();assert_eq!(head.revision_id(),RevisionId::new(base+writers as u64+1));verify(head.root(),true,1);
    for (i,&owner) in owners.iter().enumerate(){let head=native.snapshot().unwrap();let tx=ClientTransactionId::new(u128::from(base+300+i as u64));let delta=delta_for(&head,renamed,owner,Value::Text(format!("round-2-writer-{i}").into()));assert!(matches!(native.commit_current_schema_intent411(tx,head.revision_id(),target.revision(),&[],&delta).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));}
    verify(native.snapshot().unwrap().root(),true,2);drop(head);drop(original);drop(native);let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),true,2);assert_eq!(cold.snapshot().unwrap().revision_id(),RevisionId::new(base+2*writers as u64+1));
    match cold.checkpoint_rowless458(){Ok(_)=>{cold.compact_obsolete_generations_rowless456().unwrap();println!("I0008 distinct checkpoint/compaction PASS");},Err(e)=>{let msg=format!("{e:?}");assert!(msg.contains("exact occurrence")||msg.contains("archival source")||msg.contains("historical"),"unexpected checkpoint {msg}");println!("I0008 distinct checkpoint BLOCKED {e:?}")}};
    drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),true,2);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("I0008 distinct mode={mode} staged_initial={staged} writers={writers} stale={stale_count} PASS");
}

#[test]
fn ingress_i0008_distinct_credit_matrix() {
    for mode in 0..3 {for staged in [false,true] {for writers in [1,4,16] {ingress_i0008_distinct_credit_case(mode,staged,writers);}}}
}
