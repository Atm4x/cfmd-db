fn cont1134_structural_queries(left:SemanticId,right:SemanticId,eq:SemanticId)->[RelExpr;2]{
    let union=|l,r|RelExpr::Union{left:Box::new(l),right:Box::new(r)};
    let join=|l,r,lc,rc|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:eq};
    let scan=RelExpr::Scan;
    let project=|input,columns|RelExpr::Project{input:Box::new(input),columns};
    let product=||project(join(scan(left),scan(right),1,1),vec![0,2]);
    [union(product(),scan(left)),project(join(scan(right),union(product(),project(scan(left),vec![1,0])),1,1),vec![0,2,3])]
}
// The oracle traverses the original expression directly. Leaf ordinals are
// assigned before evaluation, including leaves in an empty/unselected arm.
fn cont1134_explicit_structural(query:&RelExpr,root:&crate::DirectRelationSetRoot)->(usize,Vec<QualifiedProductCoordinate1133>){
    cont1143_explicit_structural(query,root,None)
}
fn cont1143_explicit_structural(query:&RelExpr,root:&crate::DirectRelationSetRoot,fold:Option<SemanticId>)->(usize,Vec<QualifiedProductCoordinate1133>){
    fn walk(query:&RelExpr,root:&crate::DirectRelationSetRoot,leaf:&mut usize,fold:Option<SemanticId>)->Vec<QualifiedProductCoordinate1133>{
        let equal=|eq:&SemanticId,a:&Value,b:&Value|if fold==Some(*eq){match (a,b){(Value::Text(a),Value::Text(b))=>a.as_str().eq_ignore_ascii_case(b.as_str()),_=>panic!("wrong fold domain")}}else{a==b};
        match query{
            RelExpr::Scan(id)=>{let i=*leaf;*leaf+=1;let r=root.relation(*id).unwrap();r.occurrence().iter_occurrence_handles_in_logical_order().map(|h|(vec![(i,h)],r.row(h).unwrap().clone())).collect()}
            RelExpr::Project{input,columns}=>walk(input,root,leaf,fold).into_iter().map(|(c,r)|(c,columns.iter().map(|&i|r[i].clone()).collect())).collect(),
            RelExpr::Union{left,right}=>{let mut rows=walk(left,root,leaf,fold);rows.extend(walk(right,root,leaf,fold));rows}
            RelExpr::JoinEq{left,right,left_column,right_column,equivalence}=>{let l=walk(left,root,leaf,fold);let r=walk(right,root,leaf,fold);let mut out=Vec::new();for (lc,lr) in l{for (rc,rr) in &r{if equal(equivalence,&lr[*left_column],&rr[*right_column]){let mut coords=lc.clone();coords.extend_from_slice(rc);let mut row=lr.clone();row.extend_from_slice(rr);out.push((coords,row));}}}out}
            RelExpr::Difference{left,right}=>{let l=walk(left,root,leaf,fold);let r=walk(right,root,leaf,fold);cont1133_surplus(&l,&r)}
            RelExpr::AntiJoin{left,right,left_column,right_column,equivalence}=>{let mut l=walk(left,root,leaf,fold);let r=walk(right,root,leaf,fold);l.retain(|(_,lr)|!r.iter().any(|(_,rr)|equal(equivalence,&lr[*left_column],&rr[*right_column])));l}
            RelExpr::FilterEqColumns{input,left_column,right_column,equivalence}=>{let mut rows=walk(input,root,leaf,fold);rows.retain(|(_,r)|equal(equivalence,&r[*left_column],&r[*right_column]));rows}
            RelExpr::FilterEqConst{input,column,value,equivalence}=>{let mut rows=walk(input,root,leaf,fold);rows.retain(|(_,r)|equal(equivalence,&r[*column],value));rows}
            RelExpr::FilterOrderConst{input,column,value,comparison,..}=>{let mut rows=walk(input,root,leaf,fold);rows.retain(|(_,r)|{let order=match (&r[*column],value){(Value::I64(a),Value::I64(b))=>a.cmp(b),(Value::Bool(a),Value::Bool(b))=>a.cmp(b),(Value::Unit,Value::Unit)=>std::cmp::Ordering::Equal,(Value::Text(a),Value::Text(b))=>a.cmp(b),(Value::F64Bits(a),Value::F64Bits(b))=>f64::from_bits(*a).total_cmp(&f64::from_bits(*b)),_=>panic!("unsupported oracle order")};use kernel_query::OrderComparison::*;match comparison{Less=>order.is_lt(),LessOrEqual=>order.is_le(),Greater=>order.is_gt(),GreaterOrEqual=>order.is_ge()}});rows}
            _=>panic!("outside oracle scope"),
        }
    }
    let mut leaf=0;let rows=walk(query,root,&mut leaf,fold);(leaf,rows)
}
fn cont1134_structural_case(mode:u64,staged:bool,passthrough:bool,forced:Option<&std::path::Path>){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=1_684_000u64+mode*1000+u64::from(staged)*100+u64::from(passthrough)*10;
    let (mut context,registry,left,right,eq)=two_relation_context();
    let def=|id|RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::I64);2],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;2]}};
    context.schema=Schema::new(context.schema.revision);for relation in [left,right]{context.schema.define_relation(def(relation)).unwrap();}
    let queries=cont1134_structural_queries(left,right,eq);
    let ids=[MaterializationId::new(u128::from(base+1)),MaterializationId::new(u128::from(base+2))];
    let specs=ids.iter().zip(&queries).map(|(&id,q)|RuntimeMaterializationSpec{id,query:q.clone()}).collect::<Vec<_>>();
    for (i,q) in queries.iter().enumerate(){q.typecheck(&context,&registry).unwrap();let p=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(q,&context).unwrap();assert!(p.payload_projection.unwrap().structural.is_some());assert_eq!(p.aliases.len(),if i==0{3}else{4});}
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
    println!("CONT1134_STRUCTURAL_RUNTIME mode={mode} staged={staged} passthrough={passthrough} PASS");
}
#[test]
fn cont1134_structural_passthrough(){for mode in 0..3{for staged in [false,true]{cont1134_structural_case(mode,staged,true,None);}}}
#[test]
fn cont1134_structural_transformed(){for mode in 0..3{for staged in [false,true]{cont1134_structural_case(mode,staged,false,None);}}}
#[test]
fn cont1134_structural_large_runtime(){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=1_685_900u64;let (mut context,registry,left,right,eq)=two_relation_context();
    context.schema=Schema::new(context.schema.revision);for relation in [left,right]{context.schema.define_relation(RelationDef{id:relation,columns:vec![TypeExpr::Scalar(ScalarType::I64);2],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;2]}}).unwrap();}
    let scan=RelExpr::Scan;let project=|input,columns|RelExpr::Project{input:Box::new(input),columns};let join=|l,r|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:1,right_column:1,equivalence:eq};
    let choice=RelExpr::Union{left:Box::new(project(join(scan(left),scan(right)),vec![0,1])),right:Box::new(scan(left))};
    let query=project(join(scan(right),choice),vec![0,2]);let id=MaterializationId::new(u128::from(base+1));let row=vec![Value::I64(7),Value::I64(0)];
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (relation,n) in [(left,4096),(right,2048)]{let rows=vec![row.clone();n];model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec{id,query}],&registry).unwrap();
    let file=durable_test_dir("cont1134-large-structural-product");let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let stats=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let snap=runtime.snapshot().unwrap();let RuntimeMaterializationState::DeferredPhysicalObservation(v)=snap.materialization(id).unwrap()else{panic!("eager owner")};v.test_join_runs1126().unwrap()};
    let before=stats(&native);let expected=|n:u64|n*4096*(n+1);assert_eq!(before.1,expected(2048));
    let snap=native.snapshot().unwrap();let rev=snap.revision_id();let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:right,removed:vec![],updated:vec![],created:vec![row;2048]}]).unwrap();drop(snap);
    let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+10)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};
    let births=expected(4096)-expected(2048);assert_eq!(delta.product_mass1128(id,false),Some(births));assert_eq!(delta.product_mass1128(id,true),Some(0));let mut ranges=0;let mut total=0;
    assert!(delta.visit_product_ranges1128(id,false,|range|{assert!(range.is_structural1134());if ranges==0||ranges==3071{let first=range.qualified_coordinate_at1133(0).unwrap();let last=range.qualified_coordinate_at1133(range.mass()-1).unwrap();assert_eq!(first[0].0,0);assert_eq!(last[0].0,0);assert!([2,3].contains(&first.len()));assert!([2,3].contains(&last.len()));assert_eq!(range.row_at(0).unwrap(),vec![Value::I64(7);2]);assert!(range.row_at(range.mass()).is_none());}total+=range.mass();ranges+=1;}));assert_eq!(total,births);assert!(ranges<=4096);
    let mut weighted=Vec::new();delta.visit_weighted_rows(id,false,|m,r|weighted.push((m,r.clone())));assert_eq!(weighted,vec![(births,vec![Value::I64(7);2])]);drop(delta);
    let after=stats(&native);assert_eq!(after.1,expected(4096));assert!(after.2<2_000_000);drop(native);
    let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);drop(cold);std::fs::remove_dir_all(&file).unwrap();
    println!("CONT1134_STRUCTURAL_LARGE before={before:?} after={after:?} births={births} ranges={ranges}");
}
#[test]
#[cfg(target_os="linux")]
fn cont1134_structural_crash_worker(){
    let Some(file)=std::env::var_os("CFMD_STRUCTURAL_WORKER1134")else{return;};let mode=std::env::var("CFMD_PRODUCT_MODE1127").unwrap().parse().unwrap();cont1134_structural_case(mode,true,false,Some(std::path::Path::new(&file)));panic!("Union crash worker missed boundary");
}
#[test]
#[cfg(target_os="linux")]
fn cont1134_structural_crash_matrix(){
    for mode in 0..3u64{for point in ["extent_reserved","extent_staged","before_prepare","after_prepare","after_commit"]{
        let base=1_684_000u64+mode*1000+100;let dir=durable_test_dir(&format!("cont1134-structural-crash-{mode}-{point}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};let marker=dir.with_extension("union-marker1133");
        let mut child=std::process::Command::new(std::env::current_exe().unwrap()).arg("--exact").arg("tests::cont1134_structural_crash_worker").arg("--nocapture").env("CFMD_STRUCTURAL_WORKER1134",&file).env("CFMD_PRODUCT_MODE1127",mode.to_string()).env("CFMD_NATIVE_MIGRATION_FAULT630",point).env("CFMD_NATIVE_MIGRATION_FAULT_ATTEMPT1107","2").env("CFMD_NATIVE_MIGRATION_MARKER630",&marker).spawn().unwrap();
        let until=std::time::Instant::now()+std::time::Duration::from_secs(30);while !marker.is_file(){if let Some(status)=child.try_wait().unwrap(){panic!("Union child exited before {mode}/{point}: {status}");}if std::time::Instant::now()>=until{child.kill().unwrap();child.wait().unwrap();panic!("Union killpoint timeout {mode}/{point}");}std::thread::sleep(std::time::Duration::from_millis(5));}
        child.kill().unwrap();child.wait().unwrap();std::fs::remove_file(marker).unwrap();
        let migrated=point=="after_commit";let cold=cont1115_bootstrap_open(&file,mode);let head=cold.snapshot().unwrap();let context=head.source_semantic_context460();assert_eq!(head.revision_id(),RevisionId::new(base+3+u64::from(migrated)));assert_eq!(context.schema.revision,SchemaRevisionId::new(if migrated{base+5}else{200}));
        let (mut source_context,registry,left,right,eq)=two_relation_context();source_context.schema=Schema::new(source_context.schema.revision);for relation in [left,right]{source_context.schema.define_relation(RelationDef{id:relation,columns:vec![TypeExpr::Scalar(ScalarType::I64);2],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;2]}}).unwrap();}
        let row=|a,b|vec![Value::I64(a),Value::I64(b)];let mut l=vec![row(1,1),row(2,1),row(1,2),row(2,1)];let mut r=vec![row(2,1),row(1,2),row(3,2),row(1,1)];let mut states=vec![(l.clone(),r.clone())];l.remove(1);r.push(row(2,1));states.push((l.clone(),r.clone()));r.remove(1);l.push(row(1,2));states.push((l.clone(),r.clone()));l.remove(0);r.push(row(1,1));states.push((l.clone(),r.clone()));
        for (i,q) in cont1134_structural_queries(left,right,eq).iter().enumerate(){let id=MaterializationId::new(u128::from(base+1+i as u64));let mut expected=Vec::new();let mut old=Vec::new();for (l,r) in &states{let mut model=kernel_model::FiniteModel::default();model.relations.insert(left,l.clone());model.relations.insert(right,r.clone());let new=q.evaluate(&model,&source_context,&registry).unwrap().into_rows();let (removed,inserted)=cont1126_net_join_delta(&old,&new);for value in removed{let pos=expected.iter().position(|v|*v==value).unwrap();expected.remove(pos);}expected.extend(inserted);old=new;}
            if migrated{let coords=cont1134_explicit_structural(q,head.physical_direct_root()).1;cont1133_assert_view(head.materialization(id).unwrap(),&coords,context,cold.semantic_registry());let mut model=kernel_model::FiniteModel::default();model.relations.insert(left,l.iter().chain(&l).cloned().collect());model.relations.insert(right,r.clone());expected=q.evaluate(&model,context,cold.semantic_registry()).unwrap().into_rows();}
            assert_eq!(head.materialization(id).unwrap().output_value(context,cold.semantic_registry()).unwrap().rows(),expected,"{mode}/{point}/{i}");
        }
        assert!(head.root().violation_state().is_zero());drop(head);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap()}else{std::fs::remove_file(&file).unwrap()};println!("CONT1134_STRUCTURAL_CRASH mode={mode} point={point} PASS");
    }}
}
