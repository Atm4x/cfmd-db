use cfmd_fixpoint_stage4_for_differential as baseline;
use kernel_fixpoint as scratch;
use kernel_fixpoint as csr;
use kernel_fixpoint::GroundedAtomId;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::hint::black_box;
use std::time::Instant;

#[derive(Clone, Copy, Default)]
struct AllocationCounts {
    allocs: usize,
    reallocs: usize,
    bytes: usize,
    live: isize,
    peak: isize,
}
thread_local! {
    static TRACK: Cell<bool> = const { Cell::new(false) };
    static COUNTS: Cell<AllocationCounts> = const { Cell::new(AllocationCounts { allocs: 0, reallocs: 0, bytes: 0, live: 0, peak: 0 }) };
}
struct Observer;
#[global_allocator]
static ALLOCATOR: Observer = Observer;
fn record(mut update: impl FnMut(&mut AllocationCounts)) {
    let _ = TRACK.try_with(|active| {
        if active.get() {
            let _ = COUNTS.try_with(|count| {
                let mut value = count.get();
                update(&mut value);
                value.peak = value.peak.max(value.live);
                count.set(value);
            });
        }
    });
}
unsafe impl GlobalAlloc for Observer {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            record(|c| {c.allocs += 1; c.bytes += layout.size(); c.live += layout.size() as isize;});
        }
        p
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc_zeroed(layout) };
        if !p.is_null() {
            record(|c| {c.allocs += 1; c.bytes += layout.size(); c.live += layout.size() as isize;});
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        record(|c| c.live -= layout.size() as isize);
        unsafe { System.dealloc(p, layout) }
    }
    unsafe fn realloc(&self, p: *mut u8, old: Layout, new_size: usize) -> *mut u8 {
        let out = unsafe { System.realloc(p, old, new_size) };
        if !out.is_null() {
            record(|c| {
                c.reallocs += 1; c.bytes += new_size;
                c.live += new_size as isize - old.size() as isize;
            });
        }
        out
    }
}
fn count(mut f: impl FnMut()) -> AllocationCounts {
    f();
    COUNTS.with(|x| x.set(AllocationCounts::default()));
    TRACK.with(|x| { assert!(!x.replace(true)); });
    f();
    TRACK.with(|x| x.set(false));
    COUNTS.with(Cell::get)
}
fn median_times(funcs: &mut [Box<dyn FnMut() + '_>], iterations: usize) -> Vec<u128> {
    for func in funcs.iter_mut() { func(); }
    let mut samples: [Vec<u128>; 4] = std::array::from_fn(|_| Vec::new());
    for round in 0..13 {
        let order = match round % 4 {
            0 => [0,1,2,3],
            1 => [3,2,1,0],
            2 => [1,3,0,2],
            _ => [2,0,3,1],
        };
        for i in order {
            let start = Instant::now();
            for _ in 0..iterations { funcs[i](); }
            samples[i].push(start.elapsed().as_nanos() / iterations as u128);
        }
    }
    samples.iter_mut().map(|values| {
        values.sort_unstable();
        values[values.len()/2]
    }).collect()
}

#[derive(Clone)]
struct Rule { body: Vec<usize>, head: usize, coefficient: u64 }
struct Fixture { n: usize, seed: Vec<u64>, rules: Vec<Rule> }
fn fixture(shape: &str, n: usize) -> Fixture {
    let mut seed = vec![0; n];
    seed[0] = 1;
    let mut rules = Vec::new();
    match shape {
        "chain" | "cycle" => {
            for i in 1..n { rules.push(Rule {body: vec![i-1], head: i, coefficient: 1}); }
            if shape == "cycle" { rules.push(Rule {body: vec![n-1], head: 0, coefficient: 1}); }
        }
        "fanout" => for i in 1..n {rules.push(Rule {body: vec![0], head: i, coefficient: 1}); },
        "duplicate" => for i in 1..n {
            rules.push(Rule {body: vec![0,0], head: i, coefficient: 2});
            rules.push(Rule {body: vec![0], head: i, coefficient: 1});
        },
        "sparse_dead" => for i in 2..n { rules.push(Rule {body: vec![i-1], head: i, coefficient: 1}); },
        "dag8" => for i in 1..n {
            for j in i.saturating_sub(8)..i { rules.push(Rule {body: vec![j], head: i, coefficient: 1}); }
        },
        _ => panic!("unknown fixture"),
    }
    Fixture {n,seed,rules}
}
fn build_base(f: &Fixture) -> baseline::PositiveBagProgram {
    baseline::PositiveBagProgram::new(f.n, f.seed.clone(), f.rules.iter().map(|r|baseline::PositiveBagRule::new(r.body.iter().copied().map(GroundedAtomId::new),GroundedAtomId::new(r.head),r.coefficient)).collect()).unwrap()
}
fn build_scratch(f: &Fixture) -> scratch::PositiveBagProgram {
    scratch::PositiveBagProgram::new(f.n, f.seed.clone(), f.rules.iter().map(|r|scratch::PositiveBagRule::new(r.body.iter().copied().map(GroundedAtomId::new),GroundedAtomId::new(r.head),r.coefficient)).collect()).unwrap()
}
fn build_csr(f: &Fixture) -> csr::PositiveBagProgram {
    csr::PositiveBagProgram::new(f.n, f.seed.clone(), f.rules.iter().map(|r|csr::PositiveBagRule::new(r.body.iter().copied().map(GroundedAtomId::new),GroundedAtomId::new(r.head),r.coefficient)).collect()).unwrap()
}
fn main() {
    println!("shape,n,operation,stage4_alloc,stage5_cold_alloc,stage5_warm_alloc,stage5_prepared_alloc,stage4_realloc,stage5_cold_realloc,stage5_warm_realloc,stage5_prepared_realloc,stage4_bytes,stage5_cold_bytes,stage5_warm_bytes,stage5_prepared_bytes,stage4_peak,stage5_cold_peak,stage5_warm_peak,stage5_prepared_peak,stage4_ns,stage5_cold_ns,stage5_warm_ns,stage5_prepared_ns");
    for shape in ["chain", "cycle", "fanout", "duplicate", "sparse_dead", "dag8"] {
        for n in [32, 128, 512] {
            let f = fixture(shape, n);
            let a = build_base(&f);
            let b = build_scratch(&f);
            let c = build_csr(&f);
            let ca = baseline::solve_positive_bag(&a).unwrap();
            let cb = scratch::solve_positive_bag(&b).unwrap();
            let cc = csr::solve_positive_bag(&c).unwrap();
            assert_eq!(format!("{:?}",ca.multiplicities()),format!("{:?}",cb.multiplicities()));
            assert_eq!(format!("{:?}",ca.multiplicities()),format!("{:?}",cc.multiplicities()));
            for task in ["solve", "check"] {
                let mut workspace = csr::PositiveBagWorkspace::new();
                let mut prepared = csr::PreparedPositiveBag::new(&c).unwrap();
                let mut funcs: Vec<Box<dyn FnMut() + '_>> = vec![
                    Box::new(|| if task == "solve" {black_box(baseline::solve_positive_bag(black_box(&a)).unwrap());} else {baseline::check_positive_bag(black_box(&a),black_box(&ca)).unwrap();}),
                    Box::new(|| if task == "solve" {black_box(scratch::solve_positive_bag(black_box(&b)).unwrap());} else {scratch::check_positive_bag(black_box(&b),black_box(&cb)).unwrap();}),
                    Box::new(|| if task == "solve" {black_box(csr::solve_positive_bag_with_workspace(black_box(&c), &mut workspace).unwrap());} else {csr::check_positive_bag_with_workspace(black_box(&c),black_box(&cc), &mut workspace).unwrap();}),
                    Box::new(|| if task == "solve" {black_box(prepared.solve().unwrap());} else {prepared.check(black_box(&cc)).unwrap();}),
                ];
                let mut allocations = Vec::new();
                for fun in &mut funcs { allocations.push(count(fun)); }
                let times = median_times(&mut funcs, if n >= 512 {40} else if n >= 128 {100} else {250});
                print!("{shape},{n},{task}");
                for arr in [&allocations] {for x in arr {print!(",{}",x.allocs);}}
                for arr in [&allocations] {for x in arr {print!(",{}",x.reallocs);}}
                for arr in [&allocations] {for x in arr {print!(",{}",x.bytes);}}
                for arr in [&allocations] {for x in arr {print!(",{}",x.peak);}}
                for x in times {print!(",{x}");}
                println!();
            }
        }
    }
}
