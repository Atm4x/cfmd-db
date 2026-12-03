//! Matched field incidence component probe; exact oracle outside measured phase.
use cfmd_allocator::{AllocationSnapshot, HeapProbe, KernelAllocationCensus};
use kernel_model::{ModelFields, Value};
use kernel_types::{EntityId, SemanticId};
use std::{collections::{BTreeMap,BTreeSet}, time::Instant};
#[global_allocator]
static HEAP: HeapProbe = HeapProbe;
type Key=(SemanticId,EntityId);
fn field(i:u128)->SemanticId { SemanticId::new(106500+i) }
fn owner(i:u128)->EntityId { EntityId::new(100000+i) }
fn target(i:u128,fanout:u128)->EntityId { EntityId::new(1+i%fanout) }
fn add(m:&mut BTreeMap<Key,Value>,i:u128,fanout:u128) {
    m.insert((field(1),owner(i)),Value::LiveEntityRef{entity_type:field(10),id:target(i,fanout)});
    m.insert((field(2),owner(i)),Value::HistoricalEntityId{entity_type:field(10),id:target(i,fanout)});
    if i%2==0 {m.insert((field(3),owner(i)),Value::I64(i as i64));}
}
fn oracle(actual:&ModelFields,expected:&BTreeMap<Key,Value>) {
    assert_eq!(actual.len(),expected.len()); assert!(actual.iter().eq(expected.iter()));
    let mut owners=BTreeMap::<EntityId,BTreeSet<SemanticId>>::new();
    let mut refs=BTreeMap::<(SemanticId,EntityId),BTreeSet<Key>>::new();
    for (k,v) in expected {
        owners.entry(k.1).or_default().insert(k.0);
        v.visit_typed_entity_references(&mut |t,id|{refs.entry((t,id)).or_default().insert(*k);});
    }
    assert!(actual.field_owners().eq(owners.keys()));
    for (id,fields) in owners {assert_eq!(actual.owner_field_count(id),fields.len());assert!(actual.owner_field_ids1062(id).eq(fields.iter()));}
    for ((ty,id),coords) in refs {assert_eq!(actual.typed_entity_reference_coordinate_count(ty,id),coords.len());assert!(actual.typed_entity_reference_coordinates(ty,id).eq(coords.iter()));}
}
fn emit(name:&str,a:AllocationSnapshot,b:AllocationSnapshot) {
    println!("DOMAIN,{name},{},{},{},{},{},{},{},{}",b.allocations-a.allocations,b.grows-a.grows,b.shrinks-a.shrinks,b.frees-a.frees,b.requested_bytes-a.requested_bytes,a.live_bytes,b.live_bytes,b.peak_live_bytes);
}
fn main(){
    let a=std::env::args().collect::<Vec<_>>();let mode=&a[1];let scenario=&a[2];let n=a[3].parse::<u128>().unwrap();assert!(n>=128);
    let fanout=match scenario.as_str(){"short"=>n,"shared"=>64,_=>panic!("scenario")};
    let mut original=BTreeMap::new();let mut expected=BTreeMap::new();let mut writes=BTreeMap::<Key,Option<Value>>::new();
    if mode=="sparse" {
        for i in 0..n {add(&mut original,i,fanout);}
        expected=original.clone();
        for j in 0..16 {let i=j*n/16;
            let key=(field(1),owner(i));let v=Value::LiveEntityRef{entity_type:field(11),id:target(i+1,fanout)};expected.insert(key,v.clone());writes.insert(key,Some(v));
            let key=(field(2),owner(i));expected.remove(&key);writes.insert(key,None);
            let key=(field(4),owner(i));let v=Value::I64(-(i as i64)-1);expected.insert(key,v.clone());writes.insert(key,Some(v));
        }
    } else {
        for i in 0..n {add(&mut expected,i,fanout);}
        if mode=="bulk" {writes.extend(expected.iter().map(|(k,v)|(*k,Some(v.clone()))));} else {assert_eq!(mode,"cold");}
    }
    let pinned=ModelFields::from(original.clone());
    let cold=if mode=="cold" {Some(expected.clone())} else {None};
    let h0=HeapProbe::snapshot();let d0=KernelAllocationCensus::snapshot();let t=Instant::now();
    let actual=if let Some(cold)=cold {ModelFields::from(cold)} else {
        let mut result=pinned.clone();
        #[cfg(not(cont1065_bulk))]
        result.apply_writes1063(writes.iter().map(|(k,v)|(*k,v.as_ref())));
        #[cfg(cont1065_bulk)]
        result.apply_canonical_writes_in1065(writes.iter().map(|(k,v)|(*k,v.as_ref())),cfmd_allocator::MetadataAllocation);
        result
    };
    let elapsed=t.elapsed().as_nanos();let h1=HeapProbe::snapshot();let d1=KernelAllocationCensus::snapshot();
    oracle(&actual,&expected);oracle(&pinned,&original);
    // Explicitly reject stale reverse incidence on removed or retargeted coordinates.
    if mode=="sparse" {for j in 0..16 {let i=j*n/16;let key1=(field(1),owner(i));let key2=(field(2),owner(i));assert!(!actual.typed_entity_reference_coordinates(field(10),target(i,fanout)).any(|k| *k==key1||*k==key2));}}
    println!("TIME,{elapsed}");emit("heap",h0,h1);emit("persistent",d0.persistent,d1.persistent);emit("metadata",d0.metadata,d1.metadata);emit("scratch",d0.history_scratch,d1.history_scratch);emit("value",d0.value,d1.value);
    drop(actual);println!("ORACLE,PASS");
}
