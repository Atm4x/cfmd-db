use cfmd_allocator::{HeapProbe, KernelAllocationCensus};
use kernel_model::{ModelFields, Value};
use kernel_types::{EntityId, SemanticId};
use std::{
    collections::{BTreeMap, BTreeSet},
    hint::black_box,
    time::Instant,
};
#[global_allocator]
static HEAP: HeapProbe = HeapProbe;
fn key(i: u128) -> (SemanticId, EntityId) {
    (SemanticId::new(106201), EntityId::new(i + 1))
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let n: u128 = args[1].parse().unwrap();
    let loops: usize = args[2].parse().unwrap();
    assert!(n >= 4096 && loops > 0);
    let base = ModelFields::from(
        (0..256)
            .map(|i| (key(i), Value::I64(i as i64)))
            .collect::<BTreeMap<_, _>>(),
    );
    let mut source = base.clone();
    for i in 256..n {
        source.insert(key(i), Value::I64(i as i64));
    }
    for i in 0..16 {
        source.insert(key(i), Value::I64(-1));
    }
    for i in 16..32 {
        source.remove(&key(i));
    }
    let mut target = source.clone();
    for i in 0..4 {
        target.insert(key(i), Value::I64(i as i64));
    }
    for i in 16..20 {
        target.insert(key(i), Value::I64(i as i64));
    }
    for i in 32..36 {
        target.remove(&key(i));
    }
    for i in n / 2..n / 2 + 4 {
        target.insert(key(i), Value::F64Bits(0x8000000000000000));
    }
    for i in n - 8..n - 4 {
        target.remove(&key(i));
    }
    for i in n..n + 4 {
        target.insert(key(i), Value::I64(-1));
    }
    assert!(source.shares_base_with(&target));
    let mut checksum = 0u128;
    let a = HeapProbe::snapshot();
    let da = KernelAllocationCensus::snapshot();
    let t = Instant::now();
    for _ in 0..loops {
        source.visit_exact_changes(&target, |k, before, after| {
            black_box(before);
            black_box(after);
            checksum = checksum.wrapping_add(k.1.raw());
        });
    }
    let elapsed = t.elapsed().as_nanos();
    let b = HeapProbe::snapshot();
    let db = KernelAllocationCensus::snapshot();
    black_box(checksum);
    let source_values: BTreeMap<_, _> = source.iter().map(|(k, v)| (*k, v.clone())).collect();
    let target_values: BTreeMap<_, _> = target.iter().map(|(k, v)| (*k, v.clone())).collect();
    let keys = source_values
        .keys()
        .chain(target_values.keys())
        .copied()
        .collect::<BTreeSet<_>>();
    let expected: Vec<_> = keys
        .into_iter()
        .filter_map(|k| {
            let a = source_values.get(&k);
            let b = target_values.get(&k);
            (a != b).then(|| (k, a.cloned(), b.cloned()))
        })
        .collect();
    let mut actual = Vec::new();
    source.visit_exact_changes(&target, |k, a, b| actual.push((*k, a.cloned(), b.cloned())));
    assert_eq!(actual, expected);
    assert_eq!(actual.len(), 24);
    assert_eq!(
        checksum,
        expected.iter().map(|(k, _, _)| k.1.raw()).sum::<u128>() * loops as u128
    );
    println!(
        "RESULT,{n},{loops},{elapsed},{},{},{},{},{},{},{},{},{},{}",
        b.allocations - a.allocations,
        b.grows - a.grows,
        b.requested_bytes - a.requested_bytes,
        b.live_bytes as i128 - a.live_bytes as i128,
        b.peak_live_bytes,
        db.metadata.requested_bytes - da.metadata.requested_bytes,
        db.persistent.requested_bytes - da.persistent.requested_bytes,
        db.value.requested_bytes - da.value.requested_bytes,
        db.persistent.live_bytes as i128 - da.persistent.live_bytes as i128,
        db.persistent.peak_live_bytes
    );
    println!("ORACLE,PASS");
}
