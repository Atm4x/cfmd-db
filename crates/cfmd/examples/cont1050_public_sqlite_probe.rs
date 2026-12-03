use cfmd::{CfmdEntity, CfmdSchema, CommitOutcome, Database, EntitySet, Id, Storage, TransactionId};
use std::time::Instant;

#[derive(Debug, Clone, CfmdEntity)]
#[cfmd(key = "cont1050.bench.item", authoritative)]
struct Item { #[cfmd(id)] id: Id<Item>, value: i64 }
#[derive(CfmdSchema)]
struct Model { items: EntitySet<Item> }

fn sample(op: &str, cycle: u64, started: Instant) {
    println!("SAMPLE,{op},{cycle},{}", started.elapsed().as_nanos());
}
fn committed(outcome: CommitOutcome) {
    assert!(matches!(outcome, CommitOutcome::Committed { .. }), "{outcome:?}");
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    let (path, n, cycles) = (&args[1], args[2].parse::<u64>()?, args[3].parse::<u64>()?);
    assert!(n > 0 && cycles > 0 && n <= 1_000_000_000 && cycles <= 1_000_000_000);
    let db = Database::builder(path).storage(Storage::SingleFile).create_authoritative::<Model>()?;
    let initial = db.snapshot()?.revision().raw();
    let mut tx = 1u128;
    for first in (1..=n).step_by(128) {
        let ctx = db.context::<Model>()?.with_idempotency_key(TransactionId::new(tx))?;
        for id in first..=n.min(first + 127) {
            ctx.items.add(Item { id: Id::new(id.into()), value: id as i64 * 2 })?;
        }
        committed(ctx.commit()?); tx += 1;
    }
    for cycle in 0..cycles {
        let key = cycle % n + 1;
        let started = Instant::now();
        let point = db.context::<Model>()?.items.require(Id::new(key.into()))?;
        sample("point", cycle, started);
        println!("POINT,{cycle},{key},{}", point.value);
        let temp = n + cycle + 1;
        let started = Instant::now();
        let ctx = db.context::<Model>()?.with_idempotency_key(TransactionId::new(tx))?;
        ctx.items.add(Item { id: Id::new(temp.into()), value: -(temp as i64) })?;
        committed(ctx.commit()?); drop(ctx); sample("insert", cycle, started); tx += 1;
        let started = Instant::now();
        let ctx = db.context::<Model>()?.with_idempotency_key(TransactionId::new(tx))?;
        ctx.items.set(Id::new(key.into()), |c| c.value(), 1_000_000_000i64 + cycle as i64)?;
        committed(ctx.commit()?); drop(ctx); sample("update", cycle, started); tx += 1;
        let started = Instant::now();
        let ctx = db.context::<Model>()?.with_idempotency_key(TransactionId::new(tx))?;
        ctx.items.remove_id(Id::new(temp.into()))?;
        committed(ctx.commit()?); drop(ctx); sample("delete", cycle, started); tx += 1;
    }
    drop(db);
    let started = Instant::now();
    let db = Database::builder(path).storage(Storage::SingleFile).open()?;
    sample("reopen", 0, started);
    let mut rows = db.context::<Model>()?.items.all()?;
    rows.sort_by_key(|r| r.id.raw());
    for row in rows { println!("STATE,{},{}", row.id.raw(), row.value); }
    let history = db.causal_history639()?;
    let mut receipts = history.entries().iter().map(|e| (e.transaction().raw(), e.target_revision().raw() - initial)).collect::<Vec<_>>();
    receipts.sort_unstable();
    assert_eq!(receipts.len() as u128, tx - 1);
    for (transaction, revision) in receipts { println!("RECEIPT,{transaction},{revision}"); }
    Ok(())
}
