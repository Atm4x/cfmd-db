use cfmd_allocator::{HeapProbe, KernelAllocationCensus};
use kernel_persistent::PersistentOrdMap;
use std::{fmt::Debug, hint::black_box, time::Instant};
#[global_allocator]
static HEAP: HeapProbe = HeapProbe;
fn phase<T>(name: &str, f: impl FnOnce() -> T) -> T {
    let h = HeapProbe::snapshot();
    let p = KernelAllocationCensus::snapshot().persistent;
    let t = Instant::now();
    let r = f();
    let ns = t.elapsed().as_nanos();
    let end = HeapProbe::snapshot();
    let pe = KernelAllocationCensus::snapshot().persistent;
    for (d, a, b) in [("heap", h, end), ("persistent", p, pe)] {
        println!(
            "PHASE,{name},{d},{ns},{},{},{},{},{},{}",
            b.allocations - a.allocations,
            b.grows - a.grows,
            b.requested_bytes - a.requested_bytes,
            b.live_bytes as i128 - a.live_bytes as i128,
            b.live_bytes,
            b.peak_live_bytes
        );
    }
    r
}
fn check<K: Ord + Clone + Debug>(n: usize, make: impl Fn(usize) -> K) {
    let a = PersistentOrdMap::from_sorted_unique_owned((0..n).map(|i| (make(i * 2), i)).collect())
        .unwrap();
    let b = PersistentOrdMap::from_sorted_unique_owned((0..n).map(|i| (make(i * 2), i)).collect())
        .unwrap();
    let mut c = b.clone();
    *c.get_mut(&make(0)).unwrap() = n;
    let mut d = a.clone();
    d.remove(&make(2));
    *d.get_mut(&make(12)).unwrap() = n + 1;
    d.insert(make(3), n + 2);
    let repetitions = if n < 8192 { 128 } else { 16 };
    phase("equal_independent", || {
        for _ in 0..repetitions {
            assert!(black_box(&a) == black_box(&b));
        }
    });
    phase("unequal_early", || {
        for _ in 0..repetitions {
            assert!(black_box(&a) != black_box(&c));
        }
    });
    phase("diff_independent", || {
        for _ in 0..repetitions {
            let mut calls = 0;
            a.visit_exact_changes(black_box(&c), |k, x, y| {
                assert_eq!(k, &make(0));
                assert_eq!(x, Some(&0));
                assert_eq!(y, Some(&n));
                calls += 1;
            });
            assert_eq!(calls, 1);
        }
    });
    phase("diff_shared_sparse", || {
        for _ in 0..(repetitions * 32) {
            let mut calls = 0;
            a.visit_exact_changes(black_box(&d), |k, x, y| {
                match calls {
                    0 => {
                        assert_eq!(k, &make(2));
                        assert_eq!(x, Some(&1));
                        assert_eq!(y, None)
                    }
                    1 => {
                        assert_eq!(k, &make(3));
                        assert_eq!(x, None);
                        assert_eq!(y, Some(&(n + 2)))
                    }
                    2 => {
                        assert_eq!(k, &make(12));
                        assert_eq!(x, Some(&6));
                        assert_eq!(y, Some(&(n + 1)))
                    }
                    _ => panic!(),
                };
                calls += 1;
            });
            assert_eq!(calls, 3);
        }
    });
    println!("ORACLE,PASS");
}
fn main() {
    let a: Vec<_> = std::env::args().collect();
    let n = a[1].parse::<usize>().unwrap();
    match a[2].as_str() {
        "u128" => check(n, |i| i as u128),
        "string" => check(n, |i| format!("{i:016}")),
        _ => panic!(),
    }
}
