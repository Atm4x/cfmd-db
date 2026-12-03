fn ingress_i0018_stale_cascade_case(mode:u64, staged:bool, crash_file:Option<&std::path::Path>, bag_count:usize) {
    use kernel_schema::{ObjectDef, OwnedRelationshipDef, OrphanPolicyDef};
    let base=2_218_000+mode*100+u64::from(staged)*10;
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
    state.model.relations.insert(bag,(0..2).flat_map(|c|vec![bag_row(c);bag_count]).collect());
    for r in [left,right]{state.model.relations.insert(r,vec![rows_i64(7),rows_i64(8)]);}
    let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (&rel,rows) in &state.model.relations{physical.install(rel,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows.iter().cloned().collect())).unwrap();layouts.insert(rel,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,state).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let dir=durable_test_dir(&format!("ingress-i0018-stale-cascade-{mode}-{staged}"));let file=crash_file.map(std::path::Path::to_path_buf).unwrap_or_else(||if mode==0{dir.clone()}else{dir.with_extension("cfmd")});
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
    let relation_aba_formation=native.snapshot().unwrap();
    mutate(73,right,&relation_delta(right,vec![rows_i64(90)],vec![]));
    mutate(74,right,&relation_delta(right,vec![],vec![rows_i64(90)]));
    let model_aba_formation=native.snapshot().unwrap();
    if crash_file.is_none(){for (tx,value) in [(75,111),(76,10)] {
        let head=native.snapshot().unwrap();let mut next=head.rowless_revision().clone_non_relation_state();
        next.non_relation_mut().fields.insert((fields[0],entities[0][0]),Value::I64(value));
        let d=DurableModelDelta::between_nonrelation(head.rowless_revision().non_relation_view(),next.view());
        native.commit_current_schema_intent411(ClientTransactionId::new(u128::from(base+tx)),head.revision_id(),context.revision(),&[],&d).unwrap();
    }}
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
            if exists{expected_fields.insert((fields[i],e),Value::I64(10+i as i64+if i==0&&chain<step{100}else{0}));expected_entities.insert(e);}
        }}
        assert_eq!(view.lifecycle.entities.iter().copied().collect::<BTreeSet<_>>(),expected_entities);
        assert_eq!(view.fields.iter().map(|(k,v)|(*k,v.clone())).collect::<BTreeMap<_,_>>(),expected_fields);
        let rows=|rel|bundle.physical_direct_root().relation(rel).unwrap().ordered().unwrap();
        for i in 0..3{let expected=(0..2).filter(|&c|i==0||live(c)).map(|c|object_row(i,c)).collect::<Vec<_>>();assert_eq!(rows(objects[i]).into_iter().map(|(_,r)|r).collect::<Vec<_>>(),expected);}
        for i in 0..2{let expected=(0..2).filter(|&c|live(c)).map(|c|edge_row(i,c)).collect::<Vec<_>>();assert_eq!(rows(edges[i]).into_iter().map(|(_,r)|r).collect::<Vec<_>>(),expected);}
        let mut expected_right=vec![rows_i64(7),rows_i64(8)];for c in 0..step{expected_right.push(rows_i64(90+c as i64));}if migrated{expected_right=expected_right.iter().cloned().chain(expected_right.iter().cloned()).collect();}assert_eq!(rows(right).into_iter().map(|(_,r)|r).collect::<Vec<_>>(),expected_right);
        let expected=(0..2).filter(|&c|live(c)).flat_map(|c|vec![bag_row(c);bag_count]).collect::<Vec<_>>();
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
    let extra=[relation_delta(right,vec![rows_i64(90)],vec![]),relation_delta(right,vec![rows_i64(91)],vec![])];
    let edits=|chain:usize|[RevisionRelationMutation{relation:edges[0],delta:&deltas[chain],authorization:auth,object_field_writes:&[]},RevisionRelationMutation{relation:right,delta:&extra[chain],authorization:auth,object_field_writes:&[]}];
    let model=|pin:&RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,chain:usize|{let mut next=pin.rowless_revision().clone_non_relation_state();next.non_relation_mut().fields.insert((fields[0],entities[chain][0]),Value::I64(110));DurableModelDelta::between_nonrelation(pin.rowless_revision().non_relation_view(),next.view())};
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
            assert!(matches!(native.commit_current_schema_cascade_intent455(tx(0),formation.revision_id(),context.revision(),&edits(0),&model(&formation,0)),Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable{..})));
            assert!(matches!(native.commit_source_issued_mixed_cascade_i0018(tx(0),&initial,&edits(0),&model(&initial,0)),Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable{..})|Err(DurableRuntimeCommitError::GuardDependencyConflict(_))));
            assert_eq!(native.snapshot().unwrap().revision_id(),rev);assert_eq!(native.test_lease_remaining1098(),Some(before));
            if crash_file.is_none(){for pin in [&relation_aba_formation,&model_aba_formation] {
                assert!(matches!(native.commit_source_issued_mixed_cascade_i0018(tx(0),pin,&edits(0),&model(pin,0)),Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable{..})|Err(DurableRuntimeCommitError::GuardDependencyConflict(_))));
                assert_eq!(native.snapshot().unwrap().revision_id(),rev);assert_eq!(native.test_lease_remaining1098(),Some(before));
            }
            }
            println!("I0018 historical incident, additional relation and model ABA rejected");
            if crash_file.is_some(){ingress_i0018_save_handles(&head,objects.into_iter().chain(edges).chain([bag,left,right]));}
        }
        assert!(matches!(native.commit_source_issued_mixed_cascade_i0018(tx(attempt),&formation,&edits(attempt),&model(&formation,attempt)).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
        let after=native.test_lease_remaining1098().unwrap();assert_eq!(after.0,before.0-1);assert!(after.1<before.1&&after.2<before.2&&after.3<before.3);
        assert!(matches!(native.commit_source_issued_mixed_cascade_i0018(tx(attempt),&formation,&edits(attempt),&model(&formation,attempt)).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(native.test_lease_remaining1098(),Some(after));
        let mut changed=formation.rowless_revision().clone_non_relation_state();changed.non_relation_mut().fields.insert((fields[0],entities[attempt][0]),Value::I64(999));
        let conflicting=DurableModelDelta::between_nonrelation(formation.rowless_revision().non_relation_view(),changed.view());
        assert!(matches!(native.commit_source_issued_mixed_cascade_i0018(tx(attempt),&formation,&edits(attempt),&conflicting),Err(DurableRuntimeCommitError::TransactionIdConflict{..})));
        assert_eq!(native.test_lease_remaining1098(),Some(after));
        check(native.snapshot().unwrap().root(),attempt+1,false,true);
        println!("I0018 accepted stale cascade mode={mode} staged={staged} step={attempt} bytes={} work={}",before.2-after.2,before.3-after.3);
    }).unwrap();
    assert_eq!(attempts,3);check(native.snapshot().unwrap().root(),2,true,true);check(initial.root(),0,false,false);drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);check(cold.snapshot().unwrap().root(),2,true,true);
    for chain in 0..2 {assert!(matches!(cold.commit_source_issued_mixed_cascade_i0018(tx(chain),&formation,&edits(chain),&model(&formation,chain)).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));}
    match cold.checkpoint_rowless458(){Ok(_)=>{cold.compact_obsolete_generations_rowless456().unwrap();println!("I0018 checkpoint PASS");},Err(e)=>println!("I0018 checkpoint BLOCKED {e:?}")};
    drop(cold);let cold=cont1115_bootstrap_open(&file,mode);check(cold.snapshot().unwrap().root(),2,true,true);drop(cold);
    if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("I0018 mode={mode} staged={staged} PASS");
}
#[test]
fn ingress_i0018_stale_cascade_rolling_lease(){for mode in 0..3{for staged in [false,true]{ingress_i0018_stale_cascade_case(mode,staged,None,2);}}}

fn ingress_i0018_explicit_object_case(mode:u64, staged:bool, birth_first:bool, crash_file:Option<&std::path::Path>) {
    use kernel_schema::ObjectDef;
    let base=2_219_000+mode*100+u64::from(staged)*10+u64::from(birth_first);
    let (mut context,mut registry,left,right,eq)=two_relation_context();
    let (kind,object,field,identity,id_eq)=(sid(base+1),sid(base+2),sid(base+3),sid(base+4),sid(base+5));
    let reference=sid(base+6);
    let digest=registry.install_equivalence(EquivalenceModule::HistoricalEntityIdExact(kind));context.environment.pin_module(id_eq,digest);
    let define=|schema:&mut Schema|{
        schema.define_field(FieldDef{id:field,owner:kind,value:TypeExpr::Scalar(ScalarType::I64)}).unwrap();
        schema.define_field(FieldDef{id:reference,owner:kind,value:TypeExpr::Scalar(ScalarType::LiveEntityRef(kind))}).unwrap();
        schema.define_relation_with_column_ids(RelationDef{id:object,columns:vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(kind)),TypeExpr::Scalar(ScalarType::I64),TypeExpr::Scalar(ScalarType::HistoricalEntityId(kind))],semantics:RelationSemantics::Set{column_equivalences:vec![id_eq,eq,id_eq]}},vec![identity,field,reference]).unwrap();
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
    let live=Value::LiveEntityRef{entity_type:kind,id:survivor};
    let row=|id|vec![Value::HistoricalEntityId{entity_type:kind,id},Value::I64(if id==survivor{1}else{2}),Value::HistoricalEntityId{entity_type:kind,id:survivor}];
    let scalar=|v|vec![Value::I64(v)];
    let mat=kernel_types::MaterializationId::new(u128::from(base+40));
    let specs=[RuntimeMaterializationSpec{id:mat,query:RelExpr::Scan(object)}];
    let mut state=kernel_model::DatabaseState::default();
    for id in [survivor,entity].into_iter().filter(|id|*id==survivor||!birth_first){
        state.lifecycle.entities.insert(id);state.lifecycle.roots.insert(id);state.model.carriers.entry(kind).or_default().insert(id);state.model.fields.insert((field,id),Value::I64(if id==survivor{1}else{2}));
        state.model.fields.insert((reference,id),live.clone());state.model.relations.entry(object).or_default().push(row(id));
    }
    for r in [left,right]{state.model.relations.insert(r,vec![scalar(7),scalar(8)]);}
    let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (&rel,rows) in &state.model.relations{physical.install(rel,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows.iter().cloned().collect())).unwrap();layouts.insert(rel,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,state).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let dir=durable_test_dir(&format!("ingress-i0018-explicit-{mode}-{staged}-{birth_first}"));let file=crash_file.map(std::path::Path::to_path_buf).unwrap_or_else(||if mode==0{dir.clone()}else{dir.with_extension("cfmd")});
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let old=native.snapshot().unwrap();
    let delta=|formation:&RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,born:bool|{
        let mut state=formation.rowless_revision().clone_non_relation_state();let next=state.non_relation_mut();
        if born{next.lifecycle.entities.insert(entity);next.lifecycle.roots.insert(entity);next.carriers.get_mut(&kind).unwrap().insert(entity);next.fields.insert((field,entity),Value::I64(2));next.fields.insert((reference,entity),live.clone());}
        else{next.lifecycle.entities.remove(&entity);next.lifecycle.roots.remove(&entity);next.carriers.get_mut(&kind).unwrap().remove(&entity);next.fields.remove(&(field,entity));next.fields.remove(&(reference,entity));}
        DurableModelDelta::between_nonrelation(formation.rowless_revision().non_relation_view(),state.view())
    };
    let rows=|born|RelationDelta{inserted:if born{vec![row(entity)]}else{vec![]},removed:if born{vec![]}else{vec![row(entity)]},result_type:RelExpr::Scan(object).typecheck(&context,&registry).unwrap()};
    let publish_with_annotation=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>, tx, formation:&RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,born:bool,bad:bool|{
        let d=delta(formation,born);let r=rows(born);let annotations=[kernel_durability::DurableObjectFieldWrite{owner:entity,field,value:Value::I64(if bad{3}else{2})},kernel_durability::DurableObjectFieldWrite{owner:entity,field:reference,value:live.clone()}];let edits=[RevisionRelationMutation{relation:object,delta:&r,object_field_writes:if born{&annotations}else{&[]},authorization:kernel_durability::DurableRelationAuthorization{relation_write:true,object_create:born,object_delete:!born,..Default::default()}}];
        let request=RowlessMixedRevisionTransitionRequest465{source_revision:formation.revision_id(),source_semantic_revision:context.revision(),target_revision:RevisionId::new(formation.revision_id().raw()+1),mutations:&edits,model_delta:&d,client_guard_digest:None,guard_observation:None,relational_observations:&[],source_handle_transport:None};
        runtime.commit_source_issued_object540(tx,&request,formation)
    };
    let publish=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,tx,formation:&RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,born|publish_with_annotation(runtime,tx,formation,born,false);
    let tx=|n:u64|ClientTransactionId::new(u128::from(base+50+n));
    // Real lifecycle ABA before the lease. Endpoint values alone would allow
    // the original intent, but the original incarnation must not be reused.
    if crash_file.is_none(){assert!(matches!(publish(&native,tx(0),&old,birth_first).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
    assert!(matches!(publish(&native,tx(1),&native.snapshot().unwrap(),!birth_first).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));}
    let formation=native.snapshot().unwrap();
    let independent=|n:u64|{
        let head=native.snapshot().unwrap();let r=RelationDelta{inserted:vec![scalar(9+n as i64)],removed:vec![],result_type:RelExpr::Scan(left).typecheck(&context,&registry).unwrap()};let edits=[RevisionRelationMutation{relation:left,delta:&r,object_field_writes:&[],authorization:Default::default()}];
        assert!(matches!(native.commit_current_schema_intent411(tx(10+n),head.revision_id(),context.revision(),&edits,&DurableModelDelta::default()).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
    };independent(0);
    let survivor_handle=old.physical_direct_root().relation(object).unwrap().ordered().unwrap()[0].0;
    let check=|bundle:&RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,exists:bool,migrated:bool|{
        let sem=bundle.rowless_revision();let view=sem.non_relation_view();
        assert_eq!(view.lifecycle.entities.len(),1+usize::from(exists));assert_eq!(view.lifecycle.entities.contains(&entity),exists);assert_eq!(sem.dense_type_extents().contains(entity,kind),exists);assert_eq!(view.fields.get(&(field,entity)),exists.then_some(&Value::I64(2)));assert_eq!(view.fields.get(&(reference,entity)),exists.then_some(&live));
        let expected=if exists{vec![row(survivor),row(entity)]}else{vec![row(survivor)]};
        let rows=bundle.physical_direct_root().relation(object).unwrap().ordered().unwrap();assert_eq!(rows.iter().map(|(_,r)|r.clone()).collect::<Vec<_>>(),expected);assert_eq!(rows[0].0,survivor_handle);
        assert_eq!(bundle.materialization(mat).unwrap().output_value(if migrated{&target}else{&context},&registry).unwrap().rows(),expected.as_slice());assert!(bundle.violation_state().is_zero());
    };
    let mut second_formation=None;let mut attempts=0;
    native.test_migrate_schema_progress_mode1115(tx(30),&context,&program,&complement,8,staged,|attempt,candidate|{
        attempts+=1;check(&candidate.target,if attempt==1||attempt==2{birth_first}else{!birth_first},true);if attempt>=3{return;}
        let head=native.snapshot().unwrap();let rev=head.revision_id();let before=native.test_lease_remaining1098().unwrap();assert_eq!(native.test_lease_building_i0005(),Some(!staged&&attempt==0));
        if attempt==0{
            if crash_file.is_none(){assert!(matches!(publish(&native,tx(20),&old,birth_first),Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable{..})|Err(DurableRuntimeCommitError::GuardDependencyConflict(_))));}assert_eq!(native.snapshot().unwrap().revision_id(),rev);assert_eq!(native.test_lease_remaining1098(),Some(before));
            if crash_file.is_some(){ingress_i0018_save_handles(&head,[object,left,right]);}
            if birth_first{assert!(publish_with_annotation(&native,tx(20),&formation,true,true).is_err());assert_eq!(native.snapshot().unwrap().revision_id(),rev);assert_eq!(native.test_lease_remaining1098(),Some(before));println!("I0018 mismatched birth annotation rejected");}
            assert!(matches!(publish(&native,tx(20),&formation,birth_first).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));let after=native.test_lease_remaining1098().unwrap();assert_eq!(after.0,before.0-1);assert!(after.3<before.3);
            assert!(matches!(publish(&native,tx(20),&formation,birth_first).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(native.test_lease_remaining1098(),Some(after));check(native.snapshot().unwrap().root(),birth_first,false);
        }else if attempt==1{second_formation=Some(head);independent(1);}
        else{let second=second_formation.as_ref().unwrap();if !birth_first{assert!(publish_with_annotation(&native,tx(21),second,true,true).is_err());assert_eq!(native.snapshot().unwrap().revision_id(),rev);assert_eq!(native.test_lease_remaining1098(),Some(before));println!("I0018 mismatched birth annotation rejected");}assert!(matches!(publish(&native,tx(21),second,!birth_first).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));let after=native.test_lease_remaining1098().unwrap();assert_eq!(after.0,before.0-1);assert!(matches!(publish(&native,tx(21),second,!birth_first).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(native.test_lease_remaining1098(),Some(after));check(native.snapshot().unwrap().root(),!birth_first,false);}
    }).unwrap();assert_eq!(attempts,4);check(native.snapshot().unwrap().root(),!birth_first,true);drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);check(cold.snapshot().unwrap().root(),!birth_first,true);
    assert!(matches!(publish(&cold,tx(20),&formation,birth_first).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert!(matches!(publish(&cold,tx(21),second_formation.as_ref().unwrap(),!birth_first).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));
    match cold.checkpoint_rowless458(){Ok(_)=>{cold.compact_obsolete_generations_rowless456().unwrap();println!("I0018 explicit checkpoint PASS");},Err(e)=>println!("I0018 explicit checkpoint BLOCKED {e:?}")};drop(cold);let cold=cont1115_bootstrap_open(&file,mode);check(cold.snapshot().unwrap().root(),!birth_first,true);drop(cold);
    if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("I0018 explicit mode={mode} staged={staged} birth_first={birth_first} PASS");
}
#[test]
fn ingress_i0018_explicit_object_rolling_lease(){for mode in 0..3{for staged in [false,true]{for birth_first in [false,true]{ingress_i0018_explicit_object_case(mode,staged,birth_first,None);}}}}

fn ingress_i0018_save_handles(head:&RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,relations:impl IntoIterator<Item=SemanticId>){
    let marker=std::env::var_os("CFMD_I0018_MARKER").unwrap();
    let mut output=String::new();
    for relation in relations{for (h,_) in head.physical_direct_root().relation(relation).unwrap().ordered().unwrap(){
        use std::fmt::Write;writeln!(&mut output,"{} {} {}",relation.raw(),h.slot,h.generation).unwrap();
    }}
    std::fs::write(std::path::Path::new(&marker).with_extension("handles"),output).unwrap();
}

#[test]
#[cfg(target_os="linux")]
fn ingress_i0018_crash_worker(){
    let Some(file)=std::env::var_os("CFMD_I0018_FILE") else{return;};
    let mode=std::env::var("CFMD_I0018_MODE").unwrap().parse().unwrap();
    let staged=std::env::var("CFMD_I0018_STAGED").unwrap()=="1";
    match std::env::var("CFMD_I0018_SHAPE").unwrap().as_str(){
        "cascade"=>ingress_i0018_stale_cascade_case(mode,staged,Some(std::path::Path::new(&file)),2),
        "birth"=>ingress_i0018_explicit_object_case(mode,staged,true,Some(std::path::Path::new(&file))),
        "death"=>ingress_i0018_explicit_object_case(mode,staged,false,Some(std::path::Path::new(&file))),
        _=>panic!("invalid I0018 worker shape"),
    }
    panic!("missed I0018 crash boundary");
}

#[test]
#[cfg(target_os="linux")]
fn ingress_i0018_crash_matrix(){
    use std::os::unix::process::ExitStatusExt;
    for mode in 0..3u64{for staged in [false,true]{for shape in ["cascade","birth","death"]{for point in ["before_prepare","after_prepare","after_commit"]{
        let dir=durable_test_dir(&format!("ingress-i0018-crash-{mode}-{staged}-{shape}-{point}"));
        let file=if mode==0{dir.join("db")}else{dir.join("db.cfmd")};let marker=dir.join("marker");
        let mut child=std::process::Command::new(std::env::current_exe().unwrap()).arg("--exact").arg("tests::ingress_i0018_crash_worker").arg("--nocapture")
            .env("CFMD_I0018_FILE",&file).env("CFMD_I0018_MODE",mode.to_string()).env("CFMD_I0018_STAGED",if staged{"1"}else{"0"}).env("CFMD_I0018_SHAPE",shape)
            .env("CFMD_I0018_MARKER",&marker).env("CFMD_CONT1118_MIXED_FAULT",point).env("CFMD_CONT1118_MIXED_MARKER",&marker).env_remove("CFMD_ALLOC_PHASES").spawn().unwrap();
        let deadline=std::time::Instant::now()+std::time::Duration::from_secs(30);
        while !marker.is_file(){if let Some(status)=child.try_wait().unwrap(){panic!("I0018 child exited before {mode}/{staged}/{shape}/{point}: {status}");}if std::time::Instant::now()>=deadline{child.kill().unwrap();child.wait().unwrap();panic!("I0018 crash timeout {shape} {point}");}std::thread::sleep(std::time::Duration::from_millis(5));}
        child.kill().unwrap();assert_eq!(child.wait().unwrap().signal(),Some(9));
        let committed=point=="after_commit";
        let cascade=shape=="cascade";let birth=shape=="birth";
        let base=if cascade{2_218_000+mode*100+u64::from(staged)*10}else{2_219_000+mode*100+u64::from(staged)*10+u64::from(birth)};
        let expected_revision=RevisionId::new(base+if cascade{5}else{1}+u64::from(committed));
        let cold=cont1115_bootstrap_open(&file,mode);let head=cold.snapshot().unwrap();assert_eq!(head.revision_id(),expected_revision);
        let context=head.source_semantic_context460();let registry=cold.semantic_registry();let sem=head.rowless_revision();let view=sem.non_relation_view();
        let (_,_,left,right,_)=two_relation_context();let scalar=|n|vec![Value::I64(n)];
        let mut handles=BTreeMap::<u128,Vec<(usize,u64)>>::new();
        for line in std::fs::read_to_string(marker.with_extension("handles")).unwrap().lines(){let mut parts=line.split_whitespace();let rel=parts.next().unwrap().parse().unwrap();let slot=parts.next().unwrap().parse().unwrap();let generation=parts.next().unwrap().parse().unwrap();assert!(parts.next().is_none());handles.entry(rel).or_default().push((slot,generation));}
        let check_relation=|relation:SemanticId,expected:Vec<Vec<Value>>,old_ranks:&[usize]|{
            let actual=head.physical_direct_root().relation(relation).unwrap().ordered().unwrap();assert_eq!(actual.iter().map(|(_,r)|r.clone()).collect::<Vec<_>>(),expected,"relation {relation:?}");
            let before=handles.get(&relation.raw()).unwrap();for (index,&rank) in old_ranks.iter().enumerate(){assert_eq!((actual[index].0.slot,actual[index].0.generation),before[rank]);}
        };
        if cascade{
            let kinds=[sid(base+1),sid(base+2),sid(base+3)];let objects=[sid(base+4),sid(base+5),sid(base+6)];let edges=[sid(base+7),sid(base+8)];let bag=sid(base+9);let fields=[sid(base+20),sid(base+21),sid(base+22)];
            let entities=std::array::from_fn::<_,2,_>(|chain|std::array::from_fn::<_,3,_>(|i|EntityId::new(u128::from(base+30+chain as u64*3+i as u64))));
            let hist=|i:usize,c:usize|Value::HistoricalEntityId{entity_type:kinds[i],id:entities[c][i]};
            let mut expected_fields=BTreeMap::new();let mut expected_entities=BTreeSet::new();
            for i in 0..3{let ranks=(0..2).filter(|&c|!committed||i==0||c==1).collect::<Vec<_>>();for c in 0..2{let exists=ranks.contains(&c);let e=entities[c][i];assert_eq!(sem.dense_type_extents().contains(e,kinds[i]),exists);if exists{expected_entities.insert(e);expected_fields.insert((fields[i],e),Value::I64(10+i as i64+if committed&&i==0&&c==0{100}else{0}));}}
                check_relation(objects[i],ranks.iter().map(|&c|vec![hist(i,c)]).collect(),&ranks);
            }
            let ranks=if committed{vec![1]}else{vec![0,1]};for i in 0..2{check_relation(edges[i],ranks.iter().map(|&c|vec![hist(i,c),hist(i+1,c)]).collect(),&ranks);}
            let bag_ranks=if committed{vec![2,3]}else{vec![0,1,2,3]};let expected_bag=bag_ranks.iter().map(|&rank|vec![hist(1,rank/2),hist(2,rank/2)]).collect::<Vec<_>>();check_relation(bag,expected_bag.clone(),&bag_ranks);
            assert_eq!(view.lifecycle.entities.iter().copied().collect::<BTreeSet<_>>(),expected_entities);assert_eq!(view.lifecycle.roots.iter().copied().collect::<BTreeSet<_>>(),expected_entities);assert_eq!(view.fields.iter().map(|(k,v)|(*k,v.clone())).collect::<BTreeMap<_,_>>(),expected_fields);
            let mut expected_right=vec![scalar(7),scalar(8)];if committed{expected_right.push(scalar(90));}check_relation(right,expected_right,&[0,1]);check_relation(left,vec![scalar(7),scalar(8),scalar(9)],&[0,1,2]);
            let mat=kernel_types::MaterializationId::new(u128::from(base+45));assert_eq!(head.materialization(mat).unwrap().output_value(context,registry).unwrap().rows(),expected_bag.as_slice());
            let mat=kernel_types::MaterializationId::new(u128::from(base+44));assert_eq!(head.materialization(mat).unwrap().output_value(context,registry).unwrap().rows(),&[scalar(2)]);
        }else{
            let kind=sid(base+1);let object=sid(base+2);let field=sid(base+3);let reference=sid(base+6);let survivor=EntityId::new(u128::from(base+30));let entity=EntityId::new(u128::from(base+31));let exists=if committed{birth}else{!birth};
            let hist=|id|Value::HistoricalEntityId{entity_type:kind,id};let row=|id,n|vec![hist(id),Value::I64(n),hist(survivor)];let live=Value::LiveEntityRef{entity_type:kind,id:survivor};
            let mut expected=vec![row(survivor,1)];if exists{expected.push(row(entity,2));}let old_ranks=if !birth&&!committed{vec![0,1]}else{vec![0]};check_relation(object,expected.clone(),&old_ranks);
            assert_eq!(view.lifecycle.entities.len(),1+usize::from(exists));assert_eq!(view.lifecycle.roots.len(),1+usize::from(exists));assert_eq!(sem.dense_type_extents().contains(entity,kind),exists);assert_eq!(view.fields.get(&(field,entity)),exists.then_some(&Value::I64(2)));assert_eq!(view.fields.get(&(reference,entity)),exists.then_some(&live));assert_eq!(view.fields.get(&(reference,survivor)),Some(&live));
            let mat=kernel_types::MaterializationId::new(u128::from(base+40));assert_eq!(head.materialization(mat).unwrap().output_value(context,registry).unwrap().rows(),expected.as_slice());check_relation(left,vec![scalar(7),scalar(8),scalar(9)],&[0,1,2]);check_relation(right,vec![scalar(7),scalar(8)],&[0,1]);
        }
        assert!(head.violation_state().is_zero());let reader=PinnedDirectRelationRead::bind(head.physical_direct_root(),head.revision_id()).unwrap();let rebuilt=kernel_revision::RowlessRevisionCandidate::build_checkpoint_from_admitted_source(sem.id(),context,registry,sem.clone_non_relation_state(),&reader).unwrap();assert!(sem.dense_type_extents().equivalent_memberships1052(rebuilt.dense_type_extents()));
        let tx=ClientTransactionId::new(u128::from(base+if cascade{80}else{70}));let attempted_revision=RevisionId::new(base+if cascade{6}else{2});
        if committed{let effects=cold.revision_history(attempted_revision).unwrap().unwrap();assert!(effects.iter().any(|effect|effect.transaction_id==tx));}else{assert!(cold.revision_history(attempted_revision).unwrap().is_none());}
        drop(head);drop(cold);let reopened=cont1115_bootstrap_open(&file,mode);assert_eq!(reopened.snapshot().unwrap().revision_id(),expected_revision);drop(reopened);std::fs::remove_dir_all(dir).unwrap();
        println!("I0018 crash mode={mode} staged={staged} shape={shape} point={point} recovery PASS");
    }}}}
}

#[test]
fn ingress_i0018_duplicate_support_profile(){for count in [32,128]{ingress_i0018_stale_cascade_case(0,true,None,count);}}

fn cont1215_object_group_case(mode:u64, lease:Option<bool>, crash_point:Option<&str>, prefixed:bool) {
    use kernel_schema::ObjectDef;
    let base=2_215_000+mode*100+lease.map_or(0, |staged| 10+u64::from(staged));
    let (mut context,mut registry,left,right,eq)=two_relation_context();
    let (kind,object,field,identity,id_eq)=(sid(base+1),sid(base+2),sid(base+3),sid(base+4),sid(base+5));
    let reference=sid(base+6);
    let digest=registry.install_equivalence(EquivalenceModule::HistoricalEntityIdExact(kind));context.environment.pin_module(id_eq,digest);
    let define=|schema:&mut Schema|{
        schema.define_field(FieldDef{id:field,owner:kind,value:TypeExpr::Scalar(ScalarType::I64)}).unwrap();
        schema.define_field(FieldDef{id:reference,owner:kind,value:TypeExpr::Scalar(ScalarType::LiveEntityRef(kind))}).unwrap();
        schema.define_relation_with_column_ids(RelationDef{id:object,columns:vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(kind)),TypeExpr::Scalar(ScalarType::I64),TypeExpr::Scalar(ScalarType::HistoricalEntityId(kind))],semantics:RelationSemantics::Set{column_equivalences:vec![id_eq,eq,id_eq]}},vec![identity,field,reference]).unwrap();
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
    let live=Value::LiveEntityRef{entity_type:kind,id:survivor};
    let row=|id|vec![Value::HistoricalEntityId{entity_type:kind,id},Value::I64(if id==survivor{1}else{2}),Value::HistoricalEntityId{entity_type:kind,id:survivor}];
    let scalar=|v|vec![Value::I64(v)];
    let mat=kernel_types::MaterializationId::new(u128::from(base+40));
    let specs=[RuntimeMaterializationSpec{id:mat,query:RelExpr::Scan(object)}];
    let mut state=kernel_model::DatabaseState::default();
    for id in [survivor]{
        state.lifecycle.entities.insert(id);state.lifecycle.roots.insert(id);state.model.carriers.entry(kind).or_default().insert(id);state.model.fields.insert((field,id),Value::I64(if id==survivor{1}else{2}));
        state.model.fields.insert((reference,id),live.clone());state.model.relations.entry(object).or_default().push(row(id));
    }
    for r in [left,right]{state.model.relations.insert(r,vec![scalar(7),scalar(8)]);}
    let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (&rel,rows) in &state.model.relations{physical.install(rel,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows.iter().cloned().collect())).unwrap();layouts.insert(rel,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,state).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let dir=durable_test_dir(&format!("cont1215-object-{mode}-{lease:?}"));let worker=std::env::var_os("CONT1216_OBJECT_PATH");let file=worker.as_ref().map(std::path::PathBuf::from).unwrap_or_else(||if mode==0{dir.clone()}else{dir.with_extension("cfmd")});
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let native=if worker.is_some(){cont1115_bootstrap_open(&file,mode)}else{let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();full.into_rowless_authority().unwrap()};
    let old=native.snapshot().unwrap();
    let entity_row=|value|vec![Value::HistoricalEntityId{entity_type:kind,id:entity},Value::I64(value),Value::HistoricalEntityId{entity_type:kind,id:survivor}];
    let mut before=old.rowless_revision().clone_non_relation_state();
    let mut model_deltas=Vec::new();
    for value in [Some(2),Some(3),None,Some(4)] {
        let mut after=before.clone();let next=after.non_relation_mut();
        if let Some(value)=value {
            next.lifecycle.entities.insert(entity);next.lifecycle.roots.insert(entity);next.carriers.get_mut(&kind).unwrap().insert(entity);
            next.fields.insert((field,entity),Value::I64(value));next.fields.insert((reference,entity),live.clone());
        }else{
            next.lifecycle.entities.remove(&entity);next.lifecycle.roots.remove(&entity);next.carriers.get_mut(&kind).unwrap().remove(&entity);
            next.fields.remove(&(field,entity));next.fields.remove(&(reference,entity));
        }
        model_deltas.push(DurableModelDelta::between_nonrelation(before.view(),after.view()));before=after;
    }
    let ty=RelExpr::Scan(object).typecheck(&context,&registry).unwrap();
    let edits:Vec<_>=[(None,Some(2)),(Some(2),Some(3)),(Some(3),None),(None,Some(4))].into_iter().map(|(old,new)|RelationDelta{removed:old.map(&entity_row).into_iter().collect(),inserted:new.map(&entity_row).into_iter().collect(),result_type:ty.clone()}).collect();
    let annotations=|value,full|{
        let mut fields=vec![kernel_durability::DurableObjectFieldWrite{owner:entity,field,value:Value::I64(value)}];
        if full{fields.push(kernel_durability::DurableObjectFieldWrite{owner:entity,field:reference,value:live.clone()});}
        fields.sort_by_key(|w|(w.owner,w.field));fields
    };
    let submit=|db:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>, invalid:bool, prefix:usize|{
        let writes=[annotations(2,true),annotations(3,false),vec![],annotations(if invalid{5}else{4},true)];
        let entries=(0..4).map(|i|vec![RevisionRelationMutation{relation:object,delta:&edits[i],object_field_writes:&writes[i],authorization:kernel_durability::DurableRelationAuthorization{relation_write:true,object_create:i==0||i==3,object_delete:i==2,..Default::default()}}]).collect::<Vec<_>>();
        let observations=(0..4).map(|i| {
            if !prefixed {return Vec::new();}
            let mut model=kernel_model::FiniteModel::default();
            let rows=if i==2{vec![row(survivor)]}else{vec![row(survivor),entity_row([2,3,0,4][i])]};
            model.relations.insert(object,rows);
            let revision=RevisionId::new(base+i as u64);
            let mut plan=MaterializedRelPlanState::build(&RelExpr::Scan(object),&model,&context,&registry).unwrap();plan.bind_revision(revision).unwrap();
            let literal=kernel_durability::DurableRelationMutation{relation:object,inserted:edits[i].inserted.clone(),removed:edits[i].removed.clone(),object_field_writes:writes[i].clone(),authorization:entries[i][0].authorization};
            vec![RuntimeRelationalCausalObservation{observation_id:1,observed_revision:revision,intent_prefix:kernel_durability::DurableIntentPrefix::empty().append(vec![literal]),capsule:kernel_query::RelCausalCapsule::capture(&plan).unwrap(),plan_factor_count_proof700:None,multi_root_count_proof703:None,mixed_count_sum_proof707:None,forest_cohort_receipt732:None}]
        }).collect::<Vec<_>>();
        let members=(0..4).map(|i|crate::RevisionGroupMember1214{transaction_id:ClientTransactionId::new(u128::from(base+50+i as u64)),target_revision:RevisionId::new(base+i as u64+1),mutations:&entries[i],model_delta:Some(&model_deltas[i]),cascade:false, historical_inverse1217: None, guard1219: None, relational1219: &observations[i], observation_formation1227: None}).collect::<Vec<_>>();
        db.commit_revision_group1214(RevisionId::new(base),context.revision(),&members[..prefix],crate::RevisionGroupAdmission1215::Reject)
    };
    let check=|db:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>, committed:bool,migrated:bool|{
        let snap=db.snapshot().unwrap();let view=snap.rowless_revision().non_relation_view();
        assert_eq!(snap.revision_id(),RevisionId::new(base+if committed{4}else{0}+u64::from(migrated)));
        assert_eq!(view.lifecycle.entities.contains(&entity),committed);
        assert_eq!(view.fields.get(&(field,entity)),committed.then_some(&Value::I64(4)));
        assert_eq!(view.fields.get(&(reference,entity)),committed.then_some(&live));
        let expected=if committed{vec![row(survivor),entity_row(4)]}else{vec![row(survivor)]};
        let actual=snap.physical_direct_root().relation(object).unwrap().ordered().unwrap();
        assert_eq!(actual[0].0,old.physical_direct_root().relation(object).unwrap().ordered().unwrap()[0].0);
        assert_eq!(actual.into_iter().map(|(_,r)|r).collect::<Vec<_>>(),expected);
        assert_eq!(snap.materialization(mat).unwrap().output_value(if migrated{&target}else{&context},&registry).unwrap().rows(),expected.as_slice());
        assert!(snap.violation_state().is_zero());
    };
    if worker.is_some(){
        let result=submit(&native,false,4);
        if std::env::var("CFMD_CONT1168_GROUP_FAULT").unwrap()=="uncertain" {
            assert!(matches!(result,Err(DurableRuntimeCommitError::CommitDurabilityUncertain(_))),"{result:?}");assert!(native.snapshot().is_err());return;
        }
        panic!("missed object crash boundary: {result:?}");
    }
    #[cfg(target_os="linux")]
    if let Some(point)=crash_point{
        drop(native);
        let marker=file.with_extension("group1216-marker");
        let mut child=std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact","tests::cont1216_object_crash_worker","--nocapture"])
            .env("CONT1216_OBJECT_PATH",&file).env("CONT1216_OBJECT_MODE",mode.to_string())
            .env("CFMD_CONT1168_GROUP_FAULT",point).env("CFMD_CONT1168_GROUP_MARKER",&marker).spawn().unwrap();
        if point=="uncertain"{assert!(child.wait().unwrap().success());}else{
            let until=std::time::Instant::now()+std::time::Duration::from_secs(30);
            while !marker.is_file(){if let Some(status)=child.try_wait().unwrap(){panic!("object group child exited {mode}/{point}: {status}");}if std::time::Instant::now()>=until{child.kill().unwrap();child.wait().unwrap();panic!("object marker timeout");}std::thread::sleep(std::time::Duration::from_millis(5));}
            child.kill().unwrap();use std::os::unix::process::ExitStatusExt;assert_eq!(child.wait().unwrap().signal(),Some(9));std::fs::remove_file(marker).unwrap();
        }
        let cold=cont1115_bootstrap_open(&file,mode);let committed=matches!(point,"after_sync"|"uncertain");
        check(&cold,committed,false);
        assert!(submit(&cold,false,4).unwrap().iter().all(|o|if committed{matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})}else{matches!(o,DurableRuntimeCommitOutcome::Committed(_))}));
        check(&cold,true,false);
        assert!(submit(&cold,false,3).is_err());assert!(submit(&cold,true,4).is_err());
        drop(cold);let cold=cont1115_bootstrap_open(&file,mode);check(&cold,true,false);drop(cold);cont1168_group_cleanup(&file,mode);
        println!("CONT1216_OBJECT_CRASH mode={mode} point={point} committed={committed} PASS");return;
    }
    let execute=|db:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{
        let remaining=db.test_lease_remaining1098();let before_graph=db.test_nonlinear_lease1107();let debt=db.test_physical_debt1114();
        assert!(submit(db,true,4).is_err());check(db,false,false);
        assert_eq!(db.test_lease_remaining1098(),remaining);assert_eq!(db.test_nonlinear_lease1107(),before_graph);assert_eq!(db.test_physical_debt1114(),debt);
        let result=submit(db,false,4);assert!(result.as_ref().is_ok_and(|r|r.len()==4&&r.iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::Committed(_)))),"object group: {result:?}");
        check(db,true,false);
        let after=db.test_lease_remaining1098();if let Some(before)=remaining{let after=after.unwrap();assert_eq!(after.0,before.0-4);assert!(after.1<before.1&&after.2<before.2&&after.3<before.3);println!("CONT1215_OBJECT_CREDIT mode={mode} lease={lease:?} coordinates={} bytes={} work={}",before.1-after.1,before.2-after.2,before.3-after.3);}
        assert!(submit(db,false,4).unwrap().iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));
        assert!(submit(db,false,3).is_err());assert!(submit(db,true,4).is_err());assert_eq!(db.test_lease_remaining1098(),after);
    };
    if let Some(staged)=lease{
        let mut attempts=0;
        native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+90)),&context,&program,&complement,5,staged,|attempt,_|{attempts+=1;if attempt==0{execute(&native);}}).unwrap();
        assert_eq!(attempts,2);check(&native,true,true);
    }else{execute(&native);}
    assert!(!old.rowless_revision().non_relation_view().lifecycle.entities.contains(&entity));
    drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);check(&cold,true,lease.is_some());
    assert!(submit(&cold,false,4).unwrap().iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));
    if lease.is_none(){
        assert_eq!(cold.release_causal_history_rowless938().unwrap().unwrap().base_revision,RevisionId::new(base+4));
        cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);
        let cold=cont1115_bootstrap_open(&file,mode);check(&cold,true,false);
        assert!(submit(&cold,false,4).unwrap().iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));assert!(submit(&cold,true,4).is_err());drop(cold);
    }else if prefixed {
        cold.checkpoint_rowless458().unwrap();
        cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);
        let cold=cont1115_bootstrap_open(&file,mode);check(&cold,true,true);
        assert!(submit(&cold,false,4).unwrap().iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));assert!(submit(&cold,true,4).is_err());drop(cold);
    }else{drop(cold);}
    if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("CONT1215_OBJECT_GROUP mode={mode} lease={lease:?} prefixed={prefixed} PASS");
}
#[test]
fn cont1215_object_group_storage_matrix(){for mode in 0..3{cont1215_object_group_case(mode,None,None,false);}}
#[test]
fn cont1215_object_group_lease_matrix(){for mode in 0..3{for staged in [false,true]{cont1215_object_group_case(mode,Some(staged),None,false);}}}

#[cfg(target_os="linux")]
#[test]
fn cont1216_object_crash_worker(){if std::env::var_os("CONT1216_OBJECT_PATH").is_some(){cont1215_object_group_case(std::env::var("CONT1216_OBJECT_MODE").unwrap().parse().unwrap(),None,None,false);}}
#[cfg(target_os="linux")]
#[test]
fn cont1216_object_crash_matrix(){for mode in 0..3{for point in ["before_write","torn_body","torn_root","after_sync","uncertain"]{cont1215_object_group_case(mode,None,Some(point),false);}}}

#[test]
fn cont1227_object_prefix_storage_matrix(){for mode in 0..3{cont1215_object_group_case(mode,None,None,true);}}
#[test]
fn cont1227_object_prefix_lease_matrix(){for mode in 0..3{for staged in [false,true]{cont1215_object_group_case(mode,Some(staged),None,true);}}}

fn cont1215_cascade_group_case(mode:u64, lease:Option<bool>, crash_point:Option<&str>) {
    let bag_count=4;
    use kernel_schema::{ObjectDef, OwnedRelationshipDef, OrphanPolicyDef};
    let base=2_216_000+mode*100+lease.map_or(0, |staged|10+u64::from(staged));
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
    state.model.relations.insert(bag,(0..2).flat_map(|c|vec![bag_row(c);bag_count]).collect());
    for r in [left,right]{state.model.relations.insert(r,vec![rows_i64(7),rows_i64(8)]);}
    let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (&rel,rows) in &state.model.relations{physical.install(rel,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows.iter().cloned().collect())).unwrap();layouts.insert(rel,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,state).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let dir=durable_test_dir(&format!("cont1215-cascade-group-{mode}-{lease:?}"));let worker=std::env::var_os("CONT1215_CASCADE_PATH");let file=worker.as_ref().map(std::path::PathBuf::from).unwrap_or_else(||if mode==0{dir.clone()}else{dir.with_extension("cfmd")});
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let native=if worker.is_some(){cont1115_bootstrap_open(&file,mode)}else{let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();full.into_rowless_authority().unwrap()};let initial=native.snapshot().unwrap();
    let relation_delta=|relation,inserted,removed|RelationDelta{inserted,removed,result_type:RelExpr::Scan(relation).typecheck(&context,&registry).unwrap()};
    let auth=kernel_durability::DurableRelationAuthorization{relation_write:true,..Default::default()};
    let check=|bundle:&RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,step:usize,migrated:bool,independent:bool|{
        let sem=bundle.rowless_revision();let view=sem.non_relation_view();let live=|chain|chain>=step;
        let mut expected_fields=BTreeMap::new();let mut expected_entities=BTreeSet::new();
        for i in 0..3 {for chain in 0..2 {let e=entities[chain][i];let exists=i==0||live(chain);
            assert_eq!(view.lifecycle.entities.contains(&e),exists);assert_eq!(view.lifecycle.roots.contains(&e),exists);assert_eq!(sem.dense_type_extents().contains(e,kinds[i]),exists);
            if exists{expected_fields.insert((fields[i],e),Value::I64(10+i as i64+if i==0&&chain<step{100}else{0}));expected_entities.insert(e);}
        }}
        assert_eq!(view.lifecycle.entities.iter().copied().collect::<BTreeSet<_>>(),expected_entities);
        assert_eq!(view.fields.iter().map(|(k,v)|(*k,v.clone())).collect::<BTreeMap<_,_>>(),expected_fields);
        let rows=|rel|bundle.physical_direct_root().relation(rel).unwrap().ordered().unwrap();
        for i in 0..3{let expected=(0..2).filter(|&c|i==0||live(c)).map(|c|object_row(i,c)).collect::<Vec<_>>();assert_eq!(rows(objects[i]).into_iter().map(|(_,r)|r).collect::<Vec<_>>(),expected);}
        for i in 0..2{let expected=(0..2).filter(|&c|live(c)).map(|c|edge_row(i,c)).collect::<Vec<_>>();assert_eq!(rows(edges[i]).into_iter().map(|(_,r)|r).collect::<Vec<_>>(),expected);}
        let mut expected_right=vec![rows_i64(7),rows_i64(8)];for c in 0..step{expected_right.push(rows_i64(90+c as i64));}if migrated{expected_right=expected_right.iter().cloned().chain(expected_right.iter().cloned()).collect();}assert_eq!(rows(right).into_iter().map(|(_,r)|r).collect::<Vec<_>>(),expected_right);
        let expected=(0..2).filter(|&c|live(c)).flat_map(|c|vec![bag_row(c);bag_count]).collect::<Vec<_>>();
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
    let extra=[relation_delta(right,vec![rows_i64(90)],vec![]),relation_delta(right,vec![rows_i64(91)],vec![])];
    let edits=|chain:usize|[RevisionRelationMutation{relation:edges[0],delta:&deltas[chain],authorization:auth,object_field_writes:&[]},RevisionRelationMutation{relation:right,delta:&extra[chain],authorization:auth,object_field_writes:&[]}];
    let model=|pin:&RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,chain:usize|{let mut next=pin.rowless_revision().clone_non_relation_state();next.non_relation_mut().fields.insert((fields[0],entities[chain][0]),Value::I64(110));DurableModelDelta::between_nonrelation(pin.rowless_revision().non_relation_view(),next.view())};
    let tx=|chain:usize|ClientTransactionId::new(u128::from(base+80+chain as u64));
    let models=[model(&initial,0),model(&initial,1)];
    let submit=|db:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,invalid:bool,cascade:bool,prefix:usize|{
        let requested=[edits(0),edits(if invalid{0}else{1})];
        let members=(0..2).map(|i|crate::RevisionGroupMember1214{transaction_id:tx(i),target_revision:RevisionId::new(base+i as u64+1),mutations:&requested[i],model_delta:Some(&models[i]),cascade, historical_inverse1217: None, guard1219: None, relational1219: &[], observation_formation1227: None}).collect::<Vec<_>>();
        db.commit_revision_group1214(RevisionId::new(base),context.revision(),&members[..prefix],crate::RevisionGroupAdmission1215::Reject)
    };
    if worker.is_some(){
        let result=submit(&native,false,true,2);
        if std::env::var("CFMD_CONT1168_GROUP_FAULT").unwrap()=="uncertain" {
            assert!(matches!(result,Err(DurableRuntimeCommitError::CommitDurabilityUncertain(_))),"{result:?}");assert!(native.snapshot().is_err());return;
        }
        panic!("missed cascade crash boundary: {result:?}");
    }
    #[cfg(target_os="linux")]
    if let Some(point)=crash_point{
        drop(native);
        let marker=file.with_extension("group1215-marker");
        let mut child=std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact","tests::cont1215_cascade_crash_worker","--nocapture"])
            .env("CONT1215_CASCADE_PATH",&file).env("CONT1215_CASCADE_MODE",mode.to_string())
            .env("CFMD_CONT1168_GROUP_FAULT",point).env("CFMD_CONT1168_GROUP_MARKER",&marker).spawn().unwrap();
        if point=="uncertain"{assert!(child.wait().unwrap().success());}else{
            let until=std::time::Instant::now()+std::time::Duration::from_secs(30);
            while !marker.is_file(){if let Some(status)=child.try_wait().unwrap(){panic!("cascade group child exited {mode}/{point}: {status}");}if std::time::Instant::now()>=until{child.kill().unwrap();child.wait().unwrap();panic!("cascade marker timeout");}std::thread::sleep(std::time::Duration::from_millis(5));}
            child.kill().unwrap();use std::os::unix::process::ExitStatusExt;assert_eq!(child.wait().unwrap().signal(),Some(9));std::fs::remove_file(marker).unwrap();
        }
        let cold=cont1115_bootstrap_open(&file,mode);let committed=matches!(point,"after_sync"|"uncertain");
        assert_eq!(cold.snapshot().unwrap().revision_id(),RevisionId::new(base+if committed{2}else{0}));check(cold.snapshot().unwrap().root(),if committed{2}else{0},false,false);
        let outcomes=submit(&cold,false,true,2).unwrap();assert!(outcomes.iter().all(|o|if committed{matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})}else{matches!(o,DurableRuntimeCommitOutcome::Committed(_))}));
        check(cold.snapshot().unwrap().root(),2,false,false);drop(cold);cont1168_group_cleanup(&file,mode);
        println!("CONT1215_CASCADE_CRASH mode={mode} point={point} committed={committed} PASS");return;
    }
    let execute=|db:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{
        let before=db.test_lease_remaining1098();let graph=db.test_nonlinear_lease1107();let debt=db.test_physical_debt1114();
        assert!(submit(db,true,true,2).is_err());assert!(submit(db,false,false,2).is_err());
        check(db.snapshot().unwrap().root(),0,false,false);assert_eq!(db.snapshot().unwrap().revision_id(),RevisionId::new(base));
        assert_eq!(db.test_lease_remaining1098(),before);assert_eq!(db.test_nonlinear_lease1107(),graph);assert_eq!(db.test_physical_debt1114(),debt);
        let committed=submit(db,false,true,2);assert!(committed.as_ref().is_ok_and(|r|r.len()==2&&r.iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::Committed(_)))),"cascade group {committed:?}");
        check(db.snapshot().unwrap().root(),2,false,false);
        let after=db.test_lease_remaining1098();if let Some(before)=before{let after=after.unwrap();assert_eq!(after.0,before.0-2);assert!(after.1<before.1&&after.2<before.2&&after.3<before.3);println!("CONT1215_CASCADE_CREDIT mode={mode} lease={lease:?} coordinates={} bytes={} work={}",before.1-after.1,before.2-after.2,before.3-after.3);}
        assert!(submit(db,false,true,2).unwrap().iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));
        assert!(submit(db,false,true,1).is_err());assert!(submit(db,false,false,2).is_err());assert!(submit(db,true,true,2).is_err());assert_eq!(db.test_lease_remaining1098(),after);
    };
    if let Some(staged)=lease{let mut attempts=0;native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+90)),&context,&program,&complement,5,staged,|attempt,_|{attempts+=1;if attempt==0{execute(&native);}}).unwrap();assert_eq!(attempts,2);check(native.snapshot().unwrap().root(),2,true,false);}else{execute(&native);}
    check(initial.root(),0,false,false);drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);check(cold.snapshot().unwrap().root(),2,lease.is_some(),false);
    assert!(submit(&cold,false,true,2).unwrap().iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));
    if lease.is_none(){assert_eq!(cold.release_causal_history_rowless938().unwrap().unwrap().base_revision,RevisionId::new(base+2));cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,mode);check(cold.snapshot().unwrap().root(),2,false,false);assert!(submit(&cold,false,true,2).unwrap().iter().all(|o|matches!(o,DurableRuntimeCommitOutcome::AlreadyCommitted{..})));assert!(submit(&cold,false,false,2).is_err());drop(cold);}else{drop(cold);}
    if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("CONT1215_CASCADE_GROUP mode={mode} lease={lease:?} PASS");
}
#[test]
fn cont1215_cascade_group_storage_matrix(){for mode in 0..3{cont1215_cascade_group_case(mode,None,None);}}
#[test]
fn cont1215_cascade_group_lease_matrix(){for mode in 0..3{for staged in [false,true]{cont1215_cascade_group_case(mode,Some(staged),None);}}}

#[cfg(target_os="linux")]
#[test]
fn cont1215_cascade_crash_worker(){if std::env::var_os("CONT1215_CASCADE_PATH").is_some(){cont1215_cascade_group_case(std::env::var("CONT1215_CASCADE_MODE").unwrap().parse().unwrap(),None,None);}}
#[cfg(target_os="linux")]
#[test]
fn cont1215_cascade_crash_matrix(){for mode in 0..3{for point in ["before_write","torn_body","torn_root","after_sync","uncertain"]{cont1215_cascade_group_case(mode,None,Some(point));}}}
