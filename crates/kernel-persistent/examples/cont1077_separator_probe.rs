use cfmd_allocator::{AllocationSnapshot, HeapProbe, PersistentAllocation};
use kernel_persistent::PersistentOrdMap;
use std::{hint::black_box, time::Instant};
#[global_allocator]
static HEAP: HeapProbe = HeapProbe;
fn emit(name: &str, domain: &str, ns: u128, a: AllocationSnapshot, b: AllocationSnapshot) {
    println!(
        "PHASE,{name},{domain},{ns},{},{},{},{},{},{}",
        b.allocations - a.allocations,
        b.grows - a.grows,
        b.requested_bytes - a.requested_bytes,
        b.live_bytes as i128 - a.live_bytes as i128,
        b.live_bytes,
        b.peak_live_bytes
    );
}
fn phase<T>(name: &str, f: impl FnOnce() -> T) -> T {
    let a = HeapProbe::snapshot();
    let p = PersistentAllocation::snapshot();
    let t = Instant::now();
    let r = f();
    let ns = t.elapsed().as_nanos();
    let b = HeapProbe::snapshot();
    let q = PersistentAllocation::snapshot();
    emit(name, "heap", ns, a, b);
    emit(name, "persistent", ns, p, q);
    r
}
fn probe<K: Ord + Clone + std::fmt::Debug>(n: u64, key: impl Fn(u64) -> K) {
    let entries = (0..n).map(|i| (key(i * 2), i)).collect();
    let map = phase("build", || {
        PersistentOrdMap::from_sorted_unique_owned(entries).unwrap()
    });
    println!(
        "TREE,{},{}",
        map.structural_node_count(),
        map.estimated_heap_bytes()
    );
    let queries = (0..131072u64)
        .map(|i| {
            let raw = (i.wrapping_mul(11400714819323198485).rotate_left(13)) % (2 * n + 3);
            (key(raw), raw)
        })
        .collect::<Vec<_>>();
    let mut sum = 0u64;
    phase("lookup", || {
        for (k, raw) in &queries {
            let got = black_box(map.get(black_box(k))).copied();
            let expected = (*raw < 2 * n && raw % 2 == 0).then_some(raw / 2);
            assert_eq!(got, expected);
            sum = sum.wrapping_add(got.unwrap_or(0));
        }
    });
    phase("rank", || {
        for (k, raw) in &queries {
            let got = black_box(map.rank_before(black_box(k)));
            assert_eq!(got, raw.div_ceil(2).min(n) as usize);
            sum = sum.wrapping_add(got as u64);
        }
    });
    let mut cow = map.clone();
    let updates = (0..1024)
        .map(|i| ((i * 7919) % n, i + 1))
        .collect::<Vec<_>>();
    phase("cow_update", || {
        for (i, v) in &updates {
            let pinned = cow.clone();
            let k = key(i * 2);
            let expected = *pinned.get(&k).unwrap();
            assert_eq!(cow.insert(k.clone(), n + v), Some(expected));
            assert_eq!(pinned.get(&k), Some(&expected));
            assert_eq!(cow.get(&k), Some(&(n + v)));
        }
    });
    phase("cow_insert_remove", || {
        for i in 0..1024 {
            let k = key((i * 7919 % n) * 2 + 1);
            let pinned = cow.clone();
            assert_eq!(cow.insert(k.clone(), i), None);
            assert_eq!(pinned.get(&k), None);
            assert_eq!(cow.remove(&k), Some(i));
        }
    });
    let batch = (0..512u64.min(n))
        .map(|i| (key(i * 2), i + n))
        .collect::<Vec<_>>();
    phase("cow_batch", || {
        for _ in 0..16 {
            let mut b = cow.clone();
            assert!(b.upsert_sorted_by1064(&batch, |_, _, v| *v));
            for (k, v) in &batch {
                assert_eq!(b.get(k), Some(v));
            }
        }
    });
    assert!(
        map.iter()
            .enumerate()
            .all(|(i, (k, v))| *k == key(i as u64 * 2) && *v == i as u64)
    );
    assert_eq!(cow.len(), map.len());
    println!("ORACLE,PASS,{sum}");
}
fn main() {
    let a: Vec<_> = std::env::args().collect();
    let n = a[1].parse().unwrap();
    if a[2] == "u64" {
        probe(n, |i| i)
    } else {
        probe(n, |i| format!("key-{i:016x}"))
    }
}
