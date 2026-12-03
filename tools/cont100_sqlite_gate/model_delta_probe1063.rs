//! Controlled component comparison. Source/target setup and exact oracle are outside measurement.
use cfmd_allocator::{AllocationSnapshot, HeapProbe, KernelAllocationCensus};
use kernel_durability::DurableModelDelta;
use kernel_model::{DatabaseState, Value};
use kernel_types::{EntityId, SemanticId};
use std::{hint::black_box, time::Instant};
#[global_allocator]
static HEAP: HeapProbe = HeapProbe;
fn id(i: u128) -> EntityId { EntityId::new(i + 1) }
fn kind(i: u128) -> SemanticId { SemanticId::new(106300 + i) }
fn field_value(i: u128, shift: u128) -> Value {
    Value::Seq(vec![Value::I64(i as i64), Value::LiveEntityRef {entity_type: kind(0), id:id((i+shift)%64)},
        Value::HistoricalEntityId {entity_type: kind(1), id:id((i+shift)%64)}].into())
}
fn add(state: &mut DatabaseState, i: u128) {
    state.model.carriers.entry(kind(0)).or_default().insert(id(i));
    state.lifecycle.entities.insert(id(i)); state.lifecycle.roots.insert(id(i));
    state.model.fields.insert((kind(2), id(i)), field_value(i, 0));
    state.model.fields.insert((kind(3), id(i)), Value::I64(i as i64));
}
fn emit(domain: &str, before: AllocationSnapshot, after: AllocationSnapshot) {
    println!("DOMAIN,{domain},{},{},{},{},{},{},{},{}", after.allocations-before.allocations,
        after.grows-before.grows, after.shrinks-before.shrinks, after.frees-before.frees,
        after.requested_bytes-before.requested_bytes, after.live_bytes as i128-before.live_bytes as i128,
        after.live_bytes, after.peak_live_bytes);
}
fn main() {
    let a: Vec<_> = std::env::args().collect();
    let mode=&a[1]; let scenario=&a[2]; let n=a[3].parse::<u128>().unwrap(); let loops=a[4].parse::<usize>().unwrap();
    assert!(n>=128 && loops>0);
    let mut source=DatabaseState::default();
    let mut target;
    if scenario=="bulk" {
        target=source.clone(); for i in 0..n { add(&mut target, i); }
    } else {
        assert_eq!(scenario,"sparse");
        for i in 0..n { add(&mut source, i); }
        target=source.clone();
        for i in 0..16 {
            let j=i*n/16;
            target.model.fields.insert((kind(2),id(j)),field_value(j,3));
            target.model.fields.remove(&(kind(3),id(j)));
            target.model.fields.insert((kind(4),id(j)),Value::I64(-(j as i64)-1));
        }
        for i in n..n+16 { add(&mut target, i); }
    }
    let forward=DurableModelDelta::between(&source,&target);
    let inverse=forward.complement_from_source(&source);
    assert_eq!(inverse,DurableModelDelta::between(&target,&source));
    let mut check=source.clone(); forward.apply_to(&mut check); assert_eq!(check,target);
    inverse.apply_to(&mut check); assert_eq!(check,source); drop(check);
    let h0=HeapProbe::snapshot();let d0=KernelAllocationCensus::snapshot();let t=Instant::now();
    for _ in 0..loops {
        match mode.as_str() {
            "apply" => {let mut candidate=source.clone();forward.apply_to(&mut candidate);black_box(&candidate);},
            "pair_owned" => {assert_eq!(black_box(DurableModelDelta::between(&source,&target)),forward);
                assert_eq!(black_box(forward.complement_from_source(&source)),inverse);},
            #[cfg(cont1063)]
            "pair_borrowed" => {assert!(black_box(forward.certifies_canonical_pair1063(&inverse,source.non_relation_view())));},
            _ => panic!("unknown mode"),
        }
    }
    let ns=t.elapsed().as_nanos();let h1=HeapProbe::snapshot();let d1=KernelAllocationCensus::snapshot();
    println!("RESULT,{mode},{scenario},{n},{loops},{ns},{},{}",forward.fields.len(),forward.carriers.len());
    emit("heap",h0,h1);emit("metadata",d0.metadata,d1.metadata);emit("persistent",d0.persistent,d1.persistent);
    emit("value",d0.value,d1.value);emit("scratch",d0.history_scratch,d1.history_scratch);
    println!("ORACLE,PASS");
}
