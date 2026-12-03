fn cont1168_group_submit(native:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,base:u64,context:&SemanticContext,registry:&SemanticRegistry,relation:SemanticId,formation:RevisionId,invalid:bool,offset:u64) -> Result<Vec<DurableRuntimeCommitOutcome>,DurableRuntimeCommitError> {
    let ty=RelExpr::Scan(relation).typecheck(context,registry).unwrap();
    let row=vec![Value::I64(20),Value::I64(909)];
    let final_row=vec![Value::I64(20),Value::I64(910)];
    let a=RelationDelta{inserted:vec![row.clone()],removed:vec![],result_type:ty.clone()};
    let b=RelationDelta{inserted:vec![],removed:vec![if invalid{vec![Value::I64(123),Value::I64(456)]}else{row}],result_type:ty.clone()};
    let c=RelationDelta{inserted:vec![final_row],removed:vec![],result_type:ty};
    let edits=[[cont1154_edit(relation,&a)],[cont1154_edit(relation,&b)],[cont1154_edit(relation,&c)]];
    let members=(0..3).map(|i|(ClientTransactionId::new(u128::from(base+offset+i as u64)),RevisionId::new(formation.raw()+1+i as u64),edits[i].as_slice())).collect::<Vec<_>>();
    native.commit_relation_group1168(formation,context.revision(),&members)
}
fn cont1168_group_new_fixture(mode:u64,base:u64,n:usize,tag:&str) -> (SemanticContext,SemanticRegistry,[SemanticId;3],std::path::PathBuf,DurableRuntime<kernel_revision::RowlessRevisionCandidate>) {
    let (context,registry,relations,_,bundle)=cont1159_mixed_bundle_with_materialization1163(base,n,1,true);
    let dir=durable_test_dir(&format!("cont1168-group-{tag}-{mode}-{base}"));
    let path=if mode==0{dir}else{dir.with_extension("cfmd")};
    let options=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&path,&registry,&options).unwrap();full.checkpoint().unwrap();
    (context,registry,relations,path,full.into_rowless_authority().unwrap())
}
fn cont1168_group_cleanup(path:&std::path::Path,mode:u64){if mode==0{std::fs::remove_dir_all(path).unwrap()}else{std::fs::remove_file(path).unwrap()}}
fn cont1168_group_storage_case(mode:u64,n:usize){
    let base=2_168_000+100*mode;let (context,registry,relations,path,native)=cont1168_group_new_fixture(mode,base,n,"storage");
    let formation=RevisionId::new(base);let right=relations[2];let before=native.snapshot().unwrap();let old=before.physical_direct_root().relation(right).unwrap().ordered().unwrap();
    let handles=before.physical_direct_root().relation(right).unwrap().occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>();
    assert!(cont1168_group_submit(&native,base,&context,&registry,right,formation,true,10).is_err());
    assert_eq!(native.snapshot().unwrap().revision_id(),formation);
    assert_eq!(native.snapshot().unwrap().physical_direct_root().relation(right).unwrap().ordered().unwrap(),old);
    let alloc=cfmd_allocator::KernelAllocationCensus::snapshot();let start=std::time::Instant::now();
    let outcomes=cont1168_group_submit(&native,base,&context,&registry,right,formation,false,10).unwrap();let elapsed=start.elapsed();let after_alloc=cfmd_allocator::KernelAllocationCensus::snapshot();
    assert!(outcomes.iter().all(|x|matches!(x,DurableRuntimeCommitOutcome::Committed(_))));assert_eq!(outcomes.len(),3);
    let receipts=outcomes.iter().map(|x|if let DurableRuntimeCommitOutcome::Committed(r)=x{r.durable}else{panic!()}).collect::<Vec<_>>();
    assert!(receipts.windows(2).all(|w|w[0].commit_lsn()+1==w[1].prepare_lsn()));
    let head=native.snapshot().unwrap();assert_eq!(head.revision_id(),RevisionId::new(base+3));
    let view=head.materialization(MaterializationId::new(u128::from(base+80))).unwrap();let RuntimeMaterializationState::DeferredPhysicalObservation(v)=view else{panic!("native product required")};let mass=(n as u64/2)*(n as u64+1);assert_eq!(v.test_join_runs1126().unwrap().1,mass);
    let final_handles=head.physical_direct_root().relation(right).unwrap().occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>();assert_eq!(&final_handles[..n],handles.as_slice());
    let ordered=head.physical_direct_root().relation(right).unwrap().ordered().unwrap();assert_eq!(ordered.len(),n+1);assert_eq!(&ordered[..n],old.as_slice());assert_eq!(ordered[n].1,vec![Value::I64(20),Value::I64(910)]);
    assert_eq!(before.physical_direct_root().relation(right).unwrap().ordered().unwrap(),old);assert_eq!(before.revision_id(),formation);
    assert!(cont1168_group_submit(&native,base,&context,&registry,right,formation,false,10).unwrap().iter().all(|x|matches!(x,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));
    assert!(cont1168_group_submit(&native,base,&context,&registry,right,formation,true,10).is_err());
    drop(head);drop(before);drop(native);
    let (store,scan)=parallel_history_h0001_store(&path,mode);assert_eq!(scan.committed().len(),3);
    for (i,entry) in scan.committed().iter().enumerate(){assert_eq!(entry.descriptor.source_revision,RevisionId::new(base+i as u64));assert_eq!(entry.descriptor.target_revision,RevisionId::new(base+i as u64+1));}
    drop(store);let cold=cont1115_bootstrap_open(&path,mode);assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(right).unwrap().ordered().unwrap(),ordered);
    assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(right).unwrap().occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>(),final_handles);
    assert!(cont1168_group_submit(&cold,base,&context,&registry,right,formation,false,10).unwrap().iter().all(|x|matches!(x,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));
    drop(cold);cont1168_group_cleanup(&path,mode);
    println!("CONT1168_GROUP mode={mode} n={n} group_ms={:.3} metadata_requested={} persistent_requested={} PASS",elapsed.as_secs_f64()*1000.,after_alloc.metadata.requested_bytes-alloc.metadata.requested_bytes,after_alloc.persistent.requested_bytes-alloc.persistent.requested_bytes);
}
#[test]
fn cont1168_group_storage_matrix(){for mode in 0..3{cont1168_group_storage_case(mode,4);}}
#[test]
fn cont1168_group_n4096(){cont1168_group_storage_case(0,4096);}
fn cont1168_group_lease_case(mode:u64,staged:bool){
    let base=2_168_400+100*mode+10*u64::from(staged);
    let (context,registry,relations,path,native)=cont1168_group_new_fixture(mode,base,4,"lease");let [a,left,right]=relations;let eq=sid(base+1);
    let mut target=context.clone();target.schema=Schema::new(SchemaRevisionId::new(base+1));
    for (index,relation) in relations.into_iter().enumerate(){let def=context.schema.relation(relation).unwrap().clone();let ids=(0..def.columns.len()).map(|column|sid(base+30+index as u64*4+column as u64)).collect();target.schema.define_relation_with_column_ids(def,ids).unwrap();}
    let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],vec![
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:a,transform:RelExpr::Scan(a)}),
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:left,transform:RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(left)),column:0,value:Value::I64(10),equivalence:eq}}),
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:right,transform:RelExpr::Union{left:Box::new(RelExpr::Scan(right)),right:Box::new(RelExpr::Scan(right))}}),
    ]);
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+2)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+3)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let mut runs=0;let mut charges=Vec::new();
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+90)),&context,&program,&complement,5,staged,|attempt,_|{
        runs+=1;
        if attempt==0{assert_eq!(native.test_lease_building_i0005(),Some(!staged));}
        if attempt>=2{return;}
        let initial=native.snapshot().unwrap();let formation=initial.revision_id();let remaining=native.test_lease_remaining1098().unwrap();let graph=native.test_nonlinear_lease1107();let debt=native.test_physical_debt1114();let offset=10+attempt as u64*3;
        assert!(cont1168_group_submit(&native,base,&context,&registry,right,formation,true,offset).is_err());
        assert_eq!(native.test_lease_remaining1098(),Some(remaining));assert_eq!(native.test_nonlinear_lease1107(),graph);assert_eq!(native.test_physical_debt1114(),debt);assert_eq!(native.snapshot().unwrap().revision_id(),formation);
        let result=cont1168_group_submit(&native,base,&context,&registry,right,formation,false,offset);assert!(result.as_ref().is_ok_and(|x|x.iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::Committed(_)))),"group lease: {result:?}");
        let after=native.test_lease_remaining1098().expect("group retains lease");assert_eq!(after.0,remaining.0-3);assert!(after.2<remaining.2&&after.3<remaining.3);charges.push((remaining.2-after.2,remaining.3-after.3));
        assert!(cont1168_group_submit(&native,base,&context,&registry,right,formation,false,offset).unwrap().iter().all(|x|matches!(x,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));assert_eq!(native.test_lease_remaining1098(),Some(after));
        assert!(cont1168_group_submit(&native,base,&context,&registry,right,formation,true,offset).is_err());assert_eq!(native.test_lease_remaining1098(),Some(after));
    }).unwrap();
    assert_eq!(runs,3);assert_eq!(charges.len(),2);
    let head=native.snapshot().unwrap();assert_eq!(head.source_semantic_context460(),&target);let ordered=head.physical_direct_root().relation(right).unwrap().ordered().unwrap();assert_eq!(ordered.len(),12);drop(head);drop(native);
    let cold=cont1115_bootstrap_open(&path,mode);assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(right).unwrap().ordered().unwrap(),ordered);drop(cold);cont1168_group_cleanup(&path,mode);
    println!("CONT1168_GROUP_LEASE mode={mode} staged={staged} charges={charges:?} PASS");
}
#[test]
fn cont1168_group_lease_matrix(){for mode in 0..3{for staged in [false,true]{cont1168_group_lease_case(mode,staged);}}}
#[cfg(target_os="linux")]
#[test]
fn cont1168_group_crash_worker(){
    let Some(path)=std::env::var_os("CONT1168_GROUP_PATH")else{return;};let mode=std::env::var("CONT1168_GROUP_MODE").unwrap().parse().unwrap();let base=std::env::var("CONT1168_GROUP_BASE").unwrap().parse::<u64>().unwrap();
    let (context,registry,relations,_,_)=cont1159_mixed_bundle(base,4,1);let native=cont1115_bootstrap_open(std::path::Path::new(&path),mode);
    let result=cont1168_group_submit(&native,base,&context,&registry,relations[2],RevisionId::new(base),false,10);
    if std::env::var("CFMD_CONT1168_GROUP_FAULT").unwrap()=="uncertain"{assert!(matches!(result,Err(DurableRuntimeCommitError::CommitDurabilityUncertain(_))));assert!(native.snapshot().is_err());return;}
    panic!("missed crash boundary: {result:?}");
}
#[cfg(target_os="linux")]
#[test]
fn cont1168_group_crash_matrix(){
    for mode in 0..3{for point in ["before_write","torn_body","torn_root","after_sync","uncertain"]{
        let base=2_168_800+mode*100;let (context,registry,relations,path,native)=cont1168_group_new_fixture(mode,base,4,point);let before=native.snapshot().unwrap().physical_direct_root().relation(relations[2]).unwrap().ordered().unwrap();drop(native);
        let marker=path.with_extension("group1168-marker");let mut child=std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact","tests::cont1168_group_crash_worker","--nocapture"])
            .env("CONT1168_GROUP_PATH",&path).env("CONT1168_GROUP_MODE",mode.to_string()).env("CONT1168_GROUP_BASE",base.to_string()).env("CFMD_CONT1168_GROUP_FAULT",point).env("CFMD_CONT1168_GROUP_MARKER",&marker).spawn().unwrap();
        if point=="uncertain"{assert!(child.wait().unwrap().success());}else{
            let until=std::time::Instant::now()+std::time::Duration::from_secs(30);while !marker.is_file(){if let Some(status)=child.try_wait().unwrap(){panic!("group child exited {mode}/{point}: {status}");}if std::time::Instant::now()>=until{child.kill().unwrap();child.wait().unwrap();panic!("group marker timeout");}std::thread::sleep(std::time::Duration::from_millis(5));}
            child.kill().unwrap();use std::os::unix::process::ExitStatusExt;assert_eq!(child.wait().unwrap().signal(),Some(9));std::fs::remove_file(marker).unwrap();
        }
        let cold=cont1115_bootstrap_open(&path,mode);let committed=matches!(point,"after_sync"|"uncertain");assert_eq!(cold.snapshot().unwrap().revision_id(),RevisionId::new(base+if committed{3}else{0}));
        let rows=cold.snapshot().unwrap().physical_direct_root().relation(relations[2]).unwrap().ordered().unwrap();assert_eq!(rows.len(),before.len()+usize::from(committed));assert_eq!(&rows[..before.len()],before.as_slice());
        let outcomes=cont1168_group_submit(&cold,base,&context,&registry,relations[2],RevisionId::new(base),false,10).unwrap();assert!(outcomes.iter().all(|o|if committed{matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})}else{matches!(o,DurableRuntimeCommitOutcome::Committed(_))}));assert_eq!(cold.snapshot().unwrap().revision_id(),RevisionId::new(base+3));drop(cold);cont1168_group_cleanup(&path,mode);println!("CONT1168_GROUP_CRASH mode={mode} point={point} committed={committed} PASS");
    }}
}

#[test]
fn cont1168_group_streaming_matrix(){
    for mode in 0..3 {
        let base=2_169_100+mode*100;let (context,registry,relations,path,native)=cont1168_group_new_fixture(mode,base,4,"stream");let right=relations[2];
        let submit=|native:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,source:u64,invalid,offset|cont1168_group_submit(native,base,&context,&registry,right,RevisionId::new(base+source),invalid,offset);
        submit(&native,0,false,10).unwrap();
        let origin=native.release_causal_history_rowless938().unwrap().unwrap().base_revision;
        assert_eq!(origin,RevisionId::new(base+3));
        submit(&native,3,false,20).unwrap();
        let before=native.snapshot().unwrap();
        let started=native.begin_replay_successor_stream_h0013(256).unwrap();assert!(!started.ready_to_publish);
        assert!(native.write_replay_successor_stream_h0013(1).unwrap().chunks_written>0);
        assert!(submit(&native,6,true,30).is_err());assert_eq!(native.snapshot().unwrap().revision_id(),before.revision_id());
        submit(&native,6,false,30).unwrap();
        let head=native.snapshot().unwrap();let expected=head.physical_direct_root().relation(right).unwrap().ordered().unwrap();assert_eq!(expected.len(),7);
        let handles=head.physical_direct_root().relation(right).unwrap().occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>();
        assert_eq!(before.physical_direct_root().relation(right).unwrap().ordered().unwrap().len(),6);
        assert!(native.write_replay_successor_stream_h0013(usize::MAX).unwrap().ready_to_publish);
        assert_eq!(native.finalize_replay_successor_stream_h0013().unwrap().base_revision,RevisionId::new(base+6));
        native.compact_obsolete_generations_rowless456().unwrap();drop(before);drop(head);drop(native);
        let (store,scan)=parallel_history_h0001_store(&path,mode);assert_eq!(scan.base_revision(),RevisionId::new(base+6));assert_eq!(scan.durable_revision(),RevisionId::new(base+9));assert_eq!(scan.committed().len(),3);drop(store);
        let cold=cont1115_bootstrap_open(&path,mode);let head=cold.snapshot().unwrap();assert_eq!(head.physical_direct_root().relation(right).unwrap().ordered().unwrap(),expected);assert_eq!(head.physical_direct_root().relation(right).unwrap().occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>(),handles);
        let view=head.materialization(MaterializationId::new(u128::from(base+80))).unwrap();let RuntimeMaterializationState::DeferredPhysicalObservation(v)=view else{panic!("native product required")};assert_eq!(v.test_join_runs1126().unwrap().1,14);
        assert!(submit(&cold,6,false,30).unwrap().iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));drop(head);drop(cold);cont1168_group_cleanup(&path,mode);
        println!("CONT1168_STREAM mode={mode} PASS");
    }
}

#[test]
fn cont1168_group_cumulative_credit_matrix(){
    for mode in 0..3 {for staged in [false,true] {
        let base=2_169_500+100*mode+10*u64::from(staged);let (context,registry,relations,path,native)=cont1168_group_new_fixture(mode,base,4,"credit");let a=relations[0];
        let mut target=context.clone();target.schema=Schema::new(SchemaRevisionId::new(base+1));
        for (index,relation) in relations.into_iter().enumerate(){let def=context.schema.relation(relation).unwrap().clone();let ids=(0..def.columns.len()).map(|column|sid(base+30+index as u64*4+column as u64)).collect();target.schema.define_relation_with_column_ids(def,ids).unwrap();}
        let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],relations.into_iter().map(|relation|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:relation,transform:RelExpr::Scan(relation)})).collect());
        let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+2)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+3)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
        let ty=RelExpr::Scan(a).typecheck(&context,&registry).unwrap();let deltas=[0,1].map(|offset|RelationDelta{inserted:(0..450).map(|i|vec![Value::I64(999),Value::I64(i+offset*450),Value::F64Bits(1_f64.to_bits())]).collect(),removed:vec![],result_type:ty.clone()});let edits=deltas.each_ref().map(|d|[cont1154_edit(a,d)]);
        let mut verified=false;
        native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+90)),&context,&program,&complement,5,staged,|attempt,_|{
            if attempt!=0{return;}
            let head=native.snapshot().unwrap();let formation=head.revision_id();let budget=native.test_lease_remaining1098().unwrap();let graph=native.test_nonlinear_lease1107();let debt=native.test_physical_debt1114();
            let members=[0,1].map(|i|(ClientTransactionId::new(u128::from(base+20+i as u64)),RevisionId::new(formation.raw()+1+i as u64),edits[i].as_slice()));
            let error=native.commit_relation_group1168(formation,context.revision(),&members).unwrap_err();
            assert!(matches!(error,DurableRuntimeCommitError::PrepareDurability(kernel_durability::DurabilityError::Protocol{reason:"online migration lease requires source fence before publication",..})),"{error:?}");
            assert_eq!(native.test_lease_remaining1098(),Some(budget));assert_eq!(native.test_nonlinear_lease1107(),graph);assert_eq!(native.test_physical_debt1114(),debt);assert_eq!(native.snapshot().unwrap().revision_id(),formation);
            assert!(native.commit_relation_group1168(formation,context.revision(),&members[..1]).unwrap().iter().all(|r|matches!(r,DurableRuntimeCommitOutcome::Committed(_))));
            let after=native.test_lease_remaining1098().unwrap();assert!(after.1>0&&after.1<budget.1-after.1);assert_eq!(after.0,budget.0-1);
            assert!(native.commit_relation_group1168(members[0].1,context.revision(),&members[1..]).is_err());assert_eq!(native.test_lease_remaining1098(),Some(after));assert_eq!(native.snapshot().unwrap().revision_id(),members[0].1);
            verified=true;println!("CONT1168_CUMULATIVE mode={mode} staged={staged} coords={} remaining={} PASS",budget.1-after.1,after.1);
        }).unwrap();assert!(verified);
        let head=native.snapshot().unwrap();assert_eq!(head.source_semantic_context460(),&target);let expected=head.physical_direct_root().relation(a).unwrap().ordered().unwrap();assert_eq!(expected.len(),454);drop(head);drop(native);
        let cold=cont1115_bootstrap_open(&path,mode);assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(a).unwrap().ordered().unwrap(),expected);drop(cold);cont1168_group_cleanup(&path,mode);
    }}
}

#[test]
fn cont1213_exact_group_retry_matrix(){
    for mode in 0..3 {
        let base=2_213_000+100*mode;
        let (context,registry,relations,path,native)=cont1168_group_new_fixture(mode,base,4,"exact-retry");
        let relation=relations[2];
        let ty=RelExpr::Scan(relation).typecheck(&context,&registry).unwrap();
        let deltas=(0..5).map(|i|RelationDelta{inserted:vec![vec![Value::I64(20),Value::I64(900+i)]],removed:vec![],result_type:ty.clone()}).collect::<Vec<_>>();
        let edits=deltas.iter().map(|d|[cont1154_edit(relation,d)]).collect::<Vec<_>>();
        let members=(0..5).map(|i|(ClientTransactionId::new(u128::from(base+10+i as u64)),RevisionId::new(base+1+i as u64),edits[i].as_slice())).collect::<Vec<_>>();
        let formation=RevisionId::new(base);
        let verify=|db:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{
            let submit=|source, items:&[(ClientTransactionId,RevisionId,&[RevisionRelationMutation<'_>])]|db.commit_relation_group1168(source,context.revision(),items);
            assert!(submit(formation,&members[..3]).unwrap().iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));
            assert!(submit(formation,&members[..1]).is_err());
            assert!(submit(formation,&members[..2]).is_err());
            assert!(submit(members[0].1,&members[1..3]).is_err());
            assert!(submit(formation,&members[..4]).is_err());
            assert!(submit(members[2].1,&members[3..5]).is_err());
            assert!(submit(members[3].1,&members[4..5]).is_err());
            assert!(submit(members[2].1,&members[3..4]).unwrap().iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));
            assert_eq!(db.snapshot().unwrap().revision_id(),members[4].1);
        };
        native.commit_relation_group1168(formation,context.revision(),&members[..3]).unwrap();
        native.commit_relation_group1168(members[2].1,context.revision(),&members[3..4]).unwrap();
        native.commit_relation_data(members[4].0,members[4].2,members[4].1).unwrap();
        verify(&native);
        assert_eq!(native.release_causal_history_rowless938().unwrap().unwrap().base_revision,members[4].1);
        verify(&native);
        native.compact_obsolete_generations_rowless456().unwrap();drop(native);
        let (store,scan)=parallel_history_h0001_store(&path,mode);
        assert_eq!(scan.base_revision(),members[4].1);assert!(scan.committed().is_empty());drop(store);
        let cold=cont1115_bootstrap_open(&path,mode);verify(&cold);drop(cold);
        cont1168_group_cleanup(&path,mode);
        println!("CONT1213_EXACT_GROUP_RETRY mode={mode} live/retired/cold PASS");
    }
}

fn cont1214_mixed_group_context(base: u64) -> (SemanticContext, SemanticRegistry, [SemanticId; 2], SemanticId, EntityId, SemanticContext, kernel_transport::SchemaMigrationProgram, DurableMigrationComplement, RuntimeRevisionBundle) {
    cont1214_mixed_group_context1697(base,0)
}
fn cont1214_mixed_group_context1697(base: u64, untouched: usize) -> (SemanticContext, SemanticRegistry, [SemanticId; 2], SemanticId, EntityId, SemanticContext, kernel_transport::SchemaMigrationProgram, DurableMigrationComplement, RuntimeRevisionBundle) {
    let (mut context, registry, left, right, eq) = two_relation_context();
    let (kind, field) = (sid(base + 1), sid(base + 2));
    let entity = EntityId::new(u128::from(base + 3));
    context.schema.define_field(FieldDef { id: field, owner: kind, value: TypeExpr::Scalar(ScalarType::I64) }).unwrap();
    context.schema.add_field_rule(field, kernel_schema::FieldRule::I64Range { min: Some(0), max: Some(100) }).unwrap();
    let mut target = context.clone();
    target.schema = Schema::new(SchemaRevisionId::new(base + 1));
    target.schema.define_field(context.schema.field(field).unwrap().clone()).unwrap();
    target.schema.add_field_rule(field, kernel_schema::FieldRule::I64Range { min: Some(0), max: Some(100) }).unwrap();
    for (i, relation) in [left, right].into_iter().enumerate() {
        target.schema.define_relation_with_column_ids(context.schema.relation(relation).unwrap().clone(), vec![sid(base + 7 + i as u64)]).unwrap();
    }
    let program = kernel_transport::SchemaMigrationProgram::new(target.clone(), vec![], vec![
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite { target_relation: left, transform: RelExpr::FilterEqConst { input: Box::new(RelExpr::Scan(left)), column: 0, value: Value::I64(7), equivalence: eq } }),
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite { target_relation: right, transform: RelExpr::Union { left: Box::new(RelExpr::Scan(right)), right: Box::new(RelExpr::Scan(right)) } }),
    ]);
    let complement = DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule {
        source_schema: context.schema.revision, target_schema: target.schema.revision,
        lens_spec: kernel_lens::LensSpecId(sid(base + 4)), semantic_pins: kernel_lens::SemanticManifestId(sid(base + 5)), encoding_version: 1, complement: Value::Unit,
    }, kernel_lens::ComplementRetention::Forever);
    let mut state = kernel_model::DatabaseState::default();
    state.lifecycle.entities.insert(entity); state.lifecycle.roots.insert(entity);
    state.model.carriers.entry(kind).or_default().insert(entity);
    state.model.fields.insert((field, entity), Value::I64(1));
    for i in 0..untouched {
        let owner=EntityId::new(0x1697_0000_0000 + i as u128);
        state.lifecycle.entities.insert(owner);state.lifecycle.roots.insert(owner);
        state.model.carriers.entry(kind).or_default().insert(owner);
        state.model.fields.insert((field,owner),Value::I64((i%100) as i64));
    }
    let mut physical = PhysicalStore::default(); let mut layouts = BTreeMap::new();
    for relation in [left, right] {
        let rows = vec![vec![Value::I64(7)], vec![Value::I64(8)]];
        state.model.relations.insert(relation, rows.clone());
        physical.install(relation, LayoutBinding::RECOVERY_ROW_STORE, NativeRelation::row_store(rows)).unwrap();
        layouts.insert(relation, LayoutBinding::RECOVERY_ROW_STORE);
    }
    let query = RelExpr::Group { input: Box::new(RelExpr::JoinEq { left: Box::new(RelExpr::Scan(left)), right: Box::new(RelExpr::Scan(right)), left_column: 0, right_column: 0, equivalence: eq }), group_columns: vec![], group_equivalences: vec![], aggregate: AggregateSpec::Count { result_equivalence: eq } };
    let spec = RuntimeMaterializationSpec { id: kernel_types::MaterializationId::new(u128::from(base + 6)), query };
    let revision = kernel_revision::Revision::build(RevisionId::new(base), &context, &registry, state).unwrap();
    let bundle = RuntimeRevisionBundle::build(revision, physical, layouts, &[spec], &registry).unwrap();
    (context, registry, [left, right], field, entity, target, program, complement, bundle)
}

fn cont1214_group_submit(native: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>, context: &SemanticContext, registry: &SemanticRegistry, relations: [SemanticId; 2], field: SemanticId, entity: EntityId, base: u64, invalid: bool, prefix: usize) -> Result<Vec<DurableRuntimeCommitOutcome>, DurableRuntimeCommitError> {
    let patch = |value| DurableModelDelta::from_parts(kernel_durability::DurableModelDeltaFields { fields: vec![kernel_durability::DurableFieldPatch { field, owner: entity, value: Some(Value::I64(value)) }], ..Default::default() });
    let second = patch(2); let third = patch(if invalid { 101 } else { 3 });
    let insert = |relation| RelationDelta { inserted: vec![vec![Value::I64(7)]], removed: vec![], result_type: RelExpr::Scan(relation).typecheck(context, registry).unwrap() };
    let left = insert(relations[0]); let right = insert(relations[1]);
    let left_edits = [cont1154_edit(relations[0], &left)]; let right_edits = [cont1154_edit(relations[1], &right)];
    let members = [
        crate::RevisionGroupMember1214 { transaction_id: ClientTransactionId::new(u128::from(base + 10)), target_revision: RevisionId::new(base + 1), mutations: &[], model_delta: Some(&second), cascade: false, historical_inverse1217: None, guard1219: None, relational1219: &[], observation_formation1227: None},
        crate::RevisionGroupMember1214 { transaction_id: ClientTransactionId::new(u128::from(base + 11)), target_revision: RevisionId::new(base + 2), mutations: &left_edits, model_delta: None, cascade: false, historical_inverse1217: None, guard1219: None, relational1219: &[], observation_formation1227: None},
        crate::RevisionGroupMember1214 { transaction_id: ClientTransactionId::new(u128::from(base + 12)), target_revision: RevisionId::new(base + 3), mutations: &right_edits, model_delta: Some(&third), cascade: false, historical_inverse1217: None, guard1219: None, relational1219: &[], observation_formation1227: None},
    ];
    native.commit_revision_group1214(RevisionId::new(base), context.revision(), &members[..prefix],crate::RevisionGroupAdmission1215::Reject)
}

fn cont1214_verify_group(native: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>, context: &SemanticContext, registry: &SemanticRegistry, relations: [SemanticId; 2], field: SemanticId, entity: EntityId, base: u64, committed: bool, migrated: bool) {
    cont1236_verify_group_state(native, context, registry, relations, field, entity, base, committed, migrated, false);
}

fn cont1236_verify_group_state(native: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>, context: &SemanticContext, registry: &SemanticRegistry, relations: [SemanticId; 2], field: SemanticId, entity: EntityId, base: u64, committed: bool, migrated: bool, extra: bool) {
    let head = native.snapshot().unwrap();
    assert_eq!(head.revision_id(), RevisionId::new(base + if committed { 3 } else { 0 } + u64::from(migrated) + u64::from(extra)));
    assert_eq!(head.rowless_revision().non_relation_view().fields.get(&(field, entity)), Some(&Value::I64(if extra { 4 } else if committed { 3 } else { 1 })));
    assert_eq!(head.source_semantic_context460(), context);
    let expected_left = if migrated { if committed { vec![7,7] } else { vec![7] } } else if committed { vec![7,8,7] } else { vec![7,8] };
    let expected_right = if migrated { if committed { vec![7,8,7,7,8,7] } else { vec![7,8,7,8] } } else if committed { vec![7,8,7] } else { vec![7,8] };
    let count = expected_left.iter().map(|l| expected_right.iter().filter(|r| *r == l).count()).sum::<usize>();
    for (relation, expected) in relations.into_iter().zip([expected_left, expected_right]) {
        assert_eq!(head.physical_direct_root().relation(relation).unwrap().ordered().unwrap().into_iter().map(|(_, r)| r).collect::<Vec<_>>(), expected.into_iter().map(|n| vec![Value::I64(n)]).collect::<Vec<_>>());
    }
    assert_eq!(head.materialization(kernel_types::MaterializationId::new(u128::from(base + 6))).unwrap().output_value(context, registry).unwrap().rows(), &[vec![Value::I64(count as i64)]]);
    assert!(head.violation_state().is_zero());
    cont1089_verify_semantic_oracle(head.root(), registry);
}

fn cont1214_group_create(base: u64, mode: u64, path: &std::path::Path, bundle: RuntimeRevisionBundle, registry: &SemanticRegistry) -> DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    let _ = base;
    let options = RuntimeStorageOptions::new(if mode == 0 { RuntimeDurabilityBackend::Directory } else { RuntimeDurabilityBackend::SingleFile }).with_encryption(cont1115_bootstrap_encryption(mode));
    let full = DurableRuntime::create_with_storage_options(bundle, path, registry, &options).unwrap();
    full.checkpoint().unwrap(); full.into_rowless_authority().unwrap()
}

fn cont1214_mixed_group_case(mode: u64, lease: Option<bool>) {
    let base = 2_214_000 + 100 * mode + 10 * lease.map_or(0, |staged| 1 + u64::from(staged));
    let (context, registry, relations, field, entity, target, program, complement, bundle) = cont1214_mixed_group_context(base);
    let dir = durable_test_dir(&format!("cont1214-mixed-{mode}-{lease:?}")); let path = if mode == 0 { dir } else { dir.with_extension("cfmd") };
    let native = cont1214_group_create(base, mode, &path, bundle, &registry);
    let pinned = native.snapshot().unwrap();
    let submit = |db: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>, invalid, prefix| cont1214_group_submit(db, &context, &registry, relations, field, entity, base, invalid, prefix);
    let commit = || {
        let before = native.test_lease_remaining1098(); let graph = native.test_nonlinear_lease1107(); let debt = native.test_physical_debt1114();
        assert!(submit(&native, true, 3).is_err());
        assert_eq!(native.test_lease_remaining1098(), before); assert_eq!(native.test_nonlinear_lease1107(), graph); assert_eq!(native.test_physical_debt1114(), debt);
        cont1214_verify_group(&native, &context, &registry, relations, field, entity, base, false, false);
        let result = submit(&native, false, 3); assert!(result.as_ref().is_ok_and(|r| r.iter().all(|o| matches!(o, DurableRuntimeCommitOutcome::Committed(_)))), "{result:?}");
        cont1214_verify_group(&native, &context, &registry, relations, field, entity, base, true, false);
        let after = native.test_lease_remaining1098();
        if let Some(before) = before { let after = after.expect("mixed group retained lease"); assert_eq!(after.0, before.0 - 3); assert!(after.1 < before.1 && after.2 < before.2 && after.3 < before.3); println!("CONT1214_GROUP_CREDIT mode={mode} lease={lease:?} before={before:?} after={after:?}"); }
        assert!(submit(&native, false, 3).unwrap().iter().all(|o| matches!(o, DurableRuntimeCommitOutcome::AlreadyCommitted { .. })));
        assert!(submit(&native, false, 2).is_err()); assert!(submit(&native, true, 3).is_err());
        assert_eq!(native.test_lease_remaining1098(), after);
    };
    if let Some(staged) = lease {
        let mut attempts = 0;
        native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base + 90)), &context, &program, &complement, 5, staged, |attempt, _| { attempts += 1; if attempt == 0 { commit(); } }).unwrap();
        assert_eq!(attempts, 2);
    } else { commit(); }
    let final_context = if lease.is_some() { &target } else { &context };
    cont1214_verify_group(&native, final_context, &registry, relations, field, entity, base, true, lease.is_some());
    assert_eq!(pinned.rowless_revision().non_relation_view().fields.get(&(field, entity)), Some(&Value::I64(1))); drop(pinned);
    drop(native);
    if lease.is_none() {
        let (store, scan) = parallel_history_h0001_store(&path, mode);
        let complements = scan.committed().iter().filter_map(|entry| match &entry.descriptor.change { DurableRevisionChange::MixedRevision { model_complement: Some(inverse), .. } => Some(inverse.fields[0].value.clone()), _ => None }).collect::<Vec<_>>();
        assert_eq!(complements, vec![Some(Value::I64(1)), Some(Value::I64(2))]); drop(store);
    }
    let cold = cont1115_bootstrap_open(&path, mode);
    cont1214_verify_group(&cold, final_context, &registry, relations, field, entity, base, true, lease.is_some());
    assert!(submit(&cold, false, 3).unwrap().iter().all(|o| matches!(o, DurableRuntimeCommitOutcome::AlreadyCommitted { .. })));
    if lease.is_none() {
        assert_eq!(cold.release_causal_history_rowless938().unwrap().unwrap().base_revision, RevisionId::new(base + 3));
        assert!(submit(&cold, false, 3).unwrap().iter().all(|o| matches!(o, DurableRuntimeCommitOutcome::AlreadyCommitted { .. })));
        cold.compact_obsolete_generations_rowless456().unwrap(); drop(cold);
        let retired = cont1115_bootstrap_open(&path, mode);
        assert!(submit(&retired, false, 3).unwrap().iter().all(|o| matches!(o, DurableRuntimeCommitOutcome::AlreadyCommitted { .. })));
        assert!(submit(&retired, false, 2).is_err()); assert!(submit(&retired, true, 3).is_err());
        cont1214_verify_group(&retired, &context, &registry, relations, field, entity, base, true, false); drop(retired);
    } else { drop(cold); }
    cont1168_group_cleanup(&path, mode);
    println!("CONT1214_MIXED_GROUP mode={mode} lease={lease:?} PASS");
}

#[test]
fn cont1214_mixed_group_storage_matrix() { for mode in 0..3 { cont1214_mixed_group_case(mode, None); } }
#[test]
fn cont1214_mixed_group_lease_matrix() { for mode in 0..3 { for staged in [false, true] { cont1214_mixed_group_case(mode, Some(staged)); } } }

#[cfg(target_os="linux")]
#[test]
fn cont1214_mixed_crash_worker() {
    let Some(path)=std::env::var_os("CONT1214_GROUP_PATH") else { return; };
    let mode=std::env::var("CONT1214_GROUP_MODE").unwrap().parse().unwrap();
    let base=std::env::var("CONT1214_GROUP_BASE").unwrap().parse::<u64>().unwrap();
    let (context,registry,relations,field,entity,_,_,_,_)=cont1214_mixed_group_context(base);
    let db=cont1115_bootstrap_open(std::path::Path::new(&path),mode);
    let result=cont1214_group_submit(&db,&context,&registry,relations,field,entity,base,false,3);
    if std::env::var("CFMD_CONT1168_GROUP_FAULT").unwrap()=="uncertain" {
        assert!(matches!(result,Err(DurableRuntimeCommitError::CommitDurabilityUncertain(_))));
        assert!(db.snapshot().is_err()); return;
    }
    panic!("missed mixed crash boundary: {result:?}");
}

#[cfg(target_os="linux")]
#[test]
fn cont1214_mixed_crash_matrix() {
    for mode in 0..3 { for point in ["before_write","torn_body","torn_root","after_sync","uncertain"] {
        let base=2_214_800+mode*100;
        let (context,registry,relations,field,entity,_,_,_,bundle)=cont1214_mixed_group_context(base);
        let dir=durable_test_dir(&format!("cont1214-mixed-crash-{mode}-{point}"));
        let path=if mode==0 {dir} else {dir.with_extension("cfmd")};
        let db=cont1214_group_create(base,mode,&path,bundle,&registry); drop(db);
        let marker=path.with_extension("group1214-marker");
        let mut child=std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact","tests::cont1214_mixed_crash_worker","--nocapture"])
            .env("CONT1214_GROUP_PATH",&path).env("CONT1214_GROUP_MODE",mode.to_string())
            .env("CONT1214_GROUP_BASE",base.to_string()).env("CFMD_CONT1168_GROUP_FAULT",point)
            .env("CFMD_CONT1168_GROUP_MARKER",&marker).spawn().unwrap();
        if point=="uncertain" { assert!(child.wait().unwrap().success()); } else {
            let until=std::time::Instant::now()+std::time::Duration::from_secs(30);
            while !marker.is_file() {
                if let Some(status)=child.try_wait().unwrap(){panic!("mixed group child exited {mode}/{point}: {status}");}
                if std::time::Instant::now()>=until{child.kill().unwrap();child.wait().unwrap();panic!("mixed group marker timeout");}
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            child.kill().unwrap(); use std::os::unix::process::ExitStatusExt;
            assert_eq!(child.wait().unwrap().signal(),Some(9)); std::fs::remove_file(marker).unwrap();
        }
        let cold=cont1115_bootstrap_open(&path,mode);
        let committed=matches!(point,"after_sync"|"uncertain");
        cont1214_verify_group(&cold,&context,&registry,relations,field,entity,base,committed,false);
        let result=cont1214_group_submit(&cold,&context,&registry,relations,field,entity,base,false,3).unwrap();
        assert!(result.iter().all(|o|if committed{matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})}else{matches!(o,DurableRuntimeCommitOutcome::Committed(_))}));
        cont1214_verify_group(&cold,&context,&registry,relations,field,entity,base,true,false);
        drop(cold); cont1168_group_cleanup(&path,mode);
        println!("CONT1214_MIXED_CRASH mode={mode} point={point} committed={committed} PASS");
    }}
}

#[test]
fn cont1215_group_fifo_parking_matrix(){
    for mode in 0..3 { let staged=true;
        let base=2_217_000+100*mode+10*u64::from(staged);let (context,registry,relations,path,native)=cont1168_group_new_fixture(mode,base,4,"group-park");let a=relations[0];
        let mut target=context.clone();target.schema=Schema::new(SchemaRevisionId::new(base+1));
        for (index,relation) in relations.into_iter().enumerate(){let def=context.schema.relation(relation).unwrap().clone();let ids=(0..def.columns.len()).map(|column|sid(base+30+index as u64*4+column as u64)).collect();target.schema.define_relation_with_column_ids(def,ids).unwrap();}
        let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],relations.into_iter().map(|relation|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:relation,transform:RelExpr::Scan(relation)})).collect());
        let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+2)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+3)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
        let native=Arc::new(native);
        let ty=RelExpr::Scan(a).typecheck(&context,&registry).unwrap();
        let mut queued=Vec::new();let mut verified=false;
        let mut ticket=None;
        native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+90)),&context,&program,&complement,5,staged,|attempt,_|{
            if attempt!=0{return;}
            assert_eq!(native.test_lease_building_i0005(),Some(false));
            let head=native.snapshot().unwrap();let formation=head.revision_id();let budget=native.test_lease_remaining1098().unwrap();let graph=native.test_nonlinear_lease1107();let debt=native.test_physical_debt1114();
            for i in 0..4{
                let rt=Arc::clone(&native);let ty=ty.clone();let ctx=context.revision();
                queued.push(std::thread::spawn(move||{
                    let ds=[0,1].map(|offset|RelationDelta{inserted:(0..450).map(|j|vec![Value::I64(999),Value::I64(j+offset*450+i*1000),Value::F64Bits(1_f64.to_bits())]).collect(),removed:vec![],result_type:ty.clone()});
                    let edits=ds.each_ref().map(|d|[cont1154_edit(a,d)]);
                    let members=[0,1].map(|n|crate::RevisionGroupMember1214{transaction_id:ClientTransactionId::new(u128::from(base+20+i as u64*2+n as u64)),target_revision:RevisionId::new(formation.raw()+1+n as u64),mutations:&edits[n],model_delta:None,cascade:false, historical_inverse1217: None, guard1219: None, relational1219: &[], observation_formation1227: None});
                    rt.commit_revision_group1214(formation,ctx,&members,crate::RevisionGroupAdmission1215::Park)
                }));
                let until=std::time::Instant::now()+std::time::Duration::from_secs(30);
                while if i==0{!native.test_lease_parked1098()}else{native.test_durable_queue_depth1091()<i as u64+1}{assert!(std::time::Instant::now()<until,"group writer {i} did not park or queue");assert!(queued.iter().all(|w|!w.is_finished()));std::thread::yield_now();}
                let (serving,next)=native.test_fifo_tickets_i0008();assert_eq!(*ticket.get_or_insert(serving),serving);assert_eq!(next.wrapping_sub(serving),i as u64+1);
                assert_eq!(native.test_lease_remaining1098(),Some(budget));assert_eq!(native.test_nonlinear_lease1107(),graph);assert_eq!(native.test_physical_debt1114(),debt);assert_eq!(native.snapshot().unwrap().revision_id(),formation);
            }
            verified=true;
        }).unwrap();assert!(verified);
        for w in queued{assert!(matches!(w.join().unwrap(),Err(DurableRuntimeCommitError::Runtime(PhysicalExecutionError::StalePreparedTransition))));}
        assert_eq!(native.test_durable_queue_depth1091(),0);assert!(native.test_lease_remaining1098().is_none());
        let (serving,next)=native.test_fifo_tickets_i0008();assert_eq!(serving,next);assert!(serving.wrapping_sub(ticket.unwrap())>=4);
        let head=native.snapshot().unwrap();assert_eq!(head.source_semantic_context460(),&target);assert_eq!(head.physical_direct_root().relation(a).unwrap().ordered().unwrap().len(),4);
        let formation=head.revision_id();let delta=RelationDelta{inserted:vec![vec![Value::I64(999),Value::I64(999),Value::F64Bits(1_f64.to_bits())]],removed:vec![],result_type:RelExpr::Scan(a).typecheck(&target,&registry).unwrap()};let edit=[cont1154_edit(a,&delta)];
        let members=[crate::RevisionGroupMember1214{transaction_id:ClientTransactionId::new(u128::from(base+20)),target_revision:RevisionId::new(formation.raw()+1),mutations:&edit,model_delta:None,cascade:false, historical_inverse1217: None, guard1219: None, relational1219: &[], observation_formation1227: None}];
        assert!(native.commit_revision_group1214(formation,target.revision(),&members,crate::RevisionGroupAdmission1215::Park).unwrap().iter().all(|r|matches!(r,DurableRuntimeCommitOutcome::Committed(_))));
        let expected=native.snapshot().unwrap().physical_direct_root().relation(a).unwrap().ordered().unwrap();assert_eq!(expected.len(),5);drop(head);drop(native);
        let cold=cont1115_bootstrap_open(&path,mode);assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(a).unwrap().ordered().unwrap(),expected);drop(cold);cont1168_group_cleanup(&path,mode);
        println!("CONT1215_GROUP_PARK mode={mode} writers=4 private_prefix_refund=true ticket_preserved=true PASS");
    }
}

#[test]
fn cont1216_group_building_revocation_matrix(){
    for mode in 0..3 {
        let base=2_218_000+100*mode;
        let (context,registry,relations,path,native)=cont1168_group_new_fixture(mode,base,4,"group-building-revoke");let a=relations[0];
        let mut target=context.clone();target.schema=Schema::new(SchemaRevisionId::new(base+1));
        for (index,relation) in relations.into_iter().enumerate(){let def=context.schema.relation(relation).unwrap().clone();let ids=(0..def.columns.len()).map(|column|sid(base+30+index as u64*4+column as u64)).collect();target.schema.define_relation_with_column_ids(def,ids).unwrap();}
        let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],relations.into_iter().map(|relation|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:relation,transform:RelExpr::Scan(relation)})).collect());
        let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+2)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+3)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
        let initial=native.snapshot().unwrap();let formation=initial.revision_id();let old=initial.physical_direct_root().relation(a).unwrap().ordered().unwrap();
        let ty=RelExpr::Scan(a).typecheck(&context,&registry).unwrap();
        let ds=[0,1].map(|offset|RelationDelta{inserted:(0..450).map(|j|vec![Value::I64(999),Value::I64(j+offset*450),Value::F64Bits(1_f64.to_bits())]).collect(),removed:vec![],result_type:ty.clone()});
        let edits=ds.each_ref().map(|d|[cont1154_edit(a,d)]);
        let members=[0,1].map(|n|crate::RevisionGroupMember1214{transaction_id:ClientTransactionId::new(u128::from(base+20+n as u64)),target_revision:RevisionId::new(formation.raw()+1+n as u64),mutations:&edits[n],model_delta:None,cascade:false, historical_inverse1217: None, guard1219: None, relational1219: &[], observation_formation1227: None});
        let mut revoked=false;
        let result=native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+90)),&context,&program,&complement,5,false,|attempt,_|{
            assert_eq!(attempt,0);assert_eq!(native.test_lease_building_i0005(),Some(true));
            let budget=native.test_lease_remaining1098().unwrap();let graph=native.test_nonlinear_lease1107();let debt=native.test_physical_debt1114();
            let result=native.commit_revision_group1214(formation,context.revision(),&members,crate::RevisionGroupAdmission1215::Reject);assert!(result.is_err());
            assert_eq!(native.test_lease_remaining1098(),Some(budget));assert_eq!(native.test_nonlinear_lease1107(),graph);assert_eq!(native.test_physical_debt1114(),debt);
            let result=native.commit_revision_group1214(formation,context.revision(),&members,crate::RevisionGroupAdmission1215::Park);
            assert!(matches!(result,Err(DurableRuntimeCommitError::Runtime(PhysicalExecutionError::StalePreparedTransition))),"{result:?}");
            assert!(native.test_lease_remaining1098().is_none());assert!(native.test_nonlinear_lease1107().is_none());assert!(native.test_physical_debt1114().is_none());
            let current=native.snapshot().unwrap();assert_eq!(current.revision_id(),formation);assert_eq!(current.physical_direct_root().relation(a).unwrap().ordered().unwrap(),old);
            assert_eq!(native.test_durable_queue_depth1091(),0);let (serving,next)=native.test_fifo_tickets_i0008();assert_eq!(serving,next);
            revoked=true;
        });
        assert!(revoked);assert!(matches!(result,Err(DurableRuntimeCommitError::PrepareDurability(DurabilityError::Protocol{reason:"private migration revoked before synchronized target prefix",..}))),"{result:?}");
        assert_eq!(native.snapshot().unwrap().revision_id(),formation);
        let committed=native.commit_revision_group1214(formation,context.revision(),&members,crate::RevisionGroupAdmission1215::Reject).unwrap();assert!(committed.iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::Committed(_))));
        let expected=native.snapshot().unwrap().physical_direct_root().relation(a).unwrap().ordered().unwrap();assert_eq!(expected.len(),904);assert_eq!(initial.physical_direct_root().relation(a).unwrap().ordered().unwrap(),old);
        drop(initial);drop(native);let cold=cont1115_bootstrap_open(&path,mode);assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(a).unwrap().ordered().unwrap(),expected);
        assert!(cold.commit_revision_group1214(formation,context.revision(),&members,crate::RevisionGroupAdmission1215::Reject).unwrap().iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));
        cold.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+90)),&context,&program,&complement,5,false,|_,_|{}).unwrap();
        assert_eq!(cold.snapshot().unwrap().source_semantic_context460(),&target);drop(cold);let cold=cont1115_bootstrap_open(&path,mode);assert_eq!(cold.snapshot().unwrap().source_semantic_context460(),&target);assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(a).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),expected.into_iter().map(|(_,r)|r).collect::<Vec<_>>());drop(cold);cont1168_group_cleanup(&path,mode);
        println!("CONT1216_BUILDING_REVOCATION mode={mode} exact_prefix_refund=true reissue=true PASS");
    }
}

#[test]
fn cont1217_group_historical_inverse_matrix(){
    use crate::{RevisionGroupMember1214,RevisionGroupAdmission1215,SourceIssuedFiniteRelationEdit657};
    for mode in 0..3u64 {
        let base=2_217_400+mode*100;let (context,registry,relations,path,native)=cont1168_group_new_fixture(mode,base,4,"historical-inverse");let a=relations[0];
        let initial=native.snapshot().unwrap();let rel=initial.physical_direct_root().relation(a).unwrap();let handle=rel.occurrence().iter_occurrence_handles_in_logical_order().next().unwrap();let old=rel.row(handle).unwrap();let mut post=old.clone();post[2]=Value::F64Bits(8f64.to_bits());
        let original_target=RevisionId::new(base+1);let edit=SourceIssuedFiniteRelationEdit657{relation:a,removed:vec![],updated:vec![(handle,old.clone(),post.clone())],created:vec![]};let effect=native.issue_source_issued_finite_effect657(initial.revision_id(),original_target,&[edit]).unwrap();
        native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+1)),&effect).unwrap();let original=native.source_head_inverse_requirements640(&native.snapshot().unwrap()).unwrap().unwrap();
        let ty=RelExpr::Scan(a).typecheck(&context,&registry).unwrap();let independent=RelationDelta{inserted:vec![post.clone()],removed:vec![],result_type:ty.clone()};let conflict=RelationDelta{inserted:vec![],removed:vec![post.clone()],result_type:ty.clone()};let tail=RelationDelta{inserted:vec![vec![Value::I64(999),Value::I64(10),Value::F64Bits(1f64.to_bits())]],removed:vec![],result_type:ty};
        // A pre-group transition makes this a genuinely historical (non-HEAD) inverse.
        let formation=RevisionId::new(base+2);let pre=[cont1154_edit(a,&tail)];native.commit_relation_group1168(original_target,context.revision(),&[(ClientTransactionId::new(u128::from(base+2)),formation,&pre)]).unwrap();
        let submit=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,bad:bool,id:u128|{
            let first=[cont1154_edit(a,if bad{&conflict}else{&independent})];let last=[cont1154_edit(a,&tail)];let members=[RevisionGroupMember1214{transaction_id:ClientTransactionId::new(u128::from(base+10)),target_revision:RevisionId::new(base+3),mutations:&first,model_delta:None,cascade:false,historical_inverse1217:None, guard1219: None, relational1219: &[], observation_formation1227: None},RevisionGroupMember1214{transaction_id:ClientTransactionId::new(u128::from(base+11)),target_revision:RevisionId::new(base+4),mutations:&[],model_delta:None,cascade:false,historical_inverse1217:Some((id,original_target)), guard1219: None, relational1219: &[], observation_formation1227: None},RevisionGroupMember1214{transaction_id:ClientTransactionId::new(u128::from(base+12)),target_revision:RevisionId::new(base+5),mutations:&last,model_delta:None,cascade:false,historical_inverse1217:None, guard1219: None, relational1219: &[], observation_formation1227: None}];
            rt.commit_revision_group1214(formation,context.revision(),&members,RevisionGroupAdmission1215::Reject)
        };
        let before=native.snapshot().unwrap();let rows_before=before.physical_direct_root().relation(a).unwrap().ordered().unwrap();assert!(submit(&native,true,original.effect_id).is_err());assert!(submit(&native,false,original.effect_id+10000).is_err());assert_eq!(native.snapshot().unwrap().revision_id(),formation);assert_eq!(native.snapshot().unwrap().physical_direct_root().relation(a).unwrap().ordered().unwrap(),rows_before);
        let committed=submit(&native,false,original.effect_id);assert!(committed.as_ref().is_ok_and(|r|r.iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::Committed(_)))),"historical group: {committed:?}");let final_head=native.snapshot().unwrap();let result=final_head.physical_direct_root().relation(a).unwrap().ordered().unwrap();assert_eq!(final_head.revision_id(),RevisionId::new(base+5));assert_eq!(final_head.physical_direct_root().relation(a).unwrap().row(handle),Some(old.clone()));assert_eq!(result.iter().filter(|(_,r)|r==&post).count(),1);assert_eq!(result.len(),rows_before.len()+2);assert_eq!(before.physical_direct_root().relation(a).unwrap().row(handle),Some(post.clone()));assert!(submit(&native,false,original.effect_id).unwrap().iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));assert!(submit(&native,false,original.effect_id+1).is_err());
        drop(final_head);drop(before);drop(initial);drop(native);let cold=cont1115_bootstrap_open(&path,mode);assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(a).unwrap().ordered().unwrap(),result);assert!(submit(&cold,false,original.effect_id).unwrap().iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&path,mode);assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(a).unwrap().ordered().unwrap(),result);assert!(submit(&cold,false,original.effect_id).unwrap().iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));drop(cold);cont1168_group_cleanup(&path,mode);println!("CONT1217_GROUP_HISTORICAL mode={mode} members=3 exact_handle=true conflict_atomic=true cold=true PASS");
    }
}

#[test]
fn cont1217_group_historical_inverse_lease_matrix(){
    use crate::{RevisionGroupMember1214,RevisionGroupAdmission1215,SourceIssuedFiniteRelationEdit657};
    for mode in 0..3u64 {for staged in [false,true] {
        let base=2_217_700+mode*100+10*u64::from(staged);let (context,registry,relations,path,native)=cont1168_group_new_fixture(mode,base,4,"historical-inverse-lease");let a=relations[0];
        let initial=native.snapshot().unwrap();let rel=initial.physical_direct_root().relation(a).unwrap();let handles=rel.occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>();let old=rel.row(handles[0]).unwrap();let retired=rel.row(handles[1]).unwrap();let mut post=old.clone();post[2]=Value::F64Bits(8f64.to_bits());let created=vec![Value::I64(777),Value::I64(10),Value::F64Bits(3f64.to_bits())];
        let formation=RevisionId::new(base+1);let edit=SourceIssuedFiniteRelationEdit657{relation:a,removed:vec![(handles[1],retired.clone())],updated:vec![(handles[0],old.clone(),post.clone())],created:vec![created.clone()]};let effect=native.issue_source_issued_finite_effect657(initial.revision_id(),formation,&[edit]).unwrap();native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+1)),&effect).unwrap();
        let original=native.source_head_inverse_requirements640(&native.snapshot().unwrap()).unwrap().unwrap();assert_eq!(original.requirements.len(),3);
        let pre=native.snapshot().unwrap();let current=pre.physical_direct_root().relation(a).unwrap();let created_handle=current.occurrence().iter_occurrence_handles_in_logical_order().find(|&h|current.row(h)==Some(created.clone())).unwrap();assert!(current.row(handles[1]).is_none());
        let ty=RelExpr::Scan(a).typecheck(&context,&registry).unwrap();let extra=vec![Value::I64(888),Value::I64(10),Value::F64Bits(2f64.to_bits())];let independent=RelationDelta{inserted:vec![extra.clone()],removed:vec![],result_type:ty.clone()};let conflict=RelationDelta{inserted:vec![],removed:vec![created.clone()],result_type:ty};
        let submit=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,bad:bool|{
            let first=[cont1154_edit(a,if bad{&conflict}else{&independent})];let members=[RevisionGroupMember1214{transaction_id:ClientTransactionId::new(u128::from(base+10)),target_revision:RevisionId::new(base+2),mutations:&first,model_delta:None,cascade:false,historical_inverse1217:None, guard1219: None, relational1219: &[], observation_formation1227: None},RevisionGroupMember1214{transaction_id:ClientTransactionId::new(u128::from(base+11)),target_revision:RevisionId::new(base+3),mutations:&[],model_delta:None,cascade:false,historical_inverse1217:Some((original.effect_id,formation)), guard1219: None, relational1219: &[], observation_formation1227: None}];rt.commit_revision_group1214(formation,context.revision(),&members,RevisionGroupAdmission1215::Reject)
        };
        let mut target=context.clone();target.schema=Schema::new(SchemaRevisionId::new(base+4));for (index,relation) in relations.into_iter().enumerate(){let def=context.schema.relation(relation).unwrap().clone();let ids=(0..def.columns.len()).map(|column|sid(base+30+index as u64*4+column as u64)).collect();target.schema.define_relation_with_column_ids(def,ids).unwrap();}
        let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],relations.into_iter().map(|relation|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:relation,transform:RelExpr::Scan(relation)})).collect());let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+60)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+61)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
        let mut verified=false;let mut expected=None;
        native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+90)),&context,&program,&complement,5,staged,|attempt,_|{
            if attempt!=0{return;}
            assert_eq!(native.test_lease_building_i0005(),Some(!staged));let credits=native.test_lease_remaining1098().unwrap();let debt=native.test_physical_debt1114();assert!(submit(&native,true).is_err());assert_eq!(native.test_lease_remaining1098(),Some(credits));assert_eq!(native.test_physical_debt1114(),debt);assert_eq!(native.snapshot().unwrap().revision_id(),formation);
            let result=submit(&native,false);assert!(result.as_ref().is_ok_and(|r|r.iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::Committed(_)))),"historical group lease: {result:?}");let after=native.test_lease_remaining1098().unwrap();assert_eq!(after.0,credits.0-2);assert!(after.1<credits.1&&after.2<credits.2&&after.3<credits.3);
            let head=native.snapshot().unwrap();let rel=head.physical_direct_root().relation(a).unwrap();assert_eq!(rel.row(handles[0]),Some(old.clone()));assert!(rel.row(handles[1]).is_none());assert!(rel.row(created_handle).is_none());let rows=rel.ordered().unwrap();assert_eq!(rows.len(),5);let last=rel.occurrence().iter_occurrence_handles_in_logical_order().last().unwrap();assert!(last.slot>handles[1].slot);assert!(!handles.contains(&last));assert_eq!(rel.row(last),Some(retired.clone()));expected=Some(rows.into_iter().map(|(_,r)|r).collect::<Vec<_>>());assert_eq!(pre.physical_direct_root().relation(a).unwrap().row(handles[0]),Some(post.clone()));assert!(submit(&native,false).unwrap().iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));assert_eq!(native.test_lease_remaining1098(),Some(after));verified=true;println!("CONT1217_HISTORICAL_LEASE mode={mode} staged={staged} coordinates={} bytes={} work={} PASS",credits.1-after.1,credits.2-after.2,credits.3-after.3);
        }).unwrap();assert!(verified);let expected=expected.unwrap();let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();assert_eq!(head.source_semantic_context460(),&target);assert_eq!(head.physical_direct_root().relation(a).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),expected);assert!(submit(rt,false).unwrap().iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));};verify(&native);drop(initial);drop(pre);drop(native);let cold=cont1115_bootstrap_open(&path,mode);verify(&cold);drop(cold);cont1168_group_cleanup(&path,mode);
    }}
}
#[cfg(target_os="linux")]
fn cont1218_historical_crash_submit(rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,base:u64,context:&SemanticContext,registry:&SemanticRegistry,a:SemanticId,id:u128)->Result<Vec<DurableRuntimeCommitOutcome>,DurableRuntimeCommitError>{
    let ty=RelExpr::Scan(a).typecheck(context,registry).unwrap();
    let extra=RelationDelta{inserted:vec![vec![Value::I64(888),Value::I64(10),Value::F64Bits(2f64.to_bits())]],removed:vec![],result_type:ty.clone()};
    let tail=RelationDelta{inserted:vec![vec![Value::I64(999),Value::I64(11),Value::F64Bits(3f64.to_bits())]],removed:vec![],result_type:ty};
    let first=[cont1154_edit(a,&extra)];let last=[cont1154_edit(a,&tail)];
    let members=[crate::RevisionGroupMember1214{transaction_id:ClientTransactionId::new(u128::from(base+10)),target_revision:RevisionId::new(base+3),mutations:&first,model_delta:None,cascade:false,historical_inverse1217:None, guard1219: None, relational1219: &[], observation_formation1227: None},crate::RevisionGroupMember1214{transaction_id:ClientTransactionId::new(u128::from(base+11)),target_revision:RevisionId::new(base+4),mutations:&[],model_delta:None,cascade:false,historical_inverse1217:Some((id,RevisionId::new(base+1))), guard1219: None, relational1219: &[], observation_formation1227: None},crate::RevisionGroupMember1214{transaction_id:ClientTransactionId::new(u128::from(base+12)),target_revision:RevisionId::new(base+5),mutations:&last,model_delta:None,cascade:false,historical_inverse1217:None, guard1219: None, relational1219: &[], observation_formation1227: None}];
    rt.commit_revision_group1214(RevisionId::new(base+2),context.revision(),&members,crate::RevisionGroupAdmission1215::Reject)
}

#[cfg(target_os="linux")]
#[test]
fn cont1218_historical_crash_worker(){
    let Some(path)=std::env::var_os("CONT1218_HISTORICAL_PATH")else{return;};
    let mode=std::env::var("CONT1218_HISTORICAL_MODE").unwrap().parse().unwrap();let base=std::env::var("CONT1218_HISTORICAL_BASE").unwrap().parse::<u64>().unwrap();let id=std::env::var("CONT1218_HISTORICAL_EFFECT").unwrap().parse().unwrap();
    let (context,registry,relations,_,_)=cont1159_mixed_bundle_with_materialization1163(base,4,1,true);let rt=cont1115_bootstrap_open(std::path::Path::new(&path),mode);
    let result=cont1218_historical_crash_submit(&rt,base,&context,&registry,relations[0],id);
    if std::env::var("CFMD_CONT1168_GROUP_FAULT").unwrap()=="uncertain"{assert!(matches!(result,Err(DurableRuntimeCommitError::CommitDurabilityUncertain(_))),"{result:?}");assert!(rt.snapshot().is_err());return;}
    panic!("missed historical group crash boundary: {result:?}");
}

#[cfg(target_os="linux")]
#[test]
fn cont1218_historical_crash_matrix(){
    use crate::SourceIssuedFiniteRelationEdit657;
    for mode in 0..3{for point in ["before_write","torn_body","torn_root","after_sync","uncertain"]{
        let base=2_218_400+100*mode;let (context,registry,relations,path,rt)=cont1168_group_new_fixture(mode,base,4,point);let a=relations[0];
        let initial=rt.snapshot().unwrap();let rel=initial.physical_direct_root().relation(a).unwrap();let handles=rel.occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>();let old=rel.row(handles[0]).unwrap();let retired=rel.row(handles[1]).unwrap();let mut post=old.clone();post[2]=Value::F64Bits(8f64.to_bits());let created=vec![Value::I64(777),Value::I64(10),Value::F64Bits(3f64.to_bits())];
        let edit=SourceIssuedFiniteRelationEdit657{relation:a,removed:vec![(handles[1],retired.clone())],updated:vec![(handles[0],old.clone(),post.clone())],created:vec![created.clone()]};let target=RevisionId::new(base+1);
        let effect=rt.issue_source_issued_finite_effect657(initial.revision_id(),target,&[edit]).unwrap();rt.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+1)),&effect).unwrap();let id=rt.source_head_inverse_requirements640(&rt.snapshot().unwrap()).unwrap().unwrap().effect_id;
        let pre=RelationDelta{inserted:vec![post.clone()],removed:vec![],result_type:RelExpr::Scan(a).typecheck(&context,&registry).unwrap()};let edits=[cont1154_edit(a,&pre)];rt.commit_relation_group1168(target,context.revision(),&[(ClientTransactionId::new(u128::from(base+2)),RevisionId::new(base+2),&edits)]).unwrap();
        let before=rt.snapshot().unwrap();let rows=before.physical_direct_root().relation(a).unwrap().ordered().unwrap();drop(before);drop(initial);drop(rt);
        let marker=path.with_extension("group1218-marker");let mut child=std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact","tests::cont1218_historical_crash_worker","--nocapture"]).env("CONT1218_HISTORICAL_PATH",&path).env("CONT1218_HISTORICAL_MODE",mode.to_string()).env("CONT1218_HISTORICAL_BASE",base.to_string()).env("CONT1218_HISTORICAL_EFFECT",id.to_string()).env("CFMD_CONT1168_GROUP_FAULT",point).env("CFMD_CONT1168_GROUP_MARKER",&marker).spawn().unwrap();
        if point=="uncertain"{assert!(child.wait().unwrap().success());}else{
            let until=std::time::Instant::now()+std::time::Duration::from_secs(30);while !marker.is_file(){if let Some(status)=child.try_wait().unwrap(){panic!("historical group child exited {mode}/{point}: {status}");}if std::time::Instant::now()>=until{child.kill().unwrap();child.wait().unwrap();panic!("historical group marker timeout");}std::thread::sleep(std::time::Duration::from_millis(5));}
            child.kill().unwrap();use std::os::unix::process::ExitStatusExt;assert_eq!(child.wait().unwrap().signal(),Some(9));std::fs::remove_file(marker).unwrap();
        }
        let cold=cont1115_bootstrap_open(&path,mode);let committed=matches!(point,"after_sync"|"uncertain");
        let check=|db:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,applied:bool|{
            let snap=db.snapshot().unwrap();let rel=snap.physical_direct_root().relation(a).unwrap();let actual=rel.ordered().unwrap();assert_eq!(snap.revision_id(),RevisionId::new(base+if applied{5}else{2}));
            if applied{assert_eq!(rel.row(handles[0]),Some(old.clone()));assert!(rel.row(handles[1]).is_none());assert_eq!(actual.iter().filter(|(_,r)|r==&retired).count(),1);assert_eq!(actual.iter().filter(|(_,r)|r==&post).count(),1);assert!(!actual.iter().any(|(_,r)|r==&created));assert_eq!(actual.len(),rows.len()+2);}else{assert_eq!(actual,rows);}
        };
        check(&cold,committed);let outcomes=cont1218_historical_crash_submit(&cold,base,&context,&registry,a,id).unwrap();assert_eq!(outcomes.len(),3);assert!(outcomes.iter().all(|o|if committed{matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})}else{matches!(o,DurableRuntimeCommitOutcome::Committed(_))}));check(&cold,true);
        assert!(cont1218_historical_crash_submit(&cold,base,&context,&registry,a,id+1).is_err());cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&path,mode);check(&cold,true);assert!(cont1218_historical_crash_submit(&cold,base,&context,&registry,a,id).unwrap().iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));drop(cold);cont1168_group_cleanup(&path,mode);
        println!("CONT1218_HISTORICAL_CRASH mode={mode} point={point} committed={committed} PASS");
    }}
}

fn cont1219_guarded_group_submit(db: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>, context: &SemanticContext, registry: &SemanticRegistry, relations: [SemanticId;2], field: SemanticId, entity: EntityId, base:u64, variant:u8) -> Result<Vec<DurableRuntimeCommitOutcome>,DurableRuntimeCommitError> {
    let patch = |value| DurableModelDelta::from_parts(kernel_durability::DurableModelDeltaFields { fields: vec![kernel_durability::DurableFieldPatch { field, owner:entity,value:Some(Value::I64(value)) }], ..Default::default() });
    let second=patch(2); let third=patch(3);
    let insert=|relation| RelationDelta { inserted:vec![vec![Value::I64(7)]],removed:vec![],result_type:RelExpr::Scan(relation).typecheck(context,registry).unwrap() };
    let left=insert(relations[0]);let right=insert(relations[1]);
    let left_edits=[cont1154_edit(relations[0],&left)];let right_edits=[cont1154_edit(relations[1],&right)];
    let observed=RevisionId::new(base+2);
    let guard=RuntimeGuardObservationFootprint::with_exact_values(observed,[(RuntimeHistoryCoordinate::Field{field,owner:entity},Some(Value::I64(if matches!(variant,1|6) {1}else{2})))]).unwrap();
    let prefixed = matches!(variant,4|5|6|7);
    let relation = if prefixed {relations[1]} else {relations[0]};
    let prefix = if prefixed { kernel_durability::DurableIntentPrefix::empty().append(vec![kernel_durability::DurableRelationMutation{relation,inserted:vec![vec![Value::I64(if variant==5{8}else{7})]],removed:vec![],object_field_writes:vec![],authorization:Default::default()}]) } else {kernel_durability::DurableIntentPrefix::empty()};
    let mut model=kernel_model::DatabaseState::default().model;
    model.relations.insert(relation,vec![vec![Value::I64(7)],vec![Value::I64(8)],vec![Value::I64(if matches!(variant,2|5) {8}else{7})]]);
    let mut plan=MaterializedRelPlanState::build(&RelExpr::Scan(relation),&model,context,registry).unwrap();plan.bind_revision(observed).unwrap();
    let observations=[RuntimeRelationalCausalObservation { observation_id:if matches!(variant,3|7) {2}else{1}, observed_revision:observed,intent_prefix:prefix,capsule:kernel_query::RelCausalCapsule::capture(&plan).unwrap(),plan_factor_count_proof700:None,multi_root_count_proof703:None,mixed_count_sum_proof707:None,forest_cohort_receipt732:None }];
    let members=[
        crate::RevisionGroupMember1214 { transaction_id:ClientTransactionId::new(u128::from(base+10)),target_revision:RevisionId::new(base+1),mutations:&[],model_delta:Some(&second),cascade:false,historical_inverse1217:None,guard1219:None,relational1219:&[], observation_formation1227: None},
        crate::RevisionGroupMember1214 { transaction_id:ClientTransactionId::new(u128::from(base+11)),target_revision:RevisionId::new(base+2),mutations:&left_edits,model_delta:None,cascade:false,historical_inverse1217:None,guard1219:None,relational1219:&[], observation_formation1227: None},
        crate::RevisionGroupMember1214 { transaction_id:ClientTransactionId::new(u128::from(base+12)),target_revision:RevisionId::new(base+3),mutations:&right_edits,model_delta:Some(&third),cascade:false,historical_inverse1217:None,guard1219:Some(&guard),relational1219:&observations, observation_formation1227: None},
    ];
    db.commit_revision_group1214(RevisionId::new(base),context.revision(),&members,crate::RevisionGroupAdmission1215::Reject)
}

fn cont1219_guarded_group_case(mode:u64,lease:Option<bool>,prefixed:bool) {
    let base=2_219_000+u64::from(prefixed)*500+mode*100+10*lease.map_or(0,|s|1+u64::from(s));
    let (context,registry,relations,field,entity,target,program,complement,bundle)=cont1214_mixed_group_context(base);
    let dir=durable_test_dir(&format!("cont1219-guarded-{mode}-{lease:?}-{prefixed}"));let path=if mode==0 {dir}else{dir.with_extension("cfmd")};
    let db=cont1214_group_create(base,mode,&path,bundle,&registry);
    let submit=|db:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,variant|cont1219_guarded_group_submit(db,&context,&registry,relations,field,entity,base,variant);
    let good=if prefixed{4}else{0};let bad=if prefixed{[6,5]}else{[1,2]};let bad_retry=if prefixed{[6,7]}else{[1,3]};
    let commit=||{
        let before=db.test_lease_remaining1098();
        for variant in bad {let result=submit(&db,variant);assert!(result.is_err(),"forged guard {variant}: {result:?}");assert_eq!(db.test_lease_remaining1098(),before);cont1214_verify_group(&db,&context,&registry,relations,field,entity,base,false,false);}
        let result=submit(&db,good);assert!(result.as_ref().is_ok_and(|r|r.iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::Committed(_)))),"{result:?}");
        cont1214_verify_group(&db,&context,&registry,relations,field,entity,base,true,false);
        let after=db.test_lease_remaining1098();if let Some(before)=before{let after=after.unwrap();assert_eq!(after.0,before.0-3);assert!(after.1<before.1&&after.2<before.2&&after.3<before.3);println!("CONT1219_GUARDED_CREDIT {mode} {lease:?} prefixed={prefixed} {before:?} {after:?}");}
        assert!(submit(&db,good).unwrap().iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));for variant in bad_retry{assert!(submit(&db,variant).is_err());}assert_eq!(db.test_lease_remaining1098(),after);
    };
    if let Some(staged)=lease{let mut attempts=0;db.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+90)),&context,&program,&complement,5,staged,|attempt,_|{attempts+=1;if attempt==0{commit();}}).unwrap();assert_eq!(attempts,2);}else{commit();}
    drop(db);let cold=cont1115_bootstrap_open(&path,mode);
    cont1214_verify_group(&cold,if lease.is_some(){&target}else{&context},&registry,relations,field,entity,base,true,lease.is_some());
    assert!(submit(&cold,good).unwrap().iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));for variant in bad_retry{assert!(submit(&cold,variant).is_err());}
    if lease.is_none(){cold.release_causal_history_rowless938().unwrap().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let retired=cont1115_bootstrap_open(&path,mode);assert!(submit(&retired,good).unwrap().iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));for variant in bad_retry{assert!(submit(&retired,variant).is_err());}drop(retired);}else{
        cold.checkpoint_rowless458().unwrap();
        cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);
        let reopened=cont1115_bootstrap_open(&path,mode);
        cont1214_verify_group(&reopened,&target,&registry,relations,field,entity,base,true,true);
        assert!(submit(&reopened,good).unwrap().iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));
        for variant in bad_retry{assert!(submit(&reopened,variant).is_err());}drop(reopened);
    }
    cont1168_group_cleanup(&path,mode);println!("CONT1219_GUARDED_GROUP {mode} {lease:?} prefixed={prefixed} PASS");
}
#[test]
fn cont1219_guarded_group_storage_matrix(){for mode in 0..3{cont1219_guarded_group_case(mode,None,false);cont1219_guarded_group_case(mode,None,true);}}
#[test]
fn cont1219_guarded_group_lease_matrix(){for mode in 0..3{for staged in [false,true]{cont1219_guarded_group_case(mode,Some(staged),false);cont1219_guarded_group_case(mode,Some(staged),true);}}}

#[cfg(target_os="linux")]
#[test]
fn cont1219_guarded_crash_worker() {
    let Some(path)=std::env::var_os("CONT1219_GROUP_PATH") else { return; };
    let mode=std::env::var("CONT1219_GROUP_MODE").unwrap().parse().unwrap();
    let base=std::env::var("CONT1219_GROUP_BASE").unwrap().parse::<u64>().unwrap();
    let (context,registry,relations,field,entity,_,_,_,_)=cont1214_mixed_group_context(base);
    let db=cont1115_bootstrap_open(std::path::Path::new(&path),mode);
    let result=cont1219_guarded_group_submit(&db,&context,&registry,relations,field,entity,base,4);
    if std::env::var("CFMD_CONT1168_GROUP_FAULT").unwrap()=="uncertain" {
        assert!(matches!(result,Err(DurableRuntimeCommitError::CommitDurabilityUncertain(_))));
        assert!(db.snapshot().is_err()); return;
    }
    panic!("missed guarded crash boundary: {result:?}");
}

#[cfg(target_os="linux")]
#[test]
fn cont1219_guarded_crash_matrix() {
    for mode in 0..3 { for point in ["before_write","torn_body","torn_root","after_sync","uncertain"] {
        let base=2_219_800+mode*100;
        let (context,registry,relations,field,entity,_,_,_,bundle)=cont1214_mixed_group_context(base);
        let dir=durable_test_dir(&format!("cont1219-guarded-crash-{mode}-{point}"));
        let path=if mode==0 {dir} else {dir.with_extension("cfmd")};
        let db=cont1214_group_create(base,mode,&path,bundle,&registry); drop(db);
        let marker=path.with_extension("group1219-marker");
        let mut child=std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact","tests::cont1219_guarded_crash_worker","--nocapture"])
            .env("CONT1219_GROUP_PATH",&path).env("CONT1219_GROUP_MODE",mode.to_string())
            .env("CONT1219_GROUP_BASE",base.to_string()).env("CFMD_CONT1168_GROUP_FAULT",point)
            .env("CFMD_CONT1168_GROUP_MARKER",&marker).spawn().unwrap();
        if point=="uncertain" { assert!(child.wait().unwrap().success()); } else {
            let until=std::time::Instant::now()+std::time::Duration::from_secs(30);
            while !marker.is_file() {
                if let Some(status)=child.try_wait().unwrap(){panic!("mixed group child exited {mode}/{point}: {status}");}
                if std::time::Instant::now()>=until{child.kill().unwrap();child.wait().unwrap();panic!("mixed group marker timeout");}
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            child.kill().unwrap(); use std::os::unix::process::ExitStatusExt;
            assert_eq!(child.wait().unwrap().signal(),Some(9)); std::fs::remove_file(marker).unwrap();
        }
        let cold=cont1115_bootstrap_open(&path,mode);
        let committed=matches!(point,"after_sync"|"uncertain");
        cont1214_verify_group(&cold,&context,&registry,relations,field,entity,base,committed,false);
        let result=cont1219_guarded_group_submit(&cold,&context,&registry,relations,field,entity,base,4).unwrap();
        assert!(result.iter().all(|o|if committed{matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})}else{matches!(o,DurableRuntimeCommitOutcome::Committed(_))}));
        cont1214_verify_group(&cold,&context,&registry,relations,field,entity,base,true,false);
        drop(cold); cont1168_group_cleanup(&path,mode);
        println!("CONT1219_GUARDED_CRASH mode={mode} point={point} committed={committed} PASS");
    }}
}


fn cont1223_mixed_inverse_submit(db: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>, context: &SemanticContext, registry: &SemanticRegistry, relations: [SemanticId; 2], field: SemanticId, entity: EntityId, base: u64, model_id: u128, mixed_id: u128, conflict: bool) -> Result<Vec<DurableRuntimeCommitOutcome>, DurableRuntimeCommitError> {
    use crate::{RevisionGroupMember1214, RevisionGroupAdmission1215};
    let formation = RevisionId::new(base + 3);
    let first_target = RevisionId::new(base + 1);
    let mixed_target = formation;
    let patch = |value| DurableModelDelta::from_parts(kernel_durability::DurableModelDeltaFields { fields: vec![kernel_durability::DurableFieldPatch { field, owner: entity, value: Some(Value::I64(value)) }], ..Default::default() });
    let away = patch(4);
    let returning = patch(if conflict {5} else {3});
    let extra = RelationDelta { inserted: vec![vec![Value::I64(9)]], removed: vec![], result_type: RelExpr::Scan(relations[0]).typecheck(context,registry).unwrap() };
    let first = [cont1154_edit(relations[0], &extra)];
    let member = |ordinal, mutations, model_delta, historical_inverse1217| RevisionGroupMember1214 {
        transaction_id: ClientTransactionId::new(u128::from(base + 20 + ordinal)),
        target_revision: RevisionId::new(base + 4 + ordinal), mutations, model_delta, historical_inverse1217,
        cascade: false, guard1219: None, relational1219: &[], observation_formation1227: None,
    };
    let members = [member(0, &first, Some(&away), None), member(1, &[], Some(&returning), None),
        member(2, &[], None, Some((mixed_id, mixed_target))), member(3, &[], None, Some((model_id, first_target)))];
    db.commit_revision_group1214(formation, context.revision(), &members, RevisionGroupAdmission1215::Reject)
}

fn cont1222_mixed_inverse_group_case(mode: u64, lease: Option<bool>) {
    let base = 2_222_000 + 100 * mode + 10 * lease.map_or(0, |staged| 1 + u64::from(staged));
    let (context, registry, relations, field, entity, target, program, complement, bundle) = cont1214_mixed_group_context(base);
    let dir = durable_test_dir(&format!("cont1222-mixed-inverse-{mode}-{lease:?}"));
    let path = if mode == 0 { dir } else { dir.with_extension("cfmd") };
    let native = cont1214_group_create(base, mode, &path, bundle, &registry);
    let initial = native.snapshot().unwrap();
    let original_right = initial.physical_direct_root().relation(relations[1]).unwrap().ordered().unwrap();
    cont1214_group_submit(&native, &context, &registry, relations, field, entity, base, false, 3).unwrap();
    let formation = RevisionId::new(base + 3);
    let first_target = RevisionId::new(base + 1);
    let mixed_target = formation;
    let model_id = native.revision_history(first_target).unwrap().unwrap().into_iter().find(|r| r.target_revision == first_target).unwrap().effect_id;
    let mixed_id = native.revision_history(mixed_target).unwrap().unwrap().into_iter().find(|r| r.target_revision == mixed_target).unwrap().effect_id;
    let before = native.snapshot().unwrap();
    let before_right = before.physical_direct_root().relation(relations[1]).unwrap().ordered().unwrap();
    assert_eq!(before_right.len(), 3);
    let removed = before.physical_direct_root().relation(relations[1]).unwrap().occurrence().iter_occurrence_handles_in_logical_order().last().unwrap();
    assert_eq!(before_right[..2], original_right);
    let submit = |db: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>, conflict: bool, mixed_id: u128| cont1223_mixed_inverse_submit(db, &context, &registry, relations, field, entity, base, model_id, mixed_id, conflict);
    let commit = || {
        let credit = native.test_lease_remaining1098(); let debt = native.test_physical_debt1114();
        assert!(submit(&native, true, mixed_id).is_err());
        assert!(submit(&native, false, mixed_id+10_000).is_err());
        assert_eq!(native.snapshot().unwrap().revision_id(), formation);
        assert_eq!(native.test_lease_remaining1098(), credit); assert_eq!(native.test_physical_debt1114(), debt);
        assert_eq!(native.snapshot().unwrap().rowless_revision().non_relation_view().fields.get(&(field,entity)),Some(&Value::I64(3)));
        let outcomes = submit(&native, false, mixed_id);
        assert!(outcomes.as_ref().is_ok_and(|outcomes| outcomes.len() == 4 && outcomes.iter().all(|o| matches!(o, DurableRuntimeCommitOutcome::Committed(_)))), "mixed historical group: {outcomes:?}");
        let head = native.snapshot().unwrap();
        let right = head.physical_direct_root().relation(relations[1]).unwrap();
        assert_eq!(right.ordered().unwrap(), original_right); assert!(right.row(removed).is_none());
        assert_eq!(head.rowless_revision().non_relation_view().fields.get(&(field,entity)),Some(&Value::I64(1)));
        assert_eq!(head.materialization(kernel_types::MaterializationId::new(u128::from(base + 6))).unwrap().output_value(&context,&registry).unwrap().rows(), &[vec![Value::I64(3)]]);
        cont1089_verify_semantic_oracle(head.root(), &registry);
        let after = native.test_lease_remaining1098();
        assert!(submit(&native,false,mixed_id).unwrap().iter().all(|o| matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));
        assert!(submit(&native,false,mixed_id+1).is_err()); assert_eq!(native.test_lease_remaining1098(),after);
        if let Some(credit)=credit {let after=after.unwrap(); assert_eq!(after.0,credit.0-4); assert!(after.1<credit.1&&after.2<credit.2&&after.3<credit.3); println!("CONT1222_MIXED_INVERSE_CREDIT mode={mode} lease={lease:?} coordinates={} bytes={} work={}",credit.1-after.1,credit.2-after.2,credit.3-after.3);}
    };
    if let Some(staged)=lease {
        let mut ran=false;
        native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+90)),&context,&program,&complement,5,staged,|attempt,_|{if attempt==0{commit();ran=true;}}).unwrap();
        assert!(ran);
    } else {commit();}
    let verify=|db:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{
        let head=db.snapshot().unwrap(); let final_context=if lease.is_some(){&target}else{&context};
        assert_eq!(head.revision_id(),RevisionId::new(base+7+u64::from(lease.is_some())));
        assert_eq!(head.source_semantic_context460(),final_context);
        assert_eq!(head.rowless_revision().non_relation_view().fields.get(&(field,entity)),Some(&Value::I64(1)));
        let expected=if lease.is_some(){[vec![7,7],vec![7,8,7,8]]}else{[vec![7,8,7,9],vec![7,8]]};
        for (relation,values) in relations.into_iter().zip(expected){assert_eq!(head.physical_direct_root().relation(relation).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),values.into_iter().map(|n|vec![Value::I64(n)]).collect::<Vec<_>>());}
        cont1089_verify_semantic_oracle(head.root(),&registry);
        assert!(submit(db,false,mixed_id).unwrap().iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));
        assert!(submit(db,false,mixed_id+1).is_err());
    };
    verify(&native);
    assert_eq!(before.rowless_revision().non_relation_view().fields.get(&(field,entity)),Some(&Value::I64(3)));
    assert_eq!(before.physical_direct_root().relation(relations[1]).unwrap().ordered().unwrap(),before_right);
    drop(before);drop(initial);drop(native);
    let cold=cont1115_bootstrap_open(&path,mode);verify(&cold);
    cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);
    let cold=cont1115_bootstrap_open(&path,mode);verify(&cold);
    if lease.is_none(){cold.release_causal_history_rowless938().unwrap().unwrap();verify(&cold);cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let retired=cont1115_bootstrap_open(&path,mode);verify(&retired);drop(retired);}else{drop(cold);}
    cont1168_group_cleanup(&path,mode);
    println!("CONT1222_MIXED_INVERSE_GROUP mode={mode} lease={lease:?} returning_field=true exact_duplicate_identity=true private_model_inverse=true cold_retry=true PASS");
}

#[test]
fn cont1222_mixed_inverse_group_storage_matrix(){for mode in 0..3{cont1222_mixed_inverse_group_case(mode,None);}}
#[test]
fn cont1222_mixed_inverse_group_lease_matrix(){for mode in 0..3{for staged in [false,true]{cont1222_mixed_inverse_group_case(mode,Some(staged));}}}

#[cfg(target_os = "linux")]
#[test]
fn cont1223_mixed_inverse_crash_worker() {
    let Some(path) = std::env::var_os("CONT1223_GROUP_PATH") else { return; };
    let mode = std::env::var("CONT1223_GROUP_MODE").unwrap().parse().unwrap();
    let base = std::env::var("CONT1223_GROUP_BASE").unwrap().parse::<u64>().unwrap();
    let model_id = std::env::var("CONT1223_MODEL_ID").unwrap().parse().unwrap();
    let mixed_id = std::env::var("CONT1223_MIXED_ID").unwrap().parse().unwrap();
    let (context, registry, relations, field, entity, _, _, _, _) = cont1214_mixed_group_context(base);
    let db = cont1115_bootstrap_open(std::path::Path::new(&path), mode);
    let result = cont1223_mixed_inverse_submit(&db, &context, &registry, relations, field, entity, base, model_id, mixed_id, false);
    if std::env::var("CFMD_CONT1168_GROUP_FAULT").unwrap() == "uncertain" {
        assert!(matches!(result, Err(DurableRuntimeCommitError::CommitDurabilityUncertain(_))), "{result:?}");
        assert!(db.snapshot().is_err());
        return;
    }
    panic!("missed mixed historical crash boundary: {result:?}");
}

#[cfg(target_os = "linux")]
#[test]
fn cont1223_mixed_inverse_crash_matrix() {
    for mode in 0..3 {
        for point in ["before_write", "torn_body", "torn_root", "after_sync", "uncertain"] {
            let base = 2_223_000 + mode * 100;
            let (context, registry, relations, field, entity, _, _, _, bundle) = cont1214_mixed_group_context(base);
            let dir = durable_test_dir(&format!("cont1223-mixed-crash-{mode}-{point}"));
            let path = if mode == 0 { dir } else { dir.with_extension("cfmd") };
            let db = cont1214_group_create(base, mode, &path, bundle, &registry);
            let original_right = db.snapshot().unwrap().physical_direct_root().relation(relations[1]).unwrap().ordered().unwrap();
            cont1214_group_submit(&db, &context, &registry, relations, field, entity, base, false, 3).unwrap();
            let model_target = RevisionId::new(base + 1);
            let mixed_target = RevisionId::new(base + 3);
            let model_id = db.revision_history(model_target).unwrap().unwrap().into_iter().find(|r| r.target_revision == model_target).unwrap().effect_id;
            let mixed_id = db.revision_history(mixed_target).unwrap().unwrap().into_iter().find(|r| r.target_revision == mixed_target).unwrap().effect_id;
            let before = db.snapshot().unwrap();
            let before_right = before.physical_direct_root().relation(relations[1]).unwrap().ordered().unwrap();
            assert_eq!(before_right.len(), 3);
            let removed = before.physical_direct_root().relation(relations[1]).unwrap().occurrence().iter_occurrence_handles_in_logical_order().last().unwrap();
            drop(before); drop(db);
            let marker = path.with_extension("group1223-marker");
            let mut child = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "tests::cont1223_mixed_inverse_crash_worker", "--nocapture"])
                .env("CONT1223_GROUP_PATH", &path).env("CONT1223_GROUP_MODE", mode.to_string())
                .env("CONT1223_GROUP_BASE", base.to_string()).env("CONT1223_MODEL_ID", model_id.to_string())
                .env("CONT1223_MIXED_ID", mixed_id.to_string()).env("CFMD_CONT1168_GROUP_FAULT", point)
                .env("CFMD_CONT1168_GROUP_MARKER", &marker).spawn().unwrap();
            if point == "uncertain" { assert!(child.wait().unwrap().success()); } else {
                let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
                while !marker.is_file() {
                    if let Some(status) = child.try_wait().unwrap() { panic!("mixed inverse child exited {mode}/{point}: {status}"); }
                    if std::time::Instant::now() >= until { child.kill().unwrap(); child.wait().unwrap(); panic!("mixed inverse marker timeout"); }
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                child.kill().unwrap();
                use std::os::unix::process::ExitStatusExt;
                assert_eq!(child.wait().unwrap().signal(), Some(9));
                std::fs::remove_file(marker).unwrap();
            }
            let cold = cont1115_bootstrap_open(&path, mode);
            let committed = matches!(point, "after_sync" | "uncertain");
            let verify = |db: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>, applied: bool| {
                let head = db.snapshot().unwrap();
                assert_eq!(head.revision_id(), RevisionId::new(base + if applied {7} else {3}));
                let right = head.physical_direct_root().relation(relations[1]).unwrap();
                assert_eq!(right.ordered().unwrap(), if applied {original_right.clone()} else {before_right.clone()});
                assert_eq!(right.row(removed).is_none(), applied);
                assert_eq!(head.rowless_revision().non_relation_view().fields.get(&(field, entity)), Some(&Value::I64(if applied {1} else {3})));
                let left = head.physical_direct_root().relation(relations[0]).unwrap().ordered().unwrap().into_iter().map(|(_, r)| r).collect::<Vec<_>>();
                let mut expected = vec![vec![Value::I64(7)], vec![Value::I64(8)], vec![Value::I64(7)]];
                if applied { expected.push(vec![Value::I64(9)]); }
                assert_eq!(left, expected);
                cont1089_verify_semantic_oracle(head.root(), &registry);
            };
            let submit = |db: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>, id| cont1223_mixed_inverse_submit(db, &context, &registry, relations, field, entity, base, model_id, id, false);
            verify(&cold, committed);
            let outcomes = submit(&cold, mixed_id).unwrap();
            assert_eq!(outcomes.len(), 4);
            assert!(outcomes.iter().all(|o| if committed {matches!(o, DurableRuntimeCommitOutcome::AlreadyCommitted {..})} else {matches!(o, DurableRuntimeCommitOutcome::Committed(_))}));
            verify(&cold, true);
            assert!(submit(&cold, mixed_id + 1).is_err());
            cold.checkpoint_rowless458().unwrap(); cold.compact_obsolete_generations_rowless456().unwrap(); drop(cold);
            let cold = cont1115_bootstrap_open(&path, mode); verify(&cold, true);
            assert!(submit(&cold, mixed_id).unwrap().iter().all(|o| matches!(o, DurableRuntimeCommitOutcome::AlreadyCommitted {..})));
            cold.release_causal_history_rowless938().unwrap().unwrap(); cold.compact_obsolete_generations_rowless456().unwrap(); drop(cold);
            let cold = cont1115_bootstrap_open(&path, mode); verify(&cold, true);
            assert!(submit(&cold, mixed_id).unwrap().iter().all(|o| matches!(o, DurableRuntimeCommitOutcome::AlreadyCommitted {..})));
            assert!(submit(&cold, mixed_id + 1).is_err()); drop(cold);
            cont1168_group_cleanup(&path, mode);
            println!("CONT1223_MIXED_INVERSE_CRASH mode={mode} point={point} committed={committed} PASS");
        }
    }
}

fn cont1223_reference_prefix_case(mode: u64, lease: Option<bool>, incidence: bool, stale_mode: u8) {
    use kernel_schema::{ObjectDef, OwnedRelationshipDef, OrphanPolicyDef};
    let base = 2_223_400 + 10_000 * u64::from(stale_mode) + 1000 * u64::from(incidence) + mode * 100 + 10 * lease.map_or(0, |staged| 1 + u64::from(staged));
    use crate::{RevisionGroupMember1214, RevisionGroupAdmission1215};
    let (mut context, mut registry, left, right, eq) = two_relation_context();
    let (kind, field, object, identity, historical_eq, reference_eq, prefix_relation, incident_relation) =
        (sid(base+1),sid(base+2),sid(base+3),sid(base+4),sid(base+5),sid(base+6),sid(base+7),sid(base+8));
    let entities = std::array::from_fn::<_,3,_>(|i| EntityId::new(u128::from(base+20+i as u64)));
    let digest = registry.install_equivalence(EquivalenceModule::HistoricalEntityIdExact(kind));
    context.environment.pin_module(historical_eq,digest);
    let digest = registry.install_equivalence(EquivalenceModule::LiveEntityIdExact(kind));
    context.environment.pin_module(reference_eq,digest);
    let define = |schema: &mut Schema| {
        schema.define_field(FieldDef { id: field, owner: kind, value: TypeExpr::Scalar(ScalarType::I64) }).unwrap();
        schema.define_relation_with_column_ids(RelationDef { id: object,
            columns: vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(kind))],
            semantics: RelationSemantics::Set { column_equivalences: vec![historical_eq] } }, vec![identity]).unwrap();
        schema.define_object(ObjectDef { relation: object, entity_type: kind, identity_column: identity }).unwrap();
        schema.define_relation(RelationDef { id: prefix_relation,
            columns: vec![TypeExpr::Scalar(if incidence { ScalarType::HistoricalEntityId(kind) } else { ScalarType::LiveEntityRef(kind) }), TypeExpr::Scalar(ScalarType::I64)],
            semantics: RelationSemantics::Set { column_equivalences: vec![if incidence { historical_eq } else { reference_eq },eq] } }).unwrap();
        if incidence { schema.define_owned_relationship(OwnedRelationshipDef { relation:prefix_relation,target_relation:object,
            target_column:sid(1), orphan_policy:OrphanPolicyDef::DeleteIfUnowned }).unwrap(); }
        schema.define_relation(RelationDef { id:incident_relation, columns:vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(kind)),TypeExpr::Scalar(ScalarType::I64)],
            semantics:RelationSemantics::Bag { column_equivalences:vec![historical_eq,eq] } }).unwrap();
    };
    define(&mut context.schema);
    let mut target = context.clone();target.schema=Schema::new(SchemaRevisionId::new(base+1));define(&mut target.schema);
    for (i,r) in [left,right].into_iter().enumerate(){target.schema.define_relation_with_column_ids(context.schema.relation(r).unwrap().clone(),vec![sid(base+40+i as u64)]).unwrap();}
    let row = |n| vec![Value::I64(n)];
    let historical=|id| Value::HistoricalEntityId{entity_type:kind,id};
    let prefix_row=|id,n|vec![if incidence {historical(id)} else {Value::LiveEntityRef{entity_type:kind,id}},Value::I64(n)];
    let incident_row=|id,n|vec![historical(id),Value::I64(n)];
    let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],vec![
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:left,transform:RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(left)),column:0,value:Value::I64(7),equivalence:eq}}),
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:right,transform:RelExpr::Union{left:Box::new(RelExpr::Scan(right)),right:Box::new(RelExpr::Scan(right))}}),
    ]);
    program.verify(&context,&registry).unwrap();
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+42)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+43)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let mat=kernel_types::MaterializationId::new(u128::from(base+44));
    let join=|a,b|RelExpr::JoinEq{left:Box::new(a),right:Box::new(b),left_column:0,right_column:0,equivalence:eq};
    let prefix_mat=kernel_types::MaterializationId::new(u128::from(base+45));
    let specs=[RuntimeMaterializationSpec{id:mat,query:RelExpr::Group{input:Box::new(join(join(RelExpr::Scan(left),RelExpr::Scan(right)),RelExpr::Scan(right))),group_columns:vec![],group_equivalences:vec![],aggregate:AggregateSpec::Count{result_equivalence:eq}}},RuntimeMaterializationSpec{id:prefix_mat,query:RelExpr::Scan(prefix_relation)}];
    let mut state=kernel_model::DatabaseState::default();
    for id in entities {state.lifecycle.entities.insert(id);state.lifecycle.roots.insert(id);state.model.carriers.entry(kind).or_default().insert(id);state.model.fields.insert((field,id),Value::I64(1));}
    state.model.relations.insert(object,entities.iter().map(|id|vec![historical(*id)]).collect());
    let initial_prefix=if incidence {vec![prefix_row(entities[1],1),prefix_row(entities[2],1)]} else {vec![prefix_row(entities[0],1),prefix_row(entities[1],1),prefix_row(entities[2],1)]};
    state.model.relations.insert(prefix_relation,initial_prefix.clone());state.model.relations.insert(incident_relation,vec![incident_row(entities[2],0)]);
    for r in [left,right]{state.model.relations.insert(r,vec![row(7),row(8)]);}
    let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (&rel,rows) in &state.model.relations{physical.install(rel,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows.iter().cloned().collect())).unwrap();layouts.insert(rel,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,state.clone()).unwrap();
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let dir=durable_test_dir(&format!("cont1223-reference-{mode}-{lease:?}-{incidence}"));let file=if mode==0{dir}else{dir.with_extension("cfmd")};
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let original=native.snapshot().unwrap();
    let external=u64::from(stale_mode==2);
    if external!=0 {
        let unrelated=DurableModelDelta::from_parts(kernel_durability::DurableModelDeltaFields {fields:vec![kernel_durability::DurableFieldPatch{field,owner:entities[2],value:Some(Value::I64(4))}],..Default::default()});
        let member=RevisionGroupMember1214{transaction_id:ClientTransactionId::new(u128::from(base+12)),target_revision:RevisionId::new(base+1),mutations:&[],model_delta:Some(&unrelated),cascade:false,historical_inverse1217:None,guard1219:None,relational1219:&[],observation_formation1227:None};
        native.commit_revision_group1214(RevisionId::new(base),context.revision(),&[member],RevisionGroupAdmission1215::Reject).unwrap();
    }
    let field_owner=if stale_mode!=0 && incidence {entities[2]}else{entities[1]};
    let missing=EntityId::new(u128::from(base+99));
    let submit=|db:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,variant:u8|{
        let first=DurableModelDelta::from_parts(kernel_durability::DurableModelDeltaFields {fields:vec![kernel_durability::DurableFieldPatch{field,owner:if variant==6||variant==7{entities[0]}else{field_owner},value:Some(Value::I64(2))}],..Default::default()});
        let inserted=prefix_row(if variant==1{missing}else{entities[0]},2);
        let replacement=prefix_row(entities[1],2);
        let old_owner=prefix_row(entities[1],1);
        let mut inserted_rows=vec![inserted.clone()];let mut removed_rows=vec![];
        if incidence {inserted_rows.push(replacement.clone());removed_rows.push(old_owner.clone());}
        let delta=RelationDelta{inserted:inserted_rows,removed:removed_rows,result_type:RelExpr::Scan(prefix_relation).typecheck(&context,&registry).unwrap()};
        let auth=kernel_durability::DurableRelationAuthorization{relation_write:true,..Default::default()};
        let edits=[RevisionRelationMutation{relation:prefix_relation,delta:&delta,object_field_writes:&[],authorization:auth}];
        let edit=|inserted,removed|kernel_durability::DurableRelationMutation{relation:prefix_relation,inserted,removed,object_field_writes:vec![],authorization:auth};
        let first_insert=if variant==2{prefix_row(entities[0],3)}else{inserted};
        let prefix=if incidence && variant==5 {
            // Exactly the same final signed edit and observation as variant 0,
            // but its first boundary has two owning edges for one identity.
            kernel_durability::DurableIntentPrefix::empty().append(vec![edit(vec![first_insert,replacement.clone()],vec![])]).append(vec![edit(vec![],vec![old_owner.clone()])])
        }else{
            let prefix=kernel_durability::DurableIntentPrefix::empty().append(vec![edit(vec![first_insert],vec![])]);
            if incidence{prefix.append(vec![edit(vec![replacement.clone()],vec![old_owner.clone()])])}else{prefix}
        };
        let mut virtual_model=state.model.clone();let rows=virtual_model.relations.get_mut(&prefix_relation).unwrap();
        if incidence{rows.retain(|row|row!=&old_owner);}
        rows.push(prefix_row(if incidence && variant==1{missing}else{entities[0]},if variant==3{3}else{2}));
        if incidence{rows.push(replacement);}
        let observed=RevisionId::new(if stale_mode==0{base+1}else{base});
        let mut plan=MaterializedRelPlanState::build(&RelExpr::Scan(prefix_relation),&virtual_model,&context,&registry).unwrap();plan.bind_revision(observed).unwrap();
        let observations=[RuntimeRelationalCausalObservation{observation_id:if variant==4{2}else{1},observed_revision:observed,intent_prefix:prefix,capsule:kernel_query::RelCausalCapsule::capture(&plan).unwrap(),plan_factor_count_proof700:None,multi_root_count_proof703:None,mixed_count_sum_proof707:None,forest_cohort_receipt732:None}];
        let reverse=DurableModelDelta::from_parts(kernel_durability::DurableModelDeltaFields {fields:vec![kernel_durability::DurableFieldPatch{field,owner:entities[0],value:Some(Value::I64(1))}],..Default::default()});
        let mut members=vec![RevisionGroupMember1214{transaction_id:ClientTransactionId::new(u128::from(base+10)),target_revision:RevisionId::new(base+external+1),mutations:&[],model_delta:Some(&first),cascade:false,historical_inverse1217:None,guard1219:None,relational1219:&[], observation_formation1227: None},
            RevisionGroupMember1214{transaction_id:ClientTransactionId::new(u128::from(base+11)),target_revision:RevisionId::new(base+external+2+u64::from(variant==7)),mutations:&edits,model_delta:None,cascade:false,historical_inverse1217:None,guard1219:None,relational1219:&observations, observation_formation1227: (external!=0).then_some(&original)}];
        if variant==7 { members.insert(1,RevisionGroupMember1214{transaction_id:ClientTransactionId::new(u128::from(base+13)),target_revision:RevisionId::new(base+external+2),mutations:&[],model_delta:Some(&reverse),cascade:false,historical_inverse1217:None,guard1219:None,relational1219:&[],observation_formation1227:None}); }
        db.commit_revision_group1214(RevisionId::new(base+external),context.revision(),&members,RevisionGroupAdmission1215::Reject)
    };
    let verify=|db:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,applied:bool,migrated:bool|{
        let head=db.snapshot().unwrap();assert_eq!(head.revision_id(),RevisionId::new(base+external+if applied{2+u64::from(migrated)}else{0}));
        let mut expected=initial_prefix.clone();if applied{if incidence{expected.retain(|row|row!=&prefix_row(entities[1],1));}expected.push(prefix_row(entities[0],2));if incidence{expected.push(prefix_row(entities[1],2));}}
        assert_eq!(head.physical_direct_root().relation(prefix_relation).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),expected);
        assert_eq!(head.rowless_revision().non_relation_view().fields.get(&(field,field_owner)),Some(&Value::I64(if applied{2}else if external!=0 && field_owner==entities[2]{4}else{1})));
        assert_eq!(head.materialization(prefix_mat).unwrap().output_value(if migrated{&target}else{&context},&registry).unwrap().rows(),expected.as_slice());
        cont1089_verify_semantic_oracle(head.root(),&registry);
    };
    let commit=||{
        let credit=native.test_lease_remaining1098();let debt=native.test_physical_debt1114();
        for variant in [1,2,3].into_iter().chain(incidence.then_some(5)).chain((stale_mode!=0).then_some(6)).chain((stale_mode!=0).then_some(7)){assert!(submit(&native,variant).is_err(),"invalid reference prefix {variant}");verify(&native,false,false);assert_eq!(native.test_lease_remaining1098(),credit);assert_eq!(native.test_physical_debt1114(),debt);}
        let result=submit(&native,0);assert!(result.as_ref().is_ok_and(|r|r.len()==2&&r.iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::Committed(_)))),"reference group: {result:?}");verify(&native,true,false);
        let after=native.test_lease_remaining1098();if let Some(before)=credit{let a=after.unwrap();assert_eq!(a.0,before.0-2);assert!(a.1<before.1&&a.2<before.2&&a.3<before.3);println!("CONT1223_REFERENCE_CREDIT {mode} {lease:?} coordinates={} bytes={} work={}",before.1-a.1,before.2-a.2,before.3-a.3);}
        assert!(submit(&native,0).unwrap().iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));assert!(submit(&native,4).is_err());assert_eq!(native.test_lease_remaining1098(),after);
    };
    if let Some(staged)=lease{let mut ran=false;native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+90)),&context,&program,&complement,5,staged,|attempt,_|{if attempt==0{commit();ran=true;}}).unwrap();assert!(ran);}else{commit();}
    verify(&native,true,lease.is_some());drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);verify(&cold,true,lease.is_some());assert!(submit(&cold,0).unwrap().iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));assert!(submit(&cold,4).is_err());
    cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);
    let cold=cont1115_bootstrap_open(&file,mode);verify(&cold,true,lease.is_some());assert!(submit(&cold,0).unwrap().iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));
    if lease.is_none(){cold.release_causal_history_rowless938().unwrap().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold,true,false);assert!(submit(&cold,0).unwrap().iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));assert!(submit(&cold,4).is_err());drop(cold);}else{drop(cold);}
    cont1168_group_cleanup(&file,mode);println!("CONT1223_REFERENCE_PREFIX mode={mode} lease={lease:?} owned={incidence} stale={stale_mode} PASS");
}
#[test]
fn cont1223_reference_prefix_storage_matrix(){for mode in 0..3{cont1223_reference_prefix_case(mode,None,false,0);}}
#[test]
fn cont1223_reference_prefix_lease_matrix(){for mode in 0..3{for staged in [false,true]{cont1223_reference_prefix_case(mode,Some(staged),false,0);}}}

#[test]
fn cont1226_owned_prefix_storage_matrix(){for mode in 0..3{cont1223_reference_prefix_case(mode,None,true,0);}}
#[test]
fn cont1226_owned_prefix_lease_matrix(){for mode in 0..3{for staged in [false,true]{cont1223_reference_prefix_case(mode,Some(staged),true,0);}}}

#[test]
fn cont1227_stale_prefix_storage_matrix(){for mode in 0..3{for stale in [1,2]{for owned in [false,true]{cont1223_reference_prefix_case(mode,None,owned,stale);}}}}
#[test]
fn cont1227_stale_prefix_lease_matrix(){for mode in 0..3{for staged in [false,true]{for stale in [1,2]{for owned in [false,true]{cont1223_reference_prefix_case(mode,Some(staged),owned,stale);}}}}}

#[cfg(target_os = "linux")]
fn cont1236_verify_history(
    db: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>,
    base: u64, field: SemanticId, entity: EntityId, committed: bool, migrated: bool, extra: bool,
) -> Vec<crate::RuntimeHistoryEffect> {
    let head = db.snapshot().unwrap();
    let mut cursor = db.begin_source_watch_cursor934(&head, RevisionId::new(base)).unwrap();
    let expected = if committed { 3 + usize::from(migrated) + usize::from(extra) } else { 0 };
    assert_eq!(cursor.remaining(), expected);
    let mut effects = Vec::new();
    while !cursor.complete() {
        let page = db.source_watch_page934(&head, &mut cursor, 2).unwrap();
        assert!(!page.is_empty() && page.len() <= 2);
        effects.extend(page);
    }
    assert_eq!(effects.len(), expected);
    for (i, effect) in effects.iter().enumerate() {
        assert_eq!(effect.source_revision, RevisionId::new(base + i as u64));
        assert_eq!(effect.target_revision, RevisionId::new(base + i as u64 + 1));
        assert_eq!(effect.transaction_id, ClientTransactionId::new(u128::from(base + if i == 3 + usize::from(extra) { 90 } else { 10 + i as u64 })));
        if i > 0 { assert!(effect.prerequisites.contains(&effects[i - 1].effect_id)); }
    }
    if committed {
        for (i, expected) in [(0, 1), (2, 2)] {
            let inverse = effects[i].model_complement.as_ref().unwrap();
            assert!(inverse.fields.iter().any(|p| p.field == field && p.owner == entity && p.value == Some(Value::I64(expected))));
        }
        let coordinate = RuntimeHistoryCoordinate::Field { field, owner: entity };
        assert_eq!(effects[2].causal_observation_values.get(&coordinate), Some(&Value::I64(2)));
        assert_eq!(effects[2].relational_causal_observations.len(), 1);
        let obs = &effects[2].relational_causal_observations[0];
        assert_eq!(obs.observed_revision, RevisionId::new(base + 2));
        assert_eq!(obs.observation_id, 1);
    }
    if extra {
        let inverse = effects[3].model_complement.as_ref().unwrap();
        assert!(inverse.fields.iter().any(|p| p.field == field && p.owner == entity && p.value == Some(Value::I64(3))));
    }
    if migrated {
        let cut = &effects[3 + usize::from(extra)];
        assert!(cut.semantic_change.is_some());
        assert_eq!(cut.kind, crate::RuntimeHistoryEffectKind::SchemaMigration);
    }
    let credit_before_history = db.test_lease_remaining1098();
    let receipts = db.source_causal_history639(&head).unwrap();
    assert_eq!(db.revision_history(head.revision_id()).unwrap().unwrap(), effects);
    assert_eq!(db.test_lease_remaining1098(), credit_before_history);
    assert_eq!(receipts.len(), expected);
    for effect in &effects {
        assert!(receipts.iter().any(|r| r.effect_id == effect.effect_id && r.prerequisites == effect.prerequisites && r.transaction_id == effect.transaction_id && r.source_revision == effect.source_revision && r.target_revision == effect.target_revision && r.kind == effect.kind));
    }
    effects
}

#[cfg(target_os = "linux")]
fn cont1236_second_wave(db: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>, context: &SemanticContext, field: SemanticId, entity: EntityId, base: u64) -> Result<Vec<DurableRuntimeCommitOutcome>, DurableRuntimeCommitError> {
    let patch = DurableModelDelta::from_parts(kernel_durability::DurableModelDeltaFields { fields: vec![kernel_durability::DurableFieldPatch { field, owner: entity, value: Some(Value::I64(4)) }], ..Default::default() });
    let member = crate::RevisionGroupMember1214 { transaction_id: ClientTransactionId::new(u128::from(base + 13)), target_revision: RevisionId::new(base + 4), mutations: &[], model_delta: Some(&patch), cascade: false, historical_inverse1217: None, guard1219: None, relational1219: &[], observation_formation1227: None };
    db.commit_revision_group1214(RevisionId::new(base + 3), context.revision(), &[member], crate::RevisionGroupAdmission1215::Reject)
}

#[cfg(target_os = "linux")]
#[test]
fn cont1236_integrated_crash_worker() {
    let Some(path) = std::env::var_os("CONT1236_PATH") else { return; };
    let mode = std::env::var("CONT1236_MODE").unwrap().parse::<u64>().unwrap();
    let base = std::env::var("CONT1236_BASE").unwrap().parse::<u64>().unwrap();
    let staged = std::env::var("CONT1236_STAGED").unwrap() == "1";
    let (context, registry, relations, field, entity, _, program, complement, _) = cont1214_mixed_group_context(base);
    let db = cont1115_bootstrap_open(std::path::Path::new(&path), mode);
    let pinned = db.snapshot().unwrap();
    let result = db.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base + 90)), &context, &program, &complement, 5, staged, |attempt, _| {
        let migration_fault = std::env::var_os("CFMD_NATIVE_MIGRATION_FAULT630").is_some();
        if attempt == 1 && migration_fault {
            let credit = db.test_lease_remaining1098().unwrap();
            assert!(matches!(cont1236_second_wave(&db, &context, field, entity, base).unwrap().as_slice(), [DurableRuntimeCommitOutcome::Committed(r)] if r.durable.target_revision() == RevisionId::new(base + 4)));
            let after = db.test_lease_remaining1098().unwrap();
            assert_eq!(after.0, credit.0 - 1);
            cont1236_verify_group_state(&db, &context, &registry, relations, field, entity, base, true, false, true);
            let history = cont1236_verify_history(&db, base, field, entity, true, false, true);
            assert_eq!(db.test_lease_remaining1098(), Some(after));
            let mut f = std::fs::File::create(std::env::var_os("CONT1236_EVIDENCE").unwrap()).unwrap();
            use std::io::Write;
            writeln!(f, "{history:?}").unwrap(); f.sync_all().unwrap();
            println!("CONT1236 WAVE2 mode={mode} staged={staged} credit={credit:?}->{after:?}");
            return;
        }
        if attempt != 0 { return; }
        assert_eq!(db.test_lease_building_i0005(), Some(!staged));
        let credit = db.test_lease_remaining1098().unwrap();
        let graph = db.test_nonlinear_lease1107().unwrap();
        let debt = db.test_physical_debt1114();
        let submit = |variant| cont1219_guarded_group_submit(&db, &context, &registry, relations, field, entity, base, variant);
        assert!(submit(6).is_err());
        assert_eq!(db.test_lease_remaining1098(), Some(credit));
        assert_eq!(db.test_nonlinear_lease1107(), Some(graph));
        assert_eq!(db.test_physical_debt1114(), debt);
        cont1214_verify_group(&db, &context, &registry, relations, field, entity, base, false, false);
        let outcome = submit(4);
        if std::env::var("CFMD_CONT1168_GROUP_FAULT").as_deref() == Ok("uncertain") {
            assert!(matches!(outcome, Err(DurableRuntimeCommitError::CommitDurabilityUncertain(_))), "{outcome:?}");
            assert!(db.snapshot().is_err());
            println!("CONT1236 UNCERTAIN source root fenced");
            std::process::exit(0);
        }
        let receipts = outcome.unwrap().into_iter().map(|o| match o {
            DurableRuntimeCommitOutcome::Committed(r) => r.durable,
            other => panic!("expected actual group commit: {other:?}"),
        }).collect::<Vec<_>>();
        assert_eq!(receipts.len(), 3);
        for (i, r) in receipts.iter().enumerate() {
            assert_eq!(r.target_revision(), RevisionId::new(base + i as u64 + 1));
        }
        assert!(receipts.windows(2).all(|w| w[0].commit_lsn() + 1 == w[1].prepare_lsn()));
        let after = db.test_lease_remaining1098().unwrap();
        assert_eq!(after.0, credit.0 - 3);
        assert!(after.1 < credit.1 && after.2 < credit.2 && after.3 < credit.3);
        assert!(submit(4).unwrap().iter().all(|o| matches!(o, DurableRuntimeCommitOutcome::AlreadyCommitted { .. })));
        assert!(submit(7).is_err());
        assert_eq!(db.test_lease_remaining1098(), Some(after));
        cont1214_verify_group(&db, &context, &registry, relations, field, entity, base, true, false);
        assert_eq!(pinned.revision_id(), RevisionId::new(base));
        assert_eq!(pinned.rowless_revision().non_relation_view().fields.get(&(field, entity)), Some(&Value::I64(1)));
        let history = cont1236_verify_history(&db, base, field, entity, true, false, false);
        assert_eq!(db.test_lease_remaining1098(), Some(after));
        let mut f = std::fs::File::create(std::env::var_os("CONT1236_EVIDENCE").unwrap()).unwrap();
        use std::io::Write;
        writeln!(f, "{history:?}").unwrap();
        f.sync_all().unwrap();
        println!("CONT1236 GROUP mode={mode} staged={staged} credit={credit:?}->{after:?}");
    });
    panic!("missed integrated crash boundary: {result:?}");
}

#[cfg(target_os = "linux")]
fn cont1236_integrated_crash_case(mode: u64, staged: bool, source_fault: bool, point: &str) {
    use std::{process::Command, time::{Duration, Instant}};
    let base = 2_236_000 + mode * 100 + 10 * u64::from(staged);
    let (context, registry, relations, field, entity, target, program, complement, bundle) = cont1214_mixed_group_context(base);
    let dir = durable_test_dir(&format!("cont1236-integrated-{mode}-{staged}-{source_fault}-{point}"));
    let path = if mode == 0 { dir } else { dir.with_extension("cfmd") };
    drop(cont1214_group_create(base, mode, &path, bundle, &registry));
    let marker = path.with_extension("marker1236");
    let evidence = path.with_extension("evidence1236");
    let mut command = Command::new(std::env::current_exe().unwrap());
    command.args(["--exact", "tests::cont1236_integrated_crash_worker", "--nocapture"])
        .env("CONT1236_PATH", &path).env("CONT1236_MODE", mode.to_string())
        .env("CONT1236_BASE", base.to_string()).env("CONT1236_STAGED", if staged { "1" } else { "0" })
        .env("CONT1236_EVIDENCE", &evidence);
    if source_fault {
        command.env("CFMD_CONT1168_GROUP_FAULT", point).env("CFMD_CONT1168_GROUP_MARKER", &marker);
    } else {
        command.env("CFMD_NATIVE_MIGRATION_FAULT630", point).env("CFMD_NATIVE_MIGRATION_MARKER630", &marker)
            .env("CFMD_NATIVE_MIGRATION_FAULT_ATTEMPT1107", if point.contains("credit_refund") { "1" } else { "2" });
    }
    let mut child = command.spawn().unwrap();
    let until = Instant::now() + Duration::from_secs(60);
    if point == "uncertain" {
        loop {
            if let Some(status) = child.try_wait().unwrap() { assert!(status.success(), "{status}"); break; }
            if Instant::now() >= until { child.kill().unwrap(); child.wait().unwrap(); panic!("uncertain group timeout {mode}/{staged}"); }
            std::thread::sleep(Duration::from_millis(5));
        }
    } else {
        while !marker.is_file() {
            if let Some(status) = child.try_wait().unwrap() { panic!("integrated child exited {mode}/{staged}/{source_fault}/{point}: {status}"); }
            if Instant::now() >= until { child.kill().unwrap(); child.wait().unwrap(); panic!("integrated marker timeout {mode}/{staged}/{source_fault}/{point}"); }
            std::thread::sleep(Duration::from_millis(5));
        }
        child.kill().unwrap();
        use std::os::unix::process::ExitStatusExt;
        assert_eq!(child.wait().unwrap().signal(), Some(9));
        std::fs::remove_file(marker).unwrap();
    }
    let committed = !source_fault || matches!(point, "after_sync" | "uncertain");
    let migrated = !source_fault && point == "after_commit";
    let extra = !source_fault;
    let final_revision = RevisionId::new(base + 4 + u64::from(extra));
    let cold = cont1115_bootstrap_open(&path, mode);
    assert_eq!(cold.test_lease_remaining1098(), None);
    cont1236_verify_group_state(&cold, if migrated { &target } else { &context }, &registry, relations, field, entity, base, committed, migrated, extra);
    let before = cont1236_verify_history(&cold, base, field, entity, committed, migrated, extra);
    if !source_fault {
        assert_eq!(std::fs::read_to_string(&evidence).unwrap(), format!("{:?}\n", &before[..4]));
        std::fs::remove_file(&evidence).unwrap();
    }
    let submit = |db: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>, variant| cont1219_guarded_group_submit(db, &context, &registry, relations, field, entity, base, variant);
    let tx = ClientTransactionId::new(u128::from(base + 90));
    if !source_fault && point == "after_prepare" {
        let mut wrong = complement.clone(); wrong.encoding_version = wrong.encoding_version.wrapping_add(1);
        let mut detached1358=false;
        let conflict=cold.test_migrate_schema_retry_cut1267(tx,&context,&program,&wrong,||{},|attempt,stage|{
            if stage!="recovered_prepare_pinned_off_turn"{return;}
            assert_eq!(attempt,0);
            let (serving,next)=cold.test_fifo_tickets_i0008();
            assert_eq!(serving,next,"exact recovered intent is compared after FIFO release");
            assert!(cold.test_lease_remaining1098().is_none(),"no partial lease published before verified retirement");
            assert_eq!(cont1236_verify_history(&cold, base, field, entity, committed, migrated, extra), before);
            assert!(!detached1358);detached1358=true;
        });
        assert!(detached1358,"fixture must exercise the recovered PREPARE pin");
        println!("CONT1358_RECOVERED_PREPARE mode={mode} staged={staged} off_turn=true wrong_intent_unchanged=true PASS");
        assert!(matches!(conflict, Err(DurableRuntimeCommitError::PrepareDurability(DurabilityError::Protocol { reason: "recovered PREPARE does not belong to selected native migration", .. }))), "{conflict:?}");
        assert_eq!(cont1236_verify_history(&cold, base, field, entity, committed, migrated, extra), before);
    }
    if !migrated {
        let mut attempts = 0;
        let outcome = cold.test_migrate_schema_progress_mode1115(tx, &context, &program, &complement, 5, staged, |attempt, _| {
            attempts += 1;
            if attempt != 0 { return; }
            let credit = cold.test_lease_remaining1098().unwrap();
            assert!(submit(&cold, 6).is_err());
            assert_eq!(cold.test_lease_remaining1098(), Some(credit));
            let outcomes = submit(&cold, 4).unwrap();
            assert_eq!(outcomes.len(), 3);
            for (i, o) in outcomes.iter().enumerate() {
                let expected = RevisionId::new(base + i as u64 + 1);
                assert!(if committed { matches!(o, DurableRuntimeCommitOutcome::AlreadyCommitted { target_revision } if *target_revision == expected) }
                    else { matches!(o, DurableRuntimeCommitOutcome::Committed(r) if r.durable.target_revision() == expected) });
            }
            let after = cold.test_lease_remaining1098().unwrap();
            if committed { assert_eq!(after, credit); } else { assert_eq!(after.0, credit.0 - 3); }
            assert!(submit(&cold, 7).is_err());
            assert_eq!(cold.test_lease_remaining1098(), Some(after));
        }).unwrap();
        assert!(matches!(outcome, DurableRuntimeCommitOutcome::Committed(r) if r.durable.target_revision() == final_revision));
        assert_eq!(attempts, if committed { 1 } else { 2 });
    }
    assert!(matches!(cold.migrate_schema_online1086(tx, &context, &program, &complement, 5).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { target_revision } if target_revision == final_revision));
    assert!(submit(&cold, 4).unwrap().iter().all(|o| matches!(o, DurableRuntimeCommitOutcome::AlreadyCommitted { .. })));
    assert!(submit(&cold, 7).is_err());
    if extra { assert!(matches!(cont1236_second_wave(&cold, &context, field, entity, base).unwrap().as_slice(), [DurableRuntimeCommitOutcome::AlreadyCommitted { target_revision }] if *target_revision == RevisionId::new(base + 4))); }
    cont1236_verify_group_state(&cold, &target, &registry, relations, field, entity, base, true, true, extra);
    let final_history = cont1236_verify_history(&cold, base, field, entity, true, true, extra);
    assert_eq!(&final_history[..before.len()], before.as_slice());
    let physical = cold.snapshot().unwrap().physical_direct_root().durable_physical_images324().unwrap();
    cold.checkpoint_rowless458().unwrap();
    cold.compact_obsolete_generations_rowless456().unwrap();
    drop(cold);
    let reopened = cont1115_bootstrap_open(&path, mode);
    cont1236_verify_group_state(&reopened, &target, &registry, relations, field, entity, base, true, true, extra);
    assert_eq!(cont1236_verify_history(&reopened, base, field, entity, true, true, extra), final_history);
    assert_eq!(reopened.snapshot().unwrap().physical_direct_root().durable_physical_images324().unwrap(), physical);
    assert!(submit(&reopened, 4).unwrap().iter().all(|o| matches!(o, DurableRuntimeCommitOutcome::AlreadyCommitted { .. })));
    assert!(submit(&reopened, 7).is_err());
    drop(reopened);
    cont1168_group_cleanup(&path, mode);
    println!("CONT1236_INTEGRATED mode={mode} staged={staged} source={source_fault} point={point} committed={committed} migrated={migrated} PASS");
}

#[cfg(target_os = "linux")]
#[test]
fn cont1236_integrated_source_crash_matrix() {
    for mode in 0..3 { for staged in [false, true] {
        for point in ["before_write", "torn_body", "torn_root", "after_sync", "uncertain"] {
            cont1236_integrated_crash_case(mode, staged, true, point);
        }
    }}
}

#[cfg(target_os = "linux")]
#[test]
fn cont1236_integrated_migration_crash_matrix() {
    for mode in 0..3 { for staged in [false, true] {
        for point in ["extent_reserved", "extent_staged", "before_credit_refund", "after_credit_refund", "before_prepare", "after_prepare", "after_commit"] {
            cont1236_integrated_crash_case(mode, staged, false, point);
        }
    }}
}


// A private group is prepared against an immutable source cut. A second
// writer can win after formation, and no rejected private receipt is durable.
#[test]
fn cont1237_group_off_turn_retry_matrix() {
    use crate::{RevisionGroupAdmission1215, RevisionGroupMember1214};
    for mode in 0..3u64 { for same_intent in [false,true] {
        let base=2_237_000+mode*100+10*u64::from(same_intent);
        let (context,registry,relations,path,native)=cont1168_group_new_fixture(mode,base,4,"off-turn-retry");
        let relation=relations[2];
        let formation=native.snapshot().unwrap();
        let before=formation.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
        let ty=RelExpr::Scan(relation).typecheck(&context,&registry).unwrap();
        let delta=RelationDelta{inserted:vec![vec![Value::I64(987),Value::I64(654)]],removed:vec![],result_type:ty.clone()};
        let other=RelationDelta{inserted:vec![vec![Value::I64(987),Value::I64(655)]],removed:vec![],result_type:ty};
        let edits=[cont1154_edit(relation,&delta)];let other_edits=[cont1154_edit(relation,&other)];
        let make=|tx:u64,edits| RevisionGroupMember1214{transaction_id:ClientTransactionId::new(u128::from(base+tx)),target_revision:RevisionId::new(base+1),mutations:edits,model_delta:None,cascade:false,historical_inverse1217:None,guard1219:None,relational1219:&[],observation_formation1227:None};
        let outer=[make(20,&edits)];
        let result=native.commit_revision_group_with_hook1237(formation.revision_id(),context.revision(),&outer,RevisionGroupAdmission1215::Reject,||{
            assert_eq!(native.snapshot().unwrap().revision_id(),formation.revision_id());
            let (serving,next)=native.test_fifo_tickets_i0008();assert_eq!(serving,next,"private candidate must not hold a FIFO ticket");
            let winner=[if same_intent{make(20,&edits)}else{make(21,&other_edits)}];
            let receipts=native.commit_revision_group1214(formation.revision_id(),context.revision(),&winner,RevisionGroupAdmission1215::Reject).unwrap();
            assert!(receipts.iter().all(|r|matches!(r,DurableRuntimeCommitOutcome::Committed(_))));
        });
        if same_intent{assert!(result.unwrap().iter().all(|r|matches!(r,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));}
        else{assert!(matches!(result,Err(DurableRuntimeCommitError::Runtime(PhysicalExecutionError::StalePreparedTransition))),"{result:?}");}
        let head=native.snapshot().unwrap();assert_eq!(head.revision_id(),RevisionId::new(base+1));
        let expected=head.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
        assert_eq!(expected.len(),before.len()+1);assert_eq!(&expected[..before.len()],before.as_slice());
        assert_eq!(expected.last().unwrap().1,if same_intent{delta.inserted[0].clone()}else{other.inserted[0].clone()});
        assert_eq!(formation.physical_direct_root().relation(relation).unwrap().ordered().unwrap(),before);
        let (serving,next)=native.test_fifo_tickets_i0008();assert_eq!(serving,next);
        drop(head);drop(formation);drop(native);
        let cold=cont1115_bootstrap_open(&path,mode);assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(relation).unwrap().ordered().unwrap(),expected);
        let retry=cold.commit_revision_group1214(RevisionId::new(base),context.revision(),&outer,RevisionGroupAdmission1215::Reject);
        if same_intent{assert!(retry.unwrap().iter().all(|r|matches!(r,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));}else{assert!(retry.is_err());}
        drop(cold);cont1168_group_cleanup(&path,mode);
        println!("CONT1237_OFF_TURN_RETRY mode={mode} same_intent={same_intent} PASS");
    }}
}

#[test]
fn cont1237_group_rolling_writers_matrix() {
    use crate::{RevisionGroupAdmission1215, RevisionGroupMember1214};
    for mode in 0..3u64 { for staged in [false,true] { for writers in [1usize,4,16] {
        let base=2_237_800+mode*1000+100*u64::from(staged)+writers as u64;
        let (context,registry,relations,path,native)=cont1168_group_new_fixture(mode,base,4,"off-turn-writers");
        let relation=relations[2];
        let mut target=context.clone();target.schema=Schema::new(SchemaRevisionId::new(base+1));
        for (index,r) in relations.into_iter().enumerate(){let def=context.schema.relation(r).unwrap().clone();let ids=(0..def.columns.len()).map(|col|sid(base+30+index as u64*4+col as u64)).collect();target.schema.define_relation_with_column_ids(def,ids).unwrap();}
        let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],relations.into_iter().map(|r|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:r,transform:RelExpr::Scan(r)})).collect());
        let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+2)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+3)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
        let native=Arc::new(native);let before=native.snapshot().unwrap();let ty=RelExpr::Scan(relation).typecheck(&context,&registry).unwrap();
        let mut checked=false;
        native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+90)),&context,&program,&complement,5,staged,|attempt,_|{
            if attempt!=0{return;}
            assert_eq!(native.test_lease_building_i0005(),Some(!staged));
            let formation=native.snapshot().unwrap().revision_id();let budget=native.test_lease_remaining1098().unwrap();
            let barrier=Arc::new(std::sync::Barrier::new(writers));
            let start=std::time::Instant::now();let mut tasks=Vec::new();
            for i in 0..writers {
                let rt=Arc::clone(&native);let ty=ty.clone();let barrier=Arc::clone(&barrier);let semantic=context.revision();
                tasks.push(std::thread::spawn(move||{
                    let ds=[0usize,1].map(|n|RelationDelta{inserted:vec![vec![Value::I64(990+i as i64),Value::I64(n as i64)]],removed:vec![],result_type:ty.clone()});
                    let edits=ds.each_ref().map(|d|[cont1154_edit(relation,d)]);
                    let mut stale=0usize;
                    for attempt in 0..256 {
                        let source=if attempt==0{formation}else{rt.snapshot().unwrap().revision_id()};
                        let members=[0usize,1].map(|n|RevisionGroupMember1214{transaction_id:ClientTransactionId::new(u128::from(base+100+(2*i+n) as u64)),target_revision:RevisionId::new(source.raw()+1+n as u64),mutations:&edits[n],model_delta:None,cascade:false,historical_inverse1217:None,guard1219:None,relational1219:&[],observation_formation1227:None});
                        let result=rt.commit_revision_group_with_hook1237(source,semantic,&members,RevisionGroupAdmission1215::Reject,||{if attempt==0{barrier.wait();}});
                        match result {
                            Ok(receipts)=>{assert_eq!(receipts.len(),2);assert!(receipts.iter().all(|r|matches!(r,DurableRuntimeCommitOutcome::Committed(_))));return stale;},
                            Err(DurableRuntimeCommitError::Runtime(PhysicalExecutionError::StalePreparedTransition))=>stale+=1,
                            Err(error)=>panic!("unexpected group writer rejection: {error:?}"),
                        }
                    }
                    panic!("writer did not make progress")
                }));
            }
            let stale:usize=tasks.into_iter().map(|t|t.join().unwrap()).sum();
            assert!(stale>=writers-1);assert_eq!(native.snapshot().unwrap().revision_id(),RevisionId::new(formation.raw()+2*writers as u64));
            let after=native.test_lease_remaining1098().unwrap();assert_eq!(budget.0-after.0,2*writers);assert!(after.1<budget.1&&after.2<budget.2&&after.3<budget.3);
            let (serving,next)=native.test_fifo_tickets_i0008();assert_eq!(serving,next);
            assert_eq!(before.physical_direct_root().relation(relation).unwrap().ordered().unwrap().len(),4);
            println!("CONT1237_GROUP_WRITERS mode={mode} staged={staged} writers={writers} stale={stale} elapsed_ms={:.3} credit={:?} PASS",start.elapsed().as_secs_f64()*1000.,after);
            checked=true;
        }).unwrap();assert!(checked);
        let head=native.snapshot().unwrap();assert_eq!(head.source_semantic_context460(),&target);
        let expected=head.physical_direct_root().relation(relation).unwrap().ordered().unwrap();assert_eq!(expected.len(),4+writers*2);
        for i in 0..writers{for n in 0..2{assert!(expected.iter().any(|(_,r)|r==&vec![Value::I64(990+i as i64),Value::I64(n)]));}}
        assert_eq!(native.test_durable_queue_depth1091(),0);assert!(native.test_lease_remaining1098().is_none());
        native.checkpoint_rowless458().unwrap();native.compact_obsolete_generations_rowless456().unwrap();
        drop(head);drop(before);drop(native);
        let cold=cont1115_bootstrap_open(&path,mode);assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(relation).unwrap().ordered().unwrap(),expected);
        drop(cold);cont1168_group_cleanup(&path,mode);
    }}}
}

#[test]
fn cont1239_watch_cut_append_retire_matrix() {
    use crate::{RevisionGroupAdmission1215, RevisionGroupMember1214};
    for mode in 0..3u64 {
        let base=2_239_000+mode*100;
        let (context,registry,relations,path,native)=cont1168_group_new_fixture(mode,base,4,"watch-cut");
        let source=RevisionId::new(base);
        let relation=relations[2];
        cont1168_group_submit(&native,base,&context,&registry,relation,source,false,10).unwrap();
        let head=native.snapshot().unwrap();
        let mut cursor=native.begin_source_watch_cursor934(&head,source).unwrap();
        let mut retired_cursor=cursor.clone();
        let first=native.source_watch_page934(&head,&mut cursor,1).unwrap();
        assert_eq!(first.len(),1);
        assert_eq!(first[0].target_revision,RevisionId::new(base+1));
        let old_history=native.source_causal_history639(&head).unwrap();
        assert_eq!(old_history.len(),3);
        let ty=RelExpr::Scan(relation).typecheck(&context,&registry).unwrap();
        let delta=RelationDelta{inserted:vec![vec![Value::I64(987),Value::I64(654)]],removed:vec![],result_type:ty};
        let edits=[cont1154_edit(relation,&delta)];
        let members=[RevisionGroupMember1214{transaction_id:ClientTransactionId::new(u128::from(base+20)),target_revision:RevisionId::new(base+4),mutations:&edits,model_delta:None,cascade:false,historical_inverse1217:None,guard1219:None,relational1219:&[],observation_formation1227:None}];
        native.commit_revision_group1214(head.revision_id(),context.revision(),&members,RevisionGroupAdmission1215::Reject).unwrap();
        let remaining=cursor.remaining();
        assert!(native.source_watch_page934(&head,&mut cursor,64).is_err());
        assert_eq!(cursor.remaining(),remaining);
        assert!(native.source_causal_history639(&head).is_err());
        let live=native.snapshot().unwrap();
        let rest=native.source_watch_page934(&live,&mut cursor,64).unwrap();
        assert_eq!(rest.len(),2);
        assert!(cursor.complete());
        assert_eq!(rest[0].source_revision,first[0].target_revision);
        assert_eq!(rest[1].target_revision,head.revision_id());
        let history=native.source_causal_history639(&live).unwrap();
        assert_eq!(history.len(),4);
        assert_eq!(&history[..3],old_history.as_slice());
        assert_eq!(native.revision_history(head.revision_id()).unwrap().unwrap().len(),3);
        drop(head);drop(live);
        native.checkpoint_rowless458().unwrap();
        native.release_causal_history_rowless938().unwrap().unwrap();
        let live=native.snapshot().unwrap();
        assert_eq!(native.source_watch_causal_floor935(&live).unwrap(),live.revision_id());
        let count=retired_cursor.remaining();
        assert!(native.source_watch_page934(&live,&mut retired_cursor,64).is_err());
        assert_eq!(retired_cursor.remaining(),count);
        assert!(native.begin_source_watch_cursor934(&live,source).is_err());
        assert!(native.source_causal_history639(&live).unwrap().is_empty());
        drop(live);drop(native);
        let cold=cont1115_bootstrap_open(&path,mode);
        let live=cold.snapshot().unwrap();
        assert_eq!(cold.source_watch_causal_floor935(&live).unwrap(),RevisionId::new(base+4));
        assert!(cold.source_watch_page934(&live,&mut retired_cursor,64).is_err());
        assert!(cold.source_causal_history639(&live).unwrap().is_empty());
        drop(live);drop(cold);cont1168_group_cleanup(&path,mode);
        println!("CONT1239_WATCH_CUT mode={mode} append stale_pin cursor_floor cold PASS");
    }
}

/// Hostile synchronized writers use the same mixed/guarded Q/I/H fixture as
/// the integrated crash matrix, not a pure identity Scan rewrite. This is a
/// measurement of service and conservation on selected workflows, not an SLA.
#[test]
fn cont1273_mixed_query_history_rolling_writers_matrix() {
    cont1273_mixed_history_case1645(false,false,false,0);
}
#[test]
fn cont1645_factorized_query_history_rolling_writers_matrix() {
    cont1273_mixed_history_case1645(true,false,false,0);
}
#[test]
fn cont1668_factorized_query_history_closed_fence_matrix() {
    cont1273_mixed_history_case1645(true,true,false,0);
}
#[test]
fn cont1685_real_writers_queue_during_closed_fence_and_reform(){
    cont1273_mixed_history_case1645(true,true,true,0);
}
#[test]
fn cont1697_nonrelation_proof_with_large_unaffected_state_and_real_fence() {
    // Same native guarded transition and queue, with independently known
    // small and large untouched model state. This is not a timing assertion.
    for untouched in [1,4096] {
        cont1273_mixed_history_case1645(true,true,true,untouched);
    }
}
fn cont1273_mixed_history_case1645(factorized:bool,force_last_fence:bool,queue_closed:bool,untouched:usize) {
    use crate::{RevisionGroupAdmission1215,RevisionGroupMember1214};
    use std::{sync::{Condvar,Mutex},time::{Duration,Instant}};
    for mode in 0..3u64 { for staged in [false,true] { for writers in [1usize,4,16] {
        if untouched!=0 && (staged || writers!=1) { continue; }
        let base=2_273_000+mode*1_000+300*u64::from(staged)+writers as u64;
        let (context,registry,rels,field,entity,mut target,mut program,complement,bundle)=cont1214_mixed_group_context1697(base,untouched);
        let extra=sid(base+20);
        if factorized{
            use kernel_transport::{SchemaMigrationProgram,MigrationRelationRewrite,RelationRewrite};
            let kernel_schema::RelationSemantics::Bag{column_equivalences}=
                &context.schema.relation(rels[0]).unwrap().semantics else{panic!("bag source fixture")};
            let eq=column_equivalences[0];
            // Six occurrences of the same original relation, but never six
            // rehearsed output streams: exact Count contracts each key.
            let mut input=RelExpr::Scan(rels[0]);
            for _ in 1..6{
                input=RelExpr::JoinEq{left:Box::new(input),right:Box::new(RelExpr::Scan(rels[0])),
                    left_column:0,right_column:0,equivalence:eq};
            }
            let transform=RelExpr::Group{input:Box::new(input),group_columns:vec![],group_equivalences:vec![],
                aggregate:AggregateSpec::Count{result_equivalence:eq}};
            let ty=transform.typecheck(&context,&registry).unwrap();
            target.schema.define_relation(RelationDef{id:extra,columns:ty.columns,semantics:ty.semantics}).unwrap();
            let mut rewrites=program.relation_rewrites().to_vec();
            rewrites.push(MigrationRelationRewrite::Query(RelationRewrite{target_relation:extra,transform}));
            program=SchemaMigrationProgram::new(target.clone(),program.field_rewrites().to_vec(),rewrites);
        }
        let dir=durable_test_dir(&format!("cont1273-qih-{factorized}-{mode}-{staged}-{writers}-{untouched}"));
        let path=if mode==0{dir}else{dir.with_extension("cfmd")};
        let native=Arc::new(cont1214_group_create(base,mode,&path,bundle,&registry));
        let pin=native.snapshot().unwrap();
        let check_untouched=|view:kernel_model::ModelNonRelationView<'_>|{
            assert_eq!(view.fields.len(),untouched+1);
            for i in 0..untouched {
                let owner=EntityId::new(0x1697_0000_0000 + i as u128);
                assert!(view.lifecycle.entities.contains(&owner));
                assert_eq!(view.fields.get(&(field,owner)),Some(&Value::I64((i%100) as i64)));
            }
        };
        check_untouched(pin.rowless_revision().non_relation_view());
        let types=rels.map(|r|RelExpr::Scan(r).typecheck(&context,&registry).unwrap());
        let semantic=context.revision();
        let mut order=Vec::new();
        let mut elapsed=0f64;
        let mut collisions=0;
        let mut completed=0;
        let mut check_round=|round:usize|{
            let formation=native.snapshot().unwrap();
            let start=Instant::now();
            let rendezvous=Arc::new((Mutex::new(0),Condvar::new()));
            let credit=native.test_lease_remaining1098().unwrap();
            let mut tasks=Vec::new();
            for index in 0..writers {
                let rt=Arc::clone(&native);
                let rendezvous=Arc::clone(&rendezvous);
                let formation=formation.clone();
                let types=types.clone();
                tasks.push(std::thread::spawn(move||{
                    let ordinal=round*16+index;
                    let stamp=i64::try_from(ordinal).unwrap();
                    let patch=DurableModelDelta::from_parts(kernel_durability::DurableModelDeltaFields {fields:vec![kernel_durability::DurableFieldPatch{
                        field,owner:entity,value:Some(Value::I64(2+stamp))}],..Default::default()});
                    let delta=[RelationDelta{inserted:vec![vec![Value::I64(7)]],removed:vec![],result_type:types[0].clone()},
                        RelationDelta{inserted:vec![vec![Value::I64(1000+stamp)]],removed:vec![],result_type:types[1].clone()}];
                    let edits=[ [cont1154_edit(rels[0],&delta[0])], [cont1154_edit(rels[1],&delta[1])] ];
                    for attempt in 0..256 {
                        let head=if attempt==0{formation.clone()}else{rt.snapshot().unwrap()};
                        let source=head.revision_id();
                        let previous=head.rowless_revision().non_relation_view().fields.get(&(field,entity)).cloned().unwrap();
                        let guard=RuntimeGuardObservationFootprint::with_exact_values(RevisionId::new(source.raw()+1),
                            [(RuntimeHistoryCoordinate::Field{field,owner:entity},Some(previous.clone()))]).unwrap();
                        let members=[0usize,1].map(|n|RevisionGroupMember1214{
                            transaction_id:ClientTransactionId::new(u128::from(base+100+(2*ordinal+n) as u64)),
                            target_revision:RevisionId::new(source.raw()+1+n as u64),mutations:&edits[n],
                            model_delta:(n==1).then_some(&patch),cascade:false,historical_inverse1217:None,
                            guard1219:(n==1).then_some(&guard),relational1219:&[],observation_formation1227:None});
                        let run=rt.commit_revision_group_with_hook1237(source,semantic,&members,RevisionGroupAdmission1215::Reject,||{
                            if attempt!=0{return;}
                            let (ready,cv)=&*rendezvous;
                            let mut count=ready.lock().unwrap();
                            *count+=1;cv.notify_all();
                            let (_held,timeout)=cv.wait_timeout_while(count,Duration::from_secs(30),|count|*count<writers).unwrap();
                            assert!(!timeout.timed_out(),"mixed candidates did not all reach detached publication");
                        });
                        match run{
                            Ok(receipts)=>{
                                assert!(receipts.iter().all(|r|matches!(r,DurableRuntimeCommitOutcome::Committed(_))));
                                assert_eq!(receipts.len(),2);
                                assert!(rt.commit_revision_group1214(source,semantic,&members,RevisionGroupAdmission1215::Reject).unwrap().iter().all(|r|matches!(r,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));
                                return (source,stamp,previous,attempt)
                            }
                            Err(DurableRuntimeCommitError::Runtime(PhysicalExecutionError::StalePreparedTransition))=>{}
                            Err(error)=>panic!("mixed cohort rejected {mode}/{staged}/{writers} {round}/{index}/{attempt}: {error:?}"),
                        }
                    }
                    panic!("mixed writer did not make progress")
                }));
            }
            let mut wave=tasks.into_iter().map(|task|task.join().unwrap()).collect::<Vec<_>>();
            wave.sort_unstable_by_key(|r|r.0);
            elapsed+=start.elapsed().as_secs_f64()*1000.;
            for (position,(revision,stamp,old,attempt)) in wave.into_iter().enumerate(){
                assert_eq!(revision,RevisionId::new(formation.revision_id().raw()+2*position as u64));
                assert_eq!(old,Value::I64(order.last().map_or(1,|(_,n):&(RevisionId,i64)|2+*n)));
                collisions+=attempt;
                order.push((revision,stamp));
            }
            completed+=1;
            let head=native.snapshot().unwrap();
            let remaining=native.test_lease_remaining1098().unwrap();
            assert_eq!(credit.0-remaining.0,2*writers);
            assert!(remaining.1<credit.1&&remaining.2<credit.2&&remaining.3<credit.3);
            let records=native.revision_history(head.revision_id()).unwrap().unwrap();
            let causal=native.source_causal_history639(&head).unwrap();
            assert_eq!(records.len(),2*order.len());
            assert_eq!(records.len(),causal.len());
            assert_eq!(native.test_lease_remaining1098(),Some(remaining));
            assert_eq!(native.test_fifo_tickets_i0008().0,native.test_fifo_tickets_i0008().1);
        };
        let mut final_fenced=false;
        let mut queued_tasks=Vec::new();
        let mut issued_before_fence=None;
        // Two independently forced same-source races, then the legal
        // third/final retry where the unchanged runtime closes the fence.
        let max_attempts=if force_last_fence{3}else{5};
        native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+90)),&context,&program,&complement,max_attempts,staged,|attempt,_|{
            if attempt==0 {assert_eq!(native.test_lease_building_i0005(),Some(!staged));}
            if attempt<2{
                check_round(attempt);
                if attempt==1&&queue_closed{
                    let pre=native.snapshot().unwrap();
                    issued_before_fence=Some(native.issue_source_issued_finite_effect657(pre.revision_id(),
                        RevisionId::new(pre.revision_id().raw()+1),&[crate::SourceIssuedFiniteRelationEdit657{
                            relation:rels[0],removed:vec![],updated:vec![],created:vec![vec![Value::I64(7)]],
                        }]).unwrap());
                }
            }else{
                final_fenced=native.test_lease_closed1668();
                if queue_closed{
                    assert!(final_fenced);
                    let before=native.test_fifo_tickets_i0008();
                    assert_eq!(before.0,before.1);
                    for i in 0..writers{
                        let db=Arc::clone(&native);
                        let effect=issued_before_fence.as_ref().unwrap().clone();
                        queued_tasks.push(std::thread::spawn(move||db.commit_source_issued_finite655(
                            ClientTransactionId::new(u128::from(base+50_000+i as u64)),&effect)));
                    }
                    // Synchronize solely on the real FIFO ordinals. Never
                    // join a writer while the migration holds its fence.
                    let deadline=Instant::now()+Duration::from_secs(10);
                    loop{
                        let now=native.test_fifo_tickets_i0008();
                        assert_eq!(now.0,before.0,"no next writer may enter while closed");
                        if now.1.wrapping_sub(before.1)==writers as u64{break;}
                        assert!(Instant::now()<deadline,"real writer tickets never reached the closed fence");
                        std::thread::sleep(Duration::from_millis(1));
                    }
                }
            }
        }).unwrap();
        assert_eq!(completed,2);
        if queue_closed{
            assert_eq!(queued_tasks.len(),writers);
            for task in queued_tasks{
                let result=task.join().unwrap();
                assert!(matches!(result,Err(DurableRuntimeCommitError::Runtime(PhysicalExecutionError::StalePreparedTransition))),"{result:?}");
            }
            let t=native.test_fifo_tickets_i0008();
            assert_eq!(t.0,t.1);
        }
        if force_last_fence{
            assert!(final_fenced,"production close is mandatory on the third/final attempt");
            let head=native.snapshot().unwrap();
            assert!(head.root().test_epoch_reuses_exact_source_context1668(RevisionId::new(base+4*writers as u64),
                pin.source_semantic_context460()),"epoch must pin the original verified source context");
        }
        assert!(collisions>=2*(writers-1));
        assert_eq!(pin.revision_id(),RevisionId::new(base));
        assert_eq!(pin.rowless_revision().non_relation_view().fields.get(&(field,entity)),Some(&Value::I64(1)));
        assert!(native.test_lease_remaining1098().is_none());
        assert_eq!(native.test_durable_queue_depth1091(),0);
        let verify=|db:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{
            let head=db.snapshot().unwrap();
            check_untouched(head.rowless_revision().non_relation_view());
            assert_eq!(head.source_semantic_context460(),&target);
            assert_eq!(head.revision_id(),RevisionId::new(base+4*writers as u64+1));
            let exact_rows=|relation|head.physical_direct_root().relation(relation).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>();
            assert_eq!(exact_rows(rels[0]),vec![vec![Value::I64(7)];1+order.len()]);
            let right=[7,8].into_iter().chain(order.iter().map(|(_,stamp)|1000+stamp)).map(|n|vec![Value::I64(n)]).collect::<Vec<_>>();
            assert_eq!(exact_rows(rels[1]),right.iter().chain(right.iter()).cloned().collect::<Vec<_>>());
            let expected_field=Value::I64(2+order.last().unwrap().1);
            assert_eq!(head.rowless_revision().non_relation_view().fields.get(&(field,entity)),Some(&expected_field));
            assert_eq!(head.materialization(kernel_types::MaterializationId::new(u128::from(base+6))).unwrap().output_value(&target,&registry).unwrap().rows(),&[vec![Value::I64(2*(1+order.len() as i64))]]);
            if factorized{
                let mass=(1+order.len() as i64).pow(6)+1;
                assert_eq!(exact_rows(extra),[vec![Value::I64(mass)]]);
            }
            cont1089_verify_semantic_oracle(head.root(),&registry);
            db.revision_history(head.revision_id()).unwrap().unwrap()
        };
        let history=verify(&native);
        assert_eq!(history.len(),4*writers+1);
        for (i,(_,stamp)) in order.iter().enumerate(){
            let row=&history[2*i+1];
            let old=Value::I64(if i==0{1}else{2+order[i-1].1});
            assert_eq!(row.transaction_id,ClientTransactionId::new(u128::from(base+101+2*(*stamp as u64))));
            assert_eq!(row.causal_observation_values.get(&RuntimeHistoryCoordinate::Field{field,owner:entity}),Some(&old));
            assert!(row.model_complement.as_ref().unwrap().fields.iter().any(|p|p.field==field&&p.owner==entity&&p.value==Some(old.clone())));
        }
        if queue_closed{
            for i in 0..writers{
                let current=native.snapshot().unwrap();
                let next=RevisionId::new(current.revision_id().raw()+1);
                let effect=native.issue_source_issued_finite_effect657(current.revision_id(),next,&[
                    crate::SourceIssuedFiniteRelationEdit657{relation:rels[0],removed:vec![],updated:vec![],
                        created:vec![vec![Value::I64(-1000-i as i64)]]}
                ]).unwrap();
                let id=ClientTransactionId::new(u128::from(base+51_000+i as u64));
                assert!(matches!(native.commit_source_issued_finite655(id,&effect).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
                assert_eq!(native.snapshot().unwrap().revision_id(),next);
            }
        }
        native.checkpoint_rowless458().unwrap();native.compact_obsolete_generations_rowless456().unwrap();drop(pin);drop(native);
        let cold=cont1115_bootstrap_open(&path,mode);
        if queue_closed{
            let head=cold.snapshot().unwrap();
            check_untouched(head.rowless_revision().non_relation_view());
            let recovered=cold.revision_history(head.revision_id()).unwrap().unwrap();
            assert_eq!(&recovered[..history.len()],history.as_slice());
            assert_eq!(recovered.len(),history.len()+writers);
            let final_rows=head.physical_direct_root().relation(rels[0]).unwrap().ordered().unwrap();
            assert_eq!(final_rows.len(),1+order.len()+writers);
            for (i,(_,row)) in final_rows.iter().rev().take(writers).enumerate(){
                assert_eq!(row,&vec![Value::I64(-1000-(writers-1-i) as i64)]);
            }
        }else{assert_eq!(verify(&cold),history);}
        drop(cold);cont1168_group_cleanup(&path,mode);
        if untouched!=0 {
            println!("CONT1697_UNTOUCHED_FENCE mode={mode} untouched={untouched} guarded_mixed=true queued_then_reformed=true exact_cold=true PASS");
        }
        if queue_closed{
            println!("CONT1685_QUEUED_FENCE mode={mode} staged={staged} writers={writers} stale_drained={writers} reformed_commits={writers} durable_prefix_exact=true PASS");
        }else if force_last_fence{
            println!("CONT1668_FENCED_QIH mode={mode} staged={staged} writers={writers} groups={} mass={} stale={collisions} prior_cohort_ms={elapsed:.3} closed=true pinned_context=true no_ticket_loss=true cold_history=true PASS",
                order.len(),(1+order.len() as i64).pow(6)+1);
        }else if factorized{
            println!("CONT1645_FACTOR_QIH mode={mode} staged={staged} writers={writers} groups={} mass={} stale={collisions} cohort_ms={elapsed:.3} same_credit=true no_ticket_loss=true cold_history=true PASS",
                order.len(),(1+order.len() as i64).pow(6)+1);
        }else{
            println!("CONT1273_QIH_COHORT mode={mode} staged={staged} writers={writers} groups={} stale={collisions} cohort_ms={elapsed:.3} exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS",order.len());
        }
    }}}
}
