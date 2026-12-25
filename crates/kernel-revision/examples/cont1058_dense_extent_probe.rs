use cfmd_allocator::{HeapProbe, KernelAllocationCensus, MetadataAllocation};
use kernel_identity::{DenseEntityIds, DenseEntitySet};
use kernel_types::EntityId;
use std::time::Instant;
#[global_allocator]
static HEAP: HeapProbe = HeapProbe;
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let n: usize = args[2].parse().unwrap();
    assert!(n >= 128 && n.is_multiple_of(64));
    let entities: Vec<_> = (0..n + 128).map(|i| EntityId::new(i as u128 + 1)).collect();
    let ids = DenseEntityIds::compile_ordered(entities.iter()).unwrap();
    let mut source = DenseEntitySet::with_capacity(n);
    for entity in &entities[..n] {
        source.insert(ids.local(*entity).unwrap());
    }
    let mut target = source.clone();
    let before = HeapProbe::snapshot();
    let domains = KernelAllocationCensus::snapshot();
    let start = Instant::now();
    let edits = (0..16)
        .map(|i| (i * (n / 16), false))
        .chain((n..n + 128).map(|i| (i, true)))
        .map(|(i, present)| (ids.local(entities[i]).unwrap(), present));
    match args[1].as_str() {
        "scalar" => {
            for (local, present) in edits {
                if present {
                    target.insert(local);
                } else {
                    assert!(target.remove(local));
                }
            }
        }
        "batch" => {
            let mut changes = Vec::with_capacity_in(144, MetadataAllocation);
            changes.extend(edits);
            target.apply_distinct_changes1058(&mut changes).unwrap();
        }
        _ => panic!("scalar or batch"),
    }
    let ns = start.elapsed().as_nanos();
    let after = HeapProbe::snapshot();
    let after_domains = KernelAllocationCensus::snapshot();
    let emit = |domain: &str,
                a: cfmd_allocator::AllocationSnapshot,
                b: cfmd_allocator::AllocationSnapshot| {
        println!(
            "METRIC,{domain},{ns},{},{},{},{},{},{},{},{}",
            b.allocations - a.allocations,
            b.grows - a.grows,
            b.shrinks - a.shrinks,
            b.frees - a.frees,
            b.requested_bytes - a.requested_bytes,
            a.live_bytes,
            b.live_bytes,
            b.peak_live_bytes
        )
    };
    emit("heap", before, after);
    macro_rules! domains { ($($d:ident),*) => { $( emit(stringify!($d),domains.$d,after_domains.$d); )* } }
    domains!(
        persistent,
        native,
        physical,
        metadata,
        history,
        history_scratch,
        journal,
        codec,
        value
    );
    assert_eq!(source.len(), n);
    assert_eq!(target.len(), n + 128 - 16);
    for (i, entity) in entities.iter().enumerate() {
        let local = ids.local(*entity).unwrap();
        assert_eq!(source.contains(local), i < n);
        assert_eq!(target.contains(local), i >= n || i % (n / 16) != 0);
    }
    assert_eq!(target.iter().count(), target.len());
    println!("ORACLE,PASS");
}
