use cfmd::{
    CfmdEntity, CfmdSchema, CommitOutcome, Database, EntitySet, Id, RevisionId, Storage,
    TransactionId,
};
use cfmd_allocator::{AllocationSnapshot, HeapProbe, KernelAllocationCensus};
use std::time::Instant;
#[global_allocator]
static HEAP: HeapProbe = HeapProbe;
#[derive(Debug, Clone, CfmdEntity)]
#[cfmd(key = "cont1054.bench.item", authoritative)]
struct Item {
    #[cfmd(id)]
    id: Id<Item>,
    value: i64,
}
#[derive(CfmdSchema)]
struct Model {
    items: EntitySet<Item>,
}
fn phase<T>(name: &str, f: impl FnOnce() -> T) -> T {
    let h0 = HeapProbe::snapshot();
    let d0 = KernelAllocationCensus::snapshot();
    let t = Instant::now();
    let result = f();
    let ns = t.elapsed().as_nanos();
    let h1 = HeapProbe::snapshot();
    let d1 = KernelAllocationCensus::snapshot();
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
    emit(name, "heap", ns, h0, h1);
    macro_rules! domains { ($($d:ident),*) => { $(emit(name, stringify!($d), ns, d0.$d, d1.$d);)* }; }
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
    result
}
fn committed(outcome: CommitOutcome) -> RevisionId {
    match outcome {
        CommitOutcome::Committed { revision } => revision,
        other => panic!("{other:?}"),
    }
}
fn expected(k: u64, n: u64, steps: u64, old: bool) -> Option<i64> {
    if old {
        return (k <= n).then_some((k % 64) as i64);
    }
    if k <= steps || k > n + steps {
        None
    } else if k <= 2 * steps {
        Some(-1000 - (k - steps - 1) as i64)
    } else if k <= n {
        Some((k % 64) as i64)
    } else {
        Some(-2000 - (k - n - 1) as i64)
    }
}
fn key(i: u64, n: u64, steps: u64) -> u64 {
    match i % 6 {
        0 => 1,
        1 => steps + 1,
        2 => n,
        3 => n + 1,
        4 => 2 * n,
        _ => 2 * steps + 1 + (i.wrapping_mul(2654435761) % (n - 2 * steps)),
    }
}
fn verify(got: Option<Item>, k: u64, n: u64, steps: u64, old: bool) {
    assert_eq!(
        got.as_ref().map(|x| x.id.raw()),
        expected(k, n, steps, old).map(|_| k as u128)
    );
    assert_eq!(got.map(|x| x.value), expected(k, n, steps, old));
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<_> = std::env::args().collect();
    let (mode, path, n, steps) = (&a[1], &a[2], a[3].parse::<u64>()?, a[4].parse::<u64>()?);
    assert!(n > 2 * steps && steps > 0);
    if matches!(mode.as_str(), "seed" | "seed-cut" | "seed-head") {
        let db = Database::builder(path)
            .storage(Storage::SingleFile)
            .create_authoritative::<Model>()?;
        let mut tx = 1u128;
        let mut rev = db.snapshot()?.revision();
        for first in (1..=n).step_by(128) {
            let ctx = db
                .context::<Model>()?
                .with_idempotency_key(TransactionId::new(tx))?;
            for id in first..=n.min(first + 127) {
                ctx.items.add(Item {
                    id: Id::new(id.into()),
                    value: (id % 64) as i64,
                })?;
            }
            rev = committed(ctx.commit()?);
            tx += 1;
        }
        if mode == "seed-cut" {
            let cut = phase("checkpoint", || db.checkpoint_source_native466())?;
            assert_eq!(cut, rev);
        }
        for s in 0..steps {
            let ctx = db
                .context::<Model>()?
                .with_idempotency_key(TransactionId::new(tx))?;
            ctx.items.remove_id(Id::new((s + 1).into()))?;
            ctx.items.set(
                Id::new((steps + s + 1).into()),
                |r| r.value(),
                -1000 - s as i64,
            )?;
            ctx.items.add(Item {
                id: Id::new((n + s + 1).into()),
                value: -2000 - s as i64,
            })?;
            committed(ctx.commit()?);
            tx += 1;
        }
        if mode == "seed-head" {
            let head = db.snapshot()?.revision();
            let cut = phase("checkpoint", || db.checkpoint_source_native466())?;
            assert_eq!(cut, head);
        }
        drop(db);
        println!("TARGET,{}", rev.raw());
        return Ok(());
    }
    let target = RevisionId::new(a[5].parse()?);
    let db = phase("open", || {
        Database::builder(path).storage(Storage::SingleFile).open()
    })
    .unwrap();
    let historic = phase("admit", || db.at(target)).unwrap();
    let past = historic.objects::<Item>()?;
    let current = db.objects::<Item>()?;
    let ctx = db.context::<Model>()?;
    for i in 0..24 {
        let k = key(i, n, steps);
        verify(
            current.get(Id::new(k.into()))?.map(|x| x.into_value()),
            k,
            n,
            steps,
            false,
        );
    }
    phase("context128", || {
        for i in 0..128 {
            let c = db.context::<Model>().unwrap();
            std::hint::black_box(c);
        }
    });
    phase("fresh_context_point128", || {
        for i in 0..128 {
            let k = key(i, n, steps);
            let c = db.context::<Model>().unwrap();
            verify(c.items.get(Id::new(k.into())).unwrap(), k, n, steps, false);
        }
    });
    phase("pinned_context_point128", || {
        for i in 0..128 {
            let k = key(i, n, steps);
            verify(
                ctx.items.get(Id::new(k.into())).unwrap(),
                k,
                n,
                steps,
                false,
            );
        }
    });
    phase("pinned_objects_point128", || {
        for i in 0..128 {
            let k = key(i, n, steps);
            verify(
                current
                    .get(Id::new(k.into()))
                    .unwrap()
                    .map(|x| x.into_value()),
                k,
                n,
                steps,
                false,
            );
        }
    });
    phase("historical_objects_point128", || {
        for i in 0..128 {
            let k = key(i, n, steps);
            verify(
                past.get(Id::new(k.into())).unwrap().map(|x| x.into_value()),
                k,
                n,
                steps,
                true,
            );
        }
    });
    phase("fresh_history_point16", || {
        for i in 0..16 {
            let k = key(i, n, steps);
            let h = db.at(target).unwrap();
            verify(
                h.objects::<Item>()
                    .unwrap()
                    .get(Id::new(k.into()))
                    .unwrap()
                    .map(|x| x.into_value()),
                k,
                n,
                steps,
                true,
            );
        }
    });
    drop(ctx);
    drop(current);
    drop(past);
    drop(historic);
    drop(db);
    println!("ORACLE,PASS");
    Ok(())
}
