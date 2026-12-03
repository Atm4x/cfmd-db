fn ingress_i0002_transformed_field_case(mode: u64, staged: bool, baseline_negative: bool, query_rewrite: bool, bootstrap: bool, population: usize) {
    let base = 2_102_000 + mode * 100 + u64::from(staged) * 10 + u64::from(!query_rewrite)*1000 + u64::from(bootstrap)*2000;
    let (mut context, registry, left, right, eq) = two_relation_context();
    let (kind, a, b, dropped, keep, renamed, converted, merged, defaulted) = (sid(base+1), sid(base+2), sid(base+3), sid(base+4), sid(base+5), sid(base+6), sid(base+7), sid(base+8), sid(base+9));
    let entity = EntityId::new(u128::from(base+11));
    let fresh = EntityId::new(u128::from(base+12));
    for field in [a, b, dropped, keep] {
        context.schema.define_field(FieldDef { id: field, owner: kind, value: TypeExpr::Scalar(ScalarType::I64) }).unwrap();
    }
    let mut target = context.clone();
    target.schema = Schema::new(SchemaRevisionId::new(base+1));
    for (field, scalar) in [(renamed,ScalarType::I64),(converted,ScalarType::F64),(merged,ScalarType::I64),(defaulted,ScalarType::I64),(keep,ScalarType::I64)] {
        target.schema.define_field(FieldDef { id: field, owner: kind, value: TypeExpr::Scalar(scalar) }).unwrap();
    }
    target.schema.add_field_rule(merged, kernel_schema::FieldRule::I64Range { min: Some(0), max: Some(100) }).unwrap();
    for (index, relation) in [left, right].into_iter().enumerate() {
        target.schema.define_relation_with_column_ids(context.schema.relation(relation).unwrap().clone(), if query_rewrite { vec![sid(base+13+index as u64)] } else { context.schema.relation_column_ids(relation).unwrap().to_vec() }).unwrap();
    }
    use kernel_query::{Expr, ExactQuery};
    let input = |field| Expr::ProductField { input: Box::new(Expr::Input), field };
    let field_rewrite = |source_fields, target_field, transform| kernel_transport::MigrationFieldRewrite { source_fields, target_field, transform: ExactQuery::new(transform) };
    let program = kernel_transport::SchemaMigrationProgram::new(target.clone(), vec![
        field_rewrite(vec![a], renamed, input(a)),
        field_rewrite(vec![a], converted, Expr::I64ToF64(Box::new(input(a)))),
        field_rewrite(vec![a,b], merged, Expr::AddI64(Box::new(input(a)), Box::new(input(b)))),
        field_rewrite(vec![], defaulted, Expr::Const(Value::I64(17))),
    ], if query_rewrite {vec![
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite { target_relation: left, transform: RelExpr::FilterEqConst { input: Box::new(RelExpr::Scan(left)), column: 0, value: Value::I64(7), equivalence: eq } }),
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite { target_relation: right, transform: RelExpr::Union { left: Box::new(RelExpr::Scan(right)), right: Box::new(RelExpr::Scan(right)) } }),
    ]} else {vec![]});
    let transport = program.verify(&context, &registry).unwrap();
    assert!(!transport.preserves_field_coordinates1119());
    let complement = DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule {
        source_schema: context.schema.revision, target_schema: target.schema.revision,
        lens_spec: kernel_lens::LensSpecId(sid(base+15)), semantic_pins: kernel_lens::SemanticManifestId(sid(base+16)),
        encoding_version: 1, complement: Value::Unit,
    }, kernel_lens::ComplementRetention::Forever);
    let join = |a,b| RelExpr::JoinEq { left: Box::new(a), right: Box::new(b), left_column: 0, right_column: 0, equivalence: eq };
    let materialization = kernel_types::MaterializationId::new(u128::from(base+17));
    let specs = [RuntimeMaterializationSpec { id: materialization, query: RelExpr::Group { input: Box::new(join(join(RelExpr::Scan(left), RelExpr::Scan(right)), RelExpr::Scan(right))), group_columns: vec![], group_equivalences: vec![], aggregate: AggregateSpec::Count { result_equivalence: eq } } }];
    let mut state = kernel_model::DatabaseState::default();
    let mut entities = Vec::new();
    // A cold owner population checks that sparse retry does not need to
    // reconstruct every unaffected owner's field catalog.
    for index in 0..population as u128 {
        let e = EntityId::new(entity.raw()+index*10_000); entities.push(e);
        state.lifecycle.entities.insert(e); state.lifecycle.roots.insert(e);
        state.model.carriers.entry(kind).or_default().insert(e);
        for (field,value) in [(a,1),(b,10),(dropped,3)] { state.model.fields.insert((field,e), Value::I64(value)); }
    }
    let mut physical = PhysicalStore::default(); let mut layouts = BTreeMap::new();
    let row = |n| vec![Value::I64(n)];
    for relation in [left,right] {
        let rows = vec![row(7),row(8)]; state.model.relations.insert(relation,rows.clone());
        physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap(); layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);
    }
    let revision = kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,state).unwrap();
    let bundle = RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let dir = durable_test_dir(&format!("ingress-i0002-{mode}-{staged}-{baseline_negative}-{query_rewrite}-{bootstrap}-{population}"));
    let file = if mode == 0 {dir.clone()} else {dir.with_extension("cfmd")};
    let storage = RuntimeStorageOptions::new(if mode == 0 {RuntimeDurabilityBackend::Directory} else {RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full = DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap(); full.checkpoint().unwrap();
    let native = full.into_rowless_authority().unwrap(); let initial = native.snapshot().unwrap();
    let verify = |bundle: &RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>, step: usize, migrated: bool| {
        let view = bundle.rowless_revision().non_relation_view();
        assert_eq!(view.lifecycle.entities.len(),entities.len()+usize::from(step==6));
        assert_eq!(view.carriers.get(&kind).unwrap().len(),entities.len()+usize::from(step==6));
        assert_eq!(view.lifecycle.entities.contains(&fresh),step==6);
        assert_eq!(view.lifecycle.keeps_alive.get(&entity).is_some_and(|children| children.contains(&fresh)),step==6);
        assert!(!view.lifecycle.roots.contains(&fresh));
        let mut expected = BTreeMap::new();
        for &owner in &entities {
            let av = if owner==entity && step>=1 {2} else {1}; let bv = if owner==entity && step>=2 {20} else {10};
            if migrated {
                for (field,value) in [(renamed,Value::I64(av)),(converted,Value::F64Bits((av as f64).to_bits())),(merged,Value::I64(av+bv)),(defaulted,Value::I64(17))] { expected.insert((field,owner),value); }
            } else {
                for (field,value) in [(a,av),(b,bv),(dropped,if owner==entity && step>=3 {4} else {3})] { expected.insert((field,owner),Value::I64(value)); }
            }
            if owner==entity && step==4 { expected.insert((keep,owner),Value::I64(9)); }
        }
        if step==6 {
            if migrated { for (field,value) in [(renamed,Value::I64(8)),(converted,Value::F64Bits(8.0f64.to_bits())),(merged,Value::I64(12)),(defaulted,Value::I64(17))] { expected.insert((field,fresh),value); } }
            else { for (field,value) in [(a,8),(b,4)] { expected.insert((field,fresh),Value::I64(value)); } }
        }
        assert_eq!(view.fields.iter().map(|(k,v)|(*k,v.clone())).collect::<BTreeMap<_,_>>(),expected);
        let mut expected_left = if migrated && query_rewrite {vec![row(7)]} else {vec![row(7),row(8)]}; if step>=2 {expected_left.push(row(7));}
        let expected_right = if migrated && query_rewrite {vec![row(7),row(8),row(7),row(8)]} else {vec![row(7),row(8)]};
        for (relation,rows) in [(left,&expected_left),(right,&expected_right)] {
            let actual = bundle.physical_direct_root().relation(relation).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(); assert_eq!(&actual,rows);
        }
        let expected_count=expected_left.iter().map(|l|expected_right.iter().filter(|r|*r==l).count().pow(2)).sum::<usize>() as i64;
        assert_eq!(bundle.materialization(materialization).unwrap().output_value(if migrated {&target} else {&context},&registry).unwrap().rows(),&[row(expected_count)]);
        assert!(bundle.violation_state().is_zero());
        // Stable local IDs need not equal the fresh checkpoint's dense numbering.
        let actual=bundle.rowless_revision();
        let reader=PinnedDirectRelationRead::bind(bundle.physical_direct_root(),bundle.revision_id()).unwrap();
        let rebuilt=kernel_revision::RowlessRevisionCandidate::build_checkpoint_from_admitted_source(actual.id(),actual.semantic_context(),&registry,actual.clone_non_relation_state(),&reader).unwrap();
        for owner in entities.iter().copied().chain(std::iter::once(fresh)) {
            assert_eq!(actual.dense_type_extents().contains(owner,kind),rebuilt.dense_type_extents().contains(owner,kind));
        }
        assert_eq!(actual.model_rule_witnesses(),rebuilt.model_rule_witnesses());
        assert!(actual.live_ref_sensitivity().observationally_equivalent832(rebuilt.live_ref_sensitivity(),&actual.dense_entity_ids()));
        assert!(kernel_validation::dynamic_violation_measure_from_source(rebuilt.semantic_context(),&registry,rebuilt.non_relation_view().fields,rebuilt.dense_type_extents(),&reader,rebuilt.model_rule_witnesses()).unwrap().is_zero());
    };
    let commit = |step: usize| {
        let head=native.snapshot().unwrap(); let source_revision=head.revision_id(); let before=native.test_lease_remaining1098().expect("transformed field migration must issue lease");
        let mut updated=head.rowless_revision().clone_non_relation_state();
        match step {
            1 => {updated.non_relation_mut().fields.insert((a,entity),Value::I64(2));},
            2 => {updated.non_relation_mut().fields.insert((b,entity),Value::I64(20));},
            3 => {updated.non_relation_mut().fields.insert((dropped,entity),Value::I64(4));},
            4 => {updated.non_relation_mut().fields.insert((keep,entity),Value::I64(9));},
            5 => {updated.non_relation_mut().fields.remove(&(keep,entity));},
            6 => {let state=updated.non_relation_mut();state.lifecycle.entities.insert(fresh);state.lifecycle.insert_keeps_alive(entity,fresh);state.carriers.get_mut(&kind).unwrap().insert(fresh);state.fields.insert((a,fresh),Value::I64(8));state.fields.insert((b,fresh),Value::I64(4));},
            7 => {let state=updated.non_relation_mut();state.lifecycle.entities.remove(&fresh);state.lifecycle.remove_keeps_alive(entity,fresh);state.carriers.get_mut(&kind).unwrap().remove(&fresh);state.fields.remove(&(a,fresh));state.fields.remove(&(b,fresh));},
            _ => unreachable!(),
        }
        let delta=DurableModelDelta::between_nonrelation(head.rowless_revision().non_relation_view(),updated.view());
        let relation_delta=RelationDelta {inserted:vec![row(7)],removed:vec![],result_type:RelExpr::Scan(left).typecheck(&context,&registry).unwrap()};
        let edits=[RevisionRelationMutation {relation:left,delta:&relation_delta,object_field_writes:&[],authorization:kernel_durability::DurableRelationAuthorization::default()}];
        let mutations=if step==2 {&edits[..]} else {&[][..]};
        let req=crate::RowlessMixedRevisionTransitionRequest465 {source_revision,source_semantic_revision:context.revision(),target_revision:RevisionId::new(source_revision.raw()+1),mutations,model_delta:&delta,client_guard_digest:None,guard_observation:None,relational_observations:&[],source_handle_transport:None};
        let tx=ClientTransactionId::new(u128::from(base+20+step as u64));
        if step==2 || step==6 {
            let mut invalid=updated.clone();
            if step==2 {invalid.non_relation_mut().fields.insert((b,entity),Value::I64(101));} else {invalid.non_relation_mut().fields.remove(&(b,fresh));}
            let bad=DurableModelDelta::between_nonrelation(head.rowless_revision().non_relation_view(),invalid.view());
            let bad_req=crate::RowlessMixedRevisionTransitionRequest465 {model_delta:&bad,..req};
            let error=native.commit_mixed_revision_source_issued465(tx,&bad_req).unwrap_err();
            assert!(matches!(error,DurableRuntimeCommitError::PrepareDurability(DurabilityError::Protocol {reason:"migration field target incompatible with verified transport",..})),"unexpected rejection {error:?}");
            assert_eq!(native.snapshot().unwrap().revision_id(),source_revision); assert_eq!(native.test_lease_remaining1098(),Some(before));
        }
        assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&req).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
        let after=native.test_lease_remaining1098().expect("lease survives transformed commit"); assert_eq!(after.0,before.0-1); assert!(after.1<before.1 && after.2<before.2 && after.3<before.3);
        assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&req).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted {..})); assert_eq!(native.test_lease_remaining1098(),Some(after));
        let new=native.snapshot().unwrap(); if step!=2 {assert_eq!(new.physical_direct_root().relation(left).unwrap().revision(),head.physical_direct_root().relation(left).unwrap().revision());} verify(new.root(),step,false);
        println!("I0002 mode={mode} staged={staged} step={step} coords={} bytes={} work={}",before.1-after.1,before.2-after.2,before.3-after.3);
    };
    let mut attempts=0; let mut previous_fields: Option<kernel_model::ModelFields>=None;
    let tx=ClientTransactionId::new(u128::from(base+30));
    if bootstrap {
        native.test_migrate_schema_progress1107(tx,&context,&program,&complement,|| {
            assert!(!native.test_nonlinear_lease1107().unwrap().2);
            commit(1);commit(2);
        },|attempt,candidate| {
            attempts+=1;verify(&candidate.target,if attempt==0 {0} else {2},true);
        }).unwrap();
    } else { native.test_migrate_schema_progress_mode1115(tx,&context,&program,&complement,10,staged,|attempt,candidate| {
        attempts+=1;
        if baseline_negative { assert!(native.test_lease_remaining1098().is_none(),"baseline unexpectedly admitted transformed schema lease"); return; }
        assert!(native.test_nonlinear_lease1107().unwrap().2); verify(&candidate.target,attempt,true);
        let fields=candidate.target.rowless_revision().non_relation_view().fields;
        if let Some(prior)=&previous_fields { if attempt==3 {assert!(fields.shares_storage_with(prior),"dropped field must not rewrite target root");} }
        previous_fields=Some(fields.clone());
        if attempt<7 {commit(attempt+1);}
    }).unwrap(); }
    assert_eq!(attempts,if baseline_negative {1} else if bootstrap {2} else {8}); let final_step=if baseline_negative {0} else if bootstrap {2} else {7};
    verify(native.snapshot().unwrap().root(),final_step,true); verify(initial.root(),0,false);
    drop(initial);drop(native); let cold=cont1115_bootstrap_open(&file,mode); verify(cold.snapshot().unwrap().root(),final_step,true);
    if !baseline_negative {
        match cold.checkpoint_rowless458() {
            Ok(_) => {cold.compact_obsolete_generations_rowless456().unwrap();println!("I0002 checkpoint/compaction PASS");},
            Err(DurableRuntimeCheckpointError::Durability(DurabilityError::Protocol {reason:"Query historical source is not a pure eligible native forward migration",..})) if query_rewrite => {println!("I0002 checkpoint/compaction BLOCKED (H: combined field + Query archive)");},
            Err(DurableRuntimeCheckpointError::Durability(DurabilityError::Protocol {reason:"historical checkpoint requires exact occurrence Γ beyond migration-only history",..})) if !query_rewrite => {println!("I0002 checkpoint/compaction BLOCKED (H: mixed history exact occurrence Gamma)");},
            Err(other) => panic!("unexpected checkpoint failure: {other:?}"),
        }
    }
    drop(cold);
    let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),final_step,true);drop(cold);
    if mode==0 {std::fs::remove_dir_all(&file).unwrap();} else {std::fs::remove_file(&file).unwrap();}
    println!("I0002 mode={mode} staged={staged} baseline_negative={baseline_negative} PASS");
}

#[test]
#[ignore = "run on I0001 production to reproduce no transformed schema lease"]
fn ingress_i0002_baseline_negative() { ingress_i0002_transformed_field_case(0,false,true,true,false,64); }

#[test]
fn ingress_i0002_transformed_fields_rolling_lease() { for mode in 0..3 { for staged in [false,true] { ingress_i0002_transformed_field_case(mode,staged,false,true,false,64); } } }

#[test]
fn ingress_i0002_transformed_fields_passthrough_lease() { for mode in 0..3 { for staged in [false,true] { ingress_i0002_transformed_field_case(mode,staged,false,false,false,64); } } }

#[test]
fn ingress_i0002_transformed_fields_bootstrap() { for mode in 0..3 { ingress_i0002_transformed_field_case(mode,false,false,true,true,64); } }

#[test]
fn ingress_i0002_transformed_fields_large_profile() { ingress_i0002_transformed_field_case(0,true,false,true,false,4096); }
