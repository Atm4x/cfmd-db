fn cont1143_fold_fixture(base:u64)->(SemanticContext,SemanticRegistry,SemanticId,SemanticId,[RelExpr;2]){
    let (mut context,mut registry,left,right,eq)=two_relation_context();
    let text_eq=sid(base+90);let bool_eq=sid(base+91);let unit_eq=sid(base+92);let text_order=sid(base+93);
    for (id,module) in [(text_eq,EquivalenceModule::TextExact),(bool_eq,EquivalenceModule::BoolExact),(unit_eq,EquivalenceModule::UnitExact)]{context.environment.pin_module(id,registry.install_equivalence(module));}
    context.environment.pin_module(text_order,registry.install_ordering(kernel_semantics::OrderingModule::TextBinary));
    let fold=sid(base+94);context.environment.pin_module(fold,registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive));
    let def=|id|RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::Text),TypeExpr::Scalar(ScalarType::Bool),TypeExpr::Scalar(ScalarType::Unit),TypeExpr::Scalar(ScalarType::I64)],semantics:RelationSemantics::Bag{column_equivalences:vec![text_eq,bool_eq,unit_eq,eq]}};
    context.schema=Schema::new(context.schema.revision);for relation in [left,right]{context.schema.define_relation(def(relation)).unwrap();}
    let scan=RelExpr::Scan;
    let join=|l,r,lc,rc,e|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:e};
    let project=|input,columns|RelExpr::Project{input:Box::new(input),columns};
    let union=|l,r|RelExpr::Union{left:Box::new(l),right:Box::new(r)};
    let diff=|l,r|RelExpr::Difference{left:Box::new(l),right:Box::new(r)};
    let filter=|input|RelExpr::FilterEqConst{input:Box::new(input),column:1,value:Value::Bool(true),equivalence:bool_eq};
    let order=|input|RelExpr::FilterOrderConst{input:Box::new(input),column:0,value:Value::Text("z".into()),ordering:text_order,comparison:kernel_query::OrderComparison::LessOrEqual};
    let folded_const=|input|RelExpr::FilterEqConst{input:Box::new(input),column:0,value:Value::Text("A".into()),equivalence:fold};
    let folded_columns=|input|RelExpr::FilterEqColumns{input:Box::new(input),left_column:0,right_column:4,equivalence:fold};
    let anti=|l,r|RelExpr::AntiJoin{left:Box::new(l),right:Box::new(r),left_column:0,right_column:0,equivalence:fold};
    let queries=[union(diff(project(join(scan(left),scan(right),0,0,fold),vec![0,5,2,7]),project(join(filter(scan(right)),scan(left),0,0,fold),vec![4,1,6,3])),scan(left)),
        union(project(folded_columns(join(folded_const(order(union(scan(left),scan(right)))),scan(right),0,0,fold)),vec![0,5,2,7]),anti(scan(left),filter(scan(right))))];
    (context,registry,left,right,queries)
}
fn cont1143_fold_row(a:i64,b:i64)->kernel_query::Row{
    vec![Value::Text(match a{1=>"a",2=>"A",3=>"Ω-long-🦀",5=>"ω-long-🦀",_=>"new\0atom"}.into()),Value::Bool(b==1),Value::Unit,Value::I64(a)]
}
fn cont1143_fold_case(mode:u64,staged:bool,passthrough:bool,forced:Option<&std::path::Path>){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=1_762_000u64+mode*1000+u64::from(staged)*100+u64::from(passthrough)*10;
    let (context,registry,left,right,queries)=cont1143_fold_fixture(base);
    let def=|id|{let mut d=context.schema.relation(left).unwrap().clone();d.id=id;d};
    let malformed=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(left)),right:Box::new(RelExpr::Scan(right)),left_column:1,right_column:3,equivalence:sid(base+91)};
    assert!(kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&malformed,&context).is_none());
    let ids=[MaterializationId::new(u128::from(base+1)),MaterializationId::new(u128::from(base+2))];
    let specs=ids.iter().zip(&queries).map(|(&id,q)|RuntimeMaterializationSpec{id,query:q.clone()}).collect::<Vec<_>>();
    for q in &queries{q.typecheck(&context,&registry).unwrap();let p=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(q,&context).unwrap();assert!(p.payload_projection.unwrap().structural.is_some());}
    let row=cont1143_fold_row;
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (relation,rows) in [(left,vec![row(1,1),row(2,1),row(1,2),row(2,1),row(3,2)]),(right,vec![row(2,1),row(1,2),row(3,2),row(1,1),row(5,1)])]{model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let initial=queries.each_ref().map(|q|q.evaluate(&model,&context,&registry).unwrap().into_rows());
    assert!(initial[1].contains(&row(3,2)));
    assert!(initial[1].iter().any(|r|r[0]==Value::Text("A".into())));
    assert!(initial[1].iter().any(|r|r[0]==Value::Text("a".into())));
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let mut bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let mut history=queries.each_ref().map(|q|cont1143_explicit_structural(q,bundle.physical_direct_root(),Some(sid(base+94))).1);
    for i in 0..2{assert_eq!(history[i].iter().map(|v|v.1.clone()).collect::<Vec<_>>(),initial[i]);cont1133_assert_view(bundle.materialization(ids[i]).unwrap(),&history[i],&context,&registry);}
    let image=bundle.durable_physical_checkpoint188().unwrap();let issued=bundle.durable_causal_checkpoint416(&image,&registry).unwrap().unwrap();
    let typed=issued.images.iter().find(|v|v.materialization==ids[0]).unwrap();assert!(typed.bytes.starts_with(b"CFJP1136"));
    let frontier=u64::from_le_bytes(typed.bytes[32..40].try_into().unwrap());let payload=&typed.bytes[72..typed.bytes.len()-32];
    // Atom table starts after base frontier, epoch count and revision.
    for tag in [3u64,u64::MAX]{let mut invalid=payload.to_vec();invalid[32..40].copy_from_slice(&tag.to_le_bytes());let mut forged=issued.clone();*forged.images.iter_mut().find(|v|v.materialization==ids[0]).unwrap()=kernel_durability::DurableCausalCheckpoint416::encode_key_product1187(&image,ids[0],&queries[0],frontier,&invalid).unwrap();assert!(bundle.import_causal_checkpoint416(&forged,&image,&registry).is_err());}
    bundle.import_causal_checkpoint416(&issued,&image,&registry).unwrap();
    let dir=durable_test_dir(&format!("cont1143-fold-{mode}-{staged}-{passthrough}"));let file=forced.map(std::path::Path::to_path_buf).unwrap_or_else(||if mode==0{dir}else{dir.with_extension("cfmd")});
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let commit=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,ctx:&SemanticContext,tx:u64,remove:Option<(SemanticId,kernel_query::Row)>,insert:Option<(SemanticId,kernel_query::Row)>,history:&mut [Vec<QualifiedProductCoordinate1133>;2]|{
        let head=runtime.snapshot().unwrap();let rev=head.revision_id();let old=queries.each_ref().map(|q|cont1143_explicit_structural(q,head.physical_direct_root(),Some(sid(base+94))).1);
        let mut edits=Vec::new();for relation in [left,right]{let removed=if let Some((id,r))=&remove{if *id==relation{let root=head.physical_direct_root().relation(relation).unwrap();let h=root.occurrence().iter_occurrence_handles_in_logical_order().find(|h|root.row(*h)==Some(r.clone())).unwrap();vec![(h,r.clone())]}else{vec![]}}else{vec![]};let created=if let Some((id,r))=&insert{if *id==relation{vec![r.clone()]}else{vec![]}}else{vec![]};if !removed.is_empty()||!created.is_empty(){edits.push(SourceIssuedFiniteRelationEdit657{relation,removed,updated:vec![],created});}}
        let effect=runtime.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&edits).unwrap();drop(head);
        let DurableRuntimeCommitOutcome::Committed(receipt)=runtime.commit_source_issued_finite655(ClientTransactionId::new(u128::from(tx)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};let head=runtime.snapshot().unwrap();
        let read=PinnedDirectRelationRead::bind(head.physical_direct_root(),head.revision_id()).unwrap();
        for i in 0..2{let new=cont1143_explicit_structural(&queries[i],head.physical_direct_root(),Some(sid(base+94))).1;assert_eq!(queries[i].evaluate(&read,ctx,&registry).unwrap().into_rows(),new.iter().map(|v|v.1.clone()).collect::<Vec<_>>());
            let removed=cont1133_surplus(&old[i],&new);let inserted=cont1133_surplus(&new,&old[i]);
            for (negative,expected) in [(false,&inserted),(true,&removed)]{let mut seen=Vec::new();let present=delta.visit_product_ranges1128(ids[i],negative,|range|{assert!(range.is_structural1134());assert!(range.qualified_coordinate_at1133(range.mass()).is_none());for rank in 0..range.mass(){seen.push((range.qualified_coordinate_at1133(rank).unwrap(),range.row_at(rank).unwrap()));}});if present{assert!(delta.is_factorized(ids[i]));assert_eq!(delta.product_mass1128(ids[i],negative),Some(expected.len() as u64));}else{assert!(expected.is_empty());}assert_eq!(&seen,expected);
                let mut weighted=Vec::new();delta.visit_weighted_rows(ids[i],negative,|mass,row|weighted.extend(std::iter::repeat_n(row.clone(),mass as usize)));assert_eq!(weighted,expected.iter().map(|v|v.1.clone()).collect::<Vec<_>>());}
            for v in removed{let at=history[i].iter().position(|w|w.1==v.1).unwrap();history[i].remove(at);}history[i].extend(inserted);cont1133_assert_view(head.materialization(ids[i]).unwrap(),&history[i],ctx,&registry);
        }
    };
    commit(&native,&context,base+11,Some((left,row(2,1))),Some((right,row(4,1))),&mut history);
    let mut target=context.clone();target.schema.revision=SchemaRevisionId::new(base+5);
    let union=|id|RelExpr::Union{left:Box::new(RelExpr::Scan(id)),right:Box::new(RelExpr::Scan(id))};
    let program=if passthrough{let extra=sid(base+80);target.schema.define_relation(def(extra)).unwrap();kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],vec![kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:extra,transform:union(right)})])}else{target.schema=Schema::new(SchemaRevisionId::new(base+5));for relation in [left,right]{target.schema.define_relation_with_column_ids(def(relation),vec![sid(base+6),sid(base+7),sid(base+10),sid(base+12)]).unwrap();}kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],vec![kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:left,transform:union(left)}),kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:right,transform:RelExpr::Scan(right)})])};
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+8)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+9)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let mut final_history=None;let mut attempts=0;
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+20)),&context,&program,&complement,4,staged,|attempt,candidate|{
        attempts+=1;let mut expected=history.clone();if !passthrough{expected=queries.each_ref().map(|q|cont1143_explicit_structural(q,candidate.target.physical_direct_root(),Some(sid(base+94))).1);}for i in 0..2{cont1133_assert_view(candidate.target.materialization(ids[i]).unwrap(),&expected[i],&target,&registry);}final_history=Some(expected);
        if attempt<2{commit(&native,&context,base+21+attempt as u64,if attempt==0{Some((right,row(1,2)))}else{Some((left,row(1,1)))},if attempt==0{Some((left,row(1,2)))}else{Some((right,row(1,1)))},&mut history);}
    }).unwrap();assert_eq!(attempts,3);let mut history=final_history.unwrap();
    commit(&native,&target,base+30,Some((left,row(1,2))),Some((right,row(1,2))),&mut history);drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,history:&[Vec<QualifiedProductCoordinate1133>;2]|{let head=rt.snapshot().unwrap();for i in 0..2{cont1133_assert_view(head.materialization(ids[i]).unwrap(),&history[i],&target,&registry);}};
    verify(&cold,&history);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold,&history);
    commit(&cold,&target,base+31,None,Some((left,row(1,1))),&mut history);verify(&cold,&history);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap()}else{std::fs::remove_file(&file).unwrap()};
    println!("CONT1143_FOLD_RUNTIME mode={mode} staged={staged} passthrough={passthrough} PASS");
}

#[test]
fn cont1143_fold_one(){cont1143_fold_case(0,false,true,None);}
#[test]
fn cont1143_fold_passthrough(){for mode in 0..3{for staged in [false,true]{cont1143_fold_case(mode,staged,true,None);}}}
#[test]
fn cont1143_fold_transformed(){for mode in 0..3{for staged in [false,true]{cont1143_fold_case(mode,staged,false,None);}}}


#[test]
#[cfg(target_os="linux")]
fn cont1143_fold_crash_worker(){
    let Some(file)=std::env::var_os("CFMD_FOLD_WORKER1143")else{return;};let mode=std::env::var("CFMD_PRODUCT_MODE1127").unwrap().parse().unwrap();cont1143_fold_case(mode,true,false,Some(std::path::Path::new(&file)));panic!("typed crash worker missed boundary");
}
#[test]
#[cfg(target_os="linux")]
fn cont1143_fold_crash_matrix(){
    for mode in 0..3u64{for point in ["extent_reserved","extent_staged","before_prepare","after_prepare","after_commit"]{
        let base=1_762_000u64+mode*1000+100;let dir=durable_test_dir(&format!("cont1143-fold-crash-{mode}-{point}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};let marker=dir.with_extension("typed-marker1142");
        let mut child=std::process::Command::new(std::env::current_exe().unwrap()).arg("--exact").arg("tests::cont1143_fold_crash_worker").arg("--nocapture").env("CFMD_FOLD_WORKER1143",&file).env("CFMD_PRODUCT_MODE1127",mode.to_string()).env("CFMD_NATIVE_MIGRATION_FAULT630",point).env("CFMD_NATIVE_MIGRATION_FAULT_ATTEMPT1107","2").env("CFMD_NATIVE_MIGRATION_MARKER630",&marker).spawn().unwrap();
        let until=std::time::Instant::now()+std::time::Duration::from_secs(60);while !marker.is_file(){if let Some(status)=child.try_wait().unwrap(){panic!("typed child exited before {mode}/{point}: {status}");}if std::time::Instant::now()>=until{child.kill().unwrap();child.wait().unwrap();panic!("typed killpoint timeout {mode}/{point}");}std::thread::sleep(std::time::Duration::from_millis(5));}
        child.kill().unwrap();child.wait().unwrap();std::fs::remove_file(marker).unwrap();
        let migrated=point=="after_commit";let cold=cont1115_bootstrap_open(&file,mode);let head=cold.snapshot().unwrap();let context=head.source_semantic_context460();assert_eq!(head.revision_id(),RevisionId::new(base+3+u64::from(migrated)));assert_eq!(context.schema.revision,SchemaRevisionId::new(if migrated{base+5}else{200}));
        let (source_context,registry,left,right,queries)=cont1143_fold_fixture(base);let row=cont1143_fold_row;
        let mut l=vec![row(1,1),row(2,1),row(1,2),row(2,1),row(3,2)];let mut r=vec![row(2,1),row(1,2),row(3,2),row(1,1),row(5,1)];let mut states=vec![(l.clone(),r.clone())];l.remove(1);r.push(row(4,1));states.push((l.clone(),r.clone()));r.remove(1);l.push(row(1,2));states.push((l.clone(),r.clone()));l.remove(0);r.push(row(1,1));states.push((l.clone(),r.clone()));
        for (i,q) in queries.iter().enumerate(){let id=MaterializationId::new(u128::from(base+1+i as u64));let mut expected=Vec::new();let mut old=Vec::new();for (l,r) in &states{let mut model=kernel_model::FiniteModel::default();model.relations.insert(left,l.clone());model.relations.insert(right,r.clone());let new=q.evaluate(&model,&source_context,&registry).unwrap().into_rows();let (removed,inserted)=cont1126_net_join_delta(&old,&new);for value in removed{let pos=expected.iter().position(|v|*v==value).unwrap();expected.remove(pos);}expected.extend(inserted);old=new;}
            if migrated{let coords=cont1143_explicit_structural(q,head.physical_direct_root(),Some(sid(base+94))).1;cont1133_assert_view(head.materialization(id).unwrap(),&coords,context,cold.semantic_registry());let mut model=kernel_model::FiniteModel::default();model.relations.insert(left,l.iter().chain(&l).cloned().collect());model.relations.insert(right,r.clone());expected=q.evaluate(&model,context,cold.semantic_registry()).unwrap().into_rows();}
            assert_eq!(head.materialization(id).unwrap().output_value(context,cold.semantic_registry()).unwrap().rows(),expected,"{mode}/{point}/{i}");
        }
        assert!(head.root().violation_state().is_zero());drop(head);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap()}else{std::fs::remove_file(&file).unwrap()};println!("CONT1143_FOLD_CRASH mode={mode} point={point} PASS");
    }}
}


#[test]
fn cont1143_entity_identity_and_lifecycle(){cont1146_entity_lifecycle(false);}

#[test]
fn cont1146_nested_entity_lifecycle(){cont1146_entity_lifecycle(true);}

fn cont1146_entity_lifecycle(nested:bool){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=1_766_000u64+u64::from(nested)*126_000;
    let (mut context,mut registry,left,right,eq)=two_relation_context();
    let kind=sid(base+90);let live_eq=sid(base+91);let historical_eq=sid(base+92);
    context.environment.pin_module(live_eq,registry.install_equivalence(EquivalenceModule::LiveEntityIdExact(kind)));
    context.environment.pin_module(historical_eq,registry.install_equivalence(EquivalenceModule::HistoricalEntityIdExact(kind)));
    context.schema=Schema::new(context.schema.revision);
    let a=sid(base+93);let b=sid(base+94);let binder=kernel_schema::TypeVar(0);
    let mut live_ty=TypeExpr::Scalar(ScalarType::LiveEntityRef(kind));let mut historical_ty=TypeExpr::Scalar(ScalarType::HistoricalEntityId(kind));
    let (live_eq,historical_eq)=if nested{
        use kernel_schema::StructuralEquivalenceDef as E;
        for (offset,inner) in [(100,live_eq),(104,historical_eq)]{
            let root=sid(base+offset);let product=sid(base+offset+1);let option=sid(base+offset+2);let var=sid(base+offset+3);
            context.schema.define_structural_equivalence(root,E::Mu{body:product}).unwrap();
            context.schema.define_structural_equivalence(product,E::Product{fields:BTreeMap::from([(a,inner),(b,option)])}).unwrap();
            context.schema.define_structural_equivalence(option,E::Option{inner:var}).unwrap();
            context.schema.define_structural_equivalence(var,E::Var{binder:root}).unwrap();
        }
        let wrap=|t|TypeExpr::Mu{binder,body:Box::new(TypeExpr::Product(BTreeMap::from([(a,t),(b,TypeExpr::Option(Box::new(TypeExpr::Var(binder))))])))};
        live_ty=wrap(live_ty);historical_ty=wrap(historical_ty);(sid(base+100),sid(base+104))
    }else{(live_eq,historical_eq)};
    for relation in [left,right]{context.schema.define_relation(RelationDef{id:relation,columns:vec![live_ty.clone(),historical_ty.clone(),TypeExpr::Scalar(ScalarType::I64)],semantics:RelationSemantics::Bag{column_equivalences:vec![live_eq,historical_eq,eq]}}).unwrap();}
    let entities=[EntityId::new((1u128<<96)|7),EntityId::new((2u128<<96)|7),EntityId::new((3u128<<96)|7)];
    let wrap=|v:Value|{if nested{let node=|head:Value,tail:Option<Value>|Value::Product([(a,head),(b,Value::Option(tail.map(kernel_model::PayloadBox::new)))].into_iter().collect());node(v.clone(),Some(node(v,None)))}else{v}};
    let row=|live:usize,historical:usize,n|vec![wrap(Value::LiveEntityRef{entity_type:kind,id:entities[live]}),wrap(Value::HistoricalEntityId{entity_type:kind,id:entities[historical]}),Value::I64(n)];
    let scan=RelExpr::Scan;
    let join=|col,equivalence|RelExpr::JoinEq{left:Box::new(scan(left)),right:Box::new(scan(right)),left_column:col,right_column:col,equivalence};
    let queries=[join(0,live_eq),join(1,historical_eq),RelExpr::AntiJoin{left:Box::new(scan(left)),right:Box::new(scan(right)),left_column:0,right_column:0,equivalence:live_eq}];
    let ids=[MaterializationId::new(u128::from(base+1)),MaterializationId::new(u128::from(base+2)),MaterializationId::new(u128::from(base+3))];
    let specs=ids.iter().zip(&queries).map(|(&id,q)|RuntimeMaterializationSpec{id,query:q.clone()}).collect::<Vec<_>>();
    for query in &queries{query.typecheck(&context,&registry).unwrap();assert!(kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(query,&context).unwrap().payload_projection.unwrap().structural.is_some());}
    let cross_domain=RelExpr::JoinEq{left:Box::new(scan(left)),right:Box::new(scan(right)),left_column:0,right_column:1,equivalence:live_eq};
    assert!(kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&cross_domain,&context).is_none());
    let mut state=kernel_model::DatabaseState::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for entity in entities{state.lifecycle.entities.insert(entity);state.lifecycle.roots.insert(entity);state.model.carriers.entry(kind).or_default().insert(entity);}
    for (relation,rows) in [(left,vec![row(0,1,1),row(1,1,2),row(2,0,3)]),(right,vec![row(1,0,4),row(0,1,5)])]{state.model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let initial=queries.each_ref().map(|q|q.evaluate(&state.model,&context,&registry).unwrap().into_rows());
    assert_eq!(initial.each_ref().map(Vec::len),[2,3,1]);
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,state).unwrap();
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let mut history=queries.each_ref().map(|q|cont1134_explicit_structural(q,bundle.physical_direct_root()).1);
    for i in 0..queries.len(){assert_eq!(history[i].iter().map(|r|r.1.clone()).collect::<Vec<_>>(),initial[i]);cont1133_assert_view(bundle.materialization(ids[i]).unwrap(),&history[i],&context,&registry);}
    let file=durable_test_dir("cont1143-entity-lifecycle");let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let head=native.snapshot().unwrap();let rev=head.revision_id();
    let dangling=vec![wrap(Value::LiveEntityRef{entity_type:kind,id:EntityId::new((4u128<<96)|7)}),wrap(Value::HistoricalEntityId{entity_type:kind,id:entities[0]}),Value::I64(9)];
    assert!(native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:left,removed:vec![],updated:vec![],created:vec![dangling]}]).is_err());
    let mut next=head.rowless_revision().clone_non_relation_state();
    {let view=next.non_relation_mut();view.lifecycle.entities.remove(&entities[1]);view.lifecycle.roots.remove(&entities[1]);view.carriers.get_mut(&kind).unwrap().remove(&entities[1]);}
    let remove=DurableModelDelta::between_nonrelation(head.rowless_revision().non_relation_view(),next.view());
    let inverse=remove.complement_from_nonrelation(head.rowless_revision().non_relation_view());
    let edits=[(left,row(1,1,2)),(right,row(1,0,4))].into_iter().map(|(relation,old)|{let root=head.physical_direct_root().relation(relation).unwrap();let handle=root.occurrence().iter_occurrence_handles_in_logical_order().find(|h|root.row(*h)==Some(old.clone())).unwrap();SourceIssuedFiniteRelationEdit657{relation,removed:vec![(handle,old)],updated:vec![],created:vec![]}}).collect::<Vec<_>>();
    assert!(native.issue_source_issued_finite_effect_with_model675(rev,RevisionId::new(rev.raw()+1),&edits[..1],Some((&remove,&inverse))).is_err());
    assert_eq!(native.snapshot().unwrap().revision_id(),rev);
    let effect=native.issue_source_issued_finite_effect_with_model675(rev,RevisionId::new(rev.raw()+1),&edits,Some((&remove,&inverse))).unwrap();drop(head);
    native.commit_source_issued_finite_model673(ClientTransactionId::new(u128::from(base+10)),&effect,&remove).unwrap();
    let head=native.snapshot().unwrap();assert!(!head.rowless_revision().non_relation_view().lifecycle.entities.contains(&entities[1]));
    let read=PinnedDirectRelationRead::bind(head.physical_direct_root(),head.revision_id()).unwrap();
    for i in 0..queries.len(){let current=cont1134_explicit_structural(&queries[i],head.physical_direct_root()).1;assert_eq!(current.iter().map(|r|r.1.clone()).collect::<Vec<_>>(),queries[i].evaluate(&read,&context,&registry).unwrap().into_rows());let removed=cont1133_surplus(&history[i],&current);let inserted=cont1133_surplus(&current,&history[i]);for value in removed{let at=history[i].iter().position(|r|r.1==value.1).unwrap();history[i].remove(at);}history[i].extend(inserted);cont1133_assert_view(head.materialization(ids[i]).unwrap(),&history[i],&context,&registry);}
    assert!(history[1].iter().any(|r|r.1.contains(&wrap(Value::HistoricalEntityId{entity_type:kind,id:entities[1]}))));
    drop(head);drop(native);
    let verify=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=runtime.snapshot().unwrap();for i in 0..queries.len(){cont1133_assert_view(head.materialization(ids[i]).unwrap(),&history[i],&context,&registry);}};
    let cold=cont1115_bootstrap_open(&file,0);verify(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,0);verify(&cold);drop(cold);std::fs::remove_dir_all(file).unwrap();
    println!("CONT1146_ENTITY_IDENTITY nested={nested} 128-bit exact live/historical lifecycle PASS");
}

#[test]
fn cont1143_fold_large_runtime(){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=1_767_000u64;let (context,registry,left,right,_)=cont1143_fold_fixture(base);
    let query=RelExpr::Project{input:Box::new(RelExpr::JoinEq{left:Box::new(RelExpr::Scan(left)),right:Box::new(RelExpr::Scan(right)),left_column:0,right_column:0,equivalence:sid(base+94)}),columns:vec![0,4]};
    let id=MaterializationId::new(u128::from(base+1));let lower=cont1143_fold_row(1,1);let upper=cont1143_fold_row(2,2);
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    let left_rows=vec![lower.clone();2048].into_iter().chain(vec![upper.clone();2048]).collect::<Vec<_>>();
    for (relation,rows) in [(left,left_rows),(right,vec![lower;2048])]{model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec{id,query}],&registry).unwrap();
    let file=durable_test_dir("cont1143-fold-large");let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let stats=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let snap=runtime.snapshot().unwrap();let RuntimeMaterializationState::DeferredPhysicalObservation(v)=snap.materialization(id).unwrap()else{panic!("eager owner")};v.test_join_runs1126().unwrap()};
    let before=stats(&native);assert_eq!(before.1,1<<23);
    let snap=native.snapshot().unwrap();let rev=snap.revision_id();let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:right,removed:vec![],updated:vec![],created:vec![upper;2048]}]).unwrap();drop(snap);
    let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+10)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};
    let births=1u64<<23;
    assert_eq!(delta.product_mass1128(id,false),Some(births));assert_eq!(delta.product_mass1128(id,true),Some(0));let mut total=0;let mut ranges=0;
    assert!(delta.visit_product_ranges1128(id,false,|range|{assert!(range.is_structural1134());for rank in [0,range.mass()-1]{let coords=range.qualified_coordinate_at1133(rank).unwrap();assert_eq!(coords.len(),2);let row=range.row_at(rank).unwrap();assert!(row[0]==Value::Text("A".into())||row[0]==Value::Text("a".into()));assert_eq!(row[1],Value::Text("A".into()));}total+=range.mass();ranges+=1;}));assert_eq!(total,births);
    let mut weighted=Vec::new();delta.visit_weighted_rows(id,false,|mass,row|weighted.push((mass,row.clone())));assert_eq!(weighted,vec![(births/2,vec![Value::Text("a".into()),Value::Text("A".into())]),(births/2,vec![Value::Text("A".into()),Value::Text("A".into())])]);drop(delta);
    let after=stats(&native);assert_eq!(after.1,1<<24);assert!(after.2<2_000_000);drop(native);
    let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);drop(cold);std::fs::remove_dir_all(&file).unwrap();
    println!("CONT1143_FOLD_LARGE before={before:?} after={after:?} births={births} ranges={ranges}");
}

#[test]
fn cont1143_compound_exact_runtime(){
    use crate::SourceIssuedFiniteRelationEdit657;
    use kernel_schema::StructuralEquivalenceDef as E;
    use kernel_model::PayloadBox;
    let base=1_768_000u64;let (mut context,mut registry,left,right,eq)=two_relation_context();
    let text_eq=sid(base+90);let float_eq=sid(base+91);let historical_eq=sid(base+92);let kind=sid(base+93);
    let opt_eq=sid(base+94);let seq_eq=sid(base+95);let sum_eq=sid(base+96);let product_eq=sid(base+97);
    let a=sid(base+98);let b=sid(base+99);let float_tag=sid(base+100);let id_tag=sid(base+101);
    for (id,module) in [(text_eq,EquivalenceModule::TextExact),(float_eq,EquivalenceModule::F64Bitwise),(historical_eq,EquivalenceModule::HistoricalEntityIdExact(kind))]{context.environment.pin_module(id,registry.install_equivalence(module));}
    context.schema=Schema::new(context.schema.revision);
    for (id,def) in [(opt_eq,E::Option{inner:text_eq}),(seq_eq,E::Seq{element:opt_eq}),(sum_eq,E::Sum{variants:BTreeMap::from([(float_tag,float_eq),(id_tag,historical_eq)])}),(product_eq,E::Product{fields:BTreeMap::from([(a,seq_eq),(b,sum_eq)])})]{context.schema.define_structural_equivalence(id,def).unwrap();}
    let ty=TypeExpr::Product(BTreeMap::from([(a,TypeExpr::Seq(Box::new(TypeExpr::Option(Box::new(TypeExpr::Scalar(ScalarType::Text)))))),(b,TypeExpr::Sum(BTreeMap::from([(float_tag,TypeExpr::Scalar(ScalarType::F64)),(id_tag,TypeExpr::Scalar(ScalarType::HistoricalEntityId(kind)))])))]));
    for relation in [left,right]{context.schema.define_relation(RelationDef{id:relation,columns:vec![ty.clone(),TypeExpr::Scalar(ScalarType::I64)],semantics:RelationSemantics::Bag{column_equivalences:vec![product_eq,eq]}}).unwrap();}
    let row=|n:u64,payload:i64|{let text=if n==5{"a"}else{"A"};let options=Value::Seq(vec![Value::Option(None),Value::Option(Some(PayloadBox::new(Value::Text(text.into()))))].into());let variant=if n<=2||n==5{Value::Variant{tag:float_tag,value:PayloadBox::new(Value::F64Bits(if n==2{1u64<<63}else{0}))}}else{Value::Variant{tag:id_tag,value:PayloadBox::new(Value::HistoricalEntityId{entity_type:kind,id:EntityId::new((u128::from(n)<<96)|7)})}};vec![Value::Product([(a,options),(b,variant)].into_iter().collect()),Value::I64(payload)]};
    let scan=RelExpr::Scan;let join=|l,r|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:0,right_column:0,equivalence:product_eq};
    let queries=[join(scan(left),scan(right)),RelExpr::Union{left:Box::new(RelExpr::AntiJoin{left:Box::new(scan(left)),right:Box::new(scan(right)),left_column:0,right_column:0,equivalence:product_eq}),right:Box::new(RelExpr::Difference{left:Box::new(scan(left)),right:Box::new(scan(right))})},join(RelExpr::FilterEqConst{input:Box::new(scan(left)),column:0,value:row(1,0)[0].clone(),equivalence:product_eq},scan(right))];
    let ids=[MaterializationId::new(u128::from(base+1)),MaterializationId::new(u128::from(base+2)),MaterializationId::new(u128::from(base+3))];
    let specs=ids.iter().zip(&queries).map(|(&id,q)|RuntimeMaterializationSpec{id,query:q.clone()}).collect::<Vec<_>>();
    for query in &queries{query.typecheck(&context,&registry).unwrap();assert!(kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(query,&context).unwrap().payload_projection.unwrap().structural.is_some());}
    let wrong=RelExpr::FilterEqConst{input:Box::new(queries[0].clone()),column:0,value:Value::Seq(vec![Value::Bool(true)].into()),equivalence:product_eq};assert!(kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&wrong,&context).is_none());
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (relation,rows) in [(left,vec![row(1,1),row(2,2),row(3,3),row(4,4),row(5,5)]),(right,vec![row(1,1),row(3,7),row(5,5)])]{model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let expected=queries.each_ref().map(|q|q.evaluate(&model,&context,&registry).unwrap().into_rows());assert_eq!(expected.each_ref().map(Vec::len),[3,5,1]);
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let mut history=queries.each_ref().map(|q|cont1134_explicit_structural(q,bundle.physical_direct_root()).1);
    for i in 0..queries.len(){assert_eq!(history[i].iter().map(|r|r.1.clone()).collect::<Vec<_>>(),expected[i]);cont1133_assert_view(bundle.materialization(ids[i]).unwrap(),&history[i],&context,&registry);}
    let file=durable_test_dir("cont1143-compound");let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let head=native.snapshot().unwrap();let rev=head.revision_id();let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:right,removed:vec![],updated:vec![],created:vec![row(2,8),row(4,9)]}]).unwrap();drop(head);
    let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+10)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};
    let head=native.snapshot().unwrap();let read=PinnedDirectRelationRead::bind(head.physical_direct_root(),head.revision_id()).unwrap();
    for i in 0..queries.len(){let current=cont1134_explicit_structural(&queries[i],head.physical_direct_root()).1;assert_eq!(current.iter().map(|r|r.1.clone()).collect::<Vec<_>>(),queries[i].evaluate(&read,&context,&registry).unwrap().into_rows());let removed=cont1133_surplus(&history[i],&current);let inserted=cont1133_surplus(&current,&history[i]);for (negative,expected) in [(false,&inserted),(true,&removed)]{let mut seen=Vec::new();let present=delta.visit_product_ranges1128(ids[i],negative,|range|{for rank in 0..range.mass(){seen.push((range.qualified_coordinate_at1133(rank).unwrap(),range.row_at(rank).unwrap()));}});assert!(present||expected.is_empty());assert_eq!(&seen,expected);}for value in removed{let at=history[i].iter().position(|r|r.1==value.1).unwrap();history[i].remove(at);}history[i].extend(inserted);cont1133_assert_view(head.materialization(ids[i]).unwrap(),&history[i],&context,&registry);}
    drop(delta);drop(head);drop(native);
    let verify=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let head=runtime.snapshot().unwrap();for i in 0..queries.len(){cont1133_assert_view(head.materialization(ids[i]).unwrap(),&history[i],&context,&registry);}};
    let cold=cont1115_bootstrap_open(&file,0);verify(&cold);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,0);verify(&cold);drop(cold);std::fs::remove_dir_all(file).unwrap();
    println!("CONT1143_COMPOUND Product/Sum/Option/Seq exact FIFO recovery PASS");
}
