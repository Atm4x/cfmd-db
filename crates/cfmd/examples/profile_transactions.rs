use cfmd::{CfmdEntity, CfmdSchema, CommitOutcome, Database, EntitySet, Id, TransactionId};
use std::{hint::black_box, time::Instant};

#[derive(Clone, Debug, CfmdEntity)]
#[cfmd(key = "profile.transaction.record", authoritative)]
struct Record {
    #[cfmd(id)]
    id: Id<Record>,
    value: i64,
}

#[derive(CfmdSchema)]
struct Model {
    records: EntitySet<Record>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let rows = args.next().map_or(Ok(4096), |arg| arg.parse::<u64>())?;
    let iterations = args.next().map_or(Ok(32768), |arg| arg.parse::<u64>())?;
    if rows == 0 || iterations == 0 || args.next().is_some() {
        return Err("usage: profile_transactions [positive rows] [positive iterations]".into());
    }

    let db = Database::create_volatile(Model::definition()?)?;
    let mut transaction = 1u128;
    for batch in (1..=rows).step_by(128) {
        let context = db
            .context::<Model>()?
            .with_idempotency_key(TransactionId::new(transaction))?;
        for row in batch..=rows.min(batch.saturating_add(127)) {
            context.records.add(Record {
                id: Id::new(row.into()),
                value: i64::try_from(row)?,
            })?;
        }
        assert!(matches!(context.commit()?, CommitOutcome::Committed { .. }));
        transaction += 1;
    }

    let start = Instant::now();
    for iteration in 0..iterations {
        let id = Id::new((iteration % rows + 1).into());
        let context = db
            .context::<Model>()?
            .with_idempotency_key(TransactionId::new(transaction + u128::from(iteration)))?;
        let value = black_box(context.records.require(id)?.value).wrapping_add(1);
        context.records.set(id, |fields| fields.value(), value)?;
        assert!(matches!(context.commit()?, CommitOutcome::Committed { .. }));
    }
    let elapsed = start.elapsed();
    assert_eq!(
        db.context::<Model>()?.records.count()?,
        usize::try_from(rows)?
    );
    println!(
        "rows={rows} transactions={iterations} elapsed_ms={:.3}",
        elapsed.as_secs_f64() * 1_000.0
    );
    Ok(())
}
