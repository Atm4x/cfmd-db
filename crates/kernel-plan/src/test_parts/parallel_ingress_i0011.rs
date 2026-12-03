fn ingress_i0011_catalog_case(mode: u64, staged: bool, transformed: bool, baseline: bool, population: usize) {
    use kernel_query::{Expr, ExactQuery};
    let base = 2_112_000 + mode * 100 + u64::from(staged) * 10 + u64::from(transformed) * 1000;
    let (mut context, registry, left, right, eq) = two_relation_context();
    let (kind, sub, unknown, field, renamed) = (sid(base+1), sid(base+2), sid(base+3), sid(base+4), sid(base+5));
    let first_entity = EntityId::new(u128::from(base+6));
    let entity = EntityId::new(first_entity.raw()+(population-1) as u128*10000);
    let independent = sid(base+12);
    let residual = sid(base+13);
    context.schema.include(sub, kind).unwrap();
    context.schema.define_field(FieldDef { id: field, owner: sub, value: TypeExpr::Scalar(ScalarType::I64) }).unwrap();
    let mut target = context.clone();
    target.schema = Schema::new(SchemaRevisionId::new(base+1));
    target.schema.include(sub, kind).unwrap();
    let target_field = if transformed { renamed } else { field };
    target.schema.define_field(FieldDef { id: target_field, owner: sub, value: TypeExpr::Scalar(ScalarType::I64) }).unwrap();
    for (i, rel) in [left,right].into_iter().enumerate() {
        target.schema.define_relation_with_column_ids(context.schema.relation(rel).unwrap().clone(), vec![sid(base+7+i as u64)]).unwrap();
    }
    let program = kernel_transport::SchemaMigrationProgram::new(target.clone(), if transformed { vec![kernel_transport::MigrationFieldRewrite {
        source_fields: vec![field], target_field, transform: ExactQuery::new(Expr::ProductField{input:Box::new(Expr::Input),field}),
    }] } else {vec![]}, vec![
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:left,transform:RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(left)),column:0,value:Value::I64(7),equivalence:eq}}),
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:right,transform:RelExpr::Union{left:Box::new(RelExpr::Scan(right)),right:Box::new(RelExpr::Scan(right))}}),
    ]);
    assert_eq!(program.verify(&context,&registry).unwrap().preserves_field_coordinates1119(), !transformed);
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+9)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+10)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let materialization=kernel_types::MaterializationId::new(u128::from(base+11));
    let join=|a,b| RelExpr::JoinEq{left:Box::new(a),right:Box::new(b),left_column:0,right_column:0,equivalence:eq};
    let specs=[RuntimeMaterializationSpec{id:materialization,query:RelExpr::Group{input:Box::new(join(join(RelExpr::Scan(left),RelExpr::Scan(right)),RelExpr::Scan(right))),group_columns:vec![],group_equivalences:vec![],aggregate:AggregateSpec::Count{result_equivalence:eq}}}];
    let mut state=kernel_model::DatabaseState::default();
    for i in 0..population {
        let e=EntityId::new(first_entity.raw()+i as u128*10000);state.lifecycle.entities.insert(e);state.lifecycle.roots.insert(e);state.model.carriers.entry(kind).or_default().insert(e);
    }
    let row=|n|vec![Value::I64(n)];let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for rel in [left,right]{let rows=vec![row(7),row(8)];state.model.relations.insert(rel,rows.clone());physical.install(rel,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(rel,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,state).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let dir=durable_test_dir(&format!("ingress-i0011-{mode}-{staged}-{transformed}-{baseline}-{population}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();let initial=native.snapshot().unwrap();
    let verify=|bundle:&RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,step:usize,migrated:bool| {
        let sem=bundle.rowless_revision();let view=sem.non_relation_view();
        let unknown_present=matches!(step,1|3|5|6|9|10);let member=matches!(step,3|5);let sub_present=matches!(step,3|5|6|9|10);
        assert_eq!(view.carriers.get(&unknown).map(|s|s.len()),unknown_present.then_some(usize::from(member)),"unknown key step={step}");
        assert_eq!(view.carriers.get(&sub).map(|s|s.len()),sub_present.then_some(usize::from(member)),"sub key step={step}");
        assert_eq!(view.carriers.get(&independent).map(|s|s.len()),(step>=8).then_some(0));
        assert_eq!(view.carriers.get(&residual).map(|s|s.len()),(step>=10).then_some(0));
        assert_eq!(view.carriers.len(),1+usize::from(unknown_present)+usize::from(sub_present)+usize::from(step>=8)+usize::from(step>=10));
        assert_eq!(view.carriers.get(&kind).unwrap().len(),population);
        assert_eq!(view.lifecycle.entities.len(),population);assert_eq!(view.lifecycle.roots.len(),population);
        assert_eq!(view.fields.len(),usize::from(member));assert_eq!(view.fields.get(&(if migrated{target_field}else{field},entity)),member.then_some(&Value::I64(9)));
        assert!(sem.dense_type_extents().contains(entity,kind));assert_eq!(sem.dense_type_extents().contains(entity,sub),member);assert_eq!(sem.dense_type_extents().contains(entity,unknown),member);
        let reader=PinnedDirectRelationRead::bind(bundle.physical_direct_root(),bundle.revision_id()).unwrap();
        let rebuilt=kernel_revision::RowlessRevisionCandidate::build_checkpoint_from_admitted_source(sem.id(),sem.semantic_context(),&registry,sem.clone_non_relation_state(),&reader).unwrap();
        assert!(sem.dense_type_extents().equivalent_memberships1052(rebuilt.dense_type_extents()),"extent keys/values step={step} migrated={migrated}");
        assert!(bundle.violation_state().is_zero());
        let mut l=if migrated{vec![row(7)]}else{vec![row(7),row(8)]};if step>=5{l.push(row(7));}let r=if migrated{vec![row(7),row(8),row(7),row(8)]}else{vec![row(7),row(8)]};
        for (rel,rows) in [(left,&l),(right,&r)]{let actual=bundle.physical_direct_root().relation(rel).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>();assert_eq!(&actual,rows);}
        let count=l.iter().map(|x|r.iter().filter(|y|*y==x).count().pow(2)).sum::<usize>() as i64;
        assert_eq!(bundle.materialization(materialization).unwrap().output_value(if migrated{&target}else{&context},&registry).unwrap().rows(),&[row(count)]);
    };
    let first_creation=std::cell::Cell::new(None);
    let last_removal=std::cell::Cell::new(None);
    let formation8=std::cell::RefCell::new(None::<RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>>);
    let formation1=std::cell::RefCell::new(None::<RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>>);
    let commit=|step:usize| {
        let head=native.snapshot().unwrap();let rev=head.revision_id();assert_eq!(native.test_lease_building_i0005(),Some(!staged && step==1));let before=native.test_lease_remaining1098().expect("positive lease");let tx=ClientTransactionId::new(u128::from(base+20+step as u64));
        if step==10 {
            let pinned=formation8.borrow();let formation=pinned.as_ref().unwrap();
            let mut next=formation.root().rowless_revision().clone_non_relation_state();next.non_relation_mut().carriers.entry(residual).or_default();
            let delta=DurableModelDelta::between_nonrelation(formation.root().rowless_revision().non_relation_view(),next.view());
            let req=crate::RowlessMixedRevisionTransitionRequest465{source_revision:formation.revision_id(),source_semantic_revision:context.revision(),target_revision:RevisionId::new(formation.revision_id().raw()+1),mutations:&[],model_delta:&delta,client_guard_digest:None,guard_observation:None,relational_observations:&[],source_handle_transport:Some(crate::runtime_impl::SourceHandleTransport508{formation,coordinates:&[]})};
            assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&req).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
            let after=native.test_lease_remaining1098().expect("residual retains lease");assert_eq!(after.0,before.0-1);
            assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&req).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(native.test_lease_remaining1098(),Some(after));
            let pinned=formation1.borrow();let formation=pinned.as_ref().unwrap();
            let mut next=formation.root().rowless_revision().clone_non_relation_state();next.non_relation_mut().carriers.remove(&unknown);
            let delta=DurableModelDelta::between_nonrelation(formation.root().rowless_revision().non_relation_view(),next.view());
            let req=crate::RowlessMixedRevisionTransitionRequest465{source_revision:formation.revision_id(),source_semantic_revision:context.revision(),target_revision:RevisionId::new(formation.revision_id().raw()+1),mutations:&[],model_delta:&delta,client_guard_digest:None,guard_observation:None,relational_observations:&[],source_handle_transport:Some(crate::runtime_impl::SourceHandleTransport508{formation,coordinates:&[]})};
            assert!(matches!(native.commit_mixed_revision_source_issued465(ClientTransactionId::new(u128::from(base+38)),&req),Err(DurableRuntimeCommitError::GuardDependencyConflict(_))));
            assert_eq!(native.test_lease_remaining1098(),Some(after));assert_eq!(native.snapshot().unwrap().revision_id(),RevisionId::new(rev.raw()+1));
            println!("I0011 stale residual catalog and ABA PASS mode={mode} staged={staged} transformed={transformed}");
        }else if step==9 {
            let (id,original_rev)=last_removal.get().unwrap();
            assert!(matches!(native.commit_source_historical_mixed_inverse676(tx,id,original_rev,0).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
            let after=native.test_lease_remaining1098().expect("historical inverse retains lease");assert_eq!(after.0,before.0-1);
            assert!(matches!(native.commit_source_historical_mixed_inverse676(tx,id,original_rev,0).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(native.test_lease_remaining1098(),Some(after));
            // The first key birth has intervening structural changes, even
            // though the key is again present and empty. No endpoint-only ABA.
            let (first_id,first_rev)=first_creation.get().unwrap();let rejected=ClientTransactionId::new(u128::from(base+39));
            assert!(native.commit_source_historical_mixed_inverse676(rejected,first_id,first_rev,0).is_err());
            assert_eq!(native.test_lease_remaining1098(),Some(after));assert_eq!(native.snapshot().unwrap().revision_id(),RevisionId::new(rev.raw()+1));
            println!("I0011 historical presence inverse and ABA conflict PASS mode={mode} staged={staged} transformed={transformed}");
        }else if matches!(step,2|4) {
            let (id,rev)=native.source_head_model_inverse671().unwrap().unwrap();
            assert!(matches!(native.commit_source_head_model_inverse671(tx,id,rev).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
            let after=native.test_lease_remaining1098().expect("inverse retains lease");assert_eq!(after.0,before.0-1);
            assert!(matches!(native.commit_source_head_model_inverse671(tx,id,rev).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(native.test_lease_remaining1098(),Some(after));
        }else{
            let mut next=head.rowless_revision().clone_non_relation_state();let s=next.non_relation_mut();
            match step {
                1=>{s.carriers.entry(unknown).or_default();},
                3|5=>{for k in [unknown,sub]{s.carriers.entry(k).or_default().insert(entity);}s.fields.insert((field,entity),Value::I64(9));},
                6=>{for k in [unknown,sub]{s.carriers.get_mut(&k).unwrap().remove(&entity);}s.fields.remove(&(field,entity));},
                7=>{for k in [unknown,sub]{s.carriers.remove(&k).unwrap();}},
                8=>{s.carriers.entry(independent).or_default();},_=>unreachable!(),
            }
            let delta=DurableModelDelta::between_nonrelation(head.rowless_revision().non_relation_view(),next.view());let reverse=delta.complement_from_nonrelation(head.rowless_revision().non_relation_view());assert!(delta.certifies_canonical_pair1063(&reverse,head.rowless_revision().non_relation_view()));
            if step==1{assert_eq!(delta.carriers.len(),1);assert!(delta.carriers[0].target_present&&delta.carriers[0].inserted.is_empty());assert!(!reverse.carriers[0].target_present);}
            let relation_delta=RelationDelta{inserted:vec![row(7)],removed:vec![],result_type:RelExpr::Scan(left).typecheck(&context,&registry).unwrap()};
            let edits=[RevisionRelationMutation{relation:left,delta:&relation_delta,object_field_writes:&[],authorization:kernel_durability::DurableRelationAuthorization::default()}];
            let req=crate::RowlessMixedRevisionTransitionRequest465{source_revision:rev,source_semantic_revision:context.revision(),target_revision:RevisionId::new(rev.raw()+1),mutations:if step==5{&edits}else{&[]},model_delta:&delta,client_guard_digest:None,guard_observation:None,relational_observations:&[],source_handle_transport:None};
            let result=native.commit_mixed_revision_source_issued465(tx,&req).unwrap();assert!(matches!(result,DurableRuntimeCommitOutcome::Committed(_)));
            if baseline {assert!(native.test_lease_remaining1098().is_none(),"baseline unexpectedly admitted catalog key");return;}
            if step==1 {first_creation.set(native.source_head_model_inverse671().unwrap());}
            if step==7 {last_removal.set(native.source_head_model_inverse671().unwrap());}
            let after=native.test_lease_remaining1098().expect("catalog commit retains lease");assert_eq!(after.0,before.0-1);assert!(after.1<before.1&&after.2<before.2&&after.3<before.3);
            assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&req).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(native.test_lease_remaining1098(),Some(after));
            println!("I0011 step={step} mode={mode} staged={staged} transformed={transformed} coords={} bytes={} work={}",before.1-after.1,before.2-after.2,before.3-after.3);
        }
        verify(native.snapshot().unwrap().root(),step,false);
        if step==1{*formation1.borrow_mut()=Some(native.snapshot().unwrap());}if step==8{*formation8.borrow_mut()=Some(native.snapshot().unwrap());}
    };
    let mut attempts=0;
    let result=native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+40)),&context,&program,&complement,12,staged,|attempt,candidate|{
        attempts+=1;verify(&candidate.target,attempt,true);
        if attempt<if baseline{1}else{10}{commit(attempt+1);}
    });
    if baseline {assert!(result.is_err(),"baseline lease unexpectedly completed");verify(native.snapshot().unwrap().root(),1,false);drop(initial);drop(native);let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),1,false);drop(cold);println!("I0011 baseline-negative PASS");}
    else{
        result.unwrap();assert_eq!(attempts,11);verify(native.snapshot().unwrap().root(),10,true);verify(initial.root(),0,false);drop(initial);drop(formation1);drop(formation8);drop(native);
        let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),10,true);
        match cold.checkpoint_rowless458(){Ok(_)=>{cold.compact_obsolete_generations_rowless456().unwrap();println!("I0011 checkpoint PASS");},Err(error)=>{let msg=format!("{error:?}");assert!(msg.contains("exact occurrence")||msg.contains("archival source")||msg.contains("historical"),"unexpected checkpoint {msg}");println!("I0011 checkpoint BLOCKED {error:?}");}}
        drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),10,true);drop(cold);println!("I0011 catalog mode={mode} staged={staged} transformed={transformed} PASS");
    }
    if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
}
#[test]
fn ingress_i0011_catalog_rolling_lease(){for mode in 0..3{for staged in [false,true]{for transformed in [false,true]{ingress_i0011_catalog_case(mode,staged,transformed,false,8);}}}}
#[test]
fn ingress_i0011_catalog_profile(){ingress_i0011_catalog_case(0,true,true,false,4096);}
#[test]
#[ignore="I0010 production baseline: exact complement drops key and revokes lease"]
fn ingress_i0011_catalog_baseline_negative(){ingress_i0011_catalog_case(0,false,false,true,8);}
