fn ingress_i0010_capability_case(mode: u64, staged: bool, baseline: bool, query_rewrite: bool, population: usize, rename_required: bool, invalid_initial: bool) {
    use kernel_schema::{CapabilityDef, RuleValueExpr, SemanticRuleExpr};
    let base = 2_110_000 + mode * 100 + u64::from(staged) * 10 + u64::from(query_rewrite) * 1000;
    let (mut context, registry, left, right, eq) = two_relation_context();
    let (kind, subtype, capability, required) = (sid(base+1),sid(base+2),sid(base+3),sid(base+4));
    let entity = EntityId::new(u128::from(base+5));
    let (aux, renamed, witness) = (sid(base+6), sid(base+7), sid(base+8));
    let required_target=if rename_required {sid(base+9)} else {required};
    let ty = TypeExpr::Scalar(ScalarType::I64);
    let cap = CapabilityDef { id: capability, required_fields: BTreeMap::from([(required,ty.clone())]) };
    let define = |schema: &mut Schema, migrated: bool| {
        let mut contract = cap.clone();
        if migrated { contract.required_fields.remove(&required); contract.required_fields.insert(required_target,ty.clone()); contract.required_fields.insert(witness, ty.clone()); }
        schema.define_capability(contract).unwrap();
        schema.include(subtype,kind).unwrap(); schema.include(subtype,capability).unwrap();
        let field=if migrated{required_target}else{required};
        schema.define_field(FieldDef{id:field,owner:capability,value:ty.clone()}).unwrap();
        schema.add_entity_rule(capability,SemanticRuleExpr::I64Range{value:RuleValueExpr::Field(field),min:Some(1),max:Some(100)}).unwrap();
    };
    define(&mut context.schema, false);
    context.schema.define_field(FieldDef { id: aux, owner: subtype, value: ty.clone() }).unwrap();
    context.schema.define_field(FieldDef { id: witness, owner: capability, value: ty.clone() }).unwrap();
    let mut target = context.clone();
    target.schema = Schema::new(SchemaRevisionId::new(base+1)); define(&mut target.schema, true);
    target.schema.define_field(FieldDef { id: renamed, owner: subtype, value: ty.clone() }).unwrap();
    target.schema.define_field(FieldDef { id: witness, owner: capability, value: ty.clone() }).unwrap();
    for (i,rel) in [left,right].into_iter().enumerate() {
        let columns = if query_rewrite { vec![sid(base+10+i as u64)] } else { context.schema.relation_column_ids(rel).unwrap().to_vec() };
        target.schema.define_relation_with_column_ids(context.schema.relation(rel).unwrap().clone(),columns).unwrap();
    }
    let rewrites = if query_rewrite { vec![
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite { target_relation:left, transform:RelExpr::FilterEqConst {input:Box::new(RelExpr::Scan(left)),column:0,value:Value::I64(7),equivalence:eq} }),
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite { target_relation:right, transform:RelExpr::Union {left:Box::new(RelExpr::Scan(right)),right:Box::new(RelExpr::Scan(right))} }),
    ] } else { vec![] };
    let rewrite=|source,target|kernel_transport::MigrationFieldRewrite{source_fields:vec![source],target_field:target,transform:kernel_query::ExactQuery::new(kernel_query::Expr::ProductField{input:Box::new(kernel_query::Expr::Input),field:source})};
    let mut fields=vec![rewrite(aux,renamed)];if rename_required{fields.push(rewrite(required,required_target));}
    let program = kernel_transport::SchemaMigrationProgram::new(target.clone(),fields,rewrites);
    assert!(!context.schema.migration_base_equivalent(&target.schema));
    if baseline {
        assert!(matches!(program.verify(&context,&registry), Err(kernel_transport::TransportError::UnsupportedStructuralChange)));
        return;
    }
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
    if rename_required {state.model.carriers.entry(capability).or_default().insert(owners[1]);}
    if invalid_initial {state.model.fields.remove(&(witness,owners[1]));}
    let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for rel in [left,right] {let rows=vec![row(7),row(8)];state.model.relations.insert(rel,rows.clone());physical.install(rel,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(rel,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,state).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,if query_rewrite {&specs[..]} else {&[]},&registry).unwrap();
    let dir=durable_test_dir(&format!("ingress-i0010-cap-{mode}-{staged}-{baseline}-{query_rewrite}-{population}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();let initial=native.snapshot().unwrap();
    if invalid_initial {
        let rev=initial.revision_id();let result=native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+40)),&context,&program,&complement,10,staged,|_,_|panic!("invalid initial target issued candidate"));
        assert!(result.is_err()); assert_eq!(native.snapshot().unwrap().revision_id(),rev);assert!(native.test_lease_remaining1098().is_none());
        drop(initial);drop(native);let cold=cont1115_bootstrap_open(&file,mode);assert_eq!(cold.snapshot().unwrap().revision_id(),rev);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
        println!("I0010 invalid initial target rejected mode={mode} staged={staged}");return;
    }
    let verify=|bundle:&RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,step:usize,migrated:bool| {
        let sem=bundle.rowless_revision();let view=sem.non_relation_view();let active=matches!(step,1|2|4);
        assert_eq!(view.lifecycle.entities.len(),population);assert_eq!(view.lifecycle.roots.len(),population);
        assert_eq!(view.carriers[&subtype].contains(&entity),active);assert!(view.carriers[&kind].contains(&entity));
        assert_eq!(sem.dense_type_extents().contains(entity,capability),active);
        if migrated&&rename_required {assert!(view.fields.get(&(required,entity)).is_none());}
        let expected=if step==1{Some(20)}else if step==2{Some(30)}else if step==4{Some(40)}else{None};
        assert_eq!(view.fields.get(&(if migrated{required_target}else{required},entity)),expected.map(Value::I64).as_ref());
        assert_eq!(view.fields.get(&(witness,entity)),expected.map(Value::I64).as_ref());
        assert_eq!(view.fields.get(&(if migrated {renamed} else {aux},entity)),expected.map(Value::I64).as_ref());
        for &owner in &owners[1..] {assert!(sem.dense_type_extents().contains(owner,capability));assert_eq!(view.fields.get(&(if migrated{required_target}else{required},owner)),Some(&Value::I64(10)));assert_eq!(view.fields.get(&(if migrated{renamed}else{aux},owner)),Some(&Value::I64(10)));}
        let mut l=if migrated&&query_rewrite{vec![row(7)]}else{vec![row(7),row(8)]};if step>=2{l.push(row(7));}if step>=4{l.push(row(7));}
        let r=if migrated&&query_rewrite{vec![row(7),row(8),row(7),row(8)]}else{vec![row(7),row(8)]};
        for (rel,rows) in [(left,&l),(right,&r)] {assert_eq!(bundle.physical_direct_root().relation(rel).unwrap().ordered().unwrap().into_iter().map(|(_,r)|r).collect::<Vec<_>>(),*rows);}
        let count=l.iter().map(|x|r.iter().filter(|y|*y==x).count().pow(2)).sum::<usize>() as i64;
        if query_rewrite { assert_eq!(bundle.materialization(mat).unwrap().output_value(if migrated{&target}else{&context},&registry).unwrap().rows(),&[row(count)]); }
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
            // Optional in source; the target now requires this field for every
            // member of the capability, including already existing owners.
            let mut missing=next.clone();
            missing.non_relation_mut().fields.remove(&(witness,entity));
            let missing=DurableModelDelta::between_nonrelation(head.rowless_revision().non_relation_view(),missing.view());
            let req=crate::RowlessMixedRevisionTransitionRequest465{model_delta:&missing,..req};
            let error=native.commit_mixed_revision_source_issued465(tx,&req).unwrap_err();
            assert!(format!("{error:?}").contains("migration field target incompatible"),"{error:?}");
            assert_eq!(native.snapshot().unwrap().revision_id(),rev);
            assert_eq!(native.test_lease_remaining1098(),Some(before));
            println!("I0010 missing target capability field rejected mode={mode} staged={staged} step={step}");
        }
        assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&req).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
        let after=native.test_lease_remaining1098().expect("lease survives capability commit");assert_eq!(after.0,before.0-1);assert!(after.1<before.1&&after.2<before.2&&after.3<before.3);
        assert!(matches!(native.commit_mixed_revision_source_issued465(tx,&req).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(native.test_lease_remaining1098(),Some(after));verify(native.snapshot().unwrap().root(),step,false);
        println!("I0010 capability mode={mode} staged={staged} step={step} coords={} bytes={} work={}",before.1-after.1,before.2-after.2,before.3-after.3);
    };
    let mut attempts=0;
    let migration = native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+40)),&context,&program,&complement,10,staged,|attempt,candidate|{
        attempts+=1; verify(&candidate.target,attempt,true);
        assert!(native.test_nonlinear_lease1107().unwrap().2);if attempt<4{commit(attempt+1);}
    });
    migration.unwrap();
    let final_step=4;assert_eq!(attempts,final_step+1);verify(native.snapshot().unwrap().root(),final_step,true);verify(initial.root(),0,false);
    drop(initial);drop(native);let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),final_step,true);
    if !baseline {
        match cold.checkpoint_rowless458(){Ok(_)=>{cold.compact_obsolete_generations_rowless456().unwrap();println!("I0010 capability checkpoint/compaction PASS");},Err(error)=>{let msg=format!("{error:?}"); assert!(msg.contains("exact occurrence") || msg.contains("archival source") || msg.contains("historical"),"unexpected checkpoint failure {msg}");println!("I0010 capability checkpoint BLOCKED {error:?}");}}
    }
    drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(cold.snapshot().unwrap().root(),final_step,true);drop(cold);
    if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}
    println!("I0010 capability mode={mode} staged={staged} query={query_rewrite} rename={rename_required} baseline={baseline} PASS");
}
#[test]
#[ignore="run on I0009 production: capability definition changes rejected at transport verification"]
fn ingress_i0010_capability_baseline_negative(){ingress_i0010_capability_case(0,false,true,true,8,false,false);}
#[test]
fn ingress_i0010_capability_contract_rolling_lease(){for mode in 0..3{for staged in [false,true]{for query in [false,true]{ingress_i0010_capability_case(mode,staged,false,query,8,false,false);}}}}
#[test]
fn ingress_i0010_capability_contract_profile(){ingress_i0010_capability_case(0,true,false,true,4096,true,false);}
#[test]
fn ingress_i0010_inherited_required_field_rename(){for mode in 0..3{for staged in [false,true]{ingress_i0010_capability_case(mode,staged,false,true,8,true,false);}}}
#[test]
fn ingress_i0010_invalid_initial_capability_target(){for mode in 0..3{ingress_i0010_capability_case(mode,false,false,false,8,true,true);}}

fn ingress_i0010_incidence_case(mode:u64, staged:bool, baseline:bool, identity_fields:bool, changed_policy:bool) {
    use kernel_schema::{ObjectDef, OwnedRelationshipDef, OrphanPolicyDef};
    let base=2_111_000+mode*100+u64::from(staged)*10;
    let (mut context,mut registry,left,right,eq)=two_relation_context();
    let kinds=[sid(base+1),sid(base+2),sid(base+3)];let objects=[sid(base+4),sid(base+5),sid(base+6)];
    let edges=[sid(base+7),sid(base+8)];let bag=sid(base+9);let fields=[sid(base+20),sid(base+21),sid(base+22)];
    let target_fields=if identity_fields {fields} else {[sid(base+53),sid(base+54),sid(base+55)]};
    let field_increment=if identity_fields{0}else{100};
    let ids=[sid(base+23),sid(base+24),sid(base+25)];let eqs=[sid(base+26),sid(base+27),sid(base+28)];
    let entities=std::array::from_fn::<_,2,_>(|chain|std::array::from_fn::<_,3,_>(|i|EntityId::new(u128::from(base+30+chain as u64*3+i as u64))));let fresh=EntityId::new(u128::from(base+36));
    for i in 0..3{let digest=registry.install_equivalence(EquivalenceModule::HistoricalEntityIdExact(kinds[i]));context.environment.pin_module(eqs[i],digest);}
    let define=|schema:&mut Schema, field_ids:[SemanticId;3], migrated:bool|{
        let object_ids=if migrated {[sid(base+70),sid(base+71),sid(base+72)]} else {ids};
        let edge_ids=if migrated {[sid(base+73),sid(base+74)]}else{[sid(1),sid(2)]};
        for i in 0..3{
            schema.define_field(FieldDef{id:field_ids[i],owner:kinds[i],value:TypeExpr::Scalar(ScalarType::I64)}).unwrap();
            schema.define_relation_with_column_ids(RelationDef{id:objects[i],columns:vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(kinds[i]))],semantics:RelationSemantics::Set{column_equivalences:vec![eqs[i]]}},vec![object_ids[i]]).unwrap();
            schema.define_object(ObjectDef{relation:objects[i],entity_type:kinds[i],identity_column:object_ids[i]}).unwrap();
        }
        for i in 0..2{
            schema.define_relation_with_column_ids(RelationDef{id:edges[i],columns:vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(kinds[i])),TypeExpr::Scalar(ScalarType::HistoricalEntityId(kinds[i+1]))],semantics:RelationSemantics::Set{column_equivalences:vec![eqs[i],eqs[i+1]]}},edge_ids.to_vec()).unwrap();
            schema.define_owned_relationship(OwnedRelationshipDef{relation:edges[i],target_relation:objects[i+1],target_column:edge_ids[1],orphan_policy:if migrated&&changed_policy {OrphanPolicyDef::Keep}else{OrphanPolicyDef::DeleteIfUnowned}}).unwrap();
        }
        schema.define_relation(RelationDef{id:bag,columns:vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(kinds[1])),TypeExpr::Scalar(ScalarType::HistoricalEntityId(kinds[2]))],semantics:RelationSemantics::Bag{column_equivalences:vec![eqs[1],eqs[2]]}}).unwrap();
    };define(&mut context.schema,fields,false);
    let mut target=context.clone();target.schema=Schema::new(SchemaRevisionId::new(base+1));define(&mut target.schema,target_fields,true);
    for (i,r) in [left,right].into_iter().enumerate(){target.schema.define_relation_with_column_ids(context.schema.relation(r).unwrap().clone(),vec![sid(base+40+i as u64)]).unwrap();}
    let mut field_rewrites:Vec<_>=(0..3).map(|i| kernel_transport::MigrationFieldRewrite { source_fields: vec![fields[i]], target_field: target_fields[i], transform: kernel_query::ExactQuery::new(kernel_query::Expr::AddI64(Box::new(kernel_query::Expr::ProductField {input: Box::new(kernel_query::Expr::Input), field:fields[i]}), Box::new(kernel_query::Expr::Const(Value::I64(100)))) ) }).collect();
    if identity_fields {field_rewrites.clear();}
    let mut relation_rewrites=vec![
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:left,transform:RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(left)),column:0,value:Value::I64(7),equivalence:eq}}),
        kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:right,transform:RelExpr::Union{left:Box::new(RelExpr::Scan(right)),right:Box::new(RelExpr::Scan(right))}}),
    ];
    for relation in objects.into_iter().chain(edges) {
        let source_columns=context.schema.relation_column_ids(relation).unwrap();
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
    for relation in objects.into_iter().chain(edges) {assert_eq!(transport.transport_observation_relation_identity_exact(relation).unwrap(),relation);}
    assert_eq!(transport.preserves_field_coordinates1119(),identity_fields);
    assert!(transport.preserves_cascade_field_reference_origin_i0007());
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
    for i in 0..2{state.model.relations.insert(edges[i],(0..2).map(|c|edge_row(i,c)).collect());}
    state.model.relations.insert(bag,vec![bag_row(0),bag_row(0),bag_row(1),bag_row(1)]);
    for r in [left,right]{state.model.relations.insert(r,vec![rows_i64(7),rows_i64(8)]);}
    let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (&rel,rows) in &state.model.relations{physical.install(rel,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows.iter().cloned().collect())).unwrap();layouts.insert(rel,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,state).unwrap();let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let dir=durable_test_dir(&format!("ingress-i0010-incidence-{mode}-{staged}-{baseline}-{identity_fields}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let native={let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();full.into_rowless_authority().unwrap()}; let initial=native.snapshot().unwrap();
    let check=|bundle:&RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,step:usize,migrated:bool|{
        let sem=bundle.rowless_revision();let schema=&sem.semantic_context().schema;
        for relation in objects.into_iter().chain(edges) {assert_eq!(schema.relation_column_ids(relation),if migrated {target.schema.relation_column_ids(relation)}else{context.schema.relation_column_ids(relation)});}
        let view=sem.non_relation_view();let live=|chain|if chain==0{step<2}else{step<4};let mut expected_fields=BTreeMap::new();
        let mut n=0;for i in 0..3{for chain in 0..2{let e=entities[chain][i];let exists=i==0||live(chain);n+=usize::from(exists);assert_eq!(view.lifecycle.entities.contains(&e),exists);assert_eq!(sem.dense_type_extents().contains(e,kinds[i]),exists);if exists{expected_fields.insert((if migrated {target_fields[i]} else {fields[i]},e),Value::I64(10+i as i64+if migrated{field_increment}else{0}));}}}
        if step>=1{n+=1;expected_fields.insert((if migrated {target_fields[0]} else {fields[0]},fresh),Value::I64((if step>=3{33}else{17})+if migrated{field_increment}else{0}));assert!(sem.dense_type_extents().contains(fresh,kinds[0]));}
        assert_eq!(view.lifecycle.entities.len(),n);assert_eq!(view.fields.iter().map(|(k,v)|(*k,v.clone())).collect::<BTreeMap<_,_>>(),expected_fields);
        let rows=|rel|bundle.physical_direct_root().relation(rel).unwrap().ordered().unwrap();
        for i in 0..3{let mut expected=(0..2).filter(|&c|i==0||live(c)).map(|c|object_row(i,c)).collect::<Vec<_>>();if i==0&&step>=1{expected.push(vec![historical(0,fresh)]);}assert_eq!(rows(objects[i]).into_iter().map(|(_,r)|r).collect::<Vec<_>>(),expected);}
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
        if matches!(step,2|4){
            let chain=usize::from(step==4);let delta=RelationDelta{inserted:vec![],removed:vec![edge_row(0,chain)],result_type:RelExpr::Scan(edges[0]).typecheck(&context,&registry).unwrap()};let empty=DurableModelDelta::default();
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
        let after=native.test_lease_remaining1098().unwrap();println!("I0010 incidence object mode={mode} staged={staged} step={step} coords={} bytes={} work={}",before.1-after.1,before.2-after.2,before.3-after.3);check(native.snapshot().unwrap().root(),step,false);
    };
    let steps=4;
    let mut attempts=0;native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+60)),&context,&program,&complement,10,staged,|attempt,candidate|{attempts+=1;check(&candidate.target,attempt,true);if baseline||changed_policy{assert!(native.test_lease_remaining1098().is_none());return;}assert!(native.test_nonlinear_lease1107().unwrap().2);if attempt<steps{commit(attempt+1);}}).unwrap();
    let step=if baseline||changed_policy{0}else{steps};assert_eq!(attempts,step+1);check(native.snapshot().unwrap().root(),step,true);check(initial.root(),0,false);drop(native);
    let cold=cont1115_bootstrap_open(&file,mode);check(cold.snapshot().unwrap().root(),step,true);
    if !baseline&&!changed_policy{match cold.checkpoint_rowless458(){Ok(_)=>{cold.compact_obsolete_generations_rowless456().unwrap();println!("I0010 incidence object checkpoint/compaction PASS");},Err(e)=>{let msg=format!("{e:?}");assert!(msg.contains("exact occurrence")||msg.contains("archival source")||msg.contains("historical"),"unexpected checkpoint {msg}");println!("I0010 incidence object checkpoint BLOCKED {e:?}")}};}
    drop(cold);let cold=cont1115_bootstrap_open(&file,mode);check(cold.snapshot().unwrap().root(),step,true);drop(cold);drop(initial);if mode==0{std::fs::remove_dir_all(&file).unwrap();}else{std::fs::remove_file(&file).unwrap();}println!("I0010 incidence object mode={mode} staged={staged} identity_fields={identity_fields} changed_policy={changed_policy} baseline={baseline} PASS");
}
#[test]
#[ignore="run on I0009 production: incidence column relabeling has no active lease"]
fn ingress_i0010_incidence_baseline_negative(){ingress_i0010_incidence_case(0,false,true,false,false);}
#[test]
fn ingress_i0010_incidence_rolling_lease(){for mode in 0..3{for staged in [false,true]{for identity_fields in [false,true]{ingress_i0010_incidence_case(mode,staged,false,identity_fields,false);}}}}

#[test]
fn ingress_i0010_inherited_literal_reference_lease(){for mode in 0..3{for staged in [false,true]{ingress_i0010_live_ref_owner_case(mode,staged,false,false,8,true,false);}}}
#[test]
#[ignore="run on I0009 production: inherited owner fields omitted by bootstrap transport"]
fn ingress_i0010_inherited_field_baseline_negative(){ingress_i0010_live_ref_owner_case(0,false,false,false,8,true,true);}

#[test]
fn ingress_i0010_changed_orphan_policy_remains_unleased(){for mode in 0..3{ingress_i0010_incidence_case(mode,false,false,false,true);}}
