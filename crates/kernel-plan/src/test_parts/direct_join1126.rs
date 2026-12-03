fn cont1126_net_join_delta(old:&[kernel_query::Row],new:&[kernel_query::Row])->(Vec<kernel_query::Row>,Vec<kernel_query::Row>){
    fn one(a:&[kernel_query::Row],b:&[kernel_query::Row])->Vec<kernel_query::Row>{
        let mut used=vec![false;b.len()];a.iter().filter_map(|row|if let Some(i)=b.iter().enumerate().position(|(i,v)|!used[i]&&v==row){used[i]=true;None}else{Some(row.clone())}).collect()
    }
    (one(old,new),one(new,old))
}
fn cont1126_join_case(mode:u64,staged:bool,passthrough:bool,forced:Option<&std::path::Path>){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=1_626_000+mode*1000+u64::from(staged)*100+u64::from(passthrough)*10;
    let (mut context,registry,left,right,eq)=two_relation_context();let other=sid(base+80);let extra=sid(base+81);
    let def=|id|RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::I64)],semantics:RelationSemantics::Bag{column_equivalences:vec![eq]}};
    if passthrough{context.schema.define_relation(def(other)).unwrap();}
    let row=|n|vec![Value::I64(n)];
    let join=|a,b|RelExpr::JoinEq{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b)),left_column:0,right_column:0,equivalence:eq};
    let union=|a,b|RelExpr::Union{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b))};
    let queries=[join(left,right),join(left,left)];let ids=[MaterializationId::new(u128::from(base+1)),MaterializationId::new(u128::from(base+2))];
    let specs=ids.iter().zip(&queries).map(|(&id,query)|RuntimeMaterializationSpec{id,query:query.clone()}).collect::<Vec<_>>();
    let mut target=context.clone();
    let program=if passthrough{
        target.schema.revision=SchemaRevisionId::new(base+5);target.schema.define_relation(def(extra)).unwrap();
        kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],vec![kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:extra,transform:union(other,other)})])
    }else{
        target.schema=Schema::new(SchemaRevisionId::new(base+5));for relation in [left,right]{target.schema.define_relation_with_column_ids(context.schema.relation(relation).unwrap().clone(),vec![sid(base+6)]).unwrap();}
        kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],[(left,union(left,left)),(right,RelExpr::Scan(right))].into_iter().map(|(target_relation,transform)|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation,transform})).collect())
    };
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    let mut source=[(left,vec![row(7),row(8),row(7),row(9),row(8)]),(right,vec![row(8),row(7),row(8),row(7)])].to_vec();if passthrough{source.push((other,vec![row(100)]));}
    for (relation,rows) in source {model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let initial=queries.each_ref().map(|q|q.evaluate(&model,&context,&registry).unwrap().into_rows());
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let mut bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let image=bundle.durable_physical_checkpoint188().unwrap();
    let issued=bundle.durable_causal_checkpoint416(&image,&registry).unwrap().unwrap();
    for (&id,query) in ids.iter().zip(&queries) {
        let typed=issued.images.iter().find(|i|i.materialization==id).unwrap();assert!(typed.bytes.starts_with(b"CFJP1136"));
        let frontier=u64::from_le_bytes(typed.bytes[32..40].try_into().unwrap());
        let payload=&typed.bytes[72..typed.bytes.len()-32];
        let mut invalid_handle=payload.to_vec();invalid_handle[32..40].copy_from_slice(&u64::MAX.to_le_bytes());
        for (wrong_frontier,wrong_payload) in [(frontier-1,payload),(frontier+1,payload),(frontier,&payload[..payload.len()-1]),(frontier,invalid_handle.as_slice())] {
            let mut forged=issued.clone();
            *forged.images.iter_mut().find(|i|i.materialization==id).unwrap()=kernel_durability::DurableCausalCheckpoint416::encode_key_product1187(&image,id,query,wrong_frontier,wrong_payload).unwrap();
            assert!(forged.validate416(&image,&bundle.durable_materialization_specs()).is_ok());
            assert!(bundle.import_causal_checkpoint416(&forged,&image,&registry).is_err());
        }
    }
    bundle.import_causal_checkpoint416(&issued,&image,&registry).unwrap();
    let dir=durable_test_dir(&format!("cont1126-join-{mode}-{staged}-{passthrough}"));let file=forced.map(std::path::Path::to_path_buf).unwrap_or_else(||if mode==0{dir}else{dir.with_extension("cfmd")});
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let get=|head:&RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,relation:SemanticId,key:i64|{let leaf=head.physical_direct_root().relation(relation).unwrap();leaf.occurrence().iter_occurrence_handles_in_logical_order().find(|h|leaf.row(*h)==Some(row(key))).unwrap()};
    let edit=|head:&RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,relation,key,change:i64|SourceIssuedFiniteRelationEdit657{relation,removed:if change<0{vec![(get(head,relation,key),row(key))]}else{vec![]},updated:vec![],created:if change>0{vec![row(key)]}else{vec![]}};
    let commit=|native:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,edits:&[SourceIssuedFiniteRelationEdit657],tx:u64,ctx:&SemanticContext,expected:&mut [Vec<kernel_query::Row>;2]|{
        let snap=native.snapshot().unwrap();let rev=snap.revision_id();let source=PinnedDirectRelationRead::bind(snap.physical_direct_root(),rev).unwrap();let old=queries.each_ref().map(|q|q.evaluate(&source,ctx,&registry).unwrap().into_rows());
        let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),edits).unwrap();drop(snap);
        let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(tx)),&effect).unwrap() else{panic!("expected commit")};
        let RuntimePublicationEffect::Incremental(deltas)=receipt.publication else{panic!("expected native incremental")};
        let snap=native.snapshot().unwrap();let source=PinnedDirectRelationRead::bind(snap.physical_direct_root(),snap.revision_id()).unwrap();
        for i in 0..2{
            let new=queries[i].evaluate(&source,ctx,&registry).unwrap().into_rows();let (removed,inserted)=cont1126_net_join_delta(&old[i],&new);
            let mut actual=[Vec::new(),Vec::new()];
            for negative in [false,true]{let idx=usize::from(negative);let present=deltas.visit_weighted_rows(ids[i],negative,|mass,row|actual[idx].extend(std::iter::repeat_n(row.clone(),mass as usize)));if present{assert!(deltas.is_factorized(ids[i]));}else{assert!(removed.is_empty()&&inserted.is_empty());}}
            assert_eq!(actual[0],inserted);assert_eq!(actual[1],removed);
            for row in removed{let position=expected[i].iter().position(|r|*r==row).unwrap();expected[i].remove(position);}expected[i].extend(inserted);
            let view=snap.materialization(ids[i]).unwrap();assert_eq!(view.output_value(ctx,&registry).unwrap().rows(),expected[i]);let RuntimeMaterializationState::DeferredPhysicalObservation(v)=view else{panic!("product producer not selected")};let (runs,mass,_,_)=v.test_join_runs1126().unwrap();assert_eq!(mass,expected[i].len() as u64);assert!(runs as u64<=mass);
        }
    };
    let pinned=native.snapshot().unwrap();let mut expected=initial.clone();
    for i in 0..2{assert_eq!(pinned.materialization(ids[i]).unwrap().output_value(&context,&registry).unwrap().rows(),initial[i]);}
    let head=native.snapshot().unwrap();let edits=[edit(head.root(),right,7,1),edit(head.root(),left,8,-1)];drop(head);commit(&native,&edits,base+15,&context,&mut expected);
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+8)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+9)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let mut attempts=0;let mut final_target=None;let mut owners=[None,None];
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+20)),&context,&program,&complement,4,staged,|attempt,candidate|{
        attempts+=1;assert!(native.test_nonlinear_lease1107().unwrap().2);
        let source=PinnedDirectRelationRead::bind(candidate.target.physical_direct_root(),candidate.target.revision_id()).unwrap();let mut values=[Vec::new(),Vec::new()];
        for i in 0..2{let view=candidate.target.materialization(ids[i]).unwrap();let RuntimeMaterializationState::DeferredPhysicalObservation(v)=view else{panic!("target product producer not selected")};if !passthrough{if let Some(prior)=owners[i].replace(v.test_static_owner_identity1119()){assert_eq!(prior,v.test_static_owner_identity1119());}}
            let actual=view.output_value(&target,&registry).unwrap().into_rows();let oracle=if passthrough{expected[i].clone()}else{queries[i].evaluate(&source,&target,&registry).unwrap().into_rows()};assert_eq!(actual,oracle);assert_eq!(v.test_join_runs1126().unwrap().1,oracle.len() as u64);values[i]=actual;}
        final_target=Some(values);
        if attempt==2{return;}
        let head=native.snapshot().unwrap();let edits=if attempt==0{vec![edit(head.root(),right,8,-1),edit(head.root(),left,8,1)]}else{vec![edit(head.root(),left,9,1),edit(head.root(),right,9,1)]};
        let upper=|relation|head.physical_direct_root().relation(relation).unwrap().occurrence().occurrence_count()+edits.iter().filter(|edit|edit.relation==relation).map(|edit|edit.created.len()).sum::<usize>();
        let join_work=8*(6*upper(left)+upper(right));drop(head);
        let before=native.test_lease_remaining1098().unwrap();
        commit(&native,&edits,base+21+attempt as u64,&context,&mut expected);
        let after=native.test_lease_remaining1098().unwrap();assert_eq!(after.0,before.0-1);
        if !passthrough{assert!(before.3-after.3>=join_work);println!("CONT1126_JOIN_LEASE alias_census={join_work} reserved_work={}",before.3-after.3);}
    }).unwrap();assert_eq!(attempts,3);
    for i in 0..2{assert_eq!(pinned.materialization(ids[i]).unwrap().output_value(&context,&registry).unwrap().rows(),initial[i]);}drop(pinned);
    let mut expected=final_target.unwrap();let head=native.snapshot().unwrap();for i in 0..2{assert_eq!(head.materialization(ids[i]).unwrap().output_value(&target,&registry).unwrap().rows(),expected[i]);}
    let edits=[SourceIssuedFiniteRelationEdit657{relation:left,removed:vec![],updated:vec![(get(head.root(),left,7),row(7),row(8))],created:vec![]},edit(head.root(),right,7,-1)];drop(head);commit(&native,&edits,base+30,&target,&mut expected);
    let head=native.snapshot().unwrap();let edits=[edit(head.root(),left,8,-1),edit(head.root(),right,9,1)];drop(head);commit(&native,&edits,base+31,&target,&mut expected);
    drop(native);let cold=cont1115_bootstrap_open(&file,mode);
    let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,expected:&[Vec<kernel_query::Row>;2]|{let snap=rt.snapshot().unwrap();for i in 0..2{assert_eq!(snap.materialization(ids[i]).unwrap().output_value(&target,&registry).unwrap().rows(),expected[i]);}};
    verify(&cold,&expected);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);
    let cold=cont1115_bootstrap_open(&file,mode);verify(&cold,&expected);let head=cold.snapshot().unwrap();let edits=[edit(head.root(),left,7,1)];drop(head);commit(&cold,&edits,base+32,&target,&mut expected);verify(&cold,&expected);drop(cold);
    if mode==0{std::fs::remove_dir_all(&file).unwrap()}else{std::fs::remove_file(&file).unwrap()};
    println!("CONT1126_DIRECT_JOIN mode={mode} staged={staged} passthrough={passthrough} two_queries retry=2 cold=2 PASS");
}
#[test]
fn cont1126_join_transformed_migration(){for mode in 0..3{for staged in [false,true]{cont1126_join_case(mode,staged,false,None);}}}
#[test]
fn cont1126_join_passthrough_migration(){for mode in 0..3{for staged in [false,true]{cont1126_join_case(mode,staged,true,None);}}}

#[test]
fn cont1126_large_active_join(){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=1_626_900;
    let (context,registry,left,right,eq)=two_relation_context();
    let id=MaterializationId::new(u128::from(base+1));
    let query=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(left)),right:Box::new(RelExpr::Scan(right)),left_column:0,right_column:0,equivalence:eq};
    let row=|n|vec![Value::I64(n)];
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for relation in [left,right]{let rows=(0..4096).map(|i|row(i%2)).collect::<Vec<_>>();model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec{id,query}],&registry).unwrap();
    let file=durable_test_dir("cont1126-large-active");
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let stats=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let snap=runtime.snapshot().unwrap();let RuntimeMaterializationState::DeferredPhysicalObservation(v)=snap.materialization(id).unwrap() else{panic!("eager join owner");};v.test_join_runs1126().unwrap()};
    let before=stats(&native);assert_eq!((before.0,before.1,before.2),(4096,8_388_608,262_312));
    let commit=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,tx:u64,remove:bool|{
        let snap=runtime.snapshot().unwrap();let rev=snap.revision_id();let leaf=snap.physical_direct_root().relation(right).unwrap();let handle=leaf.occurrence().iter_occurrence_handles_in_logical_order().find(|h|leaf.row(*h)==Some(row(0))).unwrap();
        let effect=runtime.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:right,removed:if remove{vec![(handle,row(0))]}else{vec![]},updated:vec![],created:if remove{vec![]}else{vec![row(0)]}}]).unwrap();drop(snap);
        let DurableRuntimeCommitOutcome::Committed(receipt)=runtime.commit_source_issued_finite655(ClientTransactionId::new(u128::from(tx)),&effect).unwrap() else{panic!("commit");};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental");};
        let mut mass=0;let mut support=0;assert!(delta.visit_weighted_rows(id,remove,|count,r|{assert_eq!(r,&vec![Value::I64(0),Value::I64(0)]);mass+=count;support+=1;}));assert!(delta.is_factorized(id));assert_eq!(mass,2048);assert!(support<=2048);println!("CONT1126_ACTIVE_DELTA remove={remove} mass={mass} support={support}");
    };
    commit(&native,base+10,false);let after=stats(&native);assert_eq!(after.1,8_390_656);assert!(after.2<400_000);drop(native);
    let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);
    let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);commit(&cold,base+11,true);let final_stats=stats(&cold);assert_eq!(final_stats.1,before.1);drop(cold);std::fs::remove_dir_all(&file).unwrap();
    println!("CONT1126_ACTIVE_JOIN before={before:?} after={after:?} final={final_stats:?}");
}

#[test]
#[cfg(target_os="linux")]
fn cont1126_join_crash_worker(){
    let Some(file)=std::env::var_os("CFMD_JOIN_WORKER1126") else{return;};
    let mode=std::env::var("CFMD_JOIN_MODE1126").unwrap().parse().unwrap();
    cont1126_join_case(mode,true,false,Some(std::path::Path::new(&file)));
    panic!("Join worker missed crash boundary");
}
#[test]
#[cfg(target_os="linux")]
fn cont1126_join_crash_matrix(){
    for mode in 0..3u64 {for point in ["extent_reserved","extent_staged","before_prepare","after_prepare","after_commit"] {
        let base=1_626_000+mode*1000+100;
        let dir=durable_test_dir(&format!("cont1126-crash-{mode}-{point}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};let marker=dir.with_extension("join-marker1126");
        let mut child=std::process::Command::new(std::env::current_exe().unwrap()).arg("--exact").arg("tests::cont1126_join_crash_worker").arg("--nocapture")
            .env("CFMD_JOIN_WORKER1126",&file).env("CFMD_JOIN_MODE1126",mode.to_string()).env("CFMD_NATIVE_MIGRATION_FAULT630",point).env("CFMD_NATIVE_MIGRATION_FAULT_ATTEMPT1107","2").env("CFMD_NATIVE_MIGRATION_MARKER630",&marker).spawn().unwrap();
        let until=std::time::Instant::now()+std::time::Duration::from_secs(30);
        while !marker.is_file(){if let Some(status)=child.try_wait().unwrap(){panic!("Join child exited before {mode}/{point}: {status}");}if std::time::Instant::now()>=until{child.kill().unwrap();child.wait().unwrap();panic!("Join killpoint timeout {mode}/{point}");}std::thread::sleep(std::time::Duration::from_millis(5));}
        child.kill().unwrap();child.wait().unwrap();std::fs::remove_file(marker).unwrap();
        let migrated=point=="after_commit";let cold=cont1115_bootstrap_open(&file,mode);let head=cold.snapshot().unwrap();let context=head.source_semantic_context460();
        assert_eq!(head.revision_id(),RevisionId::new(base+3+u64::from(migrated)));assert_eq!(context.schema.revision,SchemaRevisionId::new(if migrated{base+5}else{200}));
        let (source_context,registry,left,right,eq)=two_relation_context();let row=|n|vec![Value::I64(n)];
        let queries=[right,left].map(|r|RelExpr::JoinEq{left:Box::new(RelExpr::Scan(left)),right:Box::new(RelExpr::Scan(r)),left_column:0,right_column:0,equivalence:eq});
        let states=[(vec![7,8,7,9,8],vec![8,7,8,7]),(vec![7,7,9,8],vec![8,7,8,7,7]),(vec![7,7,9,8,8],vec![7,8,7,7]),(vec![7,7,9,8,8,9],vec![7,8,7,7,9])];
        for (i,q) in queries.iter().enumerate(){let mut expected=Vec::new();let mut old=Vec::new();for (l,r) in &states{let mut model=kernel_model::FiniteModel::default();model.relations.insert(left,l.iter().copied().map(row).collect());model.relations.insert(right,r.iter().copied().map(row).collect());let new=q.evaluate(&model,&source_context,&registry).unwrap().into_rows();let (removed,inserted)=cont1126_net_join_delta(&old,&new);for value in removed{let pos=expected.iter().position(|v|*v==value).unwrap();expected.remove(pos);}expected.extend(inserted);old=new;}
            if migrated{let mut model=kernel_model::FiniteModel::default();let (l,r)=states.last().unwrap();model.relations.insert(left,l.iter().chain(l).copied().map(row).collect());model.relations.insert(right,r.iter().copied().map(row).collect());expected=q.evaluate(&model,context,cold.semantic_registry()).unwrap().into_rows();}
            let id=MaterializationId::new(u128::from(base+1+i as u64));assert_eq!(head.materialization(id).unwrap().output_value(context,cold.semantic_registry()).unwrap().rows(),expected,"{mode}/{point}/{i}");}
        assert!(head.root().violation_state().is_zero());drop(head);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap()}else{std::fs::remove_file(&file).unwrap()};println!("CONT1126_JOIN_CRASH mode={mode} point={point} PASS");
    }}
}

#[test]
fn cont1167_verified_replay_large_publish() {
    use crate::SourceIssuedFiniteRelationEdit657;
    for mode in 0..3u64 {
        let base = 1_667_000 + mode * 100;
        let (context, registry, left, right, eq) = two_relation_context();
        let id = MaterializationId::new(u128::from(base + 1));
        let query = RelExpr::JoinEq { left: Box::new(RelExpr::Scan(left)), right: Box::new(RelExpr::Scan(right)), left_column: 0, right_column: 0, equivalence: eq };
        let row = |n| vec![Value::I64(n)];
        let mut model = kernel_model::FiniteModel::default();
        let mut physical = PhysicalStore::default();
        let mut layouts = BTreeMap::new();
        for relation in [left, right] {
            let rows = (0..4096).map(|i| row(i % 2)).collect::<Vec<_>>();
            model.relations.insert(relation, rows.clone());
            physical.install(relation, LayoutBinding::RECOVERY_ROW_STORE, NativeRelation::row_store(rows)).unwrap();
            layouts.insert(relation, LayoutBinding::RECOVERY_ROW_STORE);
        }
        let revision = kernel_revision::Revision::build(RevisionId::new(base), &context, &registry, kernel_model::DatabaseState { model, ..Default::default() }).unwrap();
        let bundle = RuntimeRevisionBundle::build(revision, physical, layouts, &[RuntimeMaterializationSpec { id, query }], &registry).unwrap();
        let dir = durable_test_dir(&format!("cont1167-large-publish-{mode}"));
        let path = if mode == 0 { dir.clone() } else { dir.with_extension("cfmd") };
        let storage = RuntimeStorageOptions::new(if mode == 0 { RuntimeDurabilityBackend::Directory } else { RuntimeDurabilityBackend::SingleFile }).with_encryption(cont1115_bootstrap_encryption(mode));
        let full = DurableRuntime::create_with_storage_options(bundle, &path, &registry, &storage).unwrap();
        full.checkpoint().unwrap();
        let native = full.into_rowless_authority().unwrap();
        let stats = |runtime: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>| {
            let snap = runtime.snapshot().unwrap();
            let RuntimeMaterializationState::DeferredPhysicalObservation(v) = snap.materialization(id).unwrap() else { panic!("eager join owner"); };
            let coords = [left, right].map(|rel| {
                let leaf = snap.physical_direct_root().relation(rel).unwrap();
                leaf.occurrence().iter_occurrence_handles_in_logical_order().map(|h| (h, leaf.row(h).unwrap())).collect::<Vec<_>>()
            });
            (snap.revision_id(), v.test_join_runs1126().unwrap(), coords)
        };
        let before = stats(&native);
        assert_eq!(before.1.1, 8_388_608);
        let effect = native.issue_source_issued_finite_effect657(before.0, RevisionId::new(base+1), &[SourceIssuedFiniteRelationEdit657 { relation: right, removed: vec![], updated: vec![], created: vec![row(0)] }]).unwrap();
        assert!(matches!(native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+10)), &effect).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
        let after = stats(&native);
        assert_eq!(after.1.1, 8_390_656);
        assert_eq!(after.2[0], before.2[0]);
        assert_eq!(&after.2[1][..4096], before.2[1].as_slice());
        let started = std::time::Instant::now();
        assert!(native.test_release_causal_history_replayed_h0004().unwrap().is_some());
        let ms = started.elapsed().as_secs_f64() * 1000.0;
        assert_eq!(stats(&native), after);
        native.compact_obsolete_generations_rowless456().unwrap();
        drop(native);
        let cold = cont1115_bootstrap_open(&path, mode);
        assert_eq!(stats(&cold), after);
        drop(cold);
        let (store, scan) = parallel_history_h0001_store(&path, mode);
        assert_eq!(scan.base_revision(), after.0);
        assert!(scan.committed().is_empty());
        drop(store);
        if mode == 0 { std::fs::remove_dir_all(&path).unwrap(); } else { std::fs::remove_file(&path).unwrap(); }
        println!("CONT1167_N4096 mode={mode} mass={} cut_ms={ms:.3} exact_B1=8193 PASS", after.1.1);
    }
}
