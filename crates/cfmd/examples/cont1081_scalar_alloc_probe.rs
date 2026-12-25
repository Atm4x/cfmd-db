use cfmd::dynamic::{Query, Value};
use cfmd::{
    CfmdEntity, CfmdSchema, CommitOutcome, Database, EntitySet, Id, NativeQueryWatch529, Object,
    Permission, PermissionSet, PrincipalId, RevisionId, Session, Storage, TransactionId,
};
use cfmd_allocator::{AllocationSnapshot, HeapProbe, KernelAllocationCensus};
use std::time::Instant;
#[global_allocator]
static HEAP: HeapProbe = HeapProbe;

fn allocation_phase<T>(name: &str, cycle: u64, f: impl FnOnce() -> T) -> T {
    let h0 = HeapProbe::snapshot();
    let d0 = KernelAllocationCensus::snapshot();
    let start = Instant::now();
    let result = f();
    let ns = start.elapsed().as_nanos();
    let h1 = HeapProbe::snapshot();
    let d1 = KernelAllocationCensus::snapshot();
    fn emit(
        name: &str,
        cycle: u64,
        domain: &str,
        ns: u128,
        a: AllocationSnapshot,
        b: AllocationSnapshot,
    ) {
        println!(
            "ALLOC_PHASE,{name},{cycle},{domain},{ns},{},{},{},{},{},{}",
            b.allocations - a.allocations,
            b.grows - a.grows,
            b.requested_bytes - a.requested_bytes,
            b.live_bytes as i128 - a.live_bytes as i128,
            b.live_bytes,
            b.peak_live_bytes
        );
    }
    emit(name, cycle, "heap", ns, h0, h1);
    macro_rules! domains { ($($d:ident),*) => { $(emit(name,cycle,stringify!($d),ns,d0.$d,d1.$d);)* }; }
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

#[derive(Debug, Clone, CfmdEntity)]
#[cfmd(key = "cont1051.bench.item", authoritative)]
struct Item {
    #[cfmd(id)]
    id: Id<Item>,
    value: i64,
}
#[derive(CfmdSchema)]
struct Model {
    items: EntitySet<Item>,
}
fn sample(op: &str, c: u64, started: Instant) {
    println!("SAMPLE,{op},{c},{}", started.elapsed().as_nanos());
}
fn phase(op: &str, c: u64, started: Instant) {
    println!("PHASE,{op},{c},{}", started.elapsed().as_nanos());
}
fn committed(outcome: CommitOutcome) -> RevisionId {
    match outcome {
        CommitOutcome::Committed { revision } => revision,
        other => panic!("expected commit: {other:?}"),
    }
}
fn row(row: &[Value]) -> (u128, i64) {
    let mut id = None;
    let mut value = None;
    for v in row {
        match v {
            Value::HistoricalEntityRef(r) => id = Some(r.id),
            Value::I64(x) => value = Some(*x),
            _ => panic!("unexpected row {row:?}"),
        }
    }
    assert_eq!(row.len(), 2);
    (id.unwrap(), value.unwrap())
}
fn changes(prefix: &str, tx: u128, inserted: &[Vec<Value>], removed: &[Vec<Value>]) {
    let mut records = Vec::new();
    for (direction, rows) in [(-1, removed), (1, inserted)] {
        records.extend(rows.iter().map(|r| {
            let (id, v) = row(r);
            (direction, id, v)
        }));
    }
    records.sort_unstable();
    for (d, id, v) in records {
        println!("{prefix},{tx},{d},{id},{v}");
    }
}
fn emit_items(prefix: &str, c: u64, mut items: Vec<Item>) {
    items.sort_by_key(|r| r.id.raw());
    for item in items {
        println!("{prefix},{c},{},{}", item.id.raw(), item.value);
    }
}
fn drain(
    watch: &mut NativeQueryWatch529,
    tx: u128,
    rev: RevisionId,
    initial: u64,
) -> cfmd::Result<()> {
    let start = Instant::now();
    let event = watch
        .try_recv_exact_transition532()?
        .expect("watch must deliver exact transition");
    sample("delta", tx as u64, start);
    assert_eq!(event.target_revision(), rev);
    assert_eq!(event.target_revision().raw() - initial, tx as u64);
    assert_eq!(event.source_revision().raw() + 1, rev.raw());
    changes("DELTA", tx, event.inserted(), event.removed());
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    let (path, n, cycles) = (&args[1], args[2].parse::<u64>()?, args[3].parse::<u64>()?);
    assert!(n >= 128 && cycles > 0 && n <= 1_000_000_000 && cycles <= 1_000_000_000);
    let db = Database::builder(path)
        .storage(Storage::SingleFile)
        .create_authoritative::<Model>()?;
    let initial = db.snapshot()?.revision().raw();
    let mut tx = 1u128;
    let seed_start = Instant::now();
    let mut seed_revision = db.snapshot()?.revision();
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
        seed_revision = committed(ctx.commit()?);
        tx += 1;
    }
    sample("seed", 0, seed_start);
    let start = Instant::now();
    let auth = Session::new(
        PrincipalId::new(1051),
        PermissionSet::from([
            Permission::Read,
            Permission::ModelRead,
            Permission::ReadRelation(Item::relation_id()),
            Permission::Watch,
        ]),
    );
    let mut watch = allocation_phase("watch_init", 0, || {
        NativeQueryWatch529::new(db.session(auth), Query::scan(Item::relation_id()))
    })?;
    assert_eq!(watch.initial().rows().len(), n as usize);
    sample("watch_init", 0, start);
    for cycle in 0..cycles {
        let key = (cycle.wrapping_mul(2654435761) % n) + 1;
        let key2 = key % n + 1;
        let temp = n + 2 * cycle + 1;
        let temp2 = temp + 1;
        let start = Instant::now();
        let phase_start = Instant::now();
        let read = db.context::<Model>()?;
        phase("point_context", cycle, phase_start);
        let phase_start = Instant::now();
        let item = read.items.require(Id::new(key.into()))?;
        phase("point_read", cycle, phase_start);
        drop(read);
        sample("point", cycle, start);
        println!("POINT,{cycle},{key},{}", item.value);
        let start = Instant::now();
        let items = allocation_phase("filter", cycle, || -> cfmd::Result<_> {
            db.context::<Model>()?
                .items
                .where_(|r| r.value().between(12, 15))?
                .all()
        })?;
        sample("filter", cycle, start);
        emit_items("FILTER", cycle, items);
        let start = Instant::now();
        let items = allocation_phase("top", cycle, || -> cfmd::Result<_> {
            db.context::<Model>()?.items.top(3, |r| r.value())?.all()
        })?;
        sample("top", cycle, start);
        emit_items("TOP", cycle, items);
        for op in ["insert", "update", "mixed", "delete"] {
            let start = Instant::now();
            let p = Instant::now();
            let ctx = db
                .context::<Model>()?
                .with_idempotency_key(TransactionId::new(tx))?;
            phase(&format!("{op}_context"), cycle, p);
            let p = Instant::now();
            match op {
                "insert" => ctx.items.add(Item {
                    id: Id::new(temp.into()),
                    value: -(temp as i64),
                })?,
                "update" => ctx.items.set(
                    Id::new(key.into()),
                    |r| r.value(),
                    1_000_000_000 + cycle as i64,
                )?,
                "mixed" => {
                    ctx.items.add(Item {
                        id: Id::new(temp2.into()),
                        value: -(temp2 as i64),
                    })?;
                    ctx.items.set(
                        Id::new(key2.into()),
                        |r| r.value(),
                        2_000_000_000 + cycle as i64,
                    )?;
                    ctx.items.remove_id(Id::new(temp.into()))?;
                }
                "delete" => ctx.items.remove_id(Id::new(temp2.into()))?,
                _ => unreachable!(),
            };
            phase(&format!("{op}_stage"), cycle, p);
            let p = Instant::now();
            let rev = committed(ctx.commit()?);
            phase(&format!("{op}_commit"), cycle, p);
            sample(op, cycle, start);
            if op == "update" {
                let p = Instant::now();
                assert!(
                    matches!(ctx.commit()?,CommitOutcome::AlreadyCommitted{revision} if revision==rev)
                );
                sample("retry", cycle, p);
            }
            drop(ctx);
            drain(&mut watch, tx, rev, initial)?;
            tx += 1;
        }
        let p = Instant::now();
        let history = db.causal_history639()?;
        let last = history
            .entries()
            .iter()
            .find(|e| e.transaction() == TransactionId::new(tx - 1))
            .unwrap()
            .effect_id();
        let rev = committed(db.commit_inverse(TransactionId::new(tx), last)?);
        sample("inverse", cycle, p);
        drain(&mut watch, tx, rev, initial)?;
        tx += 1;
        let p = Instant::now();
        let history = db.causal_history639()?;
        let last = history
            .entries()
            .iter()
            .find(|e| e.transaction() == TransactionId::new(tx - 1))
            .unwrap()
            .effect_id();
        let rev = committed(db.commit_inverse(TransactionId::new(tx), last)?);
        sample("redo", cycle, p);
        drain(&mut watch, tx, rev, initial)?;
        tx += 1;
        assert!(watch.try_recv_exact_transition532()?.is_none());
    }
    let p = Instant::now();
    let past = db
        .at(seed_revision)?
        .objects::<Item>()?
        .get(Id::new(1))?
        .unwrap();
    sample("history_point", 0, p);
    println!("PAST,1,{}", past.value().value);
    watch.close();
    drop(watch);
    drop(past);
    drop(db);
    let p = Instant::now();
    let db = Database::builder(path)
        .storage(Storage::SingleFile)
        .open()?;
    let _ = db.context::<Model>()?.items.require(Id::new(1))?;
    sample("reopen", 0, p);
    let mut rows = db.context::<Model>()?.items.all()?;
    rows.sort_by_key(|r| r.id.raw());
    for r in rows {
        println!("STATE,{},{}", r.id.raw(), r.value);
    }
    let p = Instant::now();
    let history = db.snapshot()?.native_history528()?;
    sample("history", 0, p);
    let mut entries = history.entries().iter().collect::<Vec<_>>();
    entries.sort_by_key(|e| e.transaction().raw());
    assert_eq!(entries.len() as u128, tx - 1);
    for e in entries {
        let t = e.transaction().raw();
        println!("RECEIPT,{t},{}", e.target_revision().raw() - initial);
        for ch in e.changes() {
            assert_eq!(ch.relation(), Item::relation_id());
            changes("EFFECT", t, ch.inserted(), ch.removed());
        }
    }
    Ok(())
}
