use cfmd_allocator::{AllocationSnapshot, HeapProbe};
use kernel_persistent::PersistentVec;

#[global_allocator]
static HEAP: HeapProbe = HeapProbe;

fn report(phase: &str, before: AllocationSnapshot, after: AllocationSnapshot, elapsed: f64) {
    println!(
        "CONT1036_PERSISTENT phase={phase} alloc={} grow={} shrink={} free={} bytes={} live_before={} live_after={} peak={} seconds={elapsed:.6}",
        after.allocations - before.allocations,
        after.grows - before.grows,
        after.shrinks - before.shrinks,
        after.frees - before.frees,
        after.requested_bytes - before.requested_bytes,
        before.live_bytes,
        after.live_bytes,
        after.peak_live_bytes
    );
}

fn main() {
    let n = 1_048_576usize;
    let before = HeapProbe::snapshot();
    let start = std::time::Instant::now();
    let mut values: PersistentVec<u64> = (0..n as u64).collect();
    let after = HeapProbe::snapshot();
    report("build", before, after, start.elapsed().as_secs_f64());
    assert_eq!(values.len(), n);
    assert!(values.iter().copied().eq(0..n as u64));
    let pinned = values.clone();
    let before = HeapProbe::snapshot();
    let start = std::time::Instant::now();
    let mut next = n as u64;
    values.resize_with(n + 65_536, || {
        let value = next;
        next += 1;
        value
    });
    let after = HeapProbe::snapshot();
    report(
        "pinned_append",
        before,
        after,
        start.elapsed().as_secs_f64(),
    );
    assert_eq!(pinned.len(), n);
    assert_eq!(values.len(), n + 65_536);
    assert!(pinned.iter().copied().eq(0..n as u64));
    assert!(values.iter().copied().eq(0..(n + 65_536) as u64));
    drop((values, pinned));
    println!("CONT1036_PERSISTENT PASS n={n}");
}
