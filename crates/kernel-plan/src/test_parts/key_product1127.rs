fn cont1131_tree_queries(left:SemanticId,right:SemanticId,eq:SemanticId,hidden:bool)->[RelExpr;2]{
    let join=|l,r,lc,rc|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:eq};
    let scan=RelExpr::Scan;let project=|input,columns|RelExpr::Project{input:Box::new(input),columns};
    [project(join(join(scan(left),scan(right),1,1),scan(left),2,0),if hidden{vec![0,2,4,0]}else{vec![0,2,4,1]}),
        project(join(project(scan(left),vec![1,0]),join(join(scan(right),scan(left),1,1),scan(right),2,0),0,5),if hidden{vec![1,2,4,6]}else{vec![1,2,4,6,0]})]
}
fn cont1131_tree_coordinates(root:&crate::DirectRelationSetRoot,left:SemanticId,right:SemanticId,index:usize,hidden:bool)->Vec<ProductCoordinate1127>{
    let aliases=if index==0{vec![left,right,left]}else{vec![left,right,left,right]};
    let axes=aliases.iter().map(|&id|{let r=root.relation(id).unwrap();r.occurrence().iter_occurrence_handles_in_logical_order().map(|h|{let row=r.row(h).unwrap();let Value::I64(p)=row[0]else{panic!("payload")};let Value::I64(k)=row[1]else{panic!("key")};(h,p,k)}).collect::<Vec<_>>()}).collect::<Vec<_>>();
    fn enumerate(axes:&[Vec<(kernel_types::StableRowHandle,i64,i64)>],prefix:&mut Vec<(kernel_types::StableRowHandle,i64,i64)>,hidden:bool,out:&mut Vec<ProductCoordinate1127>){
        if prefix.len()==axes.len(){let valid=if prefix.len()==3{prefix[0].2==prefix[1].2&&prefix[1].1==prefix[2].1}else{prefix[1].2==prefix[2].2&&prefix[2].1==prefix[3].1&&prefix[0].2==prefix[3].2};if valid{let mut row=prefix.iter().map(|v|Value::I64(v.1)).collect::<Vec<_>>();if !hidden{row.push(Value::I64(prefix[0].2));}else if prefix.len()==3{row.push(Value::I64(prefix[0].1));}out.push((prefix.iter().map(|v|v.0).collect(),row));}return;}
        for &v in &axes[prefix.len()]{prefix.push(v);enumerate(axes,prefix,hidden,out);prefix.pop();}
    }
    let mut out=Vec::new();enumerate(&axes,&mut Vec::new(),hidden,&mut out);out
}
fn cont1132_graph_queries(left:SemanticId,right:SemanticId,eq:SemanticId,order:SemanticId,hidden:bool)->[RelExpr;2]{
    let mut queries=cont1131_tree_queries(left,right,eq,hidden);
    for (i,query) in queries.iter_mut().enumerate(){
        let RelExpr::Project{input,..}=query else{unreachable!()};
        let filter=RelExpr::FilterEqColumns{input:input.clone(),left_column:if i==0{1}else{1},right_column:if i==0{5}else{2},equivalence:eq};
        *input=Box::new(if i==0{RelExpr::FilterOrderConst{input:Box::new(filter),column:0,value:Value::I64(1),ordering:order,comparison:kernel_query::OrderComparison::GreaterOrEqual}}
            else{RelExpr::FilterEqConst{input:Box::new(filter),column:2,value:Value::I64(1),equivalence:eq}});
    }
    queries
}
fn cont1132_graph_coordinates(root:&crate::DirectRelationSetRoot,left:SemanticId,right:SemanticId,index:usize,hidden:bool)->Vec<ProductCoordinate1127>{
    let aliases=if index==0{vec![left,right,left]}else{vec![left,right,left,right]};
    let axes=aliases.iter().map(|&id|{let r=root.relation(id).unwrap();r.occurrence().iter_occurrence_handles_in_logical_order().map(|h|{let row=r.row(h).unwrap();let Value::I64(p)=row[0]else{panic!("payload")};let Value::I64(k)=row[1]else{panic!("key")};(h,p,k)}).collect::<Vec<_>>()}).collect::<Vec<_>>();
    fn walk(axes:&[Vec<(kernel_types::StableRowHandle,i64,i64)>],prefix:&mut Vec<(kernel_types::StableRowHandle,i64,i64)>,hidden:bool,out:&mut Vec<ProductCoordinate1127>){
        if prefix.len()==axes.len(){
            let valid=if prefix.len()==3{prefix[0].2==prefix[1].2&&prefix[1].1==prefix[2].1&&prefix[0].2==prefix[2].2&&prefix[0].1>=1}
            else{prefix[1].2==prefix[2].2&&prefix[2].1==prefix[3].1&&prefix[0].2==prefix[3].2&&prefix[0].1==prefix[1].1&&prefix[1].1==1};
            if valid{let mut row=prefix.iter().map(|v|Value::I64(v.1)).collect::<Vec<_>>();if !hidden{row.push(Value::I64(prefix[0].2));}else if prefix.len()==3{row.push(Value::I64(prefix[0].1));}out.push((prefix.iter().map(|v|v.0).collect(),row));}return;
        }
        for &v in &axes[prefix.len()]{prefix.push(v);walk(axes,prefix,hidden,out);prefix.pop();}
    }
    let mut out=Vec::new();walk(&axes,&mut Vec::new(),hidden,&mut out);out
}
type ProductCoordinate1127 = (Vec<kernel_types::StableRowHandle>, kernel_query::Row);

fn cont1127_product_queries(left: SemanticId, right: SemanticId, eq: SemanticId) -> [RelExpr;2] {
    let join=|a,b,lc,rc|RelExpr::JoinEq{left:Box::new(a),right:Box::new(b),left_column:lc,right_column:rc,equivalence:eq};
    let scan=RelExpr::Scan;
    let project=|input,columns|RelExpr::Project{input:Box::new(input),columns};
    [project(join(join(scan(left),scan(right),1,1),scan(left),3,1),vec![1,3,5,1]),
        project(join(project(scan(left),vec![1,0]),join(join(scan(right),scan(left),1,1),scan(right),3,1),0,5),vec![0,3,5])]
}

fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payload: bool, binary: bool) -> Vec<ProductCoordinate1127> {
    cont1129_product_coordinates(root,left,right,query_index,payload,binary,false)
}
fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payload: bool, binary: bool, hidden:bool) -> Vec<ProductCoordinate1127> {
    cont1130_product_coordinates(root,left,right,query_index,payload,binary,hidden,false)
}
fn cont1130_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payload: bool, binary: bool, hidden:bool,nary:bool) -> Vec<ProductCoordinate1127> {
    type H = kernel_types::StableRowHandle;
    let roles = if binary {if query_index==0{vec![left,right]}else{vec![left,left]}} else if query_index==0 {vec![left,right,left]} else {vec![left,right,left,right]};
    let width = if query_index==0 {4} else if nary{if hidden{4}else{5}}else{3};
    let sources = roles.iter().map(|&relation| {
        let relation = root.relation(relation).unwrap();
        relation.occurrence().iter_occurrence_handles_in_logical_order().map(|h| {
            let row=relation.row(h).unwrap();let Value::I64(key)=row[1] else{panic!("key")};let Value::I64(value)=row[0] else{panic!("payload")};(h,key,value)
        }).collect::<Vec<_>>()
    }).collect::<Vec<_>>();
    fn enumerate(sources: &[Vec<(H,i64,i64)>], prefix: &mut Vec<H>, data_values:&mut Vec<i64>, key: Option<i64>, first: Option<i64>, last: Option<i64>, width: usize, payload: bool, binary: bool, hidden:bool,nary:bool, output: &mut Vec<ProductCoordinate1127>) {
        if let Some((axis, remaining)) = sources.split_first() {
            for &(handle, value, data) in axis {
                if key.is_none_or(|k|k==value) {
                    prefix.push(handle);data_values.push(data);enumerate(remaining,prefix,data_values,Some(value),first.or(Some(data)),Some(data),width,payload,binary,hidden,nary,output);data_values.pop();prefix.pop();
                }
            }
        } else {
            let k=Value::I64(key.unwrap());let v=Value::I64(first.unwrap());
            let row=if nary {let mut r=data_values.iter().copied().map(Value::I64).collect::<Vec<_>>();if !hidden{r.push(k);}else if r.len()==3{r.push(v);}r}else if hidden{let r=Value::I64(last.unwrap());if width==4{vec![v.clone(),r.clone(),v,r]}else{vec![r.clone(),v,r]}}else if binary {let r=Value::I64(last.unwrap());if width==4{vec![v,k.clone(),r,k]}else{vec![r,k,v]}} else if !payload {vec![k;width]} else if width==4 {vec![v.clone(),k.clone(),v,k]} else {vec![v.clone(),v.clone(),v]};
            output.push((prefix.clone(),row));
        }
    }
    let mut output=Vec::new();enumerate(&sources,&mut Vec::new(),&mut Vec::new(),None,None,None,width,payload,binary,hidden,nary,&mut output);output
}

fn cont1127_coordinate_surplus(a: &[ProductCoordinate1127], b: &[ProductCoordinate1127]) -> Vec<ProductCoordinate1127> {
    let mut used=vec![false;b.len()];
    a.iter().filter_map(|tuple| {
        if let Some(i)=b.iter().enumerate().position(|(i,v)|!used[i]&&v.1==tuple.1){used[i]=true;None}else{Some(tuple.clone())}
    }).collect()
}

fn cont1127_check_coordinates(view: &RuntimeMaterializationState, expected: &[ProductCoordinate1127]) {
    let RuntimeMaterializationState::DeferredPhysicalObservation(view)=view else{panic!("missing product producer")};
    assert_eq!(view.test_key_product_coordinates1127(20_000).unwrap(),expected);
}

fn cont1127_product_case(mode:u64,staged:bool,passthrough:bool,forced:Option<&std::path::Path>, payload: bool, binary: bool){
    cont1129_product_case(mode,staged,passthrough,forced,payload,binary,false);
}
fn cont1129_product_case(mode:u64,staged:bool,passthrough:bool,forced:Option<&std::path::Path>, payload: bool, binary: bool, hidden:bool){
    cont1130_product_case(mode,staged,passthrough,forced,payload,binary,hidden,false);
}
fn cont1130_product_case(mode:u64,staged:bool,passthrough:bool,forced:Option<&std::path::Path>,payload:bool,binary:bool,hidden:bool,nary:bool){
    cont1131_product_case(mode,staged,passthrough,forced,payload,binary,hidden,nary,false);
}
fn cont1131_product_case(mode:u64,staged:bool,passthrough:bool,forced:Option<&std::path::Path>,payload:bool,binary:bool,hidden:bool,nary:bool,multi:bool){
    cont1132_product_case(mode,staged,passthrough,forced,payload,binary,hidden,nary,multi,false);
}
fn cont1132_product_case(mode:u64,staged:bool,passthrough:bool,forced:Option<&std::path::Path>,payload:bool,binary:bool,hidden:bool,nary:bool,multi:bool,cyclic:bool){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=(if cyclic{if hidden{1_664_000}else{1_660_000}}else if multi{if hidden{1_654_000}else{1_650_000}}else if nary{if hidden{1_642_000}else{1_638_000}}else if hidden{1_634_000}else if binary {1_629_000} else if payload {1_628_000} else {1_627_000})+mode*1000+u64::from(staged)*100+u64::from(passthrough)*10;
    let (mut context,mut registry,left,right,eq)=two_relation_context();let order=sid(1_669_999);if cyclic{context.environment.pin_module(order,registry.install_ordering(kernel_semantics::OrderingModule::I64Ascending));}let other=sid(base+80);let extra=sid(base+81);
    let def=|id|RelationDef{id,columns:vec![TypeExpr::Scalar(ScalarType::I64);2],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;2]}};
    context.schema=Schema::new(context.schema.revision);
    for relation in [left,right]{context.schema.define_relation(def(relation)).unwrap();}
    if passthrough{context.schema.define_relation(def(other)).unwrap();}
    let row=|n|vec![Value::I64(if payload {n%2} else {n+100}),Value::I64(n)];let variant=|n|vec![Value::I64(if payload {2+n%2} else {n-100}),Value::I64(n)];
    let union=|a,b|RelExpr::Union{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(b))};
    let mut queries=cont1127_product_queries(left,right,eq);
    if nary {
        let RelExpr::Project{columns,..}=&mut queries[0] else{unreachable!()};*columns=if hidden{vec![0,2,4,0]}else{vec![0,2,4,1]};
        let RelExpr::Project{columns,..}=&mut queries[1] else{unreachable!()};*columns=if hidden{vec![1,2,4,6]}else{vec![1,2,4,6,0]};
    } else if binary {
        let join=|r|RelExpr::JoinEq{left:Box::new(RelExpr::Scan(left)),right:Box::new(RelExpr::Scan(r)),left_column:1,right_column:1,equivalence:eq};
        queries=if hidden{[RelExpr::Project{input:Box::new(join(right)),columns:vec![0,2,0,2]},RelExpr::Project{input:Box::new(join(left)),columns:vec![2,0,2]}]}else{[join(right),RelExpr::Project{input:Box::new(join(left)),columns:vec![2,1,0]}]};
    } else if payload {
        let RelExpr::Project{columns,..}=&mut queries[0] else{unreachable!()};*columns=vec![0,3,0,5];
        let RelExpr::Project{columns,..}=&mut queries[1] else{unreachable!()};*columns=vec![1,1,1];
    }
    if cyclic{queries=cont1132_graph_queries(left,right,eq,order,hidden);}else if multi{queries=cont1131_tree_queries(left,right,eq,hidden);}
    let coordinate_oracle=|root:&crate::DirectRelationSetRoot,i|if cyclic{cont1132_graph_coordinates(root,left,right,i,hidden)}else if multi{cont1131_tree_coordinates(root,left,right,i,hidden)}else{cont1130_product_coordinates(root,left,right,i,payload,binary,hidden,nary)};
    for (i,query) in queries.iter().enumerate(){
        let plan=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(query,&context).unwrap();
        assert_eq!(plan.aliases,if multi{assert_eq!(plan.payload_projection.as_ref().unwrap().tree_edges.len(),if i==0{2+usize::from(cyclic)}else{3+usize::from(cyclic)});if i==0{vec![(left,1),(right,1),(left,0)]}else{vec![(left,1),(right,1),(left,1),(right,0)]}}else if binary{if i==0{vec![(left,1),(right,1)]}else{vec![(left,1),(left,1)]}}else if i==0{vec![(left,1),(right,1),(left,1)]}else{vec![(left,1),(right,1),(left,1),(right,1)]});assert_eq!(plan.payload_projection.is_some(),binary||nary);
        assert_eq!(plan.output_width,if i==0{4}else if nary{if hidden{4}else{5}}else{3});
    }let ids=[MaterializationId::new(u128::from(base+1)),MaterializationId::new(u128::from(base+2))];
    let specs=ids.iter().zip(&queries).map(|(&id,query)|RuntimeMaterializationSpec{id,query:query.clone()}).collect::<Vec<_>>();
    let mut target=context.clone();
    let program=if passthrough{
        target.schema.revision=SchemaRevisionId::new(base+5);target.schema.define_relation(def(extra)).unwrap();
        kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],vec![kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:extra,transform:union(other,other)})])
    }else{
        target.schema=Schema::new(SchemaRevisionId::new(base+5));for relation in [left,right]{target.schema.define_relation_with_column_ids(context.schema.relation(relation).unwrap().clone(),vec![sid(base+6),sid(base+7)]).unwrap();}
        kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],[(left,union(left,left)),(right,RelExpr::Scan(right))].into_iter().map(|(target_relation,transform)|kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation,transform})).collect())
    };
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    let mut source=[(left,vec![row(7),row(8),variant(7),row(9),row(8)]),(right,vec![row(8),row(7),variant(8),row(7)])].to_vec();if passthrough{source.push((other,vec![row(100)]));}
    for (relation,rows) in source {model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let initial=queries.each_ref().map(|q|q.evaluate(&model,&context,&registry).unwrap().into_rows());
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let mut bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let initial_coordinates: [Vec<ProductCoordinate1127>;2]=std::array::from_fn(|i|coordinate_oracle(bundle.physical_direct_root(),i));
    for i in 0..2{cont1127_check_coordinates(bundle.materialization(ids[i]).unwrap(),&initial_coordinates[i]);}
    let image=bundle.durable_physical_checkpoint188().unwrap();
    let issued=bundle.durable_causal_checkpoint416(&image,&registry).unwrap().unwrap();
    for (&id,query) in ids.iter().zip(&queries) {
        let typed=issued.images.iter().find(|i|i.materialization==id).unwrap();assert!(typed.bytes.starts_with(b"CFJP1136"));
        let frontier=u64::from_le_bytes(typed.bytes[32..40].try_into().unwrap());
        let payload=&typed.bytes[72..typed.bytes.len()-32];
        let mut invalid_handle=payload.to_vec();invalid_handle[32..40].copy_from_slice(&u64::MAX.to_le_bytes());
        let first_role_len=u64::from_le_bytes(payload[24..32].try_into().unwrap()) as usize;
        let width=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(query,&context).unwrap().payload_projection.map_or(0,|p|p.columns[0].len());
        let second_handle=40+first_role_len*(16+8*width);
        let mut invalid_second=payload.to_vec();invalid_second[second_handle..second_handle+8].copy_from_slice(&u64::MAX.to_le_bytes());
        for (wrong_frontier,wrong_payload) in [(frontier-1,payload),(frontier+1,payload),(frontier,&payload[..payload.len()-1]),(frontier,invalid_handle.as_slice()),(frontier,invalid_second.as_slice())] {
            let mut forged=issued.clone();
            *forged.images.iter_mut().find(|i|i.materialization==id).unwrap()=kernel_durability::DurableCausalCheckpoint416::encode_key_product1187(&image,id,query,wrong_frontier,wrong_payload).unwrap();
            assert!(forged.validate416(&image,&bundle.durable_materialization_specs()).is_ok());
            assert!(bundle.import_causal_checkpoint416(&forged,&image,&registry).is_err());
        }
    }
    bundle.import_causal_checkpoint416(&issued,&image,&registry).unwrap();
    let dir=durable_test_dir(&format!("cont1131-product-{mode}-{staged}-{passthrough}-{payload}-{binary}-{hidden}-{nary}-{multi}-{cyclic}"));let file=forced.map(std::path::Path::to_path_buf).unwrap_or_else(||if mode==0{dir}else{dir.with_extension("cfmd")});
    let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let get=|head:&RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,relation:SemanticId,key:i64|{let leaf=head.physical_direct_root().relation(relation).unwrap();leaf.occurrence().iter_occurrence_handles_in_logical_order().find(|h|leaf.row(*h)==Some(row(key))).unwrap()};
    let edit=|head:&RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,relation,key,change:i64|SourceIssuedFiniteRelationEdit657{relation,removed:if change<0{vec![(get(head,relation,key),row(key))]}else{vec![]},updated:vec![],created:if change>0{vec![row(key)]}else{vec![]}};
    let commit=|native:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,edits:&[SourceIssuedFiniteRelationEdit657],tx:u64,ctx:&SemanticContext,expected:&mut [Vec<kernel_query::Row>;2],coordinates:&mut [Vec<ProductCoordinate1127>;2]|{
        let snap=native.snapshot().unwrap();let rev=snap.revision_id();let source=PinnedDirectRelationRead::bind(snap.physical_direct_root(),rev).unwrap();let old=queries.each_ref().map(|q|q.evaluate(&source,ctx,&registry).unwrap().into_rows());
        let old_coordinates:[Vec<ProductCoordinate1127>;2]=std::array::from_fn(|i|coordinate_oracle(snap.physical_direct_root(),i));
        let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),edits).unwrap();drop(snap);
        let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(tx)),&effect).unwrap() else{panic!("expected commit")};
        let RuntimePublicationEffect::Incremental(deltas)=receipt.publication else{panic!("expected native incremental")};
        let snap=native.snapshot().unwrap();let source=PinnedDirectRelationRead::bind(snap.physical_direct_root(),snap.revision_id()).unwrap();
        for i in 0..2{
            let new=queries[i].evaluate(&source,ctx,&registry).unwrap().into_rows();let (removed,inserted)=cont1126_net_join_delta(&old[i],&new);
            let mut actual=[Vec::new(),Vec::new()];
            for negative in [false,true]{let idx=usize::from(negative);let present=deltas.visit_weighted_rows(ids[i],negative,|mass,row|actual[idx].extend(std::iter::repeat_n(row.clone(),mass as usize)));if present{assert!(deltas.is_factorized(ids[i]));}else{assert!(removed.is_empty()&&inserted.is_empty());}}
            assert_eq!(actual[0],inserted);assert_eq!(actual[1],removed);
            for row in removed{let position=expected[i].iter().position(|r|*r==row).unwrap();expected[i].remove(position);}expected[i].extend(inserted);
            let view=snap.materialization(ids[i]).unwrap();assert_eq!(view.output_value(ctx,&registry).unwrap().rows(),expected[i]);let RuntimeMaterializationState::DeferredPhysicalObservation(v)=view else{panic!("product producer not selected")};let (runs,mass,_,_)=v.test_join_runs1126().unwrap();assert_eq!(mass,expected[i].len() as u64);if !binary&&!nary{assert!(runs as u64<=mass);}
            let new_coordinates=coordinate_oracle(snap.physical_direct_root(),i);
            for (negative, expected_delta) in [(false, cont1127_coordinate_surplus(&new_coordinates,&old_coordinates[i])),(true,cont1127_coordinate_surplus(&old_coordinates[i],&new_coordinates))] {
                let mut actual=Vec::new();
                let present=deltas.visit_product_ranges1128(ids[i],negative,|range| {
                    assert_eq!(range.revision(),if negative { rev } else { snap.revision_id() });
                    assert_eq!(range.right_arity(),if binary{1}else if i==0 {2} else {3});assert_eq!(range.join_key().is_none(),multi);assert_eq!(range.join_edges().is_some(),multi);
                    assert!(range.coordinate_at(range.mass()).is_none());
                    assert_eq!(range.uniform_output_class().is_none(),binary||nary);
                    for rank in 0..range.mass(){actual.push((range.coordinate_at(rank).unwrap(),range.row_at(rank).unwrap()));}
                });
                if present {assert_eq!(deltas.product_mass1128(ids[i],negative),Some(expected_delta.len() as u64));}
                else {assert!(expected_delta.is_empty());}
                assert_eq!(actual,expected_delta);
            }
            for removed in cont1127_coordinate_surplus(&old_coordinates[i],&new_coordinates){
                let first=coordinates[i].iter().position(|v|v.1==removed.1).unwrap();coordinates[i].remove(first);
            }
            coordinates[i].extend(cont1127_coordinate_surplus(&new_coordinates,&old_coordinates[i]));
            assert_eq!(v.test_key_product_coordinates1127(20_000).unwrap(),coordinates[i]);
        }
    };
    let pinned=native.snapshot().unwrap();let mut expected=initial.clone();let mut coordinates=initial_coordinates.clone();
    for i in 0..2{assert_eq!(pinned.materialization(ids[i]).unwrap().output_value(&context,&registry).unwrap().rows(),initial[i]);}
    let head=native.snapshot().unwrap();let edits=[edit(head.root(),right,7,1),edit(head.root(),left,8,-1)];drop(head);commit(&native,&edits,base+15,&context,&mut expected,&mut coordinates);
    let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+8)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+9)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
    let mut attempts=0;let mut final_target=None;let mut owners=[None,None];
    native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+20)),&context,&program,&complement,4,staged,|attempt,candidate|{
        attempts+=1;assert!(native.test_nonlinear_lease1107().unwrap().2);
        let source=PinnedDirectRelationRead::bind(candidate.target.physical_direct_root(),candidate.target.revision_id()).unwrap();let mut values=[Vec::new(),Vec::new()];let mut target_coordinates=[Vec::new(),Vec::new()];
        for i in 0..2{let view=candidate.target.materialization(ids[i]).unwrap();let RuntimeMaterializationState::DeferredPhysicalObservation(v)=view else{panic!("target product producer not selected")};if !passthrough{if let Some(prior)=owners[i].replace(v.test_static_owner_identity1119()){assert_eq!(prior,v.test_static_owner_identity1119());}}
            let actual=view.output_value(&target,&registry).unwrap().into_rows();let oracle=if passthrough{expected[i].clone()}else{queries[i].evaluate(&source,&target,&registry).unwrap().into_rows()};assert_eq!(actual,oracle);assert_eq!(v.test_join_runs1126().unwrap().1,oracle.len() as u64);values[i]=actual;
            target_coordinates[i]=if passthrough{coordinates[i].clone()}else{coordinate_oracle(candidate.target.physical_direct_root(),i)};
            assert_eq!(v.test_key_product_coordinates1127(20_000).unwrap(),target_coordinates[i]);
        }
        final_target=Some((values,target_coordinates));
        if attempt==2{return;}
        let head=native.snapshot().unwrap();let edits=if attempt==0{vec![edit(head.root(),right,8,-1),edit(head.root(),left,8,1)]}else{vec![edit(head.root(),left,9,1),edit(head.root(),right,9,1)]};
        let upper=|relation|head.physical_direct_root().relation(relation).unwrap().occurrence().occurrence_count()+edits.iter().filter(|edit|edit.relation==relation).map(|edit|edit.created.len()).sum::<usize>();
        let join_work=if binary{8*(6*upper(left)+upper(right))}else{8*(8*upper(left)+3*upper(right))};drop(head);
        let before=native.test_lease_remaining1098().unwrap();
        commit(&native,&edits,base+21+attempt as u64,&context,&mut expected,&mut coordinates);
        let after=native.test_lease_remaining1098().unwrap();assert_eq!(after.0,before.0-1);
        if !passthrough{assert!(before.3-after.3>=join_work);println!("CONT1127_PRODUCT_LEASE alias_census={join_work} reserved_work={}",before.3-after.3);}
    }).unwrap();assert_eq!(attempts,3);
    for i in 0..2{assert_eq!(pinned.materialization(ids[i]).unwrap().output_value(&context,&registry).unwrap().rows(),initial[i]);cont1127_check_coordinates(pinned.materialization(ids[i]).unwrap(),&initial_coordinates[i]);}drop(pinned);
    let (mut expected,mut coordinates)=final_target.unwrap();let head=native.snapshot().unwrap();for i in 0..2{assert_eq!(head.materialization(ids[i]).unwrap().output_value(&target,&registry).unwrap().rows(),expected[i]);}
    let edits=[SourceIssuedFiniteRelationEdit657{relation:left,removed:vec![],updated:vec![(get(head.root(),left,7),row(7),row(8))],created:vec![]},edit(head.root(),right,7,-1)];drop(head);commit(&native,&edits,base+30,&target,&mut expected,&mut coordinates);
    let head=native.snapshot().unwrap();let edits=[edit(head.root(),left,8,-1),edit(head.root(),right,9,1)];drop(head);commit(&native,&edits,base+31,&target,&mut expected,&mut coordinates);
    drop(native);let cold=cont1115_bootstrap_open(&file,mode);
    let verify=|rt:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,expected:&[Vec<kernel_query::Row>;2],coordinates:&[Vec<ProductCoordinate1127>;2]|{let snap=rt.snapshot().unwrap();for i in 0..2{assert_eq!(snap.materialization(ids[i]).unwrap().output_value(&target,&registry).unwrap().rows(),expected[i]);cont1127_check_coordinates(snap.materialization(ids[i]).unwrap(),&coordinates[i]);}};
    verify(&cold,&expected,&coordinates);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);
    let cold=cont1115_bootstrap_open(&file,mode);verify(&cold,&expected,&coordinates);let head=cold.snapshot().unwrap();let edits=[edit(head.root(),left,7,1)];drop(head);commit(&cold,&edits,base+32,&target,&mut expected,&mut coordinates);verify(&cold,&expected,&coordinates);
    // Projected payload-only edit cannot change published coordinates.
    let head=cold.snapshot().unwrap();let unchanged=coordinates.clone();
    let edits=[SourceIssuedFiniteRelationEdit657{relation:right,removed:vec![],updated:vec![(get(head.root(),right,7),row(7),variant(7))],created:vec![]}];drop(head);
    commit(&cold,&edits,base+33,&target,&mut expected,&mut coordinates);if multi{/* exact oracle above covers changes in independent join keys */}else if nary{assert_ne!(coordinates,unchanged);}else if binary{assert_ne!(coordinates[0],unchanged[0]);assert_eq!(coordinates[1],unchanged[1]);}else{assert_eq!(coordinates,unchanged);}verify(&cold,&expected,&coordinates);
    if payload {
        let head=cold.snapshot().unwrap();let before=coordinates.clone();
        let edits=[SourceIssuedFiniteRelationEdit657{relation:left,removed:vec![],updated:vec![(get(head.root(),left,7),row(7),variant(7))],created:vec![]}];drop(head);
        commit(&cold,&edits,base+34,&target,&mut expected,&mut coordinates);if !multi{assert_ne!(coordinates,before);}verify(&cold,&expected,&coordinates);
    }
    drop(cold);
    if binary||nary {let cold=cont1115_bootstrap_open(&file,mode);verify(&cold,&expected,&coordinates);drop(cold);}
    if mode==0{std::fs::remove_dir_all(&file).unwrap()}else{std::fs::remove_file(&file).unwrap()};
    println!("CONT1128_KEY_PRODUCT mode={mode} staged={staged} passthrough={passthrough} payload={payload} binary={binary} nary={nary} hidden={hidden} multi={multi} cyclic={cyclic} two_queries retry=2 cold=2 PASS");
}
#[test]
fn cont1127_product_transformed_migration(){for mode in 0..3{for staged in [false,true]{cont1127_product_case(mode,staged,false,None,false,false);}}}
#[test]
fn cont1127_product_passthrough_migration(){for mode in 0..3{for staged in [false,true]{cont1127_product_case(mode,staged,true,None,false,false);}}}

#[test]
fn cont1127_large_active_product(){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=1_627_900;
    let (context,registry,left,right,eq)=two_relation_context();
    let id=MaterializationId::new(u128::from(base+1));
    let join=|a,b|RelExpr::JoinEq{left:Box::new(a),right:Box::new(b),left_column:0,right_column:0,equivalence:eq};
    let query=RelExpr::Project{input:Box::new(join(join(RelExpr::Scan(left),RelExpr::Scan(right)),RelExpr::Scan(left))),columns:vec![1]};
    let row=|n|vec![Value::I64(n)];
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for relation in [left,right]{let rows=(0..4096).map(|i|row(i%2)).collect::<Vec<_>>();model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec{id,query}],&registry).unwrap();
    let file=durable_test_dir("cont1127-large-active");
    let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let stats=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let snap=runtime.snapshot().unwrap();let RuntimeMaterializationState::DeferredPhysicalObservation(v)=snap.materialization(id).unwrap() else{panic!("eager join owner");};v.test_join_runs1126().unwrap()};
    let before=stats(&native);assert_eq!((before.0,before.1,before.2),(4096,17_179_869_184,327_864));
    let commit=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,tx:u64,remove:bool|{
        let snap=runtime.snapshot().unwrap();let rev=snap.revision_id();let leaf=snap.physical_direct_root().relation(right).unwrap();let handle=leaf.occurrence().iter_occurrence_handles_in_logical_order().find(|h|leaf.row(*h)==Some(row(0))).unwrap();
        let effect=runtime.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:right,removed:if remove{vec![(handle,row(0))]}else{vec![]},updated:vec![],created:if remove{vec![]}else{vec![row(0)]}}]).unwrap();drop(snap);
        let DurableRuntimeCommitOutcome::Committed(receipt)=runtime.commit_source_issued_finite655(ClientTransactionId::new(u128::from(tx)),&effect).unwrap() else{panic!("commit");};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental");};
        let mut mass=0;let mut support=0;assert!(delta.visit_weighted_rows(id,remove,|count,r|{assert_eq!(r,&vec![Value::I64(0)]);mass+=count;support+=1;}));assert!(delta.is_factorized(id));assert_eq!(mass,4_194_304);assert_eq!(support,1);println!("CONT1127_ACTIVE_DELTA remove={remove} mass={mass} support={support}");
    };
    commit(&native,base+10,false);let after=stats(&native);assert_eq!(after.1,17_184_063_488);assert!(after.2<500_000);drop(native);
    let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);
    let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);commit(&cold,base+11,true);let final_stats=stats(&cold);assert_eq!(final_stats.1,before.1);drop(cold);std::fs::remove_dir_all(&file).unwrap();
    println!("CONT1127_ACTIVE_JOIN before={before:?} after={after:?} final={final_stats:?}");
}

#[test]
fn cont1127_key_product_provenance_checks_independent_columns(){
    let (mut context,registry,left,right,eq)=two_relation_context();
    context.schema=Schema::new(context.schema.revision);
    for relation in [left,right]{context.schema.define_relation(RelationDef{id:relation,columns:vec![TypeExpr::Scalar(ScalarType::I64);2],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;2]}}).unwrap();}
    let scan=RelExpr::Scan;
    let join=|a,b,lc,rc|RelExpr::JoinEq{left:Box::new(a),right:Box::new(b),left_column:lc,right_column:rc,equivalence:eq};
    let project=|input,columns|RelExpr::Project{input:Box::new(input),columns};
    let base=join(scan(left),scan(right),1,1);
    let good=project(base.clone(),vec![1,3,1]);
    let plan=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&good,&context).unwrap();
    assert_eq!(plan.aliases,vec![(left,1),(right,1)]);assert_eq!(plan.output_width,3);
    assert!(kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&project(base.clone(),vec![0,3]),&context).is_some());
    assert!(kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&base,&context).unwrap().payload_projection.is_some());
    assert!(kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&project(base.clone(),vec![0,2]),&context).unwrap().payload_projection.is_some());
    let empty=project(base.clone(),vec![]);
    let plan=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&empty,&context).unwrap();
    assert_eq!(plan.output_width,0);assert!(plan.payload_projection.unwrap().output.is_empty());
    assert!(matches!(empty.typecheck(&context,&registry).unwrap().semantics,RelationSemantics::Bag{column_equivalences} if column_equivalences.is_empty()));
    for bad in [project(join(base.clone(),scan(left),0,1),vec![1]),project(join(base.clone(),scan(left),1,0),vec![4]),project(base,vec![9])]{
        // Different key columns on an existing alias select the tree quotient;
        // out-of-range projections remain invalid.
        if matches!(&bad,RelExpr::Project{columns,..} if columns==&vec![4]||columns==&vec![1]) {
            let plan=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&bad,&context).unwrap();
            if matches!(&bad,RelExpr::Project{columns,..} if columns==&vec![1]){assert_eq!(plan.payload_projection.unwrap().tree_edges.len(),2);}
        } else {assert!(kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&bad,&context).is_none());}
    }
    good.typecheck(&context,&registry).unwrap();
}

#[test]
#[cfg(target_os="linux")]
fn cont1127_product_crash_worker(){
    let Some(file)=std::env::var_os("CFMD_PRODUCT_WORKER1127") else{return;};
    let mode=std::env::var("CFMD_PRODUCT_MODE1127").unwrap().parse().unwrap();
    let binary=std::env::var_os("CFMD_PRODUCT_BINARY1128").is_some_and(|v|v=="1");
    let nary=std::env::var_os("CFMD_PRODUCT_NARY1130").is_some_and(|v|v=="1");
    let multi=std::env::var_os("CFMD_PRODUCT_TREE1131").is_some_and(|v|v=="1");
    let cyclic=std::env::var_os("CFMD_PRODUCT_GRAPH1132").is_some_and(|v|v=="1");
    if cyclic{cont1132_product_case(mode,true,false,Some(std::path::Path::new(&file)),true,false,true,true,true,true);}else if multi{cont1131_product_case(mode,true,false,Some(std::path::Path::new(&file)),true,false,true,true,true);}else if nary {cont1130_product_case(mode,true,false,Some(std::path::Path::new(&file)),true,false,true,true);}else{cont1127_product_case(mode,true,false,Some(std::path::Path::new(&file)),binary,binary);}
    panic!("Join worker missed crash boundary");
}
#[test]
#[cfg(target_os="linux")]
fn cont1127_product_crash_matrix(){cont1127_product_crash_matrix_case(false,false);}
#[test]
#[cfg(target_os="linux")]
fn cont1128_binary_crash_matrix(){cont1127_product_crash_matrix_case(true,false);}
#[cfg(target_os="linux")]
fn cont1127_product_crash_matrix_case(binary:bool,nary:bool){cont1131_product_crash_matrix_case(binary,nary,false);}
#[cfg(target_os="linux")]
fn cont1131_product_crash_matrix_case(binary:bool,nary:bool,multi:bool){
    cont1132_product_crash_matrix_case(binary,nary,multi,false);
}
#[cfg(target_os="linux")]
fn cont1132_product_crash_matrix_case(binary:bool,nary:bool,multi:bool,cyclic:bool){
    for mode in 0..3u64 {for point in ["extent_reserved","extent_staged","before_prepare","after_prepare","after_commit"] {
        let base=(if cyclic{1_664_000}else if multi{1_654_000}else if nary{1_642_000}else if binary{1_629_000}else{1_627_000})+mode*1000+100;
        let dir=durable_test_dir(&format!("cont1127-crash-{mode}-{point}-{binary}-{nary}-{multi}-{cyclic}"));let file=if mode==0{dir.clone()}else{dir.with_extension("cfmd")};let marker=dir.with_extension("product-marker1127");
        let mut child=std::process::Command::new(std::env::current_exe().unwrap()).arg("--exact").arg("tests::cont1127_product_crash_worker").arg("--nocapture")
            .env("CFMD_PRODUCT_WORKER1127",&file).env("CFMD_PRODUCT_MODE1127",mode.to_string()).env("CFMD_PRODUCT_BINARY1128",if binary{"1"}else{"0"}).env("CFMD_PRODUCT_NARY1130",if nary{"1"}else{"0"}).env("CFMD_PRODUCT_TREE1131",if multi{"1"}else{"0"}).env("CFMD_PRODUCT_GRAPH1132",if cyclic{"1"}else{"0"}).env("CFMD_NATIVE_MIGRATION_FAULT630",point).env("CFMD_NATIVE_MIGRATION_FAULT_ATTEMPT1107","2").env("CFMD_NATIVE_MIGRATION_MARKER630",&marker).spawn().unwrap();
        let until=std::time::Instant::now()+std::time::Duration::from_secs(30);
        while !marker.is_file(){if let Some(status)=child.try_wait().unwrap(){panic!("Join child exited before {mode}/{point}: {status}");}if std::time::Instant::now()>=until{child.kill().unwrap();child.wait().unwrap();panic!("Join killpoint timeout {mode}/{point}");}std::thread::sleep(std::time::Duration::from_millis(5));}
        child.kill().unwrap();child.wait().unwrap();std::fs::remove_file(marker).unwrap();
        let migrated=point=="after_commit";let cold=cont1115_bootstrap_open(&file,mode);let head=cold.snapshot().unwrap();let context=head.source_semantic_context460();
        assert_eq!(head.revision_id(),RevisionId::new(base+3+u64::from(migrated)));assert_eq!(context.schema.revision,SchemaRevisionId::new(if migrated{base+5}else{200}));
        let (mut source_context,mut registry,left,right,eq)=two_relation_context();let order=sid(1_669_999);if cyclic{source_context.environment.pin_module(order,registry.install_ordering(kernel_semantics::OrderingModule::I64Ascending));}let row=|n|vec![Value::I64(if binary||nary {n%2}else{n+100}),Value::I64(n)];let variant=|n|vec![Value::I64(if binary||nary{2+n%2}else{n-100}),Value::I64(n)];
        source_context.schema=Schema::new(source_context.schema.revision);
        for relation in [left,right]{source_context.schema.define_relation(RelationDef{id:relation,columns:vec![TypeExpr::Scalar(ScalarType::I64);2],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;2]}}).unwrap();}
        let queries=if cyclic{cont1132_graph_queries(left,right,eq,order,true)}else if multi{cont1131_tree_queries(left,right,eq,true)}else if nary{let mut q=cont1127_product_queries(left,right,eq);if let RelExpr::Project{columns,..}=&mut q[0]{*columns=vec![0,2,4,0];}if let RelExpr::Project{columns,..}=&mut q[1]{*columns=vec![1,2,4,6];}q}else if binary {let join=|r|RelExpr::JoinEq{left:Box::new(RelExpr::Scan(left)),right:Box::new(RelExpr::Scan(r)),left_column:1,right_column:1,equivalence:eq};[join(right),RelExpr::Project{input:Box::new(join(left)),columns:vec![2,1,0]}]}else{cont1127_product_queries(left,right,eq)};
        let mut l=vec![row(7),row(8),variant(7),row(9),row(8)];let mut r=vec![row(8),row(7),variant(8),row(7)];let mut states=vec![(l.clone(),r.clone())];l.remove(1);r.push(row(7));states.push((l.clone(),r.clone()));r.remove(0);l.push(row(8));states.push((l.clone(),r.clone()));l.push(row(9));r.push(row(9));states.push((l.clone(),r.clone()));
        for (i,q) in queries.iter().enumerate(){let mut expected=Vec::new();let mut old=Vec::new();for (l,r) in &states{let mut model=kernel_model::FiniteModel::default();model.relations.insert(left,l.clone());model.relations.insert(right,r.clone());let new=q.evaluate(&model,&source_context,&registry).unwrap().into_rows();let (removed,inserted)=cont1126_net_join_delta(&old,&new);for value in removed{let pos=expected.iter().position(|v|*v==value).unwrap();expected.remove(pos);}expected.extend(inserted);old=new;}
            if migrated{let mut model=kernel_model::FiniteModel::default();model.relations.insert(left,l.iter().chain(&l).cloned().collect());model.relations.insert(right,r.clone());expected=q.evaluate(&model,context,cold.semantic_registry()).unwrap().into_rows();}
            let id=MaterializationId::new(u128::from(base+1+i as u64));assert_eq!(head.materialization(id).unwrap().output_value(context,cold.semantic_registry()).unwrap().rows(),expected,"{mode}/{point}/{i}");
            if migrated{cont1127_check_coordinates(head.materialization(id).unwrap(),&if cyclic{cont1132_graph_coordinates(head.physical_direct_root(),left,right,i,true)}else if multi{cont1131_tree_coordinates(head.physical_direct_root(),left,right,i,true)}else{cont1130_product_coordinates(head.physical_direct_root(),left,right,i,binary||nary,binary,nary,nary)});}
        }
        assert!(head.root().violation_state().is_zero());drop(head);drop(cold);if mode==0{std::fs::remove_dir_all(&file).unwrap()}else{std::fs::remove_file(&file).unwrap()};println!("CONT1127_PRODUCT_CRASH mode={mode} point={point} binary={binary} nary={nary} multi={multi} cyclic={cyclic} PASS");
    }}
}

#[test]
fn cont1127_product_archived_lineage() {cont1127_product_archived_lineage_case(false,false);}
#[test]
fn cont1128_binary_archived_lineage(){cont1127_product_archived_lineage_case(true,false);}
fn cont1127_product_archived_lineage_case(binary:bool,nary:bool) {cont1131_product_archived_lineage_case(binary,nary,false);}
fn cont1131_product_archived_lineage_case(binary:bool,nary:bool,multi:bool) {
    use crate::SourceIssuedFiniteRelationEdit657;
    let base = if multi{1_658_000}else if nary{1_646_000}else if binary{1_630_000}else{1_628_000};
    let (mut context, registry, left, right, eq) = two_relation_context();
    if binary||nary{context.schema=Schema::new(context.schema.revision);for relation in [left,right]{context.schema.define_relation(RelationDef{id:relation,columns:vec![TypeExpr::Scalar(ScalarType::I64);2],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;2]}}).unwrap();}}
    let id = MaterializationId::new(u128::from(base + 1));
    let join = |a,b| RelExpr::JoinEq { left: Box::new(a), right: Box::new(b), left_column: 0, right_column: 0, equivalence: eq };
    let query = if multi{cont1131_tree_queries(left,right,eq,true)[0].clone()}else if nary{let join=|a,b|RelExpr::JoinEq{left:Box::new(a),right:Box::new(b),left_column:1,right_column:1,equivalence:eq};RelExpr::Project{input:Box::new(join(RelExpr::Scan(left),join(RelExpr::Scan(right),RelExpr::Scan(left)))),columns:vec![0,2,4]}}else if binary{RelExpr::JoinEq{left:Box::new(RelExpr::Scan(left)),right:Box::new(RelExpr::Scan(right)),left_column:1,right_column:1,equivalence:eq}}else{RelExpr::Project { input: Box::new(join(RelExpr::Scan(left), join(RelExpr::Scan(right), RelExpr::Scan(left)))), columns: vec![1] }};
    let row = |key| if binary||nary{vec![Value::I64(key%2),Value::I64(key)]}else{vec![Value::I64(key)]};
    let mut model = kernel_model::FiniteModel::default();
    let mut physical = PhysicalStore::default();
    let mut layouts = BTreeMap::new();
    for relation in [left,right] {
        let rows = [7,8,7,9].into_iter().map(row).collect::<Vec<_>>();
        model.relations.insert(relation,rows.clone());
        physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();
        layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);
    }
    let revision = kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState { model, ..Default::default() }).unwrap();
    let bundle = RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec { id,query:query.clone() }],&registry).unwrap();
    let genesis = bundle.durable_causal_checkpoint416(&bundle.durable_physical_checkpoint188().unwrap(),&registry).unwrap().unwrap();
    let dir = durable_test_dir(&format!("cont1127-product-archived-{binary}-{nary}-{multi}"));
    let full = DurableRuntime::create_with_storage_options(bundle,&dir,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();
    full.checkpoint().unwrap();
    let native = full.into_rowless_authority().unwrap();
    for (epoch,relation,key,insert) in [(1,right,7,true),(2,left,8,true),(3,right,9,false)] {
        let snap = native.snapshot().unwrap();
        let leaf = snap.physical_direct_root().relation(relation).unwrap();
        let removed = if insert { vec![] } else {
            vec![(leaf.occurrence().iter_occurrence_handles_in_logical_order().find(|h| leaf.row(*h)==Some(row(key))).unwrap(),row(key))]
        };
        let edit = SourceIssuedFiniteRelationEdit657 { relation, removed, updated:vec![], created:if insert {vec![row(key)]} else {vec![]} };
        let effect = native.issue_source_issued_finite_effect657(snap.revision_id(),RevisionId::new(base+epoch),&[edit]).unwrap();
        drop(snap);
        assert!(matches!(native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+10+epoch)),&effect).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
    }
    let snap = native.snapshot().unwrap();
    let image = kernel_durability::DurablePhysicalCheckpointImage { revision:snap.revision_id(),schema_revision:context.schema.revision,relations:snap.physical_direct_root().durable_physical_images324().unwrap() };
    let issued = snap.root().durable_causal_checkpoint416(&image,&registry).unwrap().unwrap();
    assert_eq!(issued.images.len(),1);
    let bytes=&issued.images[0].bytes;
    let frontier=u64::from_le_bytes(bytes[32..40].try_into().unwrap());
    let mut payload=bytes[72..bytes.len()-32].to_vec();
    assert!(u64::from_le_bytes(payload[if binary||nary{16..24}else{8..16}].try_into().unwrap())<image.revision.raw());
    let generation=u64::from_le_bytes(payload[40..48].try_into().unwrap());
    payload[40..48].copy_from_slice(&generation.checked_add(1).unwrap().to_le_bytes());
    let mut forged=issued.clone();
    forged.images[0]=kernel_durability::DurableCausalCheckpoint416::encode_key_product1187(&image,id,&query,frontier,&payload).unwrap();
    assert!(forged.validate416(&image,&[kernel_durability::DurableMaterializationSpec { id,query }]).is_ok());
    drop(snap);drop(native);
    let (mut store,scan)=kernel_durability::DurableRevisionStore::open(&dir).unwrap();
    assert_eq!(scan.committed().len(),3);
    let persisted=store.current_persisted_material1047().unwrap();
    assert_eq!(crate::runtime_impl::certify_cold_native_genesis_checkpoint791(&persisted,&genesis),Ok(1));
    assert_eq!(crate::runtime_impl::certify_archived_replayed_causal_head788(&persisted,&issued),Ok(1));
    assert!(crate::runtime_impl::certify_archived_replayed_causal_head788(&persisted,&forged).is_err());
    drop(store);
    assert_eq!(crate::runtime_impl::certify_cold_replayed_causal_head787(&dir,&issued),Ok(1));
    assert!(crate::runtime_impl::certify_cold_replayed_causal_head787(&dir,&forged).is_err());
    std::fs::remove_dir_all(dir).unwrap();
    println!("CONT1127_ARCHIVE binary={binary} nary={nary} multi={multi} three native epochs; hash-valid historical generation forgery rejected by archived and cold replay");
}

#[test]
fn cont1128_payload_transformed_migration(){for mode in 0..3{for staged in [false,true]{cont1127_product_case(mode,staged,false,None,true,false);}}}
#[test]
fn cont1128_payload_passthrough_migration(){for mode in 0..3{for staged in [false,true]{cont1127_product_case(mode,staged,true,None,true,false);}}}

#[test]
fn cont1128_binary_transformed_migration(){for mode in 0..3{for staged in [false,true]{cont1127_product_case(mode,staged,false,None,true,true);}}}
#[test]
fn cont1128_binary_passthrough_migration(){for mode in 0..3{for staged in [false,true]{cont1127_product_case(mode,staged,true,None,true,true);}}}

#[test]
fn cont1128_large_binary_payload_publication(){cont1129_large_payload_publication(false);}
#[test]
fn cont1129_large_keyless_payload_publication(){cont1129_large_payload_publication(true);}
fn cont1129_large_payload_publication(hidden:bool){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=if hidden{1_635_900}else{1_631_900};let (mut context,registry,left,right,eq)=two_relation_context();
    context.schema=Schema::new(context.schema.revision);
    for relation in [left,right]{context.schema.define_relation(RelationDef{id:relation,columns:vec![TypeExpr::Scalar(ScalarType::I64);2],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;2]}}).unwrap();}
    let id=MaterializationId::new(u128::from(base+1));let query=RelExpr::JoinEq{left:Box::new(RelExpr::Scan(left)),right:Box::new(RelExpr::Scan(right)),left_column:1,right_column:1,equivalence:eq};
    let query=if hidden{RelExpr::Project{input:Box::new(query),columns:vec![0,2]}}else{query};
    let row=|n|if hidden{vec![Value::I64(n/2),Value::I64(n%2)]}else{vec![Value::I64(n),Value::I64(0)]};
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (relation,n) in [(left,4096),(right,2048)]{let rows=(0..n).map(row).collect::<Vec<_>>();model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec{id,query}],&registry).unwrap();
    let file=durable_test_dir(&format!("cont1129-large-binary-payload-{hidden}"));let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let stats=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let snap=runtime.snapshot().unwrap();let RuntimeMaterializationState::DeferredPhysicalObservation(v)=snap.materialization(id).unwrap()else{panic!("eager owner")};v.test_join_runs1126().unwrap()};
    let before=stats(&native);assert_eq!(before.1,if hidden{4_194_304}else{8_388_608});assert_eq!(before.0,6144);
    let snap=native.snapshot().unwrap();let rev=snap.revision_id();let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:right,removed:vec![],updated:vec![],created:(2048..4096).map(row).collect()}]).unwrap();drop(snap);
    let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+10)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};
    assert_eq!(delta.product_mass1128(id,false),Some(if hidden{4_194_304}else{8_388_608}));assert_eq!(delta.product_mass1128(id,true),Some(0));let mut ranges=0;
    assert!(delta.visit_product_ranges1128(id,false,|range|{let mass=if hidden{1024}else{2048};assert_eq!(range.mass(),mass);assert!(range.uniform_output_class().is_none());
        if hidden{assert_eq!(range.row_at(0),Some(vec![Value::I64(ranges/2),Value::I64(1024)]));assert_eq!(range.row_at(mass-1),Some(vec![Value::I64(ranges/2),Value::I64(2047)]));}
        else{assert_eq!(range.row_at(0),Some(vec![Value::I64(ranges),Value::I64(0),Value::I64(2048),Value::I64(0)]));assert_eq!(range.row_at(mass-1),Some(vec![Value::I64(ranges),Value::I64(0),Value::I64(4095),Value::I64(0)]));}assert!(range.row_at(mass).is_none());ranges+=1;}));assert_eq!(ranges,4096);drop(delta);
    let after=stats(&native);assert_eq!(after.1,if hidden{8_388_608}else{16_777_216});assert_eq!(after.0,14336);assert!(after.2<300_000);drop(native);
    let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);drop(cold);std::fs::remove_dir_all(&file).unwrap();
    println!("CONT1129_LARGE_BINARY hidden={hidden} before={before:?} after={after:?} ranges={ranges}");
}

#[test]
fn cont1129_keyless_transformed_migration(){for mode in 0..3{for staged in [false,true]{cont1129_product_case(mode,staged,false,None,true,true,true);}}}
#[test]
fn cont1129_keyless_passthrough_migration(){for mode in 0..3{for staged in [false,true]{cont1129_product_case(mode,staged,true,None,true,true,true);}}}

#[test]
fn cont1130_nary_payload_transformed_migration(){for mode in 0..3{for staged in [false,true]{for hidden in [false,true]{cont1130_product_case(mode,staged,false,None,true,false,hidden,true);}}}}
#[test]
fn cont1130_nary_payload_passthrough_migration(){for mode in 0..3{for staged in [false,true]{for hidden in [false,true]{cont1130_product_case(mode,staged,true,None,true,false,hidden,true);}}}}

#[test]
fn cont1130_large_nary_payload_publication(){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=1_646_900;let (mut context,registry,left,right,eq)=two_relation_context();
    context.schema=Schema::new(context.schema.revision);
    for relation in [left,right]{context.schema.define_relation(RelationDef{id:relation,columns:vec![TypeExpr::Scalar(ScalarType::I64);2],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;2]}}).unwrap();}
    let id=MaterializationId::new(u128::from(base+1));let join=|l,r|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:1,right_column:1,equivalence:eq};
    let query=RelExpr::Project{input:Box::new(join(RelExpr::Scan(left),join(RelExpr::Scan(right),RelExpr::Scan(left)))),columns:vec![0,2,4]};
    let row=|n:i64|vec![Value::I64(n/2),Value::I64(n%2)];
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (relation,n) in [(left,4096),(right,2048)]{let rows=(0..n).map(row).collect::<Vec<_>>();model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec{id,query}],&registry).unwrap();
    let file=durable_test_dir("cont1130-large-nary-payload");let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let stats=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let snap=runtime.snapshot().unwrap();let RuntimeMaterializationState::DeferredPhysicalObservation(v)=snap.materialization(id).unwrap()else{panic!("eager owner")};v.test_join_runs1126().unwrap()};
    let before=stats(&native);assert_eq!(before.1,8_589_934_592);assert_eq!(before.0,10240);
    let snap=native.snapshot().unwrap();let rev=snap.revision_id();let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:right,removed:vec![],updated:vec![],created:(2048..4096).map(row).collect()}]).unwrap();drop(snap);
    let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+10)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};
    assert_eq!(delta.product_mass1128(id,false),Some(8_589_934_592));assert_eq!(delta.product_mass1128(id,true),Some(0));let mut ranges=0i64;
    assert!(delta.visit_product_ranges1128(id,false,|range|{assert_eq!(range.mass(),2_097_152);assert_eq!(range.right_arity(),2);assert!(range.uniform_output_class().is_none());assert_eq!(range.row_at(0),Some(vec![Value::I64(ranges/2),Value::I64(1024),Value::I64(0)]));assert_eq!(range.row_at(range.mass()-1),Some(vec![Value::I64(ranges/2),Value::I64(2047),Value::I64(2047)]));assert_eq!(range.coordinate_at(0).unwrap().len(),3);assert!(range.row_at(range.mass()).is_none());ranges+=1;}));assert_eq!(ranges,4096);drop(delta);
    let after=stats(&native);assert_eq!(after.1,17_179_869_184);assert_eq!(after.0,22528);assert!(after.2<450_000);drop(native);
    let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);drop(cold);std::fs::remove_dir_all(&file).unwrap();
    println!("CONT1130_LARGE_RUNTIME before={before:?} after={after:?} ranges={ranges}");
}

#[test]
#[cfg(target_os="linux")]
fn cont1130_nary_payload_crash_matrix(){cont1127_product_crash_matrix_case(false,true);}
#[test]
fn cont1130_nary_payload_archived_lineage(){cont1127_product_archived_lineage_case(false,true);}

#[test]
fn cont1131_tree_transformed_migration(){for mode in 0..3{for staged in [false,true]{for hidden in [false,true]{cont1131_product_case(mode,staged,false,None,true,false,hidden,true,true);}}}}
#[test]
fn cont1131_tree_passthrough_migration(){for mode in 0..3{for staged in [false,true]{for hidden in [false,true]{cont1131_product_case(mode,staged,true,None,true,false,hidden,true,true);}}}}
#[test]
#[cfg(target_os="linux")]
fn cont1131_tree_crash_matrix(){cont1131_product_crash_matrix_case(false,true,true);}
#[test]
fn cont1131_tree_archived_lineage(){cont1131_product_archived_lineage_case(false,true,true);}

#[test]
fn cont1131_tree_large_runtime(){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=1_658_900;let (mut context,registry,left,right,eq)=two_relation_context();
    context.schema=Schema::new(context.schema.revision);for relation in [left,right]{context.schema.define_relation(RelationDef{id:relation,columns:vec![TypeExpr::Scalar(ScalarType::I64);3],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;3]}}).unwrap();}
    let id=MaterializationId::new(u128::from(base+1));let join=|l,r,lc,rc|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:eq};
    let query=RelExpr::Project{input:Box::new(join(join(RelExpr::Scan(left),RelExpr::Scan(right),0,0),RelExpr::Scan(left),4,1)),columns:vec![2,5,8]};
    let row=|n:i64|vec![Value::I64(0),Value::I64(1),Value::I64(n)];
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (relation,n) in [(left,4096),(right,2048)]{let rows=(0..n).map(row).collect::<Vec<_>>();model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let plan=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&query,&context).unwrap();assert_eq!(plan.payload_projection.as_ref().unwrap().tree_edges.len(),2);
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec{id,query}],&registry).unwrap();
    let file=durable_test_dir("cont1131-large-tree-payload");let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let stats=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let snap=runtime.snapshot().unwrap();let RuntimeMaterializationState::DeferredPhysicalObservation(v)=snap.materialization(id).unwrap()else{panic!("eager owner")};v.test_join_runs1126().unwrap()};
    let before=stats(&native);assert_eq!(before.1,1u64<<35);
    let snap=native.snapshot().unwrap();let rev=snap.revision_id();let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:right,removed:vec![],updated:vec![],created:(2048..4096).map(row).collect()}]).unwrap();drop(snap);
    let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+10)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};
    assert_eq!(delta.product_mass1128(id,false),Some(1u64<<35));assert_eq!(delta.product_mass1128(id,true),Some(0));let mut ranges=0i64;
    assert!(delta.visit_product_ranges1128(id,false,|range|{assert_eq!(range.mass(),1u64<<23);assert_eq!(range.right_arity(),2);assert!(range.uniform_output_class().is_none());assert!(range.join_key().is_none());assert_eq!(range.join_edges().unwrap().len(),2);
        if [0,2048,4095].contains(&ranges){assert_eq!(range.row_at(0),Some(vec![Value::I64(ranges),Value::I64(2048),Value::I64(0)]));assert_eq!(range.row_at(range.mass()-1),Some(vec![Value::I64(ranges),Value::I64(4095),Value::I64(4095)]));assert_eq!(range.coordinate_at(0).unwrap().len(),3);}
        assert!(range.row_at(range.mass()).is_none());ranges+=1;}));assert_eq!(ranges,4096);drop(delta);
    let after=stats(&native);assert_eq!(after.1,1u64<<36);assert_eq!(after.0,22528);assert!(after.2<550_000);drop(native);
    let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);drop(cold);std::fs::remove_dir_all(&file).unwrap();
    println!("CONT1131_TREE_RUNTIME before={before:?} after={after:?} ranges={ranges}");
}

#[test]
fn cont1132_graph_transformed_migration(){for mode in 0..3{for staged in [false,true]{for hidden in [false,true]{cont1132_product_case(mode,staged,false,None,true,false,hidden,true,true,true);}}}}
#[test]
fn cont1132_graph_passthrough_migration(){for mode in 0..3{for staged in [false,true]{for hidden in [false,true]{cont1132_product_case(mode,staged,true,None,true,false,hidden,true,true,true);}}}}
#[test]
#[cfg(target_os="linux")]
fn cont1132_graph_crash_matrix(){cont1132_product_crash_matrix_case(false,true,true,true);}

#[test]
fn cont1132_graph_large_runtime(){
    use crate::SourceIssuedFiniteRelationEdit657;
    let base=1_669_100;let (mut context,registry,left,right,eq)=two_relation_context();
    context.schema=Schema::new(context.schema.revision);for relation in [left,right]{context.schema.define_relation(RelationDef{id:relation,columns:vec![TypeExpr::Scalar(ScalarType::I64);3],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;3]}}).unwrap();}
    let id=MaterializationId::new(u128::from(base+1));let join=|l,r,lc,rc|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:lc,right_column:rc,equivalence:eq};
    let joined=join(join(RelExpr::Scan(left),RelExpr::Scan(right),0,0),RelExpr::Scan(left),4,0);
    let cyclic=RelExpr::FilterEqColumns{input:Box::new(joined),left_column:1,right_column:7,equivalence:eq};
    let query=RelExpr::Project{input:Box::new(cyclic),columns:vec![2,5,8]};
    let row=|n:i64|vec![Value::I64(0),Value::I64(0),Value::I64(n)];
    let mut model=kernel_model::FiniteModel::default();let mut physical=PhysicalStore::default();let mut layouts=BTreeMap::new();
    for (relation,n) in [(left,4096),(right,2048)]{let rows=(0..n).map(row).collect::<Vec<_>>();model.relations.insert(relation,rows.clone());physical.install(relation,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();layouts.insert(relation,LayoutBinding::RECOVERY_ROW_STORE);}
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let plan=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&query,&context).unwrap();assert_eq!(plan.payload_projection.as_ref().unwrap().tree_edges.len(),3);
    let bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&[RuntimeMaterializationSpec{id,query}],&registry).unwrap();
    let file=durable_test_dir("cont1132-large-graph-payload");let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory)).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
    let stats=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{let snap=runtime.snapshot().unwrap();let RuntimeMaterializationState::DeferredPhysicalObservation(v)=snap.materialization(id).unwrap()else{panic!("eager owner")};v.test_join_runs1126().unwrap()};
    let before=stats(&native);assert_eq!(before.1,1u64<<35);
    let snap=native.snapshot().unwrap();let rev=snap.revision_id();let effect=native.issue_source_issued_finite_effect657(rev,RevisionId::new(rev.raw()+1),&[SourceIssuedFiniteRelationEdit657{relation:right,removed:vec![],updated:vec![],created:(2048..4096).map(row).collect()}]).unwrap();drop(snap);
    let DurableRuntimeCommitOutcome::Committed(receipt)=native.commit_source_issued_finite655(ClientTransactionId::new(u128::from(base+10)),&effect).unwrap()else{panic!("commit")};let RuntimePublicationEffect::Incremental(delta)=receipt.publication else{panic!("incremental")};
    assert_eq!(delta.product_mass1128(id,false),Some(1u64<<35));assert_eq!(delta.product_mass1128(id,true),Some(0));let mut ranges=0i64;
    assert!(delta.visit_product_ranges1128(id,false,|range|{assert_eq!(range.mass(),1u64<<23);assert_eq!(range.right_arity(),2);assert!(range.uniform_output_class().is_none());assert!(range.join_key().is_none());assert_eq!(range.join_edges().unwrap().len(),3);
        if [0,2048,4095].contains(&ranges){assert_eq!(range.row_at(0),Some(vec![Value::I64(ranges),Value::I64(2048),Value::I64(0)]));assert_eq!(range.row_at(range.mass()-1),Some(vec![Value::I64(ranges),Value::I64(4095),Value::I64(4095)]));assert_eq!(range.coordinate_at(0).unwrap().len(),3);}
        assert!(range.row_at(range.mass()).is_none());ranges+=1;}));assert_eq!(ranges,4096);drop(delta);
    let after=stats(&native);assert_eq!(after.1,1u64<<36);assert_eq!(after.0,22528);assert!(after.2<550_000);drop(native);
    let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);cold.checkpoint_rowless458().unwrap();cold.compact_obsolete_generations_rowless456().unwrap();drop(cold);let cold=cont1115_bootstrap_open(&file,0);assert_eq!(stats(&cold),after);drop(cold);std::fs::remove_dir_all(&file).unwrap();
    println!("CONT1132_GRAPH_RUNTIME before={before:?} after={after:?} ranges={ranges}");
}

#[test]
fn cont1132_graph_local_filters_and_self_roles(){
    use kernel_query::OrderComparison;
    let (mut context,mut registry,left,_,eq)=two_relation_context();let ordering=sid(1_669_999);
    context.environment.pin_module(ordering,registry.install_ordering(kernel_semantics::OrderingModule::I64Ascending));
    context.schema=Schema::new(context.schema.revision);
    context.schema.define_relation(RelationDef{id:left,columns:vec![TypeExpr::Scalar(ScalarType::I64);2],semantics:RelationSemantics::Bag{column_equivalences:vec![eq;2]}}).unwrap();
    let scan=||RelExpr::Scan(left);
    let order=|input,column,value,comparison|RelExpr::FilterOrderConst{input:Box::new(input),column,value:Value::I64(value),ordering,comparison};
    let equal=|input,column,value|RelExpr::FilterEqConst{input:Box::new(input),column,value:Value::I64(value),equivalence:eq};
    let columns=|input|RelExpr::FilterEqColumns{input:Box::new(input),left_column:0,right_column:1,equivalence:eq};
    let join=|l,r|RelExpr::JoinEq{left:Box::new(l),right:Box::new(r),left_column:1,right_column:1,equivalence:eq};
    let filtered=join(columns(order(scan(),0,0,OrderComparison::Greater)),equal(scan(),0,1));
    let contradictory=join(equal(columns(scan()),0,9),scan());
    let between=join(order(order(scan(),0,2,OrderComparison::LessOrEqual),1,3,OrderComparison::Less),order(scan(),0,1,OrderComparison::GreaterOrEqual));
    let queries=[filtered,contradictory,between];
    let rows=[[1,1],[2,1],[2,2],[1,2],[1,1],[0,0],[3,3]].into_iter().map(|r|r.into_iter().map(Value::I64).collect::<Vec<_>>()).collect::<Vec<_>>();
    let mut model=kernel_model::FiniteModel::default();model.relations.insert(left,rows.clone());let mut physical=PhysicalStore::default();physical.install(left,LayoutBinding::RECOVERY_ROW_STORE,NativeRelation::row_store(rows)).unwrap();
    let layouts=BTreeMap::from([(left,LayoutBinding::RECOVERY_ROW_STORE)]);let base=1_669_800u64;
    let expected=queries.each_ref().map(|q|q.evaluate(&model,&context,&registry).unwrap().into_rows());assert_eq!(expected[0].len(),5);assert!(expected[1].is_empty());assert!(!expected[2].is_empty());
    let ids=[MaterializationId::new(u128::from(base+1)),MaterializationId::new(u128::from(base+2)),MaterializationId::new(u128::from(base+3))];
    let specs=ids.iter().zip(&queries).map(|(&id,query)|RuntimeMaterializationSpec{id,query:query.clone()}).collect::<Vec<_>>();
    let revision=kernel_revision::Revision::build(RevisionId::new(base),&context,&registry,kernel_model::DatabaseState{model,..Default::default()}).unwrap();
    let mut bundle=RuntimeRevisionBundle::build(revision,physical,layouts,&specs,&registry).unwrap();
    let verify=|bundle:&RuntimeRevisionBundle|{for i in 0..ids.len(){let view=bundle.materialization(ids[i]).unwrap();assert!(matches!(view,RuntimeMaterializationState::DeferredPhysicalObservation(_)));assert_eq!(view.output_value(&context,&registry).unwrap().rows(),expected[i]);}};
    verify(&bundle);let image=bundle.durable_physical_checkpoint188().unwrap();let causal=bundle.durable_causal_checkpoint416(&image,&registry).unwrap().unwrap();assert_eq!(causal.images.len(),3);bundle.import_causal_checkpoint416(&causal,&image,&registry).unwrap();verify(&bundle);
}
