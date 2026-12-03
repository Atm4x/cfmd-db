fn ingress_i0015_stale_prefix_case(mode: u64, staged: bool, transformed: bool, baseline_negative: bool) {
    let base = 2_210_000 + mode * 100 + u64::from(staged) * 10 + u64::from(transformed) * 1000;
    let (mut context, mut registry, left, right, eq) = two_relation_context();
    let (text_relation, text_eq) = (sid(base+50), sid(base+51));
    let text_digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
    context.environment.pin_module(text_eq, text_digest);
    context.schema.define_relation(RelationDef { id: text_relation, columns: vec![TypeExpr::Scalar(ScalarType::Text)],
        semantics: RelationSemantics::Bag { column_equivalences: vec![text_eq] } }).unwrap();
    let text_row = |s: &str| vec![Value::Text(s.into())];
    let (kind, field) = (sid(base + 1), sid(base + 2));
    let (observed, unrelated, output, renamed) = (sid(base+11), sid(base+12), sid(base+13), sid(base+14));
    let entity = EntityId::new(u128::from(base + 3));
    context.schema.define_field(FieldDef { id: field, owner: kind, value: TypeExpr::Scalar(ScalarType::I64) }).unwrap();
    context.schema.add_field_rule(field, kernel_schema::FieldRule::I64Range { min: Some(0), max: Some(100) }).unwrap();
    for f in [observed, unrelated, output] { context.schema.define_field(FieldDef { id: f, owner: kind, value: TypeExpr::Scalar(ScalarType::I64) }).unwrap(); }
    let row = |n| vec![Value::I64(n)];
    let mut target = context.clone();
    target.schema = Schema::new(SchemaRevisionId::new(base + 1));
    target.schema.define_field(context.schema.field(field).unwrap().clone()).unwrap();
    target.schema.add_field_rule(field, kernel_schema::FieldRule::I64Range { min: Some(0), max: Some(100) }).unwrap();
    let target_output = if transformed { renamed } else { output };
    for f in [observed, unrelated, target_output] { target.schema.define_field(FieldDef { id: f, owner: kind, value: TypeExpr::Scalar(ScalarType::I64) }).unwrap(); }
    for (index, relation) in [left, right].into_iter().enumerate() {
        target.schema.define_relation_with_column_ids(context.schema.relation(relation).unwrap().clone(), vec![sid(base + 7 + index as u64)]).unwrap();
    }
    target.schema.define_relation_with_column_ids(context.schema.relation(text_relation).unwrap().clone(), context.schema.relation_column_ids(text_relation).unwrap().to_vec()).unwrap();
    let filter = RelExpr::FilterEqConst { input: Box::new(RelExpr::Scan(left)), column: 0, value: Value::I64(7), equivalence: eq };
    let union = RelExpr::Union { left: Box::new(RelExpr::Scan(right)), right: Box::new(RelExpr::Scan(right)) };
    let program = kernel_transport::SchemaMigrationProgram::new(target.clone(), if transformed {vec![kernel_transport::MigrationFieldRewrite { source_fields: vec![output], target_field: target_output, transform: kernel_query::ExactQuery::new(kernel_query::Expr::ProductField { input: Box::new(kernel_query::Expr::Input), field: output }) }]} else {vec![]}, vec![
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite { target_relation: left, transform: filter }),
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite { target_relation: right, transform: union }),
    ]);
    assert_eq!(program.verify(&context, &registry).unwrap().preserves_field_coordinates1119(), !transformed);
    let complement = DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule {
        source_schema: context.schema.revision, target_schema: target.schema.revision,
        lens_spec: kernel_lens::LensSpecId(sid(base + 4)), semantic_pins: kernel_lens::SemanticManifestId(sid(base + 5)),
        encoding_version: 1, complement: Value::Unit,
    }, kernel_lens::ComplementRetention::Forever);
    let join = |a, b| RelExpr::JoinEq { left: Box::new(a), right: Box::new(b), left_column: 0, right_column: 0, equivalence: eq };
    let query = RelExpr::Group { input: Box::new(join(join(RelExpr::Scan(left), RelExpr::Scan(right)), RelExpr::Scan(right))),
        group_columns: vec![], group_equivalences: vec![], aggregate: AggregateSpec::Count { result_equivalence: eq } };
    let materialization = kernel_types::MaterializationId::new(u128::from(base + 6));
    let specs = [RuntimeMaterializationSpec { id: materialization, query }];
    let mut state = kernel_model::DatabaseState::default();
    state.lifecycle.entities.insert(entity); state.lifecycle.roots.insert(entity);
    state.model.carriers.entry(kind).or_default().insert(entity);
    state.model.fields.insert((field, entity), Value::I64(1));
    for f in [observed, unrelated, output] { state.model.fields.insert((f, entity), Value::I64(1)); }
    let mut physical = PhysicalStore::default();
    let mut layouts = BTreeMap::new();
    for relation in [left, right] {
        let rows = vec![row(7), row(8)];
        state.model.relations.insert(relation, rows.clone());
        physical.install(relation, LayoutBinding::RECOVERY_ROW_STORE, NativeRelation::row_store(rows)).unwrap();
        layouts.insert(relation, LayoutBinding::RECOVERY_ROW_STORE);
    }
    let text_rows = vec![text_row("keep"), text_row("other")];
    state.model.relations.insert(text_relation, text_rows.clone());
    physical.install(text_relation, LayoutBinding::RECOVERY_ROW_STORE, NativeRelation::row_store(text_rows)).unwrap();
    layouts.insert(text_relation, LayoutBinding::RECOVERY_ROW_STORE);
    let text_mutation = |inserted: Vec<kernel_query::Row>, removed: Vec<kernel_query::Row>| kernel_durability::DurableRelationMutation {
        relation: text_relation, inserted, removed, object_field_writes: vec![], authorization: Default::default(),
    };
    let right_mutation = |n| kernel_durability::DurableRelationMutation {
        relation:right, inserted:vec![row(n)], removed:vec![], object_field_writes:vec![], authorization:Default::default(),
    };
    let make_observation = |id, right_value, text_value: &str, scan_all: bool| {
        let prefix = kernel_durability::DurableIntentPrefix::empty()
            .append(vec![right_mutation(right_value)])
            .append(vec![text_mutation(vec![text_row(text_value)],vec![text_row("other")])]);
        let mut virtual_model = state.model.clone();
        virtual_model.relations.get_mut(&right).unwrap().push(row(right_value));
        virtual_model.relations.insert(text_relation,vec![text_row("keep"),text_row(text_value)]);
        let expression = if scan_all { RelExpr::Scan(text_relation) } else {
            RelExpr::Project { input:Box::new(RelExpr::FilterEqConst { input:Box::new(RelExpr::Scan(text_relation)),column:0,value:Value::Text("KEEP".into()),equivalence:text_eq }),columns:vec![0,0] }
        };
        let mut plan = MaterializedRelPlanState::build(&expression,&virtual_model,&context,&registry).unwrap();
        plan.bind_revision(RevisionId::new(base)).unwrap();
        RuntimeRelationalCausalObservation { observation_id:id, observed_revision:RevisionId::new(base), intent_prefix:prefix,
            capsule:kernel_query::RelCausalCapsule::capture(&plan).unwrap(),plan_factor_count_proof700:None,multi_root_count_proof703:None,mixed_count_sum_proof707:None,forest_cohort_receipt732:None }
    };
    let valid = make_observation(17,99,"KEEP",false);
    let invalid = [make_observation(18,99,"IGNORED SUFFIX",false),make_observation(19,7,"KEEP",false),
        make_observation(20,99,"ABA",false),make_observation(21,99,"KEEP",true)];
    let revision = kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,state).unwrap();
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let dir=durable_test_dir(&format!("ingress-i0015-{mode}-{staged}-{baseline_negative}-{transformed}"));
    let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile})
        .with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();
    full.checkpoint().unwrap();
    let native=full.into_rowless_authority().unwrap();
    let formation=native.snapshot().unwrap();
    let delta = |relation, inserted, removed| RelationDelta {inserted,removed,result_type:RelExpr::Scan(relation).typecheck(&context,&registry).unwrap()};
    let edit = |relation, d| RevisionRelationMutation {relation,delta:d,object_field_writes:&[],authorization:Default::default()};
    let history_right=delta(right,vec![row(7)],vec![]);
    let history_text=delta(text_relation,vec![text_row("ignored suffix"),text_row("aba")],vec![]);
    let history_aba=delta(text_relation,vec![],vec![text_row("aba")]);
    for (i,edits) in [vec![edit(right,&history_right),edit(text_relation,&history_text)],vec![edit(text_relation,&history_aba)]].iter().enumerate(){
        let head=native.snapshot().unwrap();
        assert!(matches!(native.commit_current_schema_intent411(ClientTransactionId::new(u128::from(base+60+i as u64)),head.revision_id(),context.revision(),edits,&DurableModelDelta::default()).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
    }
    assert_eq!(native.snapshot().unwrap().revision_id(),RevisionId::new(base+2));
    let before_text = native.snapshot().unwrap().root().physical_direct_root().relation(text_relation).unwrap().ordered().unwrap();
    let left_delta=delta(left,vec![row(7)],vec![]);
    let right_delta=delta(right,vec![row(99)],vec![]);
    let text_delta=delta(text_relation,vec![text_row("KEEP")],vec![text_row("other")]);
    let edits=[edit(left,&left_delta),edit(right,&right_delta),edit(text_relation,&text_delta)];
    let mut next=formation.rowless_revision().clone_non_relation_state();
    next.non_relation_mut().fields.insert((output,entity),Value::I64(2));
    let model=DurableModelDelta::between_nonrelation(formation.rowless_revision().non_relation_view(),next.view());
    let guard_digest=kernel_durability::ClientIntentGuardDigest::canonical(b"I0015 stale virtual observation");
    let tx=ClientTransactionId::new(u128::from(base+21));
    let request=RowlessMixedRevisionTransitionRequest465 {source_revision:formation.revision_id(),source_semantic_revision:context.revision(),
        target_revision:RevisionId::new(base+1),mutations:&edits,model_delta:&model,client_guard_digest:Some(guard_digest),guard_observation:None,
        relational_observations:std::slice::from_ref(&valid),source_handle_transport:Some(crate::runtime_impl::SourceHandleTransport508 {formation:&formation,coordinates:&[]})};
    let verify=|bundle:&RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,step:usize,migrated:bool| {
        let view=bundle.rowless_revision().non_relation_view();
        assert_eq!(view.fields[&(if migrated{target_output}else{output},entity)],Value::I64(if step>=1{2}else{1}));
        assert_eq!(view.fields[&(field,entity)],Value::I64(if step>=2{2}else{1}));
        let mut l=if migrated{vec![row(7)]}else{vec![row(7),row(8)]};if step>=1{l.push(row(7));}
        let mut r=vec![row(7),row(8),row(7)];if step>=1{r.push(row(99));}if migrated{r.extend(r.clone());}
        let t=if step>=1{vec![text_row("keep"),text_row("ignored suffix"),text_row("KEEP")]}else{vec![text_row("keep"),text_row("other"),text_row("ignored suffix")]};
        for (rel,rows) in [(left,l.clone()),(right,r.clone()),(text_relation,t)] {assert_eq!(bundle.physical_direct_root().relation(rel).unwrap().ordered().unwrap().into_iter().map(|(_,v)|v).collect::<Vec<_>>(),rows);}
        let current_text=bundle.physical_direct_root().relation(text_relation).unwrap().ordered().unwrap();
        if step>=1 {
            assert_eq!(current_text[0],before_text[0]);assert_eq!(current_text[1],before_text[2]);
            assert!(before_text.iter().all(|(handle,_)|*handle!=current_text[2].0));
        } else { assert_eq!(current_text,before_text); }
        let count=l.iter().map(|x|r.iter().filter(|y|*y==x).count().pow(2)).sum::<usize>() as i64;
        assert_eq!(bundle.materialization(materialization).unwrap().output_value(if migrated{&target}else{&context},&registry).unwrap().rows(),&[row(count)]);
        assert!(bundle.violation_state().is_zero());cont1089_verify_semantic_oracle(bundle,&registry);
    };
    let mut attempts=0;
    let migration=native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+40)),&context,&program,&complement,4,staged,|attempt,candidate| {
        attempts+=1;verify(&candidate.target,attempt,true);
        if attempt>=2{return;}
        let head=native.snapshot().unwrap();let before=native.test_lease_remaining1098().unwrap();
        if attempt==0 {
            assert_eq!(native.test_lease_building_i0005(),Some(!staged));
            if !baseline_negative {
                for bad in &invalid {
                    let rejected=RowlessMixedRevisionTransitionRequest465{relational_observations:std::slice::from_ref(bad),..request};
                    let result=native.commit_mixed_revision_source_issued465(tx,&rejected);
                    assert!(matches!(result,Err(DurableRuntimeCommitError::GuardDependencyConflict(_))),"observation {}: {result:?}",bad.observation_id);
                    assert_eq!(native.test_lease_remaining1098(),Some(before));assert_eq!(native.snapshot().unwrap().revision_id(),head.revision_id());
                    println!("I0015 rejected prefix/query conflict {}",bad.observation_id);
                }
            }
            assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&request).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
            if baseline_negative{assert!(native.test_lease_remaining1098().is_none());return;}
            let after=native.test_lease_remaining1098().unwrap();assert_eq!(after.0,before.0-1);assert!(before.1-after.1>=4);assert!(before.3>after.3);
            assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&request).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(native.test_lease_remaining1098(),Some(after));
            let snap=native.snapshot().unwrap();let capsule=snap.root().cont664_relational_capsule_at(snap.revision_id(),17).unwrap();
            assert_eq!(capsule.revision(),RevisionId::new(base+2));assert_eq!(capsule.query(),valid.capsule.query());
            let future=BTreeMap::from([(text_relation,delta(text_relation,vec![],vec![text_row("KEEP")]))]);
            assert_eq!(capsule.impact_relation_deltas(&future,&context,&registry).unwrap(),Impact::Changed);
            assert_eq!(valid.capsule.impact_relation_deltas(&future,&context,&registry).unwrap(),Impact::Changed);
            println!("I0015 stale prefix charge coords={} bytes={} work={}",before.1-after.1,before.2-after.2,before.3-after.3);
        }else{
            let mut next=head.rowless_revision().clone_non_relation_state();next.non_relation_mut().fields.insert((field,entity),Value::I64(2));
            let d=DurableModelDelta::between_nonrelation(head.rowless_revision().non_relation_view(),next.view());
            assert!(matches!(native.commit_current_schema_intent411(ClientTransactionId::new(u128::from(base+22)),head.revision_id(),context.revision(),&[],&d).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
            assert_eq!(native.test_lease_remaining1098().unwrap().0,before.0-1);
        }
        verify(native.snapshot().unwrap().root(),attempt+1,false);
    });
    if baseline_negative {assert!(migration.is_err());verify(native.snapshot().unwrap().root(),1,false);drop(native);let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),1,false);drop(cold);println!("I0015 baseline-negative PASS");}
    else{
        migration.unwrap();assert_eq!(attempts,3);verify(native.snapshot().unwrap().root(),2,true);drop(native);
        let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),2,true);
        let history=cold.revision_history(RevisionId::new(base+3)).unwrap().unwrap();let receipt=history.iter().find(|effect|effect.transaction_id==tx).unwrap();
        assert_eq!(receipt.relational_causal_observations[0].intent_prefix,valid.intent_prefix);assert_eq!(receipt.relational_causal_observations[0].observed_revision,formation.revision_id());
        let pinned=cold.snapshot().unwrap();let rebuilt=pinned.test_retained_relational_capsule_i0014(RevisionId::new(base+4),receipt.effect_id,17).unwrap();
        assert_eq!(rebuilt.revision(),RevisionId::new(base+2));assert_eq!(rebuilt.query(),valid.capsule.query());
        let future=BTreeMap::from([(text_relation,delta(text_relation,vec![],vec![text_row("KEEP")]))]);
        assert_eq!(rebuilt.impact_relation_deltas(&future,&context,&registry).unwrap(),valid.capsule.impact_relation_deltas(&future,&context,&registry).unwrap());drop(pinned);
        assert!(matches!(cold.commit_mixed_revision_source_issued465(tx,&request).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{target_revision} if target_revision==RevisionId::new(base+3)));
        match cold.checkpoint_rowless458(){Ok(_)=>{cold.compact_obsolete_generations_rowless456().unwrap();println!("I0015 checkpoint PASS");},Err(error)=>{let msg=format!("{error:?}");assert!(msg.contains("exact occurrence")||msg.contains("archival source")||msg.contains("historical"),"unexpected checkpoint {msg}");println!("I0015 checkpoint BLOCKED {error:?}");}}
        drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),2,true);drop(cold);
        println!("I0015 stale prefix mode={mode} staged={staged} transformed={transformed} PASS");
    }
    if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
}
#[test]
fn ingress_i0015_stale_prefix_rolling_lease(){for mode in 0..3{for staged in [false,true]{for transformed in [false,true]{ingress_i0015_stale_prefix_case(mode,staged,transformed,false);}}}}
#[test]
#[ignore = "baseline negative: run against I0014 production"]
fn ingress_i0015_stale_prefix_baseline_negative(){ingress_i0015_stale_prefix_case(0,false,false,true);}
