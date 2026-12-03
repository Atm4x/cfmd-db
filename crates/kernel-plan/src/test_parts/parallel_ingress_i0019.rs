fn ingress_i0019_composite_case(mode: u64, staged: bool, transformed: bool, baseline_negative: bool, shape: usize) {
    ingress_composite_order_case1151(mode, staged, transformed, baseline_negative, shape, 0);
}
fn ingress_composite_order_case1151(mode: u64, staged: bool, transformed: bool, baseline_negative: bool, shape: usize, order_case: usize) {
    ingress_composite_order_case1155(mode,staged,transformed,baseline_negative,shape,order_case,None);
}

fn ingress_composite_order_case1155(mode: u64, staged: bool, transformed: bool, baseline_negative: bool, shape: usize, order_case: usize, crash: Option<ObservationCrash1155<'_>>) {
    assert!(order_case == 0 || shape >= 7);
    let base = 2_240_000 + shape as u64 * 2000 + mode * 100 + u64::from(staged) * 10 + u64::from(transformed) * 1000 + order_case as u64 * 100_000;
    let (mut context, mut registry, left, right, eq) = two_relation_context();
    let (text_relation, text_eq) = (sid(base+50), sid(base+51));
    let text_digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
    context.environment.pin_module(text_eq, text_digest);
    use kernel_schema::StructuralEquivalenceDef as EqDef;
    let inner = sid(base+52);
    let structural = sid(base+53);
    let tag = sid(base+54);
    let nested = sid(base+55);
    let text = TypeExpr::Scalar(ScalarType::Text);
    let option = TypeExpr::Option(Box::new(text.clone()));
    let (ty, def) = match shape {
        0 => (TypeExpr::Product(BTreeMap::from([(tag, option.clone())])), EqDef::Product { fields:BTreeMap::from([(tag,inner)]) }),
        1 => (TypeExpr::Sum(BTreeMap::from([(tag, option.clone())])), EqDef::Sum { variants:BTreeMap::from([(tag,inner)]) }),
        2 => (option.clone(), EqDef::Option { inner:text_eq }),
        3 => (TypeExpr::Seq(Box::new(option.clone())), EqDef::Seq { element:inner }),
        4 => (TypeExpr::Set { element:Box::new(option.clone()), equivalence:inner }, EqDef::Set { element:inner }),
        5 => (TypeExpr::Bag { element:Box::new(option.clone()), equivalence:inner }, EqDef::Bag { element:inner }),
        6 => (TypeExpr::Map { key:Box::new(text.clone()),value:Box::new(TypeExpr::Seq(Box::new(option.clone()))),key_equivalence:text_eq }, EqDef::Map {key:text_eq,value:nested}),
        7 => {
            let binder = kernel_schema::TypeVar(0);
            (TypeExpr::Mu { binder, body: Box::new(TypeExpr::Product(BTreeMap::from([
                (tag, text.clone()), (nested, TypeExpr::Option(Box::new(TypeExpr::Var(binder))))
            ]))) }, EqDef::Mu { body:sid(base+56) })
        }
        8 => {
            let outer = kernel_schema::TypeVar(0); let local = kernel_schema::TypeVar(1);
            let node = TypeExpr::Product(BTreeMap::from([(tag, text.clone()),
                (nested, TypeExpr::Var(outer)), (inner, TypeExpr::Option(Box::new(TypeExpr::Var(local))))]));
            (TypeExpr::Mu { binder:outer, body:Box::new(TypeExpr::Option(Box::new(TypeExpr::Mu {
                binder:local, body:Box::new(node),
            }))) }, EqDef::Mu { body:sid(base+56) })
        }
        _ => unreachable!(),
    };
    let define_eqs = |schema: &mut Schema| {
        schema.define_structural_equivalence(inner, EqDef::Option { inner:text_eq }).unwrap();
        schema.define_structural_equivalence(nested, EqDef::Seq { element:inner }).unwrap();
        schema.define_structural_equivalence(structural, def.clone()).unwrap();
        if shape == 7 {
            let (node, tail, var) = (sid(base+56),sid(base+57),sid(base+58));
            schema.define_structural_equivalence(node,EqDef::Product{fields:BTreeMap::from([(tag,text_eq),(nested,tail)])}).unwrap();
            schema.define_structural_equivalence(tail,EqDef::Option{inner:var}).unwrap();
            schema.define_structural_equivalence(var,EqDef::Var{binder:structural}).unwrap();
        } else if shape == 8 {
            let (opt, root, node, outer_var, local_opt, local_var) = (sid(base+56),sid(base+57),sid(base+58),sid(base+59),sid(base+60),sid(base+61));
            schema.define_structural_equivalence(opt,EqDef::Option{inner:root}).unwrap();
            schema.define_structural_equivalence(root,EqDef::Mu{body:node}).unwrap();
            schema.define_structural_equivalence(node,EqDef::Product{fields:BTreeMap::from([(tag,text_eq),(nested,outer_var),(inner,local_opt)])}).unwrap();
            schema.define_structural_equivalence(outer_var,EqDef::Var{binder:structural}).unwrap();
            schema.define_structural_equivalence(local_opt,EqDef::Option{inner:local_var}).unwrap();
            schema.define_structural_equivalence(local_var,EqDef::Var{binder:root}).unwrap();
        }
    };
    define_eqs(&mut context.schema);
    let ordering = sid(base+70);
    let (columns, column_equivalences) = if order_case == 0 { (vec![ty], vec![structural]) }
        else {
            context.environment.pin_module(ordering, registry.install_ordering(kernel_semantics::OrderingModule::I64Ascending));
            (vec![ty, TypeExpr::Scalar(ScalarType::I64)], vec![structural, eq])
        };
    context.schema.define_relation(RelationDef { id: text_relation, columns,
        semantics: RelationSemantics::Bag { column_equivalences } }).unwrap();
    let text_row = |s: &str| {
        let payload = Value::Option(Some(kernel_model::PayloadBox::new(Value::Text(s.into()))));
        let mut row = vec![match shape {
            0 => Value::Product(BTreeMap::from([(tag,payload)]).into()),
            1 => Value::Variant {tag,value:kernel_model::PayloadBox::new(payload)},
            2 => payload,
            3 => Value::Seq(vec![payload,Value::Option(None)].into()),
            4 => Value::Set {equivalence:inner,elements:vec![payload,Value::Option(None)].into()},
            5 => Value::Bag {equivalence:inner,entries:vec![(payload,17),(Value::Option(None),3)].into()},
            6 => Value::Map {key_equivalence:text_eq,entries:vec![(Value::Text("KEY".into()),Value::Seq(vec![payload,Value::Option(None)].into()))].into()},
            7 => {
                let node = |head: &str, tail: Option<Value>| Value::Product(BTreeMap::from([
                    (tag, Value::Text(head.into())), (nested, Value::Option(tail.map(kernel_model::PayloadBox::new)))
                ]).into());
                if order_case == 0 { node("root",Some(node(s,None))) } else { node(s,None) }
            }
            8 => {
                let node = |head: &str, back: Option<Value>, next: Option<Value>| Value::Product(BTreeMap::from([
                    (tag,Value::Text(head.into())),(nested,Value::Option(back.map(kernel_model::PayloadBox::new))),
                    (inner,Value::Option(next.map(kernel_model::PayloadBox::new)))
                ]).into());
                Value::Option(Some(kernel_model::PayloadBox::new(node(s,None,None))))
            }
            _ => unreachable!(),
        }];
        if order_case != 0 { row.push(Value::I64(match s { "keep" | "KEEP" => 9, "other" => 3, _ => 1 })); }
        row
    };
    let (kind, field) = (sid(base + 1), sid(base + 2));
    let (observed, unrelated, output, renamed) = (sid(base+11), sid(base+12), sid(base+13), sid(base+14));
    let entity = EntityId::new(u128::from(base + 3));
    context.schema.define_field(FieldDef { id: field, owner: kind, value: TypeExpr::Scalar(ScalarType::I64) }).unwrap();
    context.schema.add_field_rule(field, kernel_schema::FieldRule::I64Range { min: Some(0), max: Some(100) }).unwrap();
    for f in [observed, unrelated, output] { context.schema.define_field(FieldDef { id: f, owner: kind, value: TypeExpr::Scalar(ScalarType::I64) }).unwrap(); }
    let row = |n| vec![Value::I64(n)];
    let mut target = context.clone();
    target.schema = Schema::new(SchemaRevisionId::new(base + 1));
    define_eqs(&mut target.schema);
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
    if shape >= 7 {
        let original = text_row("keep").remove(0);
        let (key, work) = registry.canonical_equivalence_key_with_work1150(&context, structural, &original).unwrap();
        let normal = registry.canonical_equivalence_key(&context, structural, &original).unwrap();
        assert_eq!(key, normal);
        assert_eq!(key,registry.canonical_equivalence_key(&context,structural,&text_row("KEEP")[0]).unwrap());
        assert!(work.recursive);
        if order_case == 0 || shape == 8 { assert!(work.key_dispatches > kernel_semantics::semantic_value_work_estimate(&original).value_nodes); }
        if shape == 8 {
            let node = |head: &str, back: Option<Value>, next: Option<Value>| Value::Product(BTreeMap::from([
                (tag,Value::Text(head.into())),(nested,Value::Option(back.map(kernel_model::PayloadBox::new))),
                (inner,Value::Option(next.map(kernel_model::PayloadBox::new)))
            ]).into());
            let deep = |s| Value::Option(Some(kernel_model::PayloadBox::new(node("root",Some(node(s,None,None)),Some(node("local",None,None))))));
            let (deep_key, deep_work) = registry.canonical_equivalence_key_with_work1150(&context, structural, &deep("keep")).unwrap();
            assert_eq!(deep_key, registry.canonical_equivalence_key(&context,structural,&deep("KEEP")).unwrap());
            assert_ne!(deep_key, registry.canonical_equivalence_key(&context,structural,&deep("changed")).unwrap());
            assert!(deep_work.key_dispatches > work.key_dispatches);
            assert_eq!(deep_work.binder_lookup_visits,3);
            println!("CONT1150_DEEP_WORK dispatch={}",deep_work.key_dispatches);
        }
        assert_eq!(work.binder_lookup_visits,if shape==7 {1}else{3});
        println!("CONT1150_RECURSIVE_WORK shape={shape} domain={} dispatch={} binder={}",work.domain_visits,work.key_dispatches,work.binder_lookup_visits);
    }
    let filter = RelExpr::FilterEqConst {input:Box::new(RelExpr::Scan(text_relation)),column:0,value:text_row("KEEP").remove(0),equivalence:structural};
    let valid_query = if order_case == 0 {
        if shape==8 {filter}else{RelExpr::Project { input: Box::new(filter), columns: vec![0,0] }}
    } else {
        match order_case {
            1 => RelExpr::FilterOrderConst { input: Box::new(RelExpr::Project { input: Box::new(RelExpr::Scan(text_relation)), columns: vec![1,0] }), column:0, ordering, value:Value::I64(5), comparison:kernel_query::OrderComparison::Greater },
            2 => RelExpr::TopKWithTies { input: Box::new(RelExpr::Scan(text_relation)), column:1, ordering, direction:kernel_query::OrderDirection::Descending, k:1 },
            _ => unreachable!(),
        }
    };
    let valid_relational = [observe(valid_query, 1)];
    let independent = valid_relational[0].capsule.query().evaluate(&state.model, &context, &registry).unwrap();
    let original = text_row("keep")[0].clone();
    assert_eq!(independent.rows(), &[if order_case == 1 { vec![Value::I64(9), original] }
        else if order_case == 2 { vec![original, Value::I64(9)] }
        else if shape==8 {vec![original]}else{vec![original.clone(),original]}]);
    let invalid_relational = [observe(RelExpr::Scan(text_relation), 2)];
    let relational = &valid_relational[..];
    let revision = kernel_revision::Revision::build(RevisionId::new(base), &context, &registry, state).unwrap();
    let bundle = RuntimeRevisionBundle::build(revision, physical, layouts, &specs, &registry).unwrap();
    let dir = durable_test_dir(&format!("ingress-i0019-{shape}-{mode}-{staged}-{baseline_negative}-{transformed}"));
    let file = match &crash {
        Some(ObservationCrash1155::Worker(path)) => path.to_path_buf(),
        _ => if mode == 0 { dir.clone() } else { dir.with_extension("cfmd") },
    };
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
    let digest = kernel_durability::ClientIntentGuardDigest::canonical(b"I0019 exact observed field=1");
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
    let first_delta=delta_from(&initial,field,2);
    let right_delta=RelationDelta{inserted:vec![row(7)],removed:vec![],result_type:RelExpr::Scan(right).typecheck(&context,&registry).unwrap()};
    let text_delta=RelationDelta{inserted:vec![text_row("ignored suffix")],removed:vec![],result_type:RelExpr::Scan(text_relation).typecheck(&context,&registry).unwrap()};
    let first_edits=&[RevisionRelationMutation{relation:right,delta:&right_delta,object_field_writes:&[],authorization:Default::default()}, RevisionRelationMutation{relation:text_relation,delta:&text_delta,object_field_writes:&[],authorization:Default::default()}];
    let head_relational = if order_case == 0 { relational } else { &[] };
    if let Some(ObservationCrash1155::Recover { file: crashed, committed })=crash {
        assert_eq!(order_case,0);
        let request=RowlessMixedRevisionTransitionRequest465 {target_revision:RevisionId::new(base+1),mutations:first_edits,model_delta:&first_delta,source_handle_transport:None,relational_observations:head_relational,..request};
        certify_observation_head_retry1155(crashed,committed,mode,&initial,&request,ClientTransactionId::new(u128::from(base+31)),&[left,right,text_relation],&coordinate,&group,verify);
        drop(initial);drop(native);
        if mode==0 {std::fs::remove_dir_all(&file).unwrap();} else {std::fs::remove_file(&file).unwrap();}
        return;
    }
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
                assert_eq!(revision,initial.revision_id());
                let delta=&first_delta;
                assert!(matches!(native.commit_current_schema_intent_guarded432(id,revision,context.revision(),first_edits,delta,Some(digest),Some(&guard),head_relational).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
                if baseline_negative {assert!(native.test_lease_remaining1098().is_none());return;}
                let after=native.test_lease_remaining1098().unwrap();
                assert_eq!(after.0,before.0-1); assert!(before.1-after.1>=3); assert!(before.3-after.3 >= usize::try_from(native.test_source_wire1111(revision,RevisionId::new(revision.raw()+1))).unwrap());
                assert!(matches!(native.commit_current_schema_intent_guarded432(id,revision,context.revision(),first_edits,delta,Some(digest),Some(&guard),head_relational).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));
                assert_eq!(native.test_lease_remaining1098(),Some(after));
                println!("I0019 head guard charged coords={} bytes={} work={}",before.1-after.1,before.2-after.2,before.3-after.3);
            }
            2 => {
                {
                    let bad=RowlessMixedRevisionTransitionRequest465{relational_observations:&invalid_relational,..request};
                    assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&bad),Err(DurableRuntimeCommitError::GuardDependencyConflict(_))));
                    assert_eq!(native.test_lease_remaining1098(),Some(before));assert_eq!(native.snapshot().unwrap().revision_id(),revision);
                    println!("I0019 stale relational conflict rejected");
                }
                assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&request).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
                let after=native.test_lease_remaining1098().unwrap();assert_eq!(after.0,before.0-1);
                assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&request).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(native.test_lease_remaining1098(),Some(after));
                println!("I0019 independent stale guarded mixed PASS");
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
                println!("I0019 stale observation ABA rejected, fresh intent accepted");
            }
            _=>unreachable!(),
        }
        let after=native.test_lease_remaining1098().expect("guarded commit retains lease");assert_eq!(after.0,before.0-1);
        verify(native.snapshot().unwrap().root(),step,false);
    });
    if baseline_negative {assert!(result.is_err());verify(native.snapshot().unwrap().root(),1,false);drop(native);let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),1,false);drop(cold);println!("I0019 baseline-negative PASS");}
    else {
        result.unwrap();assert_eq!(attempts,6);verify(native.snapshot().unwrap().root(),5,true);verify(initial.root(),0,false);
        let proof = if shape >= 7 {
            let proof=native.issue_source_historical_epoch_content626().unwrap();
            native.certify_issued_historical_epoch_content626(&proof).unwrap();
            native.cont691_certify_cold_observations().unwrap();
            Some(proof)
        } else { None };
        let pinned_rows=native.snapshot().unwrap().physical_direct_root().relation(text_relation).unwrap().ordered().unwrap();
        drop(native);
        let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),5,true);
        assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(text_relation).unwrap().ordered().unwrap(),pinned_rows);
        if let Some(proof) = proof {
            let restored=cold.issue_source_historical_epoch_content626().unwrap();
            assert!(proof.same_historical_content659(&restored));
            cold.cont691_certify_cold_observations().unwrap();
            println!("CONT1150 recursive historical formation shape={shape} mode={mode} staged={staged} transformed={transformed} PASS");
        }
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
        println!("I0019 retained scalar/joint/relational guard receipt PASS");
        assert!(matches!(cold.commit_mixed_revision_source_issued465(tx,&request).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{target_revision} if target_revision==RevisionId::new(base+2)));
        let changed=RowlessMixedRevisionTransitionRequest465{client_guard_digest:Some(kernel_durability::ClientIntentGuardDigest::canonical(b"different guard")),..request};
        assert!(matches!(cold.commit_mixed_revision_source_issued465(tx,&changed),Err(DurableRuntimeCommitError::TransactionIdConflict{..})));
        match cold.checkpoint_rowless458(){Ok(_)=>{cold.compact_obsolete_generations_rowless456().unwrap();println!("I0019 checkpoint PASS");},Err(error)=>{let msg=format!("{error:?}");assert!(msg.contains("exact occurrence")||msg.contains("archival source")||msg.contains("historical"),"unexpected checkpoint {msg}");println!("I0019 checkpoint BLOCKED {error:?}");}}
        drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),5,true);drop(cold);
        println!("I0019 composite shape={shape} guard mode={mode} staged={staged} transformed={transformed} PASS");
        if order_case != 0 { println!("CONT1151 scalar_order={order_case} recursive_shape={shape} mode={mode} staged={staged} transformed={transformed} PASS"); }
    }
    if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
}
#[test]
fn ingress_i0019_composite_rolling_lease() {
    for shape in 0..7 { for mode in 0..3 { for staged in [false,true] {
        ingress_i0019_composite_case(mode,staged,shape%2==0,false,shape);
    } } }
}
#[test]
fn cont1150_recursive_composite_rolling_lease() {
    for shape in 7..9 { for mode in 0..3 { for staged in [false,true] { for transformed in [false,true] {
        ingress_i0019_composite_case(mode,staged,transformed,false,shape);
    } } } }
}
#[test]
fn cont1151_recursive_payload_scalar_order() {
    for order_case in 1..=2 { for shape in 7..9 { for mode in 0..3 { for staged in [false,true] { for transformed in [false,true] {
        ingress_composite_order_case1151(mode,staged,transformed,false,shape,order_case);
    } } } } }
}
#[test]
#[ignore = "baseline negative: run against I0018 production"]
fn ingress_i0019_composite_baseline_negative() { ingress_i0019_composite_case(0,false,false,true,3); }

fn ingress_i0019_composite_exhaustion_case(mode: u64, exact_sum: bool, recursive: bool) {
    assert!(!(exact_sum && recursive));
    let base = 2_256_000 + mode * 100 + u64::from(exact_sum)*1000 + u64::from(recursive)*2000;
    let (mut source, mut registry, left, right, _eq) = two_relation_context();
    let (text_relation, text_eq) = (sid(base+50), sid(base+51));
    let digest = registry.install_equivalence(if exact_sum {EquivalenceModule::F64Bitwise} else {EquivalenceModule::TextAsciiCaseInsensitive});
    source.environment.pin_module(text_eq,digest);
    let seq_eq=sid(base+52);
    let (option_eq, product_eq, var_eq, label, tail) = (sid(base+53),sid(base+54),sid(base+55),sid(base+56),sid(base+57));
    let define_eq = |schema: &mut Schema| {
        use kernel_schema::StructuralEquivalenceDef as E;
        if recursive {
            schema.define_structural_equivalence(seq_eq,E::Mu {body:option_eq}).unwrap();
            schema.define_structural_equivalence(option_eq,E::Option {inner:product_eq}).unwrap();
            schema.define_structural_equivalence(product_eq,E::Product {fields:BTreeMap::from([(label,text_eq),(tail,var_eq)])}).unwrap();
            schema.define_structural_equivalence(var_eq,E::Var {binder:seq_eq}).unwrap();
        } else { schema.define_structural_equivalence(seq_eq,E::Seq {element:text_eq}).unwrap(); }
    };
    if !exact_sum {define_eq(&mut source.schema);}
    let binder=kernel_schema::TypeVar(0);
    let ty=if exact_sum {TypeExpr::Scalar(ScalarType::F64)} else if recursive {
        TypeExpr::Mu {binder,body:Box::new(TypeExpr::Option(Box::new(TypeExpr::Product(BTreeMap::from([
            (label,TypeExpr::Scalar(ScalarType::Text)),(tail,TypeExpr::Var(binder))
        ])))))}
    } else {TypeExpr::Seq(Box::new(TypeExpr::Scalar(ScalarType::Text)))};
    source.schema.define_relation(RelationDef {id:text_relation, columns:vec![ty],semantics:RelationSemantics::Bag{column_equivalences:vec![if exact_sum {text_eq} else {seq_eq}]}}).unwrap();
    let (kind, field, renamed) = (sid(base+1),sid(base+2),sid(base+3));
    let entity = EntityId::new(u128::from(base+4));
    let ty = TypeExpr::Scalar(ScalarType::I64);
    source.schema.define_field(FieldDef { id: field, owner: kind, value: ty.clone() }).unwrap();
    let mut target = source.clone();
    target.schema = Schema::new(SchemaRevisionId::new(base+1));
    if !exact_sum {define_eq(&mut target.schema);}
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
    let recursive_chain = |length: usize| {
        let mut value=Value::Option(None);
        for n in 0..length {
            value=Value::Option(Some(kernel_model::PayloadBox::new(Value::Product(BTreeMap::from([
                (label,Value::Text(format!("{n}:{}","x".repeat(512)).into())),(tail,value)
            ]).into()))));
        }
        vec![value]
    };
    for (rel, rows) in [(left,vec![vec![Value::I64(0)],vec![Value::I64(1)]]),(right,vec![vec![Value::I64(1)]]),(text_relation,if exact_sum {(0..512).map(|n|vec![Value::F64Bits((n as f64).to_bits())]).collect()} else if recursive {vec![recursive_chain(48),recursive_chain(1)]} else {vec![vec![Value::Seq(vec![Value::Text("x".repeat(65536).into())].into())],vec![Value::Seq(vec![Value::Text("small".into())].into())]]})] {
        state.model.relations.insert(rel,rows.clone());
        physical.install(rel, LayoutBinding::RECOVERY_ROW_STORE, NativeRelation::row_store(rows)).unwrap();
        layouts.insert(rel,LayoutBinding::RECOVERY_ROW_STORE);
    }
    // Two rows are cheap by cardinality, but the pinned text payload is not.
    let query = if exact_sum {RelExpr::Group{input:Box::new(RelExpr::Scan(text_relation)),group_columns:vec![],group_equivalences:vec![],aggregate:AggregateSpec::ExactF64Sum{value_column:0,result_equivalence:text_eq}}} else {RelExpr::Scan(text_relation)};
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
    let dir=durable_test_dir(&format!("ingress-i0019-exhaustion-{mode}-{exact_sum}-{recursive}"));
    let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile})
        .with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();
    full.checkpoint().unwrap();let native=Arc::new(full.into_rowless_authority().unwrap());
    let initial=native.snapshot().unwrap();
    let original_handles=initial.physical_direct_root().relation(text_relation).unwrap().occurrence().occurrence_handles_in_logical_order();
    let original_rows=initial.physical_direct_root().relation(text_relation).unwrap().ordered().unwrap();
    let mut next=initial.rowless_revision().clone_non_relation_state();
    next.non_relation_mut().fields.insert((field,entity),Value::I64(2));
    let delta=DurableModelDelta::between_nonrelation(initial.rowless_revision().non_relation_view(),next.view());
    let tx=ClientTransactionId::new(u128::from(base+10));
    let digest=kernel_durability::ClientIntentGuardDigest::canonical(b"I0019 expensive observation");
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
        println!("I0019 relational work exhaustion parked mode={mode} exact_sum={exact_sum} remaining_work={}",before.3);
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
    assert_eq!(head.physical_direct_root().relation(text_relation).unwrap().ordered().unwrap(),original_rows);
    cont1089_verify_semantic_oracle(head.root(),&registry);
    drop(head);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("I0019 relational work exhaustion mode={mode} exact_sum={exact_sum} PASS");
    if recursive { println!("CONT1150 recursive exhaustion mode={mode} PASS"); }
}

#[test]
fn ingress_i0019_composite_exhaustion_rolling_lease() { for mode in 0..3 { ingress_i0019_composite_exhaustion_case(mode,false,false); } }

fn ingress_i0019_quotient_case(mode: u64, staged: bool, transformed: bool, shape: usize, baseline_negative: bool) {
    ingress_i0019_quotient_case1155(mode, staged, transformed, shape, baseline_negative, None);
}

fn certify_observation_head_retry1155(
    crashed: &std::path::Path, committed: bool, mode: u64,
    initial: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    request: &RowlessMixedRevisionTransitionRequest465<'_>, id: ClientTransactionId,
    relations: &[SemanticId], coordinate: &RuntimeHistoryCoordinate, group: &RuntimeJointCausalObservationGroup,
    verify: impl Fn(&RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>, usize, bool),
) {
    let recovered = cont1115_bootstrap_open(crashed,mode);
    let before = recovered.snapshot().unwrap();
    assert_eq!(before.revision_id(), RevisionId::new(initial.revision_id().raw() + u64::from(committed)));
    verify(before.root(),usize::from(committed),false);
    let originals = relations.iter().map(|&r| initial.physical_direct_root().relation(r).unwrap().ordered().unwrap()).collect::<Vec<_>>();
    let retry = |digest| recovered.commit_current_schema_intent_guarded432(id,request.source_revision,request.source_semantic_revision,request.mutations,request.model_delta,digest,request.guard_observation,request.relational_observations);
    let outcome = retry(request.client_guard_digest).unwrap();
    assert!(if committed { matches!(outcome,DurableRuntimeCommitOutcome::AlreadyCommitted{target_revision} if target_revision==request.target_revision) } else { matches!(outcome,DurableRuntimeCommitOutcome::Committed(_)) });
    let head = recovered.snapshot().unwrap();
    assert_eq!(head.revision_id(),request.target_revision);
    verify(head.root(),1,false);
    for (&relation, originals) in relations.iter().zip(originals) {
        let rows = head.physical_direct_root().relation(relation).unwrap().ordered().unwrap();
        assert_eq!(&rows[..originals.len()],originals.as_slice());
    }
    let effects = recovered.revision_history(request.target_revision).unwrap().unwrap();
    let mut matches = effects.iter().filter(|e| e.transaction_id==id);
    let effect = matches.next().unwrap();assert!(matches.next().is_none());
    assert_eq!(effect.causal_observation_values.get(coordinate),Some(&Value::I64(1)));
    assert_eq!(effect.causal_observation_groups,vec![group.clone()]);
    assert_eq!(effect.relational_causal_observations.len(),request.relational_observations.len());
    for (effect, original) in effect.relational_causal_observations.iter().zip(request.relational_observations) {
        assert_eq!(&effect.query,original.capsule.query());
        assert_eq!(effect.observed_revision,request.source_revision);
        let restored = head.root().cont664_relational_capsule_at(request.target_revision,original.observation_id).unwrap();
        assert_eq!(restored.query(),original.capsule.query());
        assert_eq!(restored.revision(),request.source_revision);
    }
    assert!(matches!(retry(request.client_guard_digest).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));
    assert!(matches!(retry(Some(kernel_durability::ClientIntentGuardDigest::canonical(b"changed digest"))),Err(DurableRuntimeCommitError::TransactionIdConflict{..})));
    drop(head);drop(before);drop(recovered);
    let cold = cont1115_bootstrap_open(crashed,mode);verify(cold.snapshot().unwrap().root(),1,false);drop(cold);
}

enum ObservationCrash1155<'a> {
    Worker(&'a std::path::Path),
    Recover { file: &'a std::path::Path, committed: bool },
}

fn ingress_i0019_quotient_case1155(mode: u64, staged: bool, transformed: bool, shape: usize, baseline_negative: bool, crash: Option<ObservationCrash1155<'_>>) {
    let base = 2_259_000 + shape as u64 * 2000 + mode * 100 + u64::from(staged) * 10 + u64::from(transformed) * 1000;
    let (mut context, mut registry, left, right, eq) = two_relation_context();
    let float_relation = sid(base+51);
    let float_eq = sid(base+52);
    if shape >= 9 {
        context.environment.pin_module(float_eq, registry.install_equivalence(EquivalenceModule::F64Bitwise));
        context.schema.define_relation(RelationDef {id:float_relation, columns:vec![TypeExpr::Scalar(ScalarType::I64),TypeExpr::Scalar(ScalarType::F64)], semantics:RelationSemantics::Bag{column_equivalences:vec![eq,float_eq]}}).unwrap();
    }
    let ordering = sid(base+50);
    context.environment.pin_module(ordering, registry.install_ordering(kernel_semantics::OrderingModule::I64Ascending));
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
    if shape >= 9 {
        target.schema.define_relation_with_column_ids(context.schema.relation(float_relation).unwrap().clone(),context.schema.relation_column_ids(float_relation).unwrap().to_vec()).unwrap();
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
    let float = |n:f64| Value::F64Bits(n.to_bits());
    if shape >= 9 {
        let rows = [(7,1e16),(7,1.0),(7,-1e16),(8,1.0),(8,2f64.powi(-53))].into_iter().map(|(k,n)|vec![Value::I64(k),float(n)]).collect::<Vec<_>>();
        state.model.relations.insert(float_relation, rows.clone());
        physical.install(float_relation, LayoutBinding::RECOVERY_ROW_STORE, NativeRelation::row_store(rows)).unwrap();
        layouts.insert(float_relation, LayoutBinding::RECOVERY_ROW_STORE);
    }
    let sum = |input:RelExpr, grouped:bool| RelExpr::Group { input:Box::new(input), group_columns:if grouped {vec![0]} else {vec![]}, group_equivalences:if grouped {vec![eq]} else {vec![]}, aggregate:AggregateSpec::ExactF64Sum {value_column:1,result_equivalence:float_eq} };
    let float_filter = |n| RelExpr::FilterEqConst {input:Box::new(RelExpr::Scan(float_relation)),column:0,value:Value::I64(n),equivalence:eq};
    let observe = |query: RelExpr, observation_id| {
        let mut plan = MaterializedRelPlanState::build(&query, &state.model, &context, &registry).unwrap();
        plan.bind_revision(RevisionId::new(base)).unwrap();
        RuntimeRelationalCausalObservation { observation_id, observed_revision: RevisionId::new(base),
            intent_prefix: kernel_durability::DurableIntentPrefix::empty(),
            capsule: kernel_query::RelCausalCapsule::capture(&plan).unwrap(), plan_factor_count_proof700:None,
            multi_root_count_proof703:None, mixed_count_sum_proof707:None, forest_cohort_receipt732:None }
    };
    let filter8 = |relation| RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(relation)),column:0,value:Value::I64(8),equivalence:eq};
    let (valid,invalid,mut expected) = match shape {
        0 => (RelExpr::Union{left:Box::new(filter8(left)),right:Box::new(filter8(right))},
            RelExpr::Union{left:Box::new(RelExpr::Scan(left)),right:Box::new(RelExpr::Scan(right))},vec![row(8),row(8)]),
        1 => (RelExpr::Distinct{input:Box::new(RelExpr::Union{left:Box::new(RelExpr::Scan(left)),right:Box::new(RelExpr::Scan(right))}),column_equivalences:vec![eq]},
            RelExpr::Union{left:Box::new(RelExpr::Scan(left)),right:Box::new(RelExpr::Scan(right))},vec![row(7),row(8)]),
        2 => (RelExpr::Difference{left:Box::new(RelExpr::Scan(left)),right:Box::new(RelExpr::Scan(right))},
            RelExpr::Difference{left:Box::new(RelExpr::Scan(right)),right:Box::new(RelExpr::Scan(left))},vec![]),
        3 => (RelExpr::Union{left:Box::new(filter8(right)),right:Box::new(filter8(right))},
            RelExpr::Union{left:Box::new(RelExpr::Scan(right)),right:Box::new(RelExpr::Scan(right))},vec![row(8),row(8)]),
        4 => (RelExpr::AntiJoin{left:Box::new(filter8(left)),right:Box::new(RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(right)),column:0,value:Value::I64(7),equivalence:eq}),left_column:0,right_column:0,equivalence:eq},
            RelExpr::Scan(right),vec![row(8)]),
        5 => (RelExpr::TopKWithTies{input:Box::new(RelExpr::Scan(right)),column:0,ordering,direction:kernel_query::OrderDirection::Descending,k:1},
            RelExpr::Scan(right),vec![row(8)]),
        6 => (RelExpr::Group{input:Box::new(filter8(right)),group_columns:vec![],group_equivalences:vec![],aggregate:AggregateSpec::Count{result_equivalence:eq}},
            RelExpr::Group{input:Box::new(RelExpr::Scan(right)),group_columns:vec![],group_equivalences:vec![],aggregate:AggregateSpec::Count{result_equivalence:eq}},vec![row(1)]),
        7 => (RelExpr::Group{input:Box::new(RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(right)),column:0,value:Value::I64(99),equivalence:eq}),group_columns:vec![],group_equivalences:vec![],aggregate:AggregateSpec::Count{result_equivalence:eq}},
            RelExpr::Scan(right),vec![row(0)]),
        8 => (RelExpr::Group{input:Box::new(filter8(right)),group_columns:vec![0],group_equivalences:vec![eq],aggregate:AggregateSpec::Count{result_equivalence:eq}},
            RelExpr::Scan(right),vec![vec![Value::I64(8),Value::I64(1)]]),
        9 => (sum(float_filter(7),false),sum(RelExpr::Scan(float_relation),false),vec![vec![float(1.0)]]),
        10 => (sum(float_filter(99),false),sum(RelExpr::Scan(float_relation),false),vec![vec![float(0.0)]]),
        11 => (sum(RelExpr::FilterOrderConst{input:Box::new(RelExpr::Scan(float_relation)),column:0,value:Value::I64(9),ordering,comparison:kernel_query::OrderComparison::Less},true),sum(RelExpr::Scan(float_relation),false),vec![vec![Value::I64(7),float(1.0)],vec![Value::I64(8),float(1.0)]]),
        _ => unreachable!(),
    };
    let sort = |rows: &mut Vec<kernel_query::Row>| rows.sort_by_key(|row| match row[0] { Value::I64(n)=>n,Value::F64Bits(n)=>n as i64,_=>unreachable!() });
    sort(&mut expected);
    let mut actual=valid.evaluate(&state.model,&context,&registry).unwrap().rows().to_vec(); sort(&mut actual); assert_eq!(actual,expected);
    let valid_relational = [observe(valid, 1)];
    let invalid_relational = [observe(invalid, 2)];
    let relational = &valid_relational[..];
    let revision = kernel_revision::Revision::build(RevisionId::new(base), &context, &registry, state).unwrap();
    let bundle = RuntimeRevisionBundle::build(revision, physical, layouts, &specs, &registry).unwrap();
    let dir = durable_test_dir(&format!("ingress-i0019-{mode}-{staged}-{baseline_negative}-{transformed}-{shape}"));
    let file = match &crash {
        Some(ObservationCrash1155::Worker(path)) => path.to_path_buf(),
        _ => if mode == 0 { dir.clone() } else { dir.with_extension("cfmd") },
    };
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
    let digest = kernel_durability::ClientIntentGuardDigest::canonical(b"I0019 exact observed field=1");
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
        let count=l.iter().map(|x|r.iter().filter(|y|*y==x).count().pow(2)).sum::<usize>() as i64;
        assert_eq!(bundle.materialization(materialization).unwrap().output_value(if migrated{&target}else{&context},&registry).unwrap().rows(),&[row(count)]);
        if shape >= 9 {
            let actual=bundle.physical_direct_root().relation(float_relation).unwrap().ordered().unwrap();
            let mut expected=[(7,1e16),(7,1.0),(7,-1e16),(8,1.0),(8,2f64.powi(-53))].into_iter().map(|(k,n)|vec![Value::I64(k),float(n)]).collect::<Vec<_>>();
            if step>=1 {expected.push(vec![Value::I64(9),float(4.0)]);}
            assert_eq!(actual.into_iter().map(|(_,r)|r).collect::<Vec<_>>(),expected);
        }
        assert!(bundle.violation_state().is_zero());
        cont1089_verify_semantic_oracle(bundle,&registry);
    };
    let first_delta = delta_from(&initial, field, 2);
    let right_delta = RelationDelta { inserted: vec![row(7)], removed: vec![], result_type: RelExpr::Scan(right).typecheck(&context,&registry).unwrap() };
    let float_delta = (shape >= 9).then(|| RelationDelta { inserted: vec![vec![Value::I64(9),float(4.0)]], removed: vec![], result_type: RelExpr::Scan(float_relation).typecheck(&context,&registry).unwrap() });
    let mut right_edits = vec![RevisionRelationMutation { relation:right, delta:&right_delta, object_field_writes:&[], authorization:Default::default() }];
    if let Some(delta) = &float_delta { right_edits.push(RevisionRelationMutation { relation:float_relation, delta, object_field_writes:&[], authorization:Default::default() }); }
    let first_edits = &right_edits[..];
    if let Some(ObservationCrash1155::Recover { file: crashed, committed }) = crash {
        let request = RowlessMixedRevisionTransitionRequest465 { target_revision:RevisionId::new(base+1),mutations:first_edits,model_delta:&first_delta,source_handle_transport:None,..request };
        let relations = if shape>=9 {vec![left,right,float_relation]} else {vec![left,right]};
        certify_observation_head_retry1155(crashed,committed,mode,&initial,&request,ClientTransactionId::new(u128::from(base+31)),&relations,&coordinate,&group,verify);
        drop(initial);drop(native);
        if mode==0 {std::fs::remove_dir_all(&file).unwrap();} else {std::fs::remove_file(&file).unwrap();}
        return;
    }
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
                assert_eq!(revision, initial.revision_id());
                let delta = &first_delta;
                assert!(matches!(native.commit_current_schema_intent_guarded432(id,revision,context.revision(),first_edits,delta,Some(digest),Some(&guard),relational).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
                if baseline_negative {assert!(native.test_lease_remaining1098().is_none());return;}
                let after=native.test_lease_remaining1098().unwrap();
                assert_eq!(after.0,before.0-1); assert!(before.1-after.1>=3); assert!(before.3-after.3 >= usize::try_from(native.test_source_wire1111(revision,RevisionId::new(revision.raw()+1))).unwrap());
                assert!(matches!(native.commit_current_schema_intent_guarded432(id,revision,context.revision(),first_edits,delta,Some(digest),Some(&guard),relational).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));
                assert_eq!(native.test_lease_remaining1098(),Some(after));
                println!("I0019 head guard charged coords={} bytes={} work={}",before.1-after.1,before.2-after.2,before.3-after.3);
            }
            2 => {
                {
                    let bad=RowlessMixedRevisionTransitionRequest465{relational_observations:&invalid_relational,..request};
                    assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&bad),Err(DurableRuntimeCommitError::GuardDependencyConflict(_))));
                    assert_eq!(native.test_lease_remaining1098(),Some(before));assert_eq!(native.snapshot().unwrap().revision_id(),revision);
                    println!("I0019 stale relational conflict rejected");
                }
                assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&request).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
                let after=native.test_lease_remaining1098().unwrap();assert_eq!(after.0,before.0-1);
                assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&request).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(native.test_lease_remaining1098(),Some(after));
                println!("I0019 independent stale guarded mixed PASS");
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
                println!("I0019 stale observation ABA rejected, fresh intent accepted");
            }
            _=>unreachable!(),
        }
        let after=native.test_lease_remaining1098().expect("guarded commit retains lease");assert_eq!(after.0,before.0-1);
        verify(native.snapshot().unwrap().root(),step,false);
    });
    if baseline_negative {assert!(result.is_err());verify(native.snapshot().unwrap().root(),1,false);drop(native);let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),1,false);drop(cold);println!("I0019 baseline-negative PASS");}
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
        println!("I0019 retained scalar/joint/relational guard receipt PASS");
        assert!(matches!(cold.commit_mixed_revision_source_issued465(tx,&request).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{target_revision} if target_revision==RevisionId::new(base+2)));
        let changed=RowlessMixedRevisionTransitionRequest465{client_guard_digest:Some(kernel_durability::ClientIntentGuardDigest::canonical(b"different guard")),..request};
        assert!(matches!(cold.commit_mixed_revision_source_issued465(tx,&changed),Err(DurableRuntimeCommitError::TransactionIdConflict{..})));
        match cold.checkpoint_rowless458(){Ok(_)=>{cold.compact_obsolete_generations_rowless456().unwrap();println!("I0019 checkpoint PASS");},Err(error)=>{let msg=format!("{error:?}");assert!(msg.contains("exact occurrence")||msg.contains("archival source")||msg.contains("historical"),"unexpected checkpoint {msg}");println!("I0019 checkpoint BLOCKED {error:?}");}}
        drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),5,true);drop(cold);
        println!("I0019 quotient shape={shape} mode={mode} staged={staged} transformed={transformed} relational={shape} PASS");
    }
    if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
}
#[test]
fn ingress_i0019_quotient_rolling_lease() {
    for shape in 0..9 { for mode in 0..3 { for staged in [false,true] {
        ingress_i0019_quotient_case(mode,staged,shape%2==0,shape,false);
    } } }
}
#[test]
#[ignore = "baseline negative: run against I0018 production"]
fn ingress_i0019_quotient_baseline_negative() { ingress_i0019_quotient_case(0,false,false,1,true); }

fn ingress_i0019_nested_prefix_case(mode: u64, staged: bool, quotient: bool, baseline_negative: bool, crash_file: Option<&std::path::Path>, recursive: bool) {
    use kernel_schema::{ObjectDef, StructuralEquivalenceDef};
    let base = 2_270_000 + mode * 100 + u64::from(staged) * 10 + u64::from(quotient) * 1000 + u64::from(recursive)*10000;
    let (mut context, mut registry, left, right, eq) = two_relation_context();
    let (kind, field, object, identity, historical_eq, reference_eq, prefix_relation, incident_relation) =
        (sid(base+1),sid(base+2),sid(base+3),sid(base+4),sid(base+5),sid(base+6),sid(base+7),sid(base+8));
    let entities = std::array::from_fn::<_,3,_>(|i| EntityId::new(u128::from(base+20+i as u64)));
    let digest = registry.install_equivalence(EquivalenceModule::HistoricalEntityIdExact(kind));
    context.environment.pin_module(historical_eq,digest);
    let digest = registry.install_equivalence(EquivalenceModule::LiveEntityIdExact(kind));
    context.environment.pin_module(reference_eq,digest);
    let nested_eq=sid(base+9);
    let (node_eq, product_eq, var_eq, label, tail)=(sid(base+11),sid(base+12),sid(base+13),sid(base+14),sid(base+15));
    let binder=kernel_schema::TypeVar(0);
    let nested_type=if recursive {
        TypeExpr::Mu{binder,body:Box::new(TypeExpr::Option(Box::new(TypeExpr::Product(BTreeMap::from([
            (label,TypeExpr::Scalar(ScalarType::LiveEntityRef(kind))), (tail,TypeExpr::Var(binder))
        ])))))}
    } else { TypeExpr::Seq(Box::new(TypeExpr::Scalar(ScalarType::LiveEntityRef(kind)))) };
    let define = |schema: &mut Schema| {
        if recursive {
            schema.define_structural_equivalence(nested_eq,StructuralEquivalenceDef::Mu{body:node_eq}).unwrap();
            schema.define_structural_equivalence(node_eq,StructuralEquivalenceDef::Option{inner:product_eq}).unwrap();
            schema.define_structural_equivalence(product_eq,StructuralEquivalenceDef::Product{fields:BTreeMap::from([(label,reference_eq),(tail,var_eq)])}).unwrap();
            schema.define_structural_equivalence(var_eq,StructuralEquivalenceDef::Var{binder:nested_eq}).unwrap();
        } else { schema.define_structural_equivalence(nested_eq, StructuralEquivalenceDef::Seq {element:reference_eq}).unwrap(); }
        schema.define_field(FieldDef { id: field, owner: kind, value: TypeExpr::Scalar(ScalarType::I64) }).unwrap();
        schema.define_relation_with_column_ids(RelationDef { id: object,
            columns: vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(kind))],
            semantics: RelationSemantics::Set { column_equivalences: vec![historical_eq] } }, vec![identity]).unwrap();
        schema.define_object(ObjectDef { relation: object, entity_type: kind, identity_column: identity }).unwrap();
        schema.define_relation(RelationDef { id: prefix_relation,
            columns: vec![nested_type.clone(), TypeExpr::Scalar(ScalarType::I64)],
            semantics: RelationSemantics::Set { column_equivalences: vec![nested_eq,eq] } }).unwrap();
        schema.define_relation(RelationDef { id:incident_relation, columns:vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(kind)),TypeExpr::Scalar(ScalarType::I64)],
            semantics:RelationSemantics::Bag { column_equivalences:vec![historical_eq,eq] } }).unwrap();
    };
    define(&mut context.schema);
    let mut target = context.clone();target.schema=Schema::new(SchemaRevisionId::new(base+1));define(&mut target.schema);
    for (i,r) in [left,right].into_iter().enumerate(){target.schema.define_relation_with_column_ids(context.schema.relation(r).unwrap().clone(),vec![sid(base+40+i as u64)]).unwrap();}
    let row = |n| vec![Value::I64(n)];
    let historical=|id| Value::HistoricalEntityId{entity_type:kind,id};
    let prefix_row=|id,n| {
        let reference=Value::LiveEntityRef{entity_type:kind,id};
        let value=if recursive {
            let mut value=Value::Option(None);
            for _ in 0..1 { value=Value::Option(Some(kernel_model::PayloadBox::new(Value::Product(BTreeMap::from([(sid(base+14),reference.clone()),(sid(base+15),value)]).into())))); }
            value
        } else { Value::Seq(vec![reference.clone(),reference].into()) };
        vec![value,Value::I64(n)]
    };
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
    let initial_prefix=vec![prefix_row(entities[0],1),prefix_row(entities[1],1),prefix_row(entities[2],1)];
    state.model.relations.insert(prefix_relation,initial_prefix.clone());state.model.relations.insert(incident_relation,vec![incident_row(entities[2],0)]);
    for r in [left,right]{state.model.relations.insert(r,vec![row(7),row(8)]);}
    let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (&rel,rows) in &state.model.relations{physical.install(rel,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows.iter().cloned().collect())).unwrap();layouts.insert(rel,LayoutBinding::RECOVERY_ROW_STORE);}
    let make_observation=|formation_revision, observation_id|{
        let mutation=kernel_durability::DurableRelationMutation{relation:prefix_relation,inserted:vec![prefix_row(entities[0],2)],removed:vec![],object_field_writes:vec![],authorization:Default::default()};
        let prefix=kernel_durability::DurableIntentPrefix::empty().append(vec![mutation]);
        let mut virtual_model=state.model.clone();virtual_model.relations.get_mut(&prefix_relation).unwrap().push(prefix_row(entities[0],2));
        let query=if quotient {RelExpr::Distinct{input:Box::new(RelExpr::PromoteToBag(Box::new(RelExpr::Scan(prefix_relation)))),column_equivalences:vec![nested_eq,eq]}}else{RelExpr::Scan(prefix_relation)};
        let mut plan=MaterializedRelPlanState::build(&query,&virtual_model,&context,&registry).unwrap();plan.bind_revision(formation_revision).unwrap();
        RuntimeRelationalCausalObservation{observation_id,observed_revision:formation_revision,intent_prefix:prefix,capsule:kernel_query::RelCausalCapsule::capture(&plan).unwrap(),plan_factor_count_proof700:None,multi_root_count_proof703:None,mixed_count_sum_proof707:None,forest_cohort_receipt732:None}
    };
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,state.clone()).unwrap();
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let dir=durable_test_dir(&format!("ingress-i0019-{mode}-{staged}-{quotient}-{recursive}"));let file=crash_file.map(std::path::Path::to_path_buf).unwrap_or_else(||if mode==0{dir.clone()}else{dir.with_extension("cfmd")});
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
    let good_request=RowlessMixedRevisionTransitionRequest465{source_revision:formation.revision_id(),source_semantic_revision:context.revision(),target_revision:RevisionId::new(formation.revision_id().raw()+1),mutations:&edits,model_delta:&model,client_guard_digest:Some(kernel_durability::ClientIntentGuardDigest::canonical(b"I0019 reference prefix")),guard_observation:None,relational_observations:std::slice::from_ref(&good),source_handle_transport:Some(crate::runtime_impl::SourceHandleTransport508{formation:&formation,coordinates:&[]})};
    let bad_request=RowlessMixedRevisionTransitionRequest465{source_revision:initial.revision_id(),source_semantic_revision:context.revision(),target_revision:RevisionId::new(initial.revision_id().raw()+1),mutations:&edits,model_delta:&model,client_guard_digest:Some(kernel_durability::ClientIntentGuardDigest::canonical(b"I0019 reference prefix")),guard_observation:None,relational_observations:std::slice::from_ref(&bad),source_handle_transport:Some(crate::runtime_impl::SourceHandleTransport508{formation:&initial,coordinates:&[]})};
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
                println!("I0019 {label} ABA rejected");
            }}
            assert_eq!(native.snapshot().unwrap().revision_id(),head.revision_id());assert_eq!(native.test_lease_remaining1098(),Some(before));
            if crash_file.is_some(){
                let marker=std::env::var_os("CFMD_I0019_MARKER").unwrap();
                let handles=initial_handles.iter().map(|(h,_)|format!("{} {}\n",h.slot,h.generation)).collect::<String>();
                std::fs::write(std::path::Path::new(&marker).with_extension("handles"),handles).unwrap();
            }
            assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&good_request).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
            if baseline_negative {assert!(native.test_lease_remaining1098().is_none());return;}
            let after=native.test_lease_remaining1098().unwrap();assert_eq!(after.0,before.0-1);assert!(after.1<before.1&&after.2<before.2&&after.3<before.3);
            assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&good_request).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(native.test_lease_remaining1098(),Some(after));
            let snap=native.snapshot().unwrap();let capsule=snap.root().cont664_relational_capsule_at(snap.revision_id(),17).unwrap();assert_eq!(capsule.revision(),RevisionId::new(formation.revision_id().raw()+1));
            println!("I0019 incident ABA rejected and reference prefix accepted mode={mode} staged={staged} quotient={quotient} work={}",before.3-after.3);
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
        println!("I0019 baseline-negative quotient={quotient} PASS");return;
    }
    migration.unwrap();assert_eq!(attempts,3);verify(native.snapshot().unwrap().root(),2,true);
    let proof = native.issue_source_historical_epoch_content626().unwrap();
    native.certify_issued_historical_epoch_content626(&proof).unwrap();
    native.cont691_certify_cold_observations().unwrap();
    drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),2,true);
    let restored = cold.issue_source_historical_epoch_content626().unwrap();
    assert!(proof.same_historical_content659(&restored));
    cold.cont691_certify_cold_observations().unwrap();
    println!("CONT1149 prefix formation replay mode={mode} staged={staged} quotient={quotient} PASS");
    assert!(matches!(cold.commit_mixed_revision_source_issued465(tx,&good_request).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));
    let history=cold.revision_history(RevisionId::new(base+6)).unwrap().unwrap();let receipt=history.iter().find(|effect|effect.transaction_id==tx).unwrap();assert_eq!(receipt.relational_causal_observations[0].intent_prefix,good.intent_prefix);
    let pinned=cold.snapshot().unwrap();let rebuilt=pinned.test_retained_relational_capsule_i0014(RevisionId::new(base+7),receipt.effect_id,17).unwrap();
    assert_eq!(rebuilt.revision(),RevisionId::new(formation.revision_id().raw()+1));assert_eq!(rebuilt.query(),good.capsule.query());
    let future=BTreeMap::from([(prefix_relation,delta(prefix_relation,vec![],vec![prefix_row(entities[0],2)]))]);
    assert_eq!(rebuilt.impact_relation_deltas(&future,&context,&registry).unwrap(),Impact::Changed);drop(pinned);
    match cold.checkpoint_rowless458(){Ok(_)=>{cold.compact_obsolete_generations_rowless456().unwrap();println!("I0019 checkpoint PASS");},Err(e)=>println!("I0019 checkpoint BLOCKED {e:?}")};
    drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),2,true);drop(cold);
    if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("I0019 mode={mode} staged={staged} quotient={quotient} PASS");
    if recursive {println!("CONT1150 recursive prefix live mode={mode} staged={staged} quotient={quotient} PASS");}
}
#[test]
fn ingress_i0019_nested_prefix_rolling_lease() { for mode in 0..3 {for staged in [false,true] {for quotient in [false,true] {ingress_i0019_nested_prefix_case(mode,staged,quotient,false,None,false);}}}}

#[test]
#[cfg(target_os="linux")]
fn ingress_i0019_nested_prefix_crash_worker1149(){
    let Some(file)=std::env::var_os("CFMD_I0019_FILE") else{return;};
    let mode=std::env::var("CFMD_I0019_MODE").unwrap().parse().unwrap();
    let staged=std::env::var("CFMD_I0019_STAGED").unwrap()=="1";
    let quotient=std::env::var("CFMD_I0019_QUOTIENT").unwrap()=="1";
    let recursive=std::env::var("CFMD_I0019_RECURSIVE").as_deref()==Ok("1");
    ingress_i0019_nested_prefix_case(mode,staged,quotient,false,Some(std::path::Path::new(&file)),recursive);
    panic!("missed I0019 crash boundary");
}

#[test]
#[cfg(target_os="linux")]
fn ingress_i0019_nested_prefix_crash_matrix1149(){ ingress_i0019_nested_prefix_crash_matrix1150(false); }

#[cfg(target_os="linux")]
fn ingress_i0019_nested_prefix_crash_matrix1150(recursive: bool){
    use std::os::unix::process::ExitStatusExt;
    for mode in 0..3u64{for staged in [false,true]{for quotient in [false,true]{for point in ["before_prepare","after_prepare","after_commit"]{
        let dir=durable_test_dir(&format!("ingress-i0019-crash-{mode}-{staged}-{quotient}-{point}-{recursive}"));
        let file=if mode==0{dir.join("db")}else{dir.join("db.cfmd")};let marker=dir.join("marker");
        let mut child=std::process::Command::new(std::env::current_exe().unwrap()).arg("--exact").arg("tests::ingress_i0019_nested_prefix_crash_worker1149").arg("--nocapture")
            .env("CFMD_I0019_FILE",&file).env("CFMD_I0019_MODE",mode.to_string()).env("CFMD_I0019_STAGED",if staged{"1"}else{"0"}).env("CFMD_I0019_QUOTIENT",if quotient{"1"}else{"0"})
            .env("CFMD_I0019_RECURSIVE",if recursive{"1"}else{"0"}).env("CFMD_I0019_MARKER",&marker).env("CFMD_CONT1118_MIXED_FAULT",point).env("CFMD_CONT1118_MIXED_MARKER",&marker).env_remove("CFMD_ALLOC_PHASES").spawn().unwrap();
        let deadline=std::time::Instant::now()+std::time::Duration::from_secs(30);
        while !marker.is_file(){if let Some(status)=child.try_wait().unwrap(){panic!("I0019 child exited before {mode}/{staged}/{quotient}/{point}: {status}");}if std::time::Instant::now()>=deadline{child.kill().unwrap();child.wait().unwrap();panic!("I0019 crash timeout {point}");}std::thread::sleep(std::time::Duration::from_millis(5));}
        child.kill().unwrap();assert_eq!(child.wait().unwrap().signal(),Some(9));
        let committed=point=="after_commit";
        let base=2_270_000+mode*100+u64::from(staged)*10+u64::from(quotient)*1000+u64::from(recursive)*10000;
        let kind=sid(base+1);let field=sid(base+2);let relation=sid(base+7);let incident=sid(base+8);
        let entities=std::array::from_fn::<_,3,_>(|i|EntityId::new(u128::from(base+20+i as u64)));
        let prefix_row=|id,n| {
        let reference=Value::LiveEntityRef{entity_type:kind,id};
        let value=if recursive {
            let mut value=Value::Option(None);
            for _ in 0..1 { value=Value::Option(Some(kernel_model::PayloadBox::new(Value::Product(BTreeMap::from([(sid(base+14),reference.clone()),(sid(base+15),value)]).into())))); }
            value
        } else { Value::Seq(vec![reference.clone(),reference].into()) };
        vec![value,Value::I64(n)]
    };
        let incident_row=|id,n|vec![Value::HistoricalEntityId{entity_type:kind,id},Value::I64(n)];
        let cold=cont1115_bootstrap_open(&file,mode);let head=cold.snapshot().unwrap();
        assert_eq!(head.revision_id(),RevisionId::new(base+3+u64::from(committed)));
        let context=head.source_semantic_context460();let registry=cold.semantic_registry();let sem=head.rowless_revision();let view=sem.non_relation_view();
        let mut expected=entities.iter().map(|id|prefix_row(*id,1)).collect::<Vec<_>>();if committed{expected.push(prefix_row(entities[0],2));}
        let actual=head.physical_direct_root().relation(relation).unwrap().ordered().unwrap();assert_eq!(actual.iter().map(|(_,r)|r.clone()).collect::<Vec<_>>(),expected);
        let handles=std::fs::read_to_string(marker.with_extension("handles")).unwrap();
        assert_eq!(actual[..3].iter().map(|(h,_)|format!("{} {}\n",h.slot,h.generation)).collect::<String>(),handles);
        assert_eq!(head.physical_direct_root().relation(incident).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),vec![incident_row(entities[2],0),incident_row(entities[2],10)]);
        assert_eq!(view.lifecycle.entities.len(),3);for (i,id) in entities.iter().enumerate(){assert!(sem.dense_type_extents().contains(*id,kind));assert_eq!(view.fields[&(field,*id)],Value::I64(if committed&&i==1{2}else{1}));}
        let mat=kernel_types::MaterializationId::new(u128::from(base+45));assert_eq!(head.materialization(mat).unwrap().output_value(context,registry).unwrap().rows(),expected.as_slice());
        let mat=kernel_types::MaterializationId::new(u128::from(base+44));assert_eq!(head.materialization(mat).unwrap().output_value(context,registry).unwrap().rows(),&[vec![Value::I64(2)]]);
        assert!(head.violation_state().is_zero());let reader=PinnedDirectRelationRead::bind(head.physical_direct_root(),head.revision_id()).unwrap();let rebuilt=kernel_revision::RowlessRevisionCandidate::build_checkpoint_from_admitted_source(sem.id(),context,registry,sem.clone_non_relation_state(),&reader).unwrap();assert!(sem.dense_type_extents().equivalent_memberships1052(rebuilt.dense_type_extents()));
        let revision=RevisionId::new(base+4);let tx=ClientTransactionId::new(u128::from(base+80));
        if committed{
            let effects=cold.revision_history(revision).unwrap().unwrap();let effect=effects.iter().find(|e|e.transaction_id==tx).unwrap();let obs=&effect.relational_causal_observations[0];assert_eq!(obs.observed_revision,RevisionId::new(base+2));
            let capsule=head.root().cont664_relational_capsule_at(revision,17).unwrap();assert_eq!(capsule.revision(),RevisionId::new(base+3));assert_eq!(capsule.query(),&obs.query);
        }else{assert!(cold.revision_history(revision).unwrap().is_none());}
        let expected_revision=head.revision_id();drop(head);drop(cold);let reopened=cont1115_bootstrap_open(&file,mode);assert_eq!(reopened.snapshot().unwrap().revision_id(),expected_revision);drop(reopened);std::fs::remove_dir_all(dir).unwrap();
        if recursive { println!("CONT1150 recursive prefix crash mode={mode} staged={staged} quotient={quotient} point={point} PASS"); } else { println!("CONT1149 nested prefix crash mode={mode} staged={staged} quotient={quotient} point={point} PASS"); }
    }}}}
}

#[test]
fn cont1150_recursive_prefix_live() {for mode in 0..3 {for staged in [false,true] {for quotient in [false,true] {ingress_i0019_nested_prefix_case(mode,staged,quotient,false,None,true);}}}}
#[test]
#[cfg(target_os="linux")]
fn cont1150_recursive_prefix_crash_matrix() {ingress_i0019_nested_prefix_crash_matrix1150(true);}

#[test]
fn ingress_i0019_exact_sum_rolling_lease1149() {
    for shape in 9..12 { for mode in 0..3 { for staged in [false,true] {
        ingress_i0019_quotient_case(mode,staged,shape%2==0,shape,false);
    } } }
}

#[test]
fn ingress_i0019_exact_sum_exhaustion1149() {
    for mode in 0..3 { ingress_i0019_composite_exhaustion_case(mode,true,false); }
}

#[test]
fn cont1150_recursive_exhaustion() {
    for mode in 0..3 { ingress_i0019_composite_exhaustion_case(mode,false,true); }
}


#[test]
#[cfg(target_os="linux")]
fn cont1155_observation_crash_worker() {
    let Some(file)=std::env::var_os("CFMD_I0019_FILE") else { return; };
    let mode=std::env::var("CFMD_I0019_MODE").unwrap().parse().unwrap();
    let staged=std::env::var("CFMD_I0019_STAGED").unwrap()=="1";
    let shape=std::env::var("CFMD_CONT1155_SHAPE").unwrap().parse().unwrap();
    let transformed=std::env::var("CFMD_CONT1155_TRANSFORMED").unwrap()=="1";
    let crash=Some(ObservationCrash1155::Worker(std::path::Path::new(&file)));
    if std::env::var("CFMD_CONT1155_COMPOSITE").unwrap()=="1" {
        ingress_composite_order_case1155(mode,staged,transformed,false,shape,0,crash);
    } else {
        ingress_i0019_quotient_case1155(mode,staged,transformed,shape,false,crash);
    }
    panic!("missed observation crash boundary");
}

#[cfg(target_os="linux")]
fn observation_head_crash_retry_matrix1155(composite: bool, shapes: std::ops::Range<usize>) {
    use std::os::unix::process::ExitStatusExt;
    for shape in shapes { for mode in 0..3u64 { for staged in [false,true] {
        let transformations = if composite && shape >= 7 {vec![false,true]} else {vec![shape%2==0]};
        for transformed in transformations { for point in ["before_prepare","after_prepare","after_commit"] {
        let dir=durable_test_dir(&format!("ingress-observation-1155-{composite}-{shape}-{mode}-{staged}-{transformed}-{point}"));
        let file=if mode==0 {dir.join("db")} else {dir.join("db.cfmd")};let marker=dir.join("marker");
        let base=if composite {2_240_000} else {2_259_000};let base=base+shape as u64*2000+mode*100+u64::from(staged)*10+u64::from(transformed)*1000;
        let mut child=std::process::Command::new(std::env::current_exe().unwrap()).arg("--exact").arg("tests::cont1155_observation_crash_worker").arg("--nocapture")
            .env("CFMD_I0019_FILE",&file).env("CFMD_I0019_MODE",mode.to_string()).env("CFMD_I0019_STAGED",if staged{"1"}else{"0"}).env("CFMD_CONT1155_SHAPE",shape.to_string())
            .env("CFMD_CONT1155_TRANSFORMED",if transformed{"1"}else{"0"}).env("CFMD_CONT1155_COMPOSITE",if composite{"1"}else{"0"})
            .env("CFMD_CONT1154_CRASH_TX",(base+31).to_string()).env("CFMD_CONT1118_MIXED_FAULT",point).env("CFMD_CONT1118_MIXED_MARKER",&marker).env_remove("CFMD_ALLOC_PHASES").spawn().unwrap();
        let deadline=std::time::Instant::now()+std::time::Duration::from_secs(30);
        while !marker.is_file() { if let Some(status)=child.try_wait().unwrap(){panic!("observation child exited before {composite}/{shape}/{mode}/{staged}/{point}: {status}");} if std::time::Instant::now()>=deadline {child.kill().unwrap();child.wait().unwrap();panic!("observation crash timeout {point}");} std::thread::sleep(std::time::Duration::from_millis(5)); }
        child.kill().unwrap();assert_eq!(child.wait().unwrap().signal(),Some(9));
        let crash=Some(ObservationCrash1155::Recover{file:&file,committed:point=="after_commit"});
        if composite {ingress_composite_order_case1155(mode,staged,transformed,false,shape,0,crash);} else {ingress_i0019_quotient_case1155(mode,staged,transformed,shape,false,crash);}
        std::fs::remove_dir_all(dir).unwrap();
        println!("CONT1155 observation guarded crash/retry composite={composite} shape={shape} mode={mode} staged={staged} transformed={transformed} point={point} PASS");
    }}}}}
}

#[test]
#[cfg(target_os="linux")]
fn cont1155_exact_sum_crash_retry_matrix() {observation_head_crash_retry_matrix1155(false,9..12);}
#[test]
#[cfg(target_os="linux")]
fn cont1155_nonproduct_crash_retry_matrix() {observation_head_crash_retry_matrix1155(false,0..9);}
#[test]
#[cfg(target_os="linux")]
fn cont1155_composite_crash_retry_matrix() {observation_head_crash_retry_matrix1155(true,0..9);}
