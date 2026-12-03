fn ingress_i0003_live_ref_case(mode: u64, staged: bool, baseline: bool, bootstrap: bool, population: usize) {
    ingress_i0010_live_ref_owner_case(mode,staged,baseline,bootstrap,population,false,false);
}
fn ingress_i0010_live_ref_owner_case(mode: u64, staged: bool, baseline: bool, bootstrap: bool, population: usize, inherited_owner: bool, inherited_baseline: bool) {
    use kernel_query::{Expr, ExactQuery};
    let base=2_103_000+mode*100+u64::from(staged)*10+u64::from(bootstrap)*1000;
    let (mut context,registry,left,right,eq)=two_relation_context();
    let (owner_kind,ref_kind,sub_kind,flag,refs,renamed,conditional)=(sid(base+1),sid(base+2),sid(base+3),sid(base+4),sid(base+5),sid(base+6),sid(base+7));
    let owner_actual=if inherited_owner{sid(base+8)}else{owner_kind};
    let (entity,stable,victim,fresh_owner,fresh_ref)=(EntityId::new(u128::from(base+10)),EntityId::new(u128::from(base+11)),EntityId::new(u128::from(base+12)),EntityId::new(u128::from(base+13)),EntityId::new(u128::from(base+14)));
    let ref_type=TypeExpr::Seq(Box::new(TypeExpr::Scalar(ScalarType::LiveEntityRef(sub_kind))));
    let seq=|id|Value::Seq(vec![Value::LiveEntityRef{entity_type:sub_kind,id};2].into());
    context.schema.include(sub_kind,ref_kind).unwrap();
    if inherited_owner {context.schema.include(owner_actual,owner_kind).unwrap();}
    context.schema.define_field(FieldDef{id:flag,owner:owner_kind,value:TypeExpr::Scalar(ScalarType::Bool)}).unwrap();
    context.schema.define_field(FieldDef{id:refs,owner:owner_kind,value:ref_type.clone()}).unwrap();
    let mut target=context.clone();target.schema=Schema::new(SchemaRevisionId::new(base+1));
    target.schema.include(sub_kind,ref_kind).unwrap();if inherited_owner {target.schema.include(owner_actual,owner_kind).unwrap();}target.schema.define_field(context.schema.field(flag).unwrap().clone()).unwrap();
    for field in [renamed,conditional]{target.schema.define_field(FieldDef{id:field,owner:owner_kind,value:ref_type.clone()}).unwrap();}
    for (i,rel) in [left,right].into_iter().enumerate(){target.schema.define_relation_with_column_ids(context.schema.relation(rel).unwrap().clone(),vec![sid(base+15+i as u64)]).unwrap();}
    let input=|field|Expr::ProductField{input:Box::new(Expr::Input),field};
    let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![
        kernel_transport::MigrationFieldRewrite{source_fields:vec![refs],target_field:renamed,transform:ExactQuery::new(input(refs))},
        kernel_transport::MigrationFieldRewrite{source_fields:vec![flag,refs],target_field:conditional,transform:ExactQuery::new(Expr::If{condition:Box::new(input(flag)),when_true:Box::new(Expr::TypedConst{value:seq(victim),ty:ref_type.clone()}),when_false:Box::new(input(refs))})},
    ],vec![
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:left,transform:RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(left)),column:0,value:Value::I64(7),equivalence:eq}}),
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:right,transform:RelExpr::Union{left:Box::new(RelExpr::Scan(right)),right:Box::new(RelExpr::Scan(right))}}),
    ]);
    assert!(!program.verify(&context,&registry).unwrap().preserves_field_coordinates1119());
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+17)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+18)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let join=|a,b|RelExpr::JoinEq{left:Box::new(a),right:Box::new(b),left_column:0,right_column:0,equivalence:eq};let materialization=kernel_types::MaterializationId::new(u128::from(base+19));
    let specs=[RuntimeMaterializationSpec{id:materialization,query:RelExpr::Group{input:Box::new(join(join(RelExpr::Scan(left),RelExpr::Scan(right)),RelExpr::Scan(right))),group_columns:vec![],group_equivalences:vec![],aggregate:AggregateSpec::Count{result_equivalence:eq}}}];
    let mut state=kernel_model::DatabaseState::default();let owners=(0..population).map(|i|EntityId::new(entity.raw()+i as u128*10000)).collect::<Vec<_>>();
    for &e in &owners{state.lifecycle.entities.insert(e);state.lifecycle.roots.insert(e);state.model.carriers.entry(owner_actual).or_default().insert(e);state.model.fields.insert((flag,e),Value::Bool(e==entity));state.model.fields.insert((refs,e),seq(stable));}
    for e in [stable,victim]{state.lifecycle.entities.insert(e);state.lifecycle.roots.insert(e);for k in [ref_kind,sub_kind]{state.model.carriers.entry(k).or_default().insert(e);}}
    let row=|n|vec![Value::I64(n)];let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for rel in [left,right]{let rows=vec![row(7),row(8)];state.model.relations.insert(rel,rows.clone());physical.install(rel,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(rel,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,state).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let dir=durable_test_dir(&format!("ingress-i0003-{mode}-{staged}-{baseline}-{bootstrap}-{population}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();let initial=native.snapshot().unwrap();
    if inherited_baseline {
        let mut captures=0;
        let result=native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+40)),&context,&program,&complement,10,staged,|_,candidate|{
            captures+=1;let view=candidate.target.rowless_revision().non_relation_view();
            assert_eq!(view.fields.get(&(flag,entity)),Some(&Value::Bool(true)));
            assert!(view.fields.get(&(renamed,entity)).is_none() && view.fields.get(&(conditional,entity)).is_none());
        });
        result.unwrap();assert_eq!(captures,1);
        let head=native.snapshot().unwrap();assert!(head.rowless_revision().non_relation_view().fields.get(&(renamed,entity)).is_none());
        drop(head);drop(initial);drop(native);let cold=cont1115_bootstrap_open(&file,mode);assert!(cold.snapshot().unwrap().rowless_revision().non_relation_view().fields.get(&(renamed,entity)).is_none());drop(cold);
        if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
        println!("I0010 BASELINE inherited fields silently dropped");return;
    }
    let verify=|bundle:&RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,step:usize,migrated:bool|{
        let sem=bundle.rowless_revision();let view=sem.non_relation_view();let fresh=(1..=5).contains(&step);let active=matches!(step,0|1|4);
        assert_eq!(view.lifecycle.entities.len(),owners.len()+1+usize::from(step<5)+2*usize::from(fresh));
        assert_eq!(sem.dense_type_extents().contains(victim,ref_kind),step<5);assert_eq!(sem.dense_type_extents().contains(victim,sub_kind),matches!(step,0|1|3|4));
        assert_eq!(sem.dense_type_extents().contains(fresh_ref,sub_kind),fresh);assert_eq!(sem.dense_type_extents().contains(fresh_owner,owner_kind),fresh);
        assert_eq!(view.lifecycle.keeps_alive.get(&entity).is_some_and(|s|s.contains(&fresh_owner)),fresh);assert_eq!(view.lifecycle.keeps_alive.get(&fresh_owner).is_some_and(|s|s.contains(&fresh_ref)),fresh);
        let mut expected=BTreeMap::new();for e in owners.iter().copied().chain(fresh.then_some(fresh_owner)){let yes=e==entity&&active;let v=seq(if e==fresh_owner{fresh_ref}else{stable});expected.insert((flag,e),Value::Bool(yes));if migrated{expected.insert((renamed,e),v.clone());expected.insert((conditional,e),if yes{seq(victim)}else{v});}else{expected.insert((refs,e),v);}}
        assert_eq!(view.fields.iter().map(|(k,v)|(*k,v.clone())).collect::<BTreeMap<_,_>>(),expected);
        let mut l=if migrated{vec![row(7)]}else{vec![row(7),row(8)]};if step>=1{l.push(row(7));}let r=if migrated{vec![row(7),row(8),row(7),row(8)]}else{vec![row(7),row(8)]};
        for (rel,rows) in [(left,&l),(right,&r)]{let actual=bundle.physical_direct_root().relation(rel).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>();assert_eq!(&actual,rows);}
        let count=l.iter().map(|x|r.iter().filter(|y|*y==x).count().pow(2)).sum::<usize>() as i64;assert_eq!(bundle.materialization(materialization).unwrap().output_value(if migrated{&target}else{&context},&registry).unwrap().rows(),&[row(count)]);assert!(bundle.violation_state().is_zero());
        let reader=PinnedDirectRelationRead::bind(bundle.physical_direct_root(),bundle.revision_id()).unwrap();let rebuilt=kernel_revision::RowlessRevisionCandidate::build_checkpoint_from_admitted_source(sem.id(),sem.semantic_context(),&registry,sem.clone_non_relation_state(),&reader).unwrap();
        for e in owners.iter().copied().chain([stable,victim,fresh_owner,fresh_ref]){for k in [owner_kind,ref_kind,sub_kind]{assert_eq!(sem.dense_type_extents().contains(e,k),rebuilt.dense_type_extents().contains(e,k));}}
        let actual_ids=sem.dense_entity_ids();let expected_ids=rebuilt.dense_entity_ids();
        assert!(!sem.live_ref_sensitivity().has_unresolved_targets());assert!(!rebuilt.live_ref_sensitivity().has_unresolved_targets());
        for e in owners.iter().copied().chain([stable,victim,fresh_owner,fresh_ref]){
            assert_eq!(actual_ids.local(e).and_then(|id|sem.live_ref_sensitivity().consumers(id)),expected_ids.local(e).and_then(|id|rebuilt.live_ref_sensitivity().consumers(id)),"reverse consumers for entity {e:?}, step {step}, migrated {migrated}");
        }
        assert!(kernel_validation::dynamic_violation_measure_from_source(rebuilt.semantic_context(),&registry,rebuilt.non_relation_view().fields,rebuilt.dense_type_extents(),&reader,rebuilt.model_rule_witnesses()).unwrap().is_zero());
    };
    let commit=|step:usize|{
        let head=native.snapshot().unwrap();let source_revision=head.revision_id();let before=native.test_lease_remaining1098().expect("positive transformed lease");let mut next=head.rowless_revision().clone_non_relation_state();
        match step{
            1=>{let s=next.non_relation_mut();for e in [fresh_owner,fresh_ref]{s.lifecycle.entities.insert(e);}s.lifecycle.insert_keeps_alive(entity,fresh_owner);s.lifecycle.insert_keeps_alive(fresh_owner,fresh_ref);s.carriers.get_mut(&owner_actual).unwrap().insert(fresh_owner);for k in [ref_kind,sub_kind]{s.carriers.get_mut(&k).unwrap().insert(fresh_ref);}s.fields.insert((flag,fresh_owner),Value::Bool(false));s.fields.insert((refs,fresh_owner),seq(fresh_ref));},
            2=>{let s=next.non_relation_mut();s.carriers.get_mut(&sub_kind).unwrap().remove(&victim);s.fields.insert((flag,entity),Value::Bool(false));},
            3=>{next.non_relation_mut().carriers.get_mut(&sub_kind).unwrap().insert(victim);},
            4=>{next.non_relation_mut().fields.insert((flag,entity),Value::Bool(true));},
            5=>{let s=next.non_relation_mut();s.lifecycle.entities.remove(&victim);s.lifecycle.roots.remove(&victim);for k in [ref_kind,sub_kind]{s.carriers.get_mut(&k).unwrap().remove(&victim);}s.fields.insert((flag,entity),Value::Bool(false));},
            6=>{let s=next.non_relation_mut();s.lifecycle.remove_keeps_alive(entity,fresh_owner);s.lifecycle.remove_keeps_alive(fresh_owner,fresh_ref);for e in [fresh_owner,fresh_ref]{s.lifecycle.entities.remove(&e);}s.carriers.get_mut(&owner_actual).unwrap().remove(&fresh_owner);for k in [ref_kind,sub_kind]{s.carriers.get_mut(&k).unwrap().remove(&fresh_ref);}s.fields.remove(&(flag,fresh_owner));s.fields.remove(&(refs,fresh_owner));},_=>unreachable!(),
        }
        let delta=DurableModelDelta::between_nonrelation(head.rowless_revision().non_relation_view(),next.view());let relation_delta=RelationDelta{inserted:vec![row(7)],removed:vec![],result_type:RelExpr::Scan(left).typecheck(&context,&registry).unwrap()};
        let edits=[RevisionRelationMutation{relation:left,delta:&relation_delta,object_field_writes:&[],authorization:kernel_durability::DurableRelationAuthorization::default()}];let req=crate::RowlessMixedRevisionTransitionRequest465{source_revision,source_semantic_revision:context.revision(),target_revision:RevisionId::new(source_revision.raw()+1),mutations:if step==1{&edits}else{&[]},model_delta:&delta,client_guard_digest:None,guard_observation:None,relational_observations:&[],source_handle_transport:None};let tx=ClientTransactionId::new(u128::from(base+30+step as u64));
        if matches!(step,2|5){let mut invalid=next.clone();invalid.non_relation_mut().fields.insert((flag,entity),Value::Bool(true));let bad=DurableModelDelta::between_nonrelation(head.rowless_revision().non_relation_view(),invalid.view());let bad_req=crate::RowlessMixedRevisionTransitionRequest465{model_delta:&bad,..req};let error=native.commit_mixed_revision_source_issued465(tx,&bad_req).unwrap_err();assert!(matches!(error,DurableRuntimeCommitError::PrepareDurability(DurabilityError::Protocol{reason:"migration field target incompatible with verified transport",..})),"unexpected target-loss rejection {error:?}");assert_eq!(native.snapshot().unwrap().revision_id(),source_revision);assert_eq!(native.test_lease_remaining1098(),Some(before));println!("I0003 target-only literal loss rejected: step={step}");}
        assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&req).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
        if baseline{assert!(native.test_lease_remaining1098().is_none(),"I0002 unexpectedly retained live-ref membership lease");return;}
        let after=native.test_lease_remaining1098().expect("lease must survive live-ref lifecycle");assert_eq!(after.0,before.0-1);assert!(after.1<before.1&&after.2<before.2&&after.3<before.3);
        assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&req).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(native.test_lease_remaining1098(),Some(after));let new=native.snapshot().unwrap();verify(new.root(),step,false);if step!=1{assert_eq!(new.physical_direct_root().relation(left).unwrap().revision(),head.physical_direct_root().relation(left).unwrap().revision());}
        println!("I0003 mode={mode} staged={staged} step={step} coords={} bytes={} work={}",before.1-after.1,before.2-after.2,before.3-after.3);
    };
    let tx=ClientTransactionId::new(u128::from(base+40));let mut attempts=0;
    if bootstrap{native.test_migrate_schema_progress1107(tx,&context,&program,&complement,||{assert!(!native.test_nonlinear_lease1107().unwrap().2);commit(1);commit(2);},|attempt,candidate|{attempts+=1;verify(&candidate.target,if attempt==0{0}else{2},true);}).unwrap();}
    else{let outcome=native.test_migrate_schema_progress_mode1115(tx,&context,&program,&complement,10,staged,|attempt,candidate|{attempts+=1;verify(&candidate.target,attempt,true);assert!(native.test_nonlinear_lease1107().unwrap().2);if attempt<if baseline{1}else{6}{commit(attempt+1);}});
        if baseline{assert!(matches!(outcome,Err(DurableRuntimeCommitError::PrepareDurability(DurabilityError::Protocol{reason:"private migration revoked before synchronized target prefix",..}))),"unexpected baseline outcome {outcome:?}");assert_eq!(attempts,1);verify(native.snapshot().unwrap().root(),1,false);drop(initial);drop(native);let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),1,false);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}println!("I0003 BASELINE NEGATIVE: source COMMIT accepted, Building lease revoked, old schema cold recovery PASS");return;}outcome.unwrap();}
    let final_step=if baseline{1}else if bootstrap{2}else{6};assert_eq!(attempts,if bootstrap{2}else{final_step+1});verify(native.snapshot().unwrap().root(),final_step,true);verify(initial.root(),0,false);drop(initial);drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),final_step,true);
    if !baseline{match cold.checkpoint_rowless458(){Ok(_)=>{cold.compact_obsolete_generations_rowless456().unwrap();println!("I0003 checkpoint/compaction PASS");},Err(DurableRuntimeCheckpointError::Durability(DurabilityError::Protocol{reason:"Query historical source is not a pure eligible native forward migration",..}))=>println!("I0003 checkpoint/compaction BLOCKED H combined field + Query archive"),Err(other)=>panic!("unexpected checkpoint failure {other:?}")}}
    drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),final_step,true);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("I0003 mode={mode} staged={staged} bootstrap={bootstrap} baseline={baseline} PASS");
}
#[test]
#[ignore = "run against I0002 production to reproduce Building lease revocation"]
fn ingress_i0003_baseline_negative(){ingress_i0003_live_ref_case(0,false,true,false,8);}
#[test]
fn ingress_i0003_live_reference_rolling_lease(){for mode in 0..3{for staged in [false,true]{ingress_i0003_live_ref_case(mode,staged,false,false,8);}}}
#[test]
fn ingress_i0003_live_reference_bootstrap(){for mode in 0..3{ingress_i0003_live_ref_case(mode,false,false,true,8);}}
#[test]
fn ingress_i0003_live_reference_profile(){ingress_i0003_live_ref_case(0,true,false,false,256);}
