use cfmd::{
    CfmdEntity, CfmdSchema, CommitOutcome, Database, EntitySet, Id, Ref, RevisionId, Storage,
    TransactionId,
};
use cfmd_allocator::{AllocationSnapshot, HeapProbe, KernelAllocationCensus};
use std::time::Instant;
#[global_allocator]
static HEAP: HeapProbe = HeapProbe;
#[derive(Debug, Clone, CfmdEntity)]
#[cfmd(key = "cont1060.bench.target", authoritative)]
struct Target {
    #[cfmd(id)]
    id: Id<Target>,
    value: i64,
}
#[derive(Debug, Clone, CfmdEntity)]
#[cfmd(key = "cont1060.bench.owner", authoritative)]
struct Owner {
    #[cfmd(id)]
    id: Id<Owner>,
    target: Ref<Target>,
    optional: Option<Ref<Target>>,
    value: i64,
}
#[derive(CfmdSchema)]
struct Model {
    targets: EntitySet<Target>,
    owners: EntitySet<Owner>,
}
fn committed(outcome: CommitOutcome) -> RevisionId {
    match outcome {
        CommitOutcome::Committed { revision } => revision,
        other => panic!("{other:?}"),
    }
}
fn tid(i: u64) -> Id<Target> {
    Id::new((1 + i % 64).into())
}
fn oid(i: u64) -> Id<Owner> {
    Id::new((100000 + i).into())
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
    emit(name, "metadata", ns, d0.metadata, d1.metadata);
    emit(name, "journal", ns, d0.journal, d1.journal);
    emit(name, "codec", ns, d0.codec, d1.codec);
    emit(name, "value", ns, d0.value, d1.value);
    result
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<_> = std::env::args().collect();
    let (mode, path, n, steps) = (&a[1], &a[2], a[3].parse::<u64>()?, a[4].parse::<u64>()?);
    assert!(n >= 4 * steps && steps > 0);
    if mode == "seed" {
        let db = Database::builder(path)
            .storage(Storage::SingleFile)
            .create_authoritative::<Model>()?;
        let mut tx = 1u128;
        let ctx = db
            .context::<Model>()?
            .with_idempotency_key(TransactionId::new(tx))?;
        for i in 0..64 {
            ctx.targets.add(Target {
                id: tid(i),
                value: i as i64,
            })?;
        }
        let mut rev = committed(ctx.commit()?);
        drop(ctx);
        tx += 1;
        for first in (0..n).step_by(128) {
            let ctx = db
                .context::<Model>()?
                .with_idempotency_key(TransactionId::new(tx))?;
            for i in first..n.min(first + 128) {
                ctx.owners.add(Owner {
                    id: oid(i),
                    target: Ref::new(tid(i)),
                    optional: Some(Ref::new(tid(i + 1))),
                    value: i as i64,
                })?;
            }
            rev = committed(ctx.commit()?);
            tx += 1;
        }
        for s in 0..steps {
            let ctx = db
                .context::<Model>()?
                .with_idempotency_key(TransactionId::new(tx))?;
            for i in 4 * s..4 * s + 4 {
                ctx.owners.set(oid(i), |r| r.value(), -1 - i as i64)?;
                if i % 2 == 0 {
                    ctx.set_reference_in(
                        |m| &m.owners,
                        oid(i),
                        |r| r.target(),
                        Ref::new(tid(i + 3)),
                    )?;
                }
            }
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
    let objs = historical.objects::<Owner>()?;
    phase("historical_scan", || {
        let rows = objs.all().unwrap();
        assert_eq!(rows.len(), n as usize);
        for x in rows {
            let r = x.value();
            let i = (r.id.raw() - 100000) as u64;
            assert!(i < n);
            assert_eq!(r.value, i as i64);
            assert_eq!(r.target.id().raw(), tid(i).raw());
            assert_eq!(r.optional.as_ref().unwrap().id().raw(), tid(i + 1).raw());
        }
    });
    let live = db.objects::<Owner>()?;
    phase("live_scan", || {
        let rows = live.all().unwrap();
        assert_eq!(rows.len(), n as usize);
        for x in rows {
            let r = x.value();
            let i = (r.id.raw() - 100000) as u64;
            assert!(i < n);
            assert_eq!(
                r.value,
                if i < steps * 4 {
                    -1 - i as i64
                } else {
                    i as i64
                }
            );
            assert_eq!(
                r.target.id().raw(),
                tid(if i < steps * 4 && i % 2 == 0 {
                    i + 3
                } else {
                    i
                })
                .raw()
            );
            assert_eq!(r.optional.as_ref().unwrap().id().raw(), tid(i + 1).raw());
        }
    });
    for i in 0..64 {
        let t = historical.objects::<Target>()?.get(tid(i))?.unwrap();
        assert_eq!(t.value().value, i as i64);
    }
    drop(objs);
    drop(live);
    drop(historical);
    drop(db);
    println!("ORACLE,PASS");
    Ok(())
}
