fn ingress_i0014_prefix_case(mode: u64, staged: bool, transformed: bool, baseline_negative: bool) {
    let base = 2_180_000 + mode * 100 + u64::from(staged) * 10 + u64::from(transformed) * 1000;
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
    let observe = |query: RelExpr, observation_id| {
        let mut plan = MaterializedRelPlanState::build(&query, &state.model, &context, &registry).unwrap();
        plan.bind_revision(RevisionId::new(base)).unwrap();
        RuntimeRelationalCausalObservation { observation_id, observed_revision: RevisionId::new(base),
            intent_prefix: kernel_durability::DurableIntentPrefix::empty(),
            capsule: kernel_query::RelCausalCapsule::capture(&plan).unwrap(), plan_factor_count_proof700:None,
            multi_root_count_proof703:None, mixed_count_sum_proof707:None, forest_cohort_receipt732:None }
    };
    let valid_relational = [observe(RelExpr::Project { input: Box::new(RelExpr::FilterEqConst {input:Box::new(RelExpr::Scan(text_relation)),column:0,value:Value::Text("KEEP".into()),equivalence:text_eq}), columns: vec![0,0] }, 1)];
    let invalid_relational = [observe(RelExpr::Scan(text_relation), 2)];
    let staged_mutation = |relation, row| kernel_durability::DurableRelationMutation {
        relation, inserted: vec![row], removed: vec![], object_field_writes: vec![], authorization: Default::default(),
    };
    let prefix = kernel_durability::DurableIntentPrefix::empty()
        .append(vec![staged_mutation(right, row(7))])
        .append(vec![staged_mutation(text_relation, text_row("ignored suffix"))]);
    let mut prefixed_model = state.model.clone();
    prefixed_model.relations.get_mut(&right).unwrap().push(row(7));
    prefixed_model.relations.get_mut(&text_relation).unwrap().push(text_row("ignored suffix"));
    let prefix_query = RelExpr::Scan(text_relation);
    let mut prefix_plan = MaterializedRelPlanState::build(&prefix_query, &prefixed_model, &context, &registry).unwrap();
    prefix_plan.bind_revision(RevisionId::new(base)).unwrap();
    let prefix_observation = RuntimeRelationalCausalObservation {
        observation_id: 17, observed_revision: RevisionId::new(base), intent_prefix: prefix.clone(),
        capsule: kernel_query::RelCausalCapsule::capture(&prefix_plan).unwrap(),
        plan_factor_count_proof700: None, multi_root_count_proof703: None, mixed_count_sum_proof707: None, forest_cohort_receipt732: None,
    };
    let relational = &valid_relational[..];
    let revision = kernel_revision::Revision::build(RevisionId::new(base), &context, &registry, state).unwrap();
    let bundle = RuntimeRevisionBundle::build(revision, physical, layouts, &specs, &registry).unwrap();
    let dir = durable_test_dir(&format!("ingress-i0014-{mode}-{staged}-{baseline_negative}-{transformed}"));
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
    let digest = kernel_durability::ClientIntentGuardDigest::canonical(b"I0014 exact observed field=1");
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
        let mut r=vec![row(7),row(8)];if step>=1{r.push(row(7));}if migrated{r.extend(r.clone());}
        for (rel,rows) in [(left,&l),(right,&r)] { assert_eq!(bundle.physical_direct_root().relation(rel).unwrap().ordered().unwrap().into_iter().map(|(_,v)|v).collect::<Vec<_>>(),*rows); }
        let mut text_expected = vec![text_row("keep"), text_row("other")];
        if step>=1 { text_expected.push(text_row("ignored suffix")); }
        assert_eq!(bundle.physical_direct_root().relation(text_relation).unwrap().ordered().unwrap().into_iter().map(|(_,v)|v).collect::<Vec<_>>(),text_expected);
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
                let text_delta=RelationDelta{inserted:vec![text_row("ignored suffix")],removed:vec![],result_type:RelExpr::Scan(text_relation).typecheck(&context,&registry).unwrap()};
                let first_edits=&[RevisionRelationMutation{relation:right,delta:&right_delta,object_field_writes:&[],authorization:Default::default()}, RevisionRelationMutation{relation:text_relation,delta:&text_delta,object_field_writes:&[],authorization:Default::default()}];
                assert!(matches!(native.commit_current_schema_intent_guarded432(id,revision,context.revision(),first_edits,&delta,Some(digest),Some(&guard),std::slice::from_ref(&prefix_observation)).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
                if baseline_negative {assert!(native.test_lease_remaining1098().is_none());return;}
                let after=native.test_lease_remaining1098().unwrap();
                assert_eq!(after.0,before.0-1); assert!(before.1-after.1>=7); assert!(before.3-after.3 >= usize::try_from(native.test_source_wire1111(revision,RevisionId::new(revision.raw()+1))).unwrap());
                assert!(matches!(native.commit_current_schema_intent_guarded432(id,revision,context.revision(),first_edits,&delta,Some(digest),Some(&guard),std::slice::from_ref(&prefix_observation)).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));
                assert_eq!(native.test_lease_remaining1098(),Some(after));
                let live = native.snapshot().unwrap().root().cont664_relational_capsule_at(RevisionId::new(base+1),17).unwrap();
                assert_eq!(live.revision(),RevisionId::new(base+2));
                assert_eq!(live.query(),&prefix_query);
                let future=BTreeMap::from([(text_relation,RelationDelta{inserted:vec![],removed:vec![text_row("ignored suffix")],result_type:prefix_query.typecheck(&context,&registry).unwrap()})]);
                assert_eq!(live.impact_relation_deltas(&future,&context,&registry).unwrap(),prefix_observation.capsule.impact_relation_deltas(&future,&context,&registry).unwrap());
                println!("I0014 head guard charged coords={} bytes={} work={}",before.1-after.1,before.2-after.2,before.3-after.3);
            }
            2 => {
                {
                    let bad=RowlessMixedRevisionTransitionRequest465{relational_observations:&invalid_relational,..request};
                    assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&bad),Err(DurableRuntimeCommitError::GuardDependencyConflict(_))));
                    assert_eq!(native.test_lease_remaining1098(),Some(before));assert_eq!(native.snapshot().unwrap().revision_id(),revision);
                    println!("I0014 stale relational conflict rejected");
                }
                assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&request).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
                let after=native.test_lease_remaining1098().unwrap();assert_eq!(after.0,before.0-1);
                assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&request).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(native.test_lease_remaining1098(),Some(after));
                println!("I0014 independent stale guarded mixed PASS");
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
                println!("I0014 stale observation ABA rejected, fresh intent accepted");
            }
            _=>unreachable!(),
        }
        let after=native.test_lease_remaining1098().expect("guarded commit retains lease");assert_eq!(after.0,before.0-1);
        verify(native.snapshot().unwrap().root(),step,false);
    });
    if baseline_negative {assert!(result.is_err());verify(native.snapshot().unwrap().root(),1,false);drop(native);let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),1,false);drop(cold);println!("I0014 baseline-negative PASS");}
    else {
        result.unwrap();assert_eq!(attempts,6);verify(native.snapshot().unwrap().root(),5,true);verify(initial.root(),0,false);drop(native);
        let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),5,true);
        let first_history = cold.revision_history(RevisionId::new(base+1)).unwrap().unwrap();
        let first_receipt = first_history.iter().find(|effect| effect.transaction_id == ClientTransactionId::new(u128::from(base+31))).unwrap();
        assert_eq!(first_receipt.relational_causal_observations[0].intent_prefix,prefix);
        let pinned = cold.snapshot().unwrap();
        let rebuilt = pinned.test_retained_relational_capsule_i0014(RevisionId::new(base+5),first_receipt.effect_id,17).unwrap();
        assert_eq!(rebuilt.revision(),RevisionId::new(base+2));
        assert_eq!(rebuilt.query(),&prefix_query);
        let future = BTreeMap::from([(text_relation,RelationDelta { inserted: vec![], removed: vec![text_row("ignored suffix")],result_type:prefix_query.typecheck(&context,&registry).unwrap() })]);
        assert_eq!(rebuilt.impact_relation_deltas(&future,&context,&registry).unwrap(),prefix_observation.capsule.impact_relation_deltas(&future,&context,&registry).unwrap());
        drop(pinned);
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
        println!("I0014 retained scalar/joint/relational guard receipt PASS");
        assert!(matches!(cold.commit_mixed_revision_source_issued465(tx,&request).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{target_revision} if target_revision==RevisionId::new(base+2)));
        let changed=RowlessMixedRevisionTransitionRequest465{client_guard_digest:Some(kernel_durability::ClientIntentGuardDigest::canonical(b"different guard")),..request};
        assert!(matches!(cold.commit_mixed_revision_source_issued465(tx,&changed),Err(DurableRuntimeCommitError::TransactionIdConflict{..})));
        match cold.checkpoint_rowless458(){Ok(_)=>{cold.compact_obsolete_generations_rowless456().unwrap();println!("I0014 checkpoint PASS");},Err(error)=>{let msg=format!("{error:?}");assert!(msg.contains("exact occurrence")||msg.contains("archival source")||msg.contains("historical"),"unexpected checkpoint {msg}");println!("I0014 checkpoint BLOCKED {error:?}");}}
        drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),5,true);drop(cold);
        println!("I0014 guard mode={mode} staged={staged} transformed={transformed} PASS");
    }
    if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
}
#[test]
fn ingress_i0014_prefix_rolling_lease(){for mode in 0..3 {for staged in [false,true] {for transformed in [false,true] {ingress_i0014_prefix_case(mode,staged,transformed,false);}}}}
#[test]
#[ignore = "baseline negative: run against I0013 production"]
fn ingress_i0014_prefix_baseline_negative(){ingress_i0014_prefix_case(0,false,false,true);}

fn ingress_i0014_prefix_exhaustion_case(mode: u64) {
    let base = 2_190_000 + mode * 100;
    let (mut source, mut registry, left, right, _eq) = two_relation_context();
    let (text_relation, text_eq) = (sid(base+50), sid(base+51));
    let digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
    source.environment.pin_module(text_eq,digest);
    source.schema.define_relation(RelationDef {id:text_relation, columns:vec![TypeExpr::Scalar(ScalarType::Text)],semantics:RelationSemantics::Bag{column_equivalences:vec![text_eq]}}).unwrap();
    let (kind, field, renamed) = (sid(base+1),sid(base+2),sid(base+3));
    let entity = EntityId::new(u128::from(base+4));
    let ty = TypeExpr::Scalar(ScalarType::I64);
    source.schema.define_field(FieldDef { id: field, owner: kind, value: ty.clone() }).unwrap();
    let mut target = source.clone();
    target.schema = Schema::new(SchemaRevisionId::new(base+1));
    target.schema.define_field(FieldDef { id: renamed, owner: kind, value: ty }).unwrap();
    for rel in [left,right,text_relation] { target.schema.define_relation_with_column_ids(source.schema.relation(rel).unwrap().clone(),source.schema.relation_column_ids(rel).unwrap().to_vec()).unwrap(); }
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
    for (rel, rows) in [(left,vec![vec![Value::I64(0)],vec![Value::I64(1)]]),(right,vec![vec![Value::I64(1)]]),(text_relation,vec![vec![Value::Text("original".into())],vec![Value::Text("small".into())]])] {
        state.model.relations.insert(rel,rows.clone());
        physical.install(rel, LayoutBinding::RECOVERY_ROW_STORE, NativeRelation::row_store(rows)).unwrap();
        layouts.insert(rel,LayoutBinding::RECOVERY_ROW_STORE);
    }
    // The committed rows are small; only the staged prefix has a large payload.
    let query = RelExpr::Scan(text_relation);
    let large = vec![Value::Text("x".repeat(65536).into())];
    let prefix = kernel_durability::DurableIntentPrefix::empty().append(vec![kernel_durability::DurableRelationMutation {
        relation:text_relation, inserted:vec![large.clone()],removed:vec![],object_field_writes:vec![],authorization:Default::default(),
    }]);
    let mut staged_model=state.model.clone();staged_model.relations.get_mut(&text_relation).unwrap().push(large);
    let mut plan = MaterializedRelPlanState::build(&query,&staged_model,&source,&registry).unwrap();
    plan.bind_revision(RevisionId::new(base)).unwrap();
    let capsule = kernel_query::RelCausalCapsule::capture(&plan).unwrap();
    let obs = RuntimeRelationalCausalObservation {
        observation_id: 17, observed_revision: RevisionId::new(base), capsule,
        intent_prefix: prefix, plan_factor_count_proof700: None,
        multi_root_count_proof703: None, mixed_count_sum_proof707: None, forest_cohort_receipt732: None,
    };
    let revision = kernel_revision::Revision::build(RevisionId::new(base),&source,&registry,state).unwrap();
    let bundle = RuntimeRevisionBundle::build(revision,physical,layouts,&[],&registry).unwrap();
    let dir=durable_test_dir(&format!("ingress-i0014-prefix-exhaustion-{mode}"));
    let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile})
        .with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();
    full.checkpoint().unwrap();let native=Arc::new(full.into_rowless_authority().unwrap());
    let initial=native.snapshot().unwrap();
    let original_handles=initial.physical_direct_root().relation(text_relation).unwrap().occurrence().occurrence_handles_in_logical_order();
    let mut next=initial.rowless_revision().clone_non_relation_state();
    next.non_relation_mut().fields.insert((field,entity),Value::I64(2));
    let delta=DurableModelDelta::between_nonrelation(initial.rowless_revision().non_relation_view(),next.view());
    let tx=ClientTransactionId::new(u128::from(base+10));
    let digest=kernel_durability::ClientIntentGuardDigest::canonical(b"I0014 expensive observation");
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
        println!("I0014 prefix-only work exhaustion parked mode={mode} rows=2 payload=65536 remaining_work={}",before.3);
    }).unwrap();
    let result=worker.unwrap().join().unwrap();
    assert!(matches!(result,Err(DurableRuntimeCommitError::Runtime(PhysicalExecutionError::StalePreparedTransition))|Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable{..})),"unexpected parked result {result:?}");
    let head=native.snapshot().unwrap();assert_eq!(head.revision_id(),RevisionId::new(base+1));
    assert_eq!(head.rowless_revision().non_relation_view().fields[&(renamed,entity)],Value::I64(1));
    assert_eq!(head.physical_direct_root().relation(text_relation).unwrap().occurrence().occurrence_handles_in_logical_order(),original_handles);
    let mut next=head.rowless_revision().clone_non_relation_state();next.non_relation_mut().fields.insert((renamed,entity),Value::I64(2));
    let delta=DurableModelDelta::between_nonrelation(head.rowless_revision().non_relation_view(),next.view());
    assert!(matches!(native.commit_current_schema_intent411(tx,head.revision_id(),target.revision(),&[],&delta).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
    drop(head);drop(initial);drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);let head=cold.snapshot().unwrap();
    assert_eq!(head.revision_id(),RevisionId::new(base+2));
    assert_eq!(head.rowless_revision().non_relation_view().fields[&(renamed,entity)],Value::I64(2));
    assert_eq!(head.physical_direct_root().relation(text_relation).unwrap().occurrence().occurrence_handles_in_logical_order(),original_handles);
    cont1089_verify_semantic_oracle(head.root(),&registry);
    drop(head);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("I0014 prefix-only work exhaustion mode={mode} PASS");
}

#[test]
fn ingress_i0014_prefix_work_exhaustion(){for mode in 0..3 {ingress_i0014_prefix_exhaustion_case(mode);}}

fn ingress_i0014_stale_object_case(mode:u64, staged:bool, query_rewrite:bool, baseline:bool) {
    let base=2_200_000+mode*100+u64::from(staged)*10+u64::from(query_rewrite)*1000;
    let (mut source,mut registry,left,right,eq)=two_relation_context();
    let (object,kind,target_kind,identity,reference,owner_eq,target_eq,aux,renamed)=(sid(base+1),sid(base+2),sid(base+3),sid(base+4),sid(base+5),sid(base+6),sid(base+7),sid(base+8),sid(base+9));
    let (owner,old_target,new_target)=(EntityId::new(u128::from(base+11)),EntityId::new(u128::from(base+12)),EntityId::new(u128::from(base+13)));
    source.environment.pin_module(owner_eq,registry.install_equivalence(EquivalenceModule::HistoricalEntityIdExact(kind)));
    source.environment.pin_module(target_eq,registry.install_equivalence(EquivalenceModule::HistoricalEntityIdExact(target_kind)));
    let define=|schema:&mut Schema,aux|{
        schema.define_field(FieldDef{id:reference,owner:kind,value:TypeExpr::Scalar(ScalarType::LiveEntityRef(target_kind))}).unwrap();
        schema.define_field(FieldDef{id:aux,owner:kind,value:TypeExpr::Scalar(ScalarType::I64)}).unwrap();
        schema.define_relation_with_column_ids(RelationDef{id:object,columns:vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(kind)),TypeExpr::Scalar(ScalarType::HistoricalEntityId(target_kind))],semantics:RelationSemantics::Set{column_equivalences:vec![owner_eq,target_eq]}},vec![identity,reference]).unwrap();
        schema.define_object(kernel_schema::ObjectDef{relation:object,entity_type:kind,identity_column:identity}).unwrap();
    };define(&mut source.schema,aux);
    let mut target=source.clone();target.schema=Schema::new(SchemaRevisionId::new(base+1));define(&mut target.schema,renamed);
    for (i,relation) in [left,right].into_iter().enumerate(){target.schema.define_relation_with_column_ids(source.schema.relation(relation).unwrap().clone(),if query_rewrite{vec![sid(base+20+i as u64)]}else{source.schema.relation_column_ids(relation).unwrap().to_vec()}).unwrap();}
    let rewrites=if query_rewrite{vec![kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:left,transform:RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(left)),column:0,value:Value::I64(7),equivalence:eq}}),kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:right,transform:RelExpr::Union{left:Box::new(RelExpr::Scan(right)),right:Box::new(RelExpr::Scan(right))}})]}else{vec![]};
    let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![kernel_transport::MigrationFieldRewrite{source_fields:vec![aux],target_field:renamed,transform:kernel_query::ExactQuery::new(kernel_query::Expr::ProductField{input:Box::new(kernel_query::Expr::Input),field:aux})}],rewrites);
    assert!(program.verify(&source,&registry).is_ok());
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:source.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+22)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+23)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let live=|id|Value::LiveEntityRef{entity_type:target_kind,id};
    let object_row=|id|vec![Value::HistoricalEntityId{entity_type:kind,id:owner},Value::HistoricalEntityId{entity_type:target_kind,id}];
    let row=|n|vec![Value::I64(n)];
    let mut state=kernel_model::DatabaseState::default();state.lifecycle.entities.extend([owner,old_target,new_target]);state.lifecycle.roots.extend([owner,old_target,new_target]);state.model.carriers.entry(kind).or_default().insert(owner);state.model.carriers.entry(target_kind).or_default().extend([old_target,new_target]);state.model.fields.insert((reference,owner),live(old_target));state.model.fields.insert((aux,owner),Value::I64(1));state.model.relations.insert(object,vec![object_row(old_target)]);
    for relation in [left,right]{state.model.relations.insert(relation,vec![row(7),row(8)]);}
    let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();for (&relation,rows) in &state.model.relations{physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows.iter().cloned().collect())).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let join=|a,b|RelExpr::JoinEq{left:Box::new(a),right:Box::new(b),left_column:0,right_column:0,equivalence:eq};
    let mat=kernel_types::MaterializationId::new(u128::from(base+24));let object_mat=kernel_types::MaterializationId::new(u128::from(base+25));
    let specs=[RuntimeMaterializationSpec{id:mat,query:RelExpr::Group{input:Box::new(join(join(RelExpr::Scan(left),RelExpr::Scan(right)),RelExpr::Scan(right))),group_columns:vec![],group_equivalences:vec![],aggregate:AggregateSpec::Count{result_equivalence:eq}}},RuntimeMaterializationSpec{id:object_mat,query:RelExpr::Scan(object)}];
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&source,&registry,state).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let dir=durable_test_dir(&format!("ingress-i0014-object-{mode}-{staged}-{query_rewrite}-{baseline}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let before_aba=native.snapshot().unwrap();
    for step in 0..2{
        let head=native.snapshot().unwrap();let mut next=head.rowless_revision().clone_non_relation_state();
        let m=next.non_relation_mut();if step==0{m.lifecycle.entities.remove(&new_target);m.lifecycle.roots.remove(&new_target);m.carriers.get_mut(&target_kind).unwrap().remove(&new_target);}else{m.lifecycle.entities.insert(new_target);m.lifecycle.roots.insert(new_target);m.carriers.get_mut(&target_kind).unwrap().insert(new_target);}
        let delta=DurableModelDelta::between_nonrelation(head.rowless_revision().non_relation_view(),next.view());
        assert!(matches!(native.commit_current_schema_intent411(ClientTransactionId::new(u128::from(base+30+step)),head.revision_id(),source.revision(),&[],&delta).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
    }
    let formation=native.snapshot().unwrap();
    let handle=|snapshot:&RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>|snapshot.physical_direct_root().relation(object).unwrap().occurrence().occurrence_handles_in_logical_order()[0];
    let original_handle=handle(&formation);assert_eq!(handle(&before_aba),original_handle);
    let model_for=|snapshot:&RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,id|{let mut next=snapshot.rowless_revision().clone_non_relation_state();next.non_relation_mut().fields.insert((reference,owner),live(id));DurableModelDelta::between_nonrelation(snapshot.rowless_revision().non_relation_view(),next.view())};
    let original_model=model_for(&formation,new_target);let aba_model=model_for(&before_aba,new_target);
    let relation_delta=|old,new|RelationDelta{removed:vec![object_row(old)],inserted:vec![object_row(new)],result_type:RelExpr::Scan(object).typecheck(&source,&registry).unwrap()};
    let delta=relation_delta(old_target,new_target);let annotations=[kernel_durability::DurableObjectFieldWrite{owner,field:reference,value:live(new_target)}];let edits=[RevisionRelationMutation{relation:object,delta:&delta,object_field_writes:&annotations,authorization:kernel_durability::DurableRelationAuthorization{relation_write:true,..Default::default()}}];
    let coordinates=[(object,original_handle)];
    let request=RowlessMixedRevisionTransitionRequest465{source_revision:formation.revision_id(),source_semantic_revision:source.revision(),target_revision:RevisionId::new(formation.revision_id().raw()+1),mutations:&edits,model_delta:&original_model,client_guard_digest:None,guard_observation:None,relational_observations:&[],source_handle_transport:Some(crate::runtime_impl::SourceHandleTransport508{formation:&formation,coordinates:&coordinates})};
    let aba=RowlessMixedRevisionTransitionRequest465{source_revision:before_aba.revision_id(),target_revision:RevisionId::new(before_aba.revision_id().raw()+1),model_delta:&aba_model,source_handle_transport:Some(crate::runtime_impl::SourceHandleTransport508{formation:&before_aba,coordinates:&coordinates}),..request};
    let mut next=formation.rowless_revision().clone_non_relation_state();next.non_relation_mut().fields.insert((aux,owner),Value::I64(2));let independent=DurableModelDelta::between_nonrelation(formation.rowless_revision().non_relation_view(),next.view());let right_delta=RelationDelta{inserted:vec![row(7)],removed:vec![],result_type:RelExpr::Scan(right).typecheck(&source,&registry).unwrap()};let independent_edits=[RevisionRelationMutation{relation:right,delta:&right_delta,object_field_writes:&[],authorization:Default::default()}];
    native.commit_current_schema_intent411(ClientTransactionId::new(u128::from(base+32)),formation.revision_id(),source.revision(),&independent_edits,&independent).unwrap();
    let verify=|bundle:&RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,id,migrated:bool|{
        let view=bundle.rowless_revision().non_relation_view();assert_eq!(view.fields[&(reference,owner)],live(id));assert_eq!(view.fields[&(if migrated{renamed}else{aux},owner)],Value::I64(2));
        assert_eq!(bundle.physical_direct_root().relation(object).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),vec![object_row(id)]);
        assert_eq!(bundle.materialization(object_mat).unwrap().output_value(if migrated{&target}else{&source},&registry).unwrap().rows(),&[object_row(id)]);
        let count=if migrated&&query_rewrite{16}else{5};assert_eq!(bundle.materialization(mat).unwrap().output_value(if migrated{&target}else{&source},&registry).unwrap().rows(),&[row(count)]);assert!(bundle.violation_state().is_zero());cont1089_verify_semantic_oracle(bundle,&registry);
    };
    let tx=ClientTransactionId::new(u128::from(base+33));let rejected_tx=ClientTransactionId::new(u128::from(base+34));let mut accepted_handle=None;let mut calls=0;
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+40)),&source,&program,&complement,5,staged,|attempt,candidate|{
        calls+=1;let head=native.snapshot().unwrap();let rev=head.revision_id();verify(&candidate.target,if attempt==1||attempt>=3{new_target}else{old_target},true);if attempt>=3||(baseline&&attempt>0){return;}
        assert_eq!(native.test_lease_building_i0005(),Some(!staged&&attempt==0));let before=native.test_lease_remaining1098().unwrap();
        if attempt==0{
            let err=native.commit_mixed_revision_source_issued465(rejected_tx,&aba).unwrap_err();
            if baseline{assert!(matches!(err,DurableRuntimeCommitError::SchemaAwareTransitionUnavailable{..}));assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&request),Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable{..})));assert_eq!(native.test_lease_remaining1098(),Some(before));println!("I0014 object baseline-negative PASS");return;}
            assert!(matches!(err,DurableRuntimeCommitError::GuardDependencyConflict(_)),"unexpected target identity ABA {err:?}");assert_eq!(native.snapshot().unwrap().revision_id(),rev);assert_eq!(native.test_lease_remaining1098(),Some(before));
            assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&request).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));let after=native.test_lease_remaining1098().unwrap();assert_eq!(after.0,before.0-1);assert!(after.1<before.1&&after.3<before.3);
            assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&request).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(native.test_lease_remaining1098(),Some(after));let new=native.snapshot().unwrap();verify(new.root(),new_target,false);assert_ne!(handle(&new),original_handle);accepted_handle=Some(handle(&new));println!("I0014 stale object accepted and target identity ABA rejected mode={mode} staged={staged} query={query_rewrite}");
        }else if attempt==1{
            let reverse=relation_delta(new_target,old_target);let writes=[kernel_durability::DurableObjectFieldWrite{owner,field:reference,value:live(old_target)}];let edits=[RevisionRelationMutation{relation:object,delta:&reverse,object_field_writes:&writes,authorization:kernel_durability::DurableRelationAuthorization{relation_write:true,..Default::default()}}];
            native.commit_current_schema_intent411(ClientTransactionId::new(u128::from(base+35)),rev,source.revision(),&edits,&model_for(&head,old_target)).unwrap();let now=native.snapshot().unwrap();verify(now.root(),old_target,false);assert_ne!(handle(&now),original_handle);assert_ne!(Some(handle(&now)),accepted_handle);assert_eq!(native.test_lease_remaining1098().unwrap().0,before.0-1);
        }else{
            assert!(matches!(native.commit_mixed_revision_source_issued465(rejected_tx,&request),Err(DurableRuntimeCommitError::GuardDependencyConflict(_))|Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable{..})));assert_eq!(native.snapshot().unwrap().revision_id(),rev);assert_eq!(native.test_lease_remaining1098(),Some(before));
            let fresh_model=model_for(&head,new_target);let fresh_coordinates=[(object,handle(&head))];let fresh=RowlessMixedRevisionTransitionRequest465{source_revision:rev,target_revision:RevisionId::new(rev.raw()+1),model_delta:&fresh_model,source_handle_transport:Some(crate::runtime_impl::SourceHandleTransport508{formation:&head,coordinates:&fresh_coordinates}),..request};
            assert!(matches!(native.commit_mixed_revision_source_issued465(rejected_tx,&fresh).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));let now=native.snapshot().unwrap();verify(now.root(),new_target,false);assert_ne!(handle(&now),original_handle);assert_ne!(Some(handle(&now)),accepted_handle);assert_eq!(native.test_lease_remaining1098().unwrap().0,before.0-1);println!("I0014 stale object write ABA rejected and fresh intent accepted");
        }
    }).unwrap();
    assert_eq!(calls,if baseline{1}else{4});verify(native.snapshot().unwrap().root(),if baseline{old_target}else{new_target},true);drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),if baseline{old_target}else{new_target},true);
    if !baseline{assert!(matches!(cold.commit_mixed_revision_source_issued465(tx,&request).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));match cold.checkpoint_rowless458(){Ok(_)=>{cold.compact_obsolete_generations_rowless456().unwrap();println!("I0014 object checkpoint PASS");},Err(e)=>{assert!(format!("{e:?}").contains("historical")||format!("{e:?}").contains("archival")||format!("{e:?}").contains("exact occurrence"),"unexpected checkpoint {e:?}");println!("I0014 object checkpoint BLOCKED {e:?}");}}}
    drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),if baseline{old_target}else{new_target},true);drop(cold);
    if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}println!("I0014 object mode={mode} staged={staged} query={query_rewrite} baseline={baseline} PASS");
}

#[test]
fn ingress_i0014_stale_object_rolling_lease(){for mode in 0..3{for staged in [false,true]{for query in [false,true]{ingress_i0014_stale_object_case(mode,staged,query,false);}}}}
#[test]
#[ignore="baseline negative: run against I0013 production"]
fn ingress_i0014_stale_object_baseline_negative(){ingress_i0014_stale_object_case(0,false,false,true);}
