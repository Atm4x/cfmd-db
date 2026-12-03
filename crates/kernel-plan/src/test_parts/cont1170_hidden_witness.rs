fn cont1170_witness_case(mode:u64,forced:Option<&std::path::Path>){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=2_170_000u64+mode*1000;
    let (mut ctx,registry,left,middle,_)=cont1143_fold_fixture(base);
    let right=sid(base+95);let mut def=ctx.schema.relation(left).unwrap().clone();def.id=right;ctx.schema.define_relation(def).unwrap();
    let RelationSemantics::Bag{column_equivalences}=&ctx.schema.relation(left).unwrap().semantics else{panic!("bag")};let eq=column_equivalences[3];let fold=sid(base+94);
    let scan=RelExpr::Scan;
    let join=|l,r,lc,rc,e|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:e};
    let project=|input,columns|RelExpr::Project{input:Box::new(input),columns};
    let distinct=|column|RelExpr::PromoteToBag(Box::new(RelExpr::Distinct{input:Box::new(project(join(join(scan(left),scan(middle),3,3,eq),scan(right),4,0,fold),vec![column])),column_equivalences:vec![fold]}));
    let tree=||join(join(scan(left),scan(middle),3,3,eq),scan(right),4,0,fold);
    let multi=|input,columns:Vec<usize>|RelExpr::PromoteToBag(Box::new(RelExpr::Distinct{column_equivalences:vec![fold;columns.len()],input:Box::new(project(input,columns))}));
    let cycle=||RelExpr::FilterEqColumns{input:Box::new(tree()),left_column:0,right_column:8,equivalence:fold};
    let union=|l,r|RelExpr::Union{left:Box::new(l),right:Box::new(r)};
    let diff=|l,r|RelExpr::Difference{left:Box::new(l),right:Box::new(r)};
    let combined=||union(scan(left),scan(middle));
    let composed=||multi(combined(),vec![0]);
    let zero=|input|project(input,vec![]);
    let absent=||RelExpr::FilterEqConst{input:Box::new(scan(right)),column:0,value:Value::Text("absent".into()),equivalence:fold};
    let queries=[distinct(0),project(join(distinct(0),scan(left),0,0,fold),vec![0,4]),distinct(4),distinct(8),union(distinct(0),distinct(8)),multi(tree(),vec![0,8]),multi(cycle(),vec![0]),multi(cycle(),vec![0,4,8]),
        composed(),multi(diff(combined(),scan(right)),vec![0]),multi(RelExpr::AntiJoin{left:Box::new(combined()),right:Box::new(scan(right)),left_column:0,right_column:0,equivalence:fold},vec![0]),multi(join(combined(),scan(right),0,0,fold),vec![0,4]),multi(union(composed(),distinct(8)),vec![0]),project(join(composed(),scan(left),0,0,fold),vec![0,1]),
        multi(scan(left),vec![]),multi(tree(),vec![]),multi(combined(),vec![]),multi(absent(),vec![]),
        zero(tree()),union(zero(scan(left)),zero(scan(right))),diff(zero(scan(left)),zero(scan(right))),
        diff(zero(tree()),zero(scan(right))),diff(zero(tree()),zero(absent())),multi(diff(zero(tree()),zero(scan(right))),vec![]),RelExpr::PromoteToBag(Box::new(scan(left))),RelExpr::PromoteToBag(Box::new(combined())),RelExpr::PromoteToBag(Box::new(RelExpr::PromoteToBag(Box::new(multi(tree(),vec![])))))];
    let ids=std::array::from_fn::<_,27,_>(|i|MaterializationId::new(u128::from(base+i as u64+1)));
    for (i,q) in queries.iter().enumerate(){q.typecheck(&ctx,&registry).unwrap();let spec=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(q,&ctx).unwrap().payload_projection.unwrap().structural.unwrap();
        if i<8{assert_eq!(spec.roles.iter().filter(|r|matches!(r.kind,kernel_query::StructuralRoleKind1134::WitnessSlice1170{..})).count(),if i==4{6}else{3});}
        if (5..18).contains(&i)||i==23 { assert!(spec.roles.iter().any(|r|matches!(&r.kind,kernel_query::StructuralRoleKind1134::WitnessSlice1170{cut,..} if matches!(cut.geometry,kernel_query::FirstWitnessGeometry1174::Reduction(_))))); }}
    let specs=ids.iter().zip(&queries).map(|(&id,q)|RuntimeMaterializationSpec{id,query:q.clone()}).collect::<Vec<_>>();
    let row=|text:&str,n:i64|vec![Value::Text(text.into()),Value::Bool(true),Value::Unit,Value::I64(n)];
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (id,rows) in [(left,vec![row("A",1),row("a",2),row("B",2),row("C",3),row("D",4)]),(middle,vec![row("x",2),row("y",1),row("z",2),row("X",2),row("c",3)]),(right,vec![row("X",9),row("x",8),row("Z",7)])]{
        model.relations.insert(id,rows.clone());physical.install(id,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(id,LayoutBinding::RECOVERY_ROW_STORE);
    }
    let expected=queries.each_ref().map(|q|q.evaluate(&model,&ctx,&registry).unwrap().into_rows());
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let mut history=queries.each_ref().map(|q|cont1144_coordinates(q,bundle.physical_direct_root(),&ctx,&registry));
    for i in 0..27{assert_eq!(expected[i],history[i].iter().map(|v|v.1.clone()).collect::<Vec<_>>());cont1133_assert_view(bundle.materialization(ids[i]).unwrap(),&history[i],&ctx,&registry);}
    assert_eq!(history[0].len(),2);assert_eq!(history[0][0].1,vec![Value::Text("a".into())]);
    let dir=durable_test_dir(&format!("cont1170-witness-{mode}"));let file=forced.map(std::path::Path::to_path_buf).unwrap_or_else(||if mode==0{dir}else{dir.with_extension("cfmd")});
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let commit=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,context:&SemanticContext,tx:u64,relation:SemanticId,removed:Vec<kernel_query::Row>,created:Vec<kernel_query::Row>,history:&mut [Vec<QualifiedProductCoordinate1133>;27]|{
        let head=runtime.snapshot().unwrap();let rev=head.revision_id();let old=queries.each_ref().map(|q|cont1144_coordinates(q,head.physical_direct_root(),context,&registry));
        let source=head.physical_direct_root().relation(relation).unwrap();let removed=removed.into_iter().map(|r|{let h=source.occurrence().iter_occurrence_handles_in_logical_order().find(|&h|source.row(h)==Some(r.clone())).unwrap();(h,r)}).collect();
        let effect=runtime.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation,removed,updated:vec![],created}]).unwrap();drop(head);
        let DurableRuntimeCommitOutcome::Committed(receipt)=runtime.commit_source_issued_finite655(ClientTransactionId::new(u128::from(tx)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};let head=runtime.snapshot().unwrap();
        for i in 0..27{
            let current=cont1144_coordinates(&queries[i],head.physical_direct_root(),context,&registry);
            let read=PinnedDirectRelationRead::bind(head.physical_direct_root(),head.revision_id()).unwrap();assert_eq!(current.iter().map(|v|v.1.clone()).collect::<Vec<_>>(),queries[i].evaluate(&read,context,&registry).unwrap().into_rows());
            let RelationSemantics::Bag{column_equivalences:eqs}=queries[i].typecheck(context,&registry).unwrap().semantics else{panic!("bag")};let key=|r:&kernel_query::Row|kernel_query::canonical_row_key(r,&eqs,context,&registry).unwrap();
            let surplus=|a:&[QualifiedProductCoordinate1133],b:&[QualifiedProductCoordinate1133]|{let mut counts=BTreeMap::new();for (_,r) in b{*counts.entry(key(r)).or_insert(0usize)+=1;}a.iter().filter(|(_,r)|{let n=counts.entry(key(r)).or_default();if *n>0{*n-=1;false}else{true}}).cloned().collect::<Vec<_>>()};
            let removed=surplus(&old[i],&current);let inserted=surplus(&current,&old[i]);
            for (negative,expected) in [(false,&inserted),(true,&removed)]{let mut seen=vec![];let present=delta.visit_product_ranges1128(ids[i],negative,|range|{for rank in 0..range.mass(){seen.push((range.qualified_coordinate_at1133(rank).unwrap(),range.row_at(rank).unwrap()));}});assert!(present||expected.is_empty());assert_eq!(&seen,expected);let mut weighted=vec![];delta.visit_weighted_rows(ids[i],negative,|mass,row|weighted.extend(std::iter::repeat_n(row.clone(),mass as usize)));assert_eq!(weighted,expected.iter().map(|v|v.1.clone()).collect::<Vec<_>>());}
            for v in removed{let at=history[i].iter().position(|r|key(&r.1)==key(&v.1)).unwrap();history[i].remove(at);}history[i].extend(inserted);cont1133_assert_view(head.materialization(ids[i]).unwrap(),&history[i],context,&registry);
        }
    };
    // The first witness for folded A changes, but the retained FIFO birth must not.
    let prior=history[0].clone();commit(&native,&ctx,base+10,right,vec![],vec![row("Y",6)],&mut history);assert_eq!(history[0],prior);
    commit(&native,&ctx,base+11,right,vec![],vec![row("C",5)],&mut history);assert_eq!(history[0].len(),3);
    commit(&native,&ctx,base+12,right,vec![row("X",9),row("x",8),row("Z",7)],vec![],&mut history);assert_eq!(history[0].len(),2);
    let mut target=ctx.clone();target.schema=Schema::new(SchemaRevisionId::new(base+5));
    for id in [left,middle,right]{target.schema.define_relation_with_column_ids(ctx.schema.relation(id).unwrap().clone(),(0..4).map(|c|sid(base+100+c)).collect()).unwrap();}
    let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],[left,middle,right].into_iter().map(|id|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:id,transform:if id==left{RelExpr::Union{left:Box::new(scan(id)),right:Box::new(scan(id))}}else{scan(id)}})).collect());
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:ctx.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+8)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+9)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let mut final_history=None;let mut attempts=0;
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+20)),&ctx,&program,&complement,4,true,|attempt,candidate|{
        attempts+=1;let expected=queries.each_ref().map(|q|cont1144_coordinates(q,candidate.target.physical_direct_root(),&target,&registry));for i in 0..27{cont1133_assert_view(candidate.target.materialization(ids[i]).unwrap(),&expected[i],&target,&registry);}if let Some(file)=forced{std::fs::write(file.with_extension("oracle-target1170"),format!("{expected:?}")).unwrap();}final_history=Some(expected);
        if attempt<2{commit(&native,&ctx,base+21+attempt as u64,right,vec![],vec![row(if attempt==0{"X"}else{"Z"},10+attempt as i64)],&mut history);if let Some(file)=forced{std::fs::write(file.with_extension("oracle-source1170"),format!("{history:?}")).unwrap();}}
    }).unwrap();assert_eq!(attempts,3);history=final_history.unwrap();
    drop(native);let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,history:&[Vec<QualifiedProductCoordinate1133>;27]|{let head=rt.snapshot().unwrap();for i in 0..27{cont1133_assert_view(head.materialization(ids[i]).unwrap(),&history[i],&target,&registry);}};
    let cold=cont1115_bootstrap_open(&file,mode);verify(&cold,&history);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold,&history);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("CONT1170_WITNESS mode={mode} attempts={attempts} PASS");
}
#[test]
fn cont1170_hidden_witness_migration_matrix(){for mode in 0..3{cont1170_witness_case(mode,None);}}
#[test]
#[cfg(target_os="linux")]
fn cont1170_witness_crash_worker(){let Some(file)=std::env::var_os("CFMD_WITNESS_WORKER1170")else{return;};let mode=std::env::var("CFMD_PRODUCT_MODE1127").unwrap().parse().unwrap();cont1170_witness_case(mode,Some(std::path::Path::new(&file)));panic!("missed migration fault");}
#[test]
#[cfg(target_os="linux")]
fn cont1170_hidden_witness_crash_matrix(){
    for mode in 0..3u64{for point in ["extent_reserved","extent_staged","before_prepare","after_prepare","after_commit"]{
        let base=2_170_000u64+mode*1000;let dir=durable_test_dir(&format!("cont1170-crash-{mode}-{point}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};let marker=dir.with_extension("kill1170");
        let mut child=std::process::Command::new(std::env::current_exe().unwrap()).arg("--exact").arg("tests::cont1170_witness_crash_worker").arg("--nocapture").env("CFMD_WITNESS_WORKER1170",&file).env("CFMD_PRODUCT_MODE1127",mode.to_string()).env("CFMD_NATIVE_MIGRATION_FAULT630",point).env("CFMD_NATIVE_MIGRATION_FAULT_ATTEMPT1107","2").env("CFMD_NATIVE_MIGRATION_MARKER630",&marker).spawn().unwrap();
        let until=std::time::Instant::now()+std::time::Duration::from_secs(60);while !marker.is_file(){if let Some(status)=child.try_wait().unwrap(){panic!("worker exited before {mode}/{point}: {status}");}if std::time::Instant::now()>=until{child.kill().unwrap();child.wait().unwrap();panic!("killpoint timeout");}std::thread::sleep(std::time::Duration::from_millis(5));}child.kill().unwrap();child.wait().unwrap();std::fs::remove_file(marker).unwrap();
        let migrated=point=="after_commit";let cold=cont1115_bootstrap_open(&file,mode);let head=cold.snapshot().unwrap();assert_eq!(head.revision_id(),RevisionId::new(base+5+u64::from(migrated)));let context=head.source_semantic_context460();let recovered=std::array::from_fn::<_,27,_>(|index|{let i=index as u64+1;let view=head.materialization(MaterializationId::new(u128::from(base+i))).unwrap();let RuntimeMaterializationState::DeferredPhysicalObservation(v)=view else{panic!("eager owner")};let coords=v.test_qualified_product_coordinates1133(100_000).unwrap();assert_eq!(view.output_value(context,cold.semantic_registry()).unwrap().into_rows(),coords.iter().map(|v|v.1.clone()).collect::<Vec<_>>());coords});
        assert_eq!(format!("{recovered:?}"),std::fs::read_to_string(file.with_extension(if migrated{"oracle-target1170"}else{"oracle-source1170"})).unwrap());assert!(head.root().violation_state().is_zero());drop(head);drop(cold);for ext in ["oracle-source1170","oracle-target1170"]{std::fs::remove_file(file.with_extension(ext)).unwrap();}if mode==0{std::fs::remove_dir_all(file).unwrap();}else{std::fs::remove_file(file).unwrap();}println!("CONT1170_WITNESS_CRASH mode={mode} point={point} PASS");
    }}
}

#[test]
fn cont1170_hidden_witness_runtime_n4096(){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=2_174_000u64;let (mut ctx,registry,left,middle,_)=cont1143_fold_fixture(base);let right=sid(base+95);let mut def=ctx.schema.relation(left).unwrap().clone();def.id=right;ctx.schema.define_relation(def).unwrap();
    let RelationSemantics::Bag{column_equivalences}=&ctx.schema.relation(left).unwrap().semantics else{panic!("bag")};let eq=column_equivalences[3];let fold=sid(base+94);
    let scan=RelExpr::Scan;let join=|l,r,lc,rc,e|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:e};
    let query=RelExpr::PromoteToBag(Box::new(RelExpr::Distinct{input:Box::new(RelExpr::Project{input:Box::new(join(join(scan(left),scan(middle),3,3,eq),scan(right),4,0,fold)),columns:vec![0]}),column_equivalences:vec![fold]}));
    let row=|text:&str,n:i64|vec![Value::Text(text.into()),Value::Bool(true),Value::Unit,Value::I64(n)];let id=MaterializationId::new(u128::from(base+1));
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (relation,rows) in [(left,(0..4096).map(|i|row(&format!("A{}",i%32),1)).collect::<Vec<_>>()),(middle,vec![row("X",1);4096]),(right,vec![row("x",2);4096])]{model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let start=std::time::Instant::now();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec{id,query}],&registry).unwrap();let build_ms=start.elapsed().as_secs_f64()*1000.;
    let root=bundle.physical_direct_root();let handles=[left,middle,right].map(|r|root.relation(r).unwrap().occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>());
    let mut history=(0..32).map(|i|(vec![(0,handles[0][i]),(1,handles[1][0]),(2,handles[2][0])],vec![Value::Text(format!("A{i}").into())])).collect::<Vec<QualifiedProductCoordinate1133>>();cont1133_assert_view(bundle.materialization(id).unwrap(),&history,&ctx,&registry);
    let file=durable_test_dir("cont1170-witness-n4096");let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let stats=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=runtime.snapshot().unwrap();let RuntimeMaterializationState::DeferredPhysicalObservation(v)=head.materialization(id).unwrap()else{panic!("eager owner")};v.test_join_runs1126().unwrap()};
    let before=stats(&native);assert_eq!(before.1,32);let head=native.snapshot().unwrap();let rev=head.revision_id();let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:left,removed:vec![],updated:vec![],created:vec![row("NEW",1)]}]).unwrap();drop(head);
    let start=std::time::Instant::now();let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+10)),&effect).unwrap()else{panic!("commit")};let commit_ms=start.elapsed().as_secs_f64()*1000.;let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};
    let head=native.snapshot().unwrap();let source=head.physical_direct_root().relation(left).unwrap();let inserted=source.occurrence().iter_occurrence_handles_in_logical_order().find(|&h|source.row(h)==Some(row("NEW",1))).unwrap();let expected=(vec![(0,inserted),(1,handles[1][0]),(2,handles[2][0])],vec![Value::Text("NEW".into())]);let mut signed=Vec::new();assert!(delta.visit_product_ranges1128(id,false,|range|{for rank in 0..range.mass(){signed.push((range.qualified_coordinate_at1133(rank).unwrap(),range.row_at(rank).unwrap()));}}));assert_eq!(signed,vec![expected.clone()]);assert_eq!(delta.product_mass1128(id,true),Some(0));history.push(expected);cont1133_assert_view(head.materialization(id).unwrap(),&history,&ctx,&registry);drop(head);drop(delta);
    let after=stats(&native);assert_eq!(after.1,33);let head=native.snapshot().unwrap();let rev=head.revision_id();let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:middle,removed:vec![(handles[1][0],row("X",1))],updated:vec![],created:vec![]}]).unwrap();drop(head);
    let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+11)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};assert_eq!(delta.product_mass1128(id,false),Some(0));assert_eq!(delta.product_mass1128(id,true),Some(0));drop(delta);
    drop(native);let cold=cont1115_bootstrap_open(&file,0);let head=cold.snapshot().unwrap();cont1133_assert_view(head.materialization(id).unwrap(),&history,&ctx,&registry);drop(head);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,0);let head=cold.snapshot().unwrap();cont1133_assert_view(head.materialization(id).unwrap(),&history,&ctx,&registry);drop(head);drop(cold);std::fs::remove_dir_all(file).unwrap();
    println!("CONT1170_WITNESS_RUNTIME input_join_mass={} build_ms={build_ms:.3} commit_ms={commit_ms:.3} before={before:?} after={after:?} PASS",4096u64.pow(3));
}

#[test]
fn cont1174_hidden_witness_selects_reduction_geometry(){
    let base=2_175_000u64;let (ctx,registry,left,right,_)=cont1143_fold_fixture(base);let RelationSemantics::Bag{column_equivalences}=&ctx.schema.relation(left).unwrap().semantics else{panic!("bag")};let eq=column_equivalences[3];let fold=sid(base+94);
    let scan=RelExpr::Scan;let join=|l,r,lc,rc,e|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:e};let tree=join(join(scan(left),scan(right),3,3,eq),scan(left),4,0,fold);let cyclic=RelExpr::FilterEqColumns{input:Box::new(tree),left_column:0,right_column:8,equivalence:fold};
    let distinct=|input,columns:Vec<usize>|RelExpr::PromoteToBag(Box::new(RelExpr::Distinct{column_equivalences:vec![fold;columns.len()],input:Box::new(RelExpr::Project{input:Box::new(input),columns})}));
    let queries=[distinct(cyclic,vec![0]),distinct(join(scan(left),scan(right),3,3,eq),vec![0,4])];
    for q in queries{q.typecheck(&ctx,&registry).unwrap();let graph=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&q,&ctx).unwrap().payload_projection.unwrap().structural.unwrap();assert!(graph.roles.iter().any(|r|matches!(&r.kind,kernel_query::StructuralRoleKind1134::WitnessSlice1170{cut,..} if matches!(cut.geometry,kernel_query::FirstWitnessGeometry1174::Reduction(_)))));}
}
