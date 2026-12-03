fn ingress_i0012_guard_case(mode: u64, staged: bool, transformed: bool, with_relational: bool, baseline_negative: bool) {
    let base = 2_120_000 + mode * 100 + u64::from(staged) * 10 + u64::from(transformed) * 1000 + u64::from(with_relational) * 2000;
    let (mut context, registry, left, right, eq) = two_relation_context();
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
    let observe = |query: RelExpr, observation_id| {
        let mut plan = MaterializedRelPlanState::build(&query, &state.model, &context, &registry).unwrap();
        plan.bind_revision(RevisionId::new(base)).unwrap();
        RuntimeRelationalCausalObservation { observation_id, observed_revision: RevisionId::new(base),
            intent_prefix: kernel_durability::DurableIntentPrefix::empty(),
            capsule: kernel_query::RelCausalCapsule::capture(&plan).unwrap(), plan_factor_count_proof700:None,
            multi_root_count_proof703:None, mixed_count_sum_proof707:None, forest_cohort_receipt732:None }
    };
    let valid_relational = [observe(RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(right)),column:0,value:Value::I64(8),equivalence:eq}, 1)];
    let invalid_relational = [observe(RelExpr::Scan(right), 2)];
    let relational = if with_relational {&valid_relational[..]} else {&[]};
    let revision = kernel_revision::Revision::build(RevisionId::new(base), &context, &registry, state).unwrap();
    let bundle = RuntimeRevisionBundle::build(revision, physical, layouts, &specs, &registry).unwrap();
    let dir = durable_test_dir(&format!("ingress-i0012-{mode}-{staged}-{baseline_negative}-{transformed}-{with_relational}"));
    let file = if mode == 0 { dir.clone() } else { dir.with_extension("cfmd") };
    let storage = RuntimeStorageOptions::new(if mode == 0 { RuntimeDurabilityBackend::Directory } else { RuntimeDurabilityBackend::SingleFile })
        .with_encryption(cont1115_bootstrap_encryption(mode));
    let full = DurableRuntime::create_with_storage_options(bundle, &file, &registry, &storage).unwrap();
    full.checkpoint().unwrap();
    let native = full.into_rowless_authority().unwrap();
    let initial = native.snapshot().unwrap();
    let coordinate = RuntimeHistoryCoordinate::Field { field: observed, owner: entity };
    let group = RuntimeJointCausalObservationGroup {
        group_id: 7, relation: left, owner: entity,
        observed_fields: BTreeMap::from([(observed, Value::I64(1)), (unrelated, Value::I64(1))]),
        predicate: kernel_schema::SemanticRuleExpr::And([observed, unrelated].into_iter().map(|field| {
            kernel_schema::SemanticRuleExpr::I64Range {
                value: kernel_schema::RuleValueExpr::Field(field), min: Some(1), max: Some(1),
            }
        }).collect()),
    };
    let guard = RuntimeGuardObservationFootprint::with_exact_values_rules_and_groups(
        initial.revision_id(), [(coordinate.clone(), Some(Value::I64(1)), Some(kernel_schema::SemanticRuleExpr::I64Range {
            value: kernel_schema::RuleValueExpr::Input, min: Some(1), max: Some(1),
        }))], [group.clone()],
    ).unwrap();
    let digest = kernel_durability::ClientIntentGuardDigest::canonical(b"I0012 exact observed field=1");
    let delta_from = |formation: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>, f, value| {
        let mut next = formation.rowless_revision().clone_non_relation_state();
        next.non_relation_mut().fields.insert((f,entity), Value::I64(value));
        DurableModelDelta::between_nonrelation(formation.rowless_revision().non_relation_view(), next.view())
    };
    let stale_delta = delta_from(&initial, output, 2);
    let relation_delta = RelationDelta { inserted: vec![row(7)], removed: vec![], result_type: RelExpr::Scan(left).typecheck(&context,&registry).unwrap() };
    let edits = [RevisionRelationMutation { relation: left, delta: &relation_delta, object_field_writes: &[], authorization: Default::default() }];
    let request = RowlessMixedRevisionTransitionRequest465 {
        source_revision: initial.revision_id(), source_semantic_revision: context.revision(),
        target_revision: RevisionId::new(base+1), mutations: &edits, model_delta: &stale_delta,
        client_guard_digest: Some(digest), guard_observation: Some(&guard), relational_observations: relational,
        source_handle_transport: Some(crate::runtime_impl::SourceHandleTransport508 { formation: &initial, coordinates: &[] }),
    };
    let tx = ClientTransactionId::new(u128::from(base+21));
    let verify = |bundle: &RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>, step: usize, migrated: bool| {
        let view = bundle.rowless_revision().non_relation_view();
        assert_eq!(view.fields[&(field,entity)],Value::I64(if step>=1 {2}else{1}));
        assert_eq!(view.fields[&(observed,entity)],Value::I64(if step==3 {2}else{1}));
        assert_eq!(view.fields[&(unrelated,entity)],Value::I64(if step>=5 {3}else{1}));
        assert_eq!(view.fields[&(if migrated{target_output}else{output},entity)],Value::I64(if step>=2{2}else{1}));
        let mut l=if migrated{vec![row(7)]}else{vec![row(7),row(8)]};if step>=2{l.push(row(7));}
        let mut r=vec![row(7),row(8)];if with_relational && step>=1{r.push(row(7));}if migrated{r.extend(r.clone());}
        for (rel,rows) in [(left,&l),(right,&r)] { assert_eq!(bundle.physical_direct_root().relation(rel).unwrap().ordered().unwrap().into_iter().map(|(_,v)|v).collect::<Vec<_>>(),*rows); }
        let count=l.iter().map(|x|r.iter().filter(|y|*y==x).count().pow(2)).sum::<usize>() as i64;
        assert_eq!(bundle.materialization(materialization).unwrap().output_value(if migrated{&target}else{&context},&registry).unwrap().rows(),&[row(count)]);
        assert!(bundle.violation_state().is_zero());
        cont1089_verify_semantic_oracle(bundle,&registry);
    };
    let mut attempts=0;
    let result = native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+40)),&context,&program,&complement,7,staged,|attempt,candidate| {
        attempts+=1;verify(&candidate.target,attempt,true);
        if attempt>=if baseline_negative{1}else{5} {return;}
        let step=attempt+1; let head=native.snapshot().unwrap(); let revision=head.revision_id();
        assert_eq!(native.test_lease_building_i0005(),Some(!staged&&step==1));
        let before=native.test_lease_remaining1098().unwrap();
        let id=ClientTransactionId::new(u128::from(base+30+step as u64));
        match step {
            1 => {
                let delta=delta_from(&head,field,2);
                let right_delta=RelationDelta{inserted:vec![row(7)],removed:vec![],result_type:RelExpr::Scan(right).typecheck(&context,&registry).unwrap()};
                let right_edits=[RevisionRelationMutation{relation:right,delta:&right_delta,object_field_writes:&[],authorization:Default::default()}];
                let first_edits=if with_relational{&right_edits[..]}else{&[]};
                assert!(matches!(native.commit_current_schema_intent_guarded432(id,revision,context.revision(),first_edits,&delta,Some(digest),Some(&guard),relational).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
                if baseline_negative {assert!(native.test_lease_remaining1098().is_none());return;}
                let after=native.test_lease_remaining1098().unwrap();
                assert_eq!(after.0,before.0-1); assert!(before.1-after.1>=3); assert!(before.3-after.3 >= usize::try_from(native.test_source_wire1111(revision,RevisionId::new(revision.raw()+1))).unwrap());
                assert!(matches!(native.commit_current_schema_intent_guarded432(id,revision,context.revision(),first_edits,&delta,Some(digest),Some(&guard),relational).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));
                assert_eq!(native.test_lease_remaining1098(),Some(after));
                println!("I0012 head guard charged coords={} bytes={} work={}",before.1-after.1,before.2-after.2,before.3-after.3);
            }
            2 => {
                if with_relational {
                    let bad=RowlessMixedRevisionTransitionRequest465{relational_observations:&invalid_relational,..request};
                    assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&bad),Err(DurableRuntimeCommitError::GuardDependencyConflict(_))));
                    assert_eq!(native.test_lease_remaining1098(),Some(before));assert_eq!(native.snapshot().unwrap().revision_id(),revision);
                    println!("I0012 stale relational conflict rejected");
                }
                assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&request).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
                let after=native.test_lease_remaining1098().unwrap();assert_eq!(after.0,before.0-1);
                assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&request).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(native.test_lease_remaining1098(),Some(after));
                println!("I0012 independent stale guarded mixed PASS");
            }
            3|4 => {
                let delta=delta_from(&head,observed,if step==3{2}else{1});
                assert!(matches!(native.commit_current_schema_intent411(id,revision,context.revision(),&[],&delta).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
            }
            5 => {
                // The same observed value has returned, but the history has
                // two real actions on the observation. Rejection must not
                // consume a ticket's budget or the fresh txid.
                let delta=delta_from(&initial,unrelated,3);
                let rejected=RowlessMixedRevisionTransitionRequest465{mutations:&[],model_delta:&delta,..request};
                assert!(matches!(native.commit_mixed_revision_source_issued465(id,&rejected),Err(DurableRuntimeCommitError::GuardDependencyConflict(_))));
                assert_eq!(native.test_lease_remaining1098(),Some(before));assert_eq!(native.snapshot().unwrap().revision_id(),revision);
                let delta=delta_from(&head,unrelated,3);
                let new_guard=RuntimeGuardObservationFootprint::with_exact_values(revision,[(coordinate.clone(),Some(Value::I64(1)))]).unwrap();
                assert!(matches!(native.commit_current_schema_intent_guarded432(id,revision,context.revision(),&[],&delta,Some(digest),Some(&new_guard),&[]).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
                println!("I0012 stale observation ABA rejected, fresh intent accepted");
            }
            _=>unreachable!(),
        }
        let after=native.test_lease_remaining1098().expect("guarded commit retains lease");assert_eq!(after.0,before.0-1);
        verify(native.snapshot().unwrap().root(),step,false);
    });
    if baseline_negative {assert!(result.is_err());verify(native.snapshot().unwrap().root(),1,false);drop(native);let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),1,false);drop(cold);println!("I0012 baseline-negative PASS");}
    else {
        result.unwrap();assert_eq!(attempts,6);verify(native.snapshot().unwrap().root(),5,true);verify(initial.root(),0,false);drop(native);
        let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),5,true);
        let history = cold.revision_history(RevisionId::new(base+2)).unwrap().unwrap();
        let receipt = history.iter().find(|effect| effect.transaction_id == tx).unwrap();
        assert_eq!(receipt.causal_observation_values.get(&coordinate), Some(&Value::I64(1)));
        assert_eq!(receipt.causal_observation_groups, vec![group.clone()]);
        assert_eq!(receipt.relational_causal_observations.len(), relational.len());
        for (persisted, original) in receipt.relational_causal_observations.iter().zip(relational) {
            assert_eq!(persisted.observed_revision, original.observed_revision);
            assert_eq!(&persisted.query, original.capsule.query());
            assert_eq!(persisted.observation_id, original.observation_id);
        }
        println!("I0012 retained scalar/joint/relational guard receipt PASS");
        assert!(matches!(cold.commit_mixed_revision_source_issued465(tx,&request).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{target_revision} if target_revision==RevisionId::new(base+2)));
        let changed=RowlessMixedRevisionTransitionRequest465{client_guard_digest:Some(kernel_durability::ClientIntentGuardDigest::canonical(b"different guard")),..request};
        assert!(matches!(cold.commit_mixed_revision_source_issued465(tx,&changed),Err(DurableRuntimeCommitError::TransactionIdConflict{..})));
        match cold.checkpoint_rowless458(){Ok(_)=>{cold.compact_obsolete_generations_rowless456().unwrap();println!("I0012 checkpoint PASS");},Err(error)=>{let msg=format!("{error:?}");assert!(msg.contains("exact occurrence")||msg.contains("archival source")||msg.contains("historical"),"unexpected checkpoint {msg}");println!("I0012 checkpoint BLOCKED {error:?}");}}
        drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),5,true);drop(cold);
        println!("I0012 guard mode={mode} staged={staged} transformed={transformed} relational={with_relational} PASS");
    }
    if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
}
#[test]
fn ingress_i0012_guarded_residual_rolling_lease(){for mode in 0..3 {for staged in [false,true] {for transformed in [false,true] {ingress_i0012_guard_case(mode,staged,transformed,false,false);}}}}
#[test]
#[ignore="I0011 production baseline: guard revokes Building lease"]
fn ingress_i0012_guarded_residual_baseline_negative(){ingress_i0012_guard_case(0,false,false,false,true);}
#[test]
fn ingress_i0012_relational_residual_rolling_lease(){for mode in 0..3 {for staged in [false,true] {for transformed in [false,true] {ingress_i0012_guard_case(mode,staged,transformed,true,false);}}}}
#[test]
#[ignore="I0011 production baseline: relational observation revokes Building lease"]
fn ingress_i0012_relational_residual_baseline_negative(){ingress_i0012_guard_case(0,false,false,true,true);}

fn ingress_i0012_guard_exhaustion_case(mode: u64) {
    let base = 2_140_000 + mode * 100;
    let (mut source, registry, left, right, eq) = two_relation_context();
    let (kind, field, renamed) = (sid(base+1),sid(base+2),sid(base+3));
    let entity = EntityId::new(u128::from(base+4));
    let ty = TypeExpr::Scalar(ScalarType::I64);
    source.schema.define_field(FieldDef { id: field, owner: kind, value: ty.clone() }).unwrap();
    let mut target = source.clone();
    target.schema = Schema::new(SchemaRevisionId::new(base+1));
    target.schema.define_field(FieldDef { id: renamed, owner: kind, value: ty }).unwrap();
    for rel in [left,right] { target.schema.define_relation_with_column_ids(source.schema.relation(rel).unwrap().clone(),source.schema.relation_column_ids(rel).unwrap().to_vec()).unwrap(); }
    let program = kernel_transport::SchemaMigrationProgram::new(target.clone(), vec![kernel_transport::MigrationFieldRewrite {
        source_fields: vec![field], target_field: renamed,
        transform: kernel_query::ExactQuery::new(kernel_query::Expr::ProductField{input: Box::new(kernel_query::Expr::Input),field}),
    }], vec![]);
    let complement = DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule {
        source_schema: source.schema.revision, target_schema: target.schema.revision,
        lens_spec: kernel_lens::LensSpecId(sid(base+5)), semantic_pins: kernel_lens::SemanticManifestId(sid(base+6)),
        encoding_version: 1, complement: Value::Unit,
    }, kernel_lens::ComplementRetention::Forever);
    let mut state = kernel_model::DatabaseState::default();
    state.lifecycle.entities.insert(entity); state.lifecycle.roots.insert(entity);
    state.model.carriers.entry(kind).or_default().insert(entity);
    state.model.fields.insert((field,entity), Value::I64(1));
    let mut physical = PhysicalStore::default(); let mut layouts = BTreeMap::new();
    for (rel, rows) in [(left,(0..4096).map(|n|vec![Value::I64(n)]).collect::<Vec<_>>()),(right,vec![vec![Value::I64(1)]])] {
        state.model.relations.insert(rel,rows.clone());
        physical.install(rel, LayoutBinding::RECOVERY_ROW_STORE, NativeRelation::row_store(rows)).unwrap();
        layouts.insert(rel,LayoutBinding::RECOVERY_ROW_STORE);
    }
    // Every predicate preserves all 4096 source rows. The observation alone,
    // rather than the one-field write, exceeds the lease's work envelope.
    let query = (0..5).fold(RelExpr::Scan(left), |input,_| RelExpr::FilterEqColumns {
        input: Box::new(input), left_column: 0, right_column: 0, equivalence: eq,
    });
    let mut plan = MaterializedRelPlanState::build(&query,&state.model,&source,&registry).unwrap();
    plan.bind_revision(RevisionId::new(base)).unwrap();
    let capsule = kernel_query::RelCausalCapsule::capture(&plan).unwrap();
    let obs = RuntimeRelationalCausalObservation {
        observation_id: 17, observed_revision: RevisionId::new(base), capsule,
        intent_prefix: kernel_durability::DurableIntentPrefix::empty(), plan_factor_count_proof700: None,
        multi_root_count_proof703: None, mixed_count_sum_proof707: None, forest_cohort_receipt732: None,
    };
    let revision = kernel_revision::Revision::build(RevisionId::new(base),&source,&registry,state).unwrap();
    let bundle = RuntimeRevisionBundle::build(revision,physical,layouts,&[],&registry).unwrap();
    let dir=durable_test_dir(&format!("ingress-i0012-relational-exhaustion-{mode}"));
    let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile})
        .with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();
    full.checkpoint().unwrap();let native=Arc::new(full.into_rowless_authority().unwrap());
    let initial=native.snapshot().unwrap();
    let original_handles=initial.physical_direct_root().relation(left).unwrap().occurrence().occurrence_handles_in_logical_order();
    let mut next=initial.rowless_revision().clone_non_relation_state();
    next.non_relation_mut().fields.insert((field,entity),Value::I64(2));
    let delta=DurableModelDelta::between_nonrelation(initial.rowless_revision().non_relation_view(),next.view());
    let tx=ClientTransactionId::new(u128::from(base+10));
    let digest=kernel_durability::ClientIntentGuardDigest::canonical(b"I0012 expensive observation");
    let mut worker=None;
    let source_revision=initial.revision_id(); let semantic_revision=source.revision();
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+20)),&source,&program,&complement,4,true,|attempt,candidate| {
        assert_eq!(attempt,0);assert_eq!(native.test_lease_building_i0005(),Some(false));
        let before=native.test_lease_remaining1098().unwrap();
        assert!(before.0>0&&before.3>0);
        assert_eq!(candidate.target.rowless_revision().non_relation_view().fields[&(renamed,entity)],Value::I64(1));
        let rt=Arc::clone(&native);let delta=delta.clone();let obs=obs.clone();
        worker=Some(std::thread::spawn(move|| rt.commit_current_schema_intent_guarded432(tx,source_revision,semantic_revision,&[],&delta,Some(digest),None,&[obs])));
        let until=std::time::Instant::now()+std::time::Duration::from_secs(60);
        while !native.test_lease_parked1098(){assert!(std::time::Instant::now()<until,"observation writer did not park");assert!(!worker.as_ref().unwrap().is_finished(),"writer returned instead of parking");std::thread::yield_now();}
        let (serving,next)=native.test_fifo_tickets_i0008(); assert_eq!(next.wrapping_sub(serving),1);
        assert_eq!(native.test_lease_remaining1098(),Some(before));
        assert_eq!(native.snapshot().unwrap().revision_id(),source_revision);
        assert_eq!(native.snapshot().unwrap().rowless_revision().non_relation_view().fields[&(field,entity)],Value::I64(1));
        println!("I0012 relational work exhaustion parked mode={mode} rows=4096 remaining_work={}",before.3);
    }).unwrap();
    let result=worker.unwrap().join().unwrap();
    assert!(matches!(result,Err(DurableRuntimeCommitError::Runtime(PhysicalExecutionError::StalePreparedTransition))|Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable{..})),"unexpected parked result {result:?}");
    let head=native.snapshot().unwrap();assert_eq!(head.revision_id(),RevisionId::new(base+1));
    assert_eq!(head.rowless_revision().non_relation_view().fields[&(renamed,entity)],Value::I64(1));
    assert_eq!(head.physical_direct_root().relation(left).unwrap().occurrence().occurrence_handles_in_logical_order(),original_handles);
    let mut next=head.rowless_revision().clone_non_relation_state();next.non_relation_mut().fields.insert((renamed,entity),Value::I64(2));
    let delta=DurableModelDelta::between_nonrelation(head.rowless_revision().non_relation_view(),next.view());
    assert!(matches!(native.commit_current_schema_intent411(tx,head.revision_id(),target.revision(),&[],&delta).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
    drop(head);drop(initial);drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);let head=cold.snapshot().unwrap();
    assert_eq!(head.revision_id(),RevisionId::new(base+2));
    assert_eq!(head.rowless_revision().non_relation_view().fields[&(renamed,entity)],Value::I64(2));
    assert_eq!(head.physical_direct_root().relation(left).unwrap().occurrence().occurrence_handles_in_logical_order(),original_handles);
    cont1089_verify_semantic_oracle(head.root(),&registry);
    drop(head);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("I0012 relational work exhaustion mode={mode} PASS");
}

#[test]
fn ingress_i0012_relational_exhaustion_rolling_lease(){for mode in 0..3{ingress_i0012_guard_exhaustion_case(mode);}}
