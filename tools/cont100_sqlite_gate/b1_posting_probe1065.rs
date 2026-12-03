//! Exact B1 mixed transition, not a substitute posting index. Fixture and oracle outside timing.
use cfmd_allocator::{AllocationSnapshot,HeapProbe,KernelAllocationCensus};
use kernel_model::Value;
use kernel_query::{RelationBaseWitness,RelExpr};
use kernel_schema::{RelationDef,RelationSemantics,ScalarType,Schema,SemanticContext,SemanticEnvironment,TypeExpr};
use kernel_semantics::{EquivalenceModule,SemanticRegistry};
use kernel_types::{EntityId,RevisionId,SchemaRevisionId,SemanticEnvId,SemanticId,StableRowHandle};
use std::time::Instant;
#[global_allocator]
static HEAP:HeapProbe=HeapProbe;
type Row=Vec<Value>;
fn handle(slot:usize)->StableRowHandle {StableRowHandle{slot,generation:0}}
fn value(ty:SemanticId,i:usize)->Value {Value::HistoricalEntityId{entity_type:ty,id:EntityId::new(i as u128)}}
fn emit(name:&str,a:AllocationSnapshot,b:AllocationSnapshot) {
    println!("DOMAIN,{name},{},{},{},{},{},{},{},{}",b.allocations-a.allocations,b.grows-a.grows,b.shrinks-a.shrinks,b.frees-a.frees,b.requested_bytes-a.requested_bytes,a.live_bytes,b.live_bytes,b.peak_live_bytes);
}
fn main(){
    let a=std::env::args().collect::<Vec<_>>();let mode=&a[1];let n=a[3].parse::<usize>().unwrap();let width=a[2].parse::<usize>().unwrap();assert!(width>1&&width<=n);
    let entity=SemanticId::new(106504);let eq=SemanticId::new(106501);let relation=SemanticId::new(106502);
    let mut registry=SemanticRegistry::default();let digest=registry.install_equivalence(EquivalenceModule::HistoricalEntityIdExact(entity));
    let mut environment=SemanticEnvironment::new(SemanticEnvId::new(106503));environment.pin_module(eq,digest);
    let mut schema=Schema::new(SchemaRevisionId::new(106505));
    let mut columns=vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(entity))];let mut equivalences=vec![eq];
    if mode=="unchanged" {let scalar=SemanticId::new(106506);let digest=registry.install_equivalence(EquivalenceModule::I64Exact);environment.pin_module(scalar,digest);columns.push(TypeExpr::Scalar(ScalarType::I64));equivalences.push(scalar);}
    schema.define_relation(RelationDef{id:relation,columns,semantics:RelationSemantics::Bag{column_equivalences:equivalences}}).unwrap();
    let context=SemanticContext{schema,environment};let ty=RelExpr::Scan(relation).typecheck(&context,&registry).unwrap();
    let row=|i| {let mut r=vec![value(entity,i)];if mode=="unchanged" {r.push(Value::I64(i as i64));}r};
    let rows=(0..n).map(row).collect::<Vec<Row>>();
    let source=RelationBaseWitness::build(RevisionId::new(1),relation,&rows,ty.clone(),&context,&registry).unwrap();
    let ids=(0..width).map(|j|if mode=="dense" {n/4+j} else {j*n/width}).collect::<Vec<_>>();
    assert!(ids.last().unwrap()<&n);
    let mut expected=rows.clone().into_iter().enumerate().map(|(i,r)|(handle(i),r)).collect::<std::collections::BTreeMap<_,_>>();
    let mut removed=Vec::new();let mut updates=Vec::new();let mut created=Vec::new();
    match mode.as_str(){
        "dense"|"sparse"=>{
            for (j,&i) in ids.iter().enumerate(){let r=row(ids[(j+1)%width]);updates.push((handle(i),rows[i].clone(),r.clone()));expected.insert(handle(i),r);}
        },
        "unchanged"=>{
            for &i in &ids {let mut r=rows[i].clone();r[1]=Value::I64(-(i as i64)-1);updates.push((handle(i),rows[i].clone(),r.clone()));expected.insert(handle(i),r);}
        },
        "delete"=>{
            for (j,&i) in ids.iter().enumerate(){removed.push((handle(i),rows[i].clone()));expected.remove(&handle(i));let r=row(n+j);created.push(r.clone());expected.insert(handle(n+j),r);}
        },
        _=>panic!("mode"),
    }
    let h0=HeapProbe::snapshot();let d0=KernelAllocationCensus::snapshot();let t=Instant::now();
    let receipt=source.advance_exact_source_mixed652(RevisionId::new(2),&removed,&updates,&created,&registry).unwrap();
    let elapsed=t.elapsed().as_nanos();let h1=HeapProbe::snapshot();let d1=KernelAllocationCensus::snapshot();
    assert!(receipt.certifies_transition(&source,RevisionId::new(2),&removed,&updates,&created));
    let expected_handles=expected.keys().copied().collect::<Vec<_>>();let expected_rows=expected.into_values().collect::<Vec<_>>();
    let rebuilt=RelationBaseWitness::build_with_occurrence_handles_and_schema_binding(RevisionId::new(2),relation,&expected_rows,&expected_handles,ty.clone(),&context,&registry,Some(source.schema_binding())).unwrap();
    assert!(receipt.successor().certifies_live_reconstruction(&rebuilt));assert_eq!(receipt.successor().occurrence_handles_in_logical_order(),expected_handles);
    assert!(source.certify_borrowed_live_rows(rows.iter(),&ty,&context,&registry).unwrap());
    println!("TIME,{elapsed}");emit("heap",h0,h1);emit("persistent",d0.persistent,d1.persistent);emit("metadata",d0.metadata,d1.metadata);emit("scratch",d0.history_scratch,d1.history_scratch);emit("value",d0.value,d1.value);println!("ORACLE,PASS");
}
