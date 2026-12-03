fn ingress_i0017_reference_prefix_case(mode: u64, staged: bool, incidence: bool, baseline_negative: bool, crash_file: Option<&std::path::Path>) {
    use kernel_schema::{ObjectDef, OwnedRelationshipDef, OrphanPolicyDef};
    let base = 2_219_000 + mode * 100 + u64::from(staged) * 10 + u64::from(incidence) * 1000;
    let (mut context, mut registry, left, right, eq) = two_relation_context();
    let (kind, field, object, identity, historical_eq, reference_eq, prefix_relation, incident_relation) =
        (sid(base+1),sid(base+2),sid(base+3),sid(base+4),sid(base+5),sid(base+6),sid(base+7),sid(base+8));
    let entities = std::array::from_fn::<_,3,_>(|i| EntityId::new(u128::from(base+20+i as u64)));
    let digest = registry.install_equivalence(EquivalenceModule::HistoricalEntityIdExact(kind));
    context.environment.pin_module(historical_eq,digest);
    let digest = registry.install_equivalence(EquivalenceModule::LiveEntityIdExact(kind));
    context.environment.pin_module(reference_eq,digest);
    let define = |schema: &mut Schema| {
        schema.define_field(FieldDef { id: field, owner: kind, value: TypeExpr::Scalar(ScalarType::I64) }).unwrap();
        schema.define_relation_with_column_ids(RelationDef { id: object,
            columns: vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(kind))],
            semantics: RelationSemantics::Set { column_equivalences: vec![historical_eq] } }, vec![identity]).unwrap();
        schema.define_object(ObjectDef { relation: object, entity_type: kind, identity_column: identity }).unwrap();
        schema.define_relation(RelationDef { id: prefix_relation,
            columns: vec![TypeExpr::Scalar(if incidence { ScalarType::HistoricalEntityId(kind) } else { ScalarType::LiveEntityRef(kind) }), TypeExpr::Scalar(ScalarType::I64)],
            semantics: RelationSemantics::Set { column_equivalences: vec![if incidence { historical_eq } else { reference_eq },eq] } }).unwrap();
        if incidence { schema.define_owned_relationship(OwnedRelationshipDef { relation:prefix_relation,target_relation:object,
            target_column:sid(1), orphan_policy:OrphanPolicyDef::DeleteIfUnowned }).unwrap(); }
        schema.define_relation(RelationDef { id:incident_relation, columns:vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(kind)),TypeExpr::Scalar(ScalarType::I64)],
            semantics:RelationSemantics::Bag { column_equivalences:vec![historical_eq,eq] } }).unwrap();
    };
    define(&mut context.schema);
    let mut target = context.clone();target.schema=Schema::new(SchemaRevisionId::new(base+1));define(&mut target.schema);
    for (i,r) in [left,right].into_iter().enumerate(){target.schema.define_relation_with_column_ids(context.schema.relation(r).unwrap().clone(),vec![sid(base+40+i as u64)]).unwrap();}
    let row = |n| vec![Value::I64(n)];
    let historical=|id| Value::HistoricalEntityId{entity_type:kind,id};
    let prefix_row=|id,n|vec![if incidence {historical(id)} else {Value::LiveEntityRef{entity_type:kind,id}},Value::I64(n)];
    let incident_row=|id,n|vec![historical(id),Value::I64(n)];
    let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],vec![
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:left,transform:RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(left)),column:0,value:Value::I64(7),equivalence:eq}}),
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:right,transform:RelExpr::Union{left:Box::new(RelExpr::Scan(right)),right:Box::new(RelExpr::Scan(right))}}),
    ]);
    program.verify(&context,&registry).unwrap();
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+42)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+43)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let mat=kernel_types::MaterializationId::new(u128::from(base+44));
    let join=|a,b|RelExpr::JoinEq{left:Box::new(a),right:Box::new(b),left_column:0,right_column:0,equivalence:eq};
    let prefix_mat=kernel_types::MaterializationId::new(u128::from(base+45));
    let specs=[RuntimeMaterializationSpec{id:mat,query:RelExpr::Group{input:Box::new(join(join(RelExpr::Scan(left),RelExpr::Scan(right)),RelExpr::Scan(right))),group_columns:vec![],group_equivalences:vec![],aggregate:AggregateSpec::Count{result_equivalence:eq}}},RuntimeMaterializationSpec{id:prefix_mat,query:RelExpr::Scan(prefix_relation)}];
    let mut state=kernel_model::DatabaseState::default();
    for id in entities {state.lifecycle.entities.insert(id);state.lifecycle.roots.insert(id);state.model.carriers.entry(kind).or_default().insert(id);state.model.fields.insert((field,id),Value::I64(1));}
    state.model.relations.insert(object,entities.iter().map(|id|vec![historical(*id)]).collect());
    let initial_prefix=if incidence {vec![prefix_row(entities[1],1),prefix_row(entities[2],1)]} else {vec![prefix_row(entities[0],1),prefix_row(entities[1],1),prefix_row(entities[2],1)]};
    state.model.relations.insert(prefix_relation,initial_prefix.clone());state.model.relations.insert(incident_relation,vec![incident_row(entities[2],0)]);
    for r in [left,right]{state.model.relations.insert(r,vec![row(7),row(8)]);}
    let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (&rel,rows) in &state.model.relations{physical.install(rel,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows.iter().cloned().collect())).unwrap();layouts.insert(rel,LayoutBinding::RECOVERY_ROW_STORE);}
    let make_observation=|formation_revision, observation_id|{
        let mutation=kernel_durability::DurableRelationMutation{relation:prefix_relation,inserted:vec![prefix_row(entities[0],2)],removed:vec![],object_field_writes:vec![],authorization:Default::default()};
        let prefix=kernel_durability::DurableIntentPrefix::empty().append(vec![mutation]);
        let mut virtual_model=state.model.clone();virtual_model.relations.get_mut(&prefix_relation).unwrap().push(prefix_row(entities[0],2));
        let mut plan=MaterializedRelPlanState::build(&RelExpr::Scan(prefix_relation),&virtual_model,&context,&registry).unwrap();plan.bind_revision(formation_revision).unwrap();
        RuntimeRelationalCausalObservation{observation_id,observed_revision:formation_revision,intent_prefix:prefix,capsule:kernel_query::RelCausalCapsule::capture(&plan).unwrap(),plan_factor_count_proof700:None,multi_root_count_proof703:None,mixed_count_sum_proof707:None,forest_cohort_receipt732:None}
    };
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,state.clone()).unwrap();
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let dir=durable_test_dir(&format!("ingress-i0017-{mode}-{staged}-{incidence}"));let file=crash_file.map(std::path::Path::to_path_buf).unwrap_or_else(||if mode==0{dir.clone()}else{dir.with_extension("cfmd")});
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let initial=native.snapshot().unwrap();let bad=make_observation(initial.revision_id(),17);
    let initial_handles=initial.physical_direct_root().relation(prefix_relation).unwrap().ordered().unwrap();
    let delta=|relation,inserted,removed|RelationDelta{inserted,removed,result_type:RelExpr::Scan(relation).typecheck(&context,&registry).unwrap()};
    let auth=kernel_durability::DurableRelationAuthorization{relation_write:true,..Default::default()};
    let mutate=|tx:u64,relation,d:&RelationDelta|{let head=native.snapshot().unwrap();let edits=[RevisionRelationMutation{relation,delta:d,object_field_writes:&[],authorization:auth}];assert!(matches!(native.commit_current_schema_intent411(ClientTransactionId::new(u128::from(base+tx)),head.revision_id(),context.revision(),&edits,&DurableModelDelta::default()).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));};
    // This is an ABA in an unobserved relation and a distinct Γ class. The
    // old prefix-class certificate has no way to see this participant.
    let transient=incident_row(entities[0],9);
    mutate(70,incident_relation,&delta(incident_relation,vec![transient.clone()],vec![]));
    mutate(71,incident_relation,&delta(incident_relation,vec![],vec![transient]));
    let before_model_aba=native.snapshot().unwrap();let bad_model=make_observation(before_model_aba.revision_id(),17);
    if crash_file.is_none(){for (i,value) in [3,1].into_iter().enumerate(){
        let head=native.snapshot().unwrap();let mut next=head.rowless_revision().clone_non_relation_state();next.non_relation_mut().fields.insert((field,entities[0]),Value::I64(value));
        let d=DurableModelDelta::between_nonrelation(head.rowless_revision().non_relation_view(),next.view());
        assert!(matches!(native.commit_current_schema_intent411(ClientTransactionId::new(u128::from(base+73+i as u64)),head.revision_id(),context.revision(),&[],&d).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
    }}
    let formation=native.snapshot().unwrap();let good=make_observation(formation.revision_id(),17);
    let unrelated=incident_row(entities[2],10);
    mutate(72,incident_relation,&delta(incident_relation,vec![unrelated.clone()],vec![]));
    let change=delta(prefix_relation,vec![prefix_row(entities[0],2)],vec![]);
    let edits=[RevisionRelationMutation{relation:prefix_relation,delta:&change,object_field_writes:&[],authorization:auth}];
    let mut next=formation.rowless_revision().clone_non_relation_state();next.non_relation_mut().fields.insert((field,entities[1]),Value::I64(2));
    let model=DurableModelDelta::between_nonrelation(formation.rowless_revision().non_relation_view(),next.view());
    let tx=ClientTransactionId::new(u128::from(base+80));
    let good_request=RowlessMixedRevisionTransitionRequest465{source_revision:formation.revision_id(),source_semantic_revision:context.revision(),target_revision:RevisionId::new(formation.revision_id().raw()+1),mutations:&edits,model_delta:&model,client_guard_digest:Some(kernel_durability::ClientIntentGuardDigest::canonical(b"I0017 reference prefix")),guard_observation:None,relational_observations:std::slice::from_ref(&good),source_handle_transport:Some(crate::runtime_impl::SourceHandleTransport508{formation:&formation,coordinates:&[]})};
    let bad_request=RowlessMixedRevisionTransitionRequest465{source_revision:initial.revision_id(),source_semantic_revision:context.revision(),target_revision:RevisionId::new(initial.revision_id().raw()+1),mutations:&edits,model_delta:&model,client_guard_digest:Some(kernel_durability::ClientIntentGuardDigest::canonical(b"I0017 reference prefix")),guard_observation:None,relational_observations:std::slice::from_ref(&bad),source_handle_transport:Some(crate::runtime_impl::SourceHandleTransport508{formation:&initial,coordinates:&[]})};
    let bad_model_request=RowlessMixedRevisionTransitionRequest465{source_revision:before_model_aba.revision_id(),target_revision:RevisionId::new(before_model_aba.revision_id().raw()+1),relational_observations:std::slice::from_ref(&bad_model),source_handle_transport:Some(crate::runtime_impl::SourceHandleTransport508{formation:&before_model_aba,coordinates:&[]}),..bad_request};
    let verify=|bundle:&RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,step:usize,migrated:bool|{
        let mut expected=initial_prefix.clone();if step>=1{expected.push(prefix_row(entities[0],2));}
        let actual=bundle.physical_direct_root().relation(prefix_relation).unwrap().ordered().unwrap();
        assert_eq!(actual.iter().map(|(_,r)|r.clone()).collect::<Vec<_>>(),expected);
        assert_eq!(&actual[..initial_handles.len()],&initial_handles);
        assert_eq!(bundle.physical_direct_root().relation(incident_relation).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),vec![incident_row(entities[2],0),unrelated.clone()]);
        let view=bundle.rowless_revision().non_relation_view();for (i,id) in entities.iter().enumerate(){assert!(view.lifecycle.entities.contains(id));assert_eq!(view.fields[&(field,*id)],Value::I64(if (i==1&&step>=1)||(i==2&&step>=2){2}else{1}));}
        let ctx=if migrated{&target}else{&context};
        assert_eq!(bundle.materialization(prefix_mat).unwrap().output_value(ctx,&registry).unwrap().rows(),expected.as_slice());
        assert_eq!(bundle.materialization(mat).unwrap().output_value(ctx,&registry).unwrap().rows(),&[row(if migrated{4}else{2})]);
        assert!(bundle.violation_state().is_zero());
        let reader=PinnedDirectRelationRead::bind(bundle.physical_direct_root(),bundle.revision_id()).unwrap();
        let sem=bundle.rowless_revision();let rebuilt=kernel_revision::RowlessRevisionCandidate::build_checkpoint_from_admitted_source(sem.id(),ctx,&registry,sem.clone_non_relation_state(),&reader).unwrap();assert!(sem.dense_type_extents().equivalent_memberships1052(rebuilt.dense_type_extents()));
    };
    let mut attempts=0;
    let migration=native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+90)),&context,&program,&complement,5,staged,|attempt,candidate|{
        attempts+=1;verify(&candidate.target,attempt,true);if attempt>=2{return;}
        let head=native.snapshot().unwrap();let before=native.test_lease_remaining1098().unwrap();
        if attempt==0{
            assert_eq!(native.test_lease_building_i0005(),Some(!staged));
            if !baseline_negative { for (label,request) in [("incident",&bad_request),("model",&bad_model_request)]{
                if crash_file.is_some() && label=="model"{continue;}
                let rejected=native.commit_mixed_revision_source_issued465(tx,request);
                assert!(matches!(rejected,Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable{..})|Err(DurableRuntimeCommitError::GuardDependencyConflict(_))),"{label} ABA: {rejected:?}");
                assert_eq!(native.snapshot().unwrap().revision_id(),head.revision_id());assert_eq!(native.test_lease_remaining1098(),Some(before));
                println!("I0017 {label} ABA rejected");
            }}
            assert_eq!(native.snapshot().unwrap().revision_id(),head.revision_id());assert_eq!(native.test_lease_remaining1098(),Some(before));
            if crash_file.is_some(){
                let marker=std::env::var_os("CFMD_I0017_MARKER").unwrap();
                let handles=initial_handles.iter().map(|(h,_)|format!("{} {}\n",h.slot,h.generation)).collect::<String>();
                std::fs::write(std::path::Path::new(&marker).with_extension("handles"),handles).unwrap();
            }
            assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&good_request).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
            if baseline_negative {assert!(native.test_lease_remaining1098().is_none());return;}
            let after=native.test_lease_remaining1098().unwrap();assert_eq!(after.0,before.0-1);assert!(after.1<before.1&&after.2<before.2&&after.3<before.3);
            assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&good_request).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(native.test_lease_remaining1098(),Some(after));
            let snap=native.snapshot().unwrap();let capsule=snap.root().cont664_relational_capsule_at(snap.revision_id(),17).unwrap();assert_eq!(capsule.revision(),RevisionId::new(formation.revision_id().raw()+1));
            println!("I0017 incident ABA rejected and reference prefix accepted mode={mode} staged={staged} incidence={incidence} work={}",before.3-after.3);
        }else{
            let mut next=head.rowless_revision().clone_non_relation_state();next.non_relation_mut().fields.insert((field,entities[2]),Value::I64(2));let d=DurableModelDelta::between_nonrelation(head.rowless_revision().non_relation_view(),next.view());assert!(matches!(native.commit_current_schema_intent411(ClientTransactionId::new(u128::from(base+81)),head.revision_id(),context.revision(),&[],&d).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
            assert_eq!(native.test_lease_remaining1098().unwrap().0,before.0-1);
        }
        verify(native.snapshot().unwrap().root(),attempt+1,false);
    });
    if baseline_negative {
        assert!(migration.is_err());verify(native.snapshot().unwrap().root(),1,false);drop(native);
        let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),1,false);drop(cold);
        if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
        println!("I0017 baseline-negative incidence={incidence} PASS");return;
    }
    migration.unwrap();assert_eq!(attempts,3);verify(native.snapshot().unwrap().root(),2,true);drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),2,true);
    assert!(matches!(cold.commit_mixed_revision_source_issued465(tx,&good_request).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));
    let history=cold.revision_history(RevisionId::new(base+6)).unwrap().unwrap();let receipt=history.iter().find(|effect|effect.transaction_id==tx).unwrap();assert_eq!(receipt.relational_causal_observations[0].intent_prefix,good.intent_prefix);
    let pinned=cold.snapshot().unwrap();let rebuilt=pinned.test_retained_relational_capsule_i0014(RevisionId::new(base+7),receipt.effect_id,17).unwrap();
    assert_eq!(rebuilt.revision(),RevisionId::new(formation.revision_id().raw()+1));assert_eq!(rebuilt.query(),good.capsule.query());
    let future=BTreeMap::from([(prefix_relation,delta(prefix_relation,vec![],vec![prefix_row(entities[0],2)]))]);
    assert_eq!(rebuilt.impact_relation_deltas(&future,&context,&registry).unwrap(),Impact::Changed);drop(pinned);
    match cold.checkpoint_rowless458(){Ok(_)=>{cold.compact_obsolete_generations_rowless456().unwrap();println!("I0017 checkpoint PASS");},Err(e)=>println!("I0017 checkpoint BLOCKED {e:?}")};
    drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),2,true);drop(cold);
    if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("I0017 mode={mode} staged={staged} incidence={incidence} PASS");
}
#[test]
fn ingress_i0017_reference_prefix_rolling_lease(){for mode in 0..3{for staged in [false,true]{for incidence in [false,true]{ingress_i0017_reference_prefix_case(mode,staged,incidence,false,None);}}}}

#[test]
#[ignore = "baseline-negative: run against I0016 production"]
fn ingress_i0017_reference_prefix_baseline_negative(){for incidence in [false,true]{ingress_i0017_reference_prefix_case(0,false,incidence,true,None);}}

#[test]
#[cfg(target_os="linux")]
fn ingress_i0017_reference_prefix_crash_worker(){
    let Some(file)=std::env::var_os("CFMD_I0017_FILE") else{return;};
    let mode=std::env::var("CFMD_I0017_MODE").unwrap().parse().unwrap();
    let staged=std::env::var("CFMD_I0017_STAGED").unwrap()=="1";
    let incidence=std::env::var("CFMD_I0017_INCIDENCE").unwrap()=="1";
    ingress_i0017_reference_prefix_case(mode,staged,incidence,false,Some(std::path::Path::new(&file)));
    panic!("missed reference prefix crash boundary");
}

#[test]
#[cfg(target_os="linux")]
fn ingress_i0017_reference_prefix_crash_matrix(){
    for mode in 0..3u64{for staged in [false,true]{for incidence in [false,true]{for point in ["before_prepare","after_prepare","after_commit"]{
        let base=2_219_000+mode*100+u64::from(staged)*10+u64::from(incidence)*1000;
        let dir=durable_test_dir(&format!("ingress-i0017-crash-{mode}-{staged}-{incidence}-{point}"));
        let file=if mode==0{dir.join("db")}else{dir.join("db.cfmd")};let marker=dir.join("marker");
        let mut child=std::process::Command::new(std::env::current_exe().unwrap()).arg("--exact").arg("tests::ingress_i0017_reference_prefix_crash_worker").arg("--nocapture")
            .env("CFMD_I0017_FILE",&file).env("CFMD_I0017_MODE",mode.to_string()).env("CFMD_I0017_STAGED",if staged{"1"}else{"0"}).env("CFMD_I0017_INCIDENCE",if incidence{"1"}else{"0"})
            .env("CFMD_CONT1118_MIXED_FAULT",point).env("CFMD_CONT1118_MIXED_MARKER",&marker).env("CFMD_I0017_MARKER",&marker).env_remove("CFMD_ALLOC_PHASES").spawn().unwrap();
        let deadline=std::time::Instant::now()+std::time::Duration::from_secs(30);
        while !marker.is_file(){if let Some(status)=child.try_wait().unwrap(){panic!("prefix child exited before {mode}/{staged}/{incidence}/{point}: {status}");}if std::time::Instant::now()>=deadline{child.kill().unwrap();child.wait().unwrap();panic!("prefix crash timeout {point}");}std::thread::sleep(std::time::Duration::from_millis(5));}
        child.kill().unwrap();child.wait().unwrap();
        let committed=point=="after_commit";
        let cold=cont1115_bootstrap_open(&file,mode);let head=cold.snapshot().unwrap();
        assert_eq!(head.revision_id(),RevisionId::new(base+3+u64::from(committed)));
        let context=head.source_semantic_context460();let registry=cold.semantic_registry();
        let kind=sid(base+1);let field=sid(base+2);let object=sid(base+3);let prefix_relation=sid(base+7);let incident_relation=sid(base+8);
        let entities=std::array::from_fn::<_,3,_>(|i|EntityId::new(u128::from(base+20+i as u64)));
        let hist=|id|Value::HistoricalEntityId{entity_type:kind,id};let row=|id,n|vec![if incidence{hist(id)}else{Value::LiveEntityRef{entity_type:kind,id}},Value::I64(n)];
        let mut expected=if incidence{vec![row(entities[1],1),row(entities[2],1)]}else{vec![row(entities[0],1),row(entities[1],1),row(entities[2],1)]};
        if committed{expected.push(row(entities[0],2));}
        let actual=head.physical_direct_root().relation(prefix_relation).unwrap().ordered().unwrap();assert_eq!(actual.iter().map(|(_,r)|r.clone()).collect::<Vec<_>>(),expected);
        let handles=std::fs::read_to_string(marker.with_extension("handles")).unwrap();let before=handles.lines().count();
        let recovered=actual.iter().take(before).map(|(h,_)|format!("{} {}\n",h.slot,h.generation)).collect::<String>();assert_eq!(recovered,handles);
        assert_eq!(head.physical_direct_root().relation(incident_relation).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),vec![vec![hist(entities[2]),Value::I64(0)],vec![hist(entities[2]),Value::I64(10)]]);
        assert_eq!(head.physical_direct_root().relation(object).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),entities.iter().map(|id|vec![hist(*id)]).collect::<Vec<_>>());
        let sem=head.rowless_revision();let view=sem.non_relation_view();for (i,id) in entities.iter().enumerate(){assert!(view.lifecycle.entities.contains(id));assert_eq!(view.fields[&(field,*id)],Value::I64(if committed&&i==1{2}else{1}));}
        let mat=kernel_types::MaterializationId::new(u128::from(base+45));assert_eq!(head.materialization(mat).unwrap().output_value(context,registry).unwrap().rows(),expected.as_slice());
        assert!(head.violation_state().is_zero());
        let reader=PinnedDirectRelationRead::bind(head.physical_direct_root(),head.revision_id()).unwrap();let rebuilt=kernel_revision::RowlessRevisionCandidate::build_checkpoint_from_admitted_source(sem.id(),context,registry,sem.clone_non_relation_state(),&reader).unwrap();assert!(sem.dense_type_extents().equivalent_memberships1052(rebuilt.dense_type_extents()));
        if committed{
            let receipt=cold.revision_history(RevisionId::new(base+4)).unwrap().unwrap();assert!(receipt.iter().any(|r|r.transaction_id==ClientTransactionId::new(u128::from(base+80))));
            let capsule=head.root().cont664_relational_capsule_at(head.revision_id(),17).unwrap();assert_eq!(capsule.revision(),RevisionId::new(base+3));assert_eq!(capsule.query(),&RelExpr::Scan(prefix_relation));
            let d=RelationDelta{inserted:vec![],removed:vec![row(entities[0],2)],result_type:RelExpr::Scan(prefix_relation).typecheck(context,registry).unwrap()};assert_eq!(capsule.impact_relation_deltas(&BTreeMap::from([(prefix_relation,d)]),context,registry).unwrap(),Impact::Changed);
        }else{assert!(cold.revision_history(RevisionId::new(base+4)).unwrap().is_none());}
        drop(head);drop(cold);std::fs::remove_dir_all(dir).unwrap();
        println!("I0017 crash mode={mode} staged={staged} incidence={incidence} point={point} recovery PASS");
    }}}}
}
