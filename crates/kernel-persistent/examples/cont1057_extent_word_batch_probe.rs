use cfmd_allocator::{HeapProbe, KernelAllocationCensus, MetadataAllocation};
use kernel_persistent::PersistentVec;
use std::time::Instant;
#[global_allocator]
static HEAP: HeapProbe = HeapProbe;

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let n: usize = args[2].parse().unwrap();
    assert!(n >= 128 && n.is_multiple_of(64));
    let source = PersistentVec::from_vec(vec![u64::MAX; n / 64]);
    let mut changes: Vec<(usize, bool), MetadataAllocation> = Vec::new_in(MetadataAllocation);
    for i in 0..16 {
        changes.push((i * (n / 16), false));
    }
    changes.extend((n..n + 128).map(|id| (id, true)));
    assert!(changes.windows(2).all(|pair| pair[0].0 < pair[1].0));
    let mut target = source.clone();
    let mut population = n;
    let before = HeapProbe::snapshot();
    let domains = KernelAllocationCensus::snapshot();
    let start = Instant::now();
    match args[1].as_str() {
        "old" => {
            for &(id, present) in &changes {
                let word = id / 64;
                if word >= target.len() {
                    target.resize(word + 1, 0);
                }
                let mask = 1u64 << (id % 64);
                let previous = target[word];
                let next = if present {
                    previous | mask
                } else {
                    previous & !mask
                };
                if next != previous {
                    target.set(word, next);
                }
                population =
                    population + next.count_ones() as usize - previous.count_ones() as usize;
            }
        }
        "batch" => {
            let len = changes.last().unwrap().0 / 64 + 1;
            if target.len() < len {
                target.resize(len, 0);
            }
            for group in changes.chunk_by(|a, b| a.0 / 64 == b.0 / 64) {
                let word = group[0].0 / 64;
                let previous = target[word];
                let mut next = previous;
                for &(id, present) in group {
                    let mask = 1u64 << (id % 64);
                    next = if present { next | mask } else { next & !mask };
                }
                if next != previous {
                    target.set(word, next);
                }
                population =
                    population + next.count_ones() as usize - previous.count_ones() as usize;
            }
        }
        _ => panic!("unknown mode"),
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
    let mut oracle = vec![true; n];
    oracle.resize(n + 128, false);
    for &(id, present) in &changes {
        oracle[id] = present;
    }
    for (id, present) in oracle.into_iter().enumerate() {
        assert_eq!(target[id / 64] & (1u64 << (id % 64)) != 0, present);
    }
    assert_eq!(population, n + 128 - 16);
    assert_eq!(source.len(), n / 64);
    assert!(source.iter().all(|w| *w == u64::MAX));
    println!("ORACLE,PASS");
}
