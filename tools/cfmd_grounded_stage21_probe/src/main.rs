use cfmd_grounded_stage20_baseline as old;
use kernel_grounded_closure as now;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::hint::black_box;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::time::Instant;

struct CounterAlloc;
thread_local! {
    static ENABLED: Cell<bool> = const { Cell::new(false) };
    static ALLOCS: Cell<u64> = const { Cell::new(0) };
    static REALLOCS: Cell<u64> = const { Cell::new(0) };
    static BYTES: Cell<u64> = const { Cell::new(0) };
}
#[cfg(not(feature = "raw"))]
#[global_allocator]
static ALLOC: CounterAlloc = CounterAlloc;
static LIVE: AtomicIsize = AtomicIsize::new(0);
static PEAK: AtomicIsize = AtomicIsize::new(0);
fn account(delta: isize) {
    let current = LIVE.fetch_add(delta, Ordering::Relaxed) + delta;
    PEAK.fetch_max(current, Ordering::Relaxed);
}
unsafe impl GlobalAlloc for CounterAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if ENABLED.try_with(Cell::get).unwrap_or(false) {
            ALLOCS.with(|x| x.set(x.get() + 1));
            BYTES.with(|x| x.set(x.get() + layout.size() as u64));
        }
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            account(layout.size() as isize);
        }
        ptr
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        account(-(layout.size() as isize));
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        if ENABLED.try_with(Cell::get).unwrap_or(false) {
            REALLOCS.with(|x| x.set(x.get() + 1));
            BYTES.with(|x| x.set(x.get() + size as u64));
        }
        let result = unsafe { System.realloc(ptr, layout, size) };
        if !result.is_null() {
            account(size as isize - layout.size() as isize);
        }
        result
    }
}
#[derive(Copy, Clone, Default)]
struct Sample {
    ns: u128,
    allocs: u64,
    reallocs: u64,
    bytes: u64,
    peak_extra: usize,
}
fn measure<R>(f: impl FnOnce() -> R) -> (R, Sample) {
    ALLOCS.with(|x| x.set(0));
    REALLOCS.with(|x| x.set(0));
    BYTES.with(|x| x.set(0));
    let initial_live = LIVE.load(Ordering::Relaxed);
    PEAK.store(initial_live, Ordering::Relaxed);
    let start = Instant::now();
    ENABLED.with(|x| x.set(true));
    let result = black_box(f());
    ENABLED.with(|x| x.set(false));
    (
        result,
        Sample {
            ns: start.elapsed().as_nanos(),
            allocs: ALLOCS.with(Cell::get),
            reallocs: REALLOCS.with(Cell::get),
            bytes: BYTES.with(Cell::get),
            peak_extra: PEAK.load(Ordering::Relaxed).saturating_sub(initial_live) as usize,
        },
    )
}
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize
    }
    fn range(&mut self, n: usize) -> usize {
        if n == 0 { 0 } else { self.next() % n }
    }
}
#[derive(Clone)]
struct Rule {
    head: usize,
    body: Vec<usize>,
    enabled: bool,
}
#[derive(Clone)]
struct Fixture {
    atoms: usize,
    seeds: Vec<usize>,
    rules: Vec<Rule>,
}
fn fixture(rng: &mut Rng, n: usize) -> Fixture {
    let mut rules = Vec::with_capacity(n * 2);
    for _ in 0..n * 2 {
        let h = rng.range(n);
        let len = rng.range(5);
        let body = (0..len).map(|_| rng.range(n)).collect();
        rules.push(Rule {
            head: h,
            body,
            enabled: rng.range(4) != 0,
        });
    }
    Fixture {
        atoms: n,
        seeds: (0..n).filter(|&i| i % 7 == 0).collect(),
        rules,
    }
}
fn old_prog(f: &Fixture) -> old::GroundedProgram {
    old::GroundedProgram::new(
        f.atoms,
        f.seeds.iter().copied().map(old::GroundedAtomId::new),
        f.rules
            .iter()
            .map(|r| {
                if r.enabled {
                    old::GroundedRule::new(
                        r.body.iter().copied().map(old::GroundedAtomId::new),
                        old::GroundedAtomId::new(r.head),
                    )
                } else {
                    old::GroundedRule::disabled(
                        r.body.iter().copied().map(old::GroundedAtomId::new),
                        old::GroundedAtomId::new(r.head),
                    )
                }
            })
            .collect(),
    )
    .unwrap()
}
fn now_prog(f: &Fixture) -> now::GroundedProgram {
    now::GroundedProgram::new(
        f.atoms,
        f.seeds.iter().copied().map(now::GroundedAtomId::new),
        f.rules
            .iter()
            .map(|r| {
                if r.enabled {
                    now::GroundedRule::new(
                        r.body.iter().copied().map(now::GroundedAtomId::new),
                        now::GroundedAtomId::new(r.head),
                    )
                } else {
                    now::GroundedRule::disabled(
                        r.body.iter().copied().map(now::GroundedAtomId::new),
                        now::GroundedAtomId::new(r.head),
                    )
                }
            })
            .collect(),
    )
    .unwrap()
}
fn compare(a: &old::GroundedMaintenance, b: &now::GroundedMaintenance, case: usize, step: usize) {
    let n = b.program().atom_count();
    assert_eq!(
        a.program().atom_count(),
        n,
        "atom_count case={case} step={step}"
    );
    assert_eq!(
        format!("{:?}", old::check(a.program(), a.certificate())),
        "Ok(())",
        "baseline invalid case={case} step={step}"
    );
    assert_eq!(
        now::check(b.program(), b.certificate()),
        Ok(()),
        "candidate invalid case={case} step={step}"
    );
    let f = now::solve(b.program()).0;
    for i in 0..n {
        let ai = old::GroundedAtomId::new(i);
        let bi = now::GroundedAtomId::new(i);
        assert_eq!(
            a.certificate().is_live(ai),
            b.certificate().is_live(bi),
            "old-vs-new live case={case} step={step} atom={i}"
        );
        assert_eq!(
            b.certificate().is_live(bi),
            f.is_live(bi),
            "oracle live case={case} step={step} atom={i}"
        );
        assert_eq!(
            a.certificate().rank(ai),
            b.certificate().rank(bi),
            "rank case={case} step={step} atom={i}"
        );
        assert_eq!(
            format!("{:?}", a.certificate().witness(ai)),
            format!("{:?}", b.certificate().witness(bi)),
            "witness case={case} step={step} atom={i}"
        );
    }
}
fn verify() {
    let mut rng = Rng(0xA14B5EEED1337);
    let mut steps = 0;
    let mut patches = 0;
    let mut snapshots = 0;
    for case in 0..1200 {
        let n = 2 + rng.range(45);
        let f = fixture(&mut rng, n);
        let mut a = old::GroundedMaintenance::new(old_prog(&f)).unwrap();
        let mut b = now::GroundedMaintenance::new(now_prog(&f)).unwrap();
        for step in 0..55 {
            let previous_program = b.program().clone();
            let previous_certificate = b.certificate().clone();
            if step % 9 == 0 {
                let old_atoms = b.program().atom_count();
                let old_rules = b.program().rules().len();
                let add_n = rng.range(3);
                let future_n = old_atoms + add_n;
                let mut pa = old::GroundedStructuralPatch {
                    append_atoms: add_n,
                    ..Default::default()
                };
                let mut pb = now::GroundedStructuralPatch {
                    append_atoms: add_n,
                    ..Default::default()
                };
                for _ in 0..1 + rng.range(3) {
                    let head = rng.range(future_n);
                    let body = (0..rng.range(4))
                        .map(|_| rng.range(future_n))
                        .collect::<Vec<_>>();
                    let enabled = rng.range(4) != 0;
                    pa.append_rules.push(if enabled {
                        old::GroundedRule::new(
                            body.iter().copied().map(old::GroundedAtomId::new),
                            old::GroundedAtomId::new(head),
                        )
                    } else {
                        old::GroundedRule::disabled(
                            body.iter().copied().map(old::GroundedAtomId::new),
                            old::GroundedAtomId::new(head),
                        )
                    });
                    pb.append_rules.push(if enabled {
                        now::GroundedRule::new(
                            body.iter().copied().map(now::GroundedAtomId::new),
                            now::GroundedAtomId::new(head),
                        )
                    } else {
                        now::GroundedRule::disabled(
                            body.iter().copied().map(now::GroundedAtomId::new),
                            now::GroundedAtomId::new(head),
                        )
                    });
                }
                if old_rules > 0 && rng.range(2) == 0 {
                    let rid = rng.range(old_rules);
                    pa.disable_rules.push(old::GroundedRuleId::new(rid));
                    pb.disable_rules.push(now::GroundedRuleId::new(rid));
                }
                if rng.range(2) == 0 {
                    let atom = rng.range(future_n);
                    pa.add_seeds.push(old::GroundedAtomId::new(atom));
                    pb.add_seeds.push(now::GroundedAtomId::new(atom));
                }
                let (s1, r1) = a.apply_structural_patch(pa).unwrap();
                let prepared = b.prepare_structural_patch(pb).unwrap();
                assert_eq!(now::check(prepared.program(), prepared.certificate()), Ok(()));
                let (s2, r2) = prepared.commit();
                assert_eq!(
                    format!("{s1:?}"),
                    format!("{s2:?}"),
                    "patch stats case={case} step={step}"
                );
                assert_eq!(r1.len(), r2.len());
                patches += 1;
            } else {
                let n = b.program().atom_count();
                let m = b.program().rules().len();
                let mut ua = old::GroundedUpdate::default();
                let mut ub = now::GroundedUpdate::default();
                for _ in 0..2 {
                    let atom = rng.range(n);
                    if rng.range(2) == 0 {
                        ua.add_seeds.push(old::GroundedAtomId::new(atom));
                        ub.add_seeds.push(now::GroundedAtomId::new(atom));
                    } else {
                        ua.remove_seeds.push(old::GroundedAtomId::new(atom));
                        ub.remove_seeds.push(now::GroundedAtomId::new(atom));
                    }
                }
                for _ in 0..2 {
                    let rid = rng.range(m);
                    if rng.range(2) == 0 {
                        ua.enable_rules.push(old::GroundedRuleId::new(rid));
                        ub.enable_rules.push(now::GroundedRuleId::new(rid));
                    } else {
                        ua.disable_rules.push(old::GroundedRuleId::new(rid));
                        ub.disable_rules.push(now::GroundedRuleId::new(rid));
                    }
                }
                let s1 = a.apply_update(&ua).unwrap();
                let s2 = b.apply_update(&ub).unwrap();
                assert_eq!(
                    format!("{s1:?}"),
                    format!("{s2:?}"),
                    "update stats case={case} step={step}"
                );
            }
            compare(&a, &b, case, step);
            assert_eq!(
                now::check(&previous_program, &previous_certificate),
                Ok(()),
                "COW corrupted case={case} step={step}"
            );
            steps += 1;
            snapshots += 1;
        }
    }
    println!(
        "STAGE21_VERIFY_SMALL PASS states={steps} structural_patches={patches} cow_snapshots={snapshots} exact_witness_rank_stats_and_full_live_oracle=PASS"
    );
}
fn workload(name: &str, n: usize) -> Fixture {
    let mut rules = vec![];
    match name {
        "chain" => {
            for i in 1..n {
                rules.push(Rule {
                    head: i,
                    body: vec![i - 1],
                    enabled: true,
                });
            }
        }
        "fanout" => {
            for i in 1..n {
                rules.push(Rule {
                    head: i,
                    body: vec![0],
                    enabled: true,
                });
            }
        }
        "dense8" => {
            for i in 1..n {
                for j in 0..i.min(8) {
                    rules.push(Rule {
                        head: i,
                        body: vec![i - 1 - j],
                        enabled: true,
                    });
                }
            }
        }
        "cycle" => {
            for i in 1..n {
                rules.push(Rule {
                    head: (i + 1) % n,
                    body: vec![i],
                    enabled: true,
                });
            }
        }
        _ => panic!("bad scenario"),
    }
    Fixture {
        atoms: n,
        seeds: vec![0],
        rules,
    }
}
fn quantile(samples: &[Sample], q: usize) -> u128 {
    let mut s = samples.iter().map(|x| x.ns).collect::<Vec<_>>();
    s.sort_unstable();
    s[(s.len() - 1) * q / 100]
}
fn summarize(s: &[Sample]) -> (u128, u128, u128, u64, u64, usize) {
    let sum_alloc = s.iter().map(|x| x.allocs + x.reallocs).sum::<u64>();
    let sum_bytes = s.iter().map(|x| x.bytes).sum::<u64>();
    let peak = s.iter().map(|x| x.peak_extra).max().unwrap_or(0);
    (
        quantile(s, 50),
        quantile(s, 95),
        quantile(s, 99),
        sum_alloc,
        sum_bytes,
        peak,
    )
}
fn bench() {
    println!(
        "scenario,n,old_p50_ns,new_p50_ns,old_p95_ns,new_p95_ns,old_p99_ns,new_p99_ns,old_alloc_calls,new_alloc_calls,old_requested_bytes,new_requested_bytes,old_peak_extra_bytes,new_peak_extra_bytes"
    );
    for name in ["chain", "fanout", "dense8", "cycle"] {
        for n in [128, 512] {
            let f = workload(name, n);
            let mut a = old::GroundedMaintenance::new(old_prog(&f)).unwrap();
            let mut b = now::GroundedMaintenance::new(now_prog(&f)).unwrap();
            let mut aa = vec![];
            let mut bb = vec![];
            for step in 0..120 {
                let rid = if name == "dense8" { 0 } else { 0 };
                let mut ua = old::GroundedUpdate::default();
                let mut ub = now::GroundedUpdate::default();
                if step % 2 == 0 {
                    ua.disable_rules.push(old::GroundedRuleId::new(rid));
                    ub.disable_rules.push(now::GroundedRuleId::new(rid));
                } else {
                    ua.enable_rules.push(old::GroundedRuleId::new(rid));
                    ub.enable_rules.push(now::GroundedRuleId::new(rid));
                }
                if step % 2 == 0 {
                    let (_, x) = measure(|| a.apply_update(black_box(&ua)).unwrap());
                    aa.push(x);
                    let (_, x) = measure(|| b.apply_update(black_box(&ub)).unwrap());
                    bb.push(x);
                } else {
                    let (_, x) = measure(|| b.apply_update(black_box(&ub)).unwrap());
                    bb.push(x);
                    let (_, x) = measure(|| a.apply_update(black_box(&ua)).unwrap());
                    aa.push(x);
                }
                if step % 12 == 0 {
                    compare(&a, &b, n, step)
                }
            }
            let x = summarize(&aa);
            let y = summarize(&bb);
            println!(
                "{name},{n},{},{},{},{},{},{},{},{},{},{},{},{}",
                x.0, y.0, x.1, y.1, x.2, y.2, x.3, y.3, x.4, y.4, x.5, y.5
            );
        }
    }
}

fn sparse_fixture(n: usize, length: usize, seed: usize) -> Fixture {
    let mut rules = Vec::with_capacity(n + length);
    for i in 0..n {
        rules.push(Rule { head: i, body: vec![i], enabled: true });
    }
    for i in 1..length {
        rules.push(Rule { head: seed + i, body: vec![seed + i - 1], enabled: true });
    }
    Fixture { atoms: n, seeds: vec![seed], rules }
}
fn bench_sparse() {
    println!("scenario,n,old_p50_ns,new_p50_ns,old_p95_ns,new_p95_ns,old_allocs,new_allocs,old_bytes,new_bytes,old_peak,new_peak");
    for (n,length,seed) in [(8192,8,1),(16384,16,300),(32768,8,12000)] {
        let f = sparse_fixture(n, length, seed);
        let mut a = old::GroundedMaintenance::new(old_prog(&f)).unwrap();
        let mut b = now::GroundedMaintenance::new(now_prog(&f)).unwrap();
        let mut aa = Vec::new();
        let mut bb = Vec::new();
        for step in 0..120 {
            let mut ua = old::GroundedUpdate::default();
            let mut ub = now::GroundedUpdate::default();
            if step % 2 == 0 {
                ua.remove_seeds.push(old::GroundedAtomId::new(seed));
                ub.remove_seeds.push(now::GroundedAtomId::new(seed));
            } else {
                ua.add_seeds.push(old::GroundedAtomId::new(seed));
                ub.add_seeds.push(now::GroundedAtomId::new(seed));
            }
            if step % 2 == 0 {
                let (_, s) = measure(|| a.apply_update(black_box(&ua)).unwrap()); aa.push(s);
                let (_, s) = measure(|| b.apply_update(black_box(&ub)).unwrap()); bb.push(s);
            } else {
                let (_, s) = measure(|| b.apply_update(black_box(&ub)).unwrap()); bb.push(s);
                let (_, s) = measure(|| a.apply_update(black_box(&ua)).unwrap()); aa.push(s);
            }
            if step % 15 == 0 { compare(&a, &b, n, step); }
        }
        let x = summarize(&aa); let y = summarize(&bb);
        println!("sparse_{length},{n},{},{},{},{},{},{},{},{},{},{}",x.0,y.0,x.1,y.1,x.3,y.3,x.4,y.4,x.5,y.5);
    }
}

fn verify_large_churn() {
    let n = 32768;
    let mut rules = (0..n)
        .map(|i| Rule { head: i, body: vec![i], enabled: true })
        .collect::<Vec<_>>();
    for page in 1..=90 {
        rules.push(Rule { head: page * 32 + 3, body: vec![0], enabled: true });
    }
    let fixture = Fixture { atoms: n, seeds: vec![0], rules };
    let mut baseline = old::GroundedMaintenance::new(old_prog(&fixture)).unwrap();
    let mut candidate = now::GroundedMaintenance::new(now_prog(&fixture)).unwrap();
    let mut steps = 0;
    for step in 0..28 {
        let old_program_snapshot = baseline.program().clone();
        let old_certificate_snapshot = baseline.certificate().clone();
        let new_program_snapshot = candidate.program().clone();
        let new_certificate_snapshot = candidate.certificate().clone();
        if step % 7 == 6 {
            let bad = n;
            let old_err = baseline.apply_update(&old::GroundedUpdate {
                add_seeds: vec![old::GroundedAtomId::new(bad)],
                ..Default::default()
            });
            let new_err = candidate.apply_update(&now::GroundedUpdate {
                add_seeds: vec![now::GroundedAtomId::new(bad)],
                ..Default::default()
            });
            assert!(old_err.is_err() && new_err.is_err());
            assert_eq!(baseline.certificate(), &old_certificate_snapshot);
            assert_eq!(candidate.certificate(), &new_certificate_snapshot);
        } else {
            let remove = step % 2 == 0;
            let ua = if remove {
                old::GroundedUpdate { remove_seeds: vec![old::GroundedAtomId::new(0)], ..Default::default() }
            } else {
                old::GroundedUpdate { add_seeds: vec![old::GroundedAtomId::new(0)], ..Default::default() }
            };
            let ub = if remove {
                now::GroundedUpdate { remove_seeds: vec![now::GroundedAtomId::new(0)], ..Default::default() }
            } else {
                now::GroundedUpdate { add_seeds: vec![now::GroundedAtomId::new(0)], ..Default::default() }
            };
            let a = baseline.apply_update(&ua).unwrap();
            let b = candidate.apply_update(&ub).unwrap();
            assert_eq!(format!("{a:?}"), format!("{b:?}"), "stats step={step}");
        }
        compare(&baseline, &candidate, n, step);
        assert_eq!(old::check(&old_program_snapshot, &old_certificate_snapshot), Ok(()));
        assert_eq!(now::check(&new_program_snapshot, &new_certificate_snapshot), Ok(()));
        steps += 1;
    }
    println!("STAGE21_VERIFY_LARGE PASS states={steps} far_apart_pages=90 invalid_update_atomicity=4 cow_snapshots={steps} full_solve_oracle=PASS");
}


fn bench_coldwarm() {
    println!("fixture,n,operation,old_cold_ns,new_cold_ns,old_p50_ns,new_p50_ns,old_p95_ns,new_p95_ns,old_p99_ns,new_p99_ns,old_allocs,new_allocs,old_bytes,new_bytes");
    for (name, f, seed) in [
        ("chain_512", workload("chain", 512), 0usize),
        ("sparse_16384", sparse_fixture(16384, 16, 300), 300),
        ("sparse_32768", sparse_fixture(32768, 8, 12000), 12000),
        ("fanout_90_32768", {
            let n = 32768;
            let mut rules = (0..n).map(|i| Rule { head:i, body: vec![i], enabled: true }).collect::<Vec<_>>();
            for page in 1..=90 { rules.push(Rule { head:page * 32 + 3, body:vec![0], enabled:true }); }
            Fixture { atoms:n, seeds:vec![0], rules }
        }, 0),
    ] {
        let mut a = old::GroundedMaintenance::new(old_prog(&f)).unwrap();
        let mut b = now::GroundedMaintenance::new(now_prog(&f)).unwrap();
        let ua = old::GroundedUpdate { remove_seeds:vec![old::GroundedAtomId::new(seed)], ..Default::default() };
        let ub = now::GroundedUpdate { remove_seeds:vec![now::GroundedAtomId::new(seed)], ..Default::default() };
        let va = old::GroundedUpdate { add_seeds:vec![old::GroundedAtomId::new(seed)], ..Default::default() };
        let vb = now::GroundedUpdate { add_seeds:vec![now::GroundedAtomId::new(seed)], ..Default::default() };
        let (_, ca) = measure(|| a.apply_update(black_box(&ua)).unwrap());
        let (_, cb) = measure(|| b.apply_update(black_box(&ub)).unwrap());
        a.apply_update(&va).unwrap();
        b.apply_update(&vb).unwrap();
        let mut ar = Vec::new(); let mut br = Vec::new();
        let mut aa = Vec::new(); let mut ba = Vec::new();
        for step in 0..160 {
            if step % 2 == 0 {
                if step % 4 == 0 {
                    let (_,x)=measure(|| a.apply_update(black_box(&ua)).unwrap()); ar.push(x);
                    let (_,x)=measure(|| b.apply_update(black_box(&ub)).unwrap()); br.push(x);
                } else {
                    let (_,x)=measure(|| b.apply_update(black_box(&ub)).unwrap()); br.push(x);
                    let (_,x)=measure(|| a.apply_update(black_box(&ua)).unwrap()); ar.push(x);
                }
            } else if step % 4 == 1 {
                let (_,x)=measure(|| b.apply_update(black_box(&vb)).unwrap()); ba.push(x);
                let (_,x)=measure(|| a.apply_update(black_box(&va)).unwrap()); aa.push(x);
            } else {
                let (_,x)=measure(|| a.apply_update(black_box(&va)).unwrap()); aa.push(x);
                let (_,x)=measure(|| b.apply_update(black_box(&vb)).unwrap()); ba.push(x);
            }
            if step % 40 == 0 { compare(&a,&b,f.atoms,step); }
        }
        for (kind, x, y, cold_x, cold_y) in [("remove", ar, br, ca.ns, cb.ns), ("add",aa,ba,0u128,0u128)] {
            let xx=summarize(&x); let yy=summarize(&y);
            println!("{name},{},{kind},{cold_x},{cold_y},{},{},{},{},{},{},{},{},{},{}",
                f.atoms,xx.0,yy.0,xx.1,yy.1,xx.2,yy.2,xx.3,yy.3,xx.4,yy.4);
        }
    }
}

fn retention_stress() {
    let big_len = 8192;
    let tiny = big_len + 1;
    let mut f = workload("chain", big_len);
    f.atoms = big_len + 3;
    f.seeds.push(tiny);
    f.rules.push(Rule { head: tiny + 1, body: vec![tiny], enabled: true });
    let mut a = old::GroundedMaintenance::new(old_prog(&f)).unwrap();
    let mut b = now::GroundedMaintenance::new(now_prog(&f)).unwrap();
    let old_big = old::GroundedUpdate { remove_seeds: vec![old::GroundedAtomId::new(0)], ..Default::default() };
    let new_big = now::GroundedUpdate { remove_seeds: vec![now::GroundedAtomId::new(0)], ..Default::default() };
    a.apply_update(&old_big).unwrap();
    let old_after_big = LIVE.load(Ordering::Relaxed);
    b.apply_update(&new_big).unwrap();
    let new_after_big = LIVE.load(Ordering::Relaxed);
    for step in 0..5 {
        let old_delete = old::GroundedUpdate { remove_seeds: vec![old::GroundedAtomId::new(tiny)], ..Default::default() };
        let new_delete = now::GroundedUpdate { remove_seeds: vec![now::GroundedAtomId::new(tiny)], ..Default::default() };
        a.apply_update(&old_delete).unwrap();
        b.apply_update(&new_delete).unwrap();
        compare(&a, &b, f.atoms, step);
        let old_add = old::GroundedUpdate { add_seeds: vec![old::GroundedAtomId::new(tiny)], ..Default::default() };
        let new_add = now::GroundedUpdate { add_seeds: vec![now::GroundedAtomId::new(tiny)], ..Default::default() };
        a.apply_update(&old_add).unwrap();
        b.apply_update(&new_add).unwrap();
    }
    let old_before_release = LIVE.load(Ordering::Relaxed);
    a.release_recompute_cache();
    let old_released = LIVE.load(Ordering::Relaxed);
    let old_retained = old_before_release - old_released;
    let new_before_release = LIVE.load(Ordering::Relaxed);
    b.release_recompute_cache();
    let new_released = LIVE.load(Ordering::Relaxed);
    let new_retained = new_before_release - new_released;
    println!("retention_stress,cone={},tiny_cycles=5,old_retained_scratch_bytes={},new_retained_scratch_bytes={},old_after_big_global_bytes={},new_after_big_global_bytes={},exact_equivalence=PASS", big_len, old_retained, new_retained, old_after_big, new_after_big);
}


fn transaction_patch(n: usize) -> now::GroundedStructuralPatch {
    let atom = now::GroundedAtomId::new;
    now::GroundedStructuralPatch {
        append_atoms: 2,
        append_rules: vec![
            now::GroundedRule::new([atom(n - 1)], atom(n)),
            now::GroundedRule::new([atom(n)], atom(n + 1)),
        ],
        ..Default::default()
    }
}

fn baseline_transaction_patch(n: usize) -> old::GroundedStructuralPatch {
    let atom = old::GroundedAtomId::new;
    old::GroundedStructuralPatch {
        append_atoms: 2,
        append_rules: vec![
            old::GroundedRule::new([atom(n - 1)], atom(n)),
            old::GroundedRule::new([atom(n)], atom(n + 1)),
        ],
        ..Default::default()
    }
}

fn pctl(values: &[u128], num: usize, den: usize) -> u128 {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    sorted[(sorted.len() - 1) * num / den]
}

fn transaction_bench() {
    println!("shape,n,baseline_direct_ns,stage18_direct_ns,prepare_ns,commit_ns,snapshot_clone_ns,baseline_direct_allocs,stage18_direct_allocs,prepare_allocs,commit_allocs,prepare_bytes,commit_bytes,prepared_peak_extra");
    for shape in ["chain", "fanout", "dense8"] {
        for n in [128, 512, 2048] {
            let source = workload(shape, n);
            let mut old_d = Vec::new();
            let mut now_d = Vec::new();
            let mut prep_s = Vec::new();
            let mut commit_s = Vec::new();
            let mut clone_s = Vec::new();
            for _ in 0..19 {
                let mut old_target = old::GroundedMaintenance::new(old_prog(&source)).unwrap();
                let old_patch = baseline_transaction_patch(n);
                let (old_result, old_sample) = measure(|| old_target.apply_structural_patch(old_patch).unwrap());
                let mut now_direct = now::GroundedMaintenance::new(now_prog(&source)).unwrap();
                let patch_direct = transaction_patch(n);
                let (direct_result, direct_sample) = measure(|| now_direct.apply_structural_patch(patch_direct).unwrap());
                let mut guarded = now::GroundedMaintenance::new(now_prog(&source)).unwrap();
                let (snapshot, clone_sample) = measure(|| guarded.clone());
                let patch = transaction_patch(n);
                let (prepared, prep_sample) = measure(|| guarded.prepare_structural_patch(patch).unwrap());
                assert_eq!(prepared.program(), now_direct.program());
                assert_eq!(prepared.certificate(), now_direct.certificate());
                let (committed_result, commit_sample) = measure(|| prepared.commit());
                assert_eq!(committed_result, direct_result);
                assert_eq!(old_result.1.len(), direct_result.1.len());
                assert_eq!(guarded.program(), now_direct.program());
                assert_eq!(guarded.certificate(), now_direct.certificate());
                assert_eq!(now::check(snapshot.program(), snapshot.certificate()), Ok(()));
                old_d.push(old_sample);
                now_d.push(direct_sample);
                prep_s.push(prep_sample);
                commit_s.push(commit_sample);
                clone_s.push(clone_sample);
            }
            let p = |samples: &[Sample]| -> u128 { pctl(&samples.iter().map(|s| s.ns).collect::<Vec<_>>(), 1, 2) };
            let a = |samples: &[Sample]| -> u64 { samples.iter().map(|s| s.allocs + s.reallocs).sum::<u64>() / samples.len() as u64 };
            let b = |samples: &[Sample]| -> u64 { samples.iter().map(|s| s.bytes).sum::<u64>() / samples.len() as u64 };
            let peak = prep_s.iter().map(|s| s.peak_extra as u64).sum::<u64>() / prep_s.len() as u64;
            println!("{shape},{n},{},{},{},{},{},{},{},{},{},{},{},{}",p(&old_d),p(&now_d),p(&prep_s),p(&commit_s),p(&clone_s),a(&old_d),a(&now_d),a(&prep_s),a(&commit_s),b(&prep_s),b(&commit_s),peak);
        }
    }
}

fn cow_phase_bench() {
    println!("shape,n,snapshot_held,update_remove_ns,alloc_calls,requested_bytes,peak_extra_bytes");
    for shape in ["chain", "fanout", "dense8"] {
        for n in [128, 512, 2048] {
            for held in [false, true] {
                let mut samples = vec![];
                for _ in 0..19 {
                    let mut maintenance = now::GroundedMaintenance::new(now_prog(&workload(shape,n))).unwrap();
                    let snapshot = held.then(|| maintenance.clone());
                    let update = now::GroundedUpdate { remove_seeds: vec![now::GroundedAtomId::new(0)], ..Default::default() };
                    let (result,sample) = measure(|| maintenance.apply_update(&update).unwrap());
                    black_box(result);
                    if let Some(snapshot) = snapshot {
                        assert_eq!(now::check(snapshot.program(), snapshot.certificate()), Ok(()));
                    }
                    samples.push(sample);
                }
                let ns = pctl(&samples.iter().map(|s| s.ns).collect::<Vec<_>>(),1,2);
                let median_alloc = pctl(&samples.iter().map(|s| (s.allocs+s.reallocs) as u128).collect::<Vec<_>>(),1,2);
                let median_bytes = pctl(&samples.iter().map(|s| s.bytes as u128).collect::<Vec<_>>(),1,2);
                let median_peak = pctl(&samples.iter().map(|s| s.peak_extra as u128).collect::<Vec<_>>(),1,2);
                println!("{shape},{n},{held},{ns},{median_alloc},{median_bytes},{median_peak}");
            }
        }
    }
}

fn cow_side_by_side() {
    println!("shape,n,held,old_p50_ns,new_p50_ns,old_p95_ns,new_p95_ns,old_p99_ns,new_p99_ns");
    for (shape, n) in [("chain",512),("chain",2048),("dense8",512),("dense8",2048),("fanout",512),("fanout",2048)] {
        let fixture = workload(shape,n);
        for held in [false,true] {
            let (mut a_samples,mut b_samples)=(Vec::new(),Vec::new());
            for step in 0..31 {
                let mut a=old::GroundedMaintenance::new(old_prog(&fixture)).unwrap();
                let mut b=now::GroundedMaintenance::new(now_prog(&fixture)).unwrap();
                let old_snapshot=held.then(||a.clone());
                let new_snapshot=held.then(||b.clone());
                let ua=old::GroundedUpdate {remove_seeds:vec![old::GroundedAtomId::new(0)],..Default::default()};
                let ub=now::GroundedUpdate {remove_seeds:vec![now::GroundedAtomId::new(0)],..Default::default()};
                if step%2==0 {
                    let (_,sample)=measure(||a.apply_update(black_box(&ua)).unwrap());a_samples.push(sample);
                    let (_,sample)=measure(||b.apply_update(black_box(&ub)).unwrap());b_samples.push(sample);
                } else {
                    let (_,sample)=measure(||b.apply_update(black_box(&ub)).unwrap());b_samples.push(sample);
                    let (_,sample)=measure(||a.apply_update(black_box(&ua)).unwrap());a_samples.push(sample);
                }
                compare(&a,&b,n,step);
                if let Some(snapshot)=old_snapshot {
                    assert_eq!(old::check(snapshot.program(),snapshot.certificate()),Ok(()));
                }
                if let Some(snapshot)=new_snapshot {
                    assert_eq!(now::check(snapshot.program(),snapshot.certificate()),Ok(()));
                }
            }
            println!("{shape},{n},{held},{},{},{},{},{},{}",
                quantile(&a_samples,50),quantile(&b_samples,50),quantile(&a_samples,95),quantile(&b_samples,95),quantile(&a_samples,99),quantile(&b_samples,99));
        }
    }
}

fn constructor_ab() {
    println!("shape,n,old_construct_p50_ns,new_construct_p50_ns,old_construct_p95_ns,new_construct_p95_ns");
    for (shape,n) in [("chain",512),("chain",2048),("fanout",512),("fanout",2048),("dense8",512),("dense8",2048)] {
        let fixture=workload(shape,n);
        let mut old_samples=Vec::new();let mut new_samples=Vec::new();
        for step in 0..31 {
            if step % 2 == 0 {
                let (_,t)=measure(||old::GroundedMaintenance::new(old_prog(black_box(&fixture))).unwrap());old_samples.push(t);
                let (_,t)=measure(||now::GroundedMaintenance::new(now_prog(black_box(&fixture))).unwrap());new_samples.push(t);
            } else {
                let (_,t)=measure(||now::GroundedMaintenance::new(now_prog(black_box(&fixture))).unwrap());new_samples.push(t);
                let (_,t)=measure(||old::GroundedMaintenance::new(old_prog(black_box(&fixture))).unwrap());old_samples.push(t);
            }
        }
        println!("{shape},{n},{},{},{},{}",quantile(&old_samples,50),quantile(&new_samples,50),quantile(&old_samples,95),quantile(&new_samples,95));
    }
}
fn cow_alloc_ab() {
    println!("shape,n,held,baseline_allocs,packed_allocs,baseline_bytes,packed_bytes,baseline_peak,packed_peak,baseline_cert_estimated,packed_cert_estimated");
    for shape in ["chain", "dense8", "fanout"] {
        for n in [128,512,2048] {
            let fixture=workload(shape,n);
            for held in [false,true] {
                let mut old_samples=Vec::new();let mut new_samples=Vec::new();
                let mut old_size=0;let mut new_size=0;
                for step in 0..19 {
                    let mut a=old::GroundedMaintenance::new(old_prog(&fixture)).unwrap();
                    let mut b=now::GroundedMaintenance::new(now_prog(&fixture)).unwrap();
                    let old_snap=held.then(||a.clone());let new_snap=held.then(||b.clone());
                    let ua=old::GroundedUpdate { remove_seeds:vec![old::GroundedAtomId::new(0)],..Default::default() };
                    let ub=now::GroundedUpdate { remove_seeds:vec![now::GroundedAtomId::new(0)],..Default::default() };
                    old_size=a.certificate().estimated_retained_bytes();new_size=b.certificate().estimated_retained_bytes();
                    if step%2==0 {
                        old_samples.push(measure(||a.apply_update(black_box(&ua)).unwrap()).1);
                        new_samples.push(measure(||b.apply_update(black_box(&ub)).unwrap()).1);
                    } else {
                        new_samples.push(measure(||b.apply_update(black_box(&ub)).unwrap()).1);
                        old_samples.push(measure(||a.apply_update(black_box(&ua)).unwrap()).1);
                    }
                    compare(&a,&b,n,step);
                    if let Some(x)=old_snap {assert_eq!(old::check(x.program(),x.certificate()),Ok(()));}
                    if let Some(x)=new_snap {assert_eq!(now::check(x.program(),x.certificate()),Ok(()));}
                }
                let x=summarize(&old_samples);let y=summarize(&new_samples);
                println!("{shape},{n},{held},{},{},{},{},{},{},{old_size},{new_size}",x.3,y.3,x.4,y.4,x.5,y.5);
            }
        }
    }
}
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("verify") => verify(),
        Some("transactions") => transaction_bench(),
        Some("cow") => cow_phase_bench(),
        Some("cow-alloc-ab") => cow_alloc_ab(),
        Some("cow-ab") => cow_side_by_side(),
        Some("construct-ab") => constructor_ab(),
        Some("large") => verify_large_churn(),
        Some("bench") => bench(),
        Some("sparse") => bench_sparse(),
        Some("coldwarm") => bench_coldwarm(),
        Some("retention") => retention_stress(),
        _ => {
            verify();
            bench()
        }
    }
}
