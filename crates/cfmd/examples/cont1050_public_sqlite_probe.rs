use cfmd::{
    CfmdEntity, CfmdSchema, CommitOutcome, Database, EntitySet, Id, Storage, TransactionId,
};
use std::time::Instant;

#[derive(Debug, Clone, CfmdEntity)]
#[cfmd(key = "cont1050.bench.item", authoritative)]
struct Item {
    #[cfmd(id)]
    id: Id<Item>,
    value: i64,
}
#[derive(CfmdSchema)]
struct Model {
    items: EntitySet<Item>,
}

fn sample(op: &str, cycle: u64, started: Instant) {
    println!("SAMPLE,{op},{cycle},{}", started.elapsed().as_nanos());
}
fn committed(outcome: CommitOutcome) {
    assert!(
        matches!(outcome, CommitOutcome::Committed { .. }),
        "{outcome:?}"
    );
}
fn prepare(path: &str, n: u64) -> cfmd::Result<(Database, u64, u128)> {
    let db = Database::builder(path)
        .storage(Storage::SingleFile)
        .create_authoritative::<Model>()?;
    let initial = db.snapshot()?.revision().raw();
    let mut tx = 1u128;
    for first in (1..=n).step_by(128) {
        let ctx = db
            .context::<Model>()?
            .with_idempotency_key(TransactionId::new(tx))?;
        for id in first..=n.min(first + 127) {
            ctx.items.add(Item {
                id: Id::new(id.into()),
                value: id as i64 * 2,
            })?;
        }
        committed(ctx.commit()?);
        tx += 1;
    }
    Ok((db, initial, tx))
}

fn reopen(path: &str) -> cfmd::Result<Database> {
    let builder = Database::builder(path).storage(Storage::SingleFile);
    let started = Instant::now();
    let db = builder.open()?;
    sample("reopen", 0, started);
    Ok(db)
}

fn parse_count(value: &str) -> Result<u64, Box<dyn std::error::Error>> {
    let count = value.parse()?;
    if !(1..=1_000_000_000).contains(&count) {
        return Err("count must be in 1..=1000000000".into());
    }
    Ok(count)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let (path, n, cycles) = match args.as_slice() {
        [mode, path, n] if mode == "prepare" => {
            let n = parse_count(n)?;
            let (db, _, next_tx) = prepare(path, n)?;
            drop(db);
            println!("PREPARED,{n},{}", next_tx - 1);
            return Ok(());
        }
        [mode, path] if mode == "reopen-only" => {
            drop(reopen(path)?);
            return Ok(());
        }
        [path, n, cycles] => (path, parse_count(n)?, parse_count(cycles)?),
        _ => return Err("usage: cont1050_public_sqlite_probe <path> <rows> <cycles> | prepare <path> <rows> | reopen-only <path>".into()),
    };
    let (db, initial, mut tx) = prepare(path, n)?;
    for cycle in 0..cycles {
        let key = cycle % n + 1;
        let started = Instant::now();
        let point = db.context::<Model>()?.items.require(Id::new(key.into()))?;
        sample("point", cycle, started);
        println!("POINT,{cycle},{key},{}", point.value);
        let temp = n + cycle + 1;
        let started = Instant::now();
        let ctx = db
            .context::<Model>()?
            .with_idempotency_key(TransactionId::new(tx))?;
        ctx.items.add(Item {
            id: Id::new(temp.into()),
            value: -(temp as i64),
        })?;
        committed(ctx.commit()?);
        drop(ctx);
        sample("insert", cycle, started);
        tx += 1;
        let started = Instant::now();
        let ctx = db
            .context::<Model>()?
            .with_idempotency_key(TransactionId::new(tx))?;
        ctx.items.set(
            Id::new(key.into()),
            |c| c.value(),
            1_000_000_000i64 + cycle as i64,
        )?;
        committed(ctx.commit()?);
        drop(ctx);
        sample("update", cycle, started);
        tx += 1;
        let started = Instant::now();
        let ctx = db
            .context::<Model>()?
            .with_idempotency_key(TransactionId::new(tx))?;
        ctx.items.remove_id(Id::new(temp.into()))?;
        committed(ctx.commit()?);
        drop(ctx);
        sample("delete", cycle, started);
        tx += 1;
    }
    drop(db);
    let db = reopen(path)?;
    let mut rows = db.context::<Model>()?.items.all()?;
    rows.sort_by_key(|r| r.id.raw());
    for row in rows {
        println!("STATE,{},{}", row.id.raw(), row.value);
    }
    let history = db.causal_history639()?;
    let mut receipts = history
        .entries()
        .iter()
        .map(|e| (e.transaction().raw(), e.target_revision().raw() - initial))
        .collect::<Vec<_>>();
    receipts.sort_unstable();
    assert_eq!(receipts.len() as u128, tx - 1);
    for (transaction, revision) in receipts {
        println!("RECEIPT,{transaction},{revision}");
    }
    Ok(())
}
