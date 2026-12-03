fn ingress_i0013_text_case(mode: u64, staged: bool, transformed: bool, baseline_negative: bool) {
    ingress_i0013_payload_case1148(mode, staged, transformed, baseline_negative, false);
}
fn ingress_i0013_payload_case1148(mode: u64, staged: bool, transformed: bool, baseline_negative: bool, compound: bool) {
    let base = 2_150_000 + mode * 100 + u64::from(staged) * 10 + u64::from(transformed) * 1000 + u64::from(compound) * 20000;
    let (mut context, mut registry, left, right, eq) = two_relation_context();
    let (text_relation, text_eq) = (sid(base+50), sid(base+51));
    let text_digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
    context.environment.pin_module(text_eq, text_digest);
    let text = TypeExpr::Scalar(ScalarType::Text);
    let (a,b,tag,opt,seq,sum,prod)=(sid(base+60),sid(base+61),sid(base+62),sid(base+63),sid(base+64),sid(base+65),sid(base+66));
    let definitions = if compound { vec![
        (opt, kernel_schema::StructuralEquivalenceDef::Option { inner: text_eq }),
        (seq, kernel_schema::StructuralEquivalenceDef::Seq { element: opt }),
        (sum, kernel_schema::StructuralEquivalenceDef::Sum { variants: BTreeMap::from([(tag,text_eq)]) }),
        (prod, kernel_schema::StructuralEquivalenceDef::Product { fields: BTreeMap::from([(a,seq),(b,sum)]) }),
    ] } else { vec![] };
    for (id, def) in &definitions { context.schema.define_structural_equivalence(*id,def.clone()).unwrap(); }
    let (ty, text_eq) = if compound {(TypeExpr::Product(BTreeMap::from([(a,TypeExpr::Seq(Box::new(TypeExpr::Option(Box::new(text.clone()))))),(b,TypeExpr::Sum(BTreeMap::from([(tag,text.clone())])))])),prod)}else{(text,text_eq)};
    context.schema.define_relation(RelationDef { id: text_relation, columns: vec![ty],
        semantics: RelationSemantics::Bag { column_equivalences: vec![text_eq] } }).unwrap();
    let atom = |s: &str| if compound { Value::Product([(a,Value::Seq(vec![Value::Option(None),Value::Option(Some(kernel_model::PayloadBox::new(Value::Text(s.into()))))].into())),(b,Value::Variant {tag,value:kernel_model::PayloadBox::new(Value::Text(s.into()))})].into_iter().collect()) } else { Value::Text(s.into()) };
    let text_row = |s: &str| vec![atom(s)];
    let (kind, field) = (sid(base + 1), sid(base + 2));
    let (observed, unrelated, output, renamed) = (sid(base+11), sid(base+12), sid(base+13), sid(base+14));
    let entity = EntityId::new(u128::from(base + 3));
    context.schema.define_field(FieldDef { id: field, owner: kind, value: TypeExpr::Scalar(ScalarType::I64) }).unwrap();
    context.schema.add_field_rule(field, kernel_schema::FieldRule::I64Range { min: Some(0), max: Some(100) }).unwrap();
    for f in [observed, unrelated, output] { context.schema.define_field(FieldDef { id: f, owner: kind, value: TypeExpr::Scalar(ScalarType::I64) }).unwrap(); }
    let row = |n| vec![Value::I64(n)];
    let mut target = context.clone();
    target.schema = Schema::new(SchemaRevisionId::new(base + 1));
    for (id, def) in &definitions { target.schema.define_structural_equivalence(*id,def.clone()).unwrap(); }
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
    let valid_relational = [observe(RelExpr::Project { input: Box::new(RelExpr::FilterEqConst {input:Box::new(RelExpr::Scan(text_relation)),column:0,value:atom("KEEP"),equivalence:text_eq}), columns: vec![0,0] }, 1)];
    let invalid_relational = [observe(RelExpr::Scan(text_relation), 2)];
    let relational = &valid_relational[..];
    let revision = kernel_revision::Revision::build(RevisionId::new(base), &context, &registry, state).unwrap();
    let bundle = RuntimeRevisionBundle::build(revision, physical, layouts, &specs, &registry).unwrap();
    let dir = durable_test_dir(&format!("ingress-i0013-{mode}-{staged}-{baseline_negative}-{transformed}-{compound}"));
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
    let digest = kernel_durability::ClientIntentGuardDigest::canonical(b"I0013 exact observed field=1");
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
                assert!(matches!(native.commit_current_schema_intent_guarded432(id,revision,context.revision(),first_edits,&delta,Some(digest),Some(&guard),relational).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
                if baseline_negative {assert!(native.test_lease_remaining1098().is_none());return;}
                let after=native.test_lease_remaining1098().unwrap();
                assert_eq!(after.0,before.0-1); assert!(before.1-after.1>=3); assert!(before.3-after.3 >= usize::try_from(native.test_source_wire1111(revision,RevisionId::new(revision.raw()+1))).unwrap());
                assert!(matches!(native.commit_current_schema_intent_guarded432(id,revision,context.revision(),first_edits,&delta,Some(digest),Some(&guard),relational).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));
                assert_eq!(native.test_lease_remaining1098(),Some(after));
                println!("I0013 head guard charged coords={} bytes={} work={}",before.1-after.1,before.2-after.2,before.3-after.3);
            }
            2 => {
                {
                    let bad=RowlessMixedRevisionTransitionRequest465{relational_observations:&invalid_relational,..request};
                    assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&bad),Err(DurableRuntimeCommitError::GuardDependencyConflict(_))));
                    assert_eq!(native.test_lease_remaining1098(),Some(before));assert_eq!(native.snapshot().unwrap().revision_id(),revision);
                    println!("I0013 stale relational conflict rejected");
                }
                assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&request).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
                let after=native.test_lease_remaining1098().unwrap();assert_eq!(after.0,before.0-1);
                assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&request).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(native.test_lease_remaining1098(),Some(after));
                println!("I0013 independent stale guarded mixed PASS");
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
                println!("I0013 stale observation ABA rejected, fresh intent accepted");
            }
            _=>unreachable!(),
        }
        let after=native.test_lease_remaining1098().expect("guarded commit retains lease");assert_eq!(after.0,before.0-1);
        verify(native.snapshot().unwrap().root(),step,false);
    });
    if baseline_negative {assert!(result.is_err());verify(native.snapshot().unwrap().root(),1,false);drop(native);let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),1,false);drop(cold);println!("I0013 baseline-negative PASS");}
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
        println!("I0013 retained scalar/joint/relational guard receipt PASS");
        assert!(matches!(cold.commit_mixed_revision_source_issued465(tx,&request).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{target_revision} if target_revision==RevisionId::new(base+2)));
        let changed=RowlessMixedRevisionTransitionRequest465{client_guard_digest:Some(kernel_durability::ClientIntentGuardDigest::canonical(b"different guard")),..request};
        assert!(matches!(cold.commit_mixed_revision_source_issued465(tx,&changed),Err(DurableRuntimeCommitError::TransactionIdConflict{..})));
        match cold.checkpoint_rowless458(){Ok(_)=>{cold.compact_obsolete_generations_rowless456().unwrap();println!("I0013 checkpoint PASS");},Err(error)=>{let msg=format!("{error:?}");assert!(msg.contains("exact occurrence")||msg.contains("archival source")||msg.contains("historical"),"unexpected checkpoint {msg}");println!("I0013 checkpoint BLOCKED {error:?}");}}
        drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),5,true);drop(cold);
        println!("I0013 guard mode={mode} staged={staged} transformed={transformed} compound={compound} PASS");
    }
    if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
}
#[test]
fn cont1148_ordered_compound_capsule(){for mode in 0..3 {for staged in [false,true] {for transformed in [false,true] {ingress_i0013_payload_case1148(mode,staged,transformed,false,true);}}}}
#[test]
fn ingress_i0013_text_guard_rolling_lease(){for mode in 0..3 {for staged in [false,true] {for transformed in [false,true] {ingress_i0013_text_case(mode,staged,transformed,false);}}}}
#[test]
#[ignore = "baseline negative: run against I0012 production"]
fn ingress_i0013_text_guard_baseline_negative(){ingress_i0013_text_case(0,false,false,true);}

fn ingress_i0013_text_exhaustion_case(mode: u64) {
    let base = 2_160_000 + mode * 100;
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
    for (rel, rows) in [(left,vec![vec![Value::I64(0)],vec![Value::I64(1)]]),(right,vec![vec![Value::I64(1)]]),(text_relation,vec![vec![Value::Text("x".repeat(65536).into())],vec![Value::Text("small".into())]])] {
        state.model.relations.insert(rel,rows.clone());
        physical.install(rel, LayoutBinding::RECOVERY_ROW_STORE, NativeRelation::row_store(rows)).unwrap();
        layouts.insert(rel,LayoutBinding::RECOVERY_ROW_STORE);
    }
    // Two rows are cheap by cardinality, but the pinned text payload is not.
    let query = RelExpr::Scan(text_relation);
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
    let dir=durable_test_dir(&format!("ingress-i0013-text-exhaustion-{mode}"));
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
    let digest=kernel_durability::ClientIntentGuardDigest::canonical(b"I0013 expensive observation");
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
        println!("I0013 relational work exhaustion parked mode={mode} rows=2 payload=65536 remaining_work={}",before.3);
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
    println!("I0013 relational work exhaustion mode={mode} PASS");
}

#[test]
fn ingress_i0013_text_exhaustion_rolling_lease(){for mode in 0..3{ingress_i0013_text_exhaustion_case(mode);}}

fn ingress_i0013_nonincidence_case(mode:u64, staged:bool, baseline:bool, identity_fields:bool, permute:bool) {
    use kernel_schema::{ObjectDef, OwnedRelationshipDef, OrphanPolicyDef};
    let base=2_170_000+mode*100+u64::from(staged)*10+u64::from(permute)*1000;
    let (mut context,mut registry,left,right,eq)=two_relation_context();
    let kinds=[sid(base+1),sid(base+2),sid(base+3)];let objects=[sid(base+4),sid(base+5),sid(base+6)];
    let edges=[sid(base+7),sid(base+8)];let bag=sid(base+9);let fields=[sid(base+20),sid(base+21),sid(base+22)];
    let target_fields=if identity_fields {fields} else {[sid(base+53),sid(base+54),sid(base+55)]};
    let field_increment=if identity_fields{0}else{100};
    let ids=[sid(base+23),sid(base+24),sid(base+25)];let eqs=[sid(base+26),sid(base+27),sid(base+28)];
    let entities=std::array::from_fn::<_,3,_>(|chain|std::array::from_fn::<_,3,_>(|i|EntityId::new(u128::from(base+30+chain as u64*3+i as u64))));let fresh=EntityId::new(u128::from(base+39));
    for i in 0..3{let digest=registry.install_equivalence(EquivalenceModule::HistoricalEntityIdExact(kinds[i]));context.environment.pin_module(eqs[i],digest);}
    let define=|schema:&mut Schema, field_ids:[SemanticId;3], migrated:bool|{
        let object_ids=if migrated {[sid(base+70),sid(base+71),sid(base+72)]} else {ids};
        let edge_ids=if migrated {[sid(base+73),sid(base+74)]}else{[sid(1),sid(2)]};
        for i in 0..3{
            schema.define_field(FieldDef{id:field_ids[i],owner:kinds[i],value:TypeExpr::Scalar(ScalarType::I64)}).unwrap();
            let mut columns=vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(kinds[i]))];
            let mut equivalences=vec![eqs[i]]; let mut column_ids=vec![object_ids[i]];
            if permute { columns.push(TypeExpr::Scalar(ScalarType::I64)); equivalences.push(eq); column_ids.push(sid(base+76+i as u64)); }
            if permute&&migrated {columns.reverse();equivalences.reverse();column_ids.reverse();}
            schema.define_relation_with_column_ids(RelationDef{id:objects[i],columns,semantics:RelationSemantics::Set{column_equivalences:equivalences}},column_ids).unwrap();
            schema.define_object(ObjectDef{relation:objects[i],entity_type:kinds[i],identity_column:object_ids[i]}).unwrap();
        }
        for i in 0..2{
            let mut columns=vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(kinds[i])),TypeExpr::Scalar(ScalarType::HistoricalEntityId(kinds[i+1]))];
            let mut equivalences=vec![eqs[i],eqs[i+1]]; let mut column_ids=edge_ids.to_vec();
            if permute&&migrated {columns.reverse();equivalences.reverse();column_ids.reverse();}
            schema.define_relation_with_column_ids(RelationDef{id:edges[i],columns,semantics:RelationSemantics::Set{column_equivalences:equivalences}},column_ids).unwrap();
            schema.define_owned_relationship(OwnedRelationshipDef{relation:edges[i],target_relation:objects[i+1],target_column:edge_ids[1],orphan_policy:OrphanPolicyDef::DeleteIfUnowned}).unwrap();
        }
        schema.define_relation(RelationDef{id:bag,columns:vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(kinds[1])),TypeExpr::Scalar(ScalarType::HistoricalEntityId(kinds[2]))],semantics:RelationSemantics::Bag{column_equivalences:vec![eqs[1],eqs[2]]}}).unwrap();
    };define(&mut context.schema,fields,false);
    let mut target=context.clone();target.schema=Schema::new(SchemaRevisionId::new(base+1));define(&mut target.schema,target_fields,true);
    for (i,r) in [left,right].into_iter().enumerate(){target.schema.define_relation_with_column_ids(context.schema.relation(r).unwrap().clone(),vec![sid(base+40+i as u64)]).unwrap();}
    let mut field_rewrites:Vec<_>=(0..3).map(|i| kernel_transport::MigrationFieldRewrite { source_fields: vec![fields[i]], target_field: target_fields[i], transform: kernel_query::ExactQuery::new(kernel_query::Expr::AddI64(Box::new(kernel_query::Expr::ProductField {input: Box::new(kernel_query::Expr::Input), field:fields[i]}), Box::new(kernel_query::Expr::Const(Value::I64(100)))) ) }).collect();
    if identity_fields {field_rewrites.clear();}
    let mut relation_rewrites=vec![
        kernel_transport::MigrationRelationRewrite::Rows(kernel_transport::MigrationRowRewrite {
            source_relation:left,target_relation:left,
            columns:vec![kernel_transport::MigrationColumnRewrite {
                source_columns:vec![context.schema.relation_column_ids(left).unwrap()[0]],
                target_column:target.schema.relation_column_ids(left).unwrap()[0],
                transform:kernel_query::ExactQuery::new(kernel_query::Expr::AddI64(Box::new(kernel_query::Expr::ProductField{input:Box::new(kernel_query::Expr::Input),field:context.schema.relation_column_ids(left).unwrap()[0]}),Box::new(kernel_query::Expr::Const(Value::I64(1)))))
            }],
        }),
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:right,transform:RelExpr::Union{left:Box::new(RelExpr::Scan(right)),right:Box::new(RelExpr::Scan(right))}}),
    ];
    for relation in objects.into_iter().chain(edges) {
        let mut source_columns=context.schema.relation_column_ids(relation).unwrap().to_vec();
        if permute {source_columns.reverse();}
        let target_columns=target.schema.relation_column_ids(relation).unwrap();
        relation_rewrites.push(kernel_transport::MigrationRelationRewrite::Rows(kernel_transport::MigrationRowRewrite {
            source_relation:relation,target_relation:relation,
            columns:source_columns.iter().zip(target_columns).map(|(&source_column,&target_column)| kernel_transport::MigrationColumnRewrite {
                source_columns:vec![source_column],target_column,transform:kernel_query::ExactQuery::new(kernel_query::Expr::ProductField {input:Box::new(kernel_query::Expr::Input),field:source_column}),
            }).collect(),
        }));
    }
    let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),field_rewrites,relation_rewrites);
    let transport=program.verify(&context,&registry).unwrap();
    for relation in objects.into_iter().chain(edges) {
        if permute {assert!(transport.transport_observation_relation_identity_exact(relation).is_err());}
        else {assert_eq!(transport.transport_observation_relation_identity_exact(relation).unwrap(),relation);}
    }
    assert_eq!(transport.preserves_field_coordinates1119(),identity_fields);
    assert!(transport.transport_observation_relation_identity_exact(left).is_err());
    assert!(transport.preserves_cascade_field_reference_origin_i0007());
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+42)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+43)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let historical=|i:usize,e|Value::HistoricalEntityId{entity_type:kinds[i],id:e};
    let object_row=|i:usize,chain:usize|{let mut row=vec![historical(i,entities[chain][i])]; if permute {row.push(Value::I64(10+i as i64));}row};
    let fresh_row=||{let mut row=vec![historical(0,fresh)];if permute{row.push(Value::I64(17));}row};
    let transform_incidence=|mut row:Vec<Value>,migrated:bool|{if permute&&migrated{row.reverse();}row};
    let edge_row=|i:usize,chain:usize|vec![historical(i,entities[chain][i]),historical(i+1,entities[chain][i+1])];
    let bag_row=|chain:usize|vec![historical(1,entities[chain][1]),historical(2,entities[chain][2])];
    let rows_i64=|v|vec![Value::I64(v)];
    let mat=kernel_types::MaterializationId::new(u128::from(base+44));
    let join=|a,b|RelExpr::JoinEq{left:Box::new(a),right:Box::new(b),left_column:0,right_column:0,equivalence:eq};
    let specs=[RuntimeMaterializationSpec{id:mat,query:RelExpr::Group{input:Box::new(join(join(RelExpr::Scan(left),RelExpr::Scan(right)),RelExpr::Scan(right))),group_columns:vec![],group_equivalences:vec![],aggregate:AggregateSpec::Count{result_equivalence:eq}}}];
    let mut state=kernel_model::DatabaseState::default();
    for i in 0..3{for chain in 0..3{let entity=entities[chain][i];state.lifecycle.entities.insert(entity);state.lifecycle.roots.insert(entity);state.model.carriers.entry(kinds[i]).or_default().insert(entity);state.model.fields.insert((fields[i],entity),Value::I64(10+i as i64));}state.model.relations.insert(objects[i],(0..3).map(|c|object_row(i,c)).collect());}
    for i in 0..2{state.model.relations.insert(edges[i],(0..3).map(|c|edge_row(i,c)).collect());}
    state.model.relations.insert(bag,vec![bag_row(0),bag_row(0),bag_row(1),bag_row(1),bag_row(2),bag_row(2)]);
    for r in [left,right]{state.model.relations.insert(r,vec![rows_i64(7),rows_i64(8)]);}
    let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (&rel,rows) in &state.model.relations{physical.install(rel,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows.iter().cloned().collect())).unwrap();layouts.insert(rel,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,state).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let dir=durable_test_dir(&format!("ingress-i0013-nonincidence-incidence-{mode}-{staged}-{baseline}-{identity_fields}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let native={let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();full.into_rowless_authority().unwrap()}; let initial=native.snapshot().unwrap();
    let check=|bundle:&RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,step:usize,migrated:bool|{
        let sem=bundle.rowless_revision();let schema=&sem.semantic_context().schema;
        for relation in objects.into_iter().chain(edges) {assert_eq!(schema.relation_column_ids(relation),if migrated {target.schema.relation_column_ids(relation)}else{context.schema.relation_column_ids(relation)});}
        let view=sem.non_relation_view();let live=|chain|if chain==0{step<2}else if chain==1{step<4}else{step<5};let mut expected_fields=BTreeMap::new();
        let mut n=0;for i in 0..3{for chain in 0..3{let e=entities[chain][i];let exists=i==0||live(chain);n+=usize::from(exists);assert_eq!(view.lifecycle.entities.contains(&e),exists);assert_eq!(sem.dense_type_extents().contains(e,kinds[i]),exists);if exists{expected_fields.insert((if migrated {target_fields[i]} else {fields[i]},e),Value::I64(10+i as i64+if migrated{field_increment}else{0}));}}}
        if step>=1{n+=1;expected_fields.insert((if migrated {target_fields[0]} else {fields[0]},fresh),Value::I64((if step>=3{33}else{17})+if migrated{field_increment}else{0}));assert!(sem.dense_type_extents().contains(fresh,kinds[0]));}
        assert_eq!(view.lifecycle.entities.len(),n);assert_eq!(view.fields.iter().map(|(k,v)|(*k,v.clone())).collect::<BTreeMap<_,_>>(),expected_fields);
        let rows=|rel|bundle.physical_direct_root().relation(rel).unwrap().ordered().unwrap();
        for i in 0..3{let mut expected=(0..3).filter(|&c|i==0||live(c)).map(|c|transform_incidence(object_row(i,c),migrated)).collect::<Vec<_>>();if i==0&&step>=1{expected.push(transform_incidence(fresh_row(),migrated));}assert_eq!(rows(objects[i]).into_iter().map(|(_,r)|r).collect::<Vec<_>>(),expected);}
        for i in 0..2{let expected=(0..3).filter(|&c|live(c)).map(|c|transform_incidence(edge_row(i,c),migrated)).collect::<Vec<_>>();assert_eq!(rows(edges[i]).into_iter().map(|(_,r)|r).collect::<Vec<_>>(),expected);}
        let expected=(0..3).filter(|&c|live(c)).flat_map(|c|vec![bag_row(c),bag_row(c)]).collect::<Vec<_>>();
        assert_eq!(rows(bag).into_iter().map(|(_,r)|r).collect::<Vec<_>>(),expected);
        assert_eq!(bundle.materialization(mat).unwrap().output_value(if migrated{&target}else{&context},&registry).unwrap().rows(),&[rows_i64(if migrated{if step>=3{8}else{4}}else{if step>=3{3}else{2}})]);
        let mut l=if migrated{vec![rows_i64(8),rows_i64(9)]}else{vec![rows_i64(7),rows_i64(8)]};if step>=3{l.push(rows_i64(if migrated{8}else{7}));}let r=if migrated{vec![rows_i64(7),rows_i64(8),rows_i64(7),rows_i64(8)]}else{vec![rows_i64(7),rows_i64(8)]};assert_eq!(rows(left).into_iter().map(|(_,r)|r).collect::<Vec<_>>(),l);assert_eq!(rows(right).into_iter().map(|(_,r)|r).collect::<Vec<_>>(),r);
        for rel in objects.into_iter().chain(edges).chain([bag]){let original=initial.physical_direct_root().relation(rel).unwrap().ordered().unwrap();let now=rows(rel);for (h,row) in original{let row=if rel!=bag{transform_incidence(row,migrated)}else{row};if let Some((actual,_))=now.iter().find(|(_,r)|*r==row){if rel!=bag{assert_eq!(*actual,h);}}}}
        assert!(bundle.violation_state().is_zero());let reader=PinnedDirectRelationRead::bind(bundle.physical_direct_root(),bundle.revision_id()).unwrap();let rebuilt=kernel_revision::RowlessRevisionCandidate::build_checkpoint_from_admitted_source(sem.id(),sem.semantic_context(),&registry,sem.clone_non_relation_state(),&reader).unwrap();assert!(sem.dense_type_extents().equivalent_memberships1052(rebuilt.dense_type_extents()));assert!(kernel_validation::dynamic_violation_measure_from_source(rebuilt.semantic_context(),&registry,rebuilt.non_relation_view().fields,rebuilt.dense_type_extents(),&reader,rebuilt.model_rule_witnesses()).unwrap().is_zero());
    };
    let commit=|step:usize|{
        let head=native.snapshot().unwrap();let rev=head.revision_id();assert_eq!(native.test_lease_building_i0005(),Some(!staged && step==1));let before=native.test_lease_remaining1098().expect("positive object lease");let tx=ClientTransactionId::new(u128::from(base+50+step as u64));
        if matches!(step,2|4){
            let chain=usize::from(step==4);let delta=RelationDelta{inserted:vec![],removed:vec![edge_row(0,chain)],result_type:RelExpr::Scan(edges[0]).typecheck(&context,&registry).unwrap()};let empty=DurableModelDelta::default();
            let bad=[RevisionRelationMutation{relation:edges[0],delta:&delta,authorization:Default::default(),object_field_writes:&[]}];assert!(native.commit_current_schema_cascade_intent455(tx,rev,context.revision(),&bad,&empty).is_err());assert_eq!(native.test_lease_remaining1098(),Some(before));
            let edits=[RevisionRelationMutation{authorization:kernel_durability::DurableRelationAuthorization{relation_write:true,..Default::default()},..bad[0]}];
            assert!(matches!(native.commit_current_schema_cascade_intent455(tx,rev,context.revision(),&edits,&empty).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
            let after=native.test_lease_remaining1098().expect("cascade lease survives");assert_eq!(after.0,before.0-1);assert!(after.1+10<before.1);assert!(matches!(native.commit_current_schema_cascade_intent455(tx,rev,context.revision(),&edits,&empty).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(native.test_lease_remaining1098(),Some(after));
        }else{
            let mut next=head.rowless_revision().clone_non_relation_state();let s=next.non_relation_mut();if step==1{s.lifecycle.entities.insert(fresh);s.lifecycle.roots.insert(fresh);s.carriers.get_mut(&kinds[0]).unwrap().insert(fresh);}s.fields.insert((fields[0],fresh),Value::I64(if step==1{17}else{33}));
            let delta=DurableModelDelta::between_nonrelation(head.rowless_revision().non_relation_view(),next.view());let born=RelationDelta{inserted:vec![fresh_row()],removed:vec![],result_type:RelExpr::Scan(objects[0]).typecheck(&context,&registry).unwrap()};let edits=[RevisionRelationMutation{relation:objects[0],delta:&born,authorization:kernel_durability::DurableRelationAuthorization{relation_write:true,object_create:true,..Default::default()},object_field_writes:&[]}];
            let extra=RelationDelta{inserted:vec![rows_i64(7)],removed:vec![],result_type:RelExpr::Scan(left).typecheck(&context,&registry).unwrap()};
            let extra_edits=[RevisionRelationMutation{relation:left,delta:&extra,authorization:Default::default(),object_field_writes:&[]}];
            let req=crate::RowlessMixedRevisionTransitionRequest465{source_revision:rev,source_semantic_revision:context.revision(),target_revision:RevisionId::new(rev.raw()+1),mutations:&edits,model_delta:&delta,client_guard_digest:None,guard_observation:None,relational_observations:&[],source_handle_transport:None};
            if step==3 {
                let bad=RelationDelta{inserted:vec![rows_i64(i64::MAX)],removed:vec![],result_type:extra.result_type.clone()};
                let bad_edits=[RevisionRelationMutation{relation:left,delta:&bad,authorization:Default::default(),object_field_writes:&[]}];
                let error=native.commit_current_schema_intent411(tx,rev,context.revision(),&bad_edits,&delta).unwrap_err();
                assert!(format!("{error:?}").contains("migration row target incompatible"),"{error:?}");
                assert_eq!(native.snapshot().unwrap().revision_id(),rev);assert_eq!(native.test_lease_remaining1098(),Some(before));
                println!("I0013 incompatible target overflow rejected PASS");
            }
            let publish=||if step==1 {native.commit_source_issued_object540(tx,&req,&head)}else{native.commit_current_schema_intent411(tx,rev,context.revision(),&extra_edits,&delta)};
            assert!(matches!(publish().unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
            let after=native.test_lease_remaining1098().expect("object lease survives");assert_eq!(after.0,before.0-1);assert!(matches!(publish().unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(native.test_lease_remaining1098(),Some(after));
        }
        let after=native.test_lease_remaining1098().unwrap();println!("I0013 nonincidence incidence object mode={mode} staged={staged} step={step} coords={} bytes={} work={}",before.1-after.1,before.2-after.2,before.3-after.3);check(native.snapshot().unwrap().root(),step,false);
    };
    let steps=4;
    let mut attempts=0;native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+60)),&context,&program,&complement,10,staged,|attempt,candidate|{attempts+=1;check(&candidate.target,attempt,true);if baseline{assert!(native.test_lease_remaining1098().is_none());return;}assert!(native.test_nonlinear_lease1107().unwrap().2);if attempt<steps{commit(attempt+1);}}).unwrap();
    let mut step=if baseline{0}else{steps};assert_eq!(attempts,step+1);check(native.snapshot().unwrap().root(),step,true);check(initial.root(),0,false);
    if !baseline {
        let head=native.snapshot().unwrap();
        let delta=RelationDelta{inserted:vec![],removed:vec![transform_incidence(edge_row(0,2),true)],result_type:RelExpr::Scan(edges[0]).typecheck(&target,&registry).unwrap()};
        let edits=[RevisionRelationMutation{relation:edges[0],delta:&delta,authorization:kernel_durability::DurableRelationAuthorization{relation_write:true,..Default::default()},object_field_writes:&[]}];
        assert!(matches!(native.commit_current_schema_cascade_intent455(ClientTransactionId::new(u128::from(base+99)),head.revision_id(),target.revision(),&edits,&DurableModelDelta::default()).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
        step+=1;check(native.snapshot().unwrap().root(),step,true);
        println!("I0013 target-side post-migration cascade PASS");
    }
    drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);check(cold.snapshot().unwrap().root(),step,true);
    if !baseline{match cold.checkpoint_rowless458(){Ok(_)=>{cold.compact_obsolete_generations_rowless456().unwrap();println!("I0013 nonincidence incidence object checkpoint/compaction PASS");},Err(e)=>{let msg=format!("{e:?}");assert!(msg.contains("exact occurrence")||msg.contains("archival source")||msg.contains("historical"),"unexpected checkpoint {msg}");println!("I0013 nonincidence incidence object checkpoint BLOCKED {e:?}")}};}
    drop(cold);let cold=cont1115_bootstrap_open(&file,mode);check(cold.snapshot().unwrap().root(),step,true);drop(cold);drop(initial);if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}println!("I0013 nonincidence incidence object mode={mode} staged={staged} identity_fields={identity_fields} permute={permute} baseline={baseline} PASS");
}

#[test]
fn ingress_i0013_nonincidence_rolling_lease(){for mode in 0..3{for staged in [false,true]{for identity_fields in [false,true]{ingress_i0013_nonincidence_case(mode,staged,false,identity_fields,false);}}}}
#[test]
#[ignore="baseline negative: run against I0012 production"]
fn ingress_i0013_nonincidence_baseline_negative(){ingress_i0013_nonincidence_case(0,false,true,false,false);}

#[test]
fn ingress_i0013_incidence_permutation_rolling_lease(){for mode in 0..3{for staged in [false,true]{for identity_fields in [false,true]{ingress_i0013_nonincidence_case(mode,staged,false,identity_fields,true);}}}}
#[test]
#[ignore="baseline negative: run against I0012 production"]
fn ingress_i0013_incidence_permutation_baseline_negative(){ingress_i0013_nonincidence_case(0,false,true,false,true);}
