use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::collections::BTreeSet;
use std::hint::black_box;
use std::ptr;
use std::time::{Duration, Instant};

use kernel_fixpoint::{
    GroundedAtomId, PositiveBagProgram, PositiveBagRule, ReachabilityProgram,
    check as check_reachability, check_positive_bag, solve as solve_reachability,
    solve_positive_bag,
};
use kernel_types::EntityId;

#[derive(Default, Clone, Copy, Debug)]
struct Counts {
    allocs: u64,
    reallocs: u64,
    frees: u64,
    alloc_bytes: u64,
    free_bytes: u64,
}

thread_local! {
    static TRACKING: Cell<bool> = const { Cell::new(false) };
    static COUNTS: Cell<Counts> = const { Cell::new(Counts { allocs: 0, reallocs: 0, frees: 0, alloc_bytes: 0, free_bytes: 0 }) };
}

struct CountingGlobal;

#[global_allocator]
static GLOBAL_ALLOC: CountingGlobal = CountingGlobal;

unsafe impl GlobalAlloc for CountingGlobal {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            record(|x| {
                x.allocs += 1;
                x.alloc_bytes += layout.size() as u64;
            });
        }
        p
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        record(|x| {
            x.frees += 1;
            x.free_bytes += layout.size() as u64;
        });
        unsafe { System.dealloc(ptr, layout) };
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc_zeroed(layout) };
        if !p.is_null() {
            record(|x| {
                x.allocs += 1;
                x.alloc_bytes += layout.size() as u64;
            });
        }
        p
    }

    unsafe fn realloc(&self, ptr: *mut u8, old: Layout, new_size: usize) -> *mut u8 {
        let p = unsafe { System.realloc(ptr, old, new_size) };
        if !p.is_null() {
            record(|x| {
                x.reallocs += 1;
                x.alloc_bytes += new_size as u64;
                x.free_bytes += old.size() as u64;
            });
        }
        p
    }
}

fn record(update: impl FnOnce(&mut Counts)) {
    let _ = TRACKING.try_with(|active| {
        if active.get() {
            let _ = COUNTS.try_with(|c| {
                let mut v = c.get();
                update(&mut v);
                c.set(v);
            });
        }
    });
}

struct TrackingGuard;
impl TrackingGuard {
    fn start() -> Self {
        COUNTS.with(|c| c.set(Counts::default()));
        TRACKING.with(|t| {
            assert!(!t.replace(true), "nested profiling domain not supported");
        });
        Self
    }

    fn finish(self) -> Counts {
        TRACKING.with(|t| t.set(false));
        let c = COUNTS.with(Cell::get);
        std::mem::forget(self);
        c
    }
}
impl Drop for TrackingGuard {
    fn drop(&mut self) {
        TRACKING.with(|t| t.set(false));
    }
}

#[derive(Clone, Copy)]
struct Sample {
    ns: u128,
    counts: Counts,
}

fn measured<T>(f: impl FnOnce() -> T) -> (T, Sample) {
    let guard = TrackingGuard::start();
    let begin = Instant::now();
    let value = f();
    black_box(&value);
    let elapsed = begin.elapsed();
    let counts = guard.finish();
    (value, Sample { ns: elapsed.as_nanos(), counts })
}

fn median(mut x: Vec<Sample>) -> Sample {
    x.sort_unstable_by_key(|s| s.ns);
    x[x.len() / 2]
}

fn print_sample(label: &str, iterations: usize, sample: Sample) {
    println!("{{\"contour\":\"{label}\",\"nodes\":{iterations},\"ns\":{},\"allocs\":{},\"reallocs\":{},\"frees\":{},\"alloc_bytes\":{},\"free_bytes\":{}}}",
        sample.ns, sample.counts.allocs, sample.counts.reallocs,
        sample.counts.frees, sample.counts.alloc_bytes, sample.counts.free_bytes);
}

fn positive_program(n: usize, cyclic: bool) -> PositiveBagProgram {
    let mut seeds = vec![0; n];
    seeds[0] = 1;
    let mut rules = (1..n)
        .map(|i| PositiveBagRule::new([GroundedAtomId::new(i - 1)], GroundedAtomId::new(i), 1))
        .collect::<Vec<_>>();
    if cyclic {
        rules.push(PositiveBagRule::new(
            [GroundedAtomId::new(n - 1)],
            GroundedAtomId::new(0),
            1,
        ));
    }
    PositiveBagProgram::new(n, seeds, rules).unwrap()
}

fn reachability_program(n: usize) -> ReachabilityProgram {
    ReachabilityProgram {
        universe: (0..n).map(|i| EntityId::new(i as u128)).collect::<BTreeSet<_>>(),
        seeds: [EntityId::new(0)].into_iter().collect(),
        edges: (1..n)
            .map(|i| (EntityId::new((i - 1) as u128), EntityId::new(i as u128)))
            .collect(),
    }
}

fn run(label: &str, nodes: usize, mut op: impl FnMut()) {
    for _ in 0..3 {
        op();
    }
    let samples = (0..11)
        .map(|_| {
            let (_, sample) = measured(|| op());
            sample
        })
        .collect::<Vec<_>>();
    print_sample(label, nodes, median(samples));
}

fn main() {
    let n_values = [32, 128, 512];
    for n in n_values {
        for cyclic in [false, true] {
            let program = positive_program(n, cyclic);
            let cert = solve_positive_bag(&program).unwrap();
            check_positive_bag(&program, &cert).unwrap();
            let tag = if cyclic { "positive_cycle" } else { "positive_chain" };
            run(&format!("{tag}_solve"), n, || {
                let result = solve_positive_bag(black_box(&program)).unwrap();
                black_box(result);
            });
            run(&format!("{tag}_check"), n, || {
                check_positive_bag(black_box(&program), black_box(&cert)).unwrap();
            });
            run(&format!("{tag}_getter_noalloc"), n, || {
                black_box(program.atom_count());
                black_box(program.rules());
                black_box(cert.multiplicities());
            });
        }
        let reach = reachability_program(n);
        let cert = solve_reachability(&reach).unwrap();
        check_reachability(&reach, &cert).unwrap();
        run("reachability_solve", n, || {
            let out = solve_reachability(black_box(&reach)).unwrap();
            black_box(out);
        });
        run("reachability_check", n, || {
            check_reachability(black_box(&reach), black_box(&cert)).unwrap();
        });
    }

    let (data, sample) = measured(|| {
        let mut v: Vec<u64> = Vec::with_capacity(1024);
        for i in 0..1024 { v.push(i); }
        v
    });
    assert_eq!(data.len(), 1024);
    print_sample("global_vec_control", 1024, sample);
    black_box(ptr::addr_of!(data));
    black_box(Duration::ZERO);
}
