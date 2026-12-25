use cfmd_allocator::{AllocationSnapshot, HeapProbe, KernelAllocationCensus, MetadataAllocation};
use kernel_persistent::PersistentOrdMap;
use std::{collections::BTreeMap, time::Instant};

#[global_allocator]
static HEAP: HeapProbe = HeapProbe;

type Key = [u128; 4];
type Value = [u8; 48];
fn key(group: u128, id: usize) -> Key {
    [group, 11, 23, id as u128]
}
fn value(id: usize, salt: u8) -> Value {
    let mut v = [salt; 48];
    v[..8].copy_from_slice(&(id as u64).to_le_bytes());
    v
}
fn emit(name: &str, a: AllocationSnapshot, b: AllocationSnapshot) {
    println!(
        "DOMAIN,{name},{},{},{},{},{},{},{},{},{}",
        b.allocations - a.allocations,
        b.grows - a.grows,
        b.shrinks - a.shrinks,
        b.frees - a.frees,
        b.requested_bytes - a.requested_bytes,
        a.live_bytes,
        b.live_bytes,
        b.peak_live_bytes,
        b.adopted_bytes - a.adopted_bytes
    );
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let (mode, scenario, n, width) = (
        args[1].as_str(),
        args[2].as_str(),
        args[3].parse::<usize>().unwrap(),
        args[4].parse::<usize>().unwrap(),
    );
    assert!(n >= width && width > 0);
    let initial: Vec<_> = (0..4)
        .flat_map(|g| (0..n).map(move |i| (key(g, i * 2), value(i, g as u8))))
        .collect();
    let original = PersistentOrdMap::from_sorted_unique_owned(initial.clone()).unwrap();
    let truth = initial.into_iter().collect::<BTreeMap<_, _>>();
    let mut edits = Vec::with_capacity_in(width * 4, MetadataAllocation);
    for group in 0..4u128 {
        for i in 0..width {
            let slot = match scenario {
                "suffix" => n * 2 + i,
                "interleave" => (i * n / width) * 2 + 1,
                "mixed" => (i * n / width) * 2 + (i % 2),
                _ => panic!("scenario"),
            };
            edits.push((key(group, slot), value(slot, 83)));
        }
    }
    assert!(edits.windows(2).all(|p| p[0].0 < p[1].0));
    let mut expected = truth.clone();
    expected.extend(edits.iter().copied());
    let mut candidate = original.clone();
    let h0 = HeapProbe::snapshot();
    let d0 = KernelAllocationCensus::snapshot();
    let t = Instant::now();
    match mode {
        "scalar" => {
            for &(k, v) in &edits {
                candidate.insert(k, v);
            }
        }
        "batch" => assert!(candidate.upsert_sorted_by1064(&edits, |_, _, v| *v)),
        _ => panic!("mode"),
    }
    let elapsed = t.elapsed().as_nanos();
    let h1 = HeapProbe::snapshot();
    let d1 = KernelAllocationCensus::snapshot();
    assert_eq!(candidate.len(), expected.len());
    assert!(candidate.iter().eq(expected.iter()));
    assert!(original.iter().eq(truth.iter()));
    for (rank, (k, v)) in expected.iter().enumerate() {
        assert_eq!(candidate.rank_of(k), Some(rank));
        assert_eq!(candidate.key_at_rank(rank), Some(k));
        assert_eq!(candidate.get(k), Some(v));
    }
    drop(candidate);
    let h2 = HeapProbe::snapshot();
    println!("TIME,{elapsed}");
    emit("heap", h0, h1);
    emit("persistent", d0.persistent, d1.persistent);
    emit("metadata", d0.metadata, d1.metadata);
    emit("history", d0.history, d1.history);
    emit("history_scratch", d0.history_scratch, d1.history_scratch);
    println!("RELEASE,{}", h2.live_bytes as i128 - h0.live_bytes as i128);
    println!("ORACLE,PASS");
}
