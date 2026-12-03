fn ingress_i0007_capability_case(mode: u64, staged: bool, baseline: bool, query_rewrite: bool, population: usize, inherited_rule: bool) {
    use kernel_schema::{CapabilityDef, RuleValueExpr, SemanticRuleExpr};
    let base = 2_108_000 + mode * 100 + u64::from(staged) * 10 + u64::from(query_rewrite) * 1000;
    let (mut context, registry, left, right, eq) = two_relation_context();
    let (kind, subtype, capability, required) = (sid(base+1),sid(base+2),sid(base+3),sid(base+4));
    let entity = EntityId::new(u128::from(base+5));
    let (aux, renamed, witness) = (sid(base+6), sid(base+7), sid(base+8));
    let ty = TypeExpr::Scalar(ScalarType::I64);
    let cap = CapabilityDef { id: capability, required_fields: BTreeMap::from([(required,ty.clone())]) };
    let field = FieldDef { id: required, owner: capability, value: ty.clone() };
    let rule = SemanticRuleExpr::I64Range { value: RuleValueExpr::Field(required), min: Some(1), max: Some(100) };
    let define = |schema: &mut Schema| {
        schema.define_capability(cap.clone()).unwrap();
        schema.include(subtype,kind).unwrap(); schema.include(subtype,capability).unwrap();
        schema.define_field(field.clone()).unwrap(); schema.add_entity_rule(capability,rule.clone()).unwrap();
    };
    define(&mut context.schema);
    context.schema.define_field(FieldDef { id: aux, owner: subtype, value: ty.clone() }).unwrap();
    context.schema.define_field(FieldDef { id: witness, owner: subtype, value: ty.clone() }).unwrap();
    let mut target = context.clone();
    target.schema = Schema::new(SchemaRevisionId::new(base+1)); define(&mut target.schema);
    target.schema.define_field(FieldDef { id: renamed, owner: subtype, value: ty.clone() }).unwrap();
    target.schema.define_field(FieldDef { id: witness, owner: subtype, value: ty.clone() }).unwrap();
    target.schema.add_entity_rule(subtype, SemanticRuleExpr::Equivalent { left: RuleValueExpr::Field(renamed), right: RuleValueExpr::Field(if inherited_rule {required} else {witness}), equivalence: eq }).unwrap();
    for (i,rel) in [left,right].into_iter().enumerate() {
        let columns = if query_rewrite { vec![sid(base+10+i as u64)] } else { context.schema.relation_column_ids(rel).unwrap().to_vec() };
        target.schema.define_relation_with_column_ids(context.schema.relation(rel).unwrap().clone(),columns).unwrap();
    }
    let rewrites = if query_rewrite { vec![
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite { target_relation:left, transform:RelExpr::FilterEqConst {input:Box::new(RelExpr::Scan(left)),column:0,value:Value::I64(7),equivalence:eq} }),
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite { target_relation:right, transform:RelExpr::Union {left:Box::new(RelExpr::Scan(right)),right:Box::new(RelExpr::Scan(right))} }),
    ] } else { vec![] };
    let program = kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![kernel_transport::MigrationFieldRewrite { source_fields: vec![aux], target_field: renamed, transform: kernel_query::ExactQuery::new(kernel_query::Expr::ProductField { input: Box::new(kernel_query::Expr::Input), field: aux }) }],rewrites);
    assert!(!program.verify(&context,&registry).unwrap().preserves_field_coordinates1119());
    let complement = DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+12)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+13)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let row = |n| vec![Value::I64(n)];
    let join = |a,b| RelExpr::JoinEq{left:Box::new(a),right:Box::new(b),left_column:0,right_column:0,equivalence:eq};
    let mat = kernel_types::MaterializationId::new(u128::from(base+14));
    let specs = [RuntimeMaterializationSpec{id:mat,query:RelExpr::Group{input:Box::new(join(join(RelExpr::Scan(left),RelExpr::Scan(right)),RelExpr::Scan(right))),group_columns:vec![],group_equivalences:vec![],aggregate:AggregateSpec::Count{result_equivalence:eq}}}];
    let mut state=kernel_model::DatabaseState::default();
    let owners=(0..population).map(|i|EntityId::new(entity.raw()+i as u128*10_000)).collect::<Vec<_>>();
    for &e in &owners {
        state.lifecycle.entities.insert(e);state.lifecycle.roots.insert(e);
        state.model.carriers.entry(kind).or_default().insert(e);
        if e!=entity {state.model.carriers.entry(subtype).or_default().insert(e);state.model.fields.insert((required,e),Value::I64(10));state.model.fields.insert((aux,e),Value::I64(10));state.model.fields.insert((witness,e),Value::I64(10));}
    }
    let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for rel in [left,right] {let rows=vec![row(7),row(8)];state.model.relations.insert(rel,rows.clone());physical.install(rel,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(rel,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,state).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let dir=durable_test_dir(&format!("ingress-i0007-cap-{mode}-{staged}-{baseline}-{query_rewrite}-{population}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();let initial=native.snapshot().unwrap();
    let verify=|bundle:&RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,step:usize,migrated:bool| {
        let sem=bundle.rowless_revision();let view=sem.non_relation_view();let active=matches!(step,1|2|4);
        assert_eq!(view.lifecycle.entities.len(),population);assert_eq!(view.lifecycle.roots.len(),population);
        assert_eq!(view.carriers[&subtype].contains(&entity),active);assert!(view.carriers[&kind].contains(&entity));
        assert_eq!(sem.dense_type_extents().contains(entity,capability),active);
        let expected=if step==1{Some(20)}else if step==2{Some(30)}else if step==4{Some(40)}else{None};
        assert_eq!(view.fields.get(&(required,entity)),expected.map(Value::I64).as_ref());
        assert_eq!(view.fields.get(&(witness,entity)),expected.map(Value::I64).as_ref());
        assert_eq!(view.fields.get(&(if migrated {renamed} else {aux},entity)),expected.map(Value::I64).as_ref());
        for &owner in &owners[1..] {assert!(sem.dense_type_extents().contains(owner,capability));assert_eq!(view.fields.get(&(required,owner)),Some(&Value::I64(10)));assert_eq!(view.fields.get(&(if migrated{renamed}else{aux},owner)),Some(&Value::I64(10)));}
        let mut l=if migrated&&query_rewrite{vec![row(7)]}else{vec![row(7),row(8)]};if step>=2{l.push(row(7));}if step>=4{l.push(row(7));}
        let r=if migrated&&query_rewrite{vec![row(7),row(8),row(7),row(8)]}else{vec![row(7),row(8)]};
        for (rel,rows) in [(left,&l),(right,&r)] {assert_eq!(bundle.physical_direct_root().relation(rel).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),*rows);}
        let count=l.iter().map(|x|r.iter().filter(|y|*y==x).count().pow(2)).sum::<usize>() as i64;
        assert_eq!(bundle.materialization(mat).unwrap().output_value(if migrated{&target}else{&context},&registry).unwrap().rows(),&[row(count)]);
        assert!(bundle.violation_state().is_zero());
        cont1089_verify_semantic_oracle(bundle,&registry);
    };
    let commit=|step:usize| {
        let head=native.snapshot().unwrap();let rev=head.revision_id();
        assert_eq!(native.test_lease_building_i0005(),Some(!staged && step==1));let before=native.test_lease_remaining1098().expect("positive capability lease");let mut next=head.rowless_revision().clone_non_relation_state();
        match step {
            1|4=>{next.non_relation_mut().carriers.get_mut(&subtype).unwrap().insert(entity);next.non_relation_mut().fields.insert((required,entity),Value::I64(if step==1{20}else{40}));},
            2=>{next.non_relation_mut().fields.insert((required,entity),Value::I64(30));},
            3=>{next.non_relation_mut().carriers.get_mut(&subtype).unwrap().remove(&entity);next.non_relation_mut().fields.remove(&(required,entity));},_=>unreachable!(),
        }
        match step { 1|4 => {next.non_relation_mut().fields.insert((aux,entity),Value::I64(if step==1{20}else{40}));}, 2=>{next.non_relation_mut().fields.insert((aux,entity),Value::I64(30));},3=>{next.non_relation_mut().fields.remove(&(aux,entity));},_=>unreachable!() }
        match step { 1|4 => {next.non_relation_mut().fields.insert((witness,entity),Value::I64(if step==1{20}else{40}));}, 2=>{next.non_relation_mut().fields.insert((witness,entity),Value::I64(30));},3=>{next.non_relation_mut().fields.remove(&(witness,entity));},_=>unreachable!() }
        let delta=DurableModelDelta::between_nonrelation(head.rowless_revision().non_relation_view(),next.view());
        let relation_delta=RelationDelta{inserted:vec![row(7)],removed:vec![],result_type:RelExpr::Scan(left).typecheck(&context,&registry).unwrap()};
        let edits=[RevisionRelationMutation{relation:left,delta:&relation_delta,object_field_writes:&[],authorization:kernel_durability::DurableRelationAuthorization::default()}];
        let req=crate::RowlessMixedRevisionTransitionRequest465{source_revision:rev,source_semantic_revision:context.revision(),target_revision:RevisionId::new(rev.raw()+1),mutations:if matches!(step,2|4){&edits}else{&[]},model_delta:&delta,client_guard_digest:None,guard_observation:None,relational_observations:&[],source_handle_transport:None};
        let tx=ClientTransactionId::new(u128::from(base+20+step as u64));
        if matches!(step,1|2|4) {
            for missing in [true,false] {
                let mut bad=next.clone(); if missing {bad.non_relation_mut().fields.remove(&(required,entity));} else {bad.non_relation_mut().fields.insert((required,entity),Value::I64(101));}
                let bad=DurableModelDelta::between_nonrelation(head.rowless_revision().non_relation_view(),bad.view());
                let req=crate::RowlessMixedRevisionTransitionRequest465{model_delta:&bad,..req};
                assert!(native.commit_mixed_revision_source_issued465(tx,&req).is_err());assert_eq!(native.snapshot().unwrap().revision_id(),rev);assert_eq!(native.test_lease_remaining1098(),Some(before));
            }
        }
        if matches!(step,1|2|4) {
            // Source capability remains valid; only the target's cross-field equality fails.
            let mut bad=if step==2 {head.rowless_revision().clone_non_relation_state()} else {next.clone()};bad.non_relation_mut().fields.insert((aux,entity),Value::I64(99));
            let bad=DurableModelDelta::between_nonrelation(head.rowless_revision().non_relation_view(),bad.view());
            let req=crate::RowlessMixedRevisionTransitionRequest465{model_delta:&bad,..req};
            let error=native.commit_mixed_revision_source_issued465(tx,&req).unwrap_err();
            assert!(format!("{error:?}").contains("migration field target incompatible"),"{error:?}");
            assert_eq!(native.snapshot().unwrap().revision_id(),rev);assert_eq!(native.test_lease_remaining1098(),Some(before));
            if step==2 && !inherited_rule {
                let mut missing=head.rowless_revision().clone_non_relation_state();missing.non_relation_mut().fields.remove(&(witness,entity));
                let missing=DurableModelDelta::between_nonrelation(head.rowless_revision().non_relation_view(),missing.view());
                let req=crate::RowlessMixedRevisionTransitionRequest465{model_delta:&missing,mutations:&[],..req};
                let error=native.commit_mixed_revision_source_issued465(tx,&req).unwrap_err();
                assert!(format!("{error:?}").contains("migration field target incompatible"),"{error:?}");
                assert_eq!(native.snapshot().unwrap().revision_id(),rev);assert_eq!(native.test_lease_remaining1098(),Some(before));
            }
        }
        assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&req).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
        let after=native.test_lease_remaining1098().expect("lease survives capability commit");assert_eq!(after.0,before.0-1);assert!(after.1<before.1&&after.2<before.2&&after.3<before.3);
        assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&req).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(native.test_lease_remaining1098(),Some(after));verify(native.snapshot().unwrap().root(),step,false);
        println!("I0007 capability mode={mode} staged={staged} step={step} coords={} bytes={} work={}",before.1-after.1,before.2-after.2,before.3-after.3);
    };
    let mut attempts=0;
    let migration = native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+40)),&context,&program,&complement,10,staged,|attempt,candidate|{
        attempts+=1; verify(&candidate.target,attempt,true);
        if baseline { assert!(native.test_lease_remaining1098().is_none(),"I0006 unexpectedly issued capability lease");return; }
        assert!(native.test_nonlinear_lease1107().unwrap().2);if attempt<4{commit(attempt+1);}
    });
    migration.unwrap();
    let final_step=if baseline{0}else{4};assert_eq!(attempts,final_step+1);verify(native.snapshot().unwrap().root(),final_step,true);verify(initial.root(),0,false);
    drop(initial);drop(native);let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),final_step,true);
    if !baseline {
        match cold.checkpoint_rowless458(){Ok(_)=>{cold.compact_obsolete_generations_rowless456().unwrap();println!("I0007 capability checkpoint/compaction PASS");},Err(error)=>{let msg=format!("{error:?}"); assert!(msg.contains("exact occurrence") || msg.contains("archival source") || msg.contains("historical"),"unexpected checkpoint failure {msg}");println!("I0007 capability checkpoint BLOCKED {error:?}");}}
    }
    drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),final_step,true);drop(cold);
    if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("I0007 capability mode={mode} staged={staged} query={query_rewrite} baseline={baseline} PASS");
}
#[test]
#[ignore="run on I0006 production to reproduce absent capability lease"]
fn ingress_i0007_capability_baseline_negative(){ingress_i0007_capability_case(0,false,true,true,8,false);}
#[test]
fn ingress_i0007_capability_rolling_lease(){for mode in 0..3{for staged in [false,true]{ingress_i0007_capability_case(mode,staged,false,true,8,false);}}}
#[test]
fn ingress_i0007_capability_identity_lease(){for mode in 0..3{for staged in [false,true]{ingress_i0007_capability_case(mode,staged,false,false,8,false);}}}
#[test]
fn ingress_i0007_capability_profile(){ingress_i0007_capability_case(0,true,false,true,4096,false);}


#[test]
fn cont1151_inherited_rule_codec_rolling_lease() {
    for mode in 0..3 { for staged in [false,true] { for query in [false,true] {
        ingress_i0007_capability_case(mode,staged,false,query,8,true);
    } } }
}

fn ingress_i0007_object_cascade_case(mode:u64, staged:bool, baseline:bool, reference_rewrite:bool, reference_literal:bool) {
    ingress_i0009_object_cascade_case_at(mode,staged,baseline,reference_rewrite,reference_literal,None,false);
}
fn ingress_i0009_object_cascade_case_at(mode:u64, staged:bool, baseline:bool, reference_rewrite:bool, reference_literal:bool, forced_file:Option<&std::path::Path>,seed_only:bool) {
    use kernel_schema::{ObjectDef, OwnedRelationshipDef, OrphanPolicyDef};
    let literal_lease=reference_literal && !baseline;
    let base=2_109_000+mode*100+u64::from(staged)*10;
    let (mut context,mut registry,left,right,eq)=two_relation_context();
    let kinds=[sid(base+1),sid(base+2),sid(base+3)];let objects=[sid(base+4),sid(base+5),sid(base+6)];
    let edges=[sid(base+7),sid(base+8)];let bag=sid(base+9);let fields=[sid(base+20),sid(base+21),sid(base+22)];
    let target_fields=[sid(base+53),sid(base+54),sid(base+55)];
    let (reference_source, reference_target)=(sid(base+56),sid(base+57));
    let ids=[sid(base+23),sid(base+24),sid(base+25)];let eqs=[sid(base+26),sid(base+27),sid(base+28)];
    let entities=std::array::from_fn::<_,2,_>(|chain|std::array::from_fn::<_,3,_>(|i|EntityId::new(u128::from(base+30+chain as u64*3+i as u64))));let fresh=EntityId::new(u128::from(base+36));
    for i in 0..3{let digest=registry.install_equivalence(EquivalenceModule::HistoricalEntityIdExact(kinds[i]));context.environment.pin_module(eqs[i],digest);}
    let define=|schema:&mut Schema, field_ids:[SemanticId;3]|{
        for i in 0..3{
            schema.define_field(FieldDef{id:field_ids[i],owner:kinds[i],value:TypeExpr::Scalar(ScalarType::I64)}).unwrap();
            schema.define_relation_with_column_ids(RelationDef{id:objects[i],columns:vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(kinds[i]))],semantics:RelationSemantics::Set{column_equivalences:vec![eqs[i]]}},vec![ids[i]]).unwrap();
            schema.define_object(ObjectDef{relation:objects[i],entity_type:kinds[i],identity_column:ids[i]}).unwrap();
        }
        for i in 0..2{
            schema.define_relation(RelationDef{id:edges[i],columns:vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(kinds[i])),TypeExpr::Scalar(ScalarType::HistoricalEntityId(kinds[i+1]))],semantics:RelationSemantics::Set{column_equivalences:vec![eqs[i],eqs[i+1]]}}).unwrap();
            schema.define_owned_relationship(OwnedRelationshipDef{relation:edges[i],target_relation:objects[i+1],target_column:sid(2),orphan_policy:OrphanPolicyDef::DeleteIfUnowned}).unwrap();
        }
        schema.define_relation(RelationDef{id:bag,columns:vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(kinds[1])),TypeExpr::Scalar(ScalarType::HistoricalEntityId(kinds[2]))],semantics:RelationSemantics::Bag{column_equivalences:vec![eqs[1],eqs[2]]}}).unwrap();
    };define(&mut context.schema,fields);
    if reference_rewrite {context.schema.define_field(FieldDef{id:reference_source,owner:kinds[2],value:TypeExpr::Scalar(ScalarType::HistoricalEntityId(kinds[1]))}).unwrap();}
    let mut target=context.clone();target.schema=Schema::new(SchemaRevisionId::new(base+1));define(&mut target.schema,target_fields);
    if reference_rewrite {target.schema.define_field(FieldDef{id:reference_target,owner:kinds[2],value:TypeExpr::Scalar(ScalarType::HistoricalEntityId(kinds[1]))}).unwrap();}
    for (i,r) in [left,right].into_iter().enumerate(){target.schema.define_relation_with_column_ids(context.schema.relation(r).unwrap().clone(),vec![sid(base+40+i as u64)]).unwrap();}
    let mut field_rewrites:Vec<_>=(0..3).map(|i| kernel_transport::MigrationFieldRewrite { source_fields: vec![fields[i]], target_field: target_fields[i], transform: kernel_query::ExactQuery::new(kernel_query::Expr::AddI64(Box::new(kernel_query::Expr::ProductField {input: Box::new(kernel_query::Expr::Input), field:fields[i]}), Box::new(kernel_query::Expr::Const(Value::I64(100)))) ) }).collect();
    if reference_rewrite {
        let (source_fields,transform)=if reference_literal {(vec![],kernel_query::Expr::Const(Value::HistoricalEntityId{entity_type:kinds[1],id:entities[0][1]}))}else{(vec![reference_source],kernel_query::Expr::ProductField{input:Box::new(kernel_query::Expr::Input),field:reference_source})};
        field_rewrites.push(kernel_transport::MigrationFieldRewrite{source_fields,target_field:reference_target,transform:kernel_query::ExactQuery::new(transform)});
    }
    let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),field_rewrites,vec![
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:left,transform:RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(left)),column:0,value:Value::I64(7),equivalence:eq}}),
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:right,transform:RelExpr::Union{left:Box::new(RelExpr::Scan(right)),right:Box::new(RelExpr::Scan(right))}}),
    ]);
    let transport=program.verify(&context,&registry).unwrap();
    assert!(!transport.preserves_field_coordinates1119());
    assert_eq!(transport.preserves_cascade_field_reference_origin_i0007(),!reference_literal);
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+42)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+43)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let historical=|i:usize,e|Value::HistoricalEntityId{entity_type:kinds[i],id:e};
    let object_row=|i:usize,chain:usize|vec![historical(i,entities[chain][i])];
    let edge_row=|i:usize,chain:usize|vec![historical(i,entities[chain][i]),historical(i+1,entities[chain][i+1])];
    let bag_row=|chain:usize|vec![historical(1,entities[chain][1]),historical(2,entities[chain][2])];
    let rows_i64=|v|vec![Value::I64(v)];
    let mat=kernel_types::MaterializationId::new(u128::from(base+44));
    let join=|a,b|RelExpr::JoinEq{left:Box::new(a),right:Box::new(b),left_column:0,right_column:0,equivalence:eq};
    let specs=[RuntimeMaterializationSpec{id:mat,query:RelExpr::Group{input:Box::new(join(join(RelExpr::Scan(left),RelExpr::Scan(right)),RelExpr::Scan(right))),group_columns:vec![],group_equivalences:vec![],aggregate:AggregateSpec::Count{result_equivalence:eq}}}];
    let mut state=kernel_model::DatabaseState::default();
    for i in 0..3{for chain in 0..2{let entity=entities[chain][i];state.lifecycle.entities.insert(entity);state.lifecycle.roots.insert(entity);state.model.carriers.entry(kinds[i]).or_default().insert(entity);state.model.fields.insert((fields[i],entity),Value::I64(10+i as i64));}state.model.relations.insert(objects[i],(0..2).map(|c|object_row(i,c)).collect());}
    if reference_rewrite {for chain in 0..2 {state.model.fields.insert((reference_source,entities[chain][2]),historical(1,entities[chain][1]));}}
    for i in 0..2{state.model.relations.insert(edges[i],(0..2).map(|c|edge_row(i,c)).collect());}
    state.model.relations.insert(bag,vec![bag_row(0),bag_row(0),bag_row(1),bag_row(1)]);
    for r in [left,right]{state.model.relations.insert(r,vec![rows_i64(7),rows_i64(8)]);}
    let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (&rel,rows) in &state.model.relations{physical.install(rel,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows.iter().cloned().collect())).unwrap();layouts.insert(rel,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,state).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let dir=durable_test_dir(&format!("ingress-i0007-object-{mode}-{staged}-{baseline}-{reference_rewrite}-{reference_literal}"));let file=forced_file.map(std::path::Path::to_path_buf).unwrap_or_else(||if mode==0{dir.clone()}else{dir.with_extension("cfmd")}); let crash_probe=forced_file.is_some()&&!seed_only;
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let native=if crash_probe {cont1115_bootstrap_open(&file,mode)} else {let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();full.into_rowless_authority().unwrap()}; if seed_only {return;} let initial=native.snapshot().unwrap();
    let check=|bundle:&RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,step:usize,migrated:bool|{
        let sem=bundle.rowless_revision();let view=sem.non_relation_view();let live=|chain|if literal_lease {if chain==0{step<2}else{step<1}}else if chain==0{step<2}else{step<4};let mut expected_fields=BTreeMap::new();
        let mut n=0;for i in 0..3{for chain in 0..2{let e=entities[chain][i];let exists=i==0||live(chain);n+=usize::from(exists);assert_eq!(view.lifecycle.entities.contains(&e),exists);assert_eq!(sem.dense_type_extents().contains(e,kinds[i]),exists);if exists{expected_fields.insert((if migrated {target_fields[i]} else {fields[i]},e),Value::I64(10+i as i64+if migrated{100}else{0}));}}}
        if !literal_lease && step>=1{n+=1;expected_fields.insert((if migrated {target_fields[0]} else {fields[0]},fresh),Value::I64((if step>=3{33}else{17})+if migrated{100}else{0}));assert!(sem.dense_type_extents().contains(fresh,kinds[0]));}
        if reference_rewrite {for chain in 0..2 {if live(chain){expected_fields.insert((if migrated{reference_target}else{reference_source},entities[chain][2]),historical(1,entities[if migrated&&reference_literal{0}else{chain}][1]));}}}
        assert_eq!(view.lifecycle.entities.len(),n);assert_eq!(view.fields.iter().map(|(k,v)|(*k,v.clone())).collect::<BTreeMap<_,_>>(),expected_fields);
        let rows=|rel|bundle.physical_direct_root().relation(rel).unwrap().ordered().unwrap();
        for i in 0..3{let mut expected=(0..2).filter(|&c|i==0||live(c)).map(|c|object_row(i,c)).collect::<Vec<_>>();if i==0&&!literal_lease&&step>=1{expected.push(vec![historical(0,fresh)]);}assert_eq!(rows(objects[i]).into_iter().map(|(_,r)|r).collect::<Vec<_>>(),expected);}
        for i in 0..2{let expected=(0..2).filter(|&c|live(c)).map(|c|edge_row(i,c)).collect::<Vec<_>>();assert_eq!(rows(edges[i]).into_iter().map(|(_,r)|r).collect::<Vec<_>>(),expected);}
        let expected=(0..2).filter(|&c|live(c)).flat_map(|c|vec![bag_row(c),bag_row(c)]).collect::<Vec<_>>();
        assert_eq!(rows(bag).into_iter().map(|(_,r)|r).collect::<Vec<_>>(),expected);
        assert_eq!(bundle.materialization(mat).unwrap().output_value(if migrated{&target}else{&context},&registry).unwrap().rows(),&[rows_i64(if migrated{4}else{2})]);
        let l=if migrated{vec![rows_i64(7)]}else{vec![rows_i64(7),rows_i64(8)]};let r=if migrated{vec![rows_i64(7),rows_i64(8),rows_i64(7),rows_i64(8)]}else{vec![rows_i64(7),rows_i64(8)]};assert_eq!(rows(left).into_iter().map(|(_,r)|r).collect::<Vec<_>>(),l);assert_eq!(rows(right).into_iter().map(|(_,r)|r).collect::<Vec<_>>(),r);
        for rel in objects.into_iter().chain(edges).chain([bag]){let original=initial.physical_direct_root().relation(rel).unwrap().ordered().unwrap();let now=rows(rel);for (h,row) in original{if let Some((actual,_))=now.iter().find(|(_,r)|*r==row){if rel!=bag{assert_eq!(*actual,h);}}}}
        assert!(bundle.violation_state().is_zero());let reader=PinnedDirectRelationRead::bind(bundle.physical_direct_root(),bundle.revision_id()).unwrap();let rebuilt=kernel_revision::RowlessRevisionCandidate::build_checkpoint_from_admitted_source(sem.id(),sem.semantic_context(),&registry,sem.clone_non_relation_state(),&reader).unwrap();assert!(sem.dense_type_extents().equivalent_memberships1052(rebuilt.dense_type_extents()));assert!(kernel_validation::dynamic_violation_measure_from_source(rebuilt.semantic_context(),&registry,rebuilt.non_relation_view().fields,rebuilt.dense_type_extents(),&reader,rebuilt.model_rule_witnesses()).unwrap().is_zero());
    };
    let commit=|step:usize|{
        let head=native.snapshot().unwrap();let rev=head.revision_id();assert_eq!(native.test_lease_building_i0005(),Some(!staged && step==1));let before=native.test_lease_remaining1098().expect("positive object lease");let tx=ClientTransactionId::new(u128::from(base+50+step as u64));
        if literal_lease || matches!(step,2|4){
            if literal_lease && step==1 && !crash_probe {
                let forbidden=RelationDelta{inserted:vec![],removed:vec![edge_row(0,0)],result_type:RelExpr::Scan(edges[0]).typecheck(&context,&registry).unwrap()};
                let forbidden_edits=[RevisionRelationMutation{relation:edges[0],delta:&forbidden,authorization:kernel_durability::DurableRelationAuthorization{relation_write:true,..Default::default()},object_field_writes:&[]}];
                let err=native.commit_current_schema_cascade_intent455(ClientTransactionId::new(u128::from(base+75)),rev,context.revision(),&forbidden_edits,&DurableModelDelta::default()).unwrap_err();
                assert!(format!("{err:?}").contains("migration field target incompatible"),"{err:?}");
                assert_eq!(native.snapshot().unwrap().revision_id(),rev);
                assert_eq!(native.test_lease_remaining1098(),Some(before));
                check(native.snapshot().unwrap().root(),0,false);
                println!("I0008 target-only surviving reference rejected mode={mode} staged={staged}");
            }
            let chain=if literal_lease {usize::from(step==1)}else{usize::from(step==4)};let delta=RelationDelta{inserted:vec![],removed:vec![edge_row(0,chain)],result_type:RelExpr::Scan(edges[0]).typecheck(&context,&registry).unwrap()};let empty=DurableModelDelta::default();
            let bad=[RevisionRelationMutation{relation:edges[0],delta:&delta,authorization:Default::default(),object_field_writes:&[]}];assert!(native.commit_current_schema_cascade_intent455(tx,rev,context.revision(),&bad,&empty).is_err());assert_eq!(native.test_lease_remaining1098(),Some(before));
            let edits=[RevisionRelationMutation{authorization:kernel_durability::DurableRelationAuthorization{relation_write:true,..Default::default()},..bad[0]}];
            assert!(matches!(native.commit_current_schema_cascade_intent455(tx,rev,context.revision(),&edits,&empty).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
            let after=native.test_lease_remaining1098().expect("cascade lease survives");assert_eq!(after.0,before.0-1);assert!(after.1+10<before.1);assert!(matches!(native.commit_current_schema_cascade_intent455(tx,rev,context.revision(),&edits,&empty).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(native.test_lease_remaining1098(),Some(after));
        }else{
            let mut next=head.rowless_revision().clone_non_relation_state();let s=next.non_relation_mut();if step==1{s.lifecycle.entities.insert(fresh);s.lifecycle.roots.insert(fresh);s.carriers.get_mut(&kinds[0]).unwrap().insert(fresh);}s.fields.insert((fields[0],fresh),Value::I64(if step==1{17}else{33}));
            let delta=DurableModelDelta::between_nonrelation(head.rowless_revision().non_relation_view(),next.view());let born=RelationDelta{inserted:vec![vec![historical(0,fresh)]],removed:vec![],result_type:RelExpr::Scan(objects[0]).typecheck(&context,&registry).unwrap()};let edits=[RevisionRelationMutation{relation:objects[0],delta:&born,authorization:kernel_durability::DurableRelationAuthorization{relation_write:true,object_create:true,..Default::default()},object_field_writes:&[]}];
            let req=crate::RowlessMixedRevisionTransitionRequest465{source_revision:rev,source_semantic_revision:context.revision(),target_revision:RevisionId::new(rev.raw()+1),mutations:if step==1{&edits}else{&[]},model_delta:&delta,client_guard_digest:None,guard_observation:None,relational_observations:&[],source_handle_transport:None};
            assert!(matches!(native.commit_source_issued_object540(tx,&req,&head).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
            let after=native.test_lease_remaining1098().expect("object lease survives");assert_eq!(after.0,before.0-1);assert!(matches!(native.commit_source_issued_object540(tx,&req,&head).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(native.test_lease_remaining1098(),Some(after));
        }
        let after=native.test_lease_remaining1098().unwrap();println!("I0007 object mode={mode} staged={staged} step={step} coords={} bytes={} work={}",before.1-after.1,before.2-after.2,before.3-after.3);check(native.snapshot().unwrap().root(),step,false);
    };
    let steps=if literal_lease{2}else{4};
    let mut attempts=0;native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+60)),&context,&program,&complement,10,staged,|attempt,candidate|{attempts+=1;check(&candidate.target,attempt,true);if baseline{assert!(native.test_lease_remaining1098().is_none());return;}assert!(native.test_nonlinear_lease1107().unwrap().2);if attempt<steps{commit(attempt+1);}}).unwrap();
    let step=if baseline{0}else{steps};assert_eq!(attempts,step+1);check(native.snapshot().unwrap().root(),step,true);check(initial.root(),0,false);drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);check(cold.snapshot().unwrap().root(),step,true);
    if !baseline{match cold.checkpoint_rowless458(){Ok(_)=>{cold.compact_obsolete_generations_rowless456().unwrap();println!("I0007 object checkpoint/compaction PASS");},Err(e)=>{let msg=format!("{e:?}");assert!(msg.contains("exact occurrence")||msg.contains("archival source")||msg.contains("historical"),"unexpected checkpoint {msg}");println!("I0007 object checkpoint BLOCKED {e:?}")}};}
    drop(cold);let cold=cont1115_bootstrap_open(&file,mode);check(cold.snapshot().unwrap().root(),step,true);drop(cold);drop(initial);if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}println!("I0007 object mode={mode} staged={staged} baseline={baseline} PASS");
}
#[test]
#[ignore="run on I0006 production to reproduce absent object lease"]
fn ingress_i0007_object_baseline_negative(){ingress_i0007_object_cascade_case(0,false,true,false,false);}
#[test]
fn ingress_i0007_object_cascade_rolling_lease(){for mode in 0..3{for staged in [false,true]{ingress_i0007_object_cascade_case(mode,staged,false,false,false);}}}

#[test]
fn ingress_i0007_object_reference_cascade_lease(){for mode in 0..3{for staged in [false,true]{ingress_i0007_object_cascade_case(mode,staged,false,true,false);}}}
#[test]
#[ignore="baseline-negative: run on I0007 production"]
fn ingress_i0007_object_reference_literal_guard(){ingress_i0007_object_cascade_case(0,false,true,true,true);}
