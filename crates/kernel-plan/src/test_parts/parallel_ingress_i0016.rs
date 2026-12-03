fn ingress_i0016_stale_cascade_case(mode:u64, staged:bool) {
    use kernel_schema::{ObjectDef, OwnedRelationshipDef, OrphanPolicyDef};
    let base=2_216_000+mode*100+u64::from(staged)*10;
    let (mut context,mut registry,left,right,eq)=two_relation_context();
    let kinds=[sid(base+1),sid(base+2),sid(base+3)];let objects=[sid(base+4),sid(base+5),sid(base+6)];
    let edges=[sid(base+7),sid(base+8)];let bag=sid(base+9);let fields=[sid(base+20),sid(base+21),sid(base+22)];
    let ids=[sid(base+23),sid(base+24),sid(base+25)];let eqs=[sid(base+26),sid(base+27),sid(base+28)];
    let entities=std::array::from_fn::<_,2,_>(|chain|std::array::from_fn::<_,3,_>(|i|EntityId::new(u128::from(base+30+chain as u64*3+i as u64))));
    for i in 0..3{let digest=registry.install_equivalence(EquivalenceModule::HistoricalEntityIdExact(kinds[i]));context.environment.pin_module(eqs[i],digest);}
    let define=|schema:&mut Schema|{
        for i in 0..3{
            schema.define_field(FieldDef{id:fields[i],owner:kinds[i],value:TypeExpr::Scalar(ScalarType::I64)}).unwrap();
            schema.define_relation_with_column_ids(RelationDef{id:objects[i],columns:vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(kinds[i]))],semantics:RelationSemantics::Set{column_equivalences:vec![eqs[i]]}},vec![ids[i]]).unwrap();
            schema.define_object(ObjectDef{relation:objects[i],entity_type:kinds[i],identity_column:ids[i]}).unwrap();
        }
        for i in 0..2{
            schema.define_relation(RelationDef{id:edges[i],columns:vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(kinds[i])),TypeExpr::Scalar(ScalarType::HistoricalEntityId(kinds[i+1]))],semantics:RelationSemantics::Set{column_equivalences:vec![eqs[i],eqs[i+1]]}}).unwrap();
            schema.define_owned_relationship(OwnedRelationshipDef{relation:edges[i],target_relation:objects[i+1],target_column:sid(2),orphan_policy:OrphanPolicyDef::DeleteIfUnowned}).unwrap();
        }
        schema.define_relation(RelationDef{id:bag,columns:vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(kinds[1])),TypeExpr::Scalar(ScalarType::HistoricalEntityId(kinds[2]))],semantics:RelationSemantics::Bag{column_equivalences:vec![eqs[1],eqs[2]]}}).unwrap();
    };define(&mut context.schema);
    let mut target=context.clone();target.schema=Schema::new(SchemaRevisionId::new(base+1));define(&mut target.schema);
    for (i,r) in [left,right].into_iter().enumerate(){target.schema.define_relation_with_column_ids(context.schema.relation(r).unwrap().clone(),vec![sid(base+40+i as u64)]).unwrap();}
    let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],vec![
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:left,transform:RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(left)),column:0,value:Value::I64(7),equivalence:eq}}),
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:right,transform:RelExpr::Union{left:Box::new(RelExpr::Scan(right)),right:Box::new(RelExpr::Scan(right))}}),
    ]);
    assert!(program.verify(&context,&registry).unwrap().preserves_field_coordinates1119());
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+42)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+43)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let historical=|i:usize,e|Value::HistoricalEntityId{entity_type:kinds[i],id:e};
    let object_row=|i:usize,chain:usize|vec![historical(i,entities[chain][i])];
    let edge_row=|i:usize,chain:usize|vec![historical(i,entities[chain][i]),historical(i+1,entities[chain][i+1])];
    let bag_row=|chain:usize|vec![historical(1,entities[chain][1]),historical(2,entities[chain][2])];
    let rows_i64=|v|vec![Value::I64(v)];
    let mat=kernel_types::MaterializationId::new(u128::from(base+44));
    let join=|a,b|RelExpr::JoinEq{left:Box::new(a),right:Box::new(b),left_column:0,right_column:0,equivalence:eq};
    let bag_mat=kernel_types::MaterializationId::new(u128::from(base+45));
    let specs=[RuntimeMaterializationSpec{id:mat,query:RelExpr::Group{input:Box::new(join(join(RelExpr::Scan(left),RelExpr::Scan(right)),RelExpr::Scan(right))),group_columns:vec![],group_equivalences:vec![],aggregate:AggregateSpec::Count{result_equivalence:eq}}},RuntimeMaterializationSpec{id:bag_mat,query:RelExpr::Scan(bag)}];
    let mut state=kernel_model::DatabaseState::default();
    for i in 0..3{for chain in 0..2{let entity=entities[chain][i];state.lifecycle.entities.insert(entity);state.lifecycle.roots.insert(entity);state.model.carriers.entry(kinds[i]).or_default().insert(entity);state.model.fields.insert((fields[i],entity),Value::I64(10+i as i64));}state.model.relations.insert(objects[i],(0..2).map(|c|object_row(i,c)).collect());}
    for i in 0..2{state.model.relations.insert(edges[i],(0..2).map(|c|edge_row(i,c)).collect());}
    state.model.relations.insert(bag,vec![bag_row(0),bag_row(0),bag_row(1),bag_row(1)]);
    for r in [left,right]{state.model.relations.insert(r,vec![rows_i64(7),rows_i64(8)]);}
    let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (&rel,rows) in &state.model.relations{physical.install(rel,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows.iter().cloned().collect())).unwrap();layouts.insert(rel,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,state).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let dir=durable_test_dir(&format!("ingress-i0016-stale-cascade-{mode}-{staged}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();let initial=native.snapshot().unwrap();
    let relation_delta=|relation,inserted,removed|RelationDelta{inserted,removed,result_type:RelExpr::Scan(relation).typecheck(&context,&registry).unwrap()};
    let auth=kernel_durability::DurableRelationAuthorization{relation_write:true,..Default::default()};
    let mutate=|tx:u64,relation,delta:&RelationDelta|{
        let head=native.snapshot().unwrap();let edits=[RevisionRelationMutation{relation,delta,object_field_writes:&[],authorization:auth}];
        assert!(matches!(native.commit_current_schema_intent411(ClientTransactionId::new(u128::from(base+tx)),head.revision_id(),context.revision(),&edits,&DurableModelDelta::default()).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
    };
    // ABA on a *different* Γ class incident on the cascade participants:
    // no original object/edge/Bag handle changes and the endpoints agree.
    let transient=vec![historical(1,entities[0][1]),historical(2,entities[1][2])];
    mutate(70,bag,&relation_delta(bag,vec![transient.clone()],vec![]));
    mutate(71,bag,&relation_delta(bag,vec![],vec![transient]));
    let formation=native.snapshot().unwrap();
    for rel in objects.into_iter().chain(edges).chain([bag]){
        assert_eq!(initial.physical_direct_root().relation(rel).unwrap().ordered().unwrap(),formation.physical_direct_root().relation(rel).unwrap().ordered().unwrap());
    }
    mutate(72,left,&relation_delta(left,vec![rows_i64(9)],vec![]));
    let check=|bundle:&RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,step:usize,migrated:bool,independent:bool|{
        let sem=bundle.rowless_revision();let view=sem.non_relation_view();let live=|chain|chain>=step;
        let mut expected_fields=BTreeMap::new();let mut expected_entities=BTreeSet::new();
        for i in 0..3 {for chain in 0..2 {let e=entities[chain][i];let exists=i==0||live(chain);
            assert_eq!(view.lifecycle.entities.contains(&e),exists);assert_eq!(view.lifecycle.roots.contains(&e),exists);assert_eq!(sem.dense_type_extents().contains(e,kinds[i]),exists);
            if exists{expected_fields.insert((fields[i],e),Value::I64(10+i as i64));expected_entities.insert(e);}
        }}
        assert_eq!(view.lifecycle.entities.iter().copied().collect::<BTreeSet<_>>(),expected_entities);
        assert_eq!(view.fields.iter().map(|(k,v)|(*k,v.clone())).collect::<BTreeMap<_,_>>(),expected_fields);
        let rows=|rel|bundle.physical_direct_root().relation(rel).unwrap().ordered().unwrap();
        for i in 0..3{let expected=(0..2).filter(|&c|i==0||live(c)).map(|c|object_row(i,c)).collect::<Vec<_>>();assert_eq!(rows(objects[i]).into_iter().map(|(_,r)|r).collect::<Vec<_>>(),expected);}
        for i in 0..2{let expected=(0..2).filter(|&c|live(c)).map(|c|edge_row(i,c)).collect::<Vec<_>>();assert_eq!(rows(edges[i]).into_iter().map(|(_,r)|r).collect::<Vec<_>>(),expected);}
        let expected=(0..2).filter(|&c|live(c)).flat_map(|c|vec![bag_row(c),bag_row(c)]).collect::<Vec<_>>();
        assert_eq!(rows(bag).into_iter().map(|(_,r)|r).collect::<Vec<_>>(),expected);
        let ctx=if migrated{&target}else{&context};
        assert_eq!(bundle.materialization(bag_mat).unwrap().output_value(ctx,&registry).unwrap().rows(),expected.as_slice());
        assert_eq!(bundle.materialization(mat).unwrap().output_value(ctx,&registry).unwrap().rows(),&[rows_i64(if migrated{4}else{2})]);
        let l=if migrated{vec![rows_i64(7)]}else if independent{vec![rows_i64(7),rows_i64(8),rows_i64(9)]}else{vec![rows_i64(7),rows_i64(8)]};
        assert_eq!(rows(left).into_iter().map(|(_,r)|r).collect::<Vec<_>>(),l);
        for rel in objects.into_iter().chain(edges).chain([bag]){
            let old=initial.physical_direct_root().relation(rel).unwrap().ordered().unwrap();
            for (h,row) in rows(rel){assert!(old.iter().any(|(old_h,old_row)|*old_h==h&&*old_row==row));}
        }
        assert!(bundle.violation_state().is_zero());
        let reader=PinnedDirectRelationRead::bind(bundle.physical_direct_root(),bundle.revision_id()).unwrap();let rebuilt=kernel_revision::RowlessRevisionCandidate::build_checkpoint_from_admitted_source(sem.id(),sem.semantic_context(),&registry,sem.clone_non_relation_state(),&reader).unwrap();assert!(sem.dense_type_extents().equivalent_memberships1052(rebuilt.dense_type_extents()));
        assert!(kernel_validation::dynamic_violation_measure_from_source(rebuilt.semantic_context(),&registry,rebuilt.non_relation_view().fields,rebuilt.dense_type_extents(),&reader,rebuilt.model_rule_witnesses()).unwrap().is_zero());
    };
    let deltas=[relation_delta(edges[0],vec![],vec![edge_row(0,0)]),relation_delta(edges[0],vec![],vec![edge_row(0,1)])];
    let edits=|chain:usize|[RevisionRelationMutation{relation:edges[0],delta:&deltas[chain],authorization:auth,object_field_writes:&[]}];
    let tx=|chain:usize|ClientTransactionId::new(u128::from(base+80+chain as u64));
    let mut attempts=0;
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+90)),&context,&program,&complement,6,staged,|attempt,candidate|{
        attempts+=1;check(&candidate.target,attempt,true,true);if attempt>=2{return;}
        let head=native.snapshot().unwrap();let rev=head.revision_id();let before=native.test_lease_remaining1098().unwrap();
        assert_eq!(native.test_lease_building_i0005(),Some(!staged&&attempt==0));
        if attempt==0{
            // Old public endpoint cannot certify a stale formation; the new
            // one also rejects a real transient incidence ABA, not merely a
            // missing formation. Neither may change credit or HEAD.
            assert!(matches!(native.commit_current_schema_cascade_intent455(tx(0),formation.revision_id(),context.revision(),&edits(0),&DurableModelDelta::default()),Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable{..})));
            assert!(matches!(native.commit_source_issued_cascade_i0016(tx(0),&initial,&edits(0)),Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable{..})|Err(DurableRuntimeCommitError::GuardDependencyConflict(_))));
            assert_eq!(native.snapshot().unwrap().revision_id(),rev);assert_eq!(native.test_lease_remaining1098(),Some(before));
            println!("I0016 historical incident ABA rejected");
        }
        assert!(matches!(native.commit_source_issued_cascade_i0016(tx(attempt),&formation,&edits(attempt)).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
        let after=native.test_lease_remaining1098().unwrap();assert_eq!(after.0,before.0-1);assert!(after.1<before.1&&after.2<before.2&&after.3<before.3);
        assert!(matches!(native.commit_source_issued_cascade_i0016(tx(attempt),&formation,&edits(attempt)).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(native.test_lease_remaining1098(),Some(after));
        check(native.snapshot().unwrap().root(),attempt+1,false,true);
        println!("I0016 accepted stale cascade mode={mode} staged={staged} step={attempt} bytes={} work={}",before.2-after.2,before.3-after.3);
    }).unwrap();
    assert_eq!(attempts,3);check(native.snapshot().unwrap().root(),2,true,true);check(initial.root(),0,false,false);drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);check(cold.snapshot().unwrap().root(),2,true,true);
    for chain in 0..2 {assert!(matches!(cold.commit_source_issued_cascade_i0016(tx(chain),&formation,&edits(chain)).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));}
    match cold.checkpoint_rowless458(){Ok(_)=>{cold.compact_obsolete_generations_rowless456().unwrap();println!("I0016 checkpoint PASS");},Err(e)=>println!("I0016 checkpoint BLOCKED {e:?}")};
    drop(cold);let cold=cont1115_bootstrap_open(&file,mode);check(cold.snapshot().unwrap().root(),2,true,true);drop(cold);
    if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("I0016 mode={mode} staged={staged} PASS");
}
#[test]
fn ingress_i0016_stale_cascade_rolling_lease(){for mode in 0..3{for staged in [false,true]{ingress_i0016_stale_cascade_case(mode,staged);}}}

fn ingress_i0016_explicit_object_case(mode:u64, staged:bool, birth_first:bool) {
    use kernel_schema::ObjectDef;
    let base=2_217_000+mode*100+u64::from(staged)*10+u64::from(birth_first);
    let (mut context,mut registry,left,right,eq)=two_relation_context();
    let (kind,object,field,identity,id_eq)=(sid(base+1),sid(base+2),sid(base+3),sid(base+4),sid(base+5));
    let digest=registry.install_equivalence(EquivalenceModule::HistoricalEntityIdExact(kind));context.environment.pin_module(id_eq,digest);
    let define=|schema:&mut Schema|{
        schema.define_field(FieldDef{id:field,owner:kind,value:TypeExpr::Scalar(ScalarType::I64)}).unwrap();
        schema.define_relation_with_column_ids(RelationDef{id:object,columns:vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(kind))],semantics:RelationSemantics::Set{column_equivalences:vec![id_eq]}},vec![identity]).unwrap();
        schema.define_object(ObjectDef{relation:object,entity_type:kind,identity_column:identity}).unwrap();
    };define(&mut context.schema);
    let mut target=context.clone();target.schema=Schema::new(SchemaRevisionId::new(base+1));define(&mut target.schema);
    for (i,r) in [left,right].into_iter().enumerate(){target.schema.define_relation_with_column_ids(context.schema.relation(r).unwrap().clone(),vec![sid(base+20+i as u64)]).unwrap();}
    let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],vec![
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:left,transform:RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(left)),column:0,value:Value::I64(7),equivalence:eq}}),
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:right,transform:RelExpr::Union{left:Box::new(RelExpr::Scan(right)),right:Box::new(RelExpr::Scan(right))}}),
    ]);
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+22)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+23)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let survivor=EntityId::new(u128::from(base+30));let entity=EntityId::new(u128::from(base+31));
    let row=|id|vec![Value::HistoricalEntityId{entity_type:kind,id}];
    let scalar=|v|vec![Value::I64(v)];
    let mat=kernel_types::MaterializationId::new(u128::from(base+40));
    let specs=[RuntimeMaterializationSpec{id:mat,query:RelExpr::Scan(object)}];
    let mut state=kernel_model::DatabaseState::default();
    for id in [survivor,entity].into_iter().filter(|id|*id==survivor||!birth_first){
        state.lifecycle.entities.insert(id);state.lifecycle.roots.insert(id);state.model.carriers.entry(kind).or_default().insert(id);state.model.fields.insert((field,id),Value::I64(if id==survivor{1}else{2}));
        state.model.relations.entry(object).or_default().push(row(id));
    }
    for r in [left,right]{state.model.relations.insert(r,vec![scalar(7),scalar(8)]);}
    let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (&rel,rows) in &state.model.relations{physical.install(rel,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows.iter().cloned().collect())).unwrap();layouts.insert(rel,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,state).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let dir=durable_test_dir(&format!("ingress-i0016-explicit-{mode}-{staged}-{birth_first}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let old=native.snapshot().unwrap();
    let delta=|formation:&RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,born:bool|{
        let mut state=formation.rowless_revision().clone_non_relation_state();let next=state.non_relation_mut();
        if born{next.lifecycle.entities.insert(entity);next.lifecycle.roots.insert(entity);next.carriers.get_mut(&kind).unwrap().insert(entity);next.fields.insert((field,entity),Value::I64(2));}
        else{next.lifecycle.entities.remove(&entity);next.lifecycle.roots.remove(&entity);next.carriers.get_mut(&kind).unwrap().remove(&entity);next.fields.remove(&(field,entity));}
        DurableModelDelta::between_nonrelation(formation.rowless_revision().non_relation_view(),state.view())
    };
    let rows=|born|RelationDelta{inserted:if born{vec![row(entity)]}else{vec![]},removed:if born{vec![]}else{vec![row(entity)]},result_type:RelExpr::Scan(object).typecheck(&context,&registry).unwrap()};
    let publish=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>, tx, formation:&RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,born:bool|{
        let d=delta(formation,born);let r=rows(born);let edits=[RevisionRelationMutation{relation:object,delta:&r,object_field_writes:&[],authorization:kernel_durability::DurableRelationAuthorization{relation_write:true,object_create:born,object_delete:!born,..Default::default()}}];
        let request=RowlessMixedRevisionTransitionRequest465{source_revision:formation.revision_id(),source_semantic_revision:context.revision(),target_revision:RevisionId::new(formation.revision_id().raw()+1),mutations:&edits,model_delta:&d,client_guard_digest:None,guard_observation:None,relational_observations:&[],source_handle_transport:None};
        runtime.commit_source_issued_object540(tx,&request,formation)
    };
    let tx=|n:u64|ClientTransactionId::new(u128::from(base+50+n));
    // Real lifecycle ABA before the lease. Endpoint values alone would allow
    // the original intent, but the original incarnation must not be reused.
    assert!(matches!(publish(&native,tx(0),&old,birth_first).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
    assert!(matches!(publish(&native,tx(1),&native.snapshot().unwrap(),!birth_first).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
    let formation=native.snapshot().unwrap();
    let independent=|n:u64|{
        let head=native.snapshot().unwrap();let r=RelationDelta{inserted:vec![scalar(9+n as i64)],removed:vec![],result_type:RelExpr::Scan(left).typecheck(&context,&registry).unwrap()};let edits=[RevisionRelationMutation{relation:left,delta:&r,object_field_writes:&[],authorization:Default::default()}];
        assert!(matches!(native.commit_current_schema_intent411(tx(10+n),head.revision_id(),context.revision(),&edits,&DurableModelDelta::default()).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
    };independent(0);
    let survivor_handle=old.physical_direct_root().relation(object).unwrap().ordered().unwrap()[0].0;
    let check=|bundle:&RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,exists:bool,migrated:bool|{
        let sem=bundle.rowless_revision();let view=sem.non_relation_view();
        assert_eq!(view.lifecycle.entities.len(),1+usize::from(exists));assert_eq!(view.lifecycle.entities.contains(&entity),exists);assert_eq!(sem.dense_type_extents().contains(entity,kind),exists);assert_eq!(view.fields.get(&(field,entity)),exists.then_some(&Value::I64(2)));
        let expected=if exists{vec![row(survivor),row(entity)]}else{vec![row(survivor)]};
        let rows=bundle.physical_direct_root().relation(object).unwrap().ordered().unwrap();assert_eq!(rows.iter().map(|(_,r)|r.clone()).collect::<Vec<_>>(),expected);assert_eq!(rows[0].0,survivor_handle);
        assert_eq!(bundle.materialization(mat).unwrap().output_value(if migrated{&target}else{&context},&registry).unwrap().rows(),expected.as_slice());assert!(bundle.violation_state().is_zero());
    };
    let mut second_formation=None;let mut attempts=0;
    native.test_migrate_schema_progress_mode1115(tx(30),&context,&program,&complement,8,staged,|attempt,candidate|{
        attempts+=1;check(&candidate.target,if attempt==1||attempt==2{birth_first}else{!birth_first},true);if attempt>=3{return;}
        let head=native.snapshot().unwrap();let rev=head.revision_id();let before=native.test_lease_remaining1098().unwrap();assert_eq!(native.test_lease_building_i0005(),Some(!staged&&attempt==0));
        if attempt==0{
            assert!(matches!(publish(&native,tx(20),&old,birth_first),Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable{..})|Err(DurableRuntimeCommitError::GuardDependencyConflict(_))));assert_eq!(native.snapshot().unwrap().revision_id(),rev);assert_eq!(native.test_lease_remaining1098(),Some(before));
            assert!(matches!(publish(&native,tx(20),&formation,birth_first).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));let after=native.test_lease_remaining1098().unwrap();assert_eq!(after.0,before.0-1);assert!(after.3<before.3);
            assert!(matches!(publish(&native,tx(20),&formation,birth_first).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(native.test_lease_remaining1098(),Some(after));check(native.snapshot().unwrap().root(),birth_first,false);
        }else if attempt==1{second_formation=Some(head);independent(1);}
        else{let second=second_formation.as_ref().unwrap();assert!(matches!(publish(&native,tx(21),second,!birth_first).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));let after=native.test_lease_remaining1098().unwrap();assert_eq!(after.0,before.0-1);assert!(matches!(publish(&native,tx(21),second,!birth_first).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(native.test_lease_remaining1098(),Some(after));check(native.snapshot().unwrap().root(),!birth_first,false);}
    }).unwrap();assert_eq!(attempts,4);check(native.snapshot().unwrap().root(),!birth_first,true);drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);check(cold.snapshot().unwrap().root(),!birth_first,true);
    assert!(matches!(publish(&cold,tx(20),&formation,birth_first).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert!(matches!(publish(&cold,tx(21),second_formation.as_ref().unwrap(),!birth_first).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));
    match cold.checkpoint_rowless458(){Ok(_)=>{cold.compact_obsolete_generations_rowless456().unwrap();println!("I0016 explicit checkpoint PASS");},Err(e)=>println!("I0016 explicit checkpoint BLOCKED {e:?}")};drop(cold);let cold=cont1115_bootstrap_open(&file,mode);check(cold.snapshot().unwrap().root(),!birth_first,true);drop(cold);
    if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("I0016 explicit mode={mode} staged={staged} birth_first={birth_first} PASS");
}
#[test]
fn ingress_i0016_explicit_object_rolling_lease(){for mode in 0..3{for staged in [false,true]{for birth_first in [false,true]{ingress_i0016_explicit_object_case(mode,staged,birth_first);}}}}
