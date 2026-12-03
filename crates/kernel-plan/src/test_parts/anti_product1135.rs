fn cont1135_anti_queries(left:SemanticId,right:SemanticId,eq:SemanticId)->[RelExpr;2]{
    let union=|l,r|RelExpr::Union{left:Box::new(l),right:Box::new(r)};
    let join=|l,r,lc,rc|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:eq};
    let anti=|l,r,lc,rc|RelExpr::AntiJoin{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:eq};
    let scan=RelExpr::Scan;
    let project=|input,columns|RelExpr::Project{input:Box::new(input),columns};
    let filter=|input,column,value|RelExpr::FilterEqConst{input:Box::new(input),column,value:Value::I64(value),equivalence:eq};
    let product=||project(join(scan(left),scan(right),1,1),vec![0,2]);
    let probe=project(filter(join(scan(right),scan(left),1,1),2,2),vec![0]);
    let nested=anti(scan(left),filter(scan(right),0,2),0,0);
    [union(anti(product(),probe,1,0),scan(left)),project(join(scan(right),anti(union(product(),project(scan(left),vec![1,0])),nested,1,0),1,1),vec![0,2,3])]
}
fn cont1135_difference_queries(left:SemanticId,right:SemanticId,eq:SemanticId)->[RelExpr;2]{
    let union=|l,r|RelExpr::Union{left:Box::new(l),right:Box::new(r)};
    let join=|l,r,lc,rc|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:eq};
    let diff=|l,r|RelExpr::Difference{left:Box::new(l),right:Box::new(r)};
    let anti=|l,r,lc,rc|RelExpr::AntiJoin{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:eq};
    let scan=RelExpr::Scan;
    let project=|input,columns|RelExpr::Project{input:Box::new(input),columns};
    let filter=|input,column,value|RelExpr::FilterEqConst{input:Box::new(input),column,value:Value::I64(value),equivalence:eq};
    let rhs=project(join(scan(right),filter(scan(left),0,2),1,1),vec![0,1]);
    let nested=project(anti(join(scan(right),scan(left),1,1),filter(scan(right),0,3),0,0),vec![1,0]);
    [union(diff(scan(left),rhs),scan(right)),project(join(scan(right),diff(project(scan(left),vec![1,0]),nested),1,0),vec![0,2,3])]
}
fn cont1135_anti_case(mode:u64,staged:bool,passthrough:bool,forced:Option<&std::path::Path>){cont1135_negative_case(mode,staged,passthrough,forced,false);}
fn cont1135_negative_case(mode:u64,staged:bool,passthrough:bool,forced:Option<&std::path::Path>,difference:bool){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=(if difference{1_693_000u64}else{1_689_000u64})+mode*1000+u64::from(staged)*100+u64::from(passthrough)*10;
    let (mut context,registry,left,right,eq)=two_relation_context();
    let def=|id|RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::I64);2],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;2]}};
    context.schema=Schema::new(context.schema.revision);for relation in [left,right]{context.schema.define_relation(def(relation)).unwrap();}
    let queries=if difference{cont1135_difference_queries(left,right,eq)}else{cont1135_anti_queries(left,right,eq)};
    let ids=[MaterializationId::new(u128::from(base+1)),MaterializationId::new(u128::from(base+2))];
    let specs=ids.iter().zip(&queries).map(|(&id,q)|RuntimeMaterializationSpec{id,query:q.clone()}).collect::<Vec<_>>();
    for (i,q) in queries.iter().enumerate(){q.typecheck(&context,&registry).unwrap();let p=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(q,&context).unwrap();assert!(p.payload_projection.unwrap().structural.is_some());assert_eq!(p.aliases.len(),if difference{if i==0{4}else{5}}else{if i==0{5}else{6}});}
    let row=|a,b|vec![Value::I64(a),Value::I64(b)];
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (relation,rows) in [(left,vec![row(1,1),row(2,1),row(1,2),row(2,1)]),(right,vec![row(2,1),row(1,2),row(3,2),row(1,1)])]{model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let initial=queries.each_ref().map(|q|q.evaluate(&model,&context,&registry).unwrap().into_rows());
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let mut bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let mut history=queries.each_ref().map(|q|cont1134_explicit_structural(q,bundle.physical_direct_root()).1);
    for i in 0..2{assert_eq!(history[i].iter().map(|v|v.1.clone()).collect::<Vec<_>>(),initial[i]);cont1133_assert_view(bundle.materialization(ids[i]).unwrap(),&history[i],&context,&registry);}
    let image=bundle.durable_physical_checkpoint188().unwrap();let issued=bundle.durable_causal_checkpoint416(&image,&registry).unwrap().unwrap();
    let typed=issued.images.iter().find(|v|v.materialization==ids[0]).unwrap();assert!(typed.bytes.starts_with(b"CFJP1136"));
    let frontier=u64::from_le_bytes(typed.bytes[32..40].try_into().unwrap());let payload=&typed.bytes[72..typed.bytes.len()-32];
    for forged_branch in [3u64,u64::MAX,1]{let mut invalid=payload.to_vec();invalid[40..48].copy_from_slice(&forged_branch.to_le_bytes());let mut forged=issued.clone();*forged.images.iter_mut().find(|v|v.materialization==ids[0]).unwrap()=kernel_durability::DurableCausalCheckpoint416::encode_key_product1187(&image,ids[0],&queries[0],frontier,&invalid).unwrap();assert!(forged.validate416(&image,&bundle.durable_materialization_specs()).is_ok());assert!(bundle.import_causal_checkpoint416(&forged,&image,&registry).is_err());}
    bundle.import_causal_checkpoint416(&issued,&image,&registry).unwrap();
    let dir=durable_test_dir(&format!("cont1134-structural-{mode}-{staged}-{passthrough}"));let file=forced.map(std::path::Path::to_path_buf).unwrap_or_else(||if mode==0{dir}else{dir.with_extension("cfmd")});
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let commit=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,ctx:&SemanticContext,tx:u64,remove:Option<(SemanticId,kernel_query::Row)>,insert:Option<(SemanticId,kernel_query::Row)>,history:&mut [Vec<QualifiedProductCoordinate1133>;2]|{
        let head=runtime.snapshot().unwrap();let rev=head.revision_id();let old=queries.each_ref().map(|q|cont1134_explicit_structural(q,head.physical_direct_root()).1);
        let mut edits=Vec::new();for relation in [left,right]{let removed=if let Some((id,r))=&remove{if *id==relation{let root=head.physical_direct_root().relation(relation).unwrap();let h=root.occurrence().iter_occurrence_handles_in_logical_order().find(|h|root.row(*h)==Some(r.clone())).unwrap();vec![(h,r.clone())]}else{vec![]}}else{vec![]};let created=if let Some((id,r))=&insert{if *id==relation{vec![r.clone()]}else{vec![]}}else{vec![]};if !removed.is_empty()||!created.is_empty(){edits.push(SourceIssuedFiniteRelationEdit657{relation,removed,updated:vec![],created});}}
        let effect=runtime.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&edits).unwrap();drop(head);
        let DurableRuntimeCommitOutcome::Committed(receipt)=runtime.commit_source_issued_finite655(ClientTransactionId::new(u128::from(tx)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};let head=runtime.snapshot().unwrap();
        let read=PinnedDirectRelationRead::bind(head.physical_direct_root(),head.revision_id()).unwrap();
        for i in 0..2{let new=cont1134_explicit_structural(&queries[i],head.physical_direct_root()).1;assert_eq!(queries[i].evaluate(&read,ctx,&registry).unwrap().into_rows(),new.iter().map(|v|v.1.clone()).collect::<Vec<_>>());
            let removed=cont1133_surplus(&old[i],&new);let inserted=cont1133_surplus(&new,&old[i]);
            for (negative,expected) in [(false,&inserted),(true,&removed)]{let mut seen=Vec::new();let present=delta.visit_product_ranges1128(ids[i],negative,|range|{assert!(range.is_structural1134());assert!(range.qualified_coordinate_at1133(range.mass()).is_none());for rank in 0..range.mass(){seen.push((range.qualified_coordinate_at1133(rank).unwrap(),range.row_at(rank).unwrap()));}});if present{assert!(delta.is_factorized(ids[i]));assert_eq!(delta.product_mass1128(ids[i],negative),Some(expected.len() as u64));}else{assert!(expected.is_empty());}assert_eq!(&seen,expected);
                let mut weighted=Vec::new();delta.visit_weighted_rows(ids[i],negative,|mass,row|weighted.extend(std::iter::repeat_n(row.clone(),mass as usize)));assert_eq!(weighted,expected.iter().map(|v|v.1.clone()).collect::<Vec<_>>());}
            for v in removed{let at=history[i].iter().position(|w|w.1==v.1).unwrap();history[i].remove(at);}history[i].extend(inserted);cont1133_assert_view(head.materialization(ids[i]).unwrap(),&history[i],ctx,&registry);
        }
    };
    commit(&native,&context,base+11,Some((left,row(2,1))),Some((right,row(2,1))),&mut history);
    let mut target=context.clone();target.schema.revision=SchemaRevisionId::new(base+5);
    let union=|id|RelExpr::Union{left:Box::new(RelExpr::Scan(id)),right:Box::new(RelExpr::Scan(id))};
    let program=if passthrough{let extra=sid(base+80);target.schema.define_relation(def(extra)).unwrap();kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],vec![kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:extra,transform:union(right)})])}else{target.schema=Schema::new(SchemaRevisionId::new(base+5));for relation in [left,right]{target.schema.define_relation_with_column_ids(def(relation),vec![sid(base+6),sid(base+7)]).unwrap();}kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],vec![kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:left,transform:union(left)}),kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:right,transform:RelExpr::Scan(right)})])};
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+8)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+9)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let mut final_history=None;let mut attempts=0;
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+20)),&context,&program,&complement,4,staged,|attempt,candidate|{
        attempts+=1;let mut expected=history.clone();if !passthrough{expected=queries.each_ref().map(|q|cont1134_explicit_structural(q,candidate.target.physical_direct_root()).1);}for i in 0..2{cont1133_assert_view(candidate.target.materialization(ids[i]).unwrap(),&expected[i],&target,&registry);}final_history=Some(expected);
        if attempt<2{commit(&native,&context,base+21+attempt as u64,if attempt==0{Some((right,row(1,2)))}else{Some((left,row(1,1)))},if attempt==0{Some((left,row(1,2)))}else{Some((right,row(1,1)))},&mut history);}
    }).unwrap();assert_eq!(attempts,3);let mut history=final_history.unwrap();
    commit(&native,&target,base+30,Some((left,row(1,2))),Some((right,row(1,2))),&mut history);drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,history:&[Vec<QualifiedProductCoordinate1133>;2]|{let head=rt.snapshot().unwrap();for i in 0..2{cont1133_assert_view(head.materialization(ids[i]).unwrap(),&history[i],&target,&registry);}};
    verify(&cold,&history);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold,&history);
    commit(&cold,&target,base+31,None,Some((left,row(1,1))),&mut history);verify(&cold,&history);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap()}else{std::fs::remove_file(&file).unwrap()};
    println!("CONT1135_NEGATIVE_RUNTIME difference={difference} mode={mode} staged={staged} passthrough={passthrough} PASS");
}
#[test]
fn cont1135_anti_passthrough(){for mode in 0..3{for staged in [false,true]{cont1135_anti_case(mode,staged,true,None);}}}
#[test]
fn cont1135_anti_transformed(){for mode in 0..3{for staged in [false,true]{cont1135_anti_case(mode,staged,false,None);}}}
#[test]
fn cont1135_difference_passthrough(){for mode in 0..3{for staged in [false,true]{cont1135_negative_case(mode,staged,true,None,true);}}}
#[test]
fn cont1135_difference_transformed(){for mode in 0..3{for staged in [false,true]{cont1135_negative_case(mode,staged,false,None,true);}}}
#[test]
fn cont1135_anti_large_runtime(){cont1135_negative_large(false);}
#[test]
fn cont1135_difference_large_runtime(){cont1135_negative_large(true);}
fn cont1135_negative_large(difference:bool){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=if difference{1_697_900u64}else{1_690_900u64};let (mut context,registry,left,right,eq)=two_relation_context();
    context.schema=Schema::new(context.schema.revision);for relation in [left,right]{context.schema.define_relation(RelationDef{id:relation,columns:vec![TypeExpr::Scalar(ScalarType::I64);2],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;2]}}).unwrap();}
    let scan=RelExpr::Scan;let join=|l,r|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:1,right_column:1,equivalence:eq};
    let query=if difference{join(RelExpr::Difference{left:Box::new(scan(left)),right:Box::new(RelExpr::Project{input:Box::new(join(scan(right),scan(right))),columns:vec![0,1]})},scan(left))}else{RelExpr::AntiJoin{left:Box::new(join(scan(left),scan(left))),right:Box::new(join(scan(right),scan(right))),left_column:0,right_column:0,equivalence:eq}};
    let id=MaterializationId::new(u128::from(base+1));let row=|a|vec![Value::I64(a),Value::I64(0)];
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    let mut probe=vec![row(8);4095];probe.push(row(7));
    for (relation,rows) in [(left,vec![row(7);4096]),(right,probe)]{model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec{id,query}],&registry).unwrap();
    let file=durable_test_dir("cont1135-large-anti-product");let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let stats=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let snap=runtime.snapshot().unwrap();let RuntimeMaterializationState::DeferredPhysicalObservation(v)=snap.materialization(id).unwrap()else{panic!("eager owner")};v.test_join_runs1126().unwrap()};
    let before=stats(&native);assert_eq!(before.1,0);
    let snap=native.snapshot().unwrap();let rev=snap.revision_id();let root=snap.physical_direct_root().relation(right).unwrap();let h=root.occurrence().iter_occurrence_handles_in_logical_order().find(|h|root.row(*h)==Some(row(7))).unwrap();
    let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:right,removed:vec![(h,row(7))],updated:vec![],created:vec![]}]).unwrap();drop(snap);
    let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+10)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};
    let births=4096u64*4096;assert_eq!(delta.product_mass1128(id,false),Some(births));assert_eq!(delta.product_mass1128(id,true),Some(0));let mut ranges=0;let mut total=0;
    assert!(delta.visit_product_ranges1128(id,false,|range|{assert!(range.is_structural1134());if ranges==0||ranges==4095{for rank in [0,range.mass()-1]{let coords=range.qualified_coordinate_at1133(rank).unwrap();assert_eq!(coords.iter().map(|v|v.0).collect::<Vec<_>>(),if difference{vec![0,3]}else{vec![0,1]});assert_eq!(range.row_at(rank).unwrap(),vec![Value::I64(7),Value::I64(0),Value::I64(7),Value::I64(0)]);}}total+=range.mass();ranges+=1;}));assert_eq!(total,births);assert_eq!(ranges,if difference{1}else{4096});
    let mut weighted=Vec::new();delta.visit_weighted_rows(id,false,|m,r|weighted.push((m,r.clone())));assert_eq!(weighted,vec![(births,vec![Value::I64(7),Value::I64(0),Value::I64(7),Value::I64(0)])]);drop(delta);
    let after=stats(&native);assert_eq!(after.1,births);assert!(after.2<2_000_000);drop(native);
    let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);
    let snap=cold.snapshot().unwrap();let rev=snap.revision_id();let effect=cold.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:right,removed:vec![],updated:vec![],created:vec![row(7)]}]).unwrap();drop(snap);
    let DurableRuntimeCommitOutcome::Committed(receipt)=cold.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+11)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};assert_eq!(delta.product_mass1128(id,true),Some(births));assert_eq!(stats(&cold).1,0);drop(cold);std::fs::remove_dir_all(&file).unwrap();
    println!("CONT1135_NEGATIVE_LARGE difference={difference} before={before:?} after={after:?} births={births} ranges={ranges}");
}
#[test]
#[cfg(target_os="linux")]
fn cont1135_anti_crash_worker(){
    let Some(file)=std::env::var_os("CFMD_ANTI_WORKER1135")else{return;};let mode=std::env::var("CFMD_PRODUCT_MODE1127").unwrap().parse().unwrap();cont1135_negative_case(mode,true,false,Some(std::path::Path::new(&file)),std::env::var_os("CFMD_NEGATIVE_DIFFERENCE1135").is_some());panic!("negative crash worker missed boundary");
}
#[test]
#[cfg(target_os="linux")]
fn cont1135_anti_crash_matrix(){cont1135_negative_crash_matrix(false);}
#[test]
#[cfg(target_os="linux")]
fn cont1135_difference_crash_matrix(){cont1135_negative_crash_matrix(true);}
#[cfg(target_os="linux")]
fn cont1135_negative_crash_matrix(difference:bool){
    for mode in 0..3u64{for point in ["extent_reserved","extent_staged","before_prepare","after_prepare","after_commit"]{
        let base=(if difference{1_693_000u64}else{1_689_000u64})+mode*1000+100;let dir=durable_test_dir(&format!("cont1135-negative-crash-{difference}-{mode}-{point}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};let marker=dir.with_extension("union-marker1133");
        let mut command=std::process::Command::new(std::env::current_exe().unwrap());command.arg("--exact").arg("tests::cont1135_anti_crash_worker").arg("--nocapture").env("CFMD_ANTI_WORKER1135",&file).env("CFMD_PRODUCT_MODE1127",mode.to_string()).env("CFMD_NATIVE_MIGRATION_FAULT630",point).env("CFMD_NATIVE_MIGRATION_FAULT_ATTEMPT1107","2").env("CFMD_NATIVE_MIGRATION_MARKER630",&marker);if difference{command.env("CFMD_NEGATIVE_DIFFERENCE1135","1");}else{command.env_remove("CFMD_NEGATIVE_DIFFERENCE1135");}let mut child=command.spawn().unwrap();
        let until=std::time::Instant::now()+std::time::Duration::from_secs(30);while !marker.is_file(){if let Some(status)=child.try_wait().unwrap(){panic!("Union child exited before {mode}/{point}: {status}");}if std::time::Instant::now()>=until{child.kill().unwrap();child.wait().unwrap();panic!("Union killpoint timeout {mode}/{point}");}std::thread::sleep(std::time::Duration::from_millis(5));}
        child.kill().unwrap();child.wait().unwrap();std::fs::remove_file(marker).unwrap();
        let migrated=point=="after_commit";let cold=cont1115_bootstrap_open(&file,mode);let head=cold.snapshot().unwrap();let context=head.source_semantic_context460();assert_eq!(head.revision_id(),RevisionId::new(base+3+u64::from(migrated)));assert_eq!(context.schema.revision,SchemaRevisionId::new(if migrated{base+5}else{200}));
        let (mut source_context,registry,left,right,eq)=two_relation_context();source_context.schema=Schema::new(source_context.schema.revision);for relation in [left,right]{source_context.schema.define_relation(RelationDef{id:relation,columns:vec![TypeExpr::Scalar(ScalarType::I64);2],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;2]}}).unwrap();}
        let row=|a,b|vec![Value::I64(a),Value::I64(b)];let mut l=vec![row(1,1),row(2,1),row(1,2),row(2,1)];let mut r=vec![row(2,1),row(1,2),row(3,2),row(1,1)];let mut states=vec![(l.clone(),r.clone())];l.remove(1);r.push(row(2,1));states.push((l.clone(),r.clone()));r.remove(1);l.push(row(1,2));states.push((l.clone(),r.clone()));l.remove(0);r.push(row(1,1));states.push((l.clone(),r.clone()));
        let queries=if difference{cont1135_difference_queries(left,right,eq)}else{cont1135_anti_queries(left,right,eq)};for (i,q) in queries.iter().enumerate(){let id=MaterializationId::new(u128::from(base+1+i as u64));let mut expected=Vec::new();let mut old=Vec::new();for (l,r) in &states{let mut model=kernel_model::FiniteModel::default();model.relations.insert(left,l.clone());model.relations.insert(right,r.clone());let new=q.evaluate(&model,&source_context,&registry).unwrap().into_rows();let (removed,inserted)=cont1126_net_join_delta(&old,&new);for value in removed{let pos=expected.iter().position(|v|*v==value).unwrap();expected.remove(pos);}expected.extend(inserted);old=new;}
            if migrated{let coords=cont1134_explicit_structural(q,head.physical_direct_root()).1;cont1133_assert_view(head.materialization(id).unwrap(),&coords,context,cold.semantic_registry());let mut model=kernel_model::FiniteModel::default();model.relations.insert(left,l.iter().chain(&l).cloned().collect());model.relations.insert(right,r.clone());expected=q.evaluate(&model,context,cold.semantic_registry()).unwrap().into_rows();}
            assert_eq!(head.materialization(id).unwrap().output_value(context,cold.semantic_registry()).unwrap().rows(),expected,"{mode}/{point}/{i}");
        }
        assert!(head.root().violation_state().is_zero());drop(head);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap()}else{std::fs::remove_file(&file).unwrap()};println!("CONT1135_NEGATIVE_CRASH difference={difference} mode={mode} point={point} PASS");
    }}
}

#[test]
fn cont1205_anti_rolling_n4096_directory(){cont1205_anti_rolling_case(0);}
#[test]
fn cont1205_anti_rolling_n4096_single_file(){cont1205_anti_rolling_case(1);}
#[test]
fn cont1205_anti_rolling_n4096_encrypted(){cont1205_anti_rolling_case(2);}
fn cont1205_anti_rolling_case(mode:u64){
    use crate::{SourceIssuedFiniteRelationEdit657,runtime_impl::{take_anti_work1205,take_reduction_work1194,DeferredPhysicalObservation413}};
    use kernel_query::StructuralRoleKind1134;
    let n=4096usize;let base=2_605_000+mode*1000;let (mut ctx,registry,l,r,eq)=two_relation_context();let s=sid(base+90);
    let relations=[l,r,s];ctx.schema=Schema::new(ctx.schema.revision);
    let def=|id|RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::I64);2],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;2]}};
    for id in relations{ctx.schema.define_relation(def(id)).unwrap();}
    let row=|i:usize|vec![Value::I64(i as i64),Value::I64(i as i64)];
    let query=RelExpr::AntiJoin{left:Box::new(RelExpr::Scan(l)),right:Box::new(RelExpr::JoinEq{left:Box::new(RelExpr::Scan(r)),right:Box::new(RelExpr::Scan(s)),left_column:1,right_column:1,equivalence:eq}),left_column:0,right_column:0,equivalence:eq};
    let plan=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&query,&ctx).unwrap();assert_eq!(plan.payload_projection.unwrap().structural.unwrap().roles.iter().filter(|a|matches!(a.kind,StructuralRoleKind1134::Anti{..})).count(),1);
    let id=MaterializationId::new(u128::from(base+100));let specs=[RuntimeMaterializationSpec{id,query:query.clone()}];
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for relation in relations{let rows=(0..n).filter(|i|relation!=s||i%2==0).map(row).collect::<Vec<_>>();model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();take_anti_work1205();
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();let initial_work=take_anti_work1205();assert!(initial_work.builds>0&&initial_work.full_classes>=2*n,"{initial_work:?}");
    let coordinates=|root:&crate::DirectRelationSetRoot|->Vec<QualifiedProductCoordinate1133>{
        let values=|relation:SemanticId,column:usize|{let leaf=root.relation(relation).unwrap();leaf.occurrence().iter_occurrence_handles_in_logical_order().map(|h|{let row=leaf.row(h).unwrap();let Value::I64(x)=row[column]else{panic!("integer")};x}).collect::<BTreeSet<_>>()};
        let s_keys=values(s,1);let rr=root.relation(r).unwrap();let blocked=rr.occurrence().iter_occurrence_handles_in_logical_order().filter_map(|h|{let row=rr.row(h).unwrap();let [Value::I64(k),Value::I64(j)]=row.as_slice()else{panic!("integer row")};s_keys.contains(j).then_some(*k)}).collect::<BTreeSet<_>>();
        let ll=root.relation(l).unwrap();ll.occurrence().iter_occurrence_handles_in_logical_order().filter_map(|h|{let row=ll.row(h).unwrap();let Value::I64(k)=row[0]else{panic!("integer")};(!blocked.contains(&k)).then_some((vec![(0,h)],row))}).collect()
    };
    let mut history=coordinates(bundle.physical_direct_root());assert_eq!(history.len(),n/2);cont1133_assert_view(bundle.materialization(id).unwrap(),&history,&ctx,&registry);
    let dir=durable_test_dir(&format!("cont1205-anti-rolling-{mode}"));let file=if mode==0{dir}else{dir.with_extension("cfmd")};let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();let pinned=native.snapshot().unwrap();let pinned_history=history.clone();
    let edit=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,context:&SemanticContext,tx:u64,relation:SemanticId,remove:usize,insert:Option<usize>,history:&mut Vec<QualifiedProductCoordinate1133>|{
        let head=rt.snapshot().unwrap();let rev=head.revision_id();let old=coordinates(head.physical_direct_root());let leaf=head.physical_direct_root().relation(relation).unwrap();let removed=row(remove);let h=leaf.occurrence().iter_occurrence_handles_in_logical_order().find(|&h|leaf.row(h)==Some(removed.clone())).unwrap();
        take_anti_work1205();take_reduction_work1194();let start=std::time::Instant::now();let effect=rt.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation,removed:vec![(h,removed)],updated:vec![],created:insert.into_iter().map(row).collect()}]).unwrap();drop(head);
        let DurableRuntimeCommitOutcome::Committed(receipt)=rt.commit_source_issued_finite655(ClientTransactionId::new(u128::from(tx)),&effect).unwrap()else{panic!("commit")};let work=take_anti_work1205();let reduction=take_reduction_work1194();assert_eq!(work.builds,0,"{work:?}");assert!(work.patches>0&&work.right_events<=4&&reduction.component_conditioned_classes1201<=16,"{work:?} {reduction:?}");
        let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};let head=rt.snapshot().unwrap();let new=coordinates(head.physical_direct_root());let removed=cont1133_surplus(&old,&new);let inserted=cont1133_surplus(&new,&old);
        for (negative,expected) in [(false,&inserted),(true,&removed)]{let mut seen=Vec::new();let present=delta.visit_product_ranges1128(id,negative,|range|{assert!(range.is_structural1134());for rank in 0..range.mass(){seen.push((range.qualified_coordinate_at1133(rank).unwrap(),range.row_at(rank).unwrap()));}});assert!(present||expected.is_empty());assert_eq!(&seen,expected);}
        for removed in removed{let at=history.iter().position(|v|v.1==removed.1).unwrap();history.remove(at);}history.extend(inserted);cont1133_assert_view(head.materialization(id).unwrap(),history,context,&registry);
        println!("CONT1205_ANTI_EDIT mode={mode} tx={tx} ms={:.3} work={work:?} conditioned={}",start.elapsed().as_secs_f64()*1000.,reduction.component_conditioned_classes1201);
    };
    edit(&native,&ctx,base+20,s,0,Some(1),&mut history);
    let mut target=ctx.clone();target.schema=Schema::new(SchemaRevisionId::new(base+5));for relation in relations{target.schema.define_relation_with_column_ids(def(relation),vec![sid(base+6),sid(base+7)]).unwrap();}
    let duplicate=RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(r)),column:0,value:Value::I64(2),equivalence:eq};let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],relations.into_iter().map(|relation|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:relation,transform:if relation==r{RelExpr::Union{left:Box::new(RelExpr::Scan(r)),right:Box::new(duplicate.clone())}}else{RelExpr::Scan(relation)}})).collect());
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:ctx.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+8)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+9)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let mut attempts=0;let mut final_history=None;take_anti_work1205();take_reduction_work1194();DeferredPhysicalObservation413::test_scan_rows1188();let mut start=std::time::Instant::now();let mut census=cfmd_allocator::KernelAllocationCensus::snapshot();
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+30)),&ctx,&program,&complement,4,true,|attempt,candidate|{
        attempts+=1;let work=take_anti_work1205();let reduction=take_reduction_work1194();let scan=DeferredPhysicalObservation413::test_scan_rows1188();let elapsed=start.elapsed().as_secs_f64()*1000.;let after=cfmd_allocator::KernelAllocationCensus::snapshot();if attempt>0{assert_eq!(work.builds,0,"{work:?}");assert!(work.patches>0&&work.right_events<=4&&reduction.component_conditioned_classes1201<=16,"{work:?} {reduction:?}");}
        let expected=coordinates(candidate.target.physical_direct_root());cont1133_assert_view(candidate.target.materialization(id).unwrap(),&expected,&target,&registry);final_history=Some(expected);
        println!("CONT1205_ANTI_CAPTURE mode={mode} attempt={attempt} ms={elapsed:.3} scan_rows={scan} work={work:?} conditioned={} persistent_requested={} metadata_requested={} native_requested={}",reduction.component_conditioned_classes1201,after.persistent.requested_bytes-census.persistent.requested_bytes,after.metadata.requested_bytes-census.metadata.requested_bytes,after.native.requested_bytes-census.native.requested_bytes);
        if attempt==0{edit(&native,&ctx,base+31,s,2,Some(3),&mut history);}else if attempt==1{edit(&native,&ctx,base+32,l,4,None,&mut history);}
        take_anti_work1205();take_reduction_work1194();DeferredPhysicalObservation413::test_scan_rows1188();start=std::time::Instant::now();census=cfmd_allocator::KernelAllocationCensus::snapshot();
    }).unwrap();assert_eq!(attempts,3);let mut history=final_history.unwrap();cont1133_assert_view(pinned.materialization(id).unwrap(),&pinned_history,&ctx,&registry);drop(pinned);drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);let check=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,history:&[QualifiedProductCoordinate1133]|{let head=rt.snapshot().unwrap();cont1133_assert_view(head.materialization(id).unwrap(),history,&target,&registry);};check(&cold,&history);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);check(&cold,&history);
    let old_len=history.len();edit(&cold,&target,base+33,s,4,None,&mut history);assert_eq!(history.len(),old_len);check(&cold,&history);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("CONT1205_ANTI_ROLLING_N4096 mode={mode} n={n} attempts={attempts} initial={initial_work:?} PASS");
}

#[test]
fn cont1206_difference_rolling_n4096_directory(){cont1206_difference_rolling_case(0);}
#[test]
fn cont1206_difference_rolling_n4096_single_file(){cont1206_difference_rolling_case(1);}
#[test]
fn cont1206_difference_rolling_n4096_encrypted(){cont1206_difference_rolling_case(2);}
fn cont1206_difference_rolling_case(mode:u64){
    use crate::{SourceIssuedFiniteRelationEdit657,runtime_impl::{take_difference_work1206,DeferredPhysicalObservation413}};
    use kernel_query::StructuralRoleKind1134;
    let n=4096usize;let base=2_606_000+mode*1000;let (mut ctx,registry,l,r,eq)=two_relation_context();let s=sid(base+90);
    let relations=[l,r,s];ctx.schema=Schema::new(ctx.schema.revision);
    let def=|id|RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::I64);2],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;2]}};
    for id in relations{ctx.schema.define_relation(def(id)).unwrap();}
    let row=|i:usize|vec![Value::I64(i as i64),Value::I64(i as i64)];
    let query=RelExpr::Difference{left:Box::new(RelExpr::Scan(l)),right:Box::new(RelExpr::Project{input:Box::new(RelExpr::JoinEq{left:Box::new(RelExpr::Scan(r)),right:Box::new(RelExpr::Scan(s)),left_column:1,right_column:1,equivalence:eq}),columns:vec![0,1]})};
    let plan=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&query,&ctx).unwrap();assert_eq!(plan.payload_projection.unwrap().structural.unwrap().roles.iter().filter(|a|matches!(a.kind,StructuralRoleKind1134::Difference{..})).count(),1);
    let id=MaterializationId::new(u128::from(base+100));let specs=[RuntimeMaterializationSpec{id,query:query.clone()}];
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for relation in relations{let rows=(0..n).filter(|i|relation!=s||i%2==0).map(row).collect::<Vec<_>>();model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();take_difference_work1206();
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();let initial_work=take_difference_work1206();assert!(initial_work.builds>0&&initial_work.count_classes>=n,"{initial_work:?}");
    let coordinates=|root:&crate::DirectRelationSetRoot|->Vec<QualifiedProductCoordinate1133>{
        let values=|relation:SemanticId,column:usize|{let leaf=root.relation(relation).unwrap();leaf.occurrence().iter_occurrence_handles_in_logical_order().map(|h|{let row=leaf.row(h).unwrap();let Value::I64(x)=row[column]else{panic!("integer")};x}).collect::<BTreeSet<_>>()};
        let s_keys=values(s,1);let rr=root.relation(r).unwrap();let blocked=rr.occurrence().iter_occurrence_handles_in_logical_order().filter_map(|h|{let row=rr.row(h).unwrap();let [Value::I64(k),Value::I64(j)]=row.as_slice()else{panic!("integer row")};s_keys.contains(j).then_some(*k)}).collect::<BTreeSet<_>>();
        let ll=root.relation(l).unwrap();ll.occurrence().iter_occurrence_handles_in_logical_order().filter_map(|h|{let row=ll.row(h).unwrap();let Value::I64(k)=row[0]else{panic!("integer")};(!blocked.contains(&k)).then_some((vec![(0,h)],row))}).collect()
    };
    let mut history=coordinates(bundle.physical_direct_root());assert_eq!(history.len(),n/2);cont1133_assert_view(bundle.materialization(id).unwrap(),&history,&ctx,&registry);
    let dir=durable_test_dir(&format!("cont1206-difference-rolling-{mode}"));let file=if mode==0{dir}else{dir.with_extension("cfmd")};let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();let pinned=native.snapshot().unwrap();let pinned_history=history.clone();
    let edit=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,context:&SemanticContext,tx:u64,relation:SemanticId,remove:usize,insert:Option<usize>,history:&mut Vec<QualifiedProductCoordinate1133>|{
        let head=rt.snapshot().unwrap();let rev=head.revision_id();let old=coordinates(head.physical_direct_root());let leaf=head.physical_direct_root().relation(relation).unwrap();let removed=row(remove);let h=leaf.occurrence().iter_occurrence_handles_in_logical_order().find(|&h|leaf.row(h)==Some(removed.clone())).unwrap();
        take_difference_work1206();let start=std::time::Instant::now();let effect=rt.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation,removed:vec![(h,removed)],updated:vec![],created:insert.into_iter().map(row).collect()}]).unwrap();drop(head);
        let DurableRuntimeCommitOutcome::Committed(receipt)=rt.commit_source_issued_finite655(ClientTransactionId::new(u128::from(tx)),&effect).unwrap()else{panic!("commit")};let work=take_difference_work1206();assert_eq!(work.builds,0,"{work:?}");assert!(work.patches>0&&work.right_events<=4&&work.count_classes<=16&&work.demand_visits<=4,"{work:?}");
        let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};let head=rt.snapshot().unwrap();let new=coordinates(head.physical_direct_root());let removed=cont1133_surplus(&old,&new);let inserted=cont1133_surplus(&new,&old);
        for (negative,expected) in [(false,&inserted),(true,&removed)]{let mut seen=Vec::new();let present=delta.visit_product_ranges1128(id,negative,|range|{assert!(range.is_structural1134());for rank in 0..range.mass(){seen.push((range.qualified_coordinate_at1133(rank).unwrap(),range.row_at(rank).unwrap()));}});assert!(present||expected.is_empty());assert_eq!(&seen,expected);}
        for removed in removed{let at=history.iter().position(|v|v.1==removed.1).unwrap();history.remove(at);}history.extend(inserted);cont1133_assert_view(head.materialization(id).unwrap(),history,context,&registry);
        println!("CONT1206_DIFFERENCE_EDIT mode={mode} tx={tx} ms={:.3} work={work:?}",start.elapsed().as_secs_f64()*1000.);
    };
    edit(&native,&ctx,base+20,s,0,Some(1),&mut history);
    let mut target=ctx.clone();target.schema=Schema::new(SchemaRevisionId::new(base+5));for relation in relations{target.schema.define_relation_with_column_ids(def(relation),vec![sid(base+6),sid(base+7)]).unwrap();}
    let duplicate=RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(r)),column:0,value:Value::I64(2),equivalence:eq};let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],relations.into_iter().map(|relation|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:relation,transform:if relation==r{RelExpr::Union{left:Box::new(RelExpr::Scan(r)),right:Box::new(duplicate.clone())}}else{RelExpr::Scan(relation)}})).collect());
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:ctx.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+8)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+9)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let mut attempts=0;let mut final_history=None;take_difference_work1206();DeferredPhysicalObservation413::test_scan_rows1188();let mut start=std::time::Instant::now();let mut census=cfmd_allocator::KernelAllocationCensus::snapshot();
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+30)),&ctx,&program,&complement,4,true,|attempt,candidate|{
        attempts+=1;let work=take_difference_work1206();let scan=DeferredPhysicalObservation413::test_scan_rows1188();let elapsed=start.elapsed().as_secs_f64()*1000.;let after=cfmd_allocator::KernelAllocationCensus::snapshot();if attempt>0{assert_eq!(work.builds,0,"{work:?}");assert!(work.patches>0&&work.right_events<=4&&work.count_classes<=16&&work.demand_visits<=4,"{work:?}");}
        let expected=coordinates(candidate.target.physical_direct_root());cont1133_assert_view(candidate.target.materialization(id).unwrap(),&expected,&target,&registry);final_history=Some(expected);
        println!("CONT1206_DIFFERENCE_CAPTURE mode={mode} attempt={attempt} ms={elapsed:.3} scan_rows={scan} work={work:?} persistent_requested={} metadata_requested={} native_requested={}",after.persistent.requested_bytes-census.persistent.requested_bytes,after.metadata.requested_bytes-census.metadata.requested_bytes,after.native.requested_bytes-census.native.requested_bytes);
        if attempt==0{edit(&native,&ctx,base+31,s,2,Some(3),&mut history);}else if attempt==1{edit(&native,&ctx,base+32,l,4,None,&mut history);}
        take_difference_work1206();DeferredPhysicalObservation413::test_scan_rows1188();start=std::time::Instant::now();census=cfmd_allocator::KernelAllocationCensus::snapshot();
    }).unwrap();assert_eq!(attempts,3);let mut history=final_history.unwrap();cont1133_assert_view(pinned.materialization(id).unwrap(),&pinned_history,&ctx,&registry);drop(pinned);drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);let check=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,history:&[QualifiedProductCoordinate1133]|{let head=rt.snapshot().unwrap();cont1133_assert_view(head.materialization(id).unwrap(),history,&target,&registry);};check(&cold,&history);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);check(&cold,&history);
    let old_len=history.len();edit(&cold,&target,base+33,s,4,None,&mut history);assert_eq!(history.len(),old_len);check(&cold,&history);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("CONT1206_DIFFERENCE_ROLLING_N4096 mode={mode} n={n} attempts={attempts} initial={initial_work:?} PASS");
}
