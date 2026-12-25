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
fn committed(outcome: CommitOutcome) -> RevisionId {
    match outcome {
        CommitOutcome::Committed { revision } => revision,
        other => panic!("{other:?}"),
    }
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
    emit(name, "history", ns, d0.history, d1.history);
    emit(name, "scratch", ns, d0.history_scratch, d1.history_scratch);
    emit(name, "physical", ns, d0.physical, d1.physical);
    emit(name, "native", ns, d0.native, d1.native);
    emit(name, "persistent", ns, d0.persistent, d1.persistent);
    result
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<_> = std::env::args().collect();
    let (mode, path, n, steps) = (&a[1], &a[2], a[3].parse::<u64>()?, a[4].parse::<u64>()?);
    assert!(n > 2 * steps && steps > 0);
    if mode == "seed" {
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
        drop(db);
        println!("TARGET,{}", rev.raw());
        return Ok(());
    }
    let target = RevisionId::new(a[5].parse()?);
    let db = phase("open", || {
        Database::builder(path).storage(Storage::SingleFile).open()
    })
    .unwrap();
    let historical = phase("admit", || db.at(target)).unwrap();
    let objects = phase("objects", || historical.objects::<Item>()).unwrap();
    phase("point128", || {
        for i in 0..128 {
            let k = [1, steps + 1, n, n + 1, 2 * n][i % 5];
            let obj = objects.get(Id::new(k.into())).unwrap();
            if k <= n {
                assert_eq!(obj.unwrap().value().value, (k % 64) as i64);
            } else {
                assert!(obj.is_none());
            }
        }
    });
    let all = phase("scan", || objects.all()).unwrap();
    assert_eq!(all.len(), n as usize);
    for (i, x) in all.iter().enumerate() {
        let id = i as u64 + 1;
        assert_eq!(x.value().id.raw(), id as u128);
        assert_eq!(x.value().value, (id % 64) as i64);
    }
    drop(all);
    drop(objects);
    phase("release", || drop(historical));
    drop(db);
    println!("ORACLE,PASS");
    Ok(())
}
