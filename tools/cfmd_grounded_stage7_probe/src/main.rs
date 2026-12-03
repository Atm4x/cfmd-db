use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::hint::black_box;
use std::time::{Duration, Instant};
use cfmd_grounded_stage6_baseline as base;
use kernel_grounded_closure as optimized;

struct TrackingAllocator;
thread_local! {
    static TRACKING: Cell<bool> = const { Cell::new(false) };
    static ALLOCS: Cell<usize> = const { Cell::new(0) };
    static REALLOCS: Cell<usize> = const { Cell::new(0) };
    static DEALLOCS: Cell<usize> = const { Cell::new(0) };
    static BYTES: Cell<usize> = const { Cell::new(0) };
}

#[global_allocator]
static GLOBAL: TrackingAllocator = TrackingAllocator;
unsafe impl GlobalAlloc for TrackingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        TRACKING.try_with(|v| { if v.get() {
            ALLOCS.with(|c| c.set(c.get() + 1));
            BYTES.with(|c| c.set(c.get().saturating_add(layout.size())));
        }}).ok();
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        TRACKING.try_with(|v| { if v.get() { DEALLOCS.with(|c| c.set(c.get() + 1)); } }).ok();
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        TRACKING.try_with(|v| { if v.get() {
            REALLOCS.with(|c| c.set(c.get() + 1));
            BYTES.with(|c| c.set(c.get().saturating_add(size)));
        } }).ok();
        unsafe { System.realloc(ptr, layout, size) }
    }
}

#[derive(Clone, Copy, Default, Debug)]
struct Snapshot { alloc: usize, realloc: usize, dealloc: usize, bytes: usize }
fn measured<F: FnOnce() -> T, T>(f: F) -> (T, Snapshot, Duration) {
    TRACKING.with(|v| assert!(!v.get()));
    ALLOCS.with(|c| c.set(0));
    REALLOCS.with(|c| c.set(0));
    DEALLOCS.with(|c| c.set(0));
    BYTES.with(|c| c.set(0));
    let start = Instant::now();
    TRACKING.with(|v| v.set(true));
    let result = black_box(f());
    TRACKING.with(|v| v.set(false));
    let elapsed = start.elapsed();
    let snap = Snapshot {
        alloc: ALLOCS.with(Cell::get),
        realloc: REALLOCS.with(Cell::get),
        dealloc: DEALLOCS.with(Cell::get),
        bytes: BYTES.with(Cell::get),
    };
    (result, snap, elapsed)
}

#[derive(Clone)]
struct Fixture { n: usize, seeds: Vec<usize>, rules: Vec<(Vec<usize>, usize, bool)> }
fn fixture(kind: &str, n: usize) -> Fixture {
    let mut rules = Vec::new();
    let mut seeds = vec![0];
    match kind {
        "chain" => for i in 1..n { rules.push((vec![i-1], i, true)); },
        "cycle" => { seeds.clear(); for i in 0..n { rules.push((vec![i], (i+1)%n, true)); } },
        "fanout" => for i in 1..n { rules.push((vec![0], i, true)); },
        "dense8" => for i in 1..n { for j in 0..8.min(i) { rules.push((vec![i-1-j], i, true)); } },
        "sparse_dead" => { seeds.clear(); for i in 1..n { rules.push((vec![i-1], i, i%4==0)); } },
        "isolated" => { },
        "mixed" => { for i in 1..n { rules.push((vec![i-1], i, i%3!=0)); } },
        _ => panic!("unknown fixture"),
    }
    Fixture { n, seeds, rules }
}
fn base_program(f: &Fixture) -> base::GroundedProgram {
    base::GroundedProgram::new(f.n, f.seeds.iter().copied().map(base::GroundedAtomId::new), f.rules.iter().map(|(body,head,enabled)| {
        let atoms = body.iter().copied().map(base::GroundedAtomId::new);
        if *enabled { base::GroundedRule::new(atoms, base::GroundedAtomId::new(*head)) }
        else { base::GroundedRule::disabled(atoms, base::GroundedAtomId::new(*head)) }
    }).collect()).unwrap()
}
fn opt_program(f: &Fixture) -> optimized::GroundedProgram {
    optimized::GroundedProgram::new(f.n, f.seeds.iter().copied().map(optimized::GroundedAtomId::new), f.rules.iter().map(|(body,head,enabled)| {
        let atoms = body.iter().copied().map(optimized::GroundedAtomId::new);
        if *enabled { optimized::GroundedRule::new(atoms, optimized::GroundedAtomId::new(*head)) }
        else { optimized::GroundedRule::disabled(atoms, optimized::GroundedAtomId::new(*head)) }
    }).collect()).unwrap()
}
fn same_cert(a: &base::GroundedCertificate, b: &optimized::GroundedCertificate, n: usize) {
    for i in 0..n {
        let x=base::GroundedAtomId::new(i);
        let y=optimized::GroundedAtomId::new(i);
        assert_eq!(a.is_live(x),b.is_live(y),"live mismatch atom {i}");
        assert_eq!(a.rank(x),b.rank(y),"rank mismatch atom {i}");
        assert_eq!(format!("{:?}",a.witness(x)), format!("{:?}",b.witness(y)),"witness mismatch atom {i}");
    }
}
fn differential() {
    let mut rng=1_u64;
    let mut comparisons=0;
    for _ in 0..2500 {
        rng=rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let n=1+(rng as usize%73);
        let mut rules=Vec::new();
        for _ in 0..(n*2) {
            rng=rng.wrapping_mul(6364136223846793005).wrapping_add(1);
            let head=rng as usize%n;
            rng=rng.wrapping_mul(6364136223846793005).wrapping_add(1);
            let bodylen=rng as usize%5;
            let mut body=Vec::new();
            for _ in 0..bodylen {
                rng=rng.wrapping_mul(6364136223846793005).wrapping_add(1);
                body.push(rng as usize%n);
            }
            rng=rng.wrapping_mul(6364136223846793005).wrapping_add(1);
            rules.push((body,head,rng%5!=0));
        }
        let seeds=(0..n).filter(|x| x%7==0).collect();
        let f=Fixture{n,seeds,rules};
        let p0=base_program(&f);let p1=opt_program(&f);
        let i0=base::GroundedIncidenceIndex::compile(&p0);
        let i1=optimized::GroundedIncidenceIndex::compile(&p1);
        let (c0,s0)=base::solve_indexed(&p0,&i0);
        let (c1,s1)=optimized::solve_indexed(&p1,&i1);
        same_cert(&c0,&c1,n);
        let (c2,s2)=optimized::solve_packed_indexed(&p1,&optimized::PackedGroundedIncidenceIndex::compile(&p1));
        same_cert(&c0,&c2,n);
        assert_eq!((s2.incidence_updates,s2.rule_fires),(s0.incidence_updates,s0.rule_fires));
        assert_eq!(base::check(&p0,&c0),Ok(()));
        assert_eq!(optimized::check(&p1,&c1),Ok(()));
        assert_eq!((s0.incidence_updates,s0.rule_fires),(s1.incidence_updates,s1.rule_fires));
        let m0=base::GroundedMaintenance::new(p0).unwrap();
        let m1=optimized::GroundedMaintenance::new(p1).unwrap();
        same_cert(m0.certificate(),m1.certificate(),n);
        comparisons+=1;
    }
    for (kind, n) in [("chain",8193),("cycle",8193),("dense8",1025),("isolated",8193)] {
        let f = fixture(kind, n);
        let p0 = base_program(&f);
        let p1 = opt_program(&f);
        let (c0,_) = base::solve(&p0);
        let (c1,_) = optimized::solve(&p1);
        same_cert(&c0, &c1, n);
        assert_eq!(base::check(&p0,&c0), Ok(()));
        assert_eq!(optimized::check(&p1,&c1), Ok(()));
        comparisons += 1;
    }
    println!("differential_cases={comparisons} PASS, certificate exact rank/witness, maintenance construction, large radix graphs");
}
#[derive(Clone, Copy)]
struct ResultRow { micros: f64, snapshot: Snapshot }
fn bench<T0,T1,F0:Fn() -> T0, F1:Fn() -> T1>(kind:&str, n:usize, stage:&str, f0:F0, f1:F1) {
    let mut r0=Vec::new();let mut r1=Vec::new();
    for i in 0..15 {
        if i%2==0 {
            let (v,a,d)=measured(|| f0()); black_box(v);r0.push(ResultRow{micros:d.as_secs_f64()*1e6,snapshot:a});
            let (v,a,d)=measured(|| f1()); black_box(v);r1.push(ResultRow{micros:d.as_secs_f64()*1e6,snapshot:a});
        } else {
            let (v,a,d)=measured(|| f1()); black_box(v);r1.push(ResultRow{micros:d.as_secs_f64()*1e6,snapshot:a});
            let (v,a,d)=measured(|| f0()); black_box(v);r0.push(ResultRow{micros:d.as_secs_f64()*1e6,snapshot:a});
        }
    }
    r0.sort_by(|a,b| a.micros.total_cmp(&b.micros));
    r1.sort_by(|a,b| a.micros.total_cmp(&b.micros));
    let a=r0[7];let b=r1[7];
    println!("{kind},{n},{stage},{:.3},{:.3},{:.3},{},{},{},{},{},{},{},{}",a.micros,b.micros,a.micros/b.micros,a.snapshot.alloc,a.snapshot.realloc,a.snapshot.bytes,b.snapshot.alloc,b.snapshot.realloc,b.snapshot.bytes,a.snapshot.dealloc,b.snapshot.dealloc);
}
fn bench_all() {
    println!("kind,n,stage,stage6_us,stage7_us,speedup,old_alloc,old_realloc,old_bytes,new_alloc,new_realloc,new_bytes,old_dealloc,new_dealloc");
    for kind in ["chain","cycle","fanout","dense8","sparse_dead","isolated"] {
        for n in [128,512] {
            let f=fixture(kind,n);let p0=base_program(&f);let p1=opt_program(&f);
            bench(kind,n,"index_compile",||base::GroundedIncidenceIndex::compile(black_box(&p0)),||optimized::GroundedIncidenceIndex::compile(black_box(&p1)));
            let i0=base::GroundedIncidenceIndex::compile(&p0);
            let i1=optimized::GroundedIncidenceIndex::compile(&p1);
            bench(kind,n,"packed_compile_vs_old",||base::GroundedIncidenceIndex::compile(black_box(&p0)),||optimized::PackedGroundedIncidenceIndex::compile(black_box(&p1)));
            bench(kind,n,"solve_indexed",||base::solve_indexed(black_box(&p0),black_box(&i0)),||optimized::solve_indexed(black_box(&p1),black_box(&i1)));
            let packed=optimized::PackedGroundedIncidenceIndex::compile(&p1);
            let prepared=optimized::PreparedGroundedClosure::new(&p1);
            bench(kind,n,"prepared_repeated_solve",||base::solve_indexed(black_box(&p0),black_box(&i0)),||prepared.solve());
            bench(kind,n,"solve_packed_indexed",||base::solve_indexed(black_box(&p0),black_box(&i0)),||optimized::solve_packed_indexed(black_box(&p1),black_box(&packed)));
            bench(kind,n,"solve_with_index",||base::solve(black_box(&p0)),||optimized::solve(black_box(&p1)));
            let c0=base::solve_indexed(&p0,&i0).0;let c1=optimized::solve_indexed(&p1,&i1).0;
            bench(kind,n,"check",||base::check(black_box(&p0),black_box(&c0)),||optimized::check(black_box(&p1),black_box(&c1)));
            bench(kind,n,"maintenance_new",||base::GroundedMaintenance::new(black_box(p0.clone())),||optimized::GroundedMaintenance::new(black_box(p1.clone())));
        }
    }
}
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("differential")=> differential(),
        Some("bench")=>bench_all(),
        _=>{ differential();bench_all(); },
    }
}
