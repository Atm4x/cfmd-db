fn cont1171_group(input:RelExpr,group_columns:Vec<usize>,group_equivalences:Vec<SemanticId>,aggregate:kernel_query::AggregateSpec)->RelExpr{
    RelExpr::Group{input:Box::new(input),group_columns,group_equivalences,aggregate}
}
fn cont1171_promote(input:RelExpr)->RelExpr{RelExpr::PromoteToBag(Box::new(input))}
fn cont1171_row(key:i64,text:&str,value:f64)->kernel_query::Row{vec![Value::I64(key),Value::Text(text.into()),Value::F64Bits(value.to_bits())]}
fn cont1171_fixture(base:u64)->(SemanticContext,SemanticRegistry,[SemanticId;3],Vec<RelExpr>){
    let relations=[sid(base+10),sid(base+11),sid(base+12)];let eq=sid(base+1);let exact=sid(base+2);let fold=sid(base+3);let float=sid(base+4);
    let mut registry=SemanticRegistry::default();let mut environment=SemanticEnvironment::new(SemanticEnvId::new(base));
    for (id,module) in [(eq,EquivalenceModule::I64Exact),(exact,EquivalenceModule::TextExact),(fold,EquivalenceModule::TextAsciiCaseInsensitive),(float,EquivalenceModule::F64Bitwise)]{environment.pin_module(id,registry.install_equivalence(module));}
    let mut schema=Schema::new(SchemaRevisionId::new(base));
    for relation in relations{schema.define_relation(RelationDef{id:relation,columns:vec![TypeExpr::Scalar(ScalarType::I64),TypeExpr::Scalar(ScalarType::Text),TypeExpr::Scalar(ScalarType::F64)],semantics:RelationSemantics::Bag{column_equivalences:vec![eq,exact,float]}}).unwrap();}
    let context=SemanticContext{schema,environment};let [a,b,c]=relations;
    let join=|l,r,lc,rc,e|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:e};
    let union=|l,r|RelExpr::Union{left:Box::new(l),right:Box::new(r)};
    let scan=RelExpr::Scan;let tree=join(join(scan(a),scan(b),0,0,eq),scan(c),3,0,eq);
    let count=||kernel_query::AggregateSpec::Count{result_equivalence:eq};let sum=|value_column|kernel_query::AggregateSpec::ExactF64Sum{value_column,result_equivalence:float};
    let group=cont1171_group(tree.clone(),vec![1,7],vec![fold,fold],count());
    let distinct=RelExpr::Distinct{input:Box::new(RelExpr::Project{input:Box::new(tree.clone()),columns:vec![1]}),column_equivalences:vec![fold]};
    let empty=RelExpr::FilterEqConst{input:Box::new(tree.clone()),column:0,value:Value::I64(99),equivalence:eq};
    let cycle=RelExpr::FilterEqColumns{input:Box::new(tree.clone()),left_column:1,right_column:7,equivalence:fold};
    let anti=RelExpr::AntiJoin{left:Box::new(scan(a)),right:Box::new(scan(c)),left_column:1,right_column:1,equivalence:fold};
    let difference=RelExpr::Difference{left:Box::new(scan(a)),right:Box::new(scan(b))};
    let compound_difference=RelExpr::Difference{left:Box::new(union(scan(a),scan(c))),right:Box::new(scan(b))};
    let mut queries=vec![cont1171_promote(group.clone()),cont1171_promote(cont1171_group(union(tree.clone(),tree.clone()),vec![1,7],vec![fold,fold],sum(2))),
        cont1171_promote(cont1171_group(group.clone(),vec![0],vec![fold],count())),join(cont1171_promote(group),scan(c),0,1,fold),
        cont1171_promote(cont1171_group(distinct,vec![],vec![],count())),cont1171_promote(cont1171_group(empty.clone(),vec![],vec![],count())),
        cont1171_promote(cont1171_group(empty,vec![],vec![],sum(2))),cont1171_promote(cont1171_group(cycle.clone(),vec![1,7],vec![fold,fold],sum(5))),
        cont1171_promote(cont1171_group(anti,vec![1],vec![fold],count())),cont1171_promote(cont1171_group(difference,vec![1],vec![fold],sum(2))),
        cont1171_promote(cont1171_group(compound_difference.clone(),vec![1],vec![fold],sum(2))),
        cont1171_promote(cont1171_group(compound_difference.clone(),vec![0,1],vec![eq,fold],count()))];
    for i in [1,10,11]{let RelExpr::PromoteToBag(inner)=queries[i].clone() else {panic!("expected promote")}; queries.push(*inner);}
    let distinct_multi=|input,columns:Vec<usize>|RelExpr::Distinct{column_equivalences:vec![fold;columns.len()],input:Box::new(RelExpr::Project{input:Box::new(input),columns})};
    queries.extend([distinct_multi(tree.clone(),vec![1,7]),distinct_multi(cycle,vec![1,4,7]),distinct_multi(compound_difference,vec![1]),distinct_multi(union(tree.clone(),tree),vec![1,7])]);
    queries.push(cont1171_group(queries[15].clone(),vec![0],vec![fold],count()));
    let s1=queries[15].clone();let s2=queries[18].clone();let u=union(s1.clone(),s2.clone());
    queries.extend([u.clone(),RelExpr::Project{input:Box::new(u.clone()),columns:vec![0]},join(s1.clone(),s2.clone(),0,1,fold),
        RelExpr::Difference{left:Box::new(u.clone()),right:Box::new(s2.clone())},
        RelExpr::AntiJoin{left:Box::new(u.clone()),right:Box::new(scan(c)),left_column:0,right_column:1,equivalence:fold},
        RelExpr::FilterEqConst{input:Box::new(u.clone()),column:0,value:Value::Text("A".into()),equivalence:fold},
        cont1171_group(u,vec![0],vec![fold],count())]);
    let alias=distinct_multi(join(join(scan(b),scan(a),0,0,eq),scan(c),3,0,eq),vec![1,7]);
    let t=RelExpr::FilterEqConst{input:Box::new(alias.clone()),column:0,value:Value::Text("a".into()),equivalence:fold};
    let u=union(s1.clone(),alias);
    let d=RelExpr::Difference{left:Box::new(u.clone()),right:Box::new(t.clone())};
    let empty=RelExpr::FilterEqConst{input:Box::new(t),column:0,value:Value::Text("absent".into()),equivalence:fold};
    queries.extend([d.clone(),RelExpr::Difference{left:Box::new(d.clone()),right:Box::new(empty)},
        RelExpr::Project{input:Box::new(d.clone()),columns:vec![0]},cont1171_group(d,vec![0],vec![fold],count()),
        RelExpr::Difference{left:Box::new(u.clone()),right:Box::new(u)}]);
    for q in &queries{q.typecheck(&context,&registry).unwrap();assert!(kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(q,&context).is_some()||kernel_query::WorkloadSelectedObservationPlan::native_set_plan1173(q,&context).is_some(),"missing reduction {q:?}");}
    (context,registry,relations,queries)
}
fn cont1171_view(view:&RuntimeMaterializationState,expected:&[kernel_query::Row],context:&SemanticContext,registry:&SemanticRegistry,physical:bool){
    let RuntimeMaterializationState::DeferredPhysicalObservation(v)=view else{panic!("not native reduction")};
    if v.test_native_set1173(){let actual=view.output_value(context,registry).unwrap();assert!(matches!(actual,kernel_query::RelationValue::Set{..}));assert_eq!(actual.into_rows(),expected);return;}
    let coords=v.test_qualified_product_coordinates1133(100_000).unwrap();assert_eq!(coords.iter().map(|p|p.1.clone()).collect::<Vec<_>>(),expected);
    assert_eq!(view.output_value(context,registry).unwrap().into_rows(),expected);
    assert!(coords.iter().all(|(c,_)|if physical{c.len()==1&&c[0].0==3}else{c.is_empty()}));
}
fn cont1171_rows(queries:&[RelExpr],root:&crate::DirectRelationSetRoot,revision:RevisionId,ctx:&SemanticContext,registry:&SemanticRegistry)->Vec<Vec<kernel_query::Row>>{
    let source=PinnedDirectRelationRead::bind(root,revision).unwrap();queries.iter().map(|q|q.evaluate(&source,ctx,registry).unwrap().into_rows()).collect()
}
fn cont1171_case(mode:u64,forced:Option<&std::path::Path>){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=2_180_000+mode*1000;let (ctx,registry,relations,queries)=cont1171_fixture(base);let [a,b,c]=relations;
    let ids=(0..queries.len()).map(|i|MaterializationId::new(u128::from(base)+100+i as u128)).collect::<Vec<_>>();
    let specs=ids.iter().zip(&queries).map(|(&id,q)|RuntimeMaterializationSpec{id,query:q.clone()}).collect::<Vec<_>>();
    let row=cont1171_row;let inputs=[vec![row(1,"A",1.0e16),row(1,"a",1.),row(1,"a",-1.0e16),row(2,"Z",2.),row(3,"P",3.)],
        vec![row(1,"a",2.),row(1,"Z",4.),row(2,"z",-1.)],vec![row(1,"a",2.),row(1,"A",8.),row(1,"C",3.),row(2,"z",7.)]];
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (relation,rows) in relations.into_iter().zip(inputs){model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let expected=queries.iter().map(|q|q.evaluate(&model,&ctx,&registry).unwrap().into_rows()).collect::<Vec<_>>();
    assert!(!expected[27].is_empty());assert_eq!(expected[27],expected[28]);assert!(expected[31].is_empty());
    assert_eq!(expected[0][0],vec![Value::Text("A".into()),Value::Text("a".into()),Value::I64(12)]);
    assert_eq!(expected[1][0],vec![Value::Text("A".into()),Value::Text("a".into()),Value::F64Bits(8f64.to_bits())]);
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let mut bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    for i in 0..queries.len(){cont1171_view(bundle.materialization(ids[i]).unwrap(),&expected[i],&ctx,&registry,i==3);}
    let physical_image=bundle.durable_physical_checkpoint188().unwrap();
    let causal_image=bundle.durable_causal_checkpoint416(&physical_image,&registry).unwrap().unwrap();
    for i in 12..queries.len(){
        let mut forged=causal_image.clone();
        let entry=forged.images.iter_mut().find(|image|image.materialization==ids[i]).unwrap();
        *entry=kernel_durability::DurableCausalCheckpoint416::issue_factor_set_image1121(&physical_image,ids[i],&queries[i],&ctx,[0;32]).unwrap();
        assert!(forged.validate416(&physical_image,&bundle.durable_materialization_specs()).is_ok());
        assert!(bundle.import_causal_checkpoint416(&forged,&physical_image,&registry).is_err());
    }
    bundle.import_causal_checkpoint416(&causal_image,&physical_image,&registry).unwrap();
    let dir=durable_test_dir(&format!("cont1171-reduce-{mode}"));let file=forced.map(std::path::Path::to_path_buf).unwrap_or_else(||if mode==0{dir}else{dir.with_extension("cfmd")});
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let mut history=expected;
    let commit=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,ctx:&SemanticContext,tx:u64,relation:SemanticId,removed:Vec<kernel_query::Row>,created:Vec<kernel_query::Row>,history:&mut Vec<Vec<kernel_query::Row>>|{
        let head=rt.snapshot().unwrap();let rev=head.revision_id();let old=cont1171_rows(&queries,head.physical_direct_root(),rev,ctx,&registry);let source=head.physical_direct_root().relation(relation).unwrap();
        let removed=removed.into_iter().map(|r|{let handle=source.occurrence().iter_occurrence_handles_in_logical_order().find(|&h|source.row(h)==Some(r.clone())).unwrap();(handle,r)}).collect();
        let effect=rt.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation,removed,updated:vec![],created}]).unwrap();drop(head);
        let DurableRuntimeCommitOutcome::Committed(receipt)=rt.commit_source_issued_finite655(ClientTransactionId::new(u128::from(tx)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};let head=rt.snapshot().unwrap();
        let current=cont1171_rows(&queries,head.physical_direct_root(),head.revision_id(),ctx,&registry);
        for i in 0..queries.len(){
            let (eqs,is_set)=match queries[i].typecheck(ctx,&registry).unwrap().semantics{RelationSemantics::Bag{column_equivalences}=>(column_equivalences,false),RelationSemantics::Set{column_equivalences}=>(column_equivalences,true)};let key=|r:&kernel_query::Row|kernel_query::canonical_row_key(r,&eqs,ctx,&registry).unwrap();
            let surplus=|a:&[kernel_query::Row],b:&[kernel_query::Row]|{let mut counts=BTreeMap::new();for r in b{*counts.entry(key(r)).or_insert(0usize)+=1;}a.iter().filter(|r|{let n=counts.entry(key(r)).or_default();if *n>0{*n-=1;false}else{true}}).cloned().collect::<Vec<_>>()};
            let removed=surplus(&old[i],&current[i]);let inserted=surplus(&current[i],&old[i]);
            for (negative,expected) in [(false,&inserted),(true,&removed)]{let mut seen=vec![];let present=delta.visit_product_ranges1128(ids[i],negative,|range|{for rank in 0..range.mass(){let coords=range.qualified_coordinate_at1133(rank).unwrap();assert_eq!(coords.len(),usize::from(i==3));seen.push(range.row_at(rank).unwrap());}});if !is_set{assert!(present||expected.is_empty());assert_eq!(&seen,expected,"signed query {i}");}else{assert!(!present);}let mut weighted=vec![];delta.visit_weighted_rows(ids[i],negative,|mass,row|weighted.extend(std::iter::repeat_n(row.clone(),mass as usize)));assert_eq!(&weighted,expected);}
            if is_set{history[i]=current[i].clone();}else{for r in removed{let at=history[i].iter().position(|w|key(w)==key(&r)).unwrap();history[i].remove(at);}history[i].extend(inserted);}cont1171_view(head.materialization(ids[i]).unwrap(),&history[i],ctx,&registry,i==3);
        }
    };
    commit(&native,&ctx,base+20,a,vec![row(1,"A",1.0e16)],vec![row(1,"A",1.0e16)],&mut history);
    commit(&native,&ctx,base+21,b,vec![],vec![row(1,"C",-2.)],&mut history);
    commit(&native,&ctx,base+22,c,vec![row(1,"a",2.)],vec![row(3,"p",5.)],&mut history);
    let mut target=ctx.clone();target.schema=Schema::new(SchemaRevisionId::new(base+5));
    for id in relations{target.schema.define_relation_with_column_ids(ctx.schema.relation(id).unwrap().clone(),(0..3).map(|col|sid(base+200+col)).collect()).unwrap();}
    let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],relations.into_iter().map(|id|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:id,transform:if id==a{RelExpr::Union{left:Box::new(RelExpr::Scan(id)),right:Box::new(RelExpr::Scan(id))}}else{RelExpr::Scan(id)}})).collect());
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:ctx.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+8)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+9)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let mut final_history=None;let mut attempts=0;
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+30)),&ctx,&program,&complement,4,true,|attempt,candidate|{
        attempts+=1;let expected=cont1171_rows(&queries,candidate.target.physical_direct_root(),candidate.target.revision_id(),&target,&registry);
        for i in 0..queries.len(){cont1171_view(candidate.target.materialization(ids[i]).unwrap(),&expected[i],&target,&registry,i==3);}
        if let Some(file)=forced{std::fs::write(file.with_extension("oracle-target1171"),format!("{expected:?}")).unwrap();}final_history=Some(expected);
        if attempt<2{commit(&native,&ctx,base+31+attempt as u64,b,vec![],vec![row(2,"Z",(attempt+1) as f64)],&mut history);if let Some(file)=forced{std::fs::write(file.with_extension("oracle-source1171"),format!("{history:?}")).unwrap();}}
    }).unwrap();assert_eq!(attempts,3);history=final_history.unwrap();drop(native);
    let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();for i in 0..queries.len(){cont1171_view(head.materialization(ids[i]).unwrap(),&history[i],&target,&registry,i==3);}};
    let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("CONT1171_REDUCTION mode={mode} roots={} attempts={attempts} PASS",queries.len());
}
#[test]
fn cont1171_reduction_migration_matrix(){for mode in 0..3{cont1171_case(mode,None);}}
#[test]
#[cfg(target_os="linux")]
fn cont1171_reduction_crash_worker(){let Some(file)=std::env::var_os("CFMD_REDUCTION_WORKER1171")else{return;};let mode=std::env::var("CFMD_PRODUCT_MODE1127").unwrap().parse().unwrap();cont1171_case(mode,Some(std::path::Path::new(&file)));panic!("missed fault");}
#[test]
#[cfg(target_os="linux")]
fn cont1171_reduction_crash_matrix(){
    for mode in 0..3u64{for point in ["extent_reserved","extent_staged","before_prepare","after_prepare","after_commit"]{
        let base=2_180_000u64+mode*1000;let dir=durable_test_dir(&format!("cont1171-crash-{mode}-{point}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};let marker=dir.with_extension("kill1171");
        let mut child=std::process::Command::new(std::env::current_exe().unwrap()).arg("--exact").arg("tests::cont1171_reduction_crash_worker").arg("--nocapture").env("CFMD_REDUCTION_WORKER1171",&file).env("CFMD_PRODUCT_MODE1127",mode.to_string()).env("CFMD_NATIVE_MIGRATION_FAULT630",point).env("CFMD_NATIVE_MIGRATION_FAULT_ATTEMPT1107","2").env("CFMD_NATIVE_MIGRATION_MARKER630",&marker).spawn().unwrap();
        let until=std::time::Instant::now()+std::time::Duration::from_secs(60);while !marker.is_file(){if let Some(status)=child.try_wait().unwrap(){panic!("worker exited before {mode}/{point}: {status}");}if std::time::Instant::now()>=until{child.kill().unwrap();child.wait().unwrap();panic!("killpoint timeout");}std::thread::sleep(std::time::Duration::from_millis(5));}child.kill().unwrap();child.wait().unwrap();std::fs::remove_file(marker).unwrap();
        let migrated=point=="after_commit";let cold=cont1115_bootstrap_open(&file,mode);let head=cold.snapshot().unwrap();assert_eq!(head.revision_id(),RevisionId::new(base+5+u64::from(migrated)));let ctx=head.source_semantic_context460();let recovered=(0..32).map(|i|head.materialization(MaterializationId::new(u128::from(base)+100+i)).unwrap().output_value(ctx,cold.semantic_registry()).unwrap().into_rows()).collect::<Vec<_>>();
        assert_eq!(format!("{recovered:?}"),std::fs::read_to_string(file.with_extension(if migrated{"oracle-target1171"}else{"oracle-source1171"})).unwrap());assert!(head.root().violation_state().is_zero());drop(head);drop(cold);for ext in ["oracle-source1171","oracle-target1171"]{std::fs::remove_file(file.with_extension(ext)).unwrap();}if mode==0{std::fs::remove_dir_all(file).unwrap();}else{std::fs::remove_file(file).unwrap();}println!("CONT1171_REDUCTION_CRASH mode={mode} point={point} PASS");
    }}
}

#[test]
fn cont1171_reduction_runtime_n4096(){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=2_185_000;let (ctx,registry,relations,_)=cont1171_fixture(base);let [a,b,c]=relations;let eq=sid(base+1);let text=sid(base+2);let float=sid(base+4);
    let join=|l,r,lc,rc|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:eq};let scan=RelExpr::Scan;
    let tree=join(join(scan(a),scan(b),0,0),scan(c),3,0);
    let queries=[cont1171_promote(cont1171_group(tree.clone(),vec![1,7],vec![text,text],kernel_query::AggregateSpec::Count{result_equivalence:eq})),cont1171_promote(cont1171_group(tree,vec![1,7],vec![text,text],kernel_query::AggregateSpec::ExactF64Sum{value_column:2,result_equivalence:float}))];
    let ids=[MaterializationId::new(u128::from(base+100)),MaterializationId::new(u128::from(base+101))];let specs=ids.iter().zip(&queries).map(|(&id,q)|RuntimeMaterializationSpec{id,query:q.clone()}).collect::<Vec<_>>();
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (relation,rows) in [(a,(0..4096).map(|i|cont1171_row(1,&format!("A{}",i%32),[1e16,1.,-1e16,2.][(i/32)%4])).collect::<Vec<_>>()),(b,vec![cont1171_row(1,"B",0.);4096]),(c,(0..4096).map(|i|cont1171_row(1,if i%2==0{"C"}else{"D"},0.)).collect())]{model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let census=cfmd_allocator::KernelAllocationCensus::snapshot();let start=std::time::Instant::now();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();let build_ms=start.elapsed().as_secs_f64()*1000.;let after=cfmd_allocator::KernelAllocationCensus::snapshot();
    let oracle=|n:i64,measure:bool|(0..32).flat_map(move |i|["C","D"].into_iter().map(move |v|vec![Value::Text(format!("A{i}").into()),Value::Text(v.into()),if measure{Value::F64Bits(((96*n*2048) as f64).to_bits())}else{Value::I64(128*n*2048)}])).collect::<Vec<_>>();
    for i in 0..2{cont1171_view(bundle.materialization(ids[i]).unwrap(),&oracle(4096,i==1),&ctx,&registry,false);}
    let file=durable_test_dir("cont1171-reduction-n4096");let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let head=native.snapshot().unwrap();let original=[a,b,c].map(|r|head.physical_direct_root().relation(r).unwrap().occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>());let rev=head.revision_id();let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:b,removed:vec![],updated:vec![],created:vec![cont1171_row(1,"B",0.)]}]).unwrap();
    let start=std::time::Instant::now();let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+20)),&effect).unwrap()else{panic!("commit")};let commit_ms=start.elapsed().as_secs_f64()*1000.;let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};
    for i in 0..2{assert_eq!(delta.product_mass1128(ids[i],false),Some(64));assert_eq!(delta.product_mass1128(ids[i],true),Some(64));let mut added=Vec::new();delta.visit_weighted_rows(ids[i],false,|m,r|added.extend(std::iter::repeat_n(r.clone(),m as usize)));assert_eq!(added,oracle(4097,i==1));cont1171_view(head.materialization(ids[i]).unwrap(),&oracle(4096,i==1),&ctx,&registry,false);}
    drop(delta);drop(head);drop(native);let cold=cont1115_bootstrap_open(&file,0);let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();for i in 0..2{cont1171_view(head.materialization(ids[i]).unwrap(),&oracle(4097,i==1),&ctx,&registry,false);}for (i,r) in relations.into_iter().enumerate(){let actual=head.physical_direct_root().relation(r).unwrap().occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>();assert_eq!(actual.len(),4096+usize::from(i==1));assert_eq!(&actual[..4096],&original[i]);}};
    verify(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,0);verify(&cold);drop(cold);std::fs::remove_dir_all(file).unwrap();
    println!("CONT1171_REDUCTION_N4096 mass={} groups=64 build_ms={build_ms:.3} commit_ms={commit_ms:.3} native_requested={} PASS",4096u64.pow(3),after.native.requested_bytes-census.native.requested_bytes);
}

#[test]
fn cont1172_compound_rank_n4096(){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=2_187_000;let (ctx,registry,relations,all)=cont1171_fixture(base);let [a,b,c]=relations;
    let queries=[all[10].clone(),all[11].clone()];let ids=[MaterializationId::new(u128::from(base+100)),MaterializationId::new(u128::from(base+101))];
    let specs=ids.iter().zip(&queries).map(|(&id,q)|RuntimeMaterializationSpec{id,query:q.clone()}).collect::<Vec<_>>();
    let rows=(0..4096).map(|i|cont1171_row(1,&format!("A{}",i%32),1.)).collect::<Vec<_>>();
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for relation in relations{model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows.clone())).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let expected=queries.iter().map(|q|q.evaluate(&model,&ctx,&registry).unwrap().into_rows()).collect::<Vec<_>>();assert!(expected.iter().all(|v|v.len()==32));
    assert_eq!(expected[0][0],vec![Value::Text("A0".into()),Value::F64Bits(128f64.to_bits())]);assert_eq!(expected[1][0],vec![Value::I64(1),Value::Text("A0".into()),Value::I64(128)]);
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let census=cfmd_allocator::KernelAllocationCensus::snapshot();let start=std::time::Instant::now();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();let build_ms=start.elapsed().as_secs_f64()*1000.;let after=cfmd_allocator::KernelAllocationCensus::snapshot();
    for i in 0..2{cont1171_view(bundle.materialization(ids[i]).unwrap(),&expected[i],&ctx,&registry,false);}
    let file=durable_test_dir("cont1172-compound-rank-n4096");let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();let head=native.snapshot().unwrap();let rev=head.revision_id();
    let handles=[a,b,c].map(|r|head.physical_direct_root().relation(r).unwrap().occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>());
    let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:b,removed:vec![],updated:vec![],created:vec![rows[0].clone()]}]).unwrap();
    let start=std::time::Instant::now();let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+20)),&effect).unwrap()else{panic!("commit")};let commit_ms=start.elapsed().as_secs_f64()*1000.;let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};
    let current=native.snapshot().unwrap();let oracle=cont1171_rows(&queries,current.physical_direct_root(),current.revision_id(),&ctx,&registry);assert_eq!(oracle[0].last().unwrap(),&vec![Value::Text("A0".into()),Value::F64Bits(127f64.to_bits())]);assert_eq!(oracle[1].last().unwrap(),&vec![Value::I64(1),Value::Text("A0".into()),Value::I64(127)]);
    for i in 0..2{cont1171_view(head.materialization(ids[i]).unwrap(),&expected[i],&ctx,&registry,false);cont1171_view(current.materialization(ids[i]).unwrap(),&oracle[i],&ctx,&registry,false);assert_eq!(delta.product_mass1128(ids[i],false),Some(1));assert_eq!(delta.product_mass1128(ids[i],true),Some(1));for (negative,row) in [(true,&expected[i][0]),(false,oracle[i].last().unwrap())]{let mut actual=Vec::new();delta.visit_weighted_rows(ids[i],negative,|mass,value|actual.extend(std::iter::repeat_n(value.clone(),mass as usize)));assert_eq!(&actual,&vec![row.clone()]);}}
    drop(delta);drop(current);drop(head);drop(native);let cold=cont1115_bootstrap_open(&file,0);
    let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();for i in 0..2{cont1171_view(head.materialization(ids[i]).unwrap(),&oracle[i],&ctx,&registry,false);}for (i,r) in relations.into_iter().enumerate(){let actual=head.physical_direct_root().relation(r).unwrap().occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>();assert_eq!(actual.len(),4096+usize::from(i==1));assert_eq!(&actual[..4096],&handles[i]);}};
    verify(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,0);verify(&cold);drop(cold);std::fs::remove_dir_all(file).unwrap();
    println!("CONT1172_RANK_N4096 left_mass=8192 cancelled=4096 survivors=4096 groups=32 build_ms={build_ms:.3} commit_ms={commit_ms:.3} native_requested={} PASS",after.native.requested_bytes-census.native.requested_bytes);
}

#[test]
fn cont1174_quotient_runtime_n4096() {
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=2_189_000u64;
    let (ctx,registry,relations,_)=cont1171_fixture(base);
    let [a,b,c]=relations;
    let eq=sid(base+1);let fold=sid(base+3);
    let join=|l,r,lc,rc|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:eq};
    let tree=join(join(RelExpr::Scan(a),RelExpr::Scan(b),0,0),RelExpr::Scan(c),3,0);
    let distinct=RelExpr::Distinct{input:Box::new(RelExpr::Project{input:Box::new(tree.clone()),columns:vec![1,7]}),column_equivalences:vec![fold,fold]};
    let group=cont1171_group(RelExpr::Union{left:Box::new(tree.clone()),right:Box::new(tree)},vec![1,7],vec![fold,fold],kernel_query::AggregateSpec::Count{result_equivalence:eq});
    let queries=[distinct.clone(),cont1171_promote(distinct),group];
    let ids=[100u64,101,102].map(|i|MaterializationId::new(u128::from(base+i)));
    let specs=ids.iter().zip(&queries).map(|(&id,query)|RuntimeMaterializationSpec{id,query:query.clone()}).collect::<Vec<_>>();
    let rows_a=(0..4096).map(|i|cont1171_row(1,&format!("{}{}",if i<32{"A"}else{"a"},i%32),0.)).collect::<Vec<_>>();
    let rows_b=vec![cont1171_row(1,"B",0.);4096];let rows_c=(0..4096).map(|i|cont1171_row(1,if i%2==0{"C"}else{"D"},0.)).collect::<Vec<_>>();
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (relation,rows) in relations.into_iter().zip([rows_a.clone(),rows_b,rows_c]){model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let start=std::time::Instant::now();let census=cfmd_allocator::KernelAllocationCensus::snapshot();
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let build_ms=start.elapsed().as_secs_f64()*1000.;let after=cfmd_allocator::KernelAllocationCensus::snapshot();
    let row=|i:usize,upper:bool,j:usize|vec![Value::Text(format!("{}{}",if upper{"A"}else{"a"},i).into()),Value::Text(if j==0{"C".into()}else{"D".into()})];
    let initial=(0..32).flat_map(|i|(0..2).map(move|j|row(i,true,j))).collect::<Vec<_>>();
    let mut current=(1..32).flat_map(|i|(0..2).map(move|j|row(i,true,j))).collect::<Vec<_>>();
    current.extend((0..2).map(|j|row(0,false,j)));current.extend((0..2).map(|j|row(32,true,j)));
    let mut historical=initial.clone();historical.extend((0..2).map(|j|row(32,true,j)));
    let group_rows=|values:&[kernel_query::Row],changed:bool|values.iter().map(|r|{let mut result=r.clone();let Value::Text(ref name)=r[0]else{panic!("text")};let count=if changed&&name.as_ref()=="a0"{127}else if changed&&name.as_ref()=="A32"{1}else{128};result.push(Value::I64(2*count*4096*2048));result}).collect::<Vec<_>>();
    cont1171_view(bundle.materialization(ids[0]).unwrap(),&initial,&ctx,&registry,false);
    cont1171_view(bundle.materialization(ids[2]).unwrap(),&group_rows(&initial,false),&ctx,&registry,false);
    let file=durable_test_dir("cont1174-quotient-n4096");let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let old=native.snapshot().unwrap();let handles=relations.map(|r|old.physical_direct_root().relation(r).unwrap().occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>());
    let coordinates=|view:&RuntimeMaterializationState|{let RuntimeMaterializationState::DeferredPhysicalObservation(owner)=view else{panic!("owner")};owner.test_qualified_product_coordinates1133(1000).unwrap()};
    let mut expected=initial.iter().enumerate().map(|(i,r)|(vec![(0,handles[0][i/2]),(1,handles[1][0]),(2,handles[2][i%2])],r.clone())).collect::<Vec<_>>();
    assert_eq!(coordinates(old.materialization(ids[1]).unwrap()),expected);
    let rev=old.revision_id();let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:a,removed:vec![(handles[0][0],rows_a[0].clone())],updated:vec![],created:vec![cont1171_row(1,"A32",0.)]}]).unwrap();
    let start=std::time::Instant::now();let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+20)),&effect).unwrap()else{panic!("commit")};let commit_ms=start.elapsed().as_secs_f64()*1000.;let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};
    let head=native.snapshot().unwrap();let actual=head.physical_direct_root().relation(a).unwrap().occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>();assert_eq!(&actual[..4095],&handles[0][1..]);let new_handle=actual[4095];
    expected.extend((0..2).map(|j|(vec![(0,new_handle),(1,handles[1][0]),(2,handles[2][j])],row(32,true,j))));
    assert_eq!(coordinates(head.materialization(ids[1]).unwrap()),expected);
    assert_eq!(head.materialization(ids[1]).unwrap().output_value(&ctx,&registry).unwrap().into_rows(),historical);
    cont1171_view(head.materialization(ids[0]).unwrap(),&current,&ctx,&registry,false);cont1171_view(head.materialization(ids[2]).unwrap(),&group_rows(&current,true),&ctx,&registry,false);
    cont1171_view(old.materialization(ids[0]).unwrap(),&initial,&ctx,&registry,false);
    for (i,id) in ids.into_iter().enumerate(){let mut inserted=Vec::new();let mut removed=Vec::new();delta.visit_weighted_rows(id,false,|mass,row|inserted.extend(std::iter::repeat_n(row.clone(),mass as usize)));delta.visit_weighted_rows(id,true,|mass,row|removed.extend(std::iter::repeat_n(row.clone(),mass as usize)));if i<2{assert!(removed.is_empty());assert_eq!(inserted,&current[current.len()-2..]);}else{assert_eq!(removed,group_rows(&initial[..2],false));assert_eq!(inserted,group_rows(&current[current.len()-4..],true));}}
    drop(delta);drop(head);drop(old);drop(native);
    let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();cont1171_view(head.materialization(ids[0]).unwrap(),&current,&ctx,&registry,false);cont1171_view(head.materialization(ids[2]).unwrap(),&group_rows(&current,true),&ctx,&registry,false);assert_eq!(coordinates(head.materialization(ids[1]).unwrap()),expected);let actual=head.physical_direct_root().relation(a).unwrap().occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>();assert_eq!(&actual[..4095],&handles[0][1..]);assert_eq!(actual[4095],new_handle);};
    let cold=cont1115_bootstrap_open(&file,0);verify(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,0);verify(&cold);drop(cold);std::fs::remove_dir_all(file).unwrap();
    println!("CONT1174_QUOTIENT_N4096 mass={} direct_set=64->66 historical_witness=64->66 build_ms={build_ms:.3} commit_ms={commit_ms:.3} native_requested={} PASS",4096u64.pow(3),after.native.requested_bytes-census.native.requested_bytes);
}

#[test]
fn cont1176_set_algebra_runtime_n4096(){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=2_190_000u64;let (ctx,registry,relations,_)=cont1171_fixture(base);let [a,b,c]=relations;
    let eq=sid(base+1);let fold=sid(base+3);
    let join=|l,r,lc,rc|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:eq};
    let tree=join(join(RelExpr::Scan(a),RelExpr::Scan(b),0,0),RelExpr::Scan(c),3,0);
    let s=RelExpr::Distinct{input:Box::new(RelExpr::Project{input:Box::new(tree),columns:vec![1,7]}),column_equivalences:vec![fold,fold]};
    let t=RelExpr::FilterEqConst{input:Box::new(s.clone()),column:1,value:Value::Text("c".into()),equivalence:fold};
    let u=RelExpr::Union{left:Box::new(t.clone()),right:Box::new(s)};
    let queries=[u.clone(),RelExpr::Project{input:Box::new(u.clone()),columns:vec![0]},RelExpr::Difference{left:Box::new(u.clone()),right:Box::new(t)},cont1171_group(u,vec![0],vec![fold],kernel_query::AggregateSpec::Count{result_equivalence:eq})];
    for q in &queries{q.typecheck(&ctx,&registry).unwrap();assert!(kernel_query::WorkloadSelectedObservationPlan::native_set_plan1173(q,&ctx).is_some());assert!(kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(q,&ctx).is_none());}
    let ids=[100u64,101,102,103].map(|i|MaterializationId::new(u128::from(base+i)));
    let specs=ids.iter().zip(&queries).map(|(&id,query)|RuntimeMaterializationSpec{id,query:query.clone()}).collect::<Vec<_>>();
    let rows_a=(0..4096).map(|i|cont1171_row(1,&format!("{}{}",if i<32{"A"}else{"a"},i%32),0.)).collect::<Vec<_>>();
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (relation,rows) in relations.into_iter().zip([rows_a.clone(),vec![cont1171_row(1,"B",0.);4096],(0..4096).map(|i|cont1171_row(1,if i%2==0{"C"}else{"D"},0.)).collect()]){
        model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);
    }
    let expected=|changed:bool|{
        let mut names=(usize::from(changed)..32).map(|i|Value::Text(format!("A{i}").into())).collect::<Vec<_>>();
        if changed{names.extend([Value::Text("a0".into()),Value::Text("A32".into())]);}
        let c=names.iter().map(|n|vec![n.clone(),Value::Text("C".into())]).collect::<Vec<_>>();
        let d=names.iter().map(|n|vec![n.clone(),Value::Text("D".into())]).collect::<Vec<_>>();
        [c.into_iter().chain(d.clone()).collect::<Vec<_>>(),names.iter().map(|n|vec![n.clone()]).collect(),d,names.iter().map(|n|vec![n.clone(),Value::I64(2)]).collect()]
    };
    let initial=expected(false);let next=expected(true);
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let census=cfmd_allocator::KernelAllocationCensus::snapshot();let begin=std::time::Instant::now();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let build_ms=begin.elapsed().as_secs_f64()*1000.;let after=cfmd_allocator::KernelAllocationCensus::snapshot();
    for i in 0..4{cont1171_view(bundle.materialization(ids[i]).unwrap(),&initial[i],&ctx,&registry,false);}
    let file=durable_test_dir("cont1176-set-algebra-n4096");let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let old=native.snapshot().unwrap();let handles=old.physical_direct_root().relation(a).unwrap().occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>();
    let rev=old.revision_id();let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:a,removed:vec![(handles[0],rows_a[0].clone())],updated:vec![],created:vec![cont1171_row(1,"A32",0.)]}]).unwrap();
    let begin=std::time::Instant::now();let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+20)),&effect).unwrap()else{panic!("commit")};let commit_ms=begin.elapsed().as_secs_f64()*1000.;let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};
    let head=native.snapshot().unwrap();let mut reused=(0,0,0);
    for i in 0..4{
        let RuntimeMaterializationState::DeferredPhysicalObservation(old_view)=old.materialization(ids[i]).unwrap() else{panic!("old owner")};
        let RuntimeMaterializationState::DeferredPhysicalObservation(new_view)=head.materialization(ids[i]).unwrap() else{panic!("new owner")};
        let (shared,total,derived)=new_view.test_native_set_reuse1176(old_view);assert!(shared>0&&shared<total);reused.0+=shared;reused.1+=total;reused.2+=derived;
        cont1171_view(head.materialization(ids[i]).unwrap(),&next[i],&ctx,&registry,false);cont1171_view(old.materialization(ids[i]).unwrap(),&initial[i],&ctx,&registry,false);
        let mut inserted=Vec::new();let mut removed=Vec::new();delta.visit_weighted_rows(ids[i],false,|mass,row|inserted.extend(std::iter::repeat_n(row.clone(),mass as usize)));delta.visit_weighted_rows(ids[i],true,|mass,row|removed.extend(std::iter::repeat_n(row.clone(),mass as usize)));
        assert!(removed.is_empty());assert_eq!(inserted,next[i].iter().filter(|row|row[0]==Value::Text("A32".into())).cloned().collect::<Vec<_>>());
    }
    drop(delta);drop(head);drop(old);drop(native);
    let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();for i in 0..4{cont1171_view(head.materialization(ids[i]).unwrap(),&next[i],&ctx,&registry,false);}};
    let cold=cont1115_bootstrap_open(&file,0);verify(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,0);verify(&cold);drop(cold);std::fs::remove_dir_all(file).unwrap();
    println!("CONT1176_SET_ALGEBRA_N4096 input_join_mass={} union=64->66 project=32->33 difference=32->33 group=32->33 build_ms={build_ms:.3} commit_ms={commit_ms:.3} native_requested={} native_live_delta={} shared_scans={}/{} shared_derived={} PASS",4096u64.pow(3),after.native.requested_bytes-census.native.requested_bytes,after.native.live_bytes.saturating_sub(census.native.live_bytes),reused.0,reused.1,reused.2);
}

fn cont1177_physical_set_fixture(base:u64)->(SemanticContext,SemanticRegistry,[SemanticId;3],Vec<RelExpr>){
    let (mut ctx,registry,relations,_)=cont1171_fixture(base);
    let [a,b,c]=relations;let eq=sid(base+1);let fold=sid(base+3);let float=sid(base+4);
    let mut schema=Schema::new(ctx.schema.revision);
    for id in relations{
        let mut def=ctx.schema.relation(id).unwrap().clone();
        def.semantics=if id==c{RelationSemantics::Bag{column_equivalences:vec![eq,fold,float]}}else{RelationSemantics::Set{column_equivalences:vec![eq,fold,float]}};
        schema.define_relation(def).unwrap();
    }
    ctx.schema=schema;
    let scan=RelExpr::Scan;
    let proj=|input,columns|RelExpr::Project{input:Box::new(input),columns};
    let union=|l,r|RelExpr::Union{left:Box::new(l),right:Box::new(r)};
    let diff=|l,r|RelExpr::Difference{left:Box::new(l),right:Box::new(r)};
    let join=|l,r,lc,rc,e|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:e};
    let anti=|l,r|RelExpr::AntiJoin{left:Box::new(l),right:Box::new(r),left_column:0,right_column:0,equivalence:eq};
    let filter=|input,text:&str|RelExpr::FilterEqConst{input:Box::new(input),column:1,value:Value::Text(text.into()),equivalence:fold};
    let u=union(scan(a),scan(b));let d=diff(u.clone(),scan(b));let p=proj(u.clone(),vec![1]);let j=join(scan(a),scan(b),1,1,fold);
    let queries=vec![scan(a),filter(scan(a),"a"),proj(scan(a),vec![1]),u.clone(),d.clone(),diff(u.clone(),u.clone()),j.clone(),anti(scan(a),scan(c)),
        cont1171_group(p.clone(),vec![0],vec![fold],kernel_query::AggregateSpec::Count{result_equivalence:eq}),
        cont1171_group(scan(a),vec![1],vec![fold],kernel_query::AggregateSpec::Count{result_equivalence:eq}),
        cont1171_promote(scan(a)),cont1171_promote(filter(scan(a),"a")),cont1171_promote(p),cont1171_promote(d),cont1171_promote(j),
        join(scan(a),scan(c),0,0,eq),join(scan(c),scan(b),1,1,fold),
        cont1171_promote(proj(union(scan(a),scan(b)),vec![1,0])),
        proj(scan(a),vec![]),diff(proj(scan(a),vec![]),proj(scan(b),vec![])),cont1171_promote(proj(scan(a),vec![])),
        cont1171_promote(RelExpr::Distinct{input:Box::new(scan(c)),column_equivalences:vec![eq,fold,float]})];
    for (i,q) in queries.iter().enumerate(){let ty=q.typecheck(&ctx,&registry).unwrap();if i<2{assert!(kernel_query::WorkloadSelectedObservationPlan::native_set_plan1173(q,&ctx).is_none());}else if matches!(ty.semantics,RelationSemantics::Set{..}){assert!(kernel_query::WorkloadSelectedObservationPlan::native_set_plan1173(q,&ctx).is_some(),"set query {i}: {q:?}");}else{assert!(kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(q,&ctx).is_some(),"bag query {i}: {q:?}");}}
    (ctx,registry,relations,queries)
}

fn cont1177_physical_set_case(mode:u64,forced:Option<&std::path::Path>){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=2_197_000+mode*1000;let (ctx,registry,relations,queries)=cont1177_physical_set_fixture(base);let [a,b,c]=relations;
    let ids=(0..queries.len()).map(|i|MaterializationId::new(u128::from(base)+100+i as u128)).collect::<Vec<_>>();
    let specs=ids.iter().zip(&queries).map(|(&id,q)|RuntimeMaterializationSpec{id,query:q.clone()}).collect::<Vec<_>>();
    let row=cont1171_row;
    let inputs=[vec![row(1,"A",1.),row(2,"a",2.),row(3,"P",3.)],vec![row(1,"a",1.),row(2,"Z",4.),row(4,"q",5.)],vec![row(1,"a",2.),row(1,"A",2.),row(2,"z",7.)]];
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (relation,rows) in relations.into_iter().zip(inputs){model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let mut history=queries.iter().map(|q|q.evaluate(&model,&ctx,&registry).unwrap().into_rows()).collect::<Vec<_>>();
    assert_eq!(history[2],vec![vec![Value::Text("A".into())],vec![Value::Text("P".into())]]);assert_eq!(history[4],vec![row(2,"a",2.),row(3,"P",3.)]);assert!(history[5].is_empty());
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let mut bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    for (i,id) in ids.iter().enumerate(){let view=bundle.materialization(*id).unwrap();assert_eq!(view.output_value(&ctx,&registry).unwrap().into_rows(),history[i],"initial {i}");let RuntimeMaterializationState::DeferredPhysicalObservation(v)=view else{panic!("non-native {i}")};if (2..10).contains(&i)||[18,19].contains(&i){assert!(v.test_native_set1173());}if i>=10&&![18,19].contains(&i){let coords=v.test_qualified_product_coordinates1133(1000).unwrap();assert_eq!(coords.iter().map(|p|p.1.clone()).collect::<Vec<_>>(),history[i]);if [10,11,14,15,16,21].contains(&i){assert_eq!(coords,cont1144_coordinates(&queries[i],bundle.physical_direct_root(),&ctx,&registry),"physical B1 {i}");}else{assert!(coords.iter().all(|(c,_)|c.is_empty()));}}}
    let physical_image=bundle.durable_physical_checkpoint188().unwrap();let causal=bundle.durable_causal_checkpoint416(&physical_image,&registry).unwrap().unwrap();let durable_specs=bundle.durable_materialization_specs();
    assert!(causal.certify_required_coverage416(&physical_image,&durable_specs,&ctx).is_ok());assert!(causal.images.iter().all(|image|image.materialization!=ids[0]&&image.materialization!=ids[1]));
    for i in [0,1,10,14,15]{assert!(kernel_durability::DurableCausalCheckpoint416::issue_factor_set_image1121(&physical_image,ids[i],&queries[i],&ctx,[0;32]).is_err());}
    for i in 2..10{let mut forged=causal.clone();*forged.images.iter_mut().find(|image|image.materialization==ids[i]).unwrap()=kernel_durability::DurableCausalCheckpoint416::issue_factor_set_image1121(&physical_image,ids[i],&queries[i],&ctx,[0;32]).unwrap();assert!(forged.certify_required_coverage416(&physical_image,&durable_specs,&ctx).is_ok());assert!(bundle.import_causal_checkpoint416(&forged,&physical_image,&registry).is_err());}
    let mut wrong_ctx=ctx.clone();wrong_ctx.schema=Schema::new(ctx.schema.revision);
    for id in relations{let mut def=ctx.schema.relation(id).unwrap().clone();if let RelationSemantics::Set{column_equivalences}=def.semantics{def.semantics=RelationSemantics::Bag{column_equivalences};}wrong_ctx.schema.define_relation(def).unwrap();}
    let mut single=causal.clone();single.images.retain(|image|image.materialization==ids[2]);let spec=durable_specs.iter().find(|spec|spec.id==ids[2]).unwrap().clone();
    assert!(single.validate416(&physical_image,std::slice::from_ref(&spec)).is_ok());
    assert!(single.validate_typed1177(&physical_image,std::slice::from_ref(&spec),&ctx).is_ok());
    assert!(single.validate_typed1177(&physical_image,std::slice::from_ref(&spec),&wrong_ctx).is_err());
    bundle.import_causal_checkpoint416(&causal,&physical_image,&registry).unwrap();
    let dir=durable_test_dir(&format!("cont1177-set-{mode}"));let file=forced.map(std::path::Path::to_path_buf).unwrap_or_else(||if mode==0{dir}else{dir.with_extension("cfmd")});
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let pinned=native.snapshot().unwrap();let pinned_values=history.clone();
    let commit=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,context:&SemanticContext,tx:u64,relation:SemanticId,removed:Vec<kernel_query::Row>,created:Vec<kernel_query::Row>,history:&mut Vec<Vec<kernel_query::Row>>|{
        let head=rt.snapshot().unwrap();let rev=head.revision_id();let old=cont1171_rows(&queries,head.physical_direct_root(),rev,context,&registry);let source=head.physical_direct_root().relation(relation).unwrap();
        let removed=removed.into_iter().map(|r|{let h=source.occurrence().iter_occurrence_handles_in_logical_order().find(|&h|source.row(h)==Some(r.clone())).unwrap();(h,r)}).collect();
        let effect=rt.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation,removed,updated:vec![],created}]).unwrap();drop(head);
        let DurableRuntimeCommitOutcome::Committed(receipt)=rt.commit_source_issued_finite655(ClientTransactionId::new(u128::from(tx)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};let head=rt.snapshot().unwrap();
        let current=cont1171_rows(&queries,head.physical_direct_root(),head.revision_id(),context,&registry);
        for (i,q) in queries.iter().enumerate(){let (eqs,is_set)=match q.typecheck(context,&registry).unwrap().semantics{RelationSemantics::Bag{column_equivalences}=>(column_equivalences,false),RelationSemantics::Set{column_equivalences}=>(column_equivalences,true)};let key=|r:&kernel_query::Row|kernel_query::canonical_row_key(r,&eqs,context,&registry).unwrap();
            let surplus=|a:&[kernel_query::Row],b:&[kernel_query::Row]|{let mut counts=BTreeMap::new();for r in b{*counts.entry(key(r)).or_insert(0usize)+=1;}a.iter().filter(|r|{let n=counts.entry(key(r)).or_default();if *n>0{*n-=1;false}else{true}}).cloned().collect::<Vec<_>>()};
            let removed=surplus(&old[i],&current[i]);let inserted=surplus(&current[i],&old[i]);
            for (negative,expect) in [(false,&inserted),(true,&removed)]{let mut weighted=vec![];delta.visit_weighted_rows(ids[i],negative,|mass,row|weighted.extend(std::iter::repeat_n(row.clone(),mass as usize)));assert_eq!(&weighted,expect,"delta {i} neg={negative}");}
            if is_set{history[i]=current[i].clone();}else{for r in removed{let at=history[i].iter().position(|w|key(w)==key(&r)).unwrap();history[i].remove(at);}history[i].extend(inserted);}
            assert_eq!(head.materialization(ids[i]).unwrap().output_value(context,&registry).unwrap().into_rows(),history[i],"current {i}");
        }
    };
    commit(&native,&ctx,base+20,a,vec![row(1,"A",1.)],vec![row(1,"a",1.)],&mut history);
    commit(&native,&ctx,base+21,b,vec![row(1,"a",1.)],vec![row(3,"p",3.)],&mut history);
    commit(&native,&ctx,base+22,c,vec![],vec![row(4,"Q",1.)],&mut history);
    for (i,id) in ids.iter().enumerate(){assert_eq!(pinned.materialization(*id).unwrap().output_value(&ctx,&registry).unwrap().into_rows(),pinned_values[i]);}
    let mut target=ctx.clone();target.schema=Schema::new(SchemaRevisionId::new(base+5));
    for id in relations{target.schema.define_relation_with_column_ids(ctx.schema.relation(id).unwrap().clone(),(0..3).map(|col|sid(base+200+col)).collect()).unwrap();}
    let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],relations.into_iter().map(|id|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:id,transform:if id==a{RelExpr::Union{left:Box::new(RelExpr::Scan(id)),right:Box::new(RelExpr::Scan(id))}}else{RelExpr::Scan(id)}})).collect());
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:ctx.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+8)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+9)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let mut final_history=None;let mut attempts=0;
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+30)),&ctx,&program,&complement,4,true,|attempt,candidate|{
        attempts+=1;let expected=cont1171_rows(&queries,candidate.target.physical_direct_root(),candidate.target.revision_id(),&target,&registry);
        for (i,id) in ids.iter().enumerate(){let v=candidate.target.materialization(*id).unwrap();assert_eq!(v.output_value(&target,&registry).unwrap().into_rows(),expected[i],"candidate {i}");if [10,11,14,15,16,21].contains(&i){let RuntimeMaterializationState::DeferredPhysicalObservation(v)=v else{panic!("target native {i}")};assert_eq!(v.test_qualified_product_coordinates1133(1000).unwrap(),cont1144_coordinates(&queries[i],candidate.target.physical_direct_root(),&target,&registry));}}
        if let Some(file)=forced{std::fs::write(file.with_extension("oracle-target1177"),format!("{expected:?}")).unwrap();}final_history=Some(expected);
        if attempt<2{commit(&native,&ctx,base+31+attempt as u64,b,vec![],vec![row(6+attempt as i64,"X",1.)],&mut history);if let Some(file)=forced{std::fs::write(file.with_extension("oracle-source1177"),format!("{history:?}")).unwrap();}}
    }).unwrap();assert_eq!(attempts,3);history=final_history.unwrap();drop(pinned);drop(native);
    let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();for (i,id) in ids.iter().enumerate(){let v=head.materialization(*id).unwrap();assert_eq!(v.output_value(&target,&registry).unwrap().into_rows(),history[i],"cold {i}");if [10,11,14,15,16,21].contains(&i){let RuntimeMaterializationState::DeferredPhysicalObservation(v)=v else{panic!("cold native {i}")};assert_eq!(v.test_qualified_product_coordinates1133(1000).unwrap(),cont1144_coordinates(&queries[i],head.physical_direct_root(),&target,&registry));}}};
    let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("CONT1177_PHYSICAL_SET mode={mode} roots={} attempts={attempts} PASS",queries.len());
}
#[test]
fn cont1177_physical_set_migration_matrix(){for mode in 0..3{cont1177_physical_set_case(mode,None);}}

#[test]
#[cfg(target_os="linux")]
fn cont1177_physical_set_crash_worker(){let Some(file)=std::env::var_os("CFMD_PHYSICAL_SET_WORKER1177")else{return;};let mode=std::env::var("CFMD_PRODUCT_MODE1127").unwrap().parse().unwrap();cont1177_physical_set_case(mode,Some(std::path::Path::new(&file)));panic!("missed fault");}
#[test]
#[cfg(target_os="linux")]
fn cont1177_physical_set_crash_matrix(){
    for mode in 0..3u64{for point in ["extent_reserved","extent_staged","before_prepare","after_prepare","after_commit"]{
        let base=2_197_000u64+mode*1000;let dir=durable_test_dir(&format!("cont1177-crash-{mode}-{point}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};let marker=dir.with_extension("kill1177");
        let mut child=std::process::Command::new(std::env::current_exe().unwrap()).arg("--exact").arg("tests::cont1177_physical_set_crash_worker").arg("--nocapture").env("CFMD_PHYSICAL_SET_WORKER1177",&file).env("CFMD_PRODUCT_MODE1127",mode.to_string()).env("CFMD_NATIVE_MIGRATION_FAULT630",point).env("CFMD_NATIVE_MIGRATION_FAULT_ATTEMPT1107","2").env("CFMD_NATIVE_MIGRATION_MARKER630",&marker).spawn().unwrap();
        let until=std::time::Instant::now()+std::time::Duration::from_secs(60);while !marker.is_file(){if let Some(status)=child.try_wait().unwrap(){panic!("worker exited before {mode}/{point}: {status}");}if std::time::Instant::now()>=until{child.kill().unwrap();child.wait().unwrap();panic!("killpoint timeout");}std::thread::sleep(std::time::Duration::from_millis(5));}child.kill().unwrap();child.wait().unwrap();std::fs::remove_file(marker).unwrap();
        let migrated=point=="after_commit";let cold=cont1115_bootstrap_open(&file,mode);let head=cold.snapshot().unwrap();assert_eq!(head.revision_id(),RevisionId::new(base+5+u64::from(migrated)));let ctx=head.source_semantic_context460();let recovered=(0..22).map(|i|head.materialization(MaterializationId::new(u128::from(base)+100+i)).unwrap().output_value(ctx,cold.semantic_registry()).unwrap().into_rows()).collect::<Vec<_>>();
        assert_eq!(format!("{recovered:?}"),std::fs::read_to_string(file.with_extension(if migrated{"oracle-target1177"}else{"oracle-source1177"})).unwrap());assert!(head.root().violation_state().is_zero());drop(head);drop(cold);for ext in ["oracle-source1177","oracle-target1177"]{std::fs::remove_file(file.with_extension(ext)).unwrap();}if mode==0{std::fs::remove_dir_all(file).unwrap();}else{std::fs::remove_file(file).unwrap();}println!("CONT1177_PHYSICAL_SET_CRASH mode={mode} point={point} PASS");
    }}
}

#[test]
fn cont1177_physical_set_atom_churn(){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=2_201_000u64;let (ctx,registry,relations,_)=cont1177_physical_set_fixture(base);let [a,_,_]=relations;
    let id=MaterializationId::new(u128::from(base+100));let query=RelExpr::Project{input:Box::new(RelExpr::Scan(a)),columns:vec![1]};
    let specs=[RuntimeMaterializationSpec{id,query:query.clone()}];let anchor=cont1171_row(1,"Anchor",1.);let change=|i:usize|cont1171_row(2,&format!("Churn{i}"),1.);
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for r in relations{let rows=if r==a{vec![anchor.clone(),change(0)]}else{vec![]};model.relations.insert(r,rows.clone());physical.install(r,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(r,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();let file=durable_test_dir("cont1177-atom-churn");
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let pinned=native.snapshot().unwrap();let atom_count=|v:&RuntimeMaterializationState|{let RuntimeMaterializationState::DeferredPhysicalObservation(v)=v else{panic!("not native Set")};v.test_native_set_atoms1177()};
    let initial_atoms=atom_count(pinned.materialization(id).unwrap());let mut previous=initial_atoms;let mut max=previous;let mut rebases=0;let start=std::time::Instant::now();let census=cfmd_allocator::KernelAllocationCensus::snapshot();
    let expected=|i:usize|vec![vec![Value::Text("Anchor".into())],vec![Value::Text(format!("Churn{i}").into())]];
    for i in 1..=128usize{
        let head=native.snapshot().unwrap();let rev=head.revision_id();let source=head.physical_direct_root().relation(a).unwrap();let removed=change(i-1);let handle=source.occurrence().iter_occurrence_handles_in_logical_order().find(|&h|source.row(h)==Some(removed.clone())).unwrap();
        let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:a,removed:vec![(handle,removed)],updated:vec![],created:vec![change(i)]}]).unwrap();drop(head);
        let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base)+200+i as u128),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};
        let mut removed=vec![];let mut inserted=vec![];delta.visit_weighted_rows(id,false,|mass,row|{assert_eq!(mass,1);inserted.push(row.clone());});delta.visit_weighted_rows(id,true,|mass,row|{assert_eq!(mass,1);removed.push(row.clone());});assert_eq!(removed,vec![expected(i-1)[1].clone()]);assert_eq!(inserted,vec![expected(i)[1].clone()]);
        let head=native.snapshot().unwrap();let v=head.materialization(id).unwrap();assert_eq!(v.output_value(&ctx,&registry).unwrap().into_rows(),expected(i));let now=atom_count(v);if now<previous{rebases+=1;}max=max.max(now);previous=now;
    }
    let elapsed=start.elapsed().as_secs_f64()*1000.;let after=cfmd_allocator::KernelAllocationCensus::snapshot();assert!(rebases>0,"atom rebase not reached");assert!(max<128,"unbounded dictionary {max}");assert_eq!(atom_count(pinned.materialization(id).unwrap()),initial_atoms);assert_eq!(pinned.materialization(id).unwrap().output_value(&ctx,&registry).unwrap().into_rows(),expected(0));drop(pinned);drop(native);
    let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,compacted:bool|{let head=rt.snapshot().unwrap();let v=head.materialization(id).unwrap();assert_eq!(v.output_value(&ctx,&registry).unwrap().into_rows(),expected(128));if compacted{assert_eq!(atom_count(v),initial_atoms);}else{assert!(atom_count(v)<=max);}};
    let cold=cont1115_bootstrap_open(&file,0);verify(&cold,false);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,0);verify(&cold,true);drop(cold);std::fs::remove_dir_all(file).unwrap();
    println!("CONT1177_ATOM_CHURN commits=128 initial_atoms={initial_atoms} max_atoms={max} final_atoms={previous} rebases={rebases} elapsed_ms={elapsed:.3} native_requested={} PASS",after.native.requested_bytes-census.native.requested_bytes);
}


fn cont1178_top_k_fixture(base:u64)->(SemanticContext,SemanticRegistry,[SemanticId;3],Vec<RelExpr>){
    let (mut ctx,mut registry,relations,_)=cont1177_physical_set_fixture(base);
    let [a,b,c]=relations;let eq=sid(base+1);let fold=sid(base+3);let float=sid(base+4);
    let ord=sid(base+70);let text=sid(base+71);let f64ord=sid(base+72);
    for (id,module) in [(ord,kernel_semantics::OrderingModule::I64Ascending),(text,kernel_semantics::OrderingModule::TextAsciiCaseInsensitive),(f64ord,kernel_semantics::OrderingModule::F64Total)]{ctx.environment.pin_module(id,registry.install_ordering(module));}
    use kernel_query::OrderDirection::{Ascending as Asc,Descending as Desc};
    let scan=RelExpr::Scan;
    let top=|input,column,ordering,direction,k|RelExpr::TopKWithTies{input:Box::new(input),column,ordering,direction,k};
    let join=|l,r,lc,rc,e|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:e};
    let union=|l,r|RelExpr::Union{left:Box::new(l),right:Box::new(r)};
    let project=|input,columns|RelExpr::Project{input:Box::new(input),columns};
    let joined=join(scan(c),scan(b),0,0,eq);
    let t=top(joined.clone(),4,text,Asc,2);
    let t1=top(scan(c),1,text,Asc,2);
    let group=cont1171_group(t.clone(),vec![1],vec![fold],kernel_query::AggregateSpec::Count{result_equivalence:eq});
    let distinct=RelExpr::Distinct{input:Box::new(project(t.clone(),vec![1])),column_equivalences:vec![fold]};
    let queries=vec![t1.clone(),top(scan(c),1,text,Desc,2),top(scan(c),0,ord,Asc,0),top(scan(c),2,f64ord,Desc,99),t.clone(),top(union(scan(c),scan(c)),1,text,Asc,3),
        top(t.clone(),2,f64ord,Desc,2),join(t1.clone(),scan(b),0,0,eq),join(scan(b),t1.clone(),0,0,eq),union(t1.clone(),top(scan(c),1,text,Desc,1)),
        group.clone(),cont1171_promote(group.clone()),distinct.clone(),cont1171_promote(distinct),
        top(scan(a),1,text,Asc,1),top(union(scan(a),scan(b)),1,text,Asc,2),cont1171_promote(top(scan(a),1,text,Desc,1)),top(cont1171_promote(scan(a)),1,text,Asc,2),
        top(group,1,ord,Desc,1),RelExpr::FilterEqConst{input:Box::new(t1.clone()),column:0,value:Value::I64(2),equivalence:eq},top(union(joined.clone(),joined),4,text,Desc,3),
        top(RelExpr::Difference{left:Box::new(scan(c)),right:Box::new(scan(c))},1,text,Asc,2),
        top(RelExpr::Difference{left:Box::new(union(scan(a),scan(b))),right:Box::new(scan(b))},1,text,Desc,2)];
    for (i,q) in queries.iter().enumerate(){q.typecheck(&ctx,&registry).unwrap();let p=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(q,&ctx).or_else(||kernel_query::WorkloadSelectedObservationPlan::native_set_plan1173(q,&ctx)).unwrap_or_else(||panic!("missing TopK route {i}: {q:?}"));assert!(p.payload_projection.unwrap().structural.unwrap().roles.iter().any(|r|matches!(r.kind,kernel_query::StructuralRoleKind1134::TopKAxis1178{..})));}
    let _=float;
    (ctx,registry,relations,queries)
}

fn cont1185_order_predicate_queries(base:u64,ctx:&mut SemanticContext,registry:&mut SemanticRegistry,relations:[SemanticId;3])->Vec<RelExpr>{
    use kernel_query::OrderComparison::{Less,LessOrEqual,Greater,GreaterOrEqual};
    let [a,b,c]=relations;let eq=sid(base+1);let fold=sid(base+3);let order=sid(base+71);let float=sid(base+72);let binary=sid(base+73);
    ctx.environment.pin_module(binary,registry.install_ordering(kernel_semantics::OrderingModule::TextBinary));
    let scan=RelExpr::Scan;
    let join=|l,r|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:0,right_column:0,equivalence:eq};
    let union=|l,r|RelExpr::Union{left:Box::new(l),right:Box::new(r)};
    let filter=|input,column,value,ordering,comparison|RelExpr::FilterOrderConst{input:Box::new(input),column,value,ordering,comparison};
    let text=|input,column,bound:&str,comparison|filter(input,column,Value::Text(bound.into()),order,comparison);
    let j=join(scan(c),scan(b));let u=union(j.clone(),j.clone());
    let top=RelExpr::TopKWithTies{input:Box::new(j.clone()),column:4,ordering:order,direction:kernel_query::OrderDirection::Ascending,k:3};
    let diff=RelExpr::Difference{left:Box::new(u.clone()),right:Box::new(j.clone())};
    let set=union(scan(a),scan(b));
    let distinct=RelExpr::Distinct{input:Box::new(RelExpr::Project{input:Box::new(u.clone()),columns:vec![1]}),column_equivalences:vec![fold]};
    let queries=vec![text(j.clone(),1,"a",Less),text(j.clone(),4,"q",LessOrEqual),text(j.clone(),1,"A",Greater),text(j.clone(),4,"Q",GreaterOrEqual),text(u.clone(),4,"z",Less),text(top,1,"A",Greater),text(diff,1,"a",GreaterOrEqual),
        filter(j.clone(),2,Value::F64Bits(2.0f64.to_bits()),float,LessOrEqual),
        text(set.clone(),1,"a",Greater),text(distinct.clone(),0,"a",LessOrEqual),
        cont1171_promote(text(distinct,0,"a",GreaterOrEqual)),
        cont1171_group(text(u.clone(),1,"A",LessOrEqual),vec![],vec![],kernel_query::AggregateSpec::Count{result_equivalence:eq}),
        text(join(text(scan(c),1,"a",LessOrEqual),scan(b)),4,"a",GreaterOrEqual)];
    let invalid=filter(j,1,Value::Text("a".into()),binary,Less);
    assert!(matches!(invalid.typecheck(ctx,registry),Err(kernel_query::RelQueryError::OrderingNotCongruentWithEquality)));
    assert!(kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&invalid,ctx).is_none());
    let wrong=filter(u,0,Value::Text("a".into()),order,Less);
    assert!(wrong.typecheck(ctx,registry).is_err());assert!(kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&wrong,ctx).is_none());
    for (i,q) in queries.iter().enumerate(){q.typecheck(ctx,registry).unwrap();let p=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(q,ctx).or_else(||kernel_query::WorkloadSelectedObservationPlan::native_set_plan1173(q,ctx)).unwrap_or_else(||panic!("missing order predicate route {i}: {q:?}"));assert!(p.payload_projection.unwrap().structural.unwrap().roles.iter().any(|r|!r.order_predicates.is_empty()));}
    queries
}

fn cont1178_top_k_case(mode:u64,forced:Option<&std::path::Path>){cont1178_order_case1185(mode,forced,false);}

fn cont1178_order_case1185(mode:u64,forced:Option<&std::path::Path>,extended:bool){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=if extended{2_385_000}else{2_205_000}+mode*1000;let (mut ctx,mut registry,relations,mut queries)=cont1178_top_k_fixture(base);let [a,b,c]=relations;
    if extended{queries=cont1185_order_predicate_queries(base,&mut ctx,&mut registry,relations);}
    let ids=(0..queries.len()).map(|i|MaterializationId::new(u128::from(base)+100+i as u128)).collect::<Vec<_>>();
    let specs=ids.iter().zip(&queries).map(|(&id,q)|RuntimeMaterializationSpec{id,query:q.clone()}).collect::<Vec<_>>();
    let row=cont1171_row;
    let inputs=[vec![row(3,"P",3.),row(1,"A",1.),row(2,"a",2.)],vec![row(1,"a",1.),row(2,"Z",4.),row(4,"q",5.)],vec![row(2,"z",7.),row(1,"A",2.),row(1,"a",8.),row(3,"Q",3.),row(4,"q",9.)]];
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (relation,rows) in relations.into_iter().zip(inputs){model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let mut history=queries.iter().map(|q|q.evaluate(&model,&ctx,&registry).unwrap().into_rows()).collect::<Vec<_>>();
    if !extended{assert_eq!(history[0],vec![row(1,"A",2.),row(1,"a",8.)]);assert_eq!(history[1],vec![row(2,"z",7.),row(3,"Q",3.),row(4,"q",9.)]);assert!(history[2].is_empty());}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let mut bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let coordinates=|i:usize|if extended{matches!(i,0..=7|12)}else{matches!(i,0..=9|13|16|17|19|20|21)};
    let verify_initial=|i:usize,view:&RuntimeMaterializationState,root:&crate::DirectRelationSetRoot,context:&SemanticContext,expected:&[kernel_query::Row]|{
        let actual=view.output_value(context,&registry).unwrap().into_rows();assert_eq!(actual,expected,"initial/target/cold {i}");
        let RuntimeMaterializationState::DeferredPhysicalObservation(v)=view else{panic!("non-native {i}")};
        if coordinates(i){assert_eq!(v.test_qualified_product_coordinates1133(10000).unwrap(),cont1144_coordinates(&queries[i],root,context,&registry),"coordinate query {i}");}
    };
    for (i,id) in ids.iter().enumerate(){if extended{eprintln!("CONT1185_INITIAL mode={mode} root={i}");}verify_initial(i,bundle.materialization(*id).unwrap(),bundle.physical_direct_root(),&ctx,&history[i]);}
    let physical_image=bundle.durable_physical_checkpoint188().unwrap();let causal=bundle.durable_causal_checkpoint416(&physical_image,&registry).unwrap().unwrap();let durable_specs=bundle.durable_materialization_specs();
    assert!(causal.certify_required_coverage416(&physical_image,&durable_specs,&ctx).is_ok());
    for i in if extended{vec![8,9,11]}else{vec![10,12,14,15,18,22]}{let mut forged=causal.clone();*forged.images.iter_mut().find(|image|image.materialization==ids[i]).unwrap()=kernel_durability::DurableCausalCheckpoint416::issue_factor_set_image1121(&physical_image,ids[i],&queries[i],&ctx,[0;32]).unwrap();assert!(forged.certify_required_coverage416(&physical_image,&durable_specs,&ctx).is_ok());assert!(bundle.import_causal_checkpoint416(&forged,&physical_image,&registry).is_err());}
    bundle.import_causal_checkpoint416(&causal,&physical_image,&registry).unwrap();
    let dir=durable_test_dir(&format!("cont1178-set-{mode}-{extended}"));let file=forced.map(std::path::Path::to_path_buf).unwrap_or_else(||if mode==0{dir}else{dir.with_extension("cfmd")});
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let pinned=native.snapshot().unwrap();let pinned_values=history.clone();
    let commit=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,context:&SemanticContext,tx:u64,relation:SemanticId,removed:Vec<kernel_query::Row>,created:Vec<kernel_query::Row>,history:&mut Vec<Vec<kernel_query::Row>>|{
        let head=rt.snapshot().unwrap();let rev=head.revision_id();let old=cont1171_rows(&queries,head.physical_direct_root(),rev,context,&registry);let old_coordinates=queries.iter().enumerate().map(|(i,q)|(extended&&coordinates(i)).then(||cont1144_coordinates(q,head.physical_direct_root(),context,&registry))).collect::<Vec<_>>();let source=head.physical_direct_root().relation(relation).unwrap();
        let removed=removed.into_iter().map(|r|{let h=source.occurrence().iter_occurrence_handles_in_logical_order().find(|&h|source.row(h)==Some(r.clone())).unwrap();(h,r)}).collect();
        let effect=rt.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation,removed,updated:vec![],created}]).unwrap();drop(head);
        let DurableRuntimeCommitOutcome::Committed(receipt)=rt.commit_source_issued_finite655(ClientTransactionId::new(u128::from(tx)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};let head=rt.snapshot().unwrap();
        let current=cont1171_rows(&queries,head.physical_direct_root(),head.revision_id(),context,&registry);
        for (i,q) in queries.iter().enumerate(){if extended{eprintln!("CONT1185_COMMIT mode={mode} tx={tx} root={i}");}let (eqs,is_set)=match q.typecheck(context,&registry).unwrap().semantics{RelationSemantics::Bag{column_equivalences}=>(column_equivalences,false),RelationSemantics::Set{column_equivalences}=>(column_equivalences,true)};let key=|r:&kernel_query::Row|kernel_query::canonical_row_key(r,&eqs,context,&registry).unwrap();
            let surplus=|a:&[kernel_query::Row],b:&[kernel_query::Row]|{let mut counts=BTreeMap::new();for r in b{*counts.entry(key(r)).or_insert(0usize)+=1;}a.iter().filter(|r|{let n=counts.entry(key(r)).or_default();if *n>0{*n-=1;false}else{true}}).cloned().collect::<Vec<_>>()};
            let removed=surplus(&old[i],&current[i]);let inserted=surplus(&current[i],&old[i]);
            for (negative,expect) in [(false,&inserted),(true,&removed)]{let mut weighted=vec![];delta.visit_weighted_rows(ids[i],negative,|mass,row|weighted.extend(std::iter::repeat_n(row.clone(),mass as usize)));assert_eq!(&weighted,expect,"delta {i} neg={negative}");}
            if let Some(before)=&old_coordinates[i]{let after=cont1144_coordinates(q,head.physical_direct_root(),context,&registry);
                let surplus_coordinates=|a:&[QualifiedProductCoordinate1133],b:&[QualifiedProductCoordinate1133]|{let mut counts=BTreeMap::new();for (_,r) in b{*counts.entry(key(r)).or_insert(0usize)+=1;}a.iter().filter(|(_,r)|{let n=counts.entry(key(r)).or_default();if *n>0{*n-=1;false}else{true}}).cloned().collect::<Vec<_>>()};
                for (negative,expect) in [(false,surplus_coordinates(&after,before)),(true,surplus_coordinates(before,&after))]{let mut seen=vec![];let present=delta.visit_product_ranges1128(ids[i],negative,|range|{for rank in 0..range.mass(){seen.push((range.qualified_coordinate_at1133(rank).unwrap(),range.row_at(rank).unwrap()));}});assert!(present||expect.is_empty());assert_eq!(seen,expect,"signed coordinate query {i} neg={negative}");}
            }
            if is_set{history[i]=current[i].clone();}else{for r in removed{let at=history[i].iter().position(|w|key(w)==key(&r)).unwrap();history[i].remove(at);}history[i].extend(inserted);}
            assert_eq!(head.materialization(ids[i]).unwrap().output_value(context,&registry).unwrap().into_rows(),history[i],"current {i}");
        }
    };
    commit(&native,&ctx,base+20,a,vec![row(3,"P",3.)],vec![row(3,"B",3.)],&mut history);
    commit(&native,&ctx,base+21,b,vec![row(1,"a",1.)],vec![row(3,"p",3.)],&mut history);
    commit(&native,&ctx,base+22,c,vec![row(1,"A",2.)],vec![row(1,"0",1.)],&mut history);
    for (i,id) in ids.iter().enumerate(){assert_eq!(pinned.materialization(*id).unwrap().output_value(&ctx,&registry).unwrap().into_rows(),pinned_values[i]);}
    let mut target=ctx.clone();target.schema=Schema::new(SchemaRevisionId::new(base+5));
    for id in relations{target.schema.define_relation_with_column_ids(ctx.schema.relation(id).unwrap().clone(),(0..3).map(|col|sid(base+200+col)).collect()).unwrap();}
    let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],relations.into_iter().map(|id|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:id,transform:if id==a||id==c{RelExpr::Union{left:Box::new(RelExpr::Scan(id)),right:Box::new(RelExpr::Scan(id))}}else{RelExpr::Scan(id)}})).collect());
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:ctx.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+8)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+9)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let mut final_history=None;let mut attempts=0;
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+30)),&ctx,&program,&complement,4,true,|attempt,candidate|{
        attempts+=1;let expected=cont1171_rows(&queries,candidate.target.physical_direct_root(),candidate.target.revision_id(),&target,&registry);
        for (i,id) in ids.iter().enumerate(){verify_initial(i,candidate.target.materialization(*id).unwrap(),candidate.target.physical_direct_root(),&target,&expected[i]);}
        if let Some(file)=forced{std::fs::write(file.with_extension("oracle-target1178"),format!("{expected:?}")).unwrap();}final_history=Some(expected);
        if attempt<2{commit(&native,&ctx,base+31+attempt as u64,b,vec![],vec![row(6+attempt as i64,"X",1.)],&mut history);if let Some(file)=forced{std::fs::write(file.with_extension("oracle-source1178"),format!("{history:?}")).unwrap();}}
    }).unwrap();assert_eq!(attempts,3);history=final_history.unwrap();drop(pinned);drop(native);
    let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();for (i,id) in ids.iter().enumerate(){verify_initial(i,head.materialization(*id).unwrap(),head.physical_direct_root(),&target,&history[i]);}};
    let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("CONT1178_TOP_K mode={mode} extended_order={extended} roots={} attempts={attempts} PASS",queries.len());
}
#[test]
fn cont1178_top_k_migration_matrix(){for mode in 0..3{cont1178_top_k_case(mode,None);}}

#[test]
#[cfg(target_os="linux")]
fn cont1178_top_k_crash_worker(){let Some(file)=std::env::var_os("CFMD_TOP_K_WORKER1178")else{return;};let mode=std::env::var("CFMD_PRODUCT_MODE1127").unwrap().parse().unwrap();cont1178_top_k_case(mode,Some(std::path::Path::new(&file)));panic!("missed fault");}
#[test]
#[cfg(target_os="linux")]
fn cont1178_top_k_crash_matrix(){cont1185_order_crash_matrix_impl(false,0..3);}

#[test]
fn cont1185_order_predicate_migration_matrix(){for mode in 0..3{cont1178_order_case1185(mode,None,true);}}
#[test]
#[cfg(target_os="linux")]
fn cont1185_order_predicate_crash_worker(){let Some(file)=std::env::var_os("CFMD_ORDER_WORKER1185")else{return;};let mode=std::env::var("CFMD_PRODUCT_MODE1127").unwrap().parse().unwrap();cont1178_order_case1185(mode,Some(std::path::Path::new(&file)),true);panic!("missed fault");}
#[test]
#[cfg(target_os="linux")]
fn cont1185_order_predicate_crash_matrix(){cont1185_order_crash_matrix_impl(true,0..3);}
#[cfg(target_os="linux")]
fn cont1185_order_crash_matrix_impl(extended:bool,modes:std::ops::Range<u64>){
    for mode in modes{for point in ["extent_reserved","extent_staged","before_prepare","after_prepare","after_commit"]{
        let base=if extended{2_385_000u64}else{2_205_000u64}+mode*1000;let dir=durable_test_dir(&format!("cont1178-crash-{mode}-{point}-{extended}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};let marker=dir.with_extension("kill1178");
        let mut child=std::process::Command::new(std::env::current_exe().unwrap()).arg("--exact").arg(if extended{"tests::cont1185_order_predicate_crash_worker"}else{"tests::cont1178_top_k_crash_worker"}).arg("--nocapture").env(if extended{"CFMD_ORDER_WORKER1185"}else{"CFMD_TOP_K_WORKER1178"},&file).env("CFMD_PRODUCT_MODE1127",mode.to_string()).env("CFMD_NATIVE_MIGRATION_FAULT630",point).env("CFMD_NATIVE_MIGRATION_FAULT_ATTEMPT1107","2").env("CFMD_NATIVE_MIGRATION_MARKER630",&marker).spawn().unwrap();
        let until=std::time::Instant::now()+std::time::Duration::from_secs(60);while !marker.is_file(){if let Some(status)=child.try_wait().unwrap(){panic!("worker exited before {mode}/{point}: {status}");}if std::time::Instant::now()>=until{child.kill().unwrap();child.wait().unwrap();panic!("killpoint timeout");}std::thread::sleep(std::time::Duration::from_millis(5));}child.kill().unwrap();child.wait().unwrap();std::fs::remove_file(marker).unwrap();
        let migrated=point=="after_commit";let cold=cont1115_bootstrap_open(&file,mode);let head=cold.snapshot().unwrap();assert_eq!(head.revision_id(),RevisionId::new(base+5+u64::from(migrated)));let ctx=head.source_semantic_context460();let recovered=(0..if extended{13}else{23}).map(|i|head.materialization(MaterializationId::new(u128::from(base)+100+i)).unwrap().output_value(ctx,cold.semantic_registry()).unwrap().into_rows()).collect::<Vec<_>>();
        assert_eq!(format!("{recovered:?}"),std::fs::read_to_string(file.with_extension(if migrated{"oracle-target1178"}else{"oracle-source1178"})).unwrap());assert!(head.root().violation_state().is_zero());drop(head);drop(cold);for ext in ["oracle-source1178","oracle-target1178"]{std::fs::remove_file(file.with_extension(ext)).unwrap();}if mode==0{std::fs::remove_dir_all(file).unwrap();}else{std::fs::remove_file(file).unwrap();}println!("CONT1178_TOP_K_CRASH mode={mode} extended_order={extended} point={point} PASS");
    }}
}

#[test]
fn cont1178_top_k_runtime_n4096(){cont1185_order_runtime_case(false);}
#[test]
fn cont1185_order_predicate_runtime_n4096(){cont1185_order_runtime_case(true);}
fn cont1185_order_runtime_case(filter:bool){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=if filter{2_397_000u64}else{2_209_000u64};let (mut ctx,mut registry,relations,_)=cont1171_fixture(base);let [a,b,c]=relations;
    let eq=sid(base+1);let fold=sid(base+3);let ordering=sid(base+70);ctx.environment.pin_module(ordering,registry.install_ordering(kernel_semantics::OrderingModule::TextAsciiCaseInsensitive));
    let join=|l,r,lc,rc|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:eq};
    let tree=join(join(RelExpr::Scan(a),RelExpr::Scan(b),0,0),RelExpr::Scan(c),3,0);
    let top=if filter{RelExpr::FilterOrderConst{input:Box::new(tree),column:7,ordering,value:Value::Text("A".into()),comparison:kernel_query::OrderComparison::LessOrEqual}}else{RelExpr::TopKWithTies{input:Box::new(tree),column:7,ordering,direction:kernel_query::OrderDirection::Ascending,k:1}};
    let group=cont1171_group(top.clone(),vec![],vec![],kernel_query::AggregateSpec::Count{result_equivalence:eq});
    let witness=cont1171_promote(RelExpr::Distinct{input:Box::new(RelExpr::Project{input:Box::new(top.clone()),columns:vec![7]}),column_equivalences:vec![fold]});
    if filter{assert!(kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&top,&ctx).is_some());assert!(kernel_query::WorkloadSelectedObservationPlan::native_set_plan1173(&group,&ctx).is_some());assert!(kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&witness,&ctx).is_some());}
    let ids=[100u64,101,102].map(|i|MaterializationId::new(u128::from(base+i)));let specs=ids.iter().zip([top,group,witness]).map(|(&id,query)|RuntimeMaterializationSpec{id,query}).collect::<Vec<_>>();
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (relation,rows) in [(a,vec![cont1171_row(1,"L",1.);4096]),(b,vec![cont1171_row(1,"M",1.);4096]),(c,(0..4096).map(|i|cont1171_row(1,["Z","A","a","Z"][i%4],1.)).collect())]{model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let census=cfmd_allocator::KernelAllocationCensus::snapshot();let start=std::time::Instant::now();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();let build_ms=start.elapsed().as_secs_f64()*1000.;let after=cfmd_allocator::KernelAllocationCensus::snapshot();
    let stats=|view:&RuntimeMaterializationState|{let RuntimeMaterializationState::DeferredPhysicalObservation(v)=view else{panic!("not native TopK")};v.test_join_runs1126().unwrap()};
    let first=4096u64.pow(2)*2048;let added=4096u64.pow(2);let second=if filter{first+added}else{added};
    let before=stats(bundle.materialization(ids[0]).unwrap());assert_eq!(before.1,first);assert!(before.0<100_000);
    let handles=relations.map(|r|bundle.physical_direct_root().relation(r).unwrap().occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>());
    let coordinate=|h,text:&str|(vec![(0,handles[0][0]),(1,handles[1][0]),(2,h)],vec![Value::Text(text.into())]);
    cont1171_view(bundle.materialization(ids[1]).unwrap(),&[vec![Value::I64(first as i64)]],&ctx,&registry,false);
    cont1133_assert_view(bundle.materialization(ids[2]).unwrap(),&[coordinate(handles[2][1],"A")],&ctx,&registry);
    let file=durable_test_dir("cont1178-top-k-n4096");let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let pinned=native.snapshot().unwrap();let rev=pinned.revision_id();let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:c,removed:vec![(handles[2][0],cont1171_row(1,"Z",1.))],updated:vec![],created:vec![cont1171_row(1,"0",1.)]}]).unwrap();
    let start=std::time::Instant::now();let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+20)),&effect).unwrap()else{panic!("commit")};let commit_ms=start.elapsed().as_secs_f64()*1000.;let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};
    assert_eq!(delta.product_mass1128(ids[0],true),Some(if filter{0}else{first}));assert_eq!(delta.product_mass1128(ids[0],false),Some(added));
    let head=native.snapshot().unwrap();let source=head.physical_direct_root().relation(c).unwrap();let new_handle=source.occurrence().iter_occurrence_handles_in_logical_order().find(|&h|source.row(h)==Some(cont1171_row(1,"0",1.))).unwrap();let expected=coordinate(new_handle,"0");
    assert_eq!(delta.product_mass1128(ids[2],true),Some(if filter{0}else{1}));assert_eq!(delta.product_mass1128(ids[2],false),Some(1));let mut actual=vec![];assert!(delta.visit_product_ranges1128(ids[2],false,|range|{assert_eq!(range.mass(),1);actual.push((range.qualified_coordinate_at1133(0).unwrap(),range.row_at(0).unwrap()));}));assert_eq!(actual,vec![expected.clone()]);
    assert_eq!(stats(pinned.materialization(ids[0]).unwrap()).1,first);cont1171_view(pinned.materialization(ids[1]).unwrap(),&[vec![Value::I64(first as i64)]],&ctx,&registry,false);cont1133_assert_view(pinned.materialization(ids[2]).unwrap(),&[coordinate(handles[2][1],"A")],&ctx,&registry);
    let expected_witness=if filter{vec![coordinate(handles[2][1],"A"),expected.clone()]}else{vec![expected.clone()]};
    if filter{let mut offset=0;assert!(delta.visit_product_ranges1128(ids[0],false,|range|{for rank in [0,range.mass()-1]{let k=offset+rank;assert_eq!(range.qualified_coordinate_at1133(rank).unwrap(),vec![(0,handles[0][(k/4096) as usize]),(1,handles[1][(k%4096) as usize]),(2,new_handle)]);}offset+=range.mass();}));assert_eq!(offset,added);}
    let current=stats(head.materialization(ids[0]).unwrap());assert_eq!(current.1,second);assert!(current.0<200_000);drop(head);drop(pinned);drop(delta);drop(native);
    let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();assert_eq!(stats(head.materialization(ids[0]).unwrap()).1,second);cont1171_view(head.materialization(ids[1]).unwrap(),&[vec![Value::I64(second as i64)]],&ctx,&registry,false);cont1133_assert_view(head.materialization(ids[2]).unwrap(),&expected_witness,&ctx,&registry);};
    let cold=cont1115_bootstrap_open(&file,0);verify(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,0);verify(&cold);drop(cold);std::fs::remove_dir_all(file).unwrap();
    println!("CONT1185_ORDER_N4096 filter={filter} input_mass={} selected={first}->{second} build_ms={build_ms:.3} commit_ms={commit_ms:.3} native_requested={} before={before:?} after={current:?} PASS",4096u64.pow(3),after.native.requested_bytes-census.native.requested_bytes);
}

#[test]
fn cont1178_top_k_recursive_ordering(){cont1185_recursive_order_case(false);}
#[test]
fn cont1185_recursive_order_predicate(){cont1185_recursive_order_case(true);}
fn cont1185_recursive_order_case(extended:bool){
    use kernel_schema::{StructuralEquivalenceDef as E,StructuralOrderingDef as O,TypeVar};
    use kernel_model::PayloadBox;
    use crate::SourceIssuedFiniteRelationEdit657;
    for mode in 0..3u64{
        let base=if extended{2_391_000}else{2_211_000}+mode*1000;let (mut ctx,mut registry,a,b,eq)=two_relation_context();ctx.schema=Schema::new(SchemaRevisionId::new(base));
        let exact=sid(base+1);let fold=sid(base+2);let order=sid(base+3);let f=sid(base+4);let next=sid(base+5);
        ctx.environment.pin_module(exact,registry.install_equivalence(EquivalenceModule::TextExact));ctx.environment.pin_module(fold,registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive));ctx.environment.pin_module(order,registry.install_ordering(kernel_semantics::OrderingModule::TextAsciiCaseInsensitive));
        let binder=TypeVar(0);let ty=TypeExpr::Mu{binder,body:Box::new(TypeExpr::Product(BTreeMap::from([(f,TypeExpr::Scalar(ScalarType::Text)),(next,TypeExpr::Option(Box::new(TypeExpr::Var(binder))))])))};
        let root=sid(base+10);let product=sid(base+11);let opt=sid(base+12);let var=sid(base+13);
        ctx.schema.define_structural_equivalence(root,E::Mu{body:product}).unwrap();ctx.schema.define_structural_equivalence(product,E::Product{fields:BTreeMap::from([(f,exact),(next,opt)])}).unwrap();ctx.schema.define_structural_equivalence(opt,E::Option{inner:var}).unwrap();ctx.schema.define_structural_equivalence(var,E::Var{binder:root}).unwrap();
        let ord_root=sid(base+20);let ord_product=sid(base+21);let ord_opt=sid(base+22);let ord_var=sid(base+23);
        ctx.schema.define_structural_ordering(ord_root,O::Mu{body:ord_product}).unwrap();ctx.schema.define_structural_ordering(ord_product,O::Product{fields:vec![(f,order),(next,ord_opt)]}).unwrap();ctx.schema.define_structural_ordering(ord_opt,O::Option{inner:ord_var,none_first:true}).unwrap();ctx.schema.define_structural_ordering(ord_var,O::Var{binder:ord_root}).unwrap();
        for id in [a,b]{ctx.schema.define_relation(RelationDef{id,columns:vec![ty.clone(),TypeExpr::Scalar(ScalarType::I64)],semantics:RelationSemantics::Bag{column_equivalences:vec![root,eq]}}).unwrap();}
        let node=|text:&str,tail:Option<Value>|Value::Product([(f,Value::Text(text.into())),(next,Value::Option(tail.map(PayloadBox::new)))].into_iter().collect());
        let row=|text:&str|vec![node("root",Some(node(text,None))),Value::I64(1)];
        let joined=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:1,right_column:1,equivalence:eq};
        let top=|input,column,direction,k|RelExpr::TopKWithTies{input:Box::new(input),column,ordering:ord_root,direction,k};
        let mut queries=vec![top(joined.clone(),0,kernel_query::OrderDirection::Ascending,1),top(joined.clone(),2,kernel_query::OrderDirection::Descending,1)];
        if extended{use kernel_query::OrderComparison::*;for (column,bound,comparison) in [(0,"a",Less),(0,"a",LessOrEqual),(2,"B",Greater),(2,"Q",GreaterOrEqual)]{queries.push(RelExpr::FilterOrderConst{input:Box::new(joined.clone()),column,value:row(bound)[0].clone(),ordering:ord_root,comparison});}}
        let ids=(0..queries.len()).map(|i|MaterializationId::new(u128::from(base)+100+i as u128)).collect::<Vec<_>>();
        let specs=ids.iter().zip(&queries).map(|(&id,query)|RuntimeMaterializationSpec{id,query:query.clone()}).collect::<Vec<_>>();
        for q in &queries{q.typecheck(&ctx,&registry).unwrap();assert!(kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(q,&ctx).is_some());}
        let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
        for (relation,rows) in [(a,vec![row("Z"),row("A"),row("a")]),(b,vec![row("Q"),row("q"),row("B")])]{model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
        let expected=queries.iter().map(|q|q.evaluate(&model,&ctx,&registry).unwrap().into_rows()).collect::<Vec<_>>();assert_eq!(expected[0].len(),6);assert_eq!(expected[1].len(),6);
        let revision=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
        let initial=queries.iter().map(|q|cont1144_coordinates(q,bundle.physical_direct_root(),&ctx,&registry)).collect::<Vec<_>>();for i in 0..queries.len(){assert_eq!(initial[i].iter().map(|v|v.1.clone()).collect::<Vec<_>>(),expected[i]);cont1133_assert_view(bundle.materialization(ids[i]).unwrap(),&initial[i],&ctx,&registry);}
        let dir=durable_test_dir(&format!("cont1178-recursive-{mode}"));let file=if mode==0{dir}else{dir.with_extension("cfmd")};let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
        let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
        let pinned=native.snapshot().unwrap();let rev=pinned.revision_id();let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:a,removed:vec![],updated:vec![],created:vec![row("0")]}]).unwrap();
        let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+30)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};
        let head=native.snapshot().unwrap();let current=queries.iter().map(|q|cont1144_coordinates(q,head.physical_direct_root(),&ctx,&registry)).collect::<Vec<_>>();let reader=PinnedDirectRelationRead::bind(head.physical_direct_root(),head.revision_id()).unwrap();for i in 0..queries.len(){assert_eq!(current[i].iter().map(|v|v.1.clone()).collect::<Vec<_>>(),queries[i].evaluate(&reader,&ctx,&registry).unwrap().into_rows());}
        assert_eq!(delta.product_mass1128(ids[0],true),Some(6));assert_eq!(delta.product_mass1128(ids[0],false),Some(3));assert_eq!(delta.product_mass1128(ids[1],true),Some(0));assert_eq!(delta.product_mass1128(ids[1],false),Some(2));
        if extended{for i in 2..queries.len(){let inserted=current[i].iter().filter(|v|!initial[i].contains(v)).cloned().collect::<Vec<_>>();let mut seen=vec![];assert_eq!(delta.product_mass1128(ids[i],true),Some(0));let present=delta.visit_product_ranges1128(ids[i],false,|range|{for rank in 0..range.mass(){seen.push((range.qualified_coordinate_at1133(rank).unwrap(),range.row_at(rank).unwrap()));}});assert!(present||inserted.is_empty());assert_eq!(seen,inserted);}}
        for i in 0..queries.len(){cont1133_assert_view(pinned.materialization(ids[i]).unwrap(),&initial[i],&ctx,&registry);cont1133_assert_view(head.materialization(ids[i]).unwrap(),&current[i],&ctx,&registry);}
        drop(head);drop(pinned);drop(delta);drop(native);let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();for i in 0..queries.len(){cont1133_assert_view(head.materialization(ids[i]).unwrap(),&current[i],&ctx,&registry);}};
        let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);drop(cold);if mode==0{std::fs::remove_dir_all(file).unwrap();}else{std::fs::remove_file(file).unwrap();}
        println!("CONT1178_TOP_K_RECURSIVE mode={mode} extended_order={extended} roots={} PASS",queries.len());
    }
}


fn cont1179_shared_rank_fixture(base:u64)->(SemanticContext,SemanticRegistry,[SemanticId;3],Vec<RelExpr>){
    let (mut ctx,registry,relations,_)=cont1178_top_k_fixture(base);
    let [a,b,c]=relations;let eq=sid(base+1);let fold=sid(base+3);let float=sid(base+4);let text=sid(base+71);
    let mut schema=Schema::new(ctx.schema.revision);
    for id in relations{let mut def=ctx.schema.relation(id).unwrap().clone();def.semantics=RelationSemantics::Bag{column_equivalences:vec![eq,fold,float]};schema.define_relation(def).unwrap();}ctx.schema=schema;
    let scan=RelExpr::Scan;
    let join=|l,r,lc,rc|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:eq};
    let union=|l,r|RelExpr::Union{left:Box::new(l),right:Box::new(r)};
    let project=|input,columns|RelExpr::Project{input:Box::new(input),columns};
    let diff=|l,r|RelExpr::Difference{left:Box::new(l),right:Box::new(r)};
    let top=|input,k|RelExpr::TopKWithTies{input:Box::new(input),column:0,ordering:text,direction:kernel_query::OrderDirection::Ascending,k};
    let tree=|x,y,z|join(join(scan(x),scan(y),0,0),scan(z),3,0);
    let l=project(tree(c,c,c),vec![1,4,7]);let r=project(tree(a,b,c),vec![7,1,4]);
    let crossing=project(join(scan(a),scan(b),0,0),vec![1,4,1]);
    let witness=cont1171_promote(RelExpr::Distinct{input:Box::new(l.clone()),column_equivalences:vec![fold;3]});
    let d=diff(l.clone(),r.clone());let empty=RelExpr::FilterEqConst{input:Box::new(r.clone()),column:0,value:Value::Text("absent".into()),equivalence:fold};
    let queries=vec![d.clone(),diff(l.clone(),crossing.clone()),diff(top(l.clone(),2),r.clone()),diff(l.clone(),top(r.clone(),2)),diff(union(l.clone(),l.clone()),r.clone()),diff(l.clone(),union(r.clone(),crossing.clone())),diff(d.clone(),crossing.clone()),diff(witness,r.clone()),diff(l.clone(),l.clone()),diff(l,empty)];
    for (i,q) in queries.iter().enumerate(){q.typecheck(&ctx,&registry).unwrap();let p=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(q,&ctx).unwrap_or_else(||panic!("missing shared rank {i}: {q:?}"));assert!(p.payload_projection.unwrap().structural.unwrap().roles.iter().any(|r|matches!(&r.kind,kernel_query::StructuralRoleKind1134::RankSlice{cut,..} if cut.shared_support1179.is_some())),"no shared rank {i}");}
    (ctx,registry,relations,queries)
}

fn cont1179_shared_rank_case(mode:u64,forced:Option<&std::path::Path>){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=2_215_000+mode*1000;let (ctx,registry,relations,queries)=cont1179_shared_rank_fixture(base);let [a,b,c]=relations;
    let ids=(0..queries.len()).map(|i|MaterializationId::new(u128::from(base)+100+i as u128)).collect::<Vec<_>>();
    let specs=ids.iter().zip(&queries).map(|(&id,q)|RuntimeMaterializationSpec{id,query:q.clone()}).collect::<Vec<_>>();
    let row=cont1171_row;
    let inputs=[vec![row(3,"P",3.),row(1,"A",1.),row(2,"a",2.)],vec![row(1,"a",1.),row(2,"Z",4.),row(4,"q",5.)],vec![row(2,"z",7.),row(1,"A",2.),row(1,"a",8.),row(3,"Q",3.),row(4,"q",9.)]];
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (relation,rows) in relations.into_iter().zip(inputs){model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let mut history=queries.iter().map(|q|q.evaluate(&model,&ctx,&registry).unwrap().into_rows()).collect::<Vec<_>>();
    assert!(!history[0].is_empty());assert!(history[8].is_empty());
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let mut bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let coordinates=|_:usize|true;
    let verify_initial=|i:usize,view:&RuntimeMaterializationState,root:&crate::DirectRelationSetRoot,context:&SemanticContext,expected:&[kernel_query::Row]|{
        let actual=view.output_value(context,&registry).unwrap().into_rows();assert_eq!(actual,expected,"initial/target/cold {i}");
        let RuntimeMaterializationState::DeferredPhysicalObservation(v)=view else{panic!("non-native {i}")};
        if coordinates(i){assert_eq!(v.test_qualified_product_coordinates1133(10000).unwrap(),cont1144_coordinates(&queries[i],root,context,&registry),"coordinate query {i}");}
    };
    for (i,id) in ids.iter().enumerate(){verify_initial(i,bundle.materialization(*id).unwrap(),bundle.physical_direct_root(),&ctx,&history[i]);}
    let physical_image=bundle.durable_physical_checkpoint188().unwrap();let causal=bundle.durable_causal_checkpoint416(&physical_image,&registry).unwrap().unwrap();let durable_specs=bundle.durable_materialization_specs();
    assert!(causal.certify_required_coverage416(&physical_image,&durable_specs,&ctx).is_ok());
    for i in [0,2,4,6,7]{
        let typed=causal.images.iter().find(|image|image.materialization==ids[i]).unwrap();assert!(typed.bytes.starts_with(b"CFJP1136"));
        let frontier=u64::from_le_bytes(typed.bytes[32..40].try_into().unwrap());let payload=&typed.bytes[72..typed.bytes.len()-32];
        let plan=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&queries[i],&ctx).unwrap().payload_projection.unwrap();
        let (axis,last)=plan.structural.as_ref().unwrap().roles.iter().enumerate().rev().find(|(_,r)|matches!(r.kind,kernel_query::StructuralRoleKind1134::Scan{..})).unwrap();
        assert_eq!(plan.branch_counts[axis],2);let record=8*(3+last.width);let generation=payload.len()-2*record+16;
        let mut changed=payload.to_vec();let g=u64::from_le_bytes(changed[generation..generation+8].try_into().unwrap());changed[generation..generation+8].copy_from_slice(&(g+1).to_le_bytes());
        for (f,data) in [(frontier,changed.as_slice()),(frontier+1,payload)]{
            let mut forged=causal.clone();*forged.images.iter_mut().find(|image|image.materialization==ids[i]).unwrap()=kernel_durability::DurableCausalCheckpoint416::encode_key_product1187(&physical_image,ids[i],&queries[i],f,data).unwrap();
            assert!(forged.certify_required_coverage416(&physical_image,&durable_specs,&ctx).is_ok());assert!(bundle.import_causal_checkpoint416(&forged,&physical_image,&registry).is_err(),"forged shared rank {i}");
        }
    }

    bundle.import_causal_checkpoint416(&causal,&physical_image,&registry).unwrap();
    let dir=durable_test_dir(&format!("cont1179-set-{mode}"));let file=forced.map(std::path::Path::to_path_buf).unwrap_or_else(||if mode==0{dir}else{dir.with_extension("cfmd")});
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let pinned=native.snapshot().unwrap();let pinned_values=history.clone();let pinned_coords=queries.iter().map(|q|cont1144_coordinates(q,pinned.physical_direct_root(),&ctx,&registry)).collect::<Vec<_>>();
    let commit=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,context:&SemanticContext,tx:u64,relation:SemanticId,removed:Vec<kernel_query::Row>,created:Vec<kernel_query::Row>,history:&mut Vec<Vec<kernel_query::Row>>|{
        let head=rt.snapshot().unwrap();let rev=head.revision_id();let old=cont1171_rows(&queries,head.physical_direct_root(),rev,context,&registry);let old_coords=queries.iter().map(|q|cont1144_coordinates(q,head.physical_direct_root(),context,&registry)).collect::<Vec<_>>();let source=head.physical_direct_root().relation(relation).unwrap();
        let removed=removed.into_iter().map(|r|{let h=source.occurrence().iter_occurrence_handles_in_logical_order().find(|&h|source.row(h)==Some(r.clone())).unwrap();(h,r)}).collect();
        let effect=rt.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation,removed,updated:vec![],created}]).unwrap();drop(head);
        let DurableRuntimeCommitOutcome::Committed(receipt)=rt.commit_source_issued_finite655(ClientTransactionId::new(u128::from(tx)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};let head=rt.snapshot().unwrap();
        let current=cont1171_rows(&queries,head.physical_direct_root(),head.revision_id(),context,&registry);
        for (i,q) in queries.iter().enumerate(){let (eqs,is_set)=match q.typecheck(context,&registry).unwrap().semantics{RelationSemantics::Bag{column_equivalences}=>(column_equivalences,false),RelationSemantics::Set{column_equivalences}=>(column_equivalences,true)};let key=|r:&kernel_query::Row|kernel_query::canonical_row_key(r,&eqs,context,&registry).unwrap();
            let surplus=|a:&[kernel_query::Row],b:&[kernel_query::Row]|{let mut counts=BTreeMap::new();for r in b{*counts.entry(key(r)).or_insert(0usize)+=1;}a.iter().filter(|r|{let n=counts.entry(key(r)).or_default();if *n>0{*n-=1;false}else{true}}).cloned().collect::<Vec<_>>()};
            let removed=surplus(&old[i],&current[i]);let inserted=surplus(&current[i],&old[i]);
            let current_coords=cont1144_coordinates(q,head.physical_direct_root(),context,&registry);
            let coord_surplus=|a:&[QualifiedProductCoordinate1133],b:&[QualifiedProductCoordinate1133]|{let mut counts=BTreeMap::new();for (_,r) in b{*counts.entry(key(r)).or_insert(0usize)+=1;}a.iter().filter(|(_,r)|{let n=counts.entry(key(r)).or_default();if *n>0{*n-=1;false}else{true}}).cloned().collect::<Vec<_>>()};
            for (negative,expect) in [(false,coord_surplus(&current_coords,&old_coords[i])),(true,coord_surplus(&old_coords[i],&current_coords))]{let mut seen=vec![];let present=delta.visit_product_ranges1128(ids[i],negative,|range|{for rank in 0..range.mass(){seen.push((range.qualified_coordinate_at1133(rank).unwrap(),range.row_at(rank).unwrap()));}});assert!(present||expect.is_empty());assert_eq!(seen,expect,"coordinates {i} neg={negative}");}
            for (negative,expect) in [(false,&inserted),(true,&removed)]{let mut weighted=vec![];delta.visit_weighted_rows(ids[i],negative,|mass,row|weighted.extend(std::iter::repeat_n(row.clone(),mass as usize)));assert_eq!(&weighted,expect,"delta {i} neg={negative}");}
            if is_set{history[i]=current[i].clone();}else{for r in removed{let at=history[i].iter().position(|w|key(w)==key(&r)).unwrap();history[i].remove(at);}history[i].extend(inserted);}
            assert_eq!(head.materialization(ids[i]).unwrap().output_value(context,&registry).unwrap().into_rows(),history[i],"current {i}");
        }
    };
    commit(&native,&ctx,base+20,a,vec![row(3,"P",3.)],vec![row(3,"B",3.)],&mut history);
    commit(&native,&ctx,base+21,b,vec![row(1,"a",1.)],vec![row(3,"p",3.)],&mut history);
    commit(&native,&ctx,base+22,c,vec![row(1,"A",2.)],vec![row(1,"0",1.)],&mut history);
    for (i,id) in ids.iter().enumerate(){assert_eq!(pinned.materialization(*id).unwrap().output_value(&ctx,&registry).unwrap().into_rows(),pinned_values[i]);cont1133_assert_view(pinned.materialization(*id).unwrap(),&pinned_coords[i],&ctx,&registry);}
    let mut target=ctx.clone();target.schema=Schema::new(SchemaRevisionId::new(base+5));
    for id in relations{target.schema.define_relation_with_column_ids(ctx.schema.relation(id).unwrap().clone(),(0..3).map(|col|sid(base+200+col)).collect()).unwrap();}
    let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],relations.into_iter().map(|id|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:id,transform:if id==a||id==c{RelExpr::Union{left:Box::new(RelExpr::Scan(id)),right:Box::new(RelExpr::Scan(id))}}else{RelExpr::Scan(id)}})).collect());
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:ctx.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+8)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+9)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let mut final_history=None;let mut attempts=0;
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+30)),&ctx,&program,&complement,4,true,|attempt,candidate|{
        attempts+=1;let expected=cont1171_rows(&queries,candidate.target.physical_direct_root(),candidate.target.revision_id(),&target,&registry);
        for (i,id) in ids.iter().enumerate(){verify_initial(i,candidate.target.materialization(*id).unwrap(),candidate.target.physical_direct_root(),&target,&expected[i]);}
        if let Some(file)=forced{std::fs::write(file.with_extension("oracle-target1179"),format!("{expected:?}")).unwrap();}final_history=Some(expected);
        if attempt<2{commit(&native,&ctx,base+31+attempt as u64,b,vec![],vec![row(6+attempt as i64,"X",1.)],&mut history);if let Some(file)=forced{std::fs::write(file.with_extension("oracle-source1179"),format!("{history:?}")).unwrap();}}
    }).unwrap();assert_eq!(attempts,3);history=final_history.unwrap();drop(pinned);drop(native);
    let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();for (i,id) in ids.iter().enumerate(){verify_initial(i,head.materialization(*id).unwrap(),head.physical_direct_root(),&target,&history[i]);}};
    let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("CONT1179_SHARED_RANK mode={mode} roots={} attempts={attempts} PASS",queries.len());
}
#[test]
fn cont1179_shared_rank_migration_matrix(){for mode in 0..3{cont1179_shared_rank_case(mode,None);}}

#[test]
#[cfg(target_os="linux")]
fn cont1179_shared_rank_crash_worker(){let Some(file)=std::env::var_os("CFMD_SHARED_RANK_WORKER1179")else{return;};let mode=std::env::var("CFMD_PRODUCT_MODE1127").unwrap().parse().unwrap();cont1179_shared_rank_case(mode,Some(std::path::Path::new(&file)));panic!("missed fault");}
#[cfg(target_os="linux")]
fn cont1179_shared_rank_crash_mode(mode:u64){
    for point in ["extent_reserved","extent_staged","before_prepare","after_prepare","after_commit"]{
        let base=2_215_000u64+mode*1000;let dir=durable_test_dir(&format!("cont1179-crash-{mode}-{point}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};let marker=dir.with_extension("kill1179");
        let mut child=std::process::Command::new(std::env::current_exe().unwrap()).arg("--exact").arg("tests::cont1179_shared_rank_crash_worker").arg("--nocapture").env("CFMD_SHARED_RANK_WORKER1179",&file).env("CFMD_PRODUCT_MODE1127",mode.to_string()).env("CFMD_NATIVE_MIGRATION_FAULT630",point).env("CFMD_NATIVE_MIGRATION_FAULT_ATTEMPT1107","2").env("CFMD_NATIVE_MIGRATION_MARKER630",&marker).spawn().unwrap();
        let until=std::time::Instant::now()+std::time::Duration::from_secs(60);while !marker.is_file(){if let Some(status)=child.try_wait().unwrap(){panic!("worker exited before {mode}/{point}: {status}");}if std::time::Instant::now()>=until{child.kill().unwrap();child.wait().unwrap();panic!("killpoint timeout");}std::thread::sleep(std::time::Duration::from_millis(5));}child.kill().unwrap();child.wait().unwrap();std::fs::remove_file(marker).unwrap();
        let migrated=point=="after_commit";let cold=cont1115_bootstrap_open(&file,mode);let head=cold.snapshot().unwrap();assert_eq!(head.revision_id(),RevisionId::new(base+5+u64::from(migrated)));let ctx=head.source_semantic_context460();let recovered=(0..10).map(|i|head.materialization(MaterializationId::new(u128::from(base)+100+i)).unwrap().output_value(ctx,cold.semantic_registry()).unwrap().into_rows()).collect::<Vec<_>>();
        assert_eq!(format!("{recovered:?}"),std::fs::read_to_string(file.with_extension(if migrated{"oracle-target1179"}else{"oracle-source1179"})).unwrap());assert!(head.root().violation_state().is_zero());drop(head);drop(cold);for ext in ["oracle-source1179","oracle-target1179"]{std::fs::remove_file(file.with_extension(ext)).unwrap();}if mode==0{std::fs::remove_dir_all(file).unwrap();}else{std::fs::remove_file(file).unwrap();}println!("CONT1179_SHARED_RANK_CRASH mode={mode} point={point} PASS");
    }
}
#[test]
#[cfg(target_os="linux")]
fn cont1179_shared_rank_crash_matrix_directory(){cont1179_shared_rank_crash_mode(0);}
#[test]
#[cfg(target_os="linux")]
fn cont1179_shared_rank_crash_matrix_single_file(){cont1179_shared_rank_crash_mode(1);}
#[test]
#[cfg(target_os="linux")]
fn cont1179_shared_rank_crash_matrix_encrypted(){cont1179_shared_rank_crash_mode(2);}

#[test]
fn cont1179_shared_rank_runtime_n4096(){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=2_219_000u64;let (ctx,registry,relations,_)=cont1179_shared_rank_fixture(base);let [a,b,c]=relations;
    let eq=sid(base+1);let fold=sid(base+3);let float=sid(base+4);
    let join=|l,r,lc,rc,e|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:e};
    let project=|input|RelExpr::Project{input:Box::new(input),columns:vec![1,4,7]};
    let l=project(join(join(RelExpr::Scan(a),RelExpr::Scan(b),0,0,eq),RelExpr::Scan(c),3,0,eq));
    let filtered=RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(a)),column:2,value:Value::F64Bits(1f64.to_bits()),equivalence:float};
    let r=project(join(join(filtered,RelExpr::Scan(b),1,1,fold),RelExpr::Scan(c),4,1,fold));
    let diff=RelExpr::Difference{left:Box::new(l),right:Box::new(r)};
    let group=cont1171_group(diff.clone(),vec![],vec![],kernel_query::AggregateSpec::Count{result_equivalence:eq});
    let ids=[100u64,101].map(|i|MaterializationId::new(u128::from(base+i)));let specs=ids.iter().zip([diff,group]).map(|(&id,query)|RuntimeMaterializationSpec{id,query}).collect::<Vec<_>>();
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for relation in relations{
        let rows=(0..4096).map(|i|cont1171_row(1,&format!("T{:02}",i%16),if relation==a&&(i/16)%2==1{2.}else{1.})).collect::<Vec<_>>();
        model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);
    }
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let phase=std::time::Instant::now();let mark=|name:&str| eprintln!("CONT1180_PHASE {name} {:.3}s",phase.elapsed().as_secs_f64());
    mark("build");
    let census=cfmd_allocator::KernelAllocationCensus::snapshot();let start=std::time::Instant::now();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();let build_ms=start.elapsed().as_secs_f64()*1000.;let after=cfmd_allocator::KernelAllocationCensus::snapshot();
    let stats=|view:&RuntimeMaterializationState|{let RuntimeMaterializationState::DeferredPhysicalObservation(v)=view else{panic!("not native shared rank")};v.test_join_runs1126().unwrap()};
    let initial=4096u64.pow(3)-16*128*256*256;let added=256u64*256;let final_mass=initial+added;
    mark("initial_stats");
    let before=stats(bundle.materialization(ids[0]).unwrap());assert_eq!(before.1,initial);
    mark("initial_group");
    cont1171_view(bundle.materialization(ids[1]).unwrap(),&[vec![Value::I64(initial as i64)]],&ctx,&registry,false);
    let source=bundle.physical_direct_root().relation(a).unwrap();let handle=source.occurrence().iter_occurrence_handles_in_logical_order().next().unwrap();assert_eq!(source.row(handle),Some(cont1171_row(1,"T00",1.)));
    mark("create");
    let file=durable_test_dir("cont1179-shared-rank-n4096");let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();mark("checkpoint");full.checkpoint().unwrap();mark("authority");let native=full.into_rowless_authority().unwrap();
    mark("issue");
    let pinned=native.snapshot().unwrap();let rev=pinned.revision_id();let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:a,removed:vec![(handle,cont1171_row(1,"T00",1.))],updated:vec![],created:vec![cont1171_row(1,"T00",2.)]}]).unwrap();
    mark("commit");
    let start=std::time::Instant::now();let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+20)),&effect).unwrap()else{panic!("commit")};let commit_ms=start.elapsed().as_secs_f64()*1000.;let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};
    mark("signed_mass");
    assert_eq!(delta.product_mass1128(ids[0],true),Some(0));assert_eq!(delta.product_mass1128(ids[0],false),Some(added));
    let head=native.snapshot().unwrap();let source=head.physical_direct_root().relation(a).unwrap();let new_handle=source.occurrence().iter_occurrence_handles_in_logical_order().last().unwrap();assert_eq!(source.row(new_handle),Some(cont1171_row(1,"T00",2.)));
    mark("range_address");
    let mut mass=0;assert!(delta.visit_product_ranges1128(ids[0],false,|range|{mass+=range.mass();for p in [0,range.mass()-1]{let coordinates=range.qualified_coordinate_at1133(p).unwrap();assert_eq!(coordinates[0],(0,new_handle));assert_eq!(range.row_at(p).unwrap(),vec![Value::Text("T00".into());3]);}}));assert_eq!(mass,added);
    mark("pinned_stats");
    assert_eq!(stats(pinned.materialization(ids[0]).unwrap()).1,initial);cont1171_view(pinned.materialization(ids[1]).unwrap(),&[vec![Value::I64(initial as i64)]],&ctx,&registry,false);
    mark("current_stats");
    let current=stats(head.materialization(ids[0]).unwrap());assert_eq!(current.1,final_mass);drop(head);drop(pinned);drop(delta);drop(native);
    let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();assert_eq!(stats(head.materialization(ids[0]).unwrap()).1,final_mass);cont1171_view(head.materialization(ids[1]).unwrap(),&[vec![Value::I64(final_mass as i64)]],&ctx,&registry,false);};
    mark("cold_open");
    let cold=cont1115_bootstrap_open(&file,0);mark("cold_verify");verify(&cold);mark("cold_checkpoint");cold.checkpoint_rowless458().unwrap();mark("compact");cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);mark("reopen");let cold=cont1115_bootstrap_open(&file,0);mark("reopen_verify");verify(&cold);drop(cold);std::fs::remove_dir_all(file).unwrap();
    println!("CONT1179_SHARED_RANK_N4096 input_mass={} projected_classes=4096 intersection=16 selected={initial}->{final_mass} build_ms={build_ms:.3} commit_ms={commit_ms:.3} native_requested={} before={before:?} after={current:?} PASS",4096u64.pow(3),after.native.requested_bytes-census.native.requested_bytes);
}

#[test]
fn cont1186_zero_column_physical_scan(){
    use crate::SourceIssuedFiniteRelationEdit657;
    for mode in 0..3u64 {
        let base=2_418_000+mode*1000;
        let bag=sid(base+1);let set=sid(base+2);
        let mut schema=Schema::new(SchemaRevisionId::new(base));
        schema.define_relation(RelationDef{id:bag,columns:vec![],semantics:RelationSemantics::Bag{column_equivalences:vec![]}}).unwrap();
        schema.define_relation(RelationDef{id:set,columns:vec![],semantics:RelationSemantics::Set{column_equivalences:vec![]}}).unwrap();
        let registry=SemanticRegistry::default();let ctx=SemanticContext{schema,environment:SemanticEnvironment::new(SemanticEnvId::new(base))};
        let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
        for (relation,rows) in [(bag,vec![vec![];3]),(set,vec![vec![]])]{
            model.relations.insert(relation,rows.clone());let layout=LayoutBinding{id:LayoutId(u128::from(base)+relation.raw()),family:LayoutFamily::Columnar};
            let data=NativeRelation::typed_from_rows(&rows,&[]).unwrap();assert_eq!(crate::native_relation::native_row_count(&data),rows.len());
            physical.install(relation,layout,data).unwrap();layouts.insert(relation,layout);
        }
        let queries=[RelExpr::Scan(bag),RelExpr::Scan(set)];
        let ids=[MaterializationId::new(u128::from(base)+100),MaterializationId::new(u128::from(base)+101)];
        let specs=ids.iter().zip(&queries).map(|(&id,query)|RuntimeMaterializationSpec{id,query:query.clone()}).collect::<Vec<_>>();
        let revision=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
        let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
        let verify=|candidate:&RuntimeRevisionBundle,context:&SemanticContext,masses:[usize;2]|{
            for (i,relation) in [bag,set].into_iter().enumerate(){
                let root=candidate.physical_direct_root().relation(relation).unwrap();let handles=root.occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>();assert_eq!(handles.len(),masses[i]);assert!(handles.iter().all(|&h|root.row(h)==Some(vec![])));
                assert_eq!(candidate.materialization(ids[i]).unwrap().output_value(context,&registry).unwrap().into_rows(),vec![vec![];masses[i]]);
            }
        };
        verify(&bundle,&ctx,[3,1]);
        let file=durable_test_dir(&format!("cont1186-zero-column-{mode}"));let file=if mode==0{file}else{file.with_extension("cfmd")};
        let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
        let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
        let pinned=native.snapshot().unwrap();let rev=pinned.revision_id();let old=pinned.physical_direct_root().relation(bag).unwrap().occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>();
        let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:bag,removed:vec![(old[0],vec![])],updated:vec![],created:vec![vec![],vec![]]}]).unwrap();
        let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base)+20),&effect).unwrap()else{panic!("commit")};
        let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};
        let mut inserted=0;delta.visit_weighted_rows(ids[0],false,|mass,row|{assert!(row.is_empty());inserted+=mass;});assert_eq!(inserted,1);
        let head=native.snapshot().unwrap();let handles=head.physical_direct_root().relation(bag).unwrap().occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>();assert_eq!(handles.len(),4);assert_eq!(&handles[..2],&old[1..]);assert!(!handles.contains(&old[0]));
        assert_eq!(head.materialization(ids[0]).unwrap().output_value(&ctx,&registry).unwrap().into_rows(),vec![vec![];4]);assert_eq!(pinned.materialization(ids[0]).unwrap().output_value(&ctx,&registry).unwrap().into_rows(),vec![vec![];3]);drop(head);drop(pinned);drop(native);
        let verify_cold=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();let root=head.physical_direct_root().relation(bag).unwrap();assert_eq!(root.occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>(),handles);assert!(handles.iter().all(|&h|root.row(h)==Some(vec![])));assert_eq!(head.materialization(ids[0]).unwrap().output_value(&ctx,&registry).unwrap().into_rows(),vec![vec![];4]);assert_eq!(head.materialization(ids[1]).unwrap().output_value(&ctx,&registry).unwrap().into_rows(),vec![vec![]]);};
        let cold=cont1115_bootstrap_open(&file,mode);verify_cold(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify_cold(&cold);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
        println!("CONT1186_ZERO_COLUMN_SCAN mode={mode} Bag=3->4 Set=1 PASS");
    }
}

#[test]
fn cont1187_zero_column_composed_migration(){for mode in 0..3{cont1188_zero_column_case(mode,None);}}

fn cont1188_zero_column_case(mode:u64,forced:Option<&std::path::Path>){
    use crate::SourceIssuedFiniteRelationEdit657;
        let base=2_419_000+mode*1000;
        let [a,b,s,t,w]=[1,2,3,4,6].map(|i|sid(base+i));let eq=sid(base+5);
        let mut registry=SemanticRegistry::default();let mut env=SemanticEnvironment::new(SemanticEnvId::new(base));env.pin_module(eq,registry.install_equivalence(EquivalenceModule::I64Exact));
        let mut schema=Schema::new(SchemaRevisionId::new(base));
        for (relation,set) in [(a,false),(b,false),(s,true),(t,true)]{schema.define_relation(RelationDef{id:relation,columns:vec![],semantics:if set{RelationSemantics::Set{column_equivalences:vec![]}}else{RelationSemantics::Bag{column_equivalences:vec![]}}}).unwrap();}
        schema.define_relation(RelationDef{id:w,columns:vec![TypeExpr::Scalar(ScalarType::I64)],semantics:RelationSemantics::Bag{column_equivalences:vec![eq]}}).unwrap();
        let ctx=SemanticContext{schema,environment:env};let scan=RelExpr::Scan;
        let union=|l,r|RelExpr::Union{left:Box::new(l),right:Box::new(r)};
        let diff=|l,r|RelExpr::Difference{left:Box::new(l),right:Box::new(r)};
        let distinct=|q|RelExpr::Distinct{input:Box::new(q),column_equivalences:vec![]};
        let count=|q|cont1171_group(q,vec![],vec![],kernel_query::AggregateSpec::Count{result_equivalence:eq});
        let queries=vec![union(scan(a),scan(b)),diff(scan(a),scan(b)),diff(union(scan(a),scan(b)),scan(b)),cont1171_promote(distinct(scan(a))),cont1171_promote(scan(s)),cont1171_promote(union(scan(s),scan(t))),cont1171_promote(diff(scan(s),scan(t))),count(union(scan(a),scan(b))),distinct(scan(a)),union(scan(s),scan(t)),diff(scan(s),scan(t)),count(scan(s)),diff(union(scan(a),RelExpr::Project{input:Box::new(scan(w)),columns:vec![]}),scan(b))];
        let coordinates=|i:usize|i<5||i==12;
        let ids=(0..queries.len()).map(|i|MaterializationId::new(u128::from(base)+100+i as u128)).collect::<Vec<_>>();
        let specs=ids.iter().zip(&queries).map(|(&id,q)|RuntimeMaterializationSpec{id,query:q.clone()}).collect::<Vec<_>>();
        for (i,q) in queries.iter().enumerate(){q.typecheck(&ctx,&registry).unwrap();assert!(kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(q,&ctx).or_else(||kernel_query::WorkloadSelectedObservationPlan::native_set_plan1173(q,&ctx)).is_some(),"missing zero-column route {i}");}
        let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
        for (r,n) in [(a,3),(b,1),(s,1),(t,0)]{let rows=vec![vec![];n];model.relations.insert(r,rows.clone());let layout=LayoutBinding{id:LayoutId(u128::from(base)+r.raw()),family:LayoutFamily::Columnar};physical.install(r,layout,NativeRelation::typed_from_rows(&rows,&[]).unwrap()).unwrap();layouts.insert(r,layout);}
        let rows=vec![vec![Value::I64(7)],vec![Value::I64(8)]];model.relations.insert(w,rows.clone());let layout=LayoutBinding{id:LayoutId(u128::from(base)+w.raw()),family:LayoutFamily::Columnar};physical.install(w,layout,NativeRelation::typed_from_rows(&rows,&[TypeExpr::Scalar(ScalarType::I64)]).unwrap()).unwrap();layouts.insert(w,layout);
        let mut history=queries.iter().map(|q|q.evaluate(&model,&ctx,&registry).unwrap().into_rows()).collect::<Vec<_>>();
        let rev=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
        let mut bundle=RuntimeRevisionBundle::build(rev,physical,layouts,&specs,&registry).unwrap();
        let mut coordinate_history=queries.iter().enumerate().map(|(i,q)|if coordinates(i){cont1144_coordinates(q,bundle.physical_direct_root(),&ctx,&registry)}else{vec![]}).collect::<Vec<_>>();
        macro_rules! verify {($candidate:expr,$context:expr,$history:expr,$check_coords:expr)=>{{
            let candidate=$candidate;let context=$context;let history=$history;
            for (i,id) in ids.iter().enumerate(){let v=candidate.materialization(*id).unwrap();assert_eq!(v.output_value(context,&registry).unwrap().into_rows(),history[i],"zero-column root {i}");if coordinates(i){cont1133_assert_view(v,&($check_coords)[i],context,&registry);}}
        }}}
        verify!(&bundle,&ctx,&history,&coordinate_history);
        let physical_image=bundle.durable_physical_checkpoint188().unwrap();let causal=bundle.durable_causal_checkpoint416(&physical_image,&registry).unwrap().unwrap();let durable_specs=bundle.durable_materialization_specs();
        assert!(causal.certify_required_coverage416(&physical_image,&durable_specs,&ctx).is_ok());
        let product=causal.images.iter().find(|image|image.materialization==ids[0]).unwrap();assert!(product.bytes.starts_with(b"CFJP1136"));
        let frontier=u64::from_le_bytes(product.bytes[32..40].try_into().unwrap());let payload=&product.bytes[72..product.bytes.len()-32];
        let mut wrong_ctx=ctx.clone();wrong_ctx.schema=Schema::new(ctx.schema.revision);
        for r in [a,b,s,t]{wrong_ctx.schema.define_relation(RelationDef{id:r,columns:vec![],semantics:RelationSemantics::Set{column_equivalences:vec![]}}).unwrap();}
        wrong_ctx.schema.define_relation(ctx.schema.relation(w).unwrap().clone()).unwrap();
        assert!(causal.validate416(&physical_image,&durable_specs).is_ok());assert!(causal.validate_typed1177(&physical_image,&durable_specs,&wrong_ctx).is_err());
        let mut forged=causal.clone();let mut wrong_specs=durable_specs.clone();wrong_specs.iter_mut().find(|spec|spec.id==ids[0]).unwrap().query=scan(a);
        *forged.images.iter_mut().find(|image|image.materialization==ids[0]).unwrap()=kernel_durability::DurableCausalCheckpoint416::encode_key_product1187(&physical_image,ids[0],&scan(a),frontier,payload).unwrap();
        assert!(forged.validate416(&physical_image,&wrong_specs).is_ok());assert!(forged.validate_typed1177(&physical_image,&wrong_specs,&ctx).is_err());
        assert!(kernel_durability::DurableCausalCheckpoint416::issue_key_product1187(&physical_image,ids[0],&scan(a),&ctx,frontier,payload).is_err());
        let mut forged=causal.clone();*forged.images.iter_mut().find(|image|image.materialization==ids[0]).unwrap()=kernel_durability::DurableCausalCheckpoint416::encode_key_product1187(&physical_image,ids[0],&queries[0],frontier+1,payload).unwrap();
        assert!(forged.validate_typed1177(&physical_image,&durable_specs,&ctx).is_ok());assert!(bundle.import_causal_checkpoint416(&forged,&physical_image,&registry).is_err());bundle.import_causal_checkpoint416(&causal,&physical_image,&registry).unwrap();
        let dir=durable_test_dir(&format!("cont1187-zero-column-{mode}"));let file=forced.map(std::path::Path::to_path_buf).unwrap_or_else(||if mode==0{dir}else{dir.with_extension("cfmd")});
        let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
        let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();let pinned=native.snapshot().unwrap();let pinned_values=history.clone();let pinned_coordinates=coordinate_history.clone();
        let commit=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,context:&SemanticContext,tx:u64,r:SemanticId,remove:usize,insert:usize,history:&mut Vec<Vec<kernel_query::Row>>,coordinate_history:&mut Vec<Vec<QualifiedProductCoordinate1133>>|{
            let head=rt.snapshot().unwrap();let rev=head.revision_id();let old=cont1171_rows(&queries,head.physical_direct_root(),rev,context,&registry);let old_coords=queries.iter().enumerate().map(|(i,q)|coordinates(i).then(||cont1144_coordinates(q,head.physical_direct_root(),context,&registry))).collect::<Vec<_>>();
            let root=head.physical_direct_root().relation(r).unwrap();let removed=root.occurrence().iter_occurrence_handles_in_logical_order().take(remove).map(|h|(h,vec![])).collect::<Vec<_>>();assert_eq!(removed.len(),remove);
            let effect=rt.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:r,removed,updated:vec![],created:vec![vec![];insert]}]).unwrap();drop(head);
            let DurableRuntimeCommitOutcome::Committed(receipt)=rt.commit_source_issued_finite655(ClientTransactionId::new(u128::from(tx)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};let head=rt.snapshot().unwrap();let current=cont1171_rows(&queries,head.physical_direct_root(),head.revision_id(),context,&registry);
            for i in 0..queries.len(){let remove=|x:&[kernel_query::Row],y:&[kernel_query::Row]|{let mut used=vec![false;y.len()];x.iter().filter(|row|if let Some(i)=y.iter().enumerate().position(|(i,r)|!used[i]&&r==*row){used[i]=true;false}else{true}).cloned().collect::<Vec<_>>()};
                for (negative,expected) in [(false,remove(&current[i],&old[i])),(true,remove(&old[i],&current[i]))]{let mut got=vec![];delta.visit_weighted_rows(ids[i],negative,|mass,row|got.extend(std::iter::repeat_n(row.clone(),mass as usize)));assert_eq!(got,expected,"zero-column delta {i} neg={negative}");
                    if coordinates(i){let now=cont1144_coordinates(&queries[i],head.physical_direct_root(),context,&registry);let (x,y)=if negative{(old_coords[i].as_ref().unwrap(),&now)}else{(&now,old_coords[i].as_ref().unwrap())};let expected=x.iter().skip(y.len()).cloned().collect::<Vec<_>>();let mut got=vec![];let present=delta.visit_product_ranges1128(ids[i],negative,|range|{for rank in 0..range.mass(){got.push((range.qualified_coordinate_at1133(rank).unwrap(),range.row_at(rank).unwrap()));}});assert!(present||expected.is_empty());assert_eq!(got,expected,"zero-column signed coordinates {i} neg={negative}");}
                }
                assert_eq!(head.materialization(ids[i]).unwrap().output_value(context,&registry).unwrap().into_rows(),current[i],"zero-column commit {i}");
                if coordinates(i){let now=cont1144_coordinates(&queries[i],head.physical_direct_root(),context,&registry);let old=old_coords[i].as_ref().unwrap();let removed=old.len().saturating_sub(now.len());coordinate_history[i].drain(..removed);coordinate_history[i].extend(now.into_iter().skip(old.len()));cont1133_assert_view(head.materialization(ids[i]).unwrap(),&coordinate_history[i],context,&registry);}
            }*history=current;
        };
        commit(&native,&ctx,base+20,a,1,2,&mut history,&mut coordinate_history);commit(&native,&ctx,base+21,t,0,1,&mut history,&mut coordinate_history);commit(&native,&ctx,base+22,s,1,0,&mut history,&mut coordinate_history);
        verify!(&pinned,&ctx,&pinned_values,&pinned_coordinates);
        let write_oracle=|extension:&str,values:&Vec<Vec<kernel_query::Row>>,coordinates:&Vec<Vec<QualifiedProductCoordinate1133>>|{
            if let Some(file)=forced{std::fs::write(file.with_extension(extension),format!("{values:?}\n{coordinates:?}")).unwrap();}
        };
        write_oracle("oracle-source1188",&history,&coordinate_history);
        let mut target=ctx.clone();target.schema=Schema::new(SchemaRevisionId::new(base+5));for r in [a,b,s,t]{target.schema.define_relation(ctx.schema.relation(r).unwrap().clone()).unwrap();}target.schema.define_relation(RelationDef{id:w,columns:vec![],semantics:RelationSemantics::Bag{column_equivalences:vec![]}}).unwrap();
        let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],vec![kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:w,transform:union(scan(a),scan(a))})]);
        let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:ctx.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+8)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+9)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
        let mut attempts=0;let mut final_history=None;let mut final_coordinates=None;
        native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+30)),&ctx,&program,&complement,4,true,|attempt,candidate|{
            attempts+=1;let root=candidate.target.physical_direct_root();assert_eq!(root.relation(w).unwrap().occurrence().iter_occurrence_handles_in_logical_order().count(),2*root.relation(a).unwrap().occurrence().iter_occurrence_handles_in_logical_order().count());let expected=cont1171_rows(&queries,root,candidate.target.revision_id(),&target,&registry);let mut expected_coordinates=coordinate_history.clone();expected_coordinates[12]=cont1144_coordinates(&queries[12],root,&target,&registry);verify!(&candidate.target,&target,&expected,&expected_coordinates);write_oracle("oracle-target1188",&expected,&expected_coordinates);final_history=Some(expected);final_coordinates=Some(expected_coordinates);
            if attempt<2{commit(&native,&ctx,base+31+attempt as u64,a,0,1,&mut history,&mut coordinate_history);write_oracle("oracle-source1188",&history,&coordinate_history);}
        }).unwrap();assert_eq!(attempts,3);history=final_history.unwrap();coordinate_history=final_coordinates.unwrap();drop(pinned);drop(native);
        let cold=cont1115_bootstrap_open(&file,mode);verify!(&cold.snapshot().unwrap(),&target,&history,&coordinate_history);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify!(&cold.snapshot().unwrap(),&target,&history,&coordinate_history);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
        println!("CONT1187_ZERO_COLUMN mode={mode} roots={} attempts={attempts} PASS",queries.len());
 }

#[cfg(target_os="linux")]
#[test]
fn cont1188_zero_column_crash_worker(){let Some(file)=std::env::var_os("CFMD_ZERO_COLUMN_WORKER1188")else{return;};let mode=std::env::var("CFMD_PRODUCT_MODE1127").unwrap().parse().unwrap();cont1188_zero_column_case(mode,Some(std::path::Path::new(&file)));panic!("missed zero-column fault");}

#[cfg(target_os="linux")]
fn cont1188_zero_column_crash_impl(mode:u64){
    for point in ["extent_reserved","extent_staged","before_prepare","after_prepare","after_commit"]{
        let base=2_419_000+mode*1000;let dir=durable_test_dir(&format!("cont1188-zero-column-crash-{mode}-{point}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};let marker=dir.with_extension("kill1188");
        let mut child=std::process::Command::new(std::env::current_exe().unwrap()).arg("--exact").arg("tests::cont1188_zero_column_crash_worker").arg("--nocapture").env("CFMD_ZERO_COLUMN_WORKER1188",&file).env("CFMD_PRODUCT_MODE1127",mode.to_string()).env("CFMD_NATIVE_MIGRATION_FAULT630",point).env("CFMD_NATIVE_MIGRATION_FAULT_ATTEMPT1107","2").env("CFMD_NATIVE_MIGRATION_MARKER630",&marker).spawn().unwrap();
        let until=std::time::Instant::now()+std::time::Duration::from_secs(60);
        while !marker.is_file(){if let Some(status)=child.try_wait().unwrap(){panic!("zero-column worker exited before {mode}/{point}: {status}");}if std::time::Instant::now()>=until{child.kill().unwrap();child.wait().unwrap();panic!("zero-column killpoint timeout {mode}/{point}");}std::thread::sleep(std::time::Duration::from_millis(5));}
        child.kill().unwrap();child.wait().unwrap();std::fs::remove_file(marker).unwrap();
        let migrated=point=="after_commit";
        let expected=std::fs::read_to_string(file.with_extension(if migrated{"oracle-target1188"}else{"oracle-source1188"})).unwrap();
        let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{
            let head=rt.snapshot().unwrap();assert_eq!(head.revision_id(),RevisionId::new(base+5+u64::from(migrated)));let context=head.source_semantic_context460();assert_eq!(context.schema.revision,SchemaRevisionId::new(base+if migrated{5}else{0}));assert!(head.root().violation_state().is_zero());
            let mut rows=Vec::new();let mut coordinates=Vec::new();
            for i in 0..13{let view=head.materialization(MaterializationId::new(u128::from(base)+100+i)).unwrap();rows.push(view.output_value(context,rt.semantic_registry()).unwrap().into_rows());let RuntimeMaterializationState::DeferredPhysicalObservation(v)=view else{panic!("non-native {i}");};coordinates.push(if i<5||i==12{v.test_qualified_product_coordinates1133(1000).unwrap()}else{vec![]});}
            assert_eq!(format!("{rows:?}\n{coordinates:?}"),expected,"zero-column recovered {mode}/{point}");
        };
        let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);
        if point=="after_prepare" {
            let tx=ClientTransactionId::new(u128::from(base+30));
            cold.retire_recovered_prepare633(tx).unwrap();verify(&cold);
            assert!(cold.retire_recovered_prepare633(tx).is_err());
        }
        cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);drop(cold);
        for extension in ["oracle-source1188","oracle-target1188"]{std::fs::remove_file(file.with_extension(extension)).unwrap();}if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
        println!("CONT1188_ZERO_COLUMN_CRASH mode={mode} point={point} PASS");
    }
}
#[cfg(target_os="linux")]
#[test]
fn cont1188_zero_column_crash_directory(){cont1188_zero_column_crash_impl(0);}
#[cfg(target_os="linux")]
#[test]
fn cont1188_zero_column_crash_single_file(){cont1188_zero_column_crash_impl(1);}
#[cfg(target_os="linux")]
#[test]
fn cont1188_zero_column_crash_encrypted(){cont1188_zero_column_crash_impl(2);}

#[cfg(target_os="linux")]
#[test]
fn cont1187_order_crash_directory(){cont1185_order_crash_matrix_impl(true,0..1);}
#[cfg(target_os="linux")]
#[test]
fn cont1187_order_crash_single_file(){cont1185_order_crash_matrix_impl(true,1..2);}
#[cfg(target_os="linux")]
#[test]
fn cont1187_order_crash_encrypted(){cont1185_order_crash_matrix_impl(true,2..3);}

#[test]
fn cont1188_sparse_scan_n4096(){
    use crate::{SourceIssuedFiniteRelationEdit657,runtime_impl::DeferredPhysicalObservation413};
    let base=2_433_000u64;let (mut ctx,mut registry,[a,b,c],_)=cont1171_fixture(base);
    let eq=sid(base+1);let ordering=sid(base+70);ctx.environment.pin_module(ordering,registry.install_ordering(kernel_semantics::OrderingModule::TextAsciiCaseInsensitive));
    let join=|l,r,lc,rc|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:eq};
    let tree=join(join(RelExpr::Scan(a),RelExpr::Scan(b),0,0),RelExpr::Scan(c),3,0);
    let bag=RelExpr::FilterOrderConst{input:Box::new(tree),column:7,ordering,value:Value::Text("A".into()),comparison:kernel_query::OrderComparison::LessOrEqual};
    let group=cont1171_group(bag.clone(),vec![],vec![],kernel_query::AggregateSpec::Count{result_equivalence:eq});
    let queries=[bag,group];let ids=[100u64,101].map(|i|MaterializationId::new(u128::from(base+i)));
    assert!(kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&queries[0],&ctx).is_some());assert!(kernel_query::WorkloadSelectedObservationPlan::native_set_plan1173(&queries[1],&ctx).is_some());
    let specs=ids.iter().zip(&queries).map(|(&id,query)|RuntimeMaterializationSpec{id,query:query.clone()}).collect::<Vec<_>>();
    let row=|text:&str|cont1171_row(1,text,1.);
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (relation,rows) in [(a,vec![row("L")]),(b,vec![row("M")]),(c,(0..4096).map(|i|row(if i==1{"A"}else{"Z"})).collect())]{model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let rev=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let bundle=RuntimeRevisionBundle::build(rev,physical,layouts,&specs,&registry).unwrap();
    let file=durable_test_dir("cont1188-sparse-scan");let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let pinned=native.snapshot().unwrap();let handles=pinned.physical_direct_root().relation(c).unwrap().occurrence().iter_occurrence_handles_in_logical_order().collect::<Vec<_>>();
    fn get(v:&RuntimeMaterializationState)->&DeferredPhysicalObservation413{let RuntimeMaterializationState::DeferredPhysicalObservation(v)=v else{panic!("payload")};v}
    // Same-locator raw updates, admission, equal folded ordering but raw-exact output, and a mixed retirement/birth edge.
    let edits=[(vec![],vec![(handles[0],row("Z"),row("Y"))],vec![]),(vec![],vec![(handles[0],row("Y"),row("A"))],vec![]),(vec![],vec![(handles[0],row("A"),row("a"))],vec![]),(vec![(handles[1],row("A"))],vec![],vec![row("0"),row("Z")])];
    let mut expected_bag=cont1144_coordinates(&queries[0],pinned.physical_direct_root(),&ctx,&registry);
    for (i,(removed,updated,created)) in edits.into_iter().enumerate(){
        let old=native.snapshot().unwrap();let rev=old.revision_id();let old_values=cont1171_rows(&queries,old.physical_direct_root(),rev,&ctx,&registry);
        DeferredPhysicalObservation413::test_scan_rows1188();
        let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:c,removed,updated,created}]).unwrap();
        let issue_visits=DeferredPhysicalObservation413::test_scan_rows1188();
        let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base)+20+i as u128),&effect).unwrap()else{panic!("commit")};
        let commit_visits=DeferredPhysicalObservation413::test_scan_rows1188();let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};
        let head=native.snapshot().unwrap();let current=cont1144_coordinates(&queries[0],head.physical_direct_root(),&ctx,&registry);
        let (eqs,_)=match queries[0].typecheck(&ctx,&registry).unwrap().semantics{RelationSemantics::Bag{column_equivalences}=>(column_equivalences,false),_=>panic!("bag")};
        let key=|v:&kernel_query::Row|kernel_query::canonical_row_key(v,&eqs,&ctx,&registry).unwrap();
        let surplus=|a:&Vec<QualifiedProductCoordinate1133>,b:&Vec<QualifiedProductCoordinate1133>|{let mut counts=BTreeMap::new();for (_,r) in b{*counts.entry(key(r)).or_insert(0usize)+=1;}a.iter().filter(|(_,r)|{let n=counts.entry(key(r)).or_default();if *n>0{*n-=1;false}else{true}}).cloned().collect::<Vec<_>>()};
        let prev=cont1144_coordinates(&queries[0],old.physical_direct_root(),&ctx,&registry);let positives=surplus(&current,&prev);let negatives=surplus(&prev,&current);
        let mut actual=vec![];assert!(delta.visit_product_ranges1128(ids[0],false,|range|for k in 0..range.mass(){actual.push((range.qualified_coordinate_at1133(k).unwrap(),range.row_at(k).unwrap()));}));assert_eq!(actual,positives);
        assert_eq!(delta.product_mass1128(ids[0],true),Some(negatives.len() as u64));
        for (_,r) in negatives{let at=expected_bag.iter().position(|(_,v)|key(v)==key(&r)).unwrap();expected_bag.remove(at);}expected_bag.extend(positives);
        cont1133_assert_view(head.materialization(ids[0]).unwrap(),&expected_bag,&ctx,&registry);
        let expected=cont1171_rows(&queries,head.physical_direct_root(),head.revision_id(),&ctx,&registry);assert_eq!(head.materialization(ids[1]).unwrap().output_value(&ctx,&registry).unwrap().into_rows(),expected[1]);
        assert_eq!(old.materialization(ids[1]).unwrap().output_value(&ctx,&registry).unwrap().into_rows(),old_values[1]);
        let reuse=ids.map(|id|get(head.materialization(id).unwrap()).test_endpoint_reuse1188(get(old.materialization(id).unwrap())));
        if i==0{assert!(reuse.iter().all(|&(shared,total,tree)|shared==total&&tree));assert_eq!(delta.product_mass1128(ids[0],false),Some(0));}
        else{assert!(reuse.iter().all(|&(shared,total,_)|shared>0&&shared<total));}
        assert!(issue_visits+commit_visits<=64,"nonlocal scan encoding: {issue_visits}/{commit_visits}");
        println!("CONT1188_SPARSE step={i} issue_rows={issue_visits} commit_rows={commit_visits} reuse={reuse:?} PASS");
    }
    let expected=cont1171_rows(&queries,pinned.physical_direct_root(),pinned.revision_id(),&ctx,&registry);for (i,id) in ids.iter().enumerate(){assert_eq!(pinned.materialization(*id).unwrap().output_value(&ctx,&registry).unwrap().into_rows(),expected[i]);}drop(pinned);drop(native);
    let verify_cold=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();cont1133_assert_view(head.materialization(ids[0]).unwrap(),&expected_bag,&ctx,&registry);let expected=cont1171_rows(&queries,head.physical_direct_root(),head.revision_id(),&ctx,&registry);assert_eq!(head.materialization(ids[1]).unwrap().output_value(&ctx,&registry).unwrap().into_rows(),expected[1]);};
    let cold=cont1115_bootstrap_open(&file,0);verify_cold(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,0);verify_cold(&cold);drop(cold);std::fs::remove_dir_all(file).unwrap();
}

#[test]
fn cont1192_projected_control_rolling_n4096_directory(){cont1192_projected_control_rolling_case(0);}
#[test]
fn cont1192_projected_control_rolling_n4096_single_file(){cont1192_projected_control_rolling_case(1);}
#[test]
fn cont1192_projected_control_rolling_n4096_encrypted(){cont1192_projected_control_rolling_case(2);}
fn cont1192_projected_control_rolling_case(mode:u64){
    use crate::{SourceIssuedFiniteRelationEdit657,runtime_impl::{take_projected_control_work1192,DeferredPhysicalObservation413}};
    use kernel_query::StructuralRoleKind1134;
    let base=2_449_000+mode*1000;let (ctx,registry,relations,_)=cont1171_fixture(base);let [a,b,c]=relations;
    let eq=sid(base+1);let fold=sid(base+3);let n=4096usize;
    let union=|l,r|RelExpr::Union{left:Box::new(l),right:Box::new(r)};
    let project=|q|RelExpr::Project{input:Box::new(q),columns:vec![1]};
    let query=RelExpr::JoinEq{left:Box::new(project(union(RelExpr::Scan(a),RelExpr::Scan(b)))),right:Box::new(project(RelExpr::Scan(c))),left_column:0,right_column:0,equivalence:fold};
    let plan=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&query,&ctx).unwrap().payload_projection.unwrap();
    let structural=plan.structural.as_ref().unwrap();assert!(structural.roles.iter().any(|r|matches!(r.kind,StructuralRoleKind1134::Mux{..})));assert!(structural.roles.iter().any(|r|matches!(r.kind,StructuralRoleKind1134::SemanticKey{..})));
    let id=MaterializationId::new(u128::from(base+100));let specs=[RuntimeMaterializationSpec{id,query:query.clone()}];
    let row=cont1171_row;let arows=(0..n).map(|p|row(p as i64,&format!("V{p:04}"),1.)).collect::<Vec<_>>();
    let brows=vec![row(10,"v0000",2.),row(11,"v0001",2.),row(12,"Keep",2.)];let crows=vec![row(0,"v0000",3.),row(1,"v0001",3.),row(2,"v0002",3.),row(3,"new",3.)];
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (relation,rows) in relations.into_iter().zip([arows,brows,crows]){model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    take_projected_control_work1192();let start=std::time::Instant::now();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();let build_ms=start.elapsed().as_secs_f64()*1000.;let initial_work=take_projected_control_work1192();assert!(initial_work.full_classes>=n);
    let coordinates=|root:&crate::DirectRelationSetRoot,context:&SemanticContext|cont1144_coordinates(&query,root,context,&registry);
    let mut history=coordinates(bundle.physical_direct_root(),&ctx);assert_eq!(history.len(),5);cont1133_assert_view(bundle.materialization(id).unwrap(),&history,&ctx,&registry);
    let dir=durable_test_dir(&format!("cont1192-projected-control-{mode}"));let file=if mode==0{dir}else{dir.with_extension("cfmd")};
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();let pinned=native.snapshot().unwrap();let pinned_history=history.clone();
    let edit=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,tx:u64,r:SemanticId,removed:kernel_query::Row,created:kernel_query::Row,history:&mut Vec<QualifiedProductCoordinate1133>|{
        let head=rt.snapshot().unwrap();let rev=head.revision_id();let old=coordinates(head.physical_direct_root(),&ctx);let root=head.physical_direct_root().relation(r).unwrap();let h=root.occurrence().iter_occurrence_handles_in_logical_order().find(|&h|root.row(h)==Some(removed.clone())).unwrap();
        take_projected_control_work1192();let census=cfmd_allocator::KernelAllocationCensus::snapshot();let begin=std::time::Instant::now();
        let effect=rt.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:r,removed:vec![(h,removed)],updated:vec![],created:vec![created]}]).unwrap();drop(head);
        let DurableRuntimeCommitOutcome::Committed(receipt)=rt.commit_source_issued_finite655(ClientTransactionId::new(u128::from(tx)),&effect).unwrap()else{panic!("commit")};let elapsed=begin.elapsed().as_secs_f64()*1000.;let after=cfmd_allocator::KernelAllocationCensus::snapshot();let work=take_projected_control_work1192();assert!(work.patches>0&&work.presence_changes>0&&work.row_changes>0,"{work:?}");
        let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};let head=rt.snapshot().unwrap();let current=coordinates(head.physical_direct_root(),&ctx);
        let surplus=|x:&[QualifiedProductCoordinate1133],y:&[QualifiedProductCoordinate1133]|{let mut used=vec![false;y.len()];x.iter().filter(|(_,r)|if let Some(i)=y.iter().enumerate().position(|(i,(_,v))|!used[i]&&v==r){used[i]=true;false}else{true}).cloned().collect::<Vec<_>>()};
        let removed=surplus(&old,&current);let inserted=surplus(&current,&old);
        for (negative,expected) in [(true,&removed),(false,&inserted)]{let mut actual=vec![];let present=delta.visit_product_ranges1128(id,negative,|range|{for i in 0..range.mass(){actual.push((range.qualified_coordinate_at1133(i).unwrap(),range.row_at(i).unwrap()));}});assert!(present||expected.is_empty());assert_eq!(&actual,expected);}
        for (_,r) in removed{let at=history.iter().position(|(_,v)|v==&r).unwrap();history.remove(at);}history.extend(inserted);cont1133_assert_view(head.materialization(id).unwrap(),history,&ctx,&registry);
        println!("CONT1192_ROLLING_EDIT mode={mode} tx={tx} ms={elapsed:.3} work={work:?} persistent_requested={} metadata_requested={} native_requested={}",after.persistent.requested_bytes-census.persistent.requested_bytes,after.metadata.requested_bytes-census.metadata.requested_bytes,after.native.requested_bytes-census.native.requested_bytes);
    };
    edit(&native,base+20,a,row(0,"V0000",1.),row(0,"NEW",1.),&mut history);
    let mut target=ctx.clone();target.schema=Schema::new(SchemaRevisionId::new(base+5));for r in relations{target.schema.define_relation_with_column_ids(ctx.schema.relation(r).unwrap().clone(),(0..3).map(|col|sid(base+200+col)).collect()).unwrap();}
    let duplicate=RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(a)),column:0,value:Value::I64(2),equivalence:eq};
    let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],relations.into_iter().map(|relation|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:relation,transform:if relation==a{union(RelExpr::Scan(a),duplicate.clone())}else{RelExpr::Scan(relation)}})).collect());
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:ctx.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+8)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+9)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let mut attempts=0;let mut final_history=None;take_projected_control_work1192();DeferredPhysicalObservation413::test_scan_rows1188();let migration_start=std::time::Instant::now();let migration_census=cfmd_allocator::KernelAllocationCensus::snapshot();
    let mut capture_start=migration_start;let mut capture_census=migration_census.clone();
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+30)),&ctx,&program,&complement,4,true,|attempt,candidate|{
        attempts+=1;let work=take_projected_control_work1192();let scan_rows=DeferredPhysicalObservation413::test_scan_rows1188();let capture_ms=capture_start.elapsed().as_secs_f64()*1000.;let capture_after=cfmd_allocator::KernelAllocationCensus::snapshot();
        if attempt>0{assert_eq!(work.full_builds,0,"{work:?}");assert_eq!(work.full_classes,0);assert!(work.patches>0&&scan_rows<=16,"{work:?} scan_rows={scan_rows}");}
        println!("CONT1193_CAPTURE mode={mode} attempt={attempt} ms={capture_ms:.3} scan_rows={scan_rows} persistent_requested={} metadata_requested={} native_requested={}",capture_after.persistent.requested_bytes-capture_census.persistent.requested_bytes,capture_after.metadata.requested_bytes-capture_census.metadata.requested_bytes,capture_after.native.requested_bytes-capture_census.native.requested_bytes);
        let expected=coordinates(candidate.target.physical_direct_root(),&target);cont1133_assert_view(candidate.target.materialization(id).unwrap(),&expected,&target,&registry);assert_eq!(candidate.target.physical_direct_root().relation(a).unwrap().occurrence().iter_occurrence_handles_in_logical_order().count(),n+1);final_history=Some(expected);
        println!("CONT1192_ROLLING_CAPTURE mode={mode} attempt={attempt} work={work:?}");
        if attempt==0{edit(&native,base+31,a,row(1,"V0001",1.),row(1,"new",1.),&mut history);}else if attempt==1{edit(&native,base+32,b,row(10,"v0000",2.),row(10,"V0002",2.),&mut history);}
        take_projected_control_work1192();DeferredPhysicalObservation413::test_scan_rows1188();capture_census=cfmd_allocator::KernelAllocationCensus::snapshot();capture_start=std::time::Instant::now();
    }).unwrap();assert_eq!(attempts,3);let migration_ms=migration_start.elapsed().as_secs_f64()*1000.;let migration_after=cfmd_allocator::KernelAllocationCensus::snapshot();let final_history=final_history.unwrap();cont1133_assert_view(pinned.materialization(id).unwrap(),&pinned_history,&ctx,&registry);drop(pinned);drop(native);
    let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();cont1133_assert_view(head.materialization(id).unwrap(),&final_history,&target,&registry);assert_eq!(coordinates(head.physical_direct_root(),&target),final_history);};
    let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("CONT1192_ROLLING_N4096 mode={mode} n={n} roots={} attempts={attempts} build_ms={build_ms:.3} migration_ms={migration_ms:.3} initial_work={initial_work:?} migration_persistent_requested={} migration_metadata_requested={} migration_native_requested={} PASS",structural.roles.len(),migration_after.persistent.requested_bytes-migration_census.persistent.requested_bytes,migration_after.metadata.requested_bytes-migration_census.metadata.requested_bytes,migration_after.native.requested_bytes-migration_census.native.requested_bytes);
}

#[test]
fn cont1193_rolling_order_only_target(){
    use crate::{SourceIssuedFiniteRelationEdit657,runtime_impl::{take_projected_control_work1192,DeferredPhysicalObservation413}};
    let base=2_450_800;let (mut ctx,mut registry,[a,b,c],_)=cont1171_fixture(base);let fold=sid(base+3);let ordering=sid(base+44);
    ctx.environment.pin_module(ordering,registry.install_ordering(kernel_semantics::OrderingModule::I64Ascending));
    let row=cont1171_row;
    let union=|l,r|RelExpr::Union{left:Box::new(l),right:Box::new(r)};
    let project=|q,columns|RelExpr::Project{input:Box::new(q),columns};
    let join=|l,r,lc,rc|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:fold};
    let rewritten=project(RelExpr::TopKWithTies{input:Box::new(join(RelExpr::Scan(a),RelExpr::Scan(b),1,1)),column:3,ordering,direction:kernel_query::OrderDirection::Ascending,k:100},vec![0,1,2]);
    let query=join(project(union(RelExpr::Scan(a),RelExpr::Scan(c)),vec![1]),project(RelExpr::Scan(c),vec![1]),0,0);
    let set_query=RelExpr::Distinct{input:Box::new(project(union(RelExpr::Scan(a),RelExpr::Scan(c)),vec![1])),column_equivalences:vec![fold]};
    let ids=[MaterializationId::new(u128::from(base+100)),MaterializationId::new(u128::from(base+101))];let specs=[RuntimeMaterializationSpec{id:ids[0],query:query.clone()},RuntimeMaterializationSpec{id:ids[1],query:set_query.clone()}];
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (r,rows) in [(a,vec![row(10,"X",1.),row(20,"Y",1.),row(30,"x",1.)]),(b,vec![row(1,"x",2.),row(2,"y",2.)]),(c,vec![row(100,"X",3.),row(200,"Y",3.)])]{model.relations.insert(r,rows.clone());physical.install(r,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(r,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let file=durable_test_dir("cont1193-order-only");let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let mut target=ctx.clone();target.schema=Schema::new(SchemaRevisionId::new(base+5));for r in [a,b,c]{target.schema.define_relation_with_column_ids(ctx.schema.relation(r).unwrap().clone(),(0..3).map(|col|sid(base+200+col)).collect()).unwrap();}
    let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],[a,b,c].into_iter().map(|r|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:r,transform:if r==a{rewritten.clone()}else{RelExpr::Scan(r)}})).collect());
    let transport=program.verify(&ctx,&registry).unwrap();assert!(transport.bag_occurrence_query1104(a).is_none());
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:ctx.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+8)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+9)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let mut attempts=0;let mut first=None;let mut final_history=None;let mut final_set=None;
    fn set_view(v:&RuntimeMaterializationState)->&DeferredPhysicalObservation413{let RuntimeMaterializationState::DeferredPhysicalObservation(v)=v else{panic!("set")};assert!(v.test_native_set1173());v}
    let mut old_set=None;take_projected_control_work1192();DeferredPhysicalObservation413::test_scan_rows1188();
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+30)),&ctx,&program,&complement,3,true,|attempt,candidate|{
        attempts+=1;let work=take_projected_control_work1192();let scan_rows=DeferredPhysicalObservation413::test_scan_rows1188();
        let physical=candidate.target.physical_direct_root();let leaf=physical.relation(a).unwrap();let handles=leaf.occurrence().occurrence_handles_in_logical_order();let rows=handles.iter().map(|&h|(h,leaf.row(h).unwrap())).collect::<BTreeMap<_,_>>();
        let source=candidate.source.physical_direct_root();let reader=PinnedDirectRelationRead::bind(source,source.revision()).unwrap();assert_eq!(rewritten.evaluate(&reader,&ctx,&registry).unwrap().into_rows(),handles.iter().map(|h|rows[h].clone()).collect::<Vec<_>>());
        let expected=cont1144_coordinates(&query,physical,&target,&registry);cont1133_assert_view(candidate.target.materialization(ids[0]).unwrap(),&expected,&target,&registry);
        let set=candidate.target.materialization(ids[1]).unwrap();let reader=PinnedDirectRelationRead::bind(physical,physical.revision()).unwrap();let expected_set=set_query.evaluate(&reader,&target,&registry).unwrap();assert_eq!(set.output_value(&target,&registry).unwrap(),expected_set);let view=set_view(set);
        if attempt==0{
            first=Some((handles,rows));old_set=Some(view.clone());let head=native.snapshot().unwrap();let rev=head.revision_id();let h=head.physical_direct_root().relation(b).unwrap().occurrence().occurrence_handle_at_position(0).unwrap();
            let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:b,removed:vec![],updated:vec![(h,row(1,"x",2.),row(3,"x",2.))],created:vec![]}]).unwrap();
            assert!(matches!(native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+31)),&effect).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));take_projected_control_work1192();DeferredPhysicalObservation413::test_scan_rows1188();
        }else{
            let (old_order,old_rows)=first.as_ref().unwrap();assert_eq!(&rows,old_rows);assert_ne!(&handles,old_order);assert_eq!(work.full_builds,0,"{work:?}");assert_eq!(work.presence_changes,0,"{work:?}");assert!(work.patches>0);
            let reuse=view.test_native_set_reuse1176(old_set.as_ref().unwrap());assert!(reuse.0>0&&reuse.0<reuse.1,"{reuse:?}");final_history=Some(expected);final_set=Some(expected_set);
            println!("CONT1193_ORDER_ONLY stable_rows={} moved={} scan_rows={scan_rows} work={work:?} set_reuse={reuse:?} PASS",rows.len(),handles.iter().zip(old_order).filter(|(a,b)|a!=b).count());
        }
    }).unwrap();assert_eq!(attempts,2);drop(native);
    let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();cont1133_assert_view(head.materialization(ids[0]).unwrap(),final_history.as_ref().unwrap(),&target,&registry);assert_eq!(&head.materialization(ids[1]).unwrap().output_value(&target,&registry).unwrap(),final_set.as_ref().unwrap());};
    let cold=cont1115_bootstrap_open(&file,0);verify(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,0);verify(&cold);drop(cold);std::fs::remove_dir_all(&file).unwrap();
}

#[test]
fn cont1193_rolling_hidden_target_frontier(){
    use crate::{SourceIssuedFiniteRelationEdit657,runtime_impl::{take_projected_control_work1192,DeferredPhysicalObservation413}};
    let base=2_450_900;let (ctx,registry,[a,b,c],_)=cont1171_fixture(base);let eq=sid(base+1);let fold=sid(base+3);let row=cont1171_row;
    let project=|q|RelExpr::Project{input:Box::new(q),columns:vec![1]};
    let query=RelExpr::JoinEq{left:Box::new(project(RelExpr::Union{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b))})),right:Box::new(project(RelExpr::Scan(c))),left_column:0,right_column:0,equivalence:fold};
    let id=MaterializationId::new(u128::from(base+100));let specs=[RuntimeMaterializationSpec{id,query:query.clone()}];
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (r,rows) in [(a,vec![row(1,"X",1.),row(2,"Y",1.)]),(b,vec![row(10,"y",2.)]),(c,vec![row(100,"x",3.),row(200,"Y",3.)])]{model.relations.insert(r,rows.clone());physical.install(r,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(r,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let file=durable_test_dir("cont1193-hidden-frontier");let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let mut target=ctx.clone();target.schema=Schema::new(SchemaRevisionId::new(base+5));for r in [a,b,c]{target.schema.define_relation_with_column_ids(ctx.schema.relation(r).unwrap().clone(),(0..3).map(|col|sid(base+200+col)).collect()).unwrap();}
    let rewritten=RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(a)),column:0,value:Value::I64(1),equivalence:eq};
    let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],[a,b,c].into_iter().map(|r|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:r,transform:if r==a{rewritten.clone()}else{RelExpr::Scan(r)}})).collect());
    let transport=program.verify(&ctx,&registry).unwrap();assert!(!transport.bag_occurrence_query1104(a).unwrap().is_total());
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:ctx.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+8)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+9)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let mut attempts=0;let mut initial=None;let mut expected=None;let mut prior_view=None;
    take_projected_control_work1192();DeferredPhysicalObservation413::test_scan_rows1188();
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+30)),&ctx,&program,&complement,3,true,|attempt,candidate|{
        attempts+=1;let work=take_projected_control_work1192();let scan_rows=DeferredPhysicalObservation413::test_scan_rows1188();let root=candidate.target.physical_direct_root();let leaf=root.relation(a).unwrap();assert_eq!(leaf.occurrence().occurrence_count(),1);
        let frontier=leaf.occurrence().next_occurrence_slot();let current=cont1144_coordinates(&query,root,&target,&registry);let view=candidate.target.materialization(id).unwrap();cont1133_assert_view(view,&current,&target,&registry);let RuntimeMaterializationState::DeferredPhysicalObservation(view)=view else{panic!("view")};
        if attempt==0{
            initial=Some(frontier);expected=Some(current);prior_view=Some(Arc::clone(view));let rev=native.snapshot().unwrap().revision_id();
            let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:a,removed:vec![],updated:vec![],created:vec![row(3,"x",1.)]}]).unwrap();
            assert!(matches!(native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+31)),&effect).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));take_projected_control_work1192();DeferredPhysicalObservation413::test_scan_rows1188();
        }else{
            assert_eq!(frontier,initial.unwrap()+1);assert_eq!(&current,expected.as_ref().unwrap());assert_eq!(work.full_builds,0);assert_eq!(scan_rows,0);
            let reuse=view.test_endpoint_reuse1188(prior_view.as_ref().unwrap());assert_eq!(reuse.0,reuse.1);assert!(reuse.2);println!("CONT1193_HIDDEN_FRONTIER before={} after={frontier} scan_rows={scan_rows} work={work:?} reuse={reuse:?} PASS",initial.unwrap());
        }
    }).unwrap();assert_eq!(attempts,2);drop(native);
    let cold=cont1115_bootstrap_open(&file,0);let head=cold.snapshot().unwrap();assert_eq!(head.physical_direct_root().relation(a).unwrap().occurrence().next_occurrence_slot(),initial.unwrap()+1);cont1133_assert_view(head.materialization(id).unwrap(),expected.as_ref().unwrap(),&target,&registry);drop(head);drop(cold);std::fs::remove_dir_all(&file).unwrap();
}

#[test]
fn cont1194_partitioned_rolling_n4096_directory(){cont1194_partitioned_rolling_case(0);}
#[test]
fn cont1194_partitioned_rolling_n4096_single_file(){cont1194_partitioned_rolling_case(1);}
#[test]
fn cont1194_partitioned_rolling_n4096_encrypted(){cont1194_partitioned_rolling_case(2);}
fn cont1194_partitioned_rolling_case(mode:u64){
    use crate::{SourceIssuedFiniteRelationEdit657,runtime_impl::{take_reduction_work1194,DeferredPhysicalObservation413}};
    use kernel_query::{AggregateSpec,StructuralRoleKind1134};
    let base=2_460_000+mode*1000;let (mut ctx,mut registry,relations,_)=cont1171_fixture(base);let [a,b,c]=relations;
    let eq=sid(base+1);let fold=sid(base+3);let float=sid(base+4);let ordering=sid(base+50);let n=4096usize;
    ctx.environment.pin_module(ordering,registry.install_ordering(kernel_semantics::OrderingModule::F64Total));
    let join=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:1,right_column:1,equivalence:fold};
    let input=RelExpr::FilterOrderConst{input:Box::new(join),column:2,ordering,value:Value::F64Bits((-1e20f64).to_bits()),comparison:kernel_query::OrderComparison::GreaterOrEqual};
    let count=cont1171_promote(cont1171_group(input.clone(),vec![1],vec![fold],AggregateSpec::Count{result_equivalence:eq}));
    let sum=cont1171_group(input,vec![1],vec![fold],AggregateSpec::ExactF64Sum{value_column:2,result_equivalence:float});
    let queries=vec![count,sum];let ids=[MaterializationId::new(u128::from(base+100)),MaterializationId::new(u128::from(base+101))];let specs=ids.iter().zip(&queries).map(|(&id,query)|RuntimeMaterializationSpec{id,query:query.clone()}).collect::<Vec<_>>();
    for (i,q) in queries.iter().enumerate(){let plan=if i==0{kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(q,&ctx)}else{kernel_query::WorkloadSelectedObservationPlan::native_set_plan1173(q,&ctx)}.unwrap();let structural=plan.payload_projection.unwrap().structural.unwrap();assert_eq!(structural.roles.iter().filter(|r|matches!(r.kind,StructuralRoleKind1134::Reduction1171{..})).count(),1);}
    let row=cont1171_row;let mut ar=(0..n).map(|i|row(i as i64,&format!("V{i:04}"),1.)).collect::<Vec<_>>();ar.push(row(n as i64,"v0000",-1.));let br=(0..n).map(|i|row(i as i64,&format!("v{i:04}"),1.)).collect::<Vec<_>>();
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();for (r,rows) in [(a,ar),(b,br),(c,vec![row(0,"unused",1.)])]{model.relations.insert(r,rows.clone());physical.install(r,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(r,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();take_reduction_work1194();let start=std::time::Instant::now();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();let build_ms=start.elapsed().as_secs_f64()*1000.;let initial_work=take_reduction_work1194();assert!(initial_work.full_classes>=4*n,"{initial_work:?}");
    let mut history=cont1171_rows(&queries,bundle.physical_direct_root(),bundle.revision_id(),&ctx,&registry);assert_eq!(history[0].len(),n);assert_eq!(history[1].len(),n);
    let verify=|v:&RuntimeMaterializationState,expected:&[kernel_query::Row],context:&SemanticContext,set:bool|{let RuntimeMaterializationState::DeferredPhysicalObservation(vd)=v else{panic!("not native reduction")};assert_eq!(vd.test_native_set1173(),set);assert_eq!(v.output_value(context,&registry).unwrap().into_rows(),expected);};
    for i in 0..2{verify(bundle.materialization(ids[i]).unwrap(),&history[i],&ctx,i==1);}
    let dir=durable_test_dir(&format!("cont1194-partitioned-{mode}"));let file=if mode==0{dir}else{dir.with_extension("cfmd")};let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();let pinned=native.snapshot().unwrap();let pinned_history=history.clone();
    let edit=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,tx:u64,r:SemanticId,removed:kernel_query::Row,created:kernel_query::Row,history:&mut Vec<Vec<kernel_query::Row>>|{
        let head=rt.snapshot().unwrap();let rev=head.revision_id();let old=cont1171_rows(&queries,head.physical_direct_root(),rev,&ctx,&registry);let root=head.physical_direct_root().relation(r).unwrap();let h=root.occurrence().iter_occurrence_handles_in_logical_order().find(|&h|root.row(h)==Some(removed.clone())).unwrap();
        take_reduction_work1194();let census=cfmd_allocator::KernelAllocationCensus::snapshot();let begin=std::time::Instant::now();let effect=rt.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:r,removed:vec![(h,removed)],updated:vec![],created:vec![created]}]).unwrap();drop(head);
        let DurableRuntimeCommitOutcome::Committed(receipt)=rt.commit_source_issued_finite655(ClientTransactionId::new(u128::from(tx)),&effect).unwrap()else{panic!("commit")};let elapsed=begin.elapsed().as_secs_f64()*1000.;let after=cfmd_allocator::KernelAllocationCensus::snapshot();let work=take_reduction_work1194();assert_eq!(work.full_builds,0,"{work:?}");assert!(work.patches>0&&work.affected_fibers<=16,"{work:?}");
        let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};let head=rt.snapshot().unwrap();let current=cont1171_rows(&queries,head.physical_direct_root(),head.revision_id(),&ctx,&registry);
        for i in 0..2{
            let eqs=if i==0{[fold,eq]}else{[fold,float]};let key=|r:&kernel_query::Row|kernel_query::canonical_row_key(r,&eqs,&ctx,&registry).unwrap();
            let surplus=|x:&[kernel_query::Row],y:&[kernel_query::Row]|{let mut counts=BTreeMap::new();for row in y{*counts.entry(key(row)).or_insert(0usize)+=1;}x.iter().filter(|row|{let n=counts.entry(key(row)).or_default();if *n>0{*n-=1;false}else{true}}).cloned().collect::<Vec<_>>()};
            let removed=surplus(&old[i],&current[i]);let inserted=surplus(&current[i],&old[i]);
            for (negative,expected) in [(true,&removed),(false,&inserted)]{let mut weighted=Vec::new();delta.visit_weighted_rows(ids[i],negative,|mass,row|weighted.extend(std::iter::repeat_n(row.clone(),mass as usize)));assert_eq!(&weighted,expected,"weighted {i}");if i==0{let mut actual=vec![];let present=delta.visit_product_ranges1128(ids[i],negative,|range|{for p in 0..range.mass(){assert!(range.qualified_coordinate_at1133(p).unwrap().is_empty());actual.push(range.row_at(p).unwrap());}});assert!(present||expected.is_empty());assert_eq!(&actual,expected);}}
            if i==0{for row in removed{let at=history[i].iter().position(|v|key(v)==key(&row)).unwrap();history[i].remove(at);}history[i].extend(inserted);}else{history[i]=current[i].clone();}
            verify(head.materialization(ids[i]).unwrap(),&history[i],&ctx,i==1);
        }
        println!("CONT1194_REDUCTION_EDIT mode={mode} tx={tx} ms={elapsed:.3} work={work:?} persistent_requested={} metadata_requested={} native_requested={}",after.persistent.requested_bytes-census.persistent.requested_bytes,after.metadata.requested_bytes-census.metadata.requested_bytes,after.native.requested_bytes-census.native.requested_bytes);
    };
    edit(&native,base+20,a,row(0,"V0000",1.),row(0,"v0000",1.),&mut history);
    let mut target=ctx.clone();target.schema=Schema::new(SchemaRevisionId::new(base+5));for r in relations{target.schema.define_relation_with_column_ids(ctx.schema.relation(r).unwrap().clone(),(0..3).map(|col|sid(base+200+col)).collect()).unwrap();}
    let duplicate=RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(a)),column:0,value:Value::I64(1),equivalence:eq};let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],relations.into_iter().map(|r|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:r,transform:if r==a{RelExpr::Union{left:Box::new(RelExpr::Scan(a)),right:Box::new(duplicate.clone())}}else{RelExpr::Scan(r)}})).collect());
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:ctx.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+8)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+9)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let mut attempts=0;let mut final_history=None;take_reduction_work1194();DeferredPhysicalObservation413::test_scan_rows1188();let migration_start=std::time::Instant::now();let migration_census=cfmd_allocator::KernelAllocationCensus::snapshot();let mut capture_start=migration_start;let mut capture_census=migration_census.clone();
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+30)),&ctx,&program,&complement,4,true,|attempt,candidate|{
        attempts+=1;let work=take_reduction_work1194();let scan_rows=DeferredPhysicalObservation413::test_scan_rows1188();let capture_ms=capture_start.elapsed().as_secs_f64()*1000.;let capture_after=cfmd_allocator::KernelAllocationCensus::snapshot();if attempt>0{assert_eq!(work.full_builds,0,"{work:?}");assert!(work.patches>0&&work.affected_fibers<=16,"{work:?}");}
        let expected=cont1171_rows(&queries,candidate.target.physical_direct_root(),candidate.target.revision_id(),&target,&registry);for i in 0..2{verify(candidate.target.materialization(ids[i]).unwrap(),&expected[i],&target,i==1);}final_history=Some(expected);
        println!("CONT1194_REDUCTION_CAPTURE mode={mode} attempt={attempt} ms={capture_ms:.3} scan_rows={scan_rows} work={work:?} persistent_requested={} metadata_requested={} native_requested={}",capture_after.persistent.requested_bytes-capture_census.persistent.requested_bytes,capture_after.metadata.requested_bytes-capture_census.metadata.requested_bytes,capture_after.native.requested_bytes-capture_census.native.requested_bytes);
        if attempt==0{edit(&native,base+31,b,row(1,"v0001",1.),row(1,"v0002",1.),&mut history);}else if attempt==1{edit(&native,base+32,a,row(2,"V0002",1.),row(2,"V0003",2.),&mut history);}
        take_reduction_work1194();DeferredPhysicalObservation413::test_scan_rows1188();capture_census=cfmd_allocator::KernelAllocationCensus::snapshot();capture_start=std::time::Instant::now();
    }).unwrap();assert_eq!(attempts,3);let migration_ms=migration_start.elapsed().as_secs_f64()*1000.;let migration_after=cfmd_allocator::KernelAllocationCensus::snapshot();let final_history=final_history.unwrap();for i in 0..2{verify(pinned.materialization(ids[i]).unwrap(),&pinned_history[i],&ctx,i==1);}drop(pinned);drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);let check=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();for i in 0..2{verify(head.materialization(ids[i]).unwrap(),&final_history[i],&target,i==1);}};check(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);check(&cold);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("CONT1194_REDUCTION_ROLLING_N4096 mode={mode} n={n} attempts={attempts} build_ms={build_ms:.3} migration_ms={migration_ms:.3} initial_work={initial_work:?} migration_persistent_requested={} migration_metadata_requested={} migration_native_requested={} PASS",migration_after.persistent.requested_bytes-migration_census.persistent.requested_bytes,migration_after.metadata.requested_bytes-migration_census.metadata.requested_bytes,migration_after.native.requested_bytes-migration_census.native.requested_bytes);
}


#[test]
fn cont1195_conditioned_rolling_n4096_directory(){cont1195_conditioned_rolling_case(0);}
#[test]
fn cont1195_conditioned_rolling_n4096_single_file(){cont1195_conditioned_rolling_case(1);}
#[test]
fn cont1195_conditioned_rolling_n4096_encrypted(){cont1195_conditioned_rolling_case(2);}
fn cont1195_conditioned_rolling_case(mode:u64){
    use crate::{SourceIssuedFiniteRelationEdit657,runtime_impl::{take_reduction_work1194,DeferredPhysicalObservation413}};
    use kernel_query::{AggregateSpec,StructuralRoleKind1134};
    let base=2_470_000+mode*1000;let (mut ctx,mut registry,relations,_)=cont1171_fixture(base);let [a,b,c]=relations;
    let eq=sid(base+1);let fold=sid(base+3);let float=sid(base+4);let ordering=sid(base+50);let n=4096usize;
    ctx.environment.pin_module(ordering,registry.install_ordering(kernel_semantics::OrderingModule::F64Total));
    let join=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:1,right_column:1,equivalence:fold};
    let input=RelExpr::FilterOrderConst{input:Box::new(join),column:2,ordering,value:Value::F64Bits((-1e20f64).to_bits()),comparison:kernel_query::OrderComparison::GreaterOrEqual};
    let count=cont1171_promote(cont1171_group(input.clone(),vec![],vec![],AggregateSpec::Count{result_equivalence:eq}));
    let sum=cont1171_group(input,vec![],vec![],AggregateSpec::ExactF64Sum{value_column:2,result_equivalence:float});
    let queries=vec![count,sum];let ids=[MaterializationId::new(u128::from(base+100)),MaterializationId::new(u128::from(base+101))];let specs=ids.iter().zip(&queries).map(|(&id,query)|RuntimeMaterializationSpec{id,query:query.clone()}).collect::<Vec<_>>();
    for (i,q) in queries.iter().enumerate(){let plan=if i==0{kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(q,&ctx)}else{kernel_query::WorkloadSelectedObservationPlan::native_set_plan1173(q,&ctx)}.unwrap();let structural=plan.payload_projection.unwrap().structural.unwrap();assert_eq!(structural.roles.iter().filter(|r|matches!(r.kind,StructuralRoleKind1134::Reduction1171{..})).count(),1);}
    let row=cont1171_row;let mut ar=(0..n).map(|i|row(i as i64,&format!("V{i:04}"),1.)).collect::<Vec<_>>();ar.push(row(n as i64,"v0000",-1.));let br=(0..n).map(|i|row(i as i64,&format!("v{i:04}"),1.)).collect::<Vec<_>>();
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();for (r,rows) in [(a,ar),(b,br),(c,vec![row(0,"unused",1.)])]{model.relations.insert(r,rows.clone());physical.install(r,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(r,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();take_reduction_work1194();let start=std::time::Instant::now();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();let build_ms=start.elapsed().as_secs_f64()*1000.;let initial_work=take_reduction_work1194();assert!(initial_work.full_classes>=4*n,"{initial_work:?}");
    let mut history=cont1171_rows(&queries,bundle.physical_direct_root(),bundle.revision_id(),&ctx,&registry);assert_eq!(history[0].len(),1);assert_eq!(history[1].len(),1);
    let verify=|v:&RuntimeMaterializationState,expected:&[kernel_query::Row],context:&SemanticContext,set:bool|{let RuntimeMaterializationState::DeferredPhysicalObservation(vd)=v else{panic!("not native reduction")};assert_eq!(vd.test_native_set1173(),set);assert_eq!(v.output_value(context,&registry).unwrap().into_rows(),expected);};
    for i in 0..2{verify(bundle.materialization(ids[i]).unwrap(),&history[i],&ctx,i==1);}
    let dir=durable_test_dir(&format!("cont1195-conditioned-{mode}"));let file=if mode==0{dir}else{dir.with_extension("cfmd")};let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();let pinned=native.snapshot().unwrap();let pinned_history=history.clone();
    let edit=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,tx:u64,r:SemanticId,removed:kernel_query::Row,created:kernel_query::Row,history:&mut Vec<Vec<kernel_query::Row>>|{
        let head=rt.snapshot().unwrap();let rev=head.revision_id();let old=cont1171_rows(&queries,head.physical_direct_root(),rev,&ctx,&registry);let root=head.physical_direct_root().relation(r).unwrap();let h=root.occurrence().iter_occurrence_handles_in_logical_order().find(|&h|root.row(h)==Some(removed.clone())).unwrap();
        take_reduction_work1194();let census=cfmd_allocator::KernelAllocationCensus::snapshot();let begin=std::time::Instant::now();let effect=rt.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:r,removed:vec![(h,removed)],updated:vec![],created:vec![created]}]).unwrap();drop(head);
        let DurableRuntimeCommitOutcome::Committed(receipt)=rt.commit_source_issued_finite655(ClientTransactionId::new(u128::from(tx)),&effect).unwrap()else{panic!("commit")};let elapsed=begin.elapsed().as_secs_f64()*1000.;let after=cfmd_allocator::KernelAllocationCensus::snapshot();let work=take_reduction_work1194();assert_eq!(work.full_builds,0,"{work:?}");assert!(work.patches>0&&work.affected_fibers<=16&&work.conditioned_patches1195>0&&work.affected_groups1195<=4,"{work:?}");
        let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};let head=rt.snapshot().unwrap();let current=cont1171_rows(&queries,head.physical_direct_root(),head.revision_id(),&ctx,&registry);
        for i in 0..2{
            let eqs=if i==0{[eq]}else{[float]};let key=|r:&kernel_query::Row|kernel_query::canonical_row_key(r,&eqs,&ctx,&registry).unwrap();
            let surplus=|x:&[kernel_query::Row],y:&[kernel_query::Row]|{let mut counts=BTreeMap::new();for row in y{*counts.entry(key(row)).or_insert(0usize)+=1;}x.iter().filter(|row|{let n=counts.entry(key(row)).or_default();if *n>0{*n-=1;false}else{true}}).cloned().collect::<Vec<_>>()};
            let removed=surplus(&old[i],&current[i]);let inserted=surplus(&current[i],&old[i]);
            for (negative,expected) in [(true,&removed),(false,&inserted)]{let mut weighted=Vec::new();delta.visit_weighted_rows(ids[i],negative,|mass,row|weighted.extend(std::iter::repeat_n(row.clone(),mass as usize)));assert_eq!(&weighted,expected,"weighted {i}");if i==0{let mut actual=vec![];let present=delta.visit_product_ranges1128(ids[i],negative,|range|{for p in 0..range.mass(){assert!(range.qualified_coordinate_at1133(p).unwrap().is_empty());actual.push(range.row_at(p).unwrap());}});assert!(present||expected.is_empty());assert_eq!(&actual,expected);}}
            if i==0{for row in removed{let at=history[i].iter().position(|v|key(v)==key(&row)).unwrap();history[i].remove(at);}history[i].extend(inserted);}else{history[i]=current[i].clone();}
            verify(head.materialization(ids[i]).unwrap(),&history[i],&ctx,i==1);
        }
        println!("CONT1195_REDUCTION_EDIT mode={mode} tx={tx} ms={elapsed:.3} work={work:?} persistent_requested={} metadata_requested={} native_requested={}",after.persistent.requested_bytes-census.persistent.requested_bytes,after.metadata.requested_bytes-census.metadata.requested_bytes,after.native.requested_bytes-census.native.requested_bytes);
    };
    edit(&native,base+20,a,row(0,"V0000",1.),row(0,"v0000",1.),&mut history);
    let mut target=ctx.clone();target.schema=Schema::new(SchemaRevisionId::new(base+5));for r in relations{target.schema.define_relation_with_column_ids(ctx.schema.relation(r).unwrap().clone(),(0..3).map(|col|sid(base+200+col)).collect()).unwrap();}
    let duplicate=RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(a)),column:0,value:Value::I64(1),equivalence:eq};let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],relations.into_iter().map(|r|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:r,transform:if r==a{RelExpr::Union{left:Box::new(RelExpr::Scan(a)),right:Box::new(duplicate.clone())}}else{RelExpr::Scan(r)}})).collect());
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:ctx.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+8)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+9)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let mut attempts=0;let mut final_history=None;take_reduction_work1194();DeferredPhysicalObservation413::test_scan_rows1188();let migration_start=std::time::Instant::now();let migration_census=cfmd_allocator::KernelAllocationCensus::snapshot();let mut capture_start=migration_start;let mut capture_census=migration_census.clone();
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+30)),&ctx,&program,&complement,4,true,|attempt,candidate|{
        attempts+=1;let work=take_reduction_work1194();let scan_rows=DeferredPhysicalObservation413::test_scan_rows1188();let capture_ms=capture_start.elapsed().as_secs_f64()*1000.;let capture_after=cfmd_allocator::KernelAllocationCensus::snapshot();if attempt>0{assert_eq!(work.full_builds,0,"{work:?}");assert!(work.patches>0&&work.affected_fibers<=16&&work.conditioned_patches1195>0&&work.affected_groups1195<=4,"{work:?}");}
        let expected=cont1171_rows(&queries,candidate.target.physical_direct_root(),candidate.target.revision_id(),&target,&registry);for i in 0..2{verify(candidate.target.materialization(ids[i]).unwrap(),&expected[i],&target,i==1);}final_history=Some(expected);
        println!("CONT1195_REDUCTION_CAPTURE mode={mode} attempt={attempt} ms={capture_ms:.3} scan_rows={scan_rows} work={work:?} persistent_requested={} metadata_requested={} native_requested={}",capture_after.persistent.requested_bytes-capture_census.persistent.requested_bytes,capture_after.metadata.requested_bytes-capture_census.metadata.requested_bytes,capture_after.native.requested_bytes-capture_census.native.requested_bytes);
        if attempt==0{edit(&native,base+31,b,row(1,"v0001",1.),row(1,"v0002",1.),&mut history);}else if attempt==1{edit(&native,base+32,a,row(2,"V0002",1.),row(2,"V0003",2.),&mut history);}
        take_reduction_work1194();DeferredPhysicalObservation413::test_scan_rows1188();capture_census=cfmd_allocator::KernelAllocationCensus::snapshot();capture_start=std::time::Instant::now();
    }).unwrap();assert_eq!(attempts,3);let migration_ms=migration_start.elapsed().as_secs_f64()*1000.;let migration_after=cfmd_allocator::KernelAllocationCensus::snapshot();let final_history=final_history.unwrap();for i in 0..2{verify(pinned.materialization(ids[i]).unwrap(),&pinned_history[i],&ctx,i==1);}drop(pinned);drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);let check=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();for i in 0..2{verify(head.materialization(ids[i]).unwrap(),&final_history[i],&target,i==1);}};check(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);check(&cold);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("CONT1195_REDUCTION_ROLLING_N4096 mode={mode} n={n} attempts={attempts} build_ms={build_ms:.3} migration_ms={migration_ms:.3} initial_work={initial_work:?} migration_persistent_requested={} migration_metadata_requested={} migration_native_requested={} PASS",migration_after.persistent.requested_bytes-migration_census.persistent.requested_bytes,migration_after.metadata.requested_bytes-migration_census.metadata.requested_bytes,migration_after.native.requested_bytes-migration_census.native.requested_bytes);
}

#[test]
fn cont1195_partial_rolling_n4096_directory(){cont1195_partial_rolling_case(0);}
#[test]
fn cont1195_partial_rolling_n4096_single_file(){cont1195_partial_rolling_case(1);}
#[test]
fn cont1195_partial_rolling_n4096_encrypted(){cont1195_partial_rolling_case(2);}
fn cont1195_partial_rolling_case(mode:u64){
    use crate::{SourceIssuedFiniteRelationEdit657,runtime_impl::{take_reduction_work1194,DeferredPhysicalObservation413}};
    use kernel_query::{AggregateSpec,StructuralRoleKind1134};
    let base=2_480_000+mode*1000;let (mut ctx,mut registry,relations,_)=cont1171_fixture(base);let [a,b,c]=relations;
    let eq=sid(base+1);let fold=sid(base+3);let float=sid(base+4);let ordering=sid(base+50);let n=4096usize;
    ctx.environment.pin_module(ordering,registry.install_ordering(kernel_semantics::OrderingModule::F64Total));
    let join=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:1,right_column:1,equivalence:fold};
    let input=RelExpr::FilterOrderConst{input:Box::new(join),column:2,ordering,value:Value::F64Bits((-1e20f64).to_bits()),comparison:kernel_query::OrderComparison::GreaterOrEqual};
    let count=cont1171_promote(cont1171_group(input.clone(),vec![2],vec![float],AggregateSpec::Count{result_equivalence:eq}));
    let sum=cont1171_group(input,vec![2],vec![float],AggregateSpec::ExactF64Sum{value_column:2,result_equivalence:float});
    let queries=vec![count,sum];let ids=[MaterializationId::new(u128::from(base+100)),MaterializationId::new(u128::from(base+101))];let specs=ids.iter().zip(&queries).map(|(&id,query)|RuntimeMaterializationSpec{id,query:query.clone()}).collect::<Vec<_>>();
    for (i,q) in queries.iter().enumerate(){let plan=if i==0{kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(q,&ctx)}else{kernel_query::WorkloadSelectedObservationPlan::native_set_plan1173(q,&ctx)}.unwrap();let structural=plan.payload_projection.unwrap().structural.unwrap();assert_eq!(structural.roles.iter().filter(|r|matches!(r.kind,StructuralRoleKind1134::Reduction1171{..})).count(),1);}
    let row=cont1171_row;let mut ar=(0..n).map(|i|row(i as i64,&format!("V{i:04}"),1.)).collect::<Vec<_>>();ar.push(row(n as i64,"v0000",-1.));let br=(0..n).map(|i|row(i as i64,&format!("v{i:04}"),1.)).collect::<Vec<_>>();
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();for (r,rows) in [(a,ar),(b,br),(c,vec![row(0,"unused",1.)])]{model.relations.insert(r,rows.clone());physical.install(r,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(r,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();take_reduction_work1194();let start=std::time::Instant::now();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();let build_ms=start.elapsed().as_secs_f64()*1000.;let initial_work=take_reduction_work1194();assert!(initial_work.full_classes>=4*n,"{initial_work:?}");
    let mut history=cont1171_rows(&queries,bundle.physical_direct_root(),bundle.revision_id(),&ctx,&registry);assert_eq!(history[0].len(),2);assert_eq!(history[1].len(),2);
    let verify=|v:&RuntimeMaterializationState,expected:&[kernel_query::Row],context:&SemanticContext,set:bool|{let RuntimeMaterializationState::DeferredPhysicalObservation(vd)=v else{panic!("not native reduction")};assert_eq!(vd.test_native_set1173(),set);assert_eq!(v.output_value(context,&registry).unwrap().into_rows(),expected);};
    for i in 0..2{verify(bundle.materialization(ids[i]).unwrap(),&history[i],&ctx,i==1);}
    let dir=durable_test_dir(&format!("cont1195-partial-{mode}"));let file=if mode==0{dir}else{dir.with_extension("cfmd")};let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();let pinned=native.snapshot().unwrap();let pinned_history=history.clone();
    let edit=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,tx:u64,r:SemanticId,removed:kernel_query::Row,created:kernel_query::Row,history:&mut Vec<Vec<kernel_query::Row>>|{
        let head=rt.snapshot().unwrap();let rev=head.revision_id();let old=cont1171_rows(&queries,head.physical_direct_root(),rev,&ctx,&registry);let root=head.physical_direct_root().relation(r).unwrap();let h=root.occurrence().iter_occurrence_handles_in_logical_order().find(|&h|root.row(h)==Some(removed.clone())).unwrap();
        take_reduction_work1194();let census=cfmd_allocator::KernelAllocationCensus::snapshot();let begin=std::time::Instant::now();let effect=rt.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:r,removed:vec![(h,removed)],updated:vec![],created:vec![created]}]).unwrap();drop(head);
        let DurableRuntimeCommitOutcome::Committed(receipt)=rt.commit_source_issued_finite655(ClientTransactionId::new(u128::from(tx)),&effect).unwrap()else{panic!("commit")};let elapsed=begin.elapsed().as_secs_f64()*1000.;let after=cfmd_allocator::KernelAllocationCensus::snapshot();let work=take_reduction_work1194();assert_eq!(work.full_builds,0,"{work:?}");assert!(work.patches>0&&work.affected_fibers<=16&&work.partial_patches1195>0&&work.affected_groups1195<=12&&work.local_classes1195<100,"{work:?}");
        let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};let head=rt.snapshot().unwrap();let current=cont1171_rows(&queries,head.physical_direct_root(),head.revision_id(),&ctx,&registry);
        for i in 0..2{
            let eqs=if i==0{[float,eq]}else{[float,float]};let key=|r:&kernel_query::Row|kernel_query::canonical_row_key(r,&eqs,&ctx,&registry).unwrap();
            let surplus=|x:&[kernel_query::Row],y:&[kernel_query::Row]|{let mut counts=BTreeMap::new();for row in y{*counts.entry(key(row)).or_insert(0usize)+=1;}x.iter().filter(|row|{let n=counts.entry(key(row)).or_default();if *n>0{*n-=1;false}else{true}}).cloned().collect::<Vec<_>>()};
            let removed=surplus(&old[i],&current[i]);let inserted=surplus(&current[i],&old[i]);
            for (negative,expected) in [(true,&removed),(false,&inserted)]{let mut weighted=Vec::new();delta.visit_weighted_rows(ids[i],negative,|mass,row|weighted.extend(std::iter::repeat_n(row.clone(),mass as usize)));assert_eq!(&weighted,expected,"weighted {i}");if i==0{let mut actual=vec![];let present=delta.visit_product_ranges1128(ids[i],negative,|range|{for p in 0..range.mass(){assert!(range.qualified_coordinate_at1133(p).unwrap().is_empty());actual.push(range.row_at(p).unwrap());}});assert!(present||expected.is_empty());assert_eq!(&actual,expected);}}
            if i==0{for row in removed{let at=history[i].iter().position(|v|key(v)==key(&row)).unwrap();history[i].remove(at);}history[i].extend(inserted);}else{history[i]=current[i].clone();}
            verify(head.materialization(ids[i]).unwrap(),&history[i],&ctx,i==1);
        }
        println!("CONT1195_PARTIAL_EDIT mode={mode} tx={tx} ms={elapsed:.3} work={work:?} persistent_requested={} metadata_requested={} native_requested={}",after.persistent.requested_bytes-census.persistent.requested_bytes,after.metadata.requested_bytes-census.metadata.requested_bytes,after.native.requested_bytes-census.native.requested_bytes);
    };
    edit(&native,base+20,a,row(0,"V0000",1.),row(0,"v0000",1.),&mut history);
    let mut target=ctx.clone();target.schema=Schema::new(SchemaRevisionId::new(base+5));for r in relations{target.schema.define_relation_with_column_ids(ctx.schema.relation(r).unwrap().clone(),(0..3).map(|col|sid(base+200+col)).collect()).unwrap();}
    let duplicate=RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(a)),column:0,value:Value::I64(1),equivalence:eq};let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],relations.into_iter().map(|r|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:r,transform:if r==a{RelExpr::Union{left:Box::new(RelExpr::Scan(a)),right:Box::new(duplicate.clone())}}else{RelExpr::Scan(r)}})).collect());
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:ctx.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+8)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+9)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let mut attempts=0;let mut final_history=None;take_reduction_work1194();DeferredPhysicalObservation413::test_scan_rows1188();let migration_start=std::time::Instant::now();let migration_census=cfmd_allocator::KernelAllocationCensus::snapshot();let mut capture_start=migration_start;let mut capture_census=migration_census.clone();
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+30)),&ctx,&program,&complement,4,true,|attempt,candidate|{
        attempts+=1;let work=take_reduction_work1194();let scan_rows=DeferredPhysicalObservation413::test_scan_rows1188();let capture_ms=capture_start.elapsed().as_secs_f64()*1000.;let capture_after=cfmd_allocator::KernelAllocationCensus::snapshot();if attempt>0{assert_eq!(work.full_builds,0,"{work:?}");assert!(work.patches>0&&work.affected_fibers<=16&&work.partial_patches1195>0&&work.affected_groups1195<=12&&work.local_classes1195<100,"{work:?}");}
        let expected=cont1171_rows(&queries,candidate.target.physical_direct_root(),candidate.target.revision_id(),&target,&registry);for i in 0..2{verify(candidate.target.materialization(ids[i]).unwrap(),&expected[i],&target,i==1);}final_history=Some(expected);
        println!("CONT1195_PARTIAL_CAPTURE mode={mode} attempt={attempt} ms={capture_ms:.3} scan_rows={scan_rows} work={work:?} persistent_requested={} metadata_requested={} native_requested={}",capture_after.persistent.requested_bytes-capture_census.persistent.requested_bytes,capture_after.metadata.requested_bytes-capture_census.metadata.requested_bytes,capture_after.native.requested_bytes-capture_census.native.requested_bytes);
        if attempt==0{edit(&native,base+31,b,row(1,"v0001",1.),row(1,"v0002",1.),&mut history);}else if attempt==1{edit(&native,base+32,a,row(2,"V0002",1.),row(2,"V0003",2.),&mut history);}
        take_reduction_work1194();DeferredPhysicalObservation413::test_scan_rows1188();capture_census=cfmd_allocator::KernelAllocationCensus::snapshot();capture_start=std::time::Instant::now();
    }).unwrap();assert_eq!(attempts,3);let migration_ms=migration_start.elapsed().as_secs_f64()*1000.;let migration_after=cfmd_allocator::KernelAllocationCensus::snapshot();let final_history=final_history.unwrap();for i in 0..2{verify(pinned.materialization(ids[i]).unwrap(),&pinned_history[i],&ctx,i==1);}drop(pinned);drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);let check=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();for i in 0..2{verify(head.materialization(ids[i]).unwrap(),&final_history[i],&target,i==1);}};check(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);check(&cold);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("CONT1195_PARTIAL_ROLLING_N4096 mode={mode} n={n} attempts={attempts} build_ms={build_ms:.3} migration_ms={migration_ms:.3} initial_work={initial_work:?} migration_persistent_requested={} migration_metadata_requested={} migration_native_requested={} PASS",migration_after.persistent.requested_bytes-migration_census.persistent.requested_bytes,migration_after.metadata.requested_bytes-migration_census.metadata.requested_bytes,migration_after.native.requested_bytes-migration_census.native.requested_bytes);
}

#[test]
fn cont1196_junction_rolling_n4096_directory(){cont1196_junction_rolling_case(0,0);}
#[test]
fn cont1196_junction_rolling_n4096_single_file(){cont1196_junction_rolling_case(1,0);}
#[test]
fn cont1196_junction_rolling_n4096_encrypted(){cont1196_junction_rolling_case(2,0);}
#[test]
fn cont1197_cohort_rolling_n4096_directory(){cont1196_junction_rolling_case(0,1);}
#[test]
fn cont1197_cohort_rolling_n4096_single_file(){cont1196_junction_rolling_case(1,1);}
#[test]
fn cont1197_cohort_rolling_n4096_encrypted(){cont1196_junction_rolling_case(2,1);}
#[test]
fn cont1198_residual_rolling_n4096_directory(){cont1196_junction_rolling_case(0,2);}
#[test]
fn cont1198_residual_rolling_n4096_single_file(){cont1196_junction_rolling_case(1,2);}
#[test]
fn cont1198_residual_rolling_n4096_encrypted(){cont1196_junction_rolling_case(2,2);}
#[test]
fn cont1199_dynamic_rolling_n4096_directory(){cont1196_junction_rolling_case(0,3);}
#[test]
fn cont1199_dynamic_rolling_n4096_single_file(){cont1196_junction_rolling_case(1,3);}
#[test]
fn cont1199_dynamic_rolling_n4096_encrypted(){cont1196_junction_rolling_case(2,3);}
#[test]
fn cont1200_multi_axis_rolling_n4096_directory(){cont1196_junction_rolling_case(0,4);}
#[test]
fn cont1200_multi_axis_rolling_n4096_single_file(){cont1196_junction_rolling_case(1,4);}
#[test]
fn cont1200_multi_axis_rolling_n4096_encrypted(){cont1196_junction_rolling_case(2,4);}
fn cont1196_junction_rolling_case(mode:u64,variant:u64){
    let dense=variant==1;let distinct=variant==2;let dynamic=variant==3;let multi=variant==4;let indirect=variant==7;let connected=variant==8;let cyclic=variant==5||variant==6||indirect||connected;let anchored=variant==6;let access=anchored||indirect;
    use crate::{SourceIssuedFiniteRelationEdit657,runtime_impl::{take_reduction_work1194,DeferredPhysicalObservation413}};
    use kernel_query::{AggregateSpec,StructuralRoleKind1134};
    let base=2_490_000+mode*1000+variant*5000;let (mut ctx,mut registry,relations,_)=cont1171_fixture(base);let [a,b,c]=relations;let d=sid(base+13);let mut relations=relations.to_vec();if multi||indirect{let mut def=ctx.schema.relation(a).unwrap().clone();def.id=d;ctx.schema.define_relation(def).unwrap();relations.push(d);}
    let eq=sid(base+1);let fold=sid(base+3);let float=sid(base+4);let ordering=sid(base+50);let n=4096usize;
    ctx.environment.pin_module(ordering,registry.install_ordering(kernel_semantics::OrderingModule::F64Total));
    let join=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:if cyclic{0}else{1},right_column:if cyclic{0}else{1},equivalence:if cyclic{eq}else{fold}};
    let chain=RelExpr::JoinEq{left:Box::new(join),right:Box::new(RelExpr::Scan(c)),left_column:if cyclic{4}else{3},right_column:if cyclic{1}else{0},equivalence:if cyclic{fold}else{eq}};
    let chain=if multi{RelExpr::JoinEq{left:Box::new(chain),right:Box::new(RelExpr::Scan(d)),left_column:5,right_column:2,equivalence:float}}else{chain};
    let chain=if indirect{
        let joined=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:0,right_column:0,equivalence:eq};
        let joined=RelExpr::JoinEq{left:Box::new(joined),right:Box::new(RelExpr::Scan(c)),left_column:5,right_column:2,equivalence:float};
        let joined=RelExpr::JoinEq{left:Box::new(joined),right:Box::new(RelExpr::Scan(d)),left_column:6,right_column:0,equivalence:eq};
        RelExpr::FilterEqColumns{input:Box::new(joined),left_column:4,right_column:10,equivalence:fold}
    }else if anchored{let joined=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(c)),left_column:2,right_column:2,equivalence:float};let joined=RelExpr::JoinEq{left:Box::new(joined),right:Box::new(RelExpr::Scan(b)),left_column:4,right_column:1,equivalence:fold};RelExpr::FilterEqColumns{input:Box::new(joined),left_column:0,right_column:6,equivalence:eq}}else if cyclic{RelExpr::FilterEqColumns{input:Box::new(chain),left_column:2,right_column:8,equivalence:float}}else{chain};
    let input=RelExpr::FilterOrderConst{input:Box::new(chain),column:if indirect{11}else if anchored{8}else{5},ordering,value:Value::F64Bits((-1e20f64).to_bits()),comparison:kernel_query::OrderComparison::GreaterOrEqual};
    let count=cont1171_promote(cont1171_group(input.clone(),if connected{vec![1,5]}else if indirect{vec![1]}else if cyclic{vec![]}else{vec![5]},if connected{vec![fold,float]}else if indirect{vec![fold]}else if cyclic{vec![]}else{vec![float]},AggregateSpec::Count{result_equivalence:eq}));
    let sum=cont1171_group(input,if connected{vec![1,5]}else if indirect{vec![1]}else if cyclic{vec![]}else{vec![5]},if connected{vec![fold,float]}else if indirect{vec![fold]}else if cyclic{vec![]}else{vec![float]},AggregateSpec::ExactF64Sum{value_column:if indirect{11}else if cyclic&&!anchored{5}else{8},result_equivalence:float});
    let queries=vec![count,sum];let ids=[MaterializationId::new(u128::from(base+100)),MaterializationId::new(u128::from(base+101))];let specs=ids.iter().zip(&queries).map(|(&id,query)|RuntimeMaterializationSpec{id,query:query.clone()}).collect::<Vec<_>>();
    for (i,q) in queries.iter().enumerate(){let plan=if i==0{kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(q,&ctx)}else{kernel_query::WorkloadSelectedObservationPlan::native_set_plan1173(q,&ctx)}.unwrap();let structural=plan.payload_projection.unwrap().structural.unwrap();assert_eq!(structural.roles.iter().filter(|r|matches!(r.kind,StructuralRoleKind1134::Reduction1171{..})).count(),1);}
    let row=cont1171_row;
    let (ar,br,cr)=if indirect{
        ((0..n).map(|i|row(i as i64,if i%2==0{"Anchor"}else{"anchor"},1.)).collect(),(0..n).map(|i|row(i as i64,"common",i as f64+1.)).collect(),(0..n).map(|i|row(i as i64,"middle",i as f64+1.)).collect())
    }else if connected{
        ((0..n).map(|i|row((i/2) as i64,"a",1.)).collect(),(0..n).map(|i|row((i/2) as i64,&format!("k{:04}",((i+1)%n)/2),1.+(i%2) as f64)).collect(),(0..n).map(|i|row(i as i64,&format!("k{:04}",((i+1)%n)/2),1.)).collect())
    }else if anchored{
        ((0..n).map(|i|row(0,"a",i as f64+1.)).collect(),(0..n).map(|i|row(0,&format!("k{i:04}"),[1e16,1.,-1e16,2.][i%4])).collect(),(0..n).map(|i|row(i as i64,&format!("k{i:04}"),i as f64+1.)).collect())
    }else if cyclic{
        ((0..n).map(|i|row(i as i64,"a",i as f64+1.)).collect(),(0..n).map(|i|row(i as i64,&format!("k{i:04}"),[1e16,1.,-1e16,2.][i%4])).collect(),(0..n).map(|i|row(i as i64,&format!("k{i:04}"),i as f64+1.)).collect())
    }else if dense{
        let text=|i:usize|(0..12).map(|bit|if i&(1<<bit)==0{'a'}else{'A'}).collect::<String>();
        (vec![row(1,"AAAAAAAAAAAA",1.),row(2,"outside",1.)],(0..n).map(|i|row(1,&text(i),2.)).collect::<Vec<_>>(),vec![row(1,"c",1.),row(2,"d",2.)])
    }else if distinct||multi{
        (vec![row(1,"PIVOT",1.),row(2,"outside",1.)],(0..n).map(|i|row(i as i64,"pivot",2.)).collect(),(0..n).map(|i|row(i as i64,"c",1.)).collect())
    }else if dynamic{
        let mut ar=(0..n).map(|i|row(i as i64,&format!("V{i:04}"),1.)).collect::<Vec<_>>();ar.push(row(n as i64,"PIVOT",1.));ar.push(row(n as i64+1,"outside",1.));
        (ar,(0..n).map(|i|if i<64{row(i as i64,"pivot",2.)}else{row(i as i64,&format!("v{i:04}"),2.)}).collect(),(0..n).map(|i|row(i as i64,"c",1.)).collect())
    }else{
        let mut ar=(0..n).map(|i|row(i as i64,&format!("V{i:04}"),1.)).collect::<Vec<_>>();ar.push(row(n as i64,"v0000",-1.));
        (ar,(0..n).map(|i|row(i as i64,&format!("v{i:04}"),1.+(i%2) as f64)).collect(),(0..n).map(|i|row(i as i64,"c",1.)).collect())
    };
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();let mut inputs=vec![(a,ar),(b,br),(c,cr)];if indirect{inputs.push((d,(0..n).map(|i|row(i as i64,"common",[1e16,1.,-1e16,2.][i%4])).collect()));}else if multi{inputs.push((d,vec![row(10,"D",2.),row(11,"outside",3.)]));}for (r,rows) in inputs{model.relations.insert(r,rows.clone());physical.install(r,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(r,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();take_reduction_work1194();let start=std::time::Instant::now();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();let build_ms=start.elapsed().as_secs_f64()*1000.;let initial_work=take_reduction_work1194();assert!(initial_work.full_classes>=if dense||distinct||multi{2*n}else{4*n},"{initial_work:?}");if dense{assert!(initial_work.junction_initial_cohorts1197<24,"{initial_work:?}");}if distinct||multi{assert!(initial_work.junction_heavy_keys1198>0&&initial_work.junction_initial_residuals1198>0,"{initial_work:?}");}if multi{assert!(initial_work.junction_heavy_keys1198>=4&&initial_work.junction_initial_residuals1198==2,"{initial_work:?}");}if access{assert!(initial_work.anchor_slices1202>=n,"{initial_work:?}");}if indirect{assert!(initial_work.access_trees1203>=2&&initial_work.access_indirect_edges1203>=4&&initial_work.access_omitted_postings1203>=2*n,"{initial_work:?}");}
    let mut history=cont1171_rows(&queries,bundle.physical_direct_root(),bundle.revision_id(),&ctx,&registry);assert_eq!(history[0].len(),if connected{2}else if dense||distinct||dynamic||multi||cyclic{1}else{2});assert_eq!(history[1].len(),if connected{2}else if dense||distinct||dynamic||multi||cyclic{1}else{2});
    let verify=|v:&RuntimeMaterializationState,expected:&[kernel_query::Row],context:&SemanticContext,set:bool|{let RuntimeMaterializationState::DeferredPhysicalObservation(vd)=v else{panic!("not native reduction")};assert_eq!(vd.test_native_set1173(),set);assert_eq!(v.output_value(context,&registry).unwrap().into_rows(),expected);};
    for i in 0..2{verify(bundle.materialization(ids[i]).unwrap(),&history[i],&ctx,i==1);}
    let dir=durable_test_dir(&format!("cont1197-junction-{variant}-{mode}"));let file=if mode==0{dir}else{dir.with_extension("cfmd")};let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();let pinned=native.snapshot().unwrap();let pinned_history=history.clone();
    let edit=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,tx:u64,r:SemanticId,removed:kernel_query::Row,created:kernel_query::Row,history:&mut Vec<Vec<kernel_query::Row>>|{
        let head=rt.snapshot().unwrap();let rev=head.revision_id();let old=cont1171_rows(&queries,head.physical_direct_root(),rev,&ctx,&registry);let root=head.physical_direct_root().relation(r).unwrap();let h=root.occurrence().iter_occurrence_handles_in_logical_order().find(|&h|root.row(h)==Some(removed.clone())).unwrap();
        take_reduction_work1194();let census=cfmd_allocator::KernelAllocationCensus::snapshot();let begin=std::time::Instant::now();let effect=rt.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:r,removed:vec![(h,removed)],updated:vec![],created:vec![created]}]).unwrap();drop(head);
        let DurableRuntimeCommitOutcome::Committed(receipt)=rt.commit_source_issued_finite655(ClientTransactionId::new(u128::from(tx)),&effect).unwrap()else{panic!("commit")};let elapsed=begin.elapsed().as_secs_f64()*1000.;let after=cfmd_allocator::KernelAllocationCensus::snapshot();let work=take_reduction_work1194();assert_eq!(work.full_builds,0,"{work:?}");if cyclic{assert!(work.component_patches1201>0&&work.component_contracted_classes1201<64&&work.component_conditioned_classes1201<if connected{64*work.component_patches1201}else{64},"{work:?}");if connected{assert!(work.component_members1201==0&&work.structural_subtractions1204+work.structural_additions1204>0,"{work:?}");}if access{assert!(work.anchor_affected1202>0&&work.component_members1201==0,"{work:?}");}}else{assert!(work.junction_patches1196>0&&work.junction_affected_cohorts1197<if dynamic{400}else{100}&&work.junction_cohort_evals1197<if dynamic{800}else{200},"{work:?}");}if distinct||multi{assert!(work.junction_residual_evals1198>0&&work.junction_residual_evals1198<20,"{work:?}");}if multi{assert!(work.junction_posting_visits1197==0&&work.junction_route_moves1199==0,"{work:?}");}if dense{assert!(work.junction_cohort_evals1197<40&&work.junction_local_class_events1197<32&&work.junction_posting_visits1197<20,"{work:?}");}
        if dynamic&&tx==base+31{assert!(work.junction_promotions1199>0&&work.junction_route_moves1199>=65,"{work:?}");}
        if dynamic&&tx==base+32{assert!(work.junction_route_moves1199==0&&work.junction_residual_evals1198>0&&work.junction_posting_visits1197<8,"{work:?}");}
        let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};let head=rt.snapshot().unwrap();let current=cont1171_rows(&queries,head.physical_direct_root(),head.revision_id(),&ctx,&registry);
        for i in 0..2{
            let eqs=if connected{vec![fold,float,if i==0{eq}else{float}]}else if indirect{vec![fold,if i==0{eq}else{float}]}else if cyclic{vec![if i==0{eq}else{float}]}else if i==0{vec![float,eq]}else{vec![float,float]};let key=|r:&kernel_query::Row|kernel_query::canonical_row_key(r,&eqs,&ctx,&registry).unwrap();
            let surplus=|x:&[kernel_query::Row],y:&[kernel_query::Row]|{let mut counts=BTreeMap::new();for row in y{*counts.entry(key(row)).or_insert(0usize)+=1;}x.iter().filter(|row|{let n=counts.entry(key(row)).or_default();if *n>0{*n-=1;false}else{true}}).cloned().collect::<Vec<_>>()};
            let removed=surplus(&old[i],&current[i]);let inserted=surplus(&current[i],&old[i]);
            for (negative,expected) in [(true,&removed),(false,&inserted)]{let mut weighted=Vec::new();delta.visit_weighted_rows(ids[i],negative,|mass,row|weighted.extend(std::iter::repeat_n(row.clone(),mass as usize)));assert_eq!(&weighted,expected,"weighted {i}");if i==0{let mut actual=vec![];let present=delta.visit_product_ranges1128(ids[i],negative,|range|{for p in 0..range.mass(){assert!(range.qualified_coordinate_at1133(p).unwrap().is_empty());actual.push(range.row_at(p).unwrap());}});assert!(present||expected.is_empty());assert_eq!(&actual,expected);}}
            if i==0{for row in removed{let at=history[i].iter().position(|v|key(v)==key(&row)).unwrap();history[i].remove(at);}history[i].extend(inserted);}else{history[i]=current[i].clone();}
            verify(head.materialization(ids[i]).unwrap(),&history[i],&ctx,i==1);
        }
        println!("CONT1197_JUNCTION_EDIT variant={variant} dense={dense} mode={mode} tx={tx} ms={elapsed:.3} work={work:?} persistent_requested={} metadata_requested={} native_requested={}",after.persistent.requested_bytes-census.persistent.requested_bytes,after.metadata.requested_bytes-census.metadata.requested_bytes,after.native.requested_bytes-census.native.requested_bytes);
    };
    if connected{edit(&native,base+20,b,row(0,"k0000",1.),row(0,"k0000",2.),&mut history);}else if indirect{edit(&native,base+20,d,row(0,"common",1e16),row(0,"common",0.5),&mut history);}else if cyclic{edit(&native,base+20,b,row(0,"k0000",1e16),row(0,"k0000",0.5),&mut history);}else if multi{edit(&native,base+20,d,row(11,"outside",3.),row(11,"D2",2.),&mut history);}else if dynamic{edit(&native,base+20,c,row(100,"c",1.),row(100,"c",2.),&mut history);}else if distinct{edit(&native,base+20,a,row(2,"outside",1.),row(2,"pivot",1.),&mut history);}else if dense{edit(&native,base+20,a,row(2,"outside",1.),row(2,"aaaaaaaaaaaa",1.),&mut history);}else{edit(&native,base+20,a,row(0,"V0000",1.),row(0,"v0000",1.),&mut history);}
    let mut target=ctx.clone();target.schema=Schema::new(SchemaRevisionId::new(base+5));for &r in &relations{target.schema.define_relation_with_column_ids(ctx.schema.relation(r).unwrap().clone(),(0..3).map(|col|sid(base+200+col)).collect()).unwrap();}
    let duplicate=RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(a)),column:if anchored{2}else{0},value:if anchored{Value::F64Bits(1f64.to_bits())}else{Value::I64(1)},equivalence:if anchored{float}else{eq}};let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],relations.into_iter().map(|r|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:r,transform:if r==a{RelExpr::Union{left:Box::new(RelExpr::Scan(a)),right:Box::new(duplicate.clone())}}else{RelExpr::Scan(r)}})).collect());
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:ctx.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+8)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+9)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let mut attempts=0;let mut final_history=None;take_reduction_work1194();DeferredPhysicalObservation413::test_scan_rows1188();let migration_start=std::time::Instant::now();let migration_census=cfmd_allocator::KernelAllocationCensus::snapshot();let mut capture_start=migration_start;let mut capture_census=migration_census.clone();
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+30)),&ctx,&program,&complement,4,true,|attempt,candidate|{
        attempts+=1;let work=take_reduction_work1194();let scan_rows=DeferredPhysicalObservation413::test_scan_rows1188();let capture_ms=capture_start.elapsed().as_secs_f64()*1000.;let capture_after=cfmd_allocator::KernelAllocationCensus::snapshot();if attempt>0{assert_eq!(work.full_builds,0,"{work:?}");if cyclic{assert!(work.component_patches1201>0&&work.component_contracted_classes1201<64&&work.component_conditioned_classes1201<if connected{64*work.component_patches1201}else{64},"{work:?}");if connected{assert!(work.component_members1201==0&&work.structural_subtractions1204+work.structural_additions1204>0,"{work:?}");}if access{assert!(work.anchor_affected1202>0&&work.component_members1201==0,"{work:?}");}}else{assert!(work.junction_patches1196>0&&work.junction_affected_cohorts1197<if dynamic{400}else{100}&&work.junction_cohort_evals1197<if dynamic{800}else{200},"{work:?}");}if distinct||multi{assert!(work.junction_residual_evals1198>0&&work.junction_residual_evals1198<20,"{work:?}");}if multi{assert!(work.junction_posting_visits1197==0&&work.junction_route_moves1199==0,"{work:?}");}if dense{assert!(work.junction_cohort_evals1197<40&&work.junction_local_class_events1197<32&&work.junction_posting_visits1197<20,"{work:?}");}}
        if dynamic&&attempt==1{assert!(work.junction_promotions1199>0&&work.junction_route_moves1199>=65,"{work:?}");}
        if dynamic&&attempt==2{assert!(work.junction_route_moves1199==0&&work.junction_residual_evals1198>0&&work.junction_posting_visits1197<8,"{work:?}");}
        let expected=cont1171_rows(&queries,candidate.target.physical_direct_root(),candidate.target.revision_id(),&target,&registry);for i in 0..2{verify(candidate.target.materialization(ids[i]).unwrap(),&expected[i],&target,i==1);}final_history=Some(expected);
        println!("CONT1197_JUNCTION_CAPTURE variant={variant} dense={dense} mode={mode} attempt={attempt} ms={capture_ms:.3} scan_rows={scan_rows} work={work:?} persistent_requested={} metadata_requested={} native_requested={}",capture_after.persistent.requested_bytes-capture_census.persistent.requested_bytes,capture_after.metadata.requested_bytes-capture_census.metadata.requested_bytes,capture_after.native.requested_bytes-capture_census.native.requested_bytes);
        if connected{
            if attempt==0{edit(&native,base+31,a,row(0,"a",1.),row(0,"A",1.),&mut history);}else if attempt==1{edit(&native,base+32,c,row(2,"k0001",1.),row(2,"k0001",2.),&mut history);}
        }else if indirect{
            if attempt==0{edit(&native,base+31,d,row(2,"common",-1e16),row(2,"outside",-1e16),&mut history);}else if attempt==1{edit(&native,base+32,c,row(3,"middle",4.),row(3,"middle",3.),&mut history);}
        }else if cyclic{
            if attempt==0{let key=if anchored{0}else{2};edit(&native,base+31,a,row(key,"a",3.),row(key,"a",4.),&mut history);}else if attempt==1{edit(&native,base+32,c,row(2,"k0002",3.),row(2,"k0002",4.),&mut history);}
        }else if multi{
            if attempt==0{edit(&native,base+31,a,row(2,"outside",1.),row(2,"pivot",1.),&mut history);}else if attempt==1{edit(&native,base+32,d,row(11,"D2",2.),row(11,"outside",3.),&mut history);}
        }else if dynamic{
            if attempt==0{edit(&native,base+31,b,row(64,"v0064",2.),row(64,"pivot",2.),&mut history);}else if attempt==1{edit(&native,base+32,a,row(n as i64+1,"outside",1.),row(n as i64+1,"pivot",1.),&mut history);}
        }else if distinct{
            if attempt==0{edit(&native,base+31,c,row(2,"c",1.),row(1,"d",2.),&mut history);}else if attempt==1{edit(&native,base+32,a,row(2,"pivot",1.),row(2,"outside",1.),&mut history);}
        }else if dense{
            if attempt==0{edit(&native,base+31,c,row(2,"d",2.),row(1,"d",2.),&mut history);}else if attempt==1{edit(&native,base+32,a,row(2,"aaaaaaaaaaaa",1.),row(2,"outside",1.),&mut history);}
        }else if attempt==0{edit(&native,base+31,b,row(1,"v0001",2.),row(1,"v0002",2.),&mut history);}else if attempt==1{edit(&native,base+32,a,row(2,"V0002",1.),row(2,"V0003",2.),&mut history);}
        take_reduction_work1194();DeferredPhysicalObservation413::test_scan_rows1188();capture_census=cfmd_allocator::KernelAllocationCensus::snapshot();capture_start=std::time::Instant::now();
    }).unwrap();assert_eq!(attempts,3);let migration_ms=migration_start.elapsed().as_secs_f64()*1000.;let migration_after=cfmd_allocator::KernelAllocationCensus::snapshot();let final_history=final_history.unwrap();for i in 0..2{verify(pinned.materialization(ids[i]).unwrap(),&pinned_history[i],&ctx,i==1);}drop(pinned);drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);let check=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();for i in 0..2{verify(head.materialization(ids[i]).unwrap(),&final_history[i],&target,i==1);}};check(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);check(&cold);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("CONT1197_JUNCTION_ROLLING_N4096 variant={variant} dense={dense} mode={mode} n={n} attempts={attempts} build_ms={build_ms:.3} migration_ms={migration_ms:.3} initial_work={initial_work:?} migration_persistent_requested={} migration_metadata_requested={} migration_native_requested={} PASS",migration_after.persistent.requested_bytes-migration_census.persistent.requested_bytes,migration_after.metadata.requested_bytes-migration_census.metadata.requested_bytes,migration_after.native.requested_bytes-migration_census.native.requested_bytes);
}

#[test]
fn cont1201_cyclic_rolling_n4096_directory(){cont1196_junction_rolling_case(0,5);}
#[test]
fn cont1201_cyclic_rolling_n4096_single_file(){cont1196_junction_rolling_case(1,5);}
#[test]
fn cont1201_cyclic_rolling_n4096_encrypted(){cont1196_junction_rolling_case(2,5);}

#[test]
fn cont1202_anchor_rolling_n4096_directory(){cont1196_junction_rolling_case(0,6);}
#[test]
fn cont1202_anchor_rolling_n4096_single_file(){cont1196_junction_rolling_case(1,6);}
#[test]
fn cont1202_anchor_rolling_n4096_encrypted(){cont1196_junction_rolling_case(2,6);}

#[test]
fn cont1203_indirect_rolling_n4096_directory(){cont1196_junction_rolling_case(0,7);}
#[test]
fn cont1203_indirect_rolling_n4096_single_file(){cont1196_junction_rolling_case(1,7);}
#[test]
fn cont1203_indirect_rolling_n4096_encrypted(){cont1196_junction_rolling_case(2,7);}

#[test]
fn cont1204_connected_rolling_n4096_directory(){cont1196_junction_rolling_case(0,8);}
#[test]
fn cont1204_connected_rolling_n4096_single_file(){cont1196_junction_rolling_case(1,8);}
#[test]
fn cont1204_connected_rolling_n4096_encrypted(){cont1196_junction_rolling_case(2,8);}

#[test]
fn cont1212_composed_physical_query_lease_matrix(){
    use crate::SourceIssuedFiniteRelationEdit657;
    for mode in 0..3u64 {for staged in [false,true] {
        let base=2_212_000+mode*1000+u64::from(staged)*100;
        let (context,registry,relations,all)=cont1171_fixture(base);
        let [a,_,c]=relations;
        let queries=[all[7].clone(),all[15].clone()];
        let outputs=[sid(base+50),sid(base+51)];
        let mut target=context.clone();target.schema=Schema::new(SchemaRevisionId::new(base+5));
        for (&relation,query) in outputs.iter().zip(&queries){
            let ty=query.typecheck(&context,&registry).unwrap();
            target.schema.define_relation(RelationDef{id:relation,columns:ty.columns,semantics:ty.semantics}).unwrap();
        }
        let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],outputs.into_iter().zip(&queries).map(|(target_relation,transform)|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation,transform:transform.clone()})).collect());
        let transport=program.verify(&context,&registry).unwrap();
        for output in outputs{assert!(transport.bag_occurrence_query1104(output).is_none());}
        let row=cont1171_row;
        let initial=[vec![row(1,"A",1.),row(1,"a",2.),row(2,"z",3.)],vec![row(1,"b",1e16),row(1,"B",-1e16),row(2,"Z",7.)],vec![row(1,"a",1.),row(1,"A",2.),row(2,"z",4.)]];
        let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
        for (&relation,rows) in relations.iter().zip(&initial){model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows.clone())).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
        let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
        let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[],&registry).unwrap();
        let dir=durable_test_dir(&format!("cont1212-physical-query-{mode}-{staged}"));let file=if mode==0{dir}else{dir.with_extension("cfmd")};
        let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
        let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
        let pinned=native.snapshot().unwrap();
        let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+60)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+61)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
        let mut expected=Vec::new();let mut attempts=0;
        native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+90)),&context,&program,&complement,5,staged,|attempt,candidate|{
            attempts+=1;
            assert!(native.test_lease_remaining1098().is_some(),"composed physical Query requires lease");
            let source=PinnedDirectRelationRead::bind(candidate.source.physical_direct_root(),candidate.source.revision_id()).unwrap();
            expected=queries.iter().map(|q|q.evaluate(&source,&context,&registry).unwrap().into_rows()).collect();
            for (output,rows) in outputs.into_iter().zip(&expected){
                assert_eq!(&candidate.target.physical_direct_root().relation(output).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),rows);
            }
            if attempt>=2{return;}
            let head=native.snapshot().unwrap();let rev=head.revision_id();let relation=if attempt==0{a}else{c};
            let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation,removed:vec![],updated:vec![],created:vec![if attempt==0{row(1,"a",-1.)}else{row(1,"A",5.)}]}]).unwrap();drop(head);
            let before=native.test_lease_remaining1098().unwrap();
            assert!(matches!(native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+91+attempt as u64)),&effect).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
            let after=native.test_lease_remaining1098().unwrap();assert_eq!(after.0,before.0-1);assert!(after.3<before.3);
        }).unwrap();assert_eq!(attempts,3);
        let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();assert_eq!(head.source_semantic_context460(),&target);for (output,rows) in outputs.into_iter().zip(&expected){assert_eq!(&head.physical_direct_root().relation(output).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),rows);}};
        verify(&native);
        for (relation,rows) in relations.into_iter().zip(&initial){assert_eq!(&pinned.physical_direct_root().relation(relation).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),rows);}
        drop(pinned);drop(native);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);drop(cold);cont1168_group_cleanup(&file,mode);
        println!("CONT1212_PHYSICAL_QUERY mode={mode} staged={staged} attempts={attempts} count={} PASS",expected.iter().map(Vec::len).sum::<usize>());
    }}
}

#[test]
fn cont1212_weighted_physical_sum_rolling_n4096(){
    use crate::SourceIssuedFiniteRelationEdit657;
    for mode in 0..3u64 {
        let base=2_213_000+mode*100;let (context,registry,relations,_)=cont1171_fixture(base);let [a,b,_]=relations;let eq=sid(base+1);let fold=sid(base+3);let float=sid(base+4);let n=4096;
        let join=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:0,right_column:0,equivalence:eq};
        let queries=[cont1171_group(join.clone(),vec![1],vec![fold],AggregateSpec::ExactF64Sum{value_column:2,result_equivalence:float}),cont1171_group(RelExpr::Project{input:Box::new(join),columns:vec![5,1]},vec![],vec![],AggregateSpec::ExactF64Sum{value_column:0,result_equivalence:float})];
        let outputs=[sid(base+50),sid(base+51)];let mut target=context.clone();target.schema=Schema::new(SchemaRevisionId::new(base+5));
        for (&relation,q) in outputs.iter().zip(&queries){let ty=q.typecheck(&context,&registry).unwrap();target.schema.define_relation(RelationDef{id:relation,columns:ty.columns,semantics:ty.semantics}).unwrap();}
        let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],outputs.into_iter().zip(&queries).map(|(target_relation,q)|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation,transform:q.clone()})).collect());
        let row=cont1171_row;let initial=[(0..n).map(|i|if i==n-1{row(2,"A",f64::NAN)}else{row(1,if i==0{"A"}else{"a"},[1e16,1.,-1e16,2.][i%4])}).collect::<Vec<_>>(),(0..n).map(|i|if i==n-1{row(3,"a",f64::INFINITY)}else{row(1,"a",[1e16,1.,-1e16,2.][i%4])}).collect(),vec![]];
        let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();for (&relation,rows) in relations.iter().zip(&initial){model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows.clone())).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
        let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[],&registry).unwrap();
        let dir=durable_test_dir(&format!("cont1212-weighted-physical-sum-{mode}"));let file=if mode==0{dir}else{dir.with_extension("cfmd")};let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
        let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();let pinned=native.snapshot().unwrap();
        let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+60)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+61)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
        let expected=|attempt:usize|{let left_count=4095.+if attempt>=1{1.}else{0.};let right_count=4095.;let left_sum=3070.+if attempt>=1{3.}else{0.};let right_sum=3070.+if attempt>=2{4.}else{0.};[vec![vec![Value::Text("A".into()),Value::F64Bits(f64::to_bits(left_sum*right_count))]],vec![vec![Value::F64Bits(f64::to_bits(right_sum*left_count))]]]};
        let mut attempts=0;let start=std::time::Instant::now();let mut final_rows=expected(0);
        native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+90)),&context,&program,&complement,5,true,|attempt,candidate|{
            attempts+=1;assert!(native.test_lease_remaining1098().is_some());final_rows=expected(attempt);for (output,rows) in outputs.into_iter().zip(&final_rows){assert_eq!(&candidate.target.physical_direct_root().relation(output).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),rows);}
            if attempt>=2{return;}
            let head=native.snapshot().unwrap();let rev=head.revision_id();let edit=if attempt==0{SourceIssuedFiniteRelationEdit657{relation:a,removed:vec![],updated:vec![],created:vec![row(1,"a",3.)]}}else{let leaf=head.physical_direct_root().relation(b).unwrap();let old=row(1,"a",1.);let h=leaf.occurrence().iter_occurrence_handles_in_logical_order().find(|&h|leaf.row(h)==Some(old.clone())).unwrap();SourceIssuedFiniteRelationEdit657{relation:b,removed:vec![],updated:vec![(h,old,row(1,"a",5.))],created:vec![]}};
            let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[edit]).unwrap();drop(head);let before=native.test_lease_remaining1098().unwrap();assert!(matches!(native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+91+attempt as u64)),&effect).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));let after=native.test_lease_remaining1098().unwrap();assert_eq!(after.0,before.0-1);assert!(after.3<before.3);
        }).unwrap();assert_eq!(attempts,3);
        let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();assert_eq!(head.source_semantic_context460(),&target);for (output,rows) in outputs.into_iter().zip(&final_rows){assert_eq!(&head.physical_direct_root().relation(output).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),rows);}};
        verify(&native);for (relation,rows) in relations.into_iter().zip(&initial){assert_eq!(&pinned.physical_direct_root().relation(relation).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),rows);}drop(pinned);drop(native);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);drop(cold);cont1168_group_cleanup(&file,mode);
        println!("CONT1212_WEIGHTED_PHYSICAL_SUM mode={mode} n={n} attempts={attempts} ms={:.3} PASS",start.elapsed().as_secs_f64()*1000.);
    }
}

#[test]
fn cont1213_multiway_global_rolling_n4096(){
    use crate::SourceIssuedFiniteRelationEdit657;
    for mode in 0..3u64 {
        let base=2_214_000+mode*100;let (context,registry,relations,_)=cont1171_fixture(base);let [a,b,c]=relations;let eq=sid(base+1);let float=sid(base+4);let n=4096;
        let inner=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:0,right_column:0,equivalence:eq};
        let join=RelExpr::JoinEq{left:Box::new(inner),right:Box::new(RelExpr::Scan(c)),left_column:3,right_column:0,equivalence:eq};
        let queries=[cont1171_group(join.clone(),vec![],vec![],AggregateSpec::Count{result_equivalence:eq}),cont1171_group(join.clone(),vec![],vec![],AggregateSpec::ExactF64Sum{value_column:2,result_equivalence:float}),cont1171_group(RelExpr::Project{input:Box::new(join),columns:vec![8,1]},vec![],vec![],AggregateSpec::ExactF64Sum{value_column:0,result_equivalence:float})];
        let outputs=[sid(base+50),sid(base+51),sid(base+52)];let mut target=context.clone();target.schema=Schema::new(SchemaRevisionId::new(base+5));
        for (&relation,q) in outputs.iter().zip(&queries){let ty=q.typecheck(&context,&registry).unwrap();target.schema.define_relation(RelationDef{id:relation,columns:ty.columns,semantics:ty.semantics}).unwrap();}
        let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],outputs.into_iter().zip(&queries).map(|(target_relation,q)|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation,transform:q.clone()})).collect());
        let row=cont1171_row;let initial=[(0..n).map(|i|if i==n-1{row(2,"A",f64::NAN)}else{row(1,if i==0{"A"}else{"a"},[1e16,1.,-1e16,2.][i%4])}).collect::<Vec<_>>(),(0..n).map(|i|if i==n-1{row(3,"a",f64::INFINITY)}else{row(1,"a",[1e16,1.,-1e16,2.][i%4])}).collect(),(0..n).map(|i|if i==n-1{row(4,"a",f64::NEG_INFINITY)}else{row(1,"a",[1e16,1.,-1e16,2.][i%4])}).collect()];
        let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();for (&relation,rows) in relations.iter().zip(&initial){model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows.clone())).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
        let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[],&registry).unwrap();
        let dir=durable_test_dir(&format!("cont1213-multiway-global-{mode}"));let file=if mode==0{dir}else{dir.with_extension("cfmd")};let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
        let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();let pinned=native.snapshot().unwrap();
        let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+60)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+61)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
        let expected=|attempt:usize|{let left_count=4095_i64+if attempt>=1{1}else{0};let other=4095_i64;let left_sum=3070.+if attempt>=1{3.}else{0.};let right_sum=3070.+if attempt>=2{4.}else{0.};[vec![vec![Value::I64(left_count*other*other)]],vec![vec![Value::F64Bits(f64::to_bits(left_sum*(other*other) as f64))]],vec![vec![Value::F64Bits(f64::to_bits(right_sum*(left_count*other) as f64))]]]};
        let mut attempts=0;let start=std::time::Instant::now();let mut final_rows=expected(0);
        native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+90)),&context,&program,&complement,5,true,|attempt,candidate|{
            attempts+=1;assert!(native.test_lease_remaining1098().is_some());final_rows=expected(attempt);for (output,rows) in outputs.into_iter().zip(&final_rows){assert_eq!(&candidate.target.physical_direct_root().relation(output).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),rows);}
            if attempt>=2{return;}
            let head=native.snapshot().unwrap();let rev=head.revision_id();let edit=if attempt==0{SourceIssuedFiniteRelationEdit657{relation:a,removed:vec![],updated:vec![],created:vec![row(1,"a",3.)]}}else{let leaf=head.physical_direct_root().relation(c).unwrap();let old=row(1,"a",1.);let h=leaf.occurrence().iter_occurrence_handles_in_logical_order().find(|&h|leaf.row(h)==Some(old.clone())).unwrap();SourceIssuedFiniteRelationEdit657{relation:c,removed:vec![],updated:vec![(h,old,row(1,"a",5.))],created:vec![]}};
            let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[edit]).unwrap();drop(head);let before=native.test_lease_remaining1098().unwrap();assert!(matches!(native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+91+attempt as u64)),&effect).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));let after=native.test_lease_remaining1098().unwrap();assert_eq!(after.0,before.0-1);assert!(after.3<before.3);
        }).unwrap();assert_eq!(attempts,3);
        let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();assert_eq!(head.source_semantic_context460(),&target);for (output,rows) in outputs.into_iter().zip(&final_rows){assert_eq!(&head.physical_direct_root().relation(output).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),rows);}};
        verify(&native);for (relation,rows) in relations.into_iter().zip(&initial){assert_eq!(&pinned.physical_direct_root().relation(relation).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),rows);}drop(pinned);drop(native);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);drop(cold);cont1168_group_cleanup(&file,mode);
        println!("CONT1213_MULTIWAY_GLOBAL mode={mode} n={n} attempts={attempts} ms={:.3} PASS",start.elapsed().as_secs_f64()*1000.);
    }
}

#[test]
fn cont1214_tree_global_rolling_n4096(){
    use crate::SourceIssuedFiniteRelationEdit657;
    for mode in 0..3u64 {
        let base=2_215_000+mode*100;let (context,registry,relations,_)=cont1171_fixture(base);let [a,b,c]=relations;let eq=sid(base+1);let float=sid(base+4);let fold=sid(base+3);let n=4096;
        let inner=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:0,right_column:0,equivalence:eq};
        let join=RelExpr::JoinEq{left:Box::new(inner),right:Box::new(RelExpr::Scan(c)),left_column:4,right_column:1,equivalence:fold};
        let queries=[cont1171_group(join.clone(),vec![],vec![],AggregateSpec::Count{result_equivalence:eq}),cont1171_group(join.clone(),vec![],vec![],AggregateSpec::ExactF64Sum{value_column:2,result_equivalence:float}),cont1171_group(RelExpr::Project{input:Box::new(join),columns:vec![8,1]},vec![],vec![],AggregateSpec::ExactF64Sum{value_column:0,result_equivalence:float})];
        let outputs=[sid(base+50),sid(base+51),sid(base+52)];let mut target=context.clone();target.schema=Schema::new(SchemaRevisionId::new(base+5));
        for (&relation,q) in outputs.iter().zip(&queries){let ty=q.typecheck(&context,&registry).unwrap();target.schema.define_relation(RelationDef{id:relation,columns:ty.columns,semantics:ty.semantics}).unwrap();}
        let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],outputs.into_iter().zip(&queries).map(|(target_relation,q)|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation,transform:q.clone()})).collect());
        let row=cont1171_row;let initial=[(0..n).map(|i|if i==n-1{row(2,"A",f64::NAN)}else{row(1,if i==0{"A"}else{"a"},[1e16,1.,-1e16,2.][i%4])}).collect::<Vec<_>>(),(0..n).map(|i|if i==n-1{row(3,"a",f64::INFINITY)}else{row(1,"a",[1e16,1.,-1e16,2.][i%4])}).collect(),(0..n).map(|i|if i==n-1{row(4,"dormant",f64::NEG_INFINITY)}else{row(1,"a",[1e16,1.,-1e16,2.][i%4])}).collect()];
        let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();for (&relation,rows) in relations.iter().zip(&initial){model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows.clone())).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
        let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[],&registry).unwrap();
        let dir=durable_test_dir(&format!("cont1214-tree-global-{mode}"));let file=if mode==0{dir}else{dir.with_extension("cfmd")};let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
        let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();let pinned=native.snapshot().unwrap();
        let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+60)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+61)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
        let expected=|attempt:usize|{let left_count=4095_i64+if attempt>=1{1}else{0};let other=4095_i64;let left_sum=3070.+if attempt>=1{3.}else{0.};let right_sum=3070.+if attempt>=2{4.}else{0.};[vec![vec![Value::I64(left_count*other*other)]],vec![vec![Value::F64Bits(f64::to_bits(left_sum*(other*other) as f64))]],vec![vec![Value::F64Bits(f64::to_bits(right_sum*(left_count*other) as f64))]]]};
        let mut attempts=0;let start=std::time::Instant::now();let mut final_rows=expected(0);
        native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+90)),&context,&program,&complement,5,true,|attempt,candidate|{
            attempts+=1;assert!(native.test_lease_remaining1098().is_some());final_rows=expected(attempt);for (output,rows) in outputs.into_iter().zip(&final_rows){assert_eq!(&candidate.target.physical_direct_root().relation(output).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),rows);}
            if attempt>=2{return;}
            let head=native.snapshot().unwrap();let rev=head.revision_id();let edit=if attempt==0{SourceIssuedFiniteRelationEdit657{relation:a,removed:vec![],updated:vec![],created:vec![row(1,"a",3.)]}}else{let leaf=head.physical_direct_root().relation(c).unwrap();let old=row(1,"a",1.);let h=leaf.occurrence().iter_occurrence_handles_in_logical_order().find(|&h|leaf.row(h)==Some(old.clone())).unwrap();SourceIssuedFiniteRelationEdit657{relation:c,removed:vec![],updated:vec![(h,old,row(1,"a",5.))],created:vec![]}};
            let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[edit]).unwrap();drop(head);let before=native.test_lease_remaining1098().unwrap();assert!(matches!(native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+91+attempt as u64)),&effect).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));let after=native.test_lease_remaining1098().unwrap();assert_eq!(after.0,before.0-1);assert!(after.3<before.3);
        }).unwrap();assert_eq!(attempts,3);
        let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();assert_eq!(head.source_semantic_context460(),&target);for (output,rows) in outputs.into_iter().zip(&final_rows){assert_eq!(&head.physical_direct_root().relation(output).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),rows);}};
        verify(&native);for (relation,rows) in relations.into_iter().zip(&initial){assert_eq!(&pinned.physical_direct_root().relation(relation).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),rows);}drop(pinned);drop(native);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);drop(cold);cont1168_group_cleanup(&file,mode);
        println!("CONT1214_TREE_GLOBAL mode={mode} n={n} attempts={attempts} ms={:.3} PASS",start.elapsed().as_secs_f64()*1000.);
    }
}

#[test]
fn cont1216_tree_group_rolling_n4096(){
    use crate::SourceIssuedFiniteRelationEdit657;
    for mode in 0..3u64 {
        let base=2_216_000+mode*100;let (context,registry,relations,_)=cont1171_fixture(base);let [a,b,c]=relations;let eq=sid(base+1);let float=sid(base+4);let fold=sid(base+3);let n=4096;
        let inner=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:0,right_column:0,equivalence:eq};
        let join=RelExpr::JoinEq{left:Box::new(inner),right:Box::new(RelExpr::Scan(c)),left_column:4,right_column:1,equivalence:fold};
        let queries=[cont1171_group(join.clone(),vec![1,4,6],vec![fold,fold,eq],AggregateSpec::Count{result_equivalence:eq}),cont1171_group(join.clone(),vec![1,4,6],vec![fold,fold,eq],AggregateSpec::ExactF64Sum{value_column:2,result_equivalence:float}),cont1171_group(RelExpr::Project{input:Box::new(join),columns:vec![6,1,4,8]},vec![1,2,0],vec![fold,fold,eq],AggregateSpec::ExactF64Sum{value_column:3,result_equivalence:float})];
        let outputs=[sid(base+50),sid(base+51),sid(base+52)];let mut target=context.clone();target.schema=Schema::new(SchemaRevisionId::new(base+5));
        for (&relation,q) in outputs.iter().zip(&queries){let ty=q.typecheck(&context,&registry).unwrap();target.schema.define_relation(RelationDef{id:relation,columns:ty.columns,semantics:ty.semantics}).unwrap();}
        let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],outputs.into_iter().zip(&queries).map(|(target_relation,q)|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation,transform:q.clone()})).collect());
        let row=cont1171_row;let vals=[1e16,1.,-1e16,2.];
        let initial=[(0..n).map(|i|if i==n-1{row(2,"Alpha",f64::NAN)}else{row(1,if i==0{"Alpha"}else if i==1{"Beta"}else if i%2==0{"alpha"}else{"beta"},vals[i%4])}).collect::<Vec<_>>(),(0..n).map(|i|if i==n-1{row(3,"x",f64::INFINITY)}else{row(1,if i==0{"X"}else if i==1{"Y"}else if i%2==0{"x"}else{"y"},vals[i%4])}).collect(),(0..n).map(|i|if i==n-1{row(20,"dormant",f64::NEG_INFINITY)}else{row(if i%4<2{10}else{20},if i%2==0{"x"}else{"y"},vals[i%4])}).collect()];
        let expected=|data:&[Vec<kernel_query::Row>;3]|{
            let tag=|r:&kernel_query::Row|match &r[1]{Value::Text(s)=>s.to_ascii_lowercase(),_=>panic!("text fixture")};
            let select=|role:usize,k:i64,t:&str|data[role].iter().enumerate().filter(|(_,r)|r[0]==Value::I64(k)&&tag(r)==t).map(|(i,_)|i).collect::<Vec<_>>();
            let mut groups=Vec::new();for at in ["alpha","beta"]{for bt in ["x","y"]{for ck in [10,20]{
                let a=select(0,1,at);let b=select(1,1,bt);let c=select(2,ck,bt);
                if a.is_empty()||b.is_empty()||c.is_empty(){continue;}
                let first=(a[0],b[0],c[0]);let mass=a.len()*b.len()*c.len();
                let mut sa=kernel_aggregate::ExactF64Sum::default();for &i in &a{let Value::F64Bits(bits)=data[0][i][2]else{panic!("sum fixture")};sa.add(f64::from_bits(bits)).unwrap();}sa.multiply_exact(&kernel_exact::ExactNatural::from_u128((b.len()*c.len()) as u128));
                let mut sc=kernel_aggregate::ExactF64Sum::default();for &i in &c{let Value::F64Bits(bits)=data[2][i][2]else{panic!("sum fixture")};sc.add(f64::from_bits(bits)).unwrap();}sc.multiply_exact(&kernel_exact::ExactNatural::from_u128((a.len()*b.len()) as u128));
                let key=vec![data[0][a[0]][1].clone(),data[1][b[0]][1].clone(),Value::I64(ck)];
                let mut count=key.clone();count.push(Value::I64(mass as i64));let mut ar=key.clone();ar.push(Value::F64Bits(sa.finish().to_bits()));let mut cr=key;cr.push(Value::F64Bits(sc.finish().to_bits()));groups.push((first,[count,ar,cr]));
            }}}
            groups.sort_unstable_by_key(|g|g.0);std::array::from_fn::<_,3,_>(|i|groups.iter().map(|(_,r)|r[i].clone()).collect::<Vec<_>>())
        };
        let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();for (&relation,rows) in relations.iter().zip(&initial){model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows.clone())).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
        let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[],&registry).unwrap();
        let dir=durable_test_dir(&format!("cont1216-tree-group-{mode}"));let file=if mode==0{dir}else{dir.with_extension("cfmd")};let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
        let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();let pinned=native.snapshot().unwrap();
        let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+60)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+61)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
        let mut attempts=0;let start=std::time::Instant::now();let mut data=initial.clone();let mut final_rows=expected(&data);let mass=final_rows[0].iter().map(|r|if let Value::I64(n)=r[3]{n}else{panic!("count fixture")}).sum::<i64>();assert_eq!(final_rows[0].len(),8);
        native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+90)),&context,&program,&complement,5,true,|attempt,candidate|{
            attempts+=1;assert!(native.test_lease_remaining1098().is_some());final_rows=expected(&data);for (output,rows) in outputs.into_iter().zip(&final_rows){assert_eq!(&candidate.target.physical_direct_root().relation(output).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),rows);}
            if attempt>=2{return;}
            let head=native.snapshot().unwrap();let rev=head.revision_id();let edits=if attempt==0{let created=row(1,"aLPHa",3.);data[0].push(created.clone());vec![SourceIssuedFiniteRelationEdit657{relation:a,removed:vec![],updated:vec![],created:vec![created]}]}else{
                let olda=data[0].remove(0);let la=head.physical_direct_root().relation(a).unwrap();let ha=la.occurrence().iter_occurrence_handles_in_logical_order().next().unwrap();assert_eq!(la.row(ha),Some(olda.clone()));
                let oldc=data[2][10].clone();let mut newc=oldc.clone();newc[2]=Value::F64Bits(5f64.to_bits());data[2][10]=newc.clone();let lc=head.physical_direct_root().relation(c).unwrap();let hc=lc.occurrence().iter_occurrence_handles_in_logical_order().find(|&h|lc.row(h)==Some(oldc.clone())).unwrap();
                vec![SourceIssuedFiniteRelationEdit657{relation:a,removed:vec![(ha,olda)],updated:vec![],created:vec![]},SourceIssuedFiniteRelationEdit657{relation:c,removed:vec![],updated:vec![(hc,oldc,newc)],created:vec![]}]
            };
            let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&edits).unwrap();drop(head);let before=native.test_lease_remaining1098().unwrap();assert!(matches!(native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+91+attempt as u64)),&effect).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));let after=native.test_lease_remaining1098().unwrap();assert_eq!(after.0,before.0-1);assert!(after.3<before.3);println!("CONT1216_TREE_GROUP_EDIT mode={mode} attempt={attempt} coordinates={} bytes={} work={}",before.1-after.1,before.2-after.2,before.3-after.3);
        }).unwrap();assert_eq!(attempts,3);
        let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();assert_eq!(head.source_semantic_context460(),&target);for (output,rows) in outputs.into_iter().zip(&final_rows){assert_eq!(&head.physical_direct_root().relation(output).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),rows);}};
        verify(&native);for (relation,rows) in relations.into_iter().zip(&initial){assert_eq!(&pinned.physical_direct_root().relation(relation).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),rows);}drop(pinned);drop(native);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);drop(cold);cont1168_group_cleanup(&file,mode);
        println!("CONT1216_TREE_GROUP_ROLLING mode={mode} n={n} mass={mass} groups={} attempts={attempts} ms={:.3} PASS",final_rows[0].len(),start.elapsed().as_secs_f64()*1000.);
    }
}

#[test]
fn cont1217_tree_quotient_rolling_n4096(){
    use crate::SourceIssuedFiniteRelationEdit657;
    for mode in 0..3u64 {
        let base=2_217_000+mode*100;let (context,registry,relations,_)=cont1171_fixture(base);let [a,b,c]=relations;let eq=sid(base+1);let fold=sid(base+3);let n=4096;
        let inner=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:0,right_column:0,equivalence:eq};
        let join=RelExpr::JoinEq{left:Box::new(inner),right:Box::new(RelExpr::Scan(c)),left_column:4,right_column:1,equivalence:fold};
        let columns=vec![1,4,6];let eqs=vec![fold,fold,eq];
        let distinct=|input|RelExpr::Distinct{input:Box::new(input),column_equivalences:eqs.clone()};
        let project=|input|RelExpr::Project{input:Box::new(input),columns:columns.clone()};
        let set_scan=|relation|RelExpr::Distinct{input:Box::new(RelExpr::Scan(relation)),column_equivalences:vec![eq,fold,sid(base+4)]};
        let set_inner=RelExpr::JoinEq{left:Box::new(set_scan(a)),right:Box::new(set_scan(b)),left_column:0,right_column:0,equivalence:eq};
        let set_join=RelExpr::JoinEq{left:Box::new(set_inner),right:Box::new(set_scan(c)),left_column:4,right_column:1,equivalence:fold};
        let quotient=distinct(project(join));
        let queries=[quotient.clone(),project(set_join),cont1171_group(quotient,vec![],vec![],AggregateSpec::Count{result_equivalence:eq})];
        let outputs=[sid(base+50),sid(base+51),sid(base+52)];let mut target=context.clone();target.schema=Schema::new(SchemaRevisionId::new(base+5));
        for (&relation,q) in outputs.iter().zip(&queries){let ty=q.typecheck(&context,&registry).unwrap();target.schema.define_relation(RelationDef{id:relation,columns:ty.columns,semantics:ty.semantics}).unwrap();}
        let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],outputs.into_iter().zip(&queries).map(|(target_relation,q)|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation,transform:q.clone()})).collect());
        let row=cont1171_row;
        let initial=[(0..n).map(|i|if i==n-1{row(2,"Alpha",f64::NAN)}else{row(1,if i==0{"Alpha"}else if i==1{"Beta"}else if i%2==0{"alpha"}else{"beta"},i as f64)}).collect::<Vec<_>>(),(0..n).map(|i|if i==n-1{row(3,"x",f64::INFINITY)}else{row(1,if i==0{"X"}else if i==1{"Y"}else if i%2==0{"x"}else{"y"},i as f64)}).collect(),(0..n).map(|i|if i==n-1{row(20,"dormant",f64::NEG_INFINITY)}else{row(if i%4<2{10}else{20},if i%2==0{"x"}else{"y"},i as f64)}).collect()];
        let expected=|data:&[Vec<kernel_query::Row>;3]|{
            let tag=|r:&kernel_query::Row|match &r[1]{Value::Text(s)=>s.to_ascii_lowercase(),_=>panic!("text fixture")};
            let select=|role:usize,k:i64,t:&str|data[role].iter().enumerate().filter(|(_,r)|r[0]==Value::I64(k)&&tag(r)==t).map(|(i,_)|i).collect::<Vec<_>>();
            let mut groups=Vec::new();for at in ["alpha","beta"]{for bt in ["x","y"]{for ck in [10,20]{
                let a=select(0,1,at);let b=select(1,1,bt);let c=select(2,ck,bt);
                if a.is_empty()||b.is_empty()||c.is_empty(){continue;}
                let first=(a[0],b[0],c[0]);
                let key=vec![data[0][a[0]][1].clone(),data[1][b[0]][1].clone(),Value::I64(ck)];
                groups.push((first,key));
            }}}
            groups.sort_unstable_by_key(|g|g.0);let rows=groups.into_iter().map(|(_,r)|r).collect::<Vec<_>>();let count=vec![vec![Value::I64(rows.len() as i64)]];[rows.clone(),rows,count]
        };
        let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();for (&relation,rows) in relations.iter().zip(&initial){model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows.clone())).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
        let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[],&registry).unwrap();
        let dir=durable_test_dir(&format!("cont1217-tree-quotient-{mode}"));let file=if mode==0{dir}else{dir.with_extension("cfmd")};let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
        let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();let pinned=native.snapshot().unwrap();
        let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+60)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+61)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
        let mut attempts=0;let start=std::time::Instant::now();let mut data=initial.clone();let mut final_rows=expected(&data);let mass=4095u128*(2048u128*2048+2047u128*2047);assert_eq!(final_rows[0].len(),8);
        native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+90)),&context,&program,&complement,5,true,|attempt,candidate|{
            attempts+=1;assert!(native.test_lease_remaining1098().is_some());final_rows=expected(&data);for (output,rows) in outputs.into_iter().zip(&final_rows){assert_eq!(&candidate.target.physical_direct_root().relation(output).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),rows);}
            if attempt>=2{return;}
            let head=native.snapshot().unwrap();let rev=head.revision_id();let edits=if attempt==0{let created=row(1,"aLPHa",3.);data[0].push(created.clone());vec![SourceIssuedFiniteRelationEdit657{relation:a,removed:vec![],updated:vec![],created:vec![created]}]}else{
                let olda=data[0].remove(0);let la=head.physical_direct_root().relation(a).unwrap();let ha=la.occurrence().iter_occurrence_handles_in_logical_order().next().unwrap();assert_eq!(la.row(ha),Some(olda.clone()));
                let oldc=data[2][10].clone();let mut newc=oldc.clone();newc[2]=Value::F64Bits(5f64.to_bits());data[2][10]=newc.clone();let lc=head.physical_direct_root().relation(c).unwrap();let hc=lc.occurrence().iter_occurrence_handles_in_logical_order().find(|&h|lc.row(h)==Some(oldc.clone())).unwrap();
                vec![SourceIssuedFiniteRelationEdit657{relation:a,removed:vec![(ha,olda)],updated:vec![],created:vec![]},SourceIssuedFiniteRelationEdit657{relation:c,removed:vec![],updated:vec![(hc,oldc,newc)],created:vec![]}]
            };
            let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&edits).unwrap();drop(head);let before=native.test_lease_remaining1098().unwrap();assert!(matches!(native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+91+attempt as u64)),&effect).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));let after=native.test_lease_remaining1098().unwrap();assert_eq!(after.0,before.0-1);assert!(after.3<before.3);println!("CONT1217_TREE_QUOTIENT_EDIT mode={mode} attempt={attempt} coordinates={} bytes={} work={}",before.1-after.1,before.2-after.2,before.3-after.3);
        }).unwrap();assert_eq!(attempts,3);
        let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();assert_eq!(head.source_semantic_context460(),&target);for (output,rows) in outputs.into_iter().zip(&final_rows){assert_eq!(&head.physical_direct_root().relation(output).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),rows);}};
        verify(&native);for (relation,rows) in relations.into_iter().zip(&initial){assert_eq!(&pinned.physical_direct_root().relation(relation).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),rows);}drop(pinned);drop(native);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);drop(cold);cont1168_group_cleanup(&file,mode);
        println!("CONT1217_TREE_QUOTIENT_ROLLING mode={mode} n={n} mass={mass} groups={} attempts={attempts} ms={:.3} PASS",final_rows[0].len(),start.elapsed().as_secs_f64()*1000.);
    }
}

#[test]
fn cont1218_conditioned_tree_rolling_n4096(){cont1218_conditioned_tree_rolling_case1228(false,false,false);}
#[test]
fn cont1228_typed_crossing_tree_rolling_n4096(){cont1218_conditioned_tree_rolling_case1228(true,false,false);}
#[test]
fn cont1229_typed_local_tree_rolling_n4096(){cont1218_conditioned_tree_rolling_case1228(true,true,false);}
#[test]
fn cont1242_unordered_tree_rolling_n4096(){cont1218_conditioned_tree_rolling_case1228(true,false,true);}
fn cont1218_conditioned_tree_rolling_case1228(typed:bool,local:bool,unordered:bool){
    use crate::SourceIssuedFiniteRelationEdit657;
    use kernel_schema::StructuralEquivalenceDef as E;
    for mode in 0..3u64 {
        let base=(if unordered{2_242_000}else if local{2_229_000}else if typed{2_228_000}else{2_218_000})+mode*100;let (mut context,registry,relations,_)=cont1171_fixture(base);let [a,b,c]=relations;let eq=sid(base+1);let float=sid(base+4);let mut fold=sid(base+3);let n=4096;
        if typed {
            let old=context.schema.clone();let mut schema=Schema::new(old.revision);
            let opt_exact=sid(base+20);let opt_fold=sid(base+21);let seq_exact=sid(base+22);let seq_fold=sid(base+23);
            let key_type=if unordered{
                schema.define_structural_equivalence(opt_exact,E::Set{element:sid(base+2)}).unwrap();
                schema.define_structural_equivalence(opt_fold,E::Set{element:fold}).unwrap();
                schema.define_structural_equivalence(seq_exact,E::Bag{element:opt_exact}).unwrap();
                schema.define_structural_equivalence(seq_fold,E::Bag{element:opt_fold}).unwrap();
                TypeExpr::Bag{element:Box::new(TypeExpr::Set{element:Box::new(TypeExpr::Scalar(ScalarType::Text)),equivalence:sid(base+2)}),equivalence:opt_exact}
            }else{
                schema.define_structural_equivalence(opt_exact,E::Option{inner:sid(base+2)}).unwrap();
                schema.define_structural_equivalence(opt_fold,E::Option{inner:fold}).unwrap();
                schema.define_structural_equivalence(seq_exact,E::Seq{element:opt_exact}).unwrap();
                schema.define_structural_equivalence(seq_fold,E::Seq{element:opt_fold}).unwrap();
                TypeExpr::Seq(Box::new(TypeExpr::Option(Box::new(TypeExpr::Scalar(ScalarType::Text)))))
            };
            for id in relations{let mut def=old.relation(id).unwrap().clone();def.columns[1]=key_type.clone();def.semantics=RelationSemantics::Bag{column_equivalences:vec![eq,seq_exact,float]};schema.define_relation(def).unwrap();}
            context.schema=schema;fold=seq_fold;
        }
        let tag_value=|text:&str|if unordered{
            let set=|items:Vec<Value>|Value::Set{equivalence:sid(base+2),elements:items.into()};
            let mut items=vec![Value::Text(text.into()),Value::Text("anchor".into())];let reversed=text==text.to_ascii_lowercase();if reversed{items.reverse();}
            let mut entries=vec![(set(items),2),(set(vec![Value::Text("fixed".into())]),1)];if reversed{entries.reverse();}
            Value::Bag{equivalence:sid(base+20),entries:entries.into()}
        }else if typed{Value::Seq(vec![Value::Option(None),Value::Option(Some(kernel_model::PayloadBox::new(Value::Text(text.into()))))].into())}else{Value::Text(text.into())};
        let inner=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:0,right_column:0,equivalence:eq};
        let join=RelExpr::JoinEq{left:Box::new(inner),right:Box::new(RelExpr::Scan(c)),left_column:4,right_column:1,equivalence:fold};
        let join=RelExpr::FilterEqColumns{input:Box::new(join),left_column:1,right_column:7,equivalence:fold};
        let join=RelExpr::FilterEqConst{input:Box::new(join),column:0,value:Value::I64(1),equivalence:eq};
        let join=if local{RelExpr::FilterEqConst{input:Box::new(join),column:1,value:tag_value("x"),equivalence:fold}}else{join};
        let queries=[cont1171_group(join.clone(),vec![1,4,6],vec![fold,fold,eq],AggregateSpec::Count{result_equivalence:eq}),cont1171_group(join.clone(),vec![1,4,6],vec![fold,fold,eq],AggregateSpec::ExactF64Sum{value_column:2,result_equivalence:float}),cont1171_group(RelExpr::Project{input:Box::new(join.clone()),columns:vec![6,1,4,8]},vec![1,2,0],vec![fold,fold,eq],AggregateSpec::ExactF64Sum{value_column:3,result_equivalence:float}),
            RelExpr::Distinct{input:Box::new(RelExpr::Project{input:Box::new(join.clone()),columns:vec![1,4,6]}),column_equivalences:vec![fold,fold,eq]},cont1171_group(join,vec![],vec![],AggregateSpec::Count{result_equivalence:eq})];
        let outputs=[sid(base+50),sid(base+51),sid(base+52),sid(base+53),sid(base+54)];let mut target=context.clone();target.schema=Schema::new(SchemaRevisionId::new(base+5));for (id,def) in context.schema.structural_equivalences(){target.schema.define_structural_equivalence(id,def.clone()).unwrap();}
        for (&relation,q) in outputs.iter().zip(&queries){let ty=q.typecheck(&context,&registry).unwrap();target.schema.define_relation(RelationDef{id:relation,columns:ty.columns,semantics:ty.semantics}).unwrap();let p=kernel_query::RelDifferentialProgram::compile(q,&context,&registry).unwrap();assert!(kernel_query::OrderedOccurrenceGraph1105::projected_tree_bootstrap1216(&p).unwrap());}
        let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],outputs.into_iter().zip(&queries).map(|(target_relation,q)|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation,transform:q.clone()})).collect());
        let row=|key,text:&str,v:f64|vec![Value::I64(key),tag_value(text),Value::F64Bits(v.to_bits())];let vals=[1e16,1.,-1e16,2.];
        let initial=[(0..n).map(|i|if i==n-1{row(2,"X",f64::NAN)}else{row(1,if i==0{"X"}else if i==1{"Y"}else if i%2==0{"x"}else{"y"},vals[i%4])}).collect::<Vec<_>>(),(0..n).map(|i|if i==n-1{row(3,"x",f64::INFINITY)}else{row(1,if i==0{"X"}else if i==1{"Y"}else if i%2==0{"x"}else{"y"},vals[i%4])}).collect(),(0..n).map(|i|if i==n-1{row(20,"dormant",f64::NEG_INFINITY)}else{row(if i%4<2{10}else{20},if i%2==0{"x"}else{"y"},vals[i%4])}).collect()];
        let expected=|data:&[Vec<kernel_query::Row>;3]|{
            let tag=|r:&kernel_query::Row|match &r[1]{Value::Text(s)=>s.to_ascii_lowercase(),Value::Seq(items)=>match &items[1]{Value::Option(Some(v))=>match v.as_ref(){Value::Text(s)=>s.to_ascii_lowercase(),_=>panic!("nested text")},_=>panic!("nested option")},Value::Bag{entries,..}=>{let (value,_)=entries.iter().find(|(_,count)|*count==2).unwrap();let Value::Set{elements,..}=value else{panic!("nested set")};elements.iter().find_map(|value|match value{Value::Text(text) if text.as_ref()!="anchor"=>Some(text.to_ascii_lowercase()),_=>None}).unwrap()},_=>panic!("text fixture")};
            let select=|role:usize,k:i64,t:&str|data[role].iter().enumerate().filter(|(_,r)|r[0]==Value::I64(k)&&tag(r)==t).map(|(i,_)|i).collect::<Vec<_>>();
            let mut groups=Vec::new();let mut total=0usize;for at in ["x","y"]{for bt in ["x","y"]{for ck in [10,20]{
                if at!=bt||local&&at!="x"{continue;}
                let a=select(0,1,at);let b=select(1,1,bt);let c=select(2,ck,bt);
                if a.is_empty()||b.is_empty()||c.is_empty(){continue;}
                let first=(a[0],b[0],c[0]);let mass=a.len()*b.len()*c.len();total+=mass;
                let mut sa=kernel_aggregate::ExactF64Sum::default();for &i in &a{let Value::F64Bits(bits)=data[0][i][2]else{panic!("sum fixture")};sa.add(f64::from_bits(bits)).unwrap();}sa.multiply_exact(&kernel_exact::ExactNatural::from_u128((b.len()*c.len()) as u128));
                let mut sc=kernel_aggregate::ExactF64Sum::default();for &i in &c{let Value::F64Bits(bits)=data[2][i][2]else{panic!("sum fixture")};sc.add(f64::from_bits(bits)).unwrap();}sc.multiply_exact(&kernel_exact::ExactNatural::from_u128((a.len()*b.len()) as u128));
                let key=vec![data[0][a[0]][1].clone(),data[1][b[0]][1].clone(),Value::I64(ck)];
                let mut count=key.clone();count.push(Value::I64(mass as i64));let mut ar=key.clone();ar.push(Value::F64Bits(sa.finish().to_bits()));let mut cr=key.clone();cr.push(Value::F64Bits(sc.finish().to_bits()));groups.push((first,[count,ar,cr,key]));
            }}}
            groups.sort_unstable_by_key(|g|g.0);std::array::from_fn::<_,5,_>(|i|if i==4{vec![vec![Value::I64(total as i64)]]}else{groups.iter().map(|(_,r)|r[i].clone()).collect::<Vec<_>>()})
        };
        let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();for (&relation,rows) in relations.iter().zip(&initial){model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows.clone())).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
        let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[],&registry).unwrap();
        let dir=durable_test_dir(&format!("cont1228-conditioned-tree-{typed}-{local}-{unordered}-{mode}"));let file=if mode==0{dir}else{dir.with_extension("cfmd")};let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
        let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();let pinned=native.snapshot().unwrap();
        let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+60)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+61)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
        let mut attempts=0;let start=std::time::Instant::now();let mut data=initial.clone();let mut final_rows=expected(&data);let mass=final_rows[0].iter().map(|r|if let Value::I64(n)=r[3]{n}else{panic!("count fixture")}).sum::<i64>();assert_eq!(final_rows[0].len(),if local{2}else{4});
        native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+90)),&context,&program,&complement,5,true,|attempt,candidate|{
            attempts+=1;assert!(native.test_lease_remaining1098().is_some());final_rows=expected(&data);for (output,rows) in outputs.into_iter().zip(&final_rows){assert_eq!(&candidate.target.physical_direct_root().relation(output).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),rows);}
            if attempt>=2{return;}
            let head=native.snapshot().unwrap();let rev=head.revision_id();let edits=if attempt==0{let created=row(1,"x",3.);data[0].push(created.clone());vec![SourceIssuedFiniteRelationEdit657{relation:a,removed:vec![],updated:vec![],created:vec![created]}]}else{
                let olda=data[0].remove(0);let la=head.physical_direct_root().relation(a).unwrap();let ha=la.occurrence().iter_occurrence_handles_in_logical_order().next().unwrap();assert_eq!(la.row(ha),Some(olda.clone()));
                let oldc=data[2][10].clone();let mut newc=oldc.clone();newc[1]=tag_value("Y");newc[2]=Value::F64Bits(5f64.to_bits());data[2][10]=newc.clone();let lc=head.physical_direct_root().relation(c).unwrap();let hc=lc.occurrence().iter_occurrence_handles_in_logical_order().find(|&h|lc.row(h)==Some(oldc.clone())).unwrap();
                vec![SourceIssuedFiniteRelationEdit657{relation:a,removed:vec![(ha,olda)],updated:vec![],created:vec![]},SourceIssuedFiniteRelationEdit657{relation:c,removed:vec![],updated:vec![(hc,oldc,newc)],created:vec![]}]
            };
            let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&edits).unwrap();drop(head);let before=native.test_lease_remaining1098().unwrap();assert!(matches!(native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+91+attempt as u64)),&effect).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));let after=native.test_lease_remaining1098().unwrap();assert_eq!(after.0,before.0-1);assert!(after.3<before.3);println!("CONT1228_CONDITIONED_TREE_EDIT typed={typed} local={local} mode={mode} attempt={attempt} coordinates={} bytes={} work={}",before.1-after.1,before.2-after.2,before.3-after.3);
        }).unwrap();assert_eq!(attempts,3);
        let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();assert_eq!(head.source_semantic_context460(),&target);for (output,rows) in outputs.into_iter().zip(&final_rows){assert_eq!(&head.physical_direct_root().relation(output).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),rows);}};
        verify(&native);for (relation,rows) in relations.into_iter().zip(&initial){assert_eq!(&pinned.physical_direct_root().relation(relation).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),rows);}drop(pinned);drop(native);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);drop(cold);cont1168_group_cleanup(&file,mode);
        println!("CONT1228_CONDITIONED_TREE_ROLLING typed={typed} local={local} unordered={unordered} mode={mode} n={n} mass={mass} groups={} attempts={attempts} ms={:.3} PASS",final_rows[0].len(),start.elapsed().as_secs_f64()*1000.);
    }
}


#[test]
fn cont1220_blocker_tree_rolling_n4096(){cont1220_blocker_tree_rolling_case1221(false);}
#[test]
fn cont1221_composed_debt_rolling_n4096(){cont1220_blocker_tree_rolling_case1221(true);}
fn cont1220_blocker_tree_rolling_case1221(composed:bool){
    use crate::SourceIssuedFiniteRelationEdit657;
    for mode in 0..3u64{
        let base=2_219_000+mode*100;let (mut context,registry,[a,b,left],_)=cont1171_fixture(base);let gate=sid(base+13);let other=sid(base+14);let eq=sid(base+1);let n=4096usize;
        for id in [gate,other]{let mut def=context.schema.relation(a).unwrap().clone();def.id=id;context.schema.define_relation(def).unwrap();}
        let relations=[a,b,left,gate,other];let join=|l,r|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:0,right_column:0,equivalence:eq};
        let mut tree=RelExpr::Scan(a);for r in [b,a,b,a,b,gate]{tree=join(tree,RelExpr::Scan(r));}
        let projected=RelExpr::Project{input:Box::new(tree),columns:vec![0,1,2]};
        let union=RelExpr::Union{left:Box::new(projected.clone()),right:Box::new(RelExpr::Scan(other))};
        let right=if composed{RelExpr::Difference{left:Box::new(union.clone()),right:Box::new(projected.clone())}}else{projected};
        let queries=[RelExpr::AntiJoin{left:Box::new(RelExpr::Scan(left)),right:Box::new(union),left_column:0,right_column:0,equivalence:eq},RelExpr::Difference{left:Box::new(RelExpr::Scan(left)),right:Box::new(right)}];
        let outputs=[sid(base+50),sid(base+51)];let mut target=context.clone();target.schema=Schema::new(SchemaRevisionId::new(base+5));
        for (&relation,q) in outputs.iter().zip(&queries){let ty=q.typecheck(&context,&registry).unwrap();target.schema.define_relation(RelationDef{id:relation,columns:ty.columns,semantics:ty.semantics}).unwrap();let p=kernel_query::RelDifferentialProgram::compile(q,&context,&registry).unwrap();assert!(kernel_query::OrderedOccurrenceGraph1105::projected_tree_bootstrap1216(&p).unwrap());}
        let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],outputs.into_iter().zip(&queries).map(|(target_relation,q)|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation,transform:q.clone()})).collect());
        let row=cont1171_row;let initial=[(0..n).map(|i|if i==n-1{row(2,"B",1.)}else{row(1,"A",1.)}).collect::<Vec<_>>(),(0..n).map(|i|if i==n-1{row(2,"y",2.)}else{row(1,"x",2.)}).collect(),vec![row(1,"A",1.),row(1,"A",1.),row(2,"B",1.),row(2,"B",1.),row(2,"B",1.),row(3,"free",4.)],vec![row(1,"gate",3.),row(2,"gate",3.)],if composed{vec![row(1,"A",1.),row(2,"B",1.)]}else{vec![row(1,"other",3.)]}];
        let expected=|data:&[Vec<kernel_query::Row>;5]|{
            let mut debt=BTreeMap::<i64,u128>::new();let key=|r:&kernel_query::Row|match r[0]{Value::I64(k)=>k,_=>panic!("fixture")};
            for k in [1,2]{let ca=data[0].iter().filter(|r|key(r)==k).count() as u128;let cb=data[1].iter().filter(|r|key(r)==k).count() as u128;let cg=data[3].iter().filter(|r|key(r)==k).count() as u128;debt.insert(k,ca.pow(3)*cb.pow(3)*cg);}
            let anti=data[2].iter().filter(|r|debt.get(&key(r)).copied().unwrap_or(0)==0&&!data[4].iter().any(|v|key(v)==key(r))).cloned().collect::<Vec<_>>();
            let diff=if composed{
                let mut finite=data[4].clone();data[2].iter().filter_map(|r|if let Some(i)=finite.iter().position(|v|v==r){finite.remove(i);None}else{Some(r.clone())}).collect::<Vec<_>>()
            }else{data[2].iter().filter_map(|r|{let v=debt.entry(key(r)).or_default();if *v>0{*v-=1;None}else{Some(r.clone())}}).collect::<Vec<_>>()};[anti,diff]
        };
        let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();for (&relation,rows) in relations.iter().zip(&initial){model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows.clone())).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
        let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[],&registry).unwrap();
        let dir=durable_test_dir(&format!("cont1220-blocker-tree-{mode}-{composed}"));let file=if mode==0{dir}else{dir.with_extension("cfmd")};let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
        let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();let pinned=native.snapshot().unwrap();
        let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+60)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+61)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
        let mut attempts=0;let start=std::time::Instant::now();let mut data=initial.clone();let mut final_rows=expected(&data);let mass=((n-1) as u128).pow(6);assert!(mass>u64::MAX as u128);
        native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+90)),&context,&program,&complement,5,true,|attempt,candidate|{
            attempts+=1;assert!(native.test_lease_remaining1098().is_some());final_rows=expected(&data);for (output,rows) in outputs.into_iter().zip(&final_rows){assert_eq!(&candidate.target.physical_direct_root().relation(output).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),rows);}
            if attempt>=2{return;}
            let head=native.snapshot().unwrap();let rev=head.revision_id();let find=|rel,old:&kernel_query::Row|{let r=head.physical_direct_root().relation(rel).unwrap();r.occurrence().iter_occurrence_handles_in_logical_order().find(|&h|r.row(h).as_ref()==Some(old)).unwrap()};
            let edits=if attempt==0{let old=data[3].remove(0);let h=find(gate,&old);vec![SourceIssuedFiniteRelationEdit657{relation:gate,removed:vec![(h,old)],updated:vec![],created:vec![]}]}else{let old=data[4].remove(0);let h=find(other,&old);let add=row(2,"gate",3.);data[3].push(add.clone());vec![SourceIssuedFiniteRelationEdit657{relation:other,removed:vec![(h,old)],updated:vec![],created:vec![]},SourceIssuedFiniteRelationEdit657{relation:gate,removed:vec![],updated:vec![],created:vec![add]}]};
            let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&edits).unwrap();drop(head);let before=native.test_lease_remaining1098().unwrap();assert!(matches!(native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+91+attempt as u64)),&effect).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));let after=native.test_lease_remaining1098().unwrap();assert_eq!(after.0,before.0-1);assert!(after.3<before.3);println!("CONT1220_BLOCKER_EDIT composed={composed} mode={mode} attempt={attempt} coordinates={} bytes={} work={}",before.1-after.1,before.2-after.2,before.3-after.3);
        }).unwrap();assert_eq!(attempts,3);
        let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=rt.snapshot().unwrap();assert_eq!(head.source_semantic_context460(),&target);for (output,rows) in outputs.into_iter().zip(&final_rows){assert_eq!(&head.physical_direct_root().relation(output).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),rows);}};
        verify(&native);for (relation,rows) in relations.into_iter().zip(&initial){assert_eq!(&pinned.physical_direct_root().relation(relation).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),rows);}drop(pinned);drop(native);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold);drop(cold);cont1168_group_cleanup(&file,mode);
        println!("CONT1220_BLOCKER_ROLLING composed={composed} mode={mode} n={n} mass={mass} attempts={attempts} ms={:.3} PASS",start.elapsed().as_secs_f64()*1000.);
    }
}
