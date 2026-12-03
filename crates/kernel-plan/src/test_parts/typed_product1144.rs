fn cont1144_coordinates(query:&RelExpr,root:&crate::DirectRelationSetRoot,ctx:&SemanticContext,registry:&SemanticRegistry)->Vec<QualifiedProductCoordinate1133>{
    fn walk(q:&RelExpr,root:&crate::DirectRelationSetRoot,ctx:&SemanticContext,registry:&SemanticRegistry,leaf:&mut usize)->Vec<QualifiedProductCoordinate1133>{
        let equal=|e:SemanticId,a:&Value,b:&Value|registry.canonical_equivalence_key(ctx,e,a).unwrap()==registry.canonical_equivalence_key(ctx,e,b).unwrap();
        match q{
            RelExpr::Scan(id)=>{let i=*leaf;*leaf+=1;let r=root.relation(*id).unwrap();r.occurrence().iter_occurrence_handles_in_logical_order().map(|h|(vec![(i,h)],r.row(h).unwrap().clone())).collect()},
            RelExpr::Project{input,columns}=>walk(input,root,ctx,registry,leaf).into_iter().map(|(c,r)|(c,columns.iter().map(|&i|r[i].clone()).collect())).collect(),
            RelExpr::Union{left,right}=>{let mut l=walk(left,root,ctx,registry,leaf);l.extend(walk(right,root,ctx,registry,leaf));l},
            RelExpr::JoinEq{left,right,left_column,right_column,equivalence}=>{let l=walk(left,root,ctx,registry,leaf);let r=walk(right,root,ctx,registry,leaf);let mut out=vec![];for (lc,lr) in l{for (rc,rr) in &r{if equal(*equivalence,&lr[*left_column],&rr[*right_column]){let mut c=lc.clone();c.extend_from_slice(rc);let mut v=lr.clone();v.extend_from_slice(rr);out.push((c,v));}}}out},
            RelExpr::AntiJoin{left,right,left_column,right_column,equivalence}=>{let mut l=walk(left,root,ctx,registry,leaf);let r=walk(right,root,ctx,registry,leaf);l.retain(|(_,lr)|!r.iter().any(|(_,rr)|equal(*equivalence,&lr[*left_column],&rr[*right_column])));l},
            RelExpr::Difference{left,right}=>{let l=walk(left,root,ctx,registry,leaf);let r=walk(right,root,ctx,registry,leaf);let t=left.typecheck(ctx,registry).unwrap();let RelationSemantics::Bag{column_equivalences:eqs}=t.semantics else{panic!("bag")};let mut used=vec![false;r.len()];l.into_iter().filter(|(_,v)|{if let Some(i)=r.iter().enumerate().position(|(i,(_,w))|!used[i]&&eqs.iter().zip(v.iter().zip(w)).all(|(&e,(a,b))|equal(e,a,b))){used[i]=true;false}else{true}}).collect()},
            RelExpr::TopKWithTies{input,column,ordering,direction,k}=>{
                let mut rows=walk(input,root,ctx,registry,leaf);
                let ordering=registry.compile_ordering(ctx,*ordering).unwrap();
                let key=|r:&QualifiedProductCoordinate1133|ordering.canonical_key(&r.1[*column]).unwrap();
                rows.sort_by(|a,b|if *direction==kernel_query::OrderDirection::Ascending{key(a).cmp(&key(b))}else{key(b).cmp(&key(a))});
                if *k==0{rows.clear();}else if *k<rows.len(){let boundary=key(&rows[*k-1]);let mut end=*k;while end<rows.len()&&key(&rows[end])==boundary{end+=1;}rows.truncate(end);}
                rows
            },
            RelExpr::PromoteToBag(input)=>walk(input,root,ctx,registry,leaf),
            RelExpr::Distinct{input,column_equivalences}=>{let mut l=walk(input,root,ctx,registry,leaf);let mut seen=BTreeSet::new();l.retain(|(_,r)|seen.insert(kernel_query::canonical_row_key(r,column_equivalences,ctx,registry).unwrap()));l},
            RelExpr::FilterOrderConst{input,column,value,ordering,comparison}=>{
                let mut rows=walk(input,root,ctx,registry,leaf);
                rows.retain(|(_,r)|{let order=registry.compare(ctx,*ordering,&r[*column],value).unwrap();match comparison{
                    kernel_query::OrderComparison::Less=>order.is_lt(),kernel_query::OrderComparison::LessOrEqual=>order.is_le(),
                    kernel_query::OrderComparison::Greater=>order.is_gt(),kernel_query::OrderComparison::GreaterOrEqual=>order.is_ge(),
                }});rows
            },
            RelExpr::FilterEqConst{input,column,value,equivalence}=>{let mut l=walk(input,root,ctx,registry,leaf);l.retain(|(_,r)|equal(*equivalence,&r[*column],value));l},
            RelExpr::FilterEqColumns{input,left_column,right_column,equivalence}=>{let mut l=walk(input,root,ctx,registry,leaf);l.retain(|(_,r)|equal(*equivalence,&r[*left_column],&r[*right_column]));l},
            _=>panic!("outside finite oracle scope"),
        }
    }
    walk(query,root,ctx,registry,&mut 0)
}

fn cont1144_semantic_case(mode:u64,compound:bool,folded_storage:bool,migrate:bool,forced:Option<&std::path::Path>){
    cont1145_semantic_case(mode,compound,false,false,folded_storage,migrate,forced);
}

fn cont1145_semantic_case(mode:u64,compound:bool,unordered:bool,bilateral:bool,folded_storage:bool,migrate:bool,forced:Option<&std::path::Path>){
    cont1146_semantic_case(mode,compound,unordered,bilateral,false,folded_storage,migrate,forced);
}

fn cont1146_semantic_case(mode:u64,compound:bool,unordered:bool,bilateral:bool,recursive:bool,folded_storage:bool,migrate:bool,forced:Option<&std::path::Path>){
    cont1146_full_case(mode,compound,unordered,bilateral,recursive,false,folded_storage,migrate,forced);
}

fn cont1146_full_case(mode:u64,compound:bool,unordered:bool,bilateral:bool,recursive:bool,witness:bool,folded_storage:bool,migrate:bool,forced:Option<&std::path::Path>){
    use crate::SourceIssuedFiniteRelationEdit657;
    use kernel_schema::StructuralEquivalenceDef as E;
    use kernel_model::PayloadBox;
    let base=1_770_000u64+u64::from(witness)*80_000+u64::from(recursive)*40_000+u64::from(unordered)*10_000+u64::from(bilateral)*20_000+mode*1000+u64::from(compound)*100+u64::from(folded_storage)*10;
    let (mut context,mut registry,left,right,eq)=two_relation_context();
    let exact=sid(base+90);let fold=sid(base+91);let float=sid(base+92);let kind=sid(base+93);let historical=sid(base+94);
    for (id,module) in [(exact,EquivalenceModule::TextExact),(fold,EquivalenceModule::TextAsciiCaseInsensitive),(float,EquivalenceModule::F64Bitwise),(historical,EquivalenceModule::HistoricalEntityIdExact(kind))]{context.environment.pin_module(id,registry.install_equivalence(module));}
    context.schema=Schema::new(context.schema.revision);
    let a=sid(base+95);let b=sid(base+96);let f=sid(base+97);let h=sid(base+98);
    let mut key_type=TypeExpr::Scalar(ScalarType::Text);let mut exact_key=exact;let mut folded_key=fold;
    if compound{
        let sum_eq=sid(base+99);context.schema.define_structural_equivalence(sum_eq,E::Sum{variants:BTreeMap::from([(f,float),(h,historical)])}).unwrap();
        for (offset,inner) in [(100,exact),(103,fold)]{let opt=sid(base+offset);let seq=sid(base+offset+1);let prod=sid(base+offset+2);context.schema.define_structural_equivalence(opt,E::Option{inner}).unwrap();context.schema.define_structural_equivalence(seq,E::Seq{element:opt}).unwrap();context.schema.define_structural_equivalence(prod,E::Product{fields:BTreeMap::from([(a,seq),(b,sum_eq)])}).unwrap();}
        exact_key=sid(base+102);folded_key=sid(base+105);
        key_type=TypeExpr::Product(BTreeMap::from([(a,TypeExpr::Seq(Box::new(TypeExpr::Option(Box::new(TypeExpr::Scalar(ScalarType::Text)))))),(b,TypeExpr::Sum(BTreeMap::from([(f,TypeExpr::Scalar(ScalarType::F64)),(h,TypeExpr::Scalar(ScalarType::HistoricalEntityId(kind)))])))]));
    }
    let set_field=sid(base+111);let bag_field=sid(base+112);let map_field=sid(base+113);
    if unordered{
        for (offset,inner) in [(120,exact),(124,fold)]{
            let set=sid(base+offset);let bag=sid(base+offset+1);let map=sid(base+offset+2);let prod=sid(base+offset+3);
            context.schema.define_structural_equivalence(set,E::Set{element:inner}).unwrap();
            context.schema.define_structural_equivalence(bag,E::Bag{element:inner}).unwrap();
            context.schema.define_structural_equivalence(map,E::Map{key:inner,value:float}).unwrap();
            context.schema.define_structural_equivalence(prod,E::Product{fields:BTreeMap::from([(set_field,set),(bag_field,bag),(map_field,map)])}).unwrap();
        }
        let text=||Box::new(TypeExpr::Scalar(ScalarType::Text));
        key_type=TypeExpr::Product(BTreeMap::from([(set_field,TypeExpr::Set{element:text(),equivalence:exact}),(bag_field,TypeExpr::Bag{element:text(),equivalence:exact}),(map_field,TypeExpr::Map{key:text(),value:Box::new(TypeExpr::Scalar(ScalarType::F64)),key_equivalence:exact})]));
        exact_key=sid(base+123);folded_key=sid(base+127);
    }
    if recursive{
        let binder=kernel_schema::TypeVar(0);
        for (offset,inner) in [(130,exact),(134,fold)]{
            let root=sid(base+offset);let product=sid(base+offset+1);let option=sid(base+offset+2);let var=sid(base+offset+3);
            context.schema.define_structural_equivalence(root,E::Mu{body:product}).unwrap();
            context.schema.define_structural_equivalence(product,E::Product{fields:BTreeMap::from([(a,inner),(b,option)])}).unwrap();
            context.schema.define_structural_equivalence(option,E::Option{inner:var}).unwrap();
            context.schema.define_structural_equivalence(var,E::Var{binder:root}).unwrap();
        }
        key_type=TypeExpr::Mu{binder,body:Box::new(TypeExpr::Product(BTreeMap::from([(a,TypeExpr::Scalar(ScalarType::Text)),(b,TypeExpr::Option(Box::new(TypeExpr::Var(binder))))])))};
        exact_key=sid(base+130);folded_key=sid(base+134);
    }
    let storage_eq=if folded_storage{folded_key}else{exact_key};
    let def=|id|RelationDef{id,columns:vec![key_type.clone(),TypeExpr::Scalar(ScalarType::I64)],semantics:RelationSemantics::Bag{column_equivalences:vec![storage_eq,eq]}};
    for id in [left,right]{context.schema.define_relation(def(id)).unwrap();}
    let row=|text:&str,payload:i64|{let raw=Value::Text(text.into());let key=if recursive{
        let node=|head:Value,tail:Option<Value>|Value::Product([(a,head),(b,Value::Option(tail.map(PayloadBox::new)))].into_iter().collect());
        node(Value::Text("root".into()),Some(node(raw.clone(),Some(node(raw,None)))))
    }else if unordered{
        let fixed=Value::Text("other".into());
        let mut set=vec![raw.clone(),fixed.clone()];let mut bag=vec![(raw.clone(),2),(fixed.clone(),3)];let mut map=vec![(raw,Value::F64Bits(0x7ff8000000000001)),(fixed,Value::F64Bits(0x8000000000000000))];
        if text=="a"{set.reverse();bag.reverse();map.reverse();}
        Value::Product([(set_field,Value::Set{equivalence:exact,elements:set.into()}),(bag_field,Value::Bag{equivalence:exact,entries:bag.into()}),(map_field,Value::Map{key_equivalence:exact,entries:map.into()})].into_iter().collect())
    }else if compound{Value::Product([(a,Value::Seq(vec![Value::Option(None),Value::Option(Some(PayloadBox::new(raw)))].into())),(b,Value::Variant{tag:h,value:PayloadBox::new(Value::HistoricalEntityId{entity_type:kind,id:EntityId::new((1u128<<100)|7)})})].into_iter().collect())}else{raw};vec![key,Value::I64(payload)]};
    let scan=RelExpr::Scan;let project=|input,columns|RelExpr::Project{input:Box::new(input),columns};let join=|l,r|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:0,right_column:0,equivalence:folded_key};let union=|l,r|RelExpr::Union{left:Box::new(l),right:Box::new(r)};
    let diff=if folded_storage{RelExpr::Difference{left:Box::new(scan(left)),right:Box::new(scan(right))}}else{RelExpr::Difference{left:Box::new(project(scan(left),vec![0])),right:Box::new(project(scan(right),vec![0]))}};
    let q1=join(RelExpr::FilterEqConst{input:Box::new(union(scan(left),scan(right))),column:0,value:row("A",0)[0].clone(),equivalence:folded_key},scan(right));
    let q2=if bilateral{
        let product=|r|project(join(scan(r),scan(r)),vec![0,2]);
        let d=RelExpr::Difference{left:Box::new(product(left)),right:Box::new(product(right))};
        join(d,scan(right))
    }else{join(diff,scan(right))};
    let queries=if bilateral{[project(q1,vec![0,2]),project(q2,vec![0,1,2])]}else if folded_storage{[project(q1,vec![0,2]),project(q2,vec![0,2])]}else{[q1,q2]};
    let queries=if witness{
        let distinct=||RelExpr::PromoteToBag(Box::new(RelExpr::Distinct{input:Box::new(project(join(scan(left),scan(right)),vec![0,2])),column_equivalences:vec![folded_key,folded_key]}));
        [distinct(),project(join(distinct(),scan(right)),vec![0,1,2])]
    }else{queries};
    let ids=[MaterializationId::new(u128::from(base+1)),MaterializationId::new(u128::from(base+2))];
    let specs=ids.iter().zip(&queries).map(|(&id,q)|RuntimeMaterializationSpec{id,query:q.clone()}).collect::<Vec<_>>();
    for (i,q) in queries.iter().enumerate(){q.typecheck(&context,&registry).unwrap();let plan=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(q,&context).expect("native semantic class factor");let structural=plan.payload_projection.unwrap().structural.unwrap();if bilateral&&i==1{assert!(structural.roles.iter().any(|r|matches!(r.kind,kernel_query::StructuralRoleKind1134::BilateralRankThreshold1145{..})));}if witness{assert_eq!(structural.roles.iter().filter(|r|matches!(r.kind,kernel_query::StructuralRoleKind1134::Scan{first_witness:Some(_),..})).count(),2);}}
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (relation,rows) in [(left,vec![row("A",1),row("a",2),row("A",3),row("b",4),row("Ω",5),row("A",10)]),(right,vec![row("a",10),row("b",11),row("ω",12)])]{model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let expected=queries.each_ref().map(|q|q.evaluate(&model,&context,&registry).unwrap().into_rows());
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let mut history=queries.each_ref().map(|q|cont1144_coordinates(q,bundle.physical_direct_root(),&context,&registry));
    for i in 0..2{assert_eq!(history[i].iter().map(|v|v.1.clone()).collect::<Vec<_>>(),expected[i]);cont1133_assert_view(bundle.materialization(ids[i]).unwrap(),&history[i],&context,&registry);}
    let dir=durable_test_dir(&format!("cont1145-{mode}-{compound}-{unordered}-{bilateral}-{folded_storage}"));let file=forced.map(std::path::Path::to_path_buf).unwrap_or_else(||if mode==0{dir}else{dir.with_extension("cfmd")});
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let commit=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,ctx:&SemanticContext,tx:u64,relation:SemanticId,removed:Option<kernel_query::Row>,created:Vec<kernel_query::Row>,history:&mut [Vec<QualifiedProductCoordinate1133>;2]|{
        let head=runtime.snapshot().unwrap();let rev=head.revision_id();let old=queries.each_ref().map(|q|cont1144_coordinates(q,head.physical_direct_root(),ctx,&registry));
        let removed=removed.map(|r|{let root=head.physical_direct_root().relation(relation).unwrap();let h=root.occurrence().iter_occurrence_handles_in_logical_order().find(|h|root.row(*h)==Some(r.clone())).unwrap();(h,r)}).into_iter().collect();
        let effect=runtime.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation,removed,updated:vec![],created}]).unwrap();drop(head);
        let DurableRuntimeCommitOutcome::Committed(receipt)=runtime.commit_source_issued_finite655(ClientTransactionId::new(u128::from(tx)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};let head=runtime.snapshot().unwrap();let read=PinnedDirectRelationRead::bind(head.physical_direct_root(),head.revision_id()).unwrap();
        for i in 0..2{let current=cont1144_coordinates(&queries[i],head.physical_direct_root(),ctx,&registry);assert_eq!(current.iter().map(|r|r.1.clone()).collect::<Vec<_>>(),queries[i].evaluate(&read,ctx,&registry).unwrap().into_rows());let RelationSemantics::Bag{column_equivalences:eqs}=queries[i].typecheck(ctx,&registry).unwrap().semantics else{panic!("bag")};let key=|r:&kernel_query::Row|kernel_query::canonical_row_key(r,&eqs,ctx,&registry).unwrap();
            let surplus=|a:&[QualifiedProductCoordinate1133],b:&[QualifiedProductCoordinate1133]|{let mut counts=BTreeMap::new();for (_,row) in b{*counts.entry(key(row)).or_insert(0usize)+=1;}a.iter().filter(|(_,r)|{let n=counts.entry(key(r)).or_default();if *n>0{*n-=1;false}else{true}}).cloned().collect::<Vec<_>>()};
            let removed=surplus(&old[i],&current);let inserted=surplus(&current,&old[i]);for (negative,expected) in [(false,&inserted),(true,&removed)]{let mut seen=vec![];let present=delta.visit_product_ranges1128(ids[i],negative,|range|{for rank in 0..range.mass(){seen.push((range.qualified_coordinate_at1133(rank).unwrap(),range.row_at(rank).unwrap()));}});assert!(present||expected.is_empty());assert_eq!(&seen,expected);let mut weighted=vec![];delta.visit_weighted_rows(ids[i],negative,|mass,row|weighted.extend(std::iter::repeat_n(row.clone(),mass as usize)));assert_eq!(weighted,expected.iter().map(|v|v.1.clone()).collect::<Vec<_>>());}for v in removed{let at=history[i].iter().position(|r|key(&r.1)==key(&v.1)).unwrap();history[i].remove(at);}history[i].extend(inserted);cont1133_assert_view(head.materialization(ids[i]).unwrap(),&history[i],ctx,&registry);}
    };
    commit(&native,&context,base+10,right,Some(row("a",10)),vec![row("A",13),row("a",14)],&mut history);
    let mut target=context.clone();if migrate{
        target.schema=Schema::new(SchemaRevisionId::new(base+5));for (id,definition) in context.schema.structural_equivalences(){target.schema.define_structural_equivalence(id,definition.clone()).unwrap();}for relation in [left,right]{target.schema.define_relation_with_column_ids(def(relation),vec![sid(base+6),sid(base+7)]).unwrap();}let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],vec![kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:left,transform:union(scan(left),scan(left))}),kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:right,transform:scan(right)})]);
        let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+8)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+9)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
        let mut final_history=None;let mut attempts=0;native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+20)),&context,&program,&complement,4,true,|attempt,candidate|{attempts+=1;let expected=queries.each_ref().map(|q|cont1144_coordinates(q,candidate.target.physical_direct_root(),&target,&registry));for i in 0..2{cont1133_assert_view(candidate.target.materialization(ids[i]).unwrap(),&expected[i],&target,&registry);}if let Some(file)=forced{std::fs::write(file.with_extension("oracle-target1144"),format!("{expected:?}")).unwrap();}final_history=Some(expected);if attempt<2{commit(&native,&context,base+21+attempt as u64,left,if attempt==0{Some(row("A",1))}else{Some(row("a",2))},vec![row(if attempt==0{"a"}else{"A"},20+attempt as i64)],&mut history);if let Some(file)=forced{std::fs::write(file.with_extension("oracle-source1144"),format!("{history:?}")).unwrap();}}}).unwrap();assert_eq!(attempts,3);history=final_history.unwrap();
    }
    drop(native);let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,history:&[Vec<QualifiedProductCoordinate1133>;2]|{let head=rt.snapshot().unwrap();for i in 0..2{cont1133_assert_view(head.materialization(ids[i]).unwrap(),&history[i],&target,&registry);}};
    let cold=cont1115_bootstrap_open(&file,mode);verify(&cold,&history);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold,&history);if folded_storage{let prior=history.clone();commit(&cold,&target,base+29,right,Some(row("A",13)),vec![row("a",13)],&mut history);assert_eq!(history,prior,"same-class replacement must preserve FIFO births");}commit(&cold,&target,base+30,right,Some(row(if folded_storage{"a"}else{"A"},13)),vec![row("Ω",30)],&mut history);verify(&cold,&history);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("CONT1146 witness={witness} recursive={recursive} mode={mode} compound={compound} unordered={unordered} bilateral={bilateral} folded_storage={folded_storage} migrate={migrate} PASS");
}
#[test]
fn cont1144_compound_comparison(){cont1144_semantic_case(0,true,false,false,None);}
#[test]
fn cont1144_folded_storage(){cont1144_semantic_case(0,false,true,false,None);}
#[test]
fn cont1144_compound_storage(){cont1144_semantic_case(0,true,true,false,None);}
#[test]
fn cont1144_semantic_migration_matrix(){for mode in 0..3{for compound in [false,true]{for folded in [false,true]{cont1144_semantic_case(mode,compound,folded,true,None);}}}}

#[test]
fn cont1144_folded_storage_large_runtime(){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=1_779_000u64;let (mut context,registry,left,right,_)=cont1143_fold_fixture(base);
    let mut schema=Schema::new(context.schema.revision);for id in [left,right]{let mut def=context.schema.relation(id).unwrap().clone();let RelationSemantics::Bag{column_equivalences}=&mut def.semantics else{panic!("bag")};column_equivalences[0]=sid(base+94);schema.define_relation(def).unwrap();}context.schema=schema;
    let query=RelExpr::Project{input:Box::new(RelExpr::JoinEq{left:Box::new(RelExpr::Scan(left)),right:Box::new(RelExpr::Scan(right)),left_column:0,right_column:0,equivalence:sid(base+94)}),columns:vec![0,4]};
    let id=MaterializationId::new(u128::from(base+1));let lower=cont1143_fold_row(1,1);let upper=cont1143_fold_row(2,2);
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    let left_rows=vec![lower.clone();2048].into_iter().chain(vec![upper.clone();2048]).collect::<Vec<_>>();
    for (relation,rows) in [(left,left_rows),(right,vec![lower;2048])]{model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec{id,query}],&registry).unwrap();
    let file=durable_test_dir("cont1144-fold-storage-large");let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let stats=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let snap=runtime.snapshot().unwrap();let RuntimeMaterializationState::DeferredPhysicalObservation(v)=snap.materialization(id).unwrap()else{panic!("eager owner")};v.test_join_runs1126().unwrap()};
    let before=stats(&native);assert_eq!(before.1,1<<23);
    let snap=native.snapshot().unwrap();let rev=snap.revision_id();let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:right,removed:vec![],updated:vec![],created:vec![upper;2048]}]).unwrap();drop(snap);
    let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+10)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};
    let births=1u64<<23;
    assert_eq!(delta.product_mass1128(id,false),Some(births));assert_eq!(delta.product_mass1128(id,true),Some(0));let mut total=0;let mut ranges=0;
    assert!(delta.visit_product_ranges1128(id,false,|range|{assert!(range.is_structural1134());for rank in [0,range.mass()-1]{let coords=range.qualified_coordinate_at1133(rank).unwrap();assert_eq!(coords.len(),2);let row=range.row_at(rank).unwrap();assert_eq!(row[0],Value::Text("A".into()));assert!(row[1]==Value::Text("A".into())||row[1]==Value::Text("a".into()));}total+=range.mass();ranges+=1;}));assert_eq!(total,births);
    let mut lower_mass=0;let mut upper_mass=0;delta.visit_weighted_rows(id,false,|mass,row|{assert_eq!(row[0],Value::Text("A".into()));match &row[1]{Value::Text(t) if t.as_ref()=="A"=>upper_mass+=mass,Value::Text(t) if t.as_ref()=="a"=>lower_mass+=mass,_=>panic!("raw representative")}});assert_eq!((lower_mass,upper_mass),(births/2,births/2));drop(delta);
    let after=stats(&native);assert_eq!(after.1,1<<24);assert!(after.2<2_000_000);drop(native);
    let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);drop(cold);std::fs::remove_dir_all(&file).unwrap();
    println!("CONT1144_STORAGE_LARGE before={before:?} after={after:?} births={births} ranges={ranges}");
}


#[test]
#[cfg(target_os="linux")]
fn cont1144_semantic_crash_worker(){
    let Some(file)=std::env::var_os("CFMD_SEMANTIC_WORKER1144")else{return;};
    let mode=std::env::var("CFMD_PRODUCT_MODE1127").unwrap().parse().unwrap();
    if std::env::var_os("CFMD_WITNESS_WORKER1146").is_some(){cont1146_full_case(mode,false,false,false,true,true,true,true,Some(std::path::Path::new(&file)));}else if std::env::var_os("CFMD_RECURSIVE_WORKER1146").is_some(){cont1146_semantic_case(mode,false,false,true,true,true,true,Some(std::path::Path::new(&file)));}else if std::env::var_os("CFMD_ALIGNED_WORKER1145").is_some(){cont1145_semantic_case(mode,false,true,true,true,true,Some(std::path::Path::new(&file)));}else{cont1144_semantic_case(mode,true,true,true,Some(std::path::Path::new(&file)));}
    panic!("missed migration fault boundary");
}
#[test]
#[cfg(target_os="linux")]
fn cont1144_semantic_crash_matrix(){cont1145_crash_matrix(false);}
#[test]
#[cfg(target_os="linux")]
fn cont1145_aligned_crash_matrix(){cont1145_crash_matrix(true);}
#[cfg(target_os="linux")]
fn cont1145_crash_matrix(aligned:bool){cont1146_crash_matrix(aligned,false,false);}
#[cfg(target_os="linux")]
fn cont1146_crash_matrix(aligned:bool,recursive:bool,witness:bool){
    for mode in 0..3u64{for point in ["extent_reserved","extent_staged","before_prepare","after_prepare","after_commit"]{
        let base=1_770_000u64+mode*1000+if witness{120_010}else if recursive{60_010}else if aligned{30_010}else{110};
        let dir=durable_test_dir(&format!("cont1144-semantic-crash-{aligned}-{mode}-{point}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};let marker=dir.with_extension("kill1144");
        let mut command=std::process::Command::new(std::env::current_exe().unwrap());if witness{command.env("CFMD_WITNESS_WORKER1146","1");}else if recursive{command.env("CFMD_RECURSIVE_WORKER1146","1");}else if aligned{command.env("CFMD_ALIGNED_WORKER1145","1");}let mut child=command.arg("--exact").arg("tests::cont1144_semantic_crash_worker").arg("--nocapture").env("CFMD_SEMANTIC_WORKER1144",&file).env("CFMD_PRODUCT_MODE1127",mode.to_string()).env("CFMD_NATIVE_MIGRATION_FAULT630",point).env("CFMD_NATIVE_MIGRATION_FAULT_ATTEMPT1107","2").env("CFMD_NATIVE_MIGRATION_MARKER630",&marker).spawn().unwrap();
        let until=std::time::Instant::now()+std::time::Duration::from_secs(60);while !marker.is_file(){if let Some(status)=child.try_wait().unwrap(){panic!("worker exited before {mode}/{point}: {status}");}if std::time::Instant::now()>=until{child.kill().unwrap();child.wait().unwrap();panic!("killpoint timeout {mode}/{point}");}std::thread::sleep(std::time::Duration::from_millis(5));}
        child.kill().unwrap();child.wait().unwrap();std::fs::remove_file(marker).unwrap();
        let migrated=point=="after_commit";let cold=cont1115_bootstrap_open(&file,mode);let head=cold.snapshot().unwrap();let ctx=head.source_semantic_context460();assert_eq!(head.revision_id(),RevisionId::new(base+3+u64::from(migrated)));assert_eq!(ctx.schema.revision,SchemaRevisionId::new(if migrated{base+5}else{200}));
        let recovered=[1,2].map(|i|{let view=head.materialization(MaterializationId::new(u128::from(base+i))).unwrap();let RuntimeMaterializationState::DeferredPhysicalObservation(v)=view else{panic!("eager owner")};let coordinates=v.test_qualified_product_coordinates1133(100_000).unwrap();assert_eq!(view.output_value(ctx,cold.semantic_registry()).unwrap().into_rows(),coordinates.iter().map(|v|v.1.clone()).collect::<Vec<_>>());coordinates});
        let expected=std::fs::read_to_string(file.with_extension(if migrated{"oracle-target1144"}else{"oracle-source1144"})).unwrap();assert_eq!(format!("{recovered:?}"),expected,"{mode}/{point}");assert!(head.root().violation_state().is_zero());drop(head);drop(cold);for ext in ["oracle-source1144","oracle-target1144"]{std::fs::remove_file(file.with_extension(ext)).unwrap();}if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}println!("CONT1146_SEMANTIC_CRASH recursive={recursive} witness={witness} aligned={aligned} mode={mode} point={point} PASS");
    }}
}

#[test]
fn cont1145_unordered_storage(){cont1145_semantic_case(0,false,true,false,true,false,None);}
#[test]
fn cont1145_unordered_comparison(){cont1145_semantic_case(0,false,true,false,false,false,None);}
#[test]
fn cont1145_unordered_migration_matrix(){for mode in 0..3{for folded in [false,true]{cont1145_semantic_case(mode,false,true,false,folded,true,None);}}}

#[test]
fn cont1145_aligned_bilateral_one(){cont1145_semantic_case(0,false,false,true,true,false,None);}
#[test]
fn cont1145_aligned_bilateral_migration(){for mode in 0..3{for unordered in [false,true]{cont1145_semantic_case(mode,false,unordered,true,true,true,None);}}}

#[test]
fn cont1145_aligned_large_runtime(){
    let base=1_810_000u64;let (mut context,registry,left,right,_)=cont1143_fold_fixture(base);
    let mut schema=Schema::new(context.schema.revision);for id in [left,right]{let mut def=context.schema.relation(id).unwrap().clone();let RelationSemantics::Bag{column_equivalences}=&mut def.semantics else{panic!("bag")};column_equivalences[0]=sid(base+94);schema.define_relation(def).unwrap();}context.schema=schema;
    let RelationSemantics::Bag{column_equivalences}=&context.schema.relation(left).unwrap().semantics else{panic!("bag")};let eq=column_equivalences[3];
    let product=|r|RelExpr::Project{input:Box::new(RelExpr::JoinEq{left:Box::new(RelExpr::Scan(r)),right:Box::new(RelExpr::Scan(r)),left_column:3,right_column:3,equivalence:eq}),columns:vec![0,3,4,7]};
    let query=RelExpr::Difference{left:Box::new(product(left)),right:Box::new(product(right))};
    let plan=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&query,&context).unwrap().payload_projection.unwrap().structural.unwrap();assert!(plan.roles.iter().any(|r|matches!(r.kind,kernel_query::StructuralRoleKind1134::BilateralRankThreshold1145{..})));
    let id=MaterializationId::new(u128::from(base+1));let row=|i:usize,upper:bool|vec![Value::Text(format!("{}{i}",if upper{"A"}else{"a"}).into()),Value::Bool(true),Value::Unit,Value::I64(1)];
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (relation,rows) in [(left,(0..2048).flat_map(|i|[row(i,true),row(i,false)]).collect::<Vec<_>>()),(right,(0..2048).map(|i|row(i,false)).collect())]{model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec{id,query}],&registry).unwrap();
    let file=durable_test_dir("cont1145-aligned-large");let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let stats=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let snap=runtime.snapshot().unwrap();let RuntimeMaterializationState::DeferredPhysicalObservation(v)=snap.materialization(id).unwrap()else{panic!("eager owner")};v.test_join_runs1126().unwrap()};
    let before=stats(&native);assert_eq!(before.1,3*(1<<22));assert!(before.2<4_000_000);drop(native);
    let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),before);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),before);drop(cold);std::fs::remove_dir_all(&file).unwrap();println!("CONT1145_ALIGNED_LARGE stats={before:?} PASS");
}

#[test]
fn cont1145_aligned_nonuniform_runtime(){
    let base=1_811_000u64;let (mut context,registry,left,right,_)=cont1143_fold_fixture(base);
    let mut schema=Schema::new(context.schema.revision);for id in [left,right]{let mut def=context.schema.relation(id).unwrap().clone();let RelationSemantics::Bag{column_equivalences}=&mut def.semantics else{panic!("bag")};column_equivalences[0]=sid(base+94);schema.define_relation(def).unwrap();}context.schema=schema;
    let RelationSemantics::Bag{column_equivalences}=&context.schema.relation(left).unwrap().semantics else{panic!("bag")};let eq=column_equivalences[3];
    let product=|r,columns|RelExpr::Project{input:Box::new(RelExpr::JoinEq{left:Box::new(RelExpr::Scan(r)),right:Box::new(RelExpr::Scan(r)),left_column:3,right_column:3,equivalence:eq}),columns};
    let query=RelExpr::Difference{left:Box::new(product(left,vec![0,3,4,7])),right:Box::new(product(right,vec![4,7,0,3]))};
    let p=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&query,&context).unwrap().payload_projection.unwrap().structural.unwrap();assert!(p.roles.iter().any(|r|matches!(r.kind,kernel_query::StructuralRoleKind1134::BilateralRankThreshold1145{..})));
    let row=|v:&str,k:i64|vec![Value::Text(v.into()),Value::Bool(true),Value::Unit,Value::I64(k)];
    let id=MaterializationId::new(u128::from(base+1));let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (relation,rows) in [(left,vec![row("A",1),row("b",1),row("a",1),row("C",1),row("B",1),row("A",1),row("c",1),row("D",1),row("a",2),row("B",2)]),(right,vec![row("a",1),row("b",1),row("B",1),row("b",1),row("c",1),row("E",1),row("a",2)])]{model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let expected=query.evaluate(&model,&context,&registry).unwrap().into_rows();
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec{id,query:query.clone()}],&registry).unwrap();
    let coordinates=cont1144_coordinates(&query,bundle.physical_direct_root(),&context,&registry);assert_eq!(coordinates.iter().map(|v|v.1.clone()).collect::<Vec<_>>(),expected);assert!(!coordinates.is_empty());cont1133_assert_view(bundle.materialization(id).unwrap(),&coordinates,&context,&registry);
    let file=durable_test_dir("cont1145-aligned-nonuniform");let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();drop(full);
    let cold=cont1115_bootstrap_open(&file,0);let head=cold.snapshot().unwrap();cont1133_assert_view(head.materialization(id).unwrap(),&coordinates,&context,&registry);drop(head);drop(cold);std::fs::remove_dir_all(&file).unwrap();println!("CONT1145_ALIGNED_NONUNIFORM survivors={} PASS",coordinates.len());
}

#[test]
fn cont1146_recursive_storage(){cont1146_semantic_case(0,false,false,false,true,true,false,None);}
#[test]
fn cont1146_recursive_comparison(){cont1146_semantic_case(0,false,false,false,true,false,false,None);}
#[test]
fn cont1146_recursive_migration(){for mode in 0..3{for folded in [false,true]{cont1146_semantic_case(mode,false,false,false,true,folded,true,None);}cont1146_semantic_case(mode,false,false,true,true,true,true,None);}}
#[test]
#[cfg(target_os="linux")]
fn cont1146_recursive_crash(){cont1146_crash_matrix(true,true,false);}

#[test]
fn cont1146_first_witness_storage(){cont1146_full_case(0,false,false,false,false,true,true,false,None);}
#[test]
fn cont1146_first_witness_migration(){for mode in 0..3{for folded in [false,true]{cont1146_full_case(mode,false,false,false,true,true,folded,true,None);}}}

#[test]
#[cfg(target_os="linux")]
fn cont1146_first_witness_crash(){cont1146_crash_matrix(false,true,true);}

#[test]
fn cont1146_first_witness_large_runtime(){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=1_891_900u64;let (context,registry,left,right,_)=cont1143_fold_fixture(base);
    let RelationSemantics::Bag{column_equivalences}=&context.schema.relation(left).unwrap().semantics else{panic!("bag")};let eq=column_equivalences[3];let fold=sid(base+94);
    let query=RelExpr::PromoteToBag(Box::new(RelExpr::Distinct{input:Box::new(RelExpr::Project{input:Box::new(RelExpr::JoinEq{left:Box::new(RelExpr::Scan(left)),right:Box::new(RelExpr::Scan(right)),left_column:3,right_column:3,equivalence:eq}),columns:vec![0,3,4,7]}),column_equivalences:vec![fold,eq,fold,eq]}));
    let plan=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&query,&context).unwrap().payload_projection.unwrap().structural.unwrap();assert_eq!(plan.roles.iter().filter(|r|matches!(r.kind,kernel_query::StructuralRoleKind1134::Scan{first_witness:Some(_),..})).count(),2);
    let id=MaterializationId::new(u128::from(base+1));let row=|i:usize,upper:bool|vec![Value::Text(format!("{}{i}",if upper{"A"}else{"a"}).into()),Value::Bool(true),Value::Unit,Value::I64(1)];
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for relation in [left,right]{let rows=(0..2048).flat_map(|i|[row(i,true),row(i,false)]).collect::<Vec<_>>();model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec{id,query}],&registry).unwrap();
    let file=durable_test_dir("cont1146-witness-large");let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let stats=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let snap=runtime.snapshot().unwrap();let RuntimeMaterializationState::DeferredPhysicalObservation(v)=snap.materialization(id).unwrap()else{panic!("eager owner")};v.test_join_runs1126().unwrap()};
    let before=stats(&native);assert_eq!(before.1,1<<22);assert!(before.2<4_000_000);
    let snap=native.snapshot().unwrap();let rev=snap.revision_id();let source=snap.physical_direct_root().relation(right).unwrap();let old=row(0,true);let handle=source.occurrence().iter_occurrence_handles_in_logical_order().find(|h|source.row(*h)==Some(old.clone())).unwrap();
    let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:right,removed:vec![(handle,old)],updated:vec![],created:vec![row(2048,true),row(2048,false),row(0,true)]}]).unwrap();drop(snap);
    let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+10)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};let births=2048;
    assert_eq!(delta.product_mass1128(id,false),Some(births));assert_eq!(delta.product_mass1128(id,true),Some(0));let mut total=0;let mut ranges=0;
    let head=native.snapshot().unwrap();let left_root=head.physical_direct_root().relation(left).unwrap();let right_root=head.physical_direct_root().relation(right).unwrap();
    let handles=left_root.occurrence().iter_occurrence_handles_in_logical_order().step_by(2).collect::<Vec<_>>();let right_handle=right_root.occurrence().iter_occurrence_handles_in_logical_order().find(|&h|right_root.row(h)==Some(row(2048,true))).unwrap();drop(head);
    let phase=cfmd_allocator::AllocationPhase::start("cont1147_exhaustive_receipt_coordinates");let started=std::time::Instant::now();
    assert!(delta.visit_product_ranges1128(id,false,|range|{{let row=range.row_at(0).unwrap();assert_eq!(row[0],Value::Text(format!("A{ranges}").into()));assert_eq!(row[2],Value::Text("A2048".into()));assert_eq!(range.qualified_coordinate_at1133(0).unwrap(),vec![(0,handles[ranges]),(1,right_handle)]);}total+=range.mass();ranges+=1;}));assert_eq!(total,births);assert_eq!(ranges,2048);println!("CONT1147_EXHAUSTIVE_RECEIPTS ranges={ranges} elapsed_ns={}",started.elapsed().as_nanos());drop(phase);drop(delta);
    let after=stats(&native);assert_eq!(after.1,(1<<22)+births);assert!(after.2<4_000_000);drop(native);
    let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);drop(cold);std::fs::remove_dir_all(&file).unwrap();println!("CONT1146_WITNESS_LARGE input_mass=16777216 before={before:?} after={after:?} births={births} ranges={ranges} PASS");
}

#[test]
fn cont1146_first_witness_hidden_key_native(){
    let base=1_893_000u64;let (ctx,registry,left,right,_)=cont1143_fold_fixture(base);
    let RelationSemantics::Bag{column_equivalences}=&ctx.schema.relation(left).unwrap().semantics else{panic!("bag")};let eq=column_equivalences[3];let fold=sid(base+94);
    let joined=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(left)),right:Box::new(RelExpr::Scan(right)),left_column:3,right_column:3,equivalence:eq};
    let q=RelExpr::PromoteToBag(Box::new(RelExpr::Distinct{input:Box::new(RelExpr::Project{input:Box::new(joined),columns:vec![0,4]}),column_equivalences:vec![fold,fold]}));
    q.typecheck(&ctx,&registry).unwrap();
    let graph=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&q,&ctx).unwrap().payload_projection.unwrap().structural.unwrap();
    assert!(graph.roles.iter().any(|r|matches!(&r.kind,kernel_query::StructuralRoleKind1134::WitnessSlice1170{cut,..} if matches!(cut.geometry,kernel_query::FirstWitnessGeometry1174::Reduction(_)))));
    println!("CONT1174_WITNESS_HIDDEN_KEY native reduction PASS");
}

#[test]
fn cont1146_nested_binders(){
    use kernel_schema::StructuralEquivalenceDef as E;
    use kernel_model::PayloadBox;
    let base=1_894_000u64;let (mut ctx,mut registry,left,right,eq)=two_relation_context();
    let exact=sid(base+90);let fold=sid(base+91);for (id,m) in [(exact,EquivalenceModule::TextExact),(fold,EquivalenceModule::TextAsciiCaseInsensitive)]{ctx.environment.pin_module(id,registry.install_equivalence(m));}
    ctx.schema=Schema::new(ctx.schema.revision);let a=sid(base+92);let b=sid(base+93);let c=sid(base+94);let x=kernel_schema::TypeVar(0);let y=kernel_schema::TypeVar(1);
    let opt=|v|TypeExpr::Option(Box::new(v));let text=TypeExpr::Scalar(ScalarType::Text);
    let inner=TypeExpr::Mu{binder:y,body:Box::new(TypeExpr::Product(BTreeMap::from([(a,text.clone()),(b,opt(TypeExpr::Var(x))),(c,opt(TypeExpr::Var(y)))])))};
    let ty=TypeExpr::Mu{binder:x,body:Box::new(TypeExpr::Product(BTreeMap::from([(a,text),(b,opt(inner))])))};
    for (offset,primitive) in [(100,exact),(110,fold)]{
        let id=|i|sid(base+offset+i);let definitions=[(id(0),E::Mu{body:id(1)}),(id(1),E::Product{fields:BTreeMap::from([(a,primitive),(b,id(2))])}),(id(2),E::Option{inner:id(3)}),(id(3),E::Mu{body:id(4)}),(id(4),E::Product{fields:BTreeMap::from([(a,primitive),(b,id(5)),(c,id(6))])}),(id(5),E::Option{inner:id(7)}),(id(6),E::Option{inner:id(8)}),(id(7),E::Var{binder:id(0)}),(id(8),E::Var{binder:id(3)})];
        for (id,d) in definitions{ctx.schema.define_structural_equivalence(id,d).unwrap();}
    }
    for id in [left,right]{ctx.schema.define_relation(RelationDef{id,columns:vec![ty.clone(),TypeExpr::Scalar(ScalarType::I64)],semantics:RelationSemantics::Bag{column_equivalences:vec![sid(base+100),eq]}}).unwrap();}
    let outer=|t:&str,next:Option<Value>|Value::Product([(a,Value::Text(t.into())),(b,Value::Option(next.map(PayloadBox::new)))].into_iter().collect());
    let inner=|t:&str,next_outer:Option<Value>,next_inner:Option<Value>|Value::Product([(a,Value::Text(t.into())),(b,Value::Option(next_outer.map(PayloadBox::new))),(c,Value::Option(next_inner.map(PayloadBox::new)))].into_iter().collect());
    let first=outer("A",Some(inner("B",Some(outer("C",None)),Some(inner("D",None,None)))));
    let second=outer("a",Some(inner("b",Some(outer("c",None)),Some(inner("d",None,None)))));
    let different=outer("a",Some(inner("b",Some(outer("e",None)),Some(inner("d",None,None)))));
    let q=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(left)),right:Box::new(RelExpr::Scan(right)),left_column:0,right_column:0,equivalence:sid(base+110)};
    q.typecheck(&ctx,&registry).unwrap();let plan=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&q,&ctx).unwrap().payload_projection.unwrap().structural.unwrap();
    let transform=plan.roles.iter().find_map(|r|{if let kernel_query::StructuralRoleKind1134::Scan{class_keys,..}=&r.kind{class_keys.first().map(|(_,_,t)|t)}else{None}}).unwrap();
    let values=[first.clone(),second.clone(),different];for a in &values{for b in &values{let norm=transform.normalize(a)==transform.normalize(b);let reference=registry.canonical_equivalence_key(&ctx,sid(base+110),a).unwrap()==registry.canonical_equivalence_key(&ctx,sid(base+110),b).unwrap();assert_eq!(norm,reference);}}
    assert_ne!(first,second);assert_eq!(transform.normalize(&first),Some(second));println!("CONT1146_NESTED_BINDERS 9 pairwise canonical-key cases PASS");
}

#[test]
fn cont1146_first_witness_cyclic_runtime(){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=1_895_000u64;let (ctx,registry,left,right,_)=cont1143_fold_fixture(base);
    let RelationSemantics::Bag{column_equivalences}=&ctx.schema.relation(left).unwrap().semantics else{panic!("bag")};let eq=column_equivalences[3];let fold=sid(base+94);let bool_eq=sid(base+91);
    let scan=RelExpr::Scan;let join=|l,r,lc,rc,e|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:e};
    let local=RelExpr::FilterEqConst{input:Box::new(scan(left)),column:1,value:Value::Bool(true),equivalence:bool_eq};
    let triangle=RelExpr::FilterEqColumns{input:Box::new(join(join(local,scan(right),3,3,eq),scan(left),4,0,fold)),left_column:0,right_column:8,equivalence:fold};
    let q=RelExpr::PromoteToBag(Box::new(RelExpr::Distinct{input:Box::new(RelExpr::Project{input:Box::new(triangle),columns:vec![0,3,4,7,8,11]}),column_equivalences:vec![fold,eq,fold,eq,fold,eq]}));
    q.typecheck(&ctx,&registry).unwrap();let plan=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&q,&ctx).unwrap().payload_projection.unwrap().structural.unwrap();assert_eq!(plan.roles.iter().filter(|r|matches!(r.kind,kernel_query::StructuralRoleKind1134::Scan{first_witness:Some(_),..})).count(),3);
    let id=MaterializationId::new(u128::from(base+1));let row=|v:&str,keep:bool,n:i64|vec![Value::Text(v.into()),Value::Bool(keep),Value::Unit,Value::I64(n)];
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (relation,rows) in [(left,vec![row("a",false,1),row("A",true,1),row("a",true,1),row("A",true,2),row("B",true,2),row("b",true,2)]),(right,vec![row("a",true,1),row("A",true,1),row("b",true,2),row("B",true,2),row("D",true,3)])]{model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let expected=q.evaluate(&model,&ctx,&registry).unwrap().into_rows();let revision=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec{id,query:q.clone()}],&registry).unwrap();
    let mut history=cont1144_coordinates(&q,bundle.physical_direct_root(),&ctx,&registry);assert_eq!(history.iter().map(|v|v.1.clone()).collect::<Vec<_>>(),expected);assert!(!history.is_empty());cont1133_assert_view(bundle.materialization(id).unwrap(),&history,&ctx,&registry);
    let file=durable_test_dir("cont1146-witness-cycle");let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let head=native.snapshot().unwrap();let rev=head.revision_id();let old=history.clone();let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:right,removed:vec![],updated:vec![],created:vec![row("A",true,2),row("a",true,2)]}]).unwrap();drop(head);
    let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+10)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};let head=native.snapshot().unwrap();let current=cont1144_coordinates(&q,head.physical_direct_root(),&ctx,&registry);let RelationSemantics::Bag{column_equivalences:eqs}=q.typecheck(&ctx,&registry).unwrap().semantics else{panic!("bag")};let key=|r:&kernel_query::Row|kernel_query::canonical_row_key(r,&eqs,&ctx,&registry).unwrap();let keys=old.iter().map(|v|key(&v.1)).collect::<BTreeSet<_>>();let inserted=current.into_iter().filter(|v|!keys.contains(&key(&v.1))).collect::<Vec<_>>();assert!(!inserted.is_empty());let mut seen=vec![];assert!(delta.visit_product_ranges1128(id,false,|range|{for rank in 0..range.mass(){seen.push((range.qualified_coordinate_at1133(rank).unwrap(),range.row_at(rank).unwrap()));}}));assert_eq!(seen,inserted);assert_eq!(delta.product_mass1128(id,true),Some(0));history.extend(inserted);cont1133_assert_view(head.materialization(id).unwrap(),&history,&ctx,&registry);drop(head);drop(native);
    let cold=cont1115_bootstrap_open(&file,0);let head=cold.snapshot().unwrap();cont1133_assert_view(head.materialization(id).unwrap(),&history,&ctx,&registry);drop(head);drop(cold);std::fs::remove_dir_all(file).unwrap();println!("CONT1146_WITNESS_CYCLIC rows={} PASS",history.len());
}

fn cont1147_overlap_fixture(base:u64)->(SemanticContext,SemanticRegistry,[SemanticId;4],[RelExpr;2]){
    let (mut ctx,registry,left,right,_)=cont1143_fold_fixture(base);
    let fold=sid(base+94);let mixed=sid(base+95);let local=sid(base+96);
    let mut def=ctx.schema.relation(left).unwrap().clone();let RelationSemantics::Bag{column_equivalences}=&mut def.semantics else{panic!("bag")};column_equivalences[0]=fold;let eq=column_equivalences[3];let bool_eq=column_equivalences[1];
    let mut schema=Schema::new(ctx.schema.revision);for id in [left,right]{def.id=id;schema.define_relation(def.clone()).unwrap();}
    let text=TypeExpr::Scalar(ScalarType::Text);let integer=TypeExpr::Scalar(ScalarType::I64);let boolean=TypeExpr::Scalar(ScalarType::Bool);
    schema.define_relation(RelationDef{id:mixed,columns:vec![text.clone(),integer.clone(),text],semantics:RelationSemantics::Bag{column_equivalences:vec![fold,eq,fold]}}).unwrap();
    schema.define_relation(RelationDef{id:local,columns:vec![integer,boolean],semantics:RelationSemantics::Bag{column_equivalences:vec![eq,bool_eq]}}).unwrap();ctx.schema=schema;
    let scan=RelExpr::Scan;let project=|input,columns|RelExpr::Project{input:Box::new(input),columns};let join=|l,r,lc,rc|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:eq};let diff=|l,r|RelExpr::Difference{left:Box::new(l),right:Box::new(r)};
    let product=||join(scan(left),scan(right),3,3);
    let crossing=diff(project(product(),vec![0,3,4,7,5]),project(join(scan(mixed),scan(local),1,0),vec![0,1,2,3,4]));
    let split_left=project(product(),vec![0,3,3,4,7,5]);
    let split_right=project(join(join(project(scan(mixed),vec![0,1]),project(scan(local),vec![0]),1,0),scan(right),1,3),vec![0,1,2,3,6,4]);
    let split=diff(split_left,split_right);
    (ctx,registry,[left,right,mixed,local],[crossing,split])
}
fn cont1148_fusion_fixture(base:u64)->(SemanticContext,SemanticRegistry,[SemanticId;4],[RelExpr;2]){
    let (ctx,registry,relations,_)=cont1147_overlap_fixture(base);
    let [left,right,mixed,local]=relations;
    let RelationSemantics::Bag{column_equivalences}= &ctx.schema.relation(left).unwrap().semantics else{panic!("bag")};
    let fold=column_equivalences[0];let eq=column_equivalences[3];
    let scan=RelExpr::Scan;
    let project=|input,columns|RelExpr::Project{input:Box::new(input),columns};
    let join=|l,r,lc,rc|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:eq};
    let diff=|l,r|RelExpr::Difference{left:Box::new(l),right:Box::new(r)};
    let equal=|input,l,r|RelExpr::FilterEqColumns{input:Box::new(input),left_column:l,right_column:r,equivalence:fold};
    let left_product=||join(scan(left),scan(right),3,3);
    let second=RelExpr::FilterEqConst{input:Box::new(scan(mixed)),column:1,value:Value::I64(1),equivalence:eq};
    let crossing=||equal(equal(join(scan(mixed),second.clone(),1,1),0,3),2,5);
    let a=diff(project(left_product(),vec![0,3,4,7,0,3,4,7]),project(crossing(),vec![0,1,2,1,3,4,5,4]));
    let b=diff(project(left_product(),vec![0,3,4,7,0,3,4,7,3]),project(join(crossing(),scan(local),1,0),vec![0,1,2,1,3,4,5,4,6]));
    (ctx,registry,relations,[a,b])
}
fn cont1147_overlap_row(text:&str,k:i64,flag:bool)->kernel_query::Row{vec![Value::Text(text.into()),Value::Bool(flag),Value::Unit,Value::I64(k)]}
fn cont1147_mixed_row(a:&str,k:i64,b:&str)->kernel_query::Row{vec![Value::Text(a.into()),Value::I64(k),Value::Text(b.into())]}
fn cont1147_overlap_case(mode:u64,migrate:bool,forced:Option<&std::path::Path>){
    cont1148_overlap_case(mode,migrate,forced,false);
}
fn cont1148_overlap_case(mode:u64,migrate:bool,forced:Option<&std::path::Path>,fusion:bool){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=1_947_000u64+mode*1000+u64::from(fusion)*20_000;let (ctx,registry,relations,queries)=if fusion{cont1148_fusion_fixture(base)}else{cont1147_overlap_fixture(base)};let [left,right,mixed,local]=relations;
    let row=cont1147_overlap_row;let mix=cont1147_mixed_row;let flag=|k,v|vec![Value::I64(k),Value::Bool(v)];
    let ids=[MaterializationId::new(u128::from(base+1)),MaterializationId::new(u128::from(base+2))];
    let specs=ids.iter().zip(&queries).map(|(&id,q)|RuntimeMaterializationSpec{id,query:q.clone()}).collect::<Vec<_>>();
    for (i,q) in queries.iter().enumerate(){q.typecheck(&ctx,&registry).unwrap();let p=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(q,&ctx).expect("refined native quotient").payload_projection.unwrap().structural.unwrap();assert!(p.roles.iter().any(|r|matches!(r.kind,kernel_query::StructuralRoleKind1134::BilateralRankThreshold1145{..})));assert_eq!(p.roles.iter().any(|r|matches!(r.kind,kernel_query::StructuralRoleKind1134::BilateralOverlapFrequency1147{..})),fusion||i==0);}
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    let data=[vec![row("A",1,true),row("b",1,true),row("a",1,false),row("C",1,true),row("A",1,true),row("b",2,false),row("D",2,true)],vec![row("Y",1,true),row("y",1,false),row("Z",1,true),row("y",1,true),row("W",2,false),row("w",2,false)],vec![mix("a",1,"y"),mix("A",1,"Y"),mix("B",1,"y"),mix("a",1,"z"),mix("b",2,"w"),mix("missing",2,"w"),mix("a",1,"missing")],vec![flag(1,true),flag(1,false),flag(1,false),flag(2,false)]];
    for (r,rows) in relations.into_iter().zip(data){model.relations.insert(r,rows.clone());physical.install(r,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(r,LayoutBinding::RECOVERY_ROW_STORE);}
    let expected=queries.each_ref().map(|q|q.evaluate(&model,&ctx,&registry).unwrap().into_rows());
    let rev=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();let bundle=RuntimeRevisionBundle::build(rev,physical,layouts,&specs,&registry).unwrap();
    let mut history=queries.each_ref().map(|q|cont1144_coordinates(q,bundle.physical_direct_root(),&ctx,&registry));
    for i in 0..2{assert!(!history[i].is_empty());assert_eq!(history[i].iter().map(|v|v.1.clone()).collect::<Vec<_>>(),expected[i]);cont1133_assert_view(bundle.materialization(ids[i]).unwrap(),&history[i],&ctx,&registry);}
    let dir=durable_test_dir(&format!("cont1147-overlap-{mode}-{fusion}"));let file=forced.map(std::path::Path::to_path_buf).unwrap_or_else(||if mode==0{dir}else{dir.with_extension("cfmd")});
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let commit=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,ctx:&SemanticContext,tx:u64,r:SemanticId,removed:Option<kernel_query::Row>,created:Vec<kernel_query::Row>,history:&mut [Vec<QualifiedProductCoordinate1133>;2]|{
        let head=rt.snapshot().unwrap();let rev=head.revision_id();let old=queries.each_ref().map(|q|cont1144_coordinates(q,head.physical_direct_root(),ctx,&registry));let root=head.physical_direct_root().relation(r).unwrap();
        let removed=removed.map(|row|{let handle=root.occurrence().iter_occurrence_handles_in_logical_order().find(|&h|root.row(h)==Some(row.clone())).unwrap();(handle,row)}).into_iter().collect();
        let effect=rt.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:r,removed,updated:vec![],created}]).unwrap();drop(head);
        let DurableRuntimeCommitOutcome::Committed(receipt)=rt.commit_source_issued_finite655(ClientTransactionId::new(u128::from(tx)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};let head=rt.snapshot().unwrap();let read=PinnedDirectRelationRead::bind(head.physical_direct_root(),head.revision_id()).unwrap();
        for i in 0..2{let current=cont1144_coordinates(&queries[i],head.physical_direct_root(),ctx,&registry);assert_eq!(current.iter().map(|v|v.1.clone()).collect::<Vec<_>>(),queries[i].evaluate(&read,ctx,&registry).unwrap().into_rows());let RelationSemantics::Bag{column_equivalences:eqs}=queries[i].typecheck(ctx,&registry).unwrap().semantics else{panic!("bag")};let key=|r:&kernel_query::Row|kernel_query::canonical_row_key(r,&eqs,ctx,&registry).unwrap();
            let surplus=|a:&[QualifiedProductCoordinate1133],b:&[QualifiedProductCoordinate1133]|{let mut counts=BTreeMap::new();for (_,row) in b{*counts.entry(key(row)).or_insert(0usize)+=1;}a.iter().filter(|(_,r)|{let n=counts.entry(key(r)).or_default();if *n>0{*n-=1;false}else{true}}).cloned().collect::<Vec<_>>()};
            let removed=surplus(&old[i],&current);let inserted=surplus(&current,&old[i]);for (negative,want) in [(false,&inserted),(true,&removed)]{let mut seen=vec![];let present=delta.visit_product_ranges1128(ids[i],negative,|range|{for rank in 0..range.mass(){seen.push((range.qualified_coordinate_at1133(rank).unwrap(),range.row_at(rank).unwrap()));}});assert!(present||want.is_empty());assert_eq!(&seen,want);let mut weighted=vec![];delta.visit_weighted_rows(ids[i],negative,|mass,row|weighted.extend(std::iter::repeat_n(row.clone(),mass as usize)));assert_eq!(weighted,want.iter().map(|v|v.1.clone()).collect::<Vec<_>>());}for v in removed{let at=history[i].iter().position(|r|key(&r.1)==key(&v.1)).unwrap();history[i].remove(at);}history[i].extend(inserted);cont1133_assert_view(head.materialization(ids[i]).unwrap(),&history[i],ctx,&registry);}
    };
    commit(&native,&ctx,base+10,mixed,Some(mix("a",1,"y")),vec![mix("c",1,"Z"),mix("A",2,"W")],&mut history);
    let mut target=ctx.clone();if migrate{
        target.schema=Schema::new(SchemaRevisionId::new(base+5));for (n,id) in relations.into_iter().enumerate(){let def=ctx.schema.relation(id).unwrap().clone();let ids=(0..def.columns.len()).map(|i|sid(base+200+(n*10+i) as u64)).collect();target.schema.define_relation_with_column_ids(def,ids).unwrap();}
        let scan=RelExpr::Scan;let transform=RelExpr::Union{left:Box::new(scan(left)),right:Box::new(scan(left))};let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],relations.into_iter().map(|r|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:r,transform:if r==left{transform.clone()}else{scan(r)}})).collect());
        let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:ctx.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+8)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+9)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
        let mut attempts=0;let mut final_history=None;native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+20)),&ctx,&program,&complement,4,true,|attempt,candidate|{attempts+=1;let expected=queries.each_ref().map(|q|cont1144_coordinates(q,candidate.target.physical_direct_root(),&target,&registry));for i in 0..2{cont1133_assert_view(candidate.target.materialization(ids[i]).unwrap(),&expected[i],&target,&registry);}if forced.is_some(){std::fs::write(file.with_extension("oracle-target1147"),format!("{expected:?}")).unwrap();}final_history=Some(expected);
            if attempt<2{if attempt==0{commit(&native,&ctx,base+21,local,Some(flag(1,false)),vec![flag(2,true)],&mut history);}else{commit(&native,&ctx,base+22,right,Some(row("Y",1,true)),vec![row("X",1,false),row("w",2,false)],&mut history);}if forced.is_some(){std::fs::write(file.with_extension("oracle-source1147"),format!("{history:?}")).unwrap();}}
        }).unwrap();assert_eq!(attempts,3);history=final_history.unwrap();
    }
    drop(native);let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,history:&[Vec<QualifiedProductCoordinate1133>;2]|{let head=rt.snapshot().unwrap();for i in 0..2{cont1133_assert_view(head.materialization(ids[i]).unwrap(),&history[i],&target,&registry);}};
    let cold=cont1115_bootstrap_open(&file,mode);verify(&cold,&history);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold,&history);commit(&cold,&target,base+30,mixed,Some(mix("B",1,"y")),vec![mix("d",2,"w")],&mut history);verify(&cold,&history);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("CONT1147_OVERLAP mode={mode} migrate={migrate} fusion={fusion} crossing={} split={} PASS",history[0].len(),history[1].len());
}
#[test]
fn cont1147_overlap_one(){cont1147_overlap_case(0,false,None);}
#[test]
fn cont1147_overlap_migration(){for mode in 0..3{cont1147_overlap_case(mode,true,None);}}
#[test]
#[cfg(target_os="linux")]
fn cont1147_overlap_worker(){let Some(file)=std::env::var_os("CFMD_OVERLAP_WORKER1147")else{return;};let mode=std::env::var("CFMD_PRODUCT_MODE1127").unwrap().parse().unwrap();cont1148_overlap_case(mode,true,Some(std::path::Path::new(&file)),std::env::var("CFMD_FUSION1148").as_deref()==Ok("1"));panic!("missed killpoint");}
#[test]
#[cfg(target_os="linux")]
fn cont1147_overlap_crash(){cont1148_overlap_crash_impl(false);}
#[test]
#[cfg(target_os="linux")]
fn cont1148_fusion_crash(){cont1148_overlap_crash_impl(true);}
#[cfg(target_os="linux")]
fn cont1148_overlap_crash_impl(fusion:bool){
    for mode in 0..3u64{for point in ["extent_reserved","extent_staged","before_prepare","after_prepare","after_commit"]{
        let base=1_947_000u64+mode*1000+u64::from(fusion)*20_000;let dir=durable_test_dir(&format!("cont1148-overlap-crash-{fusion}-{mode}-{point}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};let marker=dir.with_extension("kill1147");
        let mut child=std::process::Command::new(std::env::current_exe().unwrap()).arg("--exact").arg("tests::cont1147_overlap_worker").arg("--nocapture").env("CFMD_OVERLAP_WORKER1147",&file).env("CFMD_FUSION1148",if fusion{"1"}else{"0"}).env("CFMD_PRODUCT_MODE1127",mode.to_string()).env("CFMD_NATIVE_MIGRATION_FAULT630",point).env("CFMD_NATIVE_MIGRATION_FAULT_ATTEMPT1107","2").env("CFMD_NATIVE_MIGRATION_MARKER630",&marker).spawn().unwrap();
        let until=std::time::Instant::now()+std::time::Duration::from_secs(90);while !marker.is_file(){if let Some(status)=child.try_wait().unwrap(){panic!("worker exited before {mode}/{point}: {status}");}if std::time::Instant::now()>=until{child.kill().unwrap();child.wait().unwrap();panic!("killpoint timeout {mode}/{point}");}std::thread::sleep(std::time::Duration::from_millis(5));}
        child.kill().unwrap();child.wait().unwrap();std::fs::remove_file(marker).unwrap();let migrated=point=="after_commit";let cold=cont1115_bootstrap_open(&file,mode);let head=cold.snapshot().unwrap();let ctx=head.source_semantic_context460();assert_eq!(head.revision_id(),RevisionId::new(base+3+u64::from(migrated)));assert_eq!(ctx.schema.revision,SchemaRevisionId::new(if migrated{base+5}else{200}));
        let recovered=[1,2].map(|i|{let view=head.materialization(MaterializationId::new(u128::from(base+i))).unwrap();let RuntimeMaterializationState::DeferredPhysicalObservation(v)=view else{panic!("eager")};let coords=v.test_qualified_product_coordinates1133(100_000).unwrap();assert_eq!(view.output_value(ctx,cold.semantic_registry()).unwrap().into_rows(),coords.iter().map(|v|v.1.clone()).collect::<Vec<_>>());coords});
        let expected=std::fs::read_to_string(file.with_extension(if migrated{"oracle-target1147"}else{"oracle-source1147"})).unwrap();assert_eq!(format!("{recovered:?}"),expected,"{mode}/{point}");drop(head);drop(cold);for ext in ["oracle-source1147","oracle-target1147"]{std::fs::remove_file(file.with_extension(ext)).unwrap();}if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}println!("CONT1147_OVERLAP_CRASH fusion={fusion} mode={mode} point={point} PASS");
    }}
}

#[test]
fn cont1147_overlap_large_runtime(){cont1148_overlap_large_impl(false);}
#[test]
fn cont1148_fusion_large_runtime(){cont1148_overlap_large_impl(true);}
fn cont1148_overlap_large_impl(fusion:bool){
    let base=1_951_000u64+u64::from(fusion)*20_000;let (ctx,registry,relations,queries)=if fusion{cont1148_fusion_fixture(base)}else{cont1147_overlap_fixture(base)};let query=queries[0].clone();let id=MaterializationId::new(u128::from(base+1));
    let n=std::env::var("CFMD_OVERLAP_N1147").ok().map(|n|n.parse::<usize>().unwrap()).unwrap_or(4096);assert!(n>1&&n<=4096);
    let a=|i|format!("A{i}");let b=|i|format!("B{i}");
    let data=[(0..n).map(|i|cont1147_overlap_row(&a(i),1,true)).collect::<Vec<_>>(),(0..n).map(|i|cont1147_overlap_row(&b(i),1,true)).collect(),(0..n).map(|i|cont1147_mixed_row(&a(i),1,&b(i))).collect(),vec![vec![Value::I64(1),Value::Bool(true)]]];
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();for (r,rows) in relations.into_iter().zip(data){model.relations.insert(r,rows.clone());physical.install(r,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(r,LayoutBinding::RECOVERY_ROW_STORE);}
    let rev=kernel_revision::Revision::build(RevisionId::new(base),&ctx,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();let started=std::time::Instant::now();let bundle=RuntimeRevisionBundle::build(rev,physical,layouts,&[RuntimeMaterializationSpec{id,query}],&registry).unwrap();
    let RuntimeMaterializationState::DeferredPhysicalObservation(v)=bundle.materialization(id).unwrap()else{panic!("eager")};let stats=v.test_join_runs1126().unwrap();assert_eq!(stats.1,(n*(n-1)) as u64);assert!(stats.2<64_000_000);
    println!("CONT1147_OVERLAP_LARGE_BUILD fusion={fusion} n={n} stats={stats:?} elapsed_ns={}",started.elapsed().as_nanos());
    let file=durable_test_dir("cont1147-overlap-large");let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();drop(full);
    let cold=cont1115_bootstrap_open(&file,0);let head=cold.snapshot().unwrap();let RuntimeMaterializationState::DeferredPhysicalObservation(v)=head.materialization(id).unwrap()else{panic!("eager")};assert_eq!(v.test_join_runs1126().unwrap(),stats);drop(head);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,0);let head=cold.snapshot().unwrap();let RuntimeMaterializationState::DeferredPhysicalObservation(v)=head.materialization(id).unwrap()else{panic!("eager")};assert_eq!(v.test_join_runs1126().unwrap(),stats);drop(head);drop(cold);std::fs::remove_dir_all(&file).unwrap();println!("CONT1147_OVERLAP_LARGE fusion={fusion} n={n} stats={stats:?} PASS");
}

#[test]
fn cont1148_fusion_one(){cont1148_overlap_case(0,false,None,true);}
#[test]
fn cont1148_fusion_migration(){for mode in 0..3{cont1148_overlap_case(mode,true,None,true);}}
