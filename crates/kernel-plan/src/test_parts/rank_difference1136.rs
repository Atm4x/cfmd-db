fn cont1136_rank_queries(left:SemanticId,right:SemanticId,eq:SemanticId)->[RelExpr;2]{
    let union=|l,r|RelExpr::Union{left:Box::new(l),right:Box::new(r)};
    let join=|l,r,lc,rc|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:eq};
    let diff=|l,r|RelExpr::Difference{left:Box::new(l),right:Box::new(r)};
    let scan=RelExpr::Scan;
    let project=|input,columns|RelExpr::Project{input:Box::new(input),columns};
    let filter=|input,column,value|RelExpr::FilterEqConst{input:Box::new(input),column,value:Value::I64(value),equivalence:eq};
    let l=project(join(scan(left),scan(right),1,1),vec![0,1]);
    let rr=project(join(scan(right),filter(scan(left),0,2),1,1),vec![0,1]);
    let first=union(diff(l,rr),scan(right));
    let l=union(project(join(scan(left),scan(right),1,1),vec![0]),project(scan(left),vec![0]));
    let rr=project(scan(right),vec![0]);
    let second=project(join(scan(right),diff(l,rr),1,0),vec![0,2]);
    [first,second]
}
fn cont1137_sparse_queries(left:SemanticId,right:SemanticId,eq:SemanticId)->[RelExpr;2]{
    let scan=RelExpr::Scan;
    let join=|l,r|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:1,right_column:1,equivalence:eq};
    let project=|input,columns|RelExpr::Project{input:Box::new(input),columns};
    let diff=|r|RelExpr::Difference{left:Box::new(project(join(scan(left),scan(right)),vec![0,2])),right:Box::new(scan(r))};
    let a=RelExpr::Union{left:Box::new(diff(right)),right:Box::new(scan(right))};
    let b=project(RelExpr::JoinEq{left:Box::new(scan(right)),right:Box::new(diff(left)),left_column:1,right_column:0,equivalence:eq},vec![0,2]);
    [a,b]
}
fn cont1138_bilateral_queries(left:SemanticId,right:SemanticId,eq:SemanticId)->[RelExpr;2]{
    let scan=RelExpr::Scan;
    let join=|l,r|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:1,right_column:1,equivalence:eq};
    let project=|input,columns|RelExpr::Project{input:Box::new(input),columns};
    let diff=|r|RelExpr::Difference{left:Box::new(project(join(scan(left),scan(right)),vec![0,2])),right:Box::new(project(join(scan(r),scan(right)),vec![2,0]))};
    let a=RelExpr::Union{left:Box::new(diff(right)),right:Box::new(scan(right))};
    let b=project(RelExpr::JoinEq{left:Box::new(scan(right)),right:Box::new(diff(left)),left_column:1,right_column:0,equivalence:eq},vec![0,2]);
    [a,b]
}
fn cont1138_unaligned_queries(left:SemanticId,right:SemanticId,eq:SemanticId)->[RelExpr;2]{
    let scan=RelExpr::Scan;
    let join=|l,r|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:1,right_column:1,equivalence:eq};
    let project=|input,columns|RelExpr::Project{input:Box::new(input),columns};
    let diff=|r|RelExpr::Difference{left:Box::new(project(join(scan(left),scan(right)),vec![0,2,1])),right:Box::new(project(join(scan(r),scan(right)),vec![2,0,3]))};
    let a=RelExpr::Union{left:Box::new(diff(right)),right:Box::new(project(scan(right),vec![0,1,0]))};
    let b=project(RelExpr::JoinEq{left:Box::new(scan(right)),right:Box::new(diff(left)),left_column:1,right_column:0,equivalence:eq},vec![0,2]);
    [a,b]
}
fn cont1139_structural_bilateral_queries(left:SemanticId,right:SemanticId,eq:SemanticId)->[RelExpr;2]{
    let scan=RelExpr::Scan;
    let union=|l,r|RelExpr::Union{left:Box::new(l),right:Box::new(r)};
    let join=|l,r|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:1,right_column:1,equivalence:eq};
    let project=|input,columns|RelExpr::Project{input:Box::new(input),columns};
    let filter=|input|RelExpr::FilterEqConst{input:Box::new(input),column:0,value:Value::I64(2),equivalence:eq};
    let diff=|r|RelExpr::Difference{left:Box::new(project(join(union(scan(left),scan(right)),scan(right)),vec![0,2])),right:Box::new(project(join(union(filter(scan(r)),scan(right)),scan(left)),vec![2,0]))};
    let a=union(diff(right),scan(right));
    let b=project(RelExpr::JoinEq{left:Box::new(scan(right)),right:Box::new(diff(left)),left_column:1,right_column:0,equivalence:eq},vec![0,2]);
    [a,b]
}
fn cont1141_nested_negative_queries(left:SemanticId,right:SemanticId,eq:SemanticId)->[RelExpr;2]{
    let scan=RelExpr::Scan;
    let join=|l,r|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:1,right_column:1,equivalence:eq};
    let project=|input,columns|RelExpr::Project{input:Box::new(input),columns};
    let diff=|l,r|RelExpr::Difference{left:Box::new(l),right:Box::new(r)};
    let anti=|l,r|RelExpr::AntiJoin{left:Box::new(l),right:Box::new(r),left_column:0,right_column:0,equivalence:eq};
    let filter=|input|RelExpr::FilterEqConst{input:Box::new(input),column:0,value:Value::I64(3),equivalence:eq};
    let a=||project(join(diff(scan(left),scan(right)),scan(right)),vec![0,2]);
    let b=||project(join(scan(left),anti(scan(right),filter(scan(left)))),vec![0,2]);
    [diff(a(),b()),diff(b(),a())]
}
fn cont1141_nested_rank_queries(left:SemanticId,right:SemanticId,eq:SemanticId)->[RelExpr;2]{
    let scan=RelExpr::Scan;
    let join=|l,r|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:1,right_column:1,equivalence:eq};
    let project=|input,columns|RelExpr::Project{input:Box::new(input),columns};
    let diff=|l,r|RelExpr::Difference{left:Box::new(l),right:Box::new(r)};
    let anti=|l,r|RelExpr::AntiJoin{left:Box::new(l),right:Box::new(r),left_column:0,right_column:0,equivalence:eq};
    let filter=|input|RelExpr::FilterEqConst{input:Box::new(input),column:0,value:Value::I64(3),equivalence:eq};
    let a=||project(join(diff(project(join(scan(left),scan(right)),vec![0,1]),scan(right)),scan(right)),vec![0,2]);
    let b=||project(join(scan(left),anti(scan(right),filter(scan(left)))),vec![0,2]);
    [RelExpr::Union{left:Box::new(diff(a(),b())),right:Box::new(scan(right))},RelExpr::Union{left:Box::new(scan(right)),right:Box::new(diff(b(),a()))}]
}
fn cont1138_queries(kind:u8,left:SemanticId,right:SemanticId,eq:SemanticId)->[RelExpr;2]{match kind{0=>cont1136_rank_queries(left,right,eq),1=>cont1137_sparse_queries(left,right,eq),2=>cont1138_bilateral_queries(left,right,eq),3=>cont1138_unaligned_queries(left,right,eq),4=>cont1139_structural_bilateral_queries(left,right,eq),5=>cont1141_nested_negative_queries(left,right,eq),6=>cont1141_nested_rank_queries(left,right,eq),_=>panic!("unknown Difference test kind")}}
fn cont1136_rank_case(mode:u64,staged:bool,passthrough:bool,forced:Option<&std::path::Path>){cont1137_rank_case(mode,staged,passthrough,forced,false);}
fn cont1137_rank_case(mode:u64,staged:bool,passthrough:bool,forced:Option<&std::path::Path>,sparse:bool){
    cont1138_rank_case(mode,staged,passthrough,forced,u8::from(sparse));
}
fn cont1138_rank_case(mode:u64,staged:bool,passthrough:bool,forced:Option<&std::path::Path>,kind:u8){
    use crate::SourceIssuedFiniteRelationEdit657;
    let started=std::time::Instant::now();let phase=|name:&str|{if kind>=4{eprintln!("CONT1140_STRUCTURAL phase={name} elapsed={:?}",started.elapsed());}};
    let base=1_700_000u64+u64::from(kind)*20_000+mode*1000+u64::from(staged)*100+u64::from(passthrough)*10;
    let (mut context,registry,left,right,eq)=two_relation_context();
    let def=|id|RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::I64);2],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;2]}};
    context.schema=Schema::new(context.schema.revision);for relation in [left,right]{context.schema.define_relation(def(relation)).unwrap();}
    let queries=cont1138_queries(kind,left,right,eq);
    let ids=[MaterializationId::new(u128::from(base+1)),MaterializationId::new(u128::from(base+2))];
    let specs=ids.iter().zip(&queries).map(|(&id,q)|RuntimeMaterializationSpec{id,query:q.clone()}).collect::<Vec<_>>();
    for q in &queries{q.typecheck(&context,&registry).unwrap();let p=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(q,&context).unwrap();let roles=p.payload_projection.unwrap().structural.unwrap().roles;assert!(roles.iter().any(|r|matches!(r.kind,kernel_query::StructuralRoleKind1134::RankSlice{..})));if kind!=0{assert!(roles.iter().any(|r|matches!(r.kind,kernel_query::StructuralRoleKind1134::RankTransition{..})));assert_eq!(p.aliases.len(),if kind==6{8}else if kind==5{6}else if kind==4{7}else if kind>=2{5}else{4});if kind>=2{assert!(roles.iter().any(|r|matches!(&r.kind,kernel_query::StructuralRoleKind1134::RankSlice{cut,..} if if kind>=4{cut.shared_support1179.is_some()}else{cut.bilateral_signatures1138()})));}}else{assert_eq!(p.aliases.len(),5);}}
    let row=|a,b|vec![Value::I64(a),Value::I64(b)];
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (relation,rows) in [(left,vec![row(1,1),row(2,1),row(1,2),row(2,1)]),(right,vec![row(2,1),row(1,2),row(3,2),row(1,1)])]{model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let initial=queries.each_ref().map(|q|q.evaluate(&model,&context,&registry).unwrap().into_rows());
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let mut bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    phase("build");
    let mut history=queries.each_ref().map(|q|cont1134_explicit_structural(q,bundle.physical_direct_root()).1);
    for i in 0..2{assert_eq!(history[i].iter().map(|v|v.1.clone()).collect::<Vec<_>>(),initial[i]);cont1133_assert_view(bundle.materialization(ids[i]).unwrap(),&history[i],&context,&registry);}
    phase("initial_views");
    let image=bundle.durable_physical_checkpoint188().unwrap();let issued=bundle.durable_causal_checkpoint416(&image,&registry).unwrap().unwrap();
    let typed=issued.images.iter().find(|v|v.materialization==ids[0]).unwrap();assert!(typed.bytes.starts_with(b"CFJP1136"));
    let frontier=u64::from_le_bytes(typed.bytes[32..40].try_into().unwrap());let payload=&typed.bytes[72..typed.bytes.len()-32];
    for forged_branch in [3u64,u64::MAX,1]{let mut invalid=payload.to_vec();invalid[40..48].copy_from_slice(&forged_branch.to_le_bytes());let mut forged=issued.clone();*forged.images.iter_mut().find(|v|v.materialization==ids[0]).unwrap()=kernel_durability::DurableCausalCheckpoint416::encode_key_product1187(&image,ids[0],&queries[0],frontier,&invalid).unwrap();assert!(forged.validate416(&image,&bundle.durable_materialization_specs()).is_ok());assert!(bundle.import_causal_checkpoint416(&forged,&image,&registry).is_err());}
    bundle.import_causal_checkpoint416(&issued,&image,&registry).unwrap();
    phase("checkpoint_import");
    let dir=durable_test_dir(&format!("cont1137-rank-{kind}-{mode}-{staged}-{passthrough}"));let file=forced.map(std::path::Path::to_path_buf).unwrap_or_else(||if mode==0{dir}else{dir.with_extension("cfmd")});
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    phase("runtime_create");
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
    phase("first_commit");
    let mut target=context.clone();target.schema.revision=SchemaRevisionId::new(base+5);
    let union=|id|RelExpr::Union{left:Box::new(RelExpr::Scan(id)),right:Box::new(RelExpr::Scan(id))};
    let program=if passthrough{let extra=sid(base+80);target.schema.define_relation(def(extra)).unwrap();kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],vec![kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:extra,transform:union(right)})])}else{target.schema=Schema::new(SchemaRevisionId::new(base+5));for relation in [left,right]{target.schema.define_relation_with_column_ids(def(relation),vec![sid(base+6),sid(base+7)]).unwrap();}kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],vec![kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:left,transform:union(left)}),kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:right,transform:RelExpr::Scan(right)})])};
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+8)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+9)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let mut final_history=None;let mut attempts=0;
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+20)),&context,&program,&complement,4,staged,|attempt,candidate|{
        attempts+=1;let mut expected=history.clone();if !passthrough{expected=queries.each_ref().map(|q|cont1134_explicit_structural(q,candidate.target.physical_direct_root()).1);}for i in 0..2{cont1133_assert_view(candidate.target.materialization(ids[i]).unwrap(),&expected[i],&target,&registry);}final_history=Some(expected);
        if attempt<2{commit(&native,&context,base+21+attempt as u64,if attempt==0{Some((right,row(1,2)))}else{Some((left,row(1,1)))},if attempt==0{Some((left,row(1,2)))}else{Some((right,row(1,1)))},&mut history);}
    }).unwrap();assert_eq!(attempts,3);let mut history=final_history.unwrap();
    phase("migration");
    commit(&native,&target,base+30,Some((left,row(1,2))),Some((right,row(1,2))),&mut history);drop(native);
    phase("post_commit");
    let cold=cont1115_bootstrap_open(&file,mode);let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,history:&[Vec<QualifiedProductCoordinate1133>;2]|{let head=rt.snapshot().unwrap();for i in 0..2{cont1133_assert_view(head.materialization(ids[i]).unwrap(),&history[i],&target,&registry);}};
    verify(&cold,&history);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold,&history);
    phase("cold_compact");
    commit(&cold,&target,base+31,None,Some((left,row(1,1))),&mut history);verify(&cold,&history);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap()}else{std::fs::remove_file(&file).unwrap()};
    println!("CONT1137_RANK_RUNTIME kind={kind} mode={mode} staged={staged} passthrough={passthrough} PASS");
}
#[test]
fn cont1136_rank_passthrough(){for mode in 0..3{for staged in [false,true]{cont1136_rank_case(mode,staged,true,None);}}}
#[test]
fn cont1136_rank_transformed(){for mode in 0..3{for staged in [false,true]{cont1136_rank_case(mode,staged,false,None);}}}
#[test]
fn cont1136_rank_one(){cont1136_rank_case(0,false,true,None);}
#[test]
fn cont1136_rank_large_runtime(){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=1_709_000u64;let (mut context,registry,left,right,eq)=two_relation_context();
    context.schema=Schema::new(context.schema.revision);for relation in [left,right]{context.schema.define_relation(RelationDef{id:relation,columns:vec![TypeExpr::Scalar(ScalarType::I64);2],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;2]}}).unwrap();}
    let product=|id|RelExpr::Project{input:Box::new(RelExpr::JoinEq{left:Box::new(RelExpr::Scan(id)),right:Box::new(RelExpr::Scan(id)),left_column:1,right_column:1,equivalence:eq}),columns:vec![0,1]};
    let query=RelExpr::Difference{left:Box::new(product(left)),right:Box::new(product(right))};
    let id=MaterializationId::new(u128::from(base+1));let row=vec![Value::I64(7),Value::I64(0)];
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for relation in [left,right]{let rows=vec![row.clone();4096];model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec{id,query}],&registry).unwrap();
    let file=durable_test_dir("cont1136-rank-large");let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let stats=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let snap=runtime.snapshot().unwrap();let RuntimeMaterializationState::DeferredPhysicalObservation(v)=snap.materialization(id).unwrap()else{panic!("eager owner")};v.test_join_runs1126().unwrap()};
    let before=stats(&native);assert_eq!(before.1,0);
    let snap=native.snapshot().unwrap();let rev=snap.revision_id();let root=snap.physical_direct_root().relation(right).unwrap();
    let removed=root.occurrence().iter_occurrence_handles_in_logical_order().take(2047).map(|h|(h,row.clone())).collect();
    let root=snap.physical_direct_root().relation(left).unwrap();let handles=root.occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>();
    let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:right,removed,updated:vec![],created:vec![]}]).unwrap();drop(snap);
    let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+10)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};
    let cancelled=2049u64*2049;let births=4096u64*4096-cancelled;assert_eq!(delta.product_mass1128(id,false),Some(births));assert_eq!(delta.product_mass1128(id,true),Some(0));let mut ranges=0;let mut total=0;
    assert!(delta.visit_product_ranges1128(id,false,|range|{assert!(range.is_structural1134());for rank in [0,range.mass()-1]{let i=cancelled+total+rank;let coords=range.qualified_coordinate_at1133(rank).unwrap();assert_eq!(coords,vec![(0,handles[(i/4096) as usize]),(1,handles[(i%4096) as usize])]);assert_eq!(range.row_at(rank).unwrap(),row);}total+=range.mass();ranges+=1;}));assert_eq!(total,births);
    let mut weighted=Vec::new();delta.visit_weighted_rows(id,false,|m,r|weighted.push((m,r.clone())));assert_eq!(weighted,vec![(births,row.clone())]);drop(delta);
    let after=stats(&native);assert_eq!(after.1,births);assert!(after.2<2_000_000);drop(native);
    let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);
    let snap=cold.snapshot().unwrap();let rev=snap.revision_id();let effect=cold.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:right,removed:vec![],updated:vec![],created:vec![row;2047]}]).unwrap();drop(snap);
    let DurableRuntimeCommitOutcome::Committed(receipt)=cold.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+11)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};assert_eq!(delta.product_mass1128(id,true),Some(births));assert_eq!(stats(&cold).1,0);drop(cold);std::fs::remove_dir_all(&file).unwrap();
    println!("CONT1136_RANK_LARGE before={before:?} after={after:?} cancelled={cancelled} births={births} ranges={ranges}");
}
#[test]
#[cfg(target_os="linux")]
fn cont1136_rank_crash_worker(){
    let Some(file)=std::env::var_os("CFMD_RANK_WORKER1136")else{return;};let mode=std::env::var("CFMD_PRODUCT_MODE1127").unwrap().parse().unwrap();let kind=std::env::var("CFMD_RANK_SPARSE1137").unwrap_or_else(|_|"0".into()).parse().unwrap();cont1138_rank_case(mode,true,false,Some(std::path::Path::new(&file)),kind);panic!("negative crash worker missed boundary");
}
#[test]
#[cfg(target_os="linux")]
fn cont1136_rank_crash_matrix(){cont1137_rank_crash_matrix(false);}
#[cfg(target_os="linux")]
fn cont1137_rank_crash_matrix(sparse:bool){cont1138_rank_crash_matrix(u8::from(sparse));}
#[cfg(target_os="linux")]
fn cont1138_rank_crash_matrix(kind:u8){
    for mode in 0..3u64{for point in ["extent_reserved","extent_staged","before_prepare","after_prepare","after_commit"]{
        if let Ok(selection)=std::env::var("CFMD_STRUCTURAL_CRASH_CASE1141"){if selection!=format!("{mode},{point}"){continue;}}
        let base=1_700_000u64+u64::from(kind)*20_000+mode*1000+100;let dir=durable_test_dir(&format!("cont1137-rank-crash-{kind}-{mode}-{point}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};let marker=dir.with_extension("union-marker1133");
        let mut command=std::process::Command::new(std::env::current_exe().unwrap());command.arg("--exact").arg("tests::cont1136_rank_crash_worker").arg("--nocapture").env("CFMD_RANK_WORKER1136",&file).env("CFMD_RANK_SPARSE1137",kind.to_string()).env("CFMD_PRODUCT_MODE1127",mode.to_string()).env("CFMD_NATIVE_MIGRATION_FAULT630",point).env("CFMD_NATIVE_MIGRATION_FAULT_ATTEMPT1107","2").env("CFMD_NATIVE_MIGRATION_MARKER630",&marker);let mut child=command.spawn().unwrap();
        let until=std::time::Instant::now()+std::time::Duration::from_secs(if kind>=4{240}else{30});while !marker.is_file(){if let Some(status)=child.try_wait().unwrap(){panic!("Union child exited before {mode}/{point}: {status}");}if std::time::Instant::now()>=until{child.kill().unwrap();child.wait().unwrap();panic!("Union killpoint timeout {mode}/{point}");}std::thread::sleep(std::time::Duration::from_millis(5));}
        child.kill().unwrap();child.wait().unwrap();std::fs::remove_file(marker).unwrap();
        let migrated=point=="after_commit";let cold=cont1115_bootstrap_open(&file,mode);let head=cold.snapshot().unwrap();let context=head.source_semantic_context460();assert_eq!(head.revision_id(),RevisionId::new(base+3+u64::from(migrated)));assert_eq!(context.schema.revision,SchemaRevisionId::new(if migrated{base+5}else{200}));
        let (mut source_context,registry,left,right,eq)=two_relation_context();source_context.schema=Schema::new(source_context.schema.revision);for relation in [left,right]{source_context.schema.define_relation(RelationDef{id:relation,columns:vec![TypeExpr::Scalar(ScalarType::I64);2],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;2]}}).unwrap();}
        let row=|a,b|vec![Value::I64(a),Value::I64(b)];let mut l=vec![row(1,1),row(2,1),row(1,2),row(2,1)];let mut r=vec![row(2,1),row(1,2),row(3,2),row(1,1)];let mut states=vec![(l.clone(),r.clone())];l.remove(1);r.push(row(2,1));states.push((l.clone(),r.clone()));r.remove(1);l.push(row(1,2));states.push((l.clone(),r.clone()));l.remove(0);r.push(row(1,1));states.push((l.clone(),r.clone()));
        let queries=cont1138_queries(kind,left,right,eq);for (i,q) in queries.iter().enumerate(){let id=MaterializationId::new(u128::from(base+1+i as u64));let mut expected=Vec::new();let mut old=Vec::new();for (l,r) in &states{let mut model=kernel_model::FiniteModel::default();model.relations.insert(left,l.clone());model.relations.insert(right,r.clone());let new=q.evaluate(&model,&source_context,&registry).unwrap().into_rows();let (removed,inserted)=cont1126_net_join_delta(&old,&new);for value in removed{let pos=expected.iter().position(|v|*v==value).unwrap();expected.remove(pos);}expected.extend(inserted);old=new;}
            if migrated{let coords=cont1134_explicit_structural(q,head.physical_direct_root()).1;cont1133_assert_view(head.materialization(id).unwrap(),&coords,context,cold.semantic_registry());let mut model=kernel_model::FiniteModel::default();model.relations.insert(left,l.iter().chain(&l).cloned().collect());model.relations.insert(right,r.clone());expected=q.evaluate(&model,context,cold.semantic_registry()).unwrap().into_rows();}
            assert_eq!(head.materialization(id).unwrap().output_value(context,cold.semantic_registry()).unwrap().rows(),expected,"{mode}/{point}/{i}");
        }
        assert!(head.root().violation_state().is_zero());drop(head);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap()}else{std::fs::remove_file(&file).unwrap()};println!("CONT1137_RANK_CRASH kind={kind} mode={mode} point={point} PASS");
    }}
}

#[test]
fn cont1137_sparse_passthrough(){for mode in 0..3{for staged in [false,true]{cont1137_rank_case(mode,staged,true,None,true);}}}
#[test]
fn cont1137_sparse_transformed(){for mode in 0..3{for staged in [false,true]{cont1137_rank_case(mode,staged,false,None,true);}}}
#[test]
#[cfg(target_os="linux")]
fn cont1137_sparse_crash_matrix(){cont1137_rank_crash_matrix(true);}

#[test]
fn cont1137_sparse_large_runtime(){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=1_729_000u64;let (mut context,registry,left,right,eq)=two_relation_context();
    context.schema=Schema::new(context.schema.revision);for relation in [left,right]{context.schema.define_relation(RelationDef{id:relation,columns:vec![TypeExpr::Scalar(ScalarType::I64);2],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;2]}}).unwrap();}
    let product=|id,columns|RelExpr::Project{input:Box::new(RelExpr::JoinEq{left:Box::new(RelExpr::Scan(id)),right:Box::new(RelExpr::Scan(id)),left_column:1,right_column:1,equivalence:eq}),columns};
    let query=RelExpr::Difference{left:Box::new(product(left,vec![0,2])),right:Box::new(product(right,vec![0,1]))};
    let id=MaterializationId::new(u128::from(base+1));let row=vec![Value::I64(7),Value::I64(7)];
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for relation in [left,right]{let rows=if relation==left{(0..4096).map(|i|vec![Value::I64(if i<2048{7}else{8}),Value::I64(0)]).collect::<Vec<_>>()}else{vec![row.clone();2048]};model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec{id,query}],&registry).unwrap();
    let file=durable_test_dir("cont1137-sparse-large");let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let stats=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let snap=runtime.snapshot().unwrap();let RuntimeMaterializationState::DeferredPhysicalObservation(v)=snap.materialization(id).unwrap()else{panic!("eager owner")};v.test_join_runs1126().unwrap()};
    let before=stats(&native);assert_eq!(before.1,3*2048*2048);
    let snap=native.snapshot().unwrap();let rev=snap.revision_id();let root=snap.physical_direct_root().relation(right).unwrap();
    let removed=root.occurrence().iter_occurrence_handles_in_logical_order().take(1024).map(|h|(h,row.clone())).collect();
    let root=snap.physical_direct_root().relation(left).unwrap();let handles=root.occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>();
    let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:right,removed,updated:vec![],created:vec![]}]).unwrap();drop(snap);
    let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+10)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};
    let cancelled=1024u64*1024;let births=2048u64*2048-cancelled;assert_eq!(delta.product_mass1128(id,false),Some(births));assert_eq!(delta.product_mass1128(id,true),Some(0));let mut ranges=0;let mut total=0;
    assert!(delta.visit_product_ranges1128(id,false,|range|{assert!(range.is_structural1134());for rank in [0,range.mass()-1]{let i=cancelled+total+rank;let coords=range.qualified_coordinate_at1133(rank).unwrap();assert_eq!(coords,vec![(0,handles[(i/2048) as usize]),(1,handles[(i%2048) as usize])]);assert_eq!(range.row_at(rank).unwrap(),row);}total+=range.mass();ranges+=1;}));assert_eq!(total,births);
    let mut weighted=Vec::new();delta.visit_weighted_rows(id,false,|m,r|weighted.push((m,r.clone())));assert_eq!(weighted,vec![(births,row.clone())]);drop(delta);
    let after=stats(&native);assert_eq!(after.1,before.1+births);assert!(after.2<2_000_000);drop(native);
    let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);
    let snap=cold.snapshot().unwrap();let rev=snap.revision_id();let effect=cold.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:right,removed:vec![],updated:vec![],created:vec![row;1024]}]).unwrap();drop(snap);
    let DurableRuntimeCommitOutcome::Committed(receipt)=cold.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+11)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};assert_eq!(delta.product_mass1128(id,true),Some(births));assert_eq!(stats(&cold).1,before.1);drop(cold);std::fs::remove_dir_all(&file).unwrap();
    println!("CONT1137_SPARSE_LARGE before={before:?} after={after:?} cancelled={cancelled} births={births} ranges={ranges}");
}

#[test]
fn cont1138_bilateral_passthrough(){for mode in 0..3{for staged in [false,true]{cont1138_rank_case(mode,staged,true,None,2);}}}
#[test]
fn cont1138_bilateral_transformed(){for mode in 0..3{for staged in [false,true]{cont1138_rank_case(mode,staged,false,None,2);}}}
#[test]
#[cfg(target_os="linux")]
fn cont1138_bilateral_crash(){cont1138_rank_crash_matrix(2);}
#[test]
fn cont1138_bilateral_one(){cont1138_rank_case(0,false,true,None,2);}

#[test]
fn cont1138_bilateral_large_runtime(){cont1138_large_case(false);}
#[test]
fn cont1138_unaligned_large_runtime(){cont1138_large_case(true);}
fn cont1138_large_case(unaligned:bool){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=1_749_000u64+u64::from(unaligned)*20_000;let (mut context,registry,left,right,eq)=two_relation_context();
    context.schema=Schema::new(context.schema.revision);for relation in [left,right]{context.schema.define_relation(RelationDef{id:relation,columns:vec![TypeExpr::Scalar(ScalarType::I64);2],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;2]}}).unwrap();}
    let product=|id,columns|RelExpr::Project{input:Box::new(RelExpr::JoinEq{left:Box::new(RelExpr::Scan(id)),right:Box::new(RelExpr::Scan(id)),left_column:1,right_column:1,equivalence:eq}),columns};
    let query=RelExpr::Difference{left:Box::new(product(left,if unaligned{vec![0,2,1]}else{vec![0,2]})),right:Box::new(product(right,if unaligned{vec![0,2,3]}else{vec![0,2]}))};
    let id=MaterializationId::new(u128::from(base+1));
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    let row=|i|vec![Value::I64(i),Value::I64(0)];
    for relation in [left,right]{let rows=(0..if relation==left{4096}else{2048}).map(row).collect::<Vec<_>>();model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec{id,query}],&registry).unwrap();
    let file=durable_test_dir(&format!("cont1138-bilateral-large-{unaligned}"));let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let stats=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let snap=runtime.snapshot().unwrap();let RuntimeMaterializationState::DeferredPhysicalObservation(v)=snap.materialization(id).unwrap()else{panic!("eager owner")};v.test_join_runs1126().unwrap()};
    let before=stats(&native);assert_eq!(before.1,4096*4096-2048*2048);
    let snap=native.snapshot().unwrap();let rev=snap.revision_id();let root=snap.physical_direct_root().relation(right).unwrap();
    let removed=root.occurrence().iter_occurrence_handles_in_logical_order().take(1024).enumerate().map(|(i,h)|(h,row(i as i64))).collect();
    let root=snap.physical_direct_root().relation(left).unwrap();let handles=root.occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>();
    let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:right,removed,updated:vec![],created:vec![]}]).unwrap();drop(snap);
    let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+10)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};
    let births=2048u64*2048-1024*1024;assert_eq!(delta.product_mass1128(id,false),Some(births));assert_eq!(delta.product_mass1128(id,true),Some(0));let mut ranges=0;let mut total=0;
    assert!(delta.visit_product_ranges1128(id,false,|range|{assert!(range.is_structural1134());for rank in [0,1024,1024*2048-1,1024*2048,births-1]{if rank<total||rank>=total+range.mass(){continue;}let (x,y)=if rank<1024*2048{(rank/2048,rank%2048)}else{let tail=rank-1024*2048;(1024+tail/1024,tail%1024)};let coords=range.qualified_coordinate_at1133(rank-total).unwrap();assert_eq!(coords,vec![(0,handles[x as usize]),(1,handles[y as usize])]);let mut expected=vec![Value::I64(x as i64),Value::I64(y as i64)];if unaligned{expected.push(Value::I64(0));}assert_eq!(range.row_at(rank-total).unwrap(),expected);}total+=range.mass();ranges+=1;}));assert_eq!(total,births);assert!(ranges<=4096);drop(delta);
    let after=stats(&native);assert_eq!(after.1,before.1+births);assert!(after.2<2_000_000);drop(native);
    let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);
    let snap=cold.snapshot().unwrap();let rev=snap.revision_id();let effect=cold.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:right,removed:vec![],updated:vec![],created:(0..1024).map(row).collect()}]).unwrap();drop(snap);
    let DurableRuntimeCommitOutcome::Committed(receipt)=cold.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+11)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};assert_eq!(delta.product_mass1128(id,true),Some(births));assert_eq!(stats(&cold).1,before.1);drop(cold);std::fs::remove_dir_all(&file).unwrap();
    println!("CONT1138_BILATERAL_LARGE unaligned={unaligned} before={before:?} after={after:?} births={births} ranges={ranges}");
}

#[test]
fn cont1138_unaligned_passthrough(){for mode in 0..3{for staged in [false,true]{cont1138_rank_case(mode,staged,true,None,3);}}}
#[test]
fn cont1138_unaligned_transformed(){for mode in 0..3{for staged in [false,true]{cont1138_rank_case(mode,staged,false,None,3);}}}
#[test]
#[cfg(target_os="linux")]
fn cont1138_unaligned_crash(){cont1138_rank_crash_matrix(3);}
#[test]
fn cont1138_unaligned_one(){cont1138_rank_case(0,false,true,None,3);}

#[test]
fn cont1139_structural_one(){cont1138_rank_case(0,false,true,None,4);}
#[test]
fn cont1139_structural_passthrough(){for mode in 0..3{for staged in [false,true]{cont1138_rank_case(mode,staged,true,None,4);}}}
#[test]
fn cont1139_structural_transformed(){for mode in 0..3{for staged in [false,true]{cont1138_rank_case(mode,staged,false,None,4);}}}
#[test]
#[cfg(target_os="linux")]
fn cont1139_structural_crash(){cont1138_rank_crash_matrix(4);}

#[test]
fn cont1140_structural_config(){
    let Ok(config)=std::env::var("CFMD_STRUCTURAL_CONFIG1140")else{return;};
    let fields=config.split(',').map(|s|s.parse::<u64>().unwrap()).collect::<Vec<_>>();assert_eq!(fields.len(),3);
    cont1138_rank_case(fields[0],fields[1]!=0,fields[2]!=0,None,4);
}

#[test]
fn cont1141_nested_negative_one(){cont1138_rank_case(0,false,true,None,5);}
#[test]
fn cont1141_nested_negative_config(){
    let Ok(config)=std::env::var("CFMD_STRUCTURAL_CONFIG1141")else{return;};
    let fields=config.split(',').map(|s|s.parse::<u64>().unwrap()).collect::<Vec<_>>();assert_eq!(fields.len(),3);
    cont1138_rank_case(fields[0],fields[1]!=0,fields[2]!=0,None,5);
}

#[test]
fn cont1141_nested_rank_one(){cont1138_rank_case(0,false,true,None,6);}
#[test]
fn cont1141_nested_rank_config(){
    let Ok(config)=std::env::var("CFMD_STRUCTURAL_CONFIG1141")else{return;};
    let fields=config.split(',').map(|s|s.parse::<u64>().unwrap()).collect::<Vec<_>>();assert_eq!(fields.len(),3);
    cont1138_rank_case(fields[0],fields[1]!=0,fields[2]!=0,None,6);
}

#[test]
#[cfg(target_os="linux")]
fn cont1141_nested_negative_crash(){cont1138_rank_crash_matrix(5);}
#[test]
#[cfg(target_os="linux")]
fn cont1141_nested_rank_crash(){cont1138_rank_crash_matrix(6);}

#[test]
fn cont1141_nested_rank_large_runtime(){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=1_849_000u64;let (mut context,registry,left,right,eq)=two_relation_context();
    context.schema=Schema::new(context.schema.revision);for relation in [left,right]{context.schema.define_relation(RelationDef{id:relation,columns:vec![TypeExpr::Scalar(ScalarType::I64);2],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;2]}}).unwrap();}
    let product=|id|RelExpr::Project{input:Box::new(RelExpr::JoinEq{left:Box::new(RelExpr::Scan(id)),right:Box::new(RelExpr::Scan(id)),left_column:1,right_column:1,equivalence:eq}),columns:vec![0,2]};
    let diff=|a,b|RelExpr::Difference{left:Box::new(a),right:Box::new(b)};
    let query=diff(diff(product(left),product(right)),product(right));
    let plan=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&query,&context).unwrap();let structural=plan.payload_projection.unwrap().structural.unwrap();let roles=&structural.roles;
    assert!(roles.iter().any(|r|matches!(&r.kind,kernel_query::StructuralRoleKind1134::RankSlice{cut,..} if cut.left_start==0&&cut.live_left.len()<cut.right_start-cut.left_start)));
    let id=MaterializationId::new(u128::from(base+1));let row=vec![Value::I64(7),Value::I64(7)];
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for relation in [left,right]{let rows=vec![row.clone();if relation==left{4096}else{2048}];model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec{id,query}],&registry).unwrap();
    let file=durable_test_dir("cont1141-nested-rank-large");let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let stats=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let snap=runtime.snapshot().unwrap();let RuntimeMaterializationState::DeferredPhysicalObservation(v)=snap.materialization(id).unwrap()else{panic!("eager owner")};v.test_join_runs1126().unwrap()};
    let before=stats(&native);assert_eq!(before.1,4096*4096-2*2048*2048);
    let snap=native.snapshot().unwrap();let rev=snap.revision_id();let root=snap.physical_direct_root().relation(right).unwrap();
    let removed=root.occurrence().iter_occurrence_handles_in_logical_order().take(1024).map(|h|(h,row.clone())).collect();
    let root=snap.physical_direct_root().relation(left).unwrap();let handles=root.occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>();
    let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:right,removed,updated:vec![],created:vec![]}]).unwrap();drop(snap);
    let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+10)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};
    let births=2*(2048u64*2048-1024*1024);assert_eq!(delta.product_mass1128(id,false),Some(births));assert_eq!(delta.product_mass1128(id,true),Some(0));let mut ranges=0;let mut total=0;
    assert!(delta.visit_product_ranges1128(id,false,|range|{assert!(range.is_structural1134());for rank in [0,range.mass()-1]{let i=4096u64*4096-births+total+rank;let coords=range.qualified_coordinate_at1133(rank).unwrap();assert_eq!(coords,vec![(0,handles[(i/4096) as usize]),(1,handles[(i%4096) as usize])]);assert_eq!(range.row_at(rank).unwrap(),row);}total+=range.mass();ranges+=1;}));assert_eq!(total,births);
    let mut weighted=Vec::new();delta.visit_weighted_rows(id,false,|m,r|weighted.push((m,r.clone())));assert_eq!(weighted,vec![(births,row.clone())]);drop(delta);
    let after=stats(&native);assert_eq!(after.1,before.1+births);assert!(after.2<2_000_000);drop(native);
    let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);
    let snap=cold.snapshot().unwrap();let rev=snap.revision_id();let effect=cold.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:right,removed:vec![],updated:vec![],created:vec![row;1024]}]).unwrap();drop(snap);
    let DurableRuntimeCommitOutcome::Committed(receipt)=cold.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+11)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};assert_eq!(delta.product_mass1128(id,true),Some(births));assert_eq!(stats(&cold).1,before.1);drop(cold);std::fs::remove_dir_all(&file).unwrap();
    println!("CONT1141_NESTED_LARGE roles={} before={before:?} after={after:?} births={births} ranges={ranges}",roles.len());
}
#[test]
fn cont1207_rank_rolling_n4096_directory(){cont1207_rank_rolling_case(0,false);}
#[test]
fn cont1207_rank_rolling_n4096_single_file(){cont1207_rank_rolling_case(1,false);}
#[test]
fn cont1207_rank_rolling_n4096_encrypted(){cont1207_rank_rolling_case(2,false);}
#[test]
fn cont1208_local_rank_rolling_n4096_directory(){cont1207_rank_rolling_case(0,true);}
#[test]
fn cont1208_local_rank_rolling_n4096_single_file(){cont1207_rank_rolling_case(1,true);}
#[test]
fn cont1208_local_rank_rolling_n4096_encrypted(){cont1207_rank_rolling_case(2,true);}
fn cont1207_rank_rolling_case(mode:u64,local:bool){
    use crate::{SourceIssuedFiniteRelationEdit657,runtime_impl::{take_rank_support_work1207,DeferredPhysicalObservation413}};
    use kernel_query::StructuralRoleKind1134;
    let n=4096usize;let base=2_607_000+mode*1000+u64::from(local)*10_000;let (mut ctx,registry,l,r,eq)=two_relation_context();let s=sid(base+90);
    let relations=[l,r,s];ctx.schema=Schema::new(ctx.schema.revision);
    let def=|id|RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::I64);2],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;2]}};
    for id in relations{ctx.schema.define_relation(def(id)).unwrap();}
    let row=|i:usize|vec![Value::I64(i as i64),Value::I64(i as i64)];
    let query=RelExpr::Difference{left:Box::new(RelExpr::Project{input:Box::new(RelExpr::JoinEq{left:Box::new(RelExpr::Scan(l)),right:Box::new(RelExpr::Scan(s)),left_column:1,right_column:1,equivalence:eq}),columns:if local{vec![1]}else{vec![0,1]}}),right:Box::new(if local{RelExpr::Project{input:Box::new(RelExpr::Scan(r)),columns:vec![1]}}else{RelExpr::Scan(r)})};
    let plan=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&query,&ctx).unwrap();let structural=plan.payload_projection.unwrap().structural.unwrap();assert_eq!(structural.roles.iter().filter(|a|matches!(&a.kind,StructuralRoleKind1134::RankClass{cut} if cut.shared_support1179.is_none()&&!cut.bilateral_signatures1138()&&cut.local_rank1208()==local)).count(),1);if local{assert!(!structural.roles.iter().any(|a|matches!(&a.kind,StructuralRoleKind1134::RankBin{..})));}
    let id=MaterializationId::new(u128::from(base+100));let specs=[RuntimeMaterializationSpec{id,query:query.clone()}];
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for relation in relations{let mut rows=(0..n).filter(|i|relation!=r||i%2==0).map(row).collect::<Vec<_>>();if relation==s{rows.extend((0..8).map(row));}model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();take_rank_support_work1207();
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();let initial_work=take_rank_support_work1207();assert!(initial_work.builds>0&&initial_work.recounts>=n,"{initial_work:?}");
    let coordinates=|root:&crate::DirectRelationSetRoot|->Vec<QualifiedProductCoordinate1133>{
        let mut support=BTreeMap::<i64,Vec<kernel_types::StableRowHandle>>::new();let ss=root.relation(s).unwrap();for h in ss.occurrence().iter_occurrence_handles_in_logical_order(){let v=ss.row(h).unwrap();let Value::I64(k)=v[1]else{panic!("integer row")};support.entry(k).or_default().push(h);}
        let mut debt=BTreeMap::<i64,usize>::new();let rr=root.relation(r).unwrap();for h in rr.occurrence().iter_occurrence_handles_in_logical_order(){let v=rr.row(h).unwrap();let Value::I64(k)=v[0]else{panic!("integer row")};*debt.entry(k).or_default()+=1;}
        let ll=root.relation(l).unwrap();let mut out=Vec::new();for h in ll.occurrence().iter_occurrence_handles_in_logical_order(){let v=ll.row(h).unwrap();let Value::I64(k)=v[0]else{panic!("integer row")};if let Some(handles)=support.get(&k){let d=debt.entry(k).or_default();for &rh in handles{if *d>0{*d-=1;}else{out.push((vec![(0,h),(1,rh)],if local{vec![v[1].clone()]}else{v.clone()}));}}}}out
    };
    let mut history=coordinates(bundle.physical_direct_root());assert_eq!(history.len(),n/2+8);cont1133_assert_view(bundle.materialization(id).unwrap(),&history,&ctx,&registry);
    let dir=durable_test_dir(&format!("cont1207-rank-rolling-{mode}-{local}"));let file=if mode==0{dir}else{dir.with_extension("cfmd")};let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();let pinned=native.snapshot().unwrap();let pinned_history=history.clone();
    let edit=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,context:&SemanticContext,tx:u64,relation:SemanticId,remove:usize,insert:Option<usize>,history:&mut Vec<QualifiedProductCoordinate1133>|{
        let head=rt.snapshot().unwrap();let rev=head.revision_id();let old=coordinates(head.physical_direct_root());let leaf=head.physical_direct_root().relation(relation).unwrap();let removed=row(remove);let h=leaf.occurrence().iter_occurrence_handles_in_logical_order().find(|&h|leaf.row(h)==Some(removed.clone())).unwrap();
        take_rank_support_work1207();let start=std::time::Instant::now();let effect=rt.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation,removed:vec![(h,removed)],updated:vec![],created:insert.into_iter().map(row).collect()}]).unwrap();drop(head);
        let DurableRuntimeCommitOutcome::Committed(receipt)=rt.commit_source_issued_finite655(ClientTransactionId::new(u128::from(tx)),&effect).unwrap()else{panic!("commit")};let work=take_rank_support_work1207();assert_eq!(work.builds,0,"{work:?}");assert!(work.patches>0&&work.recounts<=4&&work.conditioned_classes<=12,"{work:?}");if local{assert!(work.rendered_classes<=4&&work.local_slice_rows1208<=16,"{work:?}");}
        let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};let head=rt.snapshot().unwrap();let new=coordinates(head.physical_direct_root());let removed=cont1133_surplus(&old,&new);let inserted=cont1133_surplus(&new,&old);
        for (negative,expected) in [(false,&inserted),(true,&removed)]{let mut seen=Vec::new();let present=delta.visit_product_ranges1128(id,negative,|range|{assert!(range.is_structural1134());for rank in 0..range.mass(){seen.push((range.qualified_coordinate_at1133(rank).unwrap(),range.row_at(rank).unwrap()));}});assert!(present||expected.is_empty());assert_eq!(&seen,expected);}
        for removed in removed{let at=history.iter().position(|v|v.1==removed.1).unwrap();history.remove(at);}history.extend(inserted);cont1133_assert_view(head.materialization(id).unwrap(),history,context,&registry);
        println!("CONT1207_RANK_EDIT local={local} mode={mode} tx={tx} ms={:.3} work={work:?}",start.elapsed().as_secs_f64()*1000.);
    };
    edit(&native,&ctx,base+20,r,0,Some(1),&mut history);
    let mut target=ctx.clone();target.schema=Schema::new(SchemaRevisionId::new(base+5));for relation in relations{target.schema.define_relation_with_column_ids(def(relation),vec![sid(base+6),sid(base+7)]).unwrap();}
    let duplicate=RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(r)),column:0,value:Value::I64(2),equivalence:eq};let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],relations.into_iter().map(|relation|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:relation,transform:if relation==r{RelExpr::Union{left:Box::new(RelExpr::Scan(r)),right:Box::new(duplicate.clone())}}else{RelExpr::Scan(relation)}})).collect());
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:ctx.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+8)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+9)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let mut attempts=0;let mut final_history=None;take_rank_support_work1207();DeferredPhysicalObservation413::test_scan_rows1188();let mut start=std::time::Instant::now();let mut census=cfmd_allocator::KernelAllocationCensus::snapshot();
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+30)),&ctx,&program,&complement,4,true,|attempt,candidate|{
        attempts+=1;let work=take_rank_support_work1207();let scan=DeferredPhysicalObservation413::test_scan_rows1188();let elapsed=start.elapsed().as_secs_f64()*1000.;let after=cfmd_allocator::KernelAllocationCensus::snapshot();if attempt>0{assert_eq!(work.builds,0,"{work:?}");assert!(work.patches>0&&work.recounts<=4&&work.conditioned_classes<=12,"{work:?}");if local{assert!(work.rendered_classes<=4&&work.local_slice_rows1208<=16,"{work:?}");}}
        let expected=coordinates(candidate.target.physical_direct_root());cont1133_assert_view(candidate.target.materialization(id).unwrap(),&expected,&target,&registry);final_history=Some(expected);
        println!("CONT1207_RANK_CAPTURE local={local} mode={mode} attempt={attempt} ms={elapsed:.3} scan_rows={scan} work={work:?} persistent_requested={} metadata_requested={} native_requested={}",after.persistent.requested_bytes-census.persistent.requested_bytes,after.metadata.requested_bytes-census.metadata.requested_bytes,after.native.requested_bytes-census.native.requested_bytes);
        if attempt==0{edit(&native,&ctx,base+31,s,4,None,&mut history);}else if attempt==1{edit(&native,&ctx,base+32,r,6,None,&mut history);}
        take_rank_support_work1207();DeferredPhysicalObservation413::test_scan_rows1188();start=std::time::Instant::now();census=cfmd_allocator::KernelAllocationCensus::snapshot();
    }).unwrap();assert_eq!(attempts,3);let mut history=final_history.unwrap();cont1133_assert_view(pinned.materialization(id).unwrap(),&pinned_history,&ctx,&registry);drop(pinned);drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);let check=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,history:&[QualifiedProductCoordinate1133]|{let head=rt.snapshot().unwrap();cont1133_assert_view(head.materialization(id).unwrap(),history,&target,&registry);};check(&cold,&history);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);check(&cold,&history);
    edit(&cold,&target,base+33,r,4,None,&mut history);check(&cold,&history);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("CONT1207_RANK_ROLLING_N4096 local={local} mode={mode} n={n} attempts={attempts} initial={initial_work:?} PASS");
}
#[test]
fn cont1229_rank_one_survivor_native(){cont1230_rank_one_survivor(false,false,false,false,false,false);}
#[test]
fn cont1230_rank_one_survivor_query(){cont1230_rank_one_survivor(true,false,false,false,false,false);}
#[test]
fn cont1231_compound_rank_one_survivor_query(){cont1230_rank_one_survivor(true,true,false,false,false,false);}
#[test]
fn cont1231_aggregate_query_forest_budget(){std::thread::Builder::new().stack_size(16*1024*1024).spawn(||cont1230_rank_one_survivor(true,true,true,false,false,false)).unwrap().join().unwrap();}
#[test]
fn cont1232_compound_anti_one_survivor_query(){cont1230_rank_one_survivor(true,true,false,true,false,false);}
#[test]
fn cont1232_nonidentical_query_forest_rolling(){cont1230_rank_one_survivor(true,true,false,true,true,false);}
#[test]
fn cont1233_compound_project_one_survivor_query(){cont1230_rank_one_survivor(true,true,false,false,false,true);}
fn cont1230_rank_one_survivor(direct:bool,compound:bool,reject:bool,anti:bool,nonidentical:bool,projection:bool){
    use crate::SourceIssuedFiniteRelationEdit657;
    use kernel_query::StructuralRoleKind1134;
    for mode in 0..if reject{1u64}else{3u64}{
        let base=2_299_000+mode*100+if reject{3000}else if projection{5000}else if anti{4000}else if compound{2000}else if direct{1000}else{0};let (mut ctx,registry,_,_,eq)=two_relation_context();ctx.schema=Schema::new(SchemaRevisionId::new(base));
        let lf=[2usize,97,149,149,139,13];let rf=[67usize,113,367,2801,3,7,7,17,883,3527];
        let x=lf.iter().map(|&n|n as u128).product::<u128>();let a=x*x;let b=rf.iter().map(|&n|n as u128).product::<u128>();assert!(b>u64::MAX as u128);assert_eq!(a,b+1);
        let lengths=lf.into_iter().chain(rf).chain([0]).collect::<Vec<_>>();let relations=(0..lengths.len()).map(|i|sid(base+1+i as u64)).collect::<Vec<_>>();let extra=*relations.last().unwrap();
        let hidden=|id|projection&&(id==relations[0]||id==relations[6]);
        let def=|id|{let width=if hidden(id){2}else{1};RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::I64);width],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;width]}}};
        let row=vec![Value::I64(7)];let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
        for (&relation,&n) in relations.iter().zip(&lengths){ctx.schema.define_relation(def(relation)).unwrap();let rows=if hidden(relation){(0..n).map(|i|vec![Value::I64(7),Value::I64((i%2) as i64)]).collect()}else{vec![row.clone();n]};model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store_with_arity(rows,if hidden(relation){2}else{1}).unwrap()).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
        let left_roles=relations[..6].iter().chain(&relations[..6]).copied().collect::<Vec<_>>();let right_roles=&relations[6..16];
        let product=|roles:&[SemanticId]|{let mut q=RelExpr::Scan(roles[0]);for &r in &roles[1..]{q=RelExpr::JoinEq{left:Box::new(q),right:Box::new(RelExpr::Scan(r)),left_column:0,right_column:0,equivalence:eq};}RelExpr::Project{input:Box::new(q),columns:vec![0]}};
        let right=RelExpr::Union{left:Box::new(product(right_roles)),right:Box::new(RelExpr::Scan(extra))};let query=RelExpr::Difference{left:Box::new(product(&left_roles)),right:Box::new(right)};
        let plan=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&query,&ctx).unwrap();assert!(plan.payload_projection.unwrap().structural.unwrap().roles.iter().any(|r|matches!(&r.kind,StructuralRoleKind1134::RankClass{..})));
        let id=MaterializationId::new(u128::from(base+50));let specs=[RuntimeMaterializationSpec{id,query:query.clone()}];
        let revision=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
        let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
        let last=left_roles.iter().enumerate().map(|(i,&r)|(i,bundle.physical_direct_root().relation(r).unwrap().occurrence().iter_occurrence_handles_in_logical_order().last().unwrap())).collect::<Vec<_>>();let one=vec![(last,row.clone())];
        cont1133_assert_view(bundle.materialization(id).unwrap(),&one,&ctx,&registry);
        let dir=durable_test_dir(&format!("cont1229-rank-one-{mode}"));let file=if mode==0{dir}else{dir.with_extension("cfmd")};let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
        let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();let pinned=native.snapshot().unwrap();
        let mut target=ctx.clone();target.schema=Schema::new(SchemaRevisionId::new(base+40));for &r in &relations{if r==extra{target.schema.define_relation_with_column_ids(def(r),vec![sid(base+80)]).unwrap();}else{target.schema.define_relation(def(r)).unwrap();}}
        let result=sid(base+90);let result_alias=sid(base+91);let mut rewrites=vec![kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:extra,transform:RelExpr::Scan(extra)})];
        if direct{target.schema.define_relation(def(result)).unwrap();let transform=if projection{
            let product2=|roles:&[SemanticId]|{let RelExpr::Project{input,..}=product(roles)else{unreachable!()};RelExpr::Project{input,columns:vec![0,1]}};
            let joined=RelExpr::Union{left:Box::new(product2(right_roles)),right:Box::new(product2(&left_roles))};
            let inner=RelExpr::Difference{left:Box::new(joined),right:Box::new(product2(right_roles))};
            let projected=RelExpr::Project{input:Box::new(inner),columns:vec![0]};
            RelExpr::Difference{left:Box::new(projected),right:Box::new(RelExpr::Union{left:Box::new(product(right_roles)),right:Box::new(RelExpr::Scan(extra))})}
         }else if anti{
            let blocked=RelExpr::AntiJoin{left:Box::new(product(&left_roles)),right:Box::new(RelExpr::Scan(extra)),left_column:0,right_column:0,equivalence:eq};
            let joined=RelExpr::Union{left:Box::new(product(right_roles)),right:Box::new(blocked)};
            let inner=RelExpr::Difference{left:Box::new(joined),right:Box::new(product(right_roles))};
            RelExpr::Difference{left:Box::new(inner),right:Box::new(product(right_roles))}
         }else if compound{
            let joined=RelExpr::Union{left:Box::new(product(right_roles)),right:Box::new(product(&left_roles))};
            let inner=RelExpr::Difference{left:Box::new(joined),right:Box::new(product(right_roles))};
            RelExpr::Difference{left:Box::new(inner),right:Box::new(RelExpr::Union{left:Box::new(product(right_roles)),right:Box::new(RelExpr::Scan(extra))})}
         }else{query.clone()};
        if compound{target.schema.define_relation(def(result_alias)).unwrap();rewrites.push(kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:result_alias,transform:if nonidentical{RelExpr::Project{input:Box::new(transform.clone()),columns:vec![0]}}else{transform.clone()}}));}
        if reject{let mut leaf=product(&left_roles);for n in 0..64u64{let rel=sid(base+100+n);target.schema.define_relation(def(rel)).unwrap();leaf=RelExpr::FilterEqConst{input:Box::new(leaf),column:0,value:Value::I64(7),equivalence:eq};let expression=RelExpr::Difference{left:Box::new(leaf.clone()),right:Box::new(product(right_roles))};rewrites.push(kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:rel,transform:expression}));}}
        rewrites.push(kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:result,transform}));}
        let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],rewrites);
        let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:ctx.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+60)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+61)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
        if reject{
            let before=native.snapshot().unwrap();let revision=before.revision_id();let err=native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+70)),&ctx,&program,&complement,5,true,|_,_|panic!("over-budget candidate reached capture")).unwrap_err();
            assert!(matches!(err,DurableRuntimeCommitError::SchemaAwareTransitionUnavailable{..}),"unexpected aggregate rejection {err:?}");
            let after=native.snapshot().unwrap();assert_eq!(after.revision_id(),revision);assert!(after.physical_direct_root().relation(result).is_none());cont1133_assert_view(after.materialization(id).unwrap(),&one,&ctx,&registry);
            drop(after);drop(before);drop(pinned);drop(native);let cold=cont1115_bootstrap_open(&file,mode);assert_eq!(cold.snapshot().unwrap().revision_id(),revision);drop(cold);cont1168_group_cleanup(&file,mode);
            println!("CONT1231_AGGREGATE_FOREST distinct_roots=65 duplicate_roots=1 aggregate_rejected=true source_unchanged=true cold=true PASS");return;
        }
        let mut attempts=0;native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+70)),&ctx,&program,&complement,5,true,|attempt,candidate|{
            attempts+=1;let expected=if attempt==1{&[][..]}else{one.as_slice()};cont1133_assert_view(candidate.target.materialization(id).unwrap(),expected,&target,&registry);
            if direct{for rel in [Some(result),compound.then_some(result_alias)].into_iter().flatten(){assert_eq!(candidate.target.physical_direct_root().relation(rel).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),expected.iter().map(|(_,r)|r.clone()).collect::<Vec<_>>());}}
            if attempt>=2{return;}
            let head=native.snapshot().unwrap();let rev=head.revision_id();let leaf=head.physical_direct_root().relation(extra).unwrap();let (removed,created)=if attempt==0{(vec![],vec![row.clone()])}else{(vec![(leaf.occurrence().iter_occurrence_handles_in_logical_order().next().unwrap(),row.clone())],vec![])};
            let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:extra,removed,updated:vec![],created}]).unwrap();drop(head);let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+71+attempt as u64)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};
            assert_eq!(delta.product_mass1128(id,attempt==0),Some(1));assert_eq!(delta.product_mass1128(id,attempt!=0),Some(0));let mut seen=Vec::new();assert!(delta.visit_product_ranges1128(id,attempt==0,|range|{for p in 0..range.mass(){seen.push((range.qualified_coordinate_at1133(p).unwrap(),range.row_at(p).unwrap()));}}));assert_eq!(seen,one);
        }).unwrap();assert_eq!(attempts,3);cont1133_assert_view(pinned.materialization(id).unwrap(),&one,&ctx,&registry);drop(pinned);drop(native);
        let cold=cont1115_bootstrap_open(&file,mode);let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();cont1133_assert_view(head.materialization(id).unwrap(),&one,&target,&registry);if direct{for rel in [Some(result),compound.then_some(result_alias)].into_iter().flatten(){assert_eq!(head.physical_direct_root().relation(rel).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),vec![row.clone()]);}}};verify(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);drop(cold);cont1168_group_cleanup(&file,mode);
        println!("CONT1230_RANK_ONE direct={direct} compound={compound} anti={anti} nonidentical={nonidentical} projection={projection} mode={mode} left_mass={a} right_mass={b} source_rows={} occurrences=1->0->1 attempts={attempts} PASS",lengths.iter().sum::<usize>());
    }
}
