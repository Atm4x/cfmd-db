use cfmd::prelude::*;
use cfmd::full::Database as Database;
use std::hint::black_box;
use std::time::Instant;

#[derive(Clone, Debug, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "bench.pass631.record", authoritative)]
struct Record {
    #[cfmd(id)]
    id: Id<Record>,
    value: i64,
}

#[derive(CfmdSchema)]
struct BenchSchema {
    records: EntitySet<Record>,
}

fn measured(mut f: impl FnMut() -> Result<()>, reps: usize) -> Result<f64> {
    let mut timings = Vec::new();
    for _ in 0..5 {
        let start = Instant::now();
        for _ in 0..reps {
            f()?;
        }
        timings.push(
            start.elapsed().as_secs_f64() * 1e6
                / f64::from(u32::try_from(reps).expect("bounded benchmark repetitions")),
        );
    }
    timings.sort_by(f64::total_cmp);
    Ok(timings[timings.len() / 2])
}

fn main() -> Result<()> {
    let n: usize = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "64".into())
        .parse()
        .unwrap();
    assert!((1..=512).contains(&n));
    let db = Database::memory::<BenchSchema>()?;
    let ctx = db.context::<BenchSchema>()?;
    let start = Instant::now();
    for i in 0..n {
        ctx.add(
            |s| &s.records,
            Record {
                id: Id::new(i as u128 + 1),
                value: i64::try_from(i).expect("benchmark row fits i64"),
            },
        )?;
    }
    let stage_us = start.elapsed().as_secs_f64() * 1e6;
    let start = Instant::now();
    ctx.commit()?;
    let insert_commit_us = start.elapsed().as_secs_f64() * 1e6;
    drop(ctx);
    let read = db.context::<BenchSchema>()?;
    let id = Id::<Record>::new(n as u128 / 2 + 1);
    let get_us = measured(
        || {
            black_box(read.records.require(id)?);
            Ok(())
        },
        10,
    )?;
    let count_us = measured(
        || {
            assert_eq!(read.records.count()?, n);
            Ok(())
        },
        3,
    )?;
    drop(read);
    let mut counter = 0_i64;
    let mutation_us = measured(
        || {
            let ctx = db.context::<BenchSchema>()?;
            counter += 1;
            ctx.set(|s| &s.records, id, RecordFields::value, counter)?;
            ctx.commit()?;
            Ok(())
        },
        2,
    )?;
    let read = db.context::<BenchSchema>()?;
    assert_eq!(read.records.require(id)?.value, counter);
    println!("engine,operation,rows,median_us,reps,unit,scope");
    println!(
        "CFMD-public,stage_insert,{n},{stage_us:.4},1,microsecond,typed scoped Context::add N records"
    );
    println!(
        "CFMD-public,commit_insert,{n},{insert_commit_us:.4},1,microsecond,in-memory Context::commit N inserts"
    );
    println!(
        "CFMD-public,point_require,{n},{get_us:.4},10,microsecond,typed Context EntitySet require"
    );
    println!("CFMD-public,count,{n},{count_us:.4},3,microsecond,typed Context EntitySet count");
    println!(
        "CFMD-public,point_set_commit,{n},{mutation_us:.4},2,microsecond,Context construction + set + full in-memory commit"
    );
    drop(read);
    let path = std::env::temp_dir().join(format!("cfmd-pass631-{}-{}.cfmd", std::process::id(), n));
    let _ = std::fs::remove_file(&path);
    let start = Instant::now();
    db.persist(&path)?;
    let persist_us = start.elapsed().as_secs_f64() * 1e6;
    drop(db);
    let reopen_us = measured(
        || {
            let reopened = Database::builder(&path).open()?;
            let snapshot = reopened.context::<BenchSchema>()?;
            assert_eq!(snapshot.records.require(id)?.value, counter);
            drop(snapshot);
            drop(reopened);
            Ok(())
        },
        2,
    )?;
    println!(
        "CFMD-public,memory_persist,{n},{persist_us:.4},1,microsecond,memory database publish as durable single-file"
    );
    println!(
        "CFMD-public,reopen_point_require,{n},{reopen_us:.4},2,microsecond,single-file warm reopen plus typed Context require"
    );
    let _ = std::fs::remove_file(&path);
    Ok(())
}
