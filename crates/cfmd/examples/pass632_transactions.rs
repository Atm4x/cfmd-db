use cfmd::prelude::*;
use cfmd::full::Database as Database;
use std::hint::black_box;
use std::time::Instant;

#[derive(Clone, Debug, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "bench.pass632.record", authoritative)]
struct Record {
    #[cfmd(id)]
    id: Id<Record>,
    value: i64,
}

#[derive(CfmdSchema)]
struct BenchSchema {
    records: EntitySet<Record>,
}

fn elapsed_us(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1_000_000.0
}

fn emit(mode: &str, op: &str, n: usize, values: &mut [f64]) {
    values.sort_by(f64::total_cmp);
    let percentile = |p: usize| values[(values.len() - 1) * p / 100];
    println!(
        "CFMD,{mode},{op},{n},{},{:.4},{:.4},{:.4},{:.4}",
        values.len(),
        percentile(50),
        percentile(95),
        percentile(99),
        values.iter().sum::<f64>()
            / f64::from(u32::try_from(values.len()).expect("bounded sample count"))
    );
}

fn run(mode: &str, n: usize, reps: usize) -> Result<()> {
    let path = std::env::temp_dir().join(format!("cfmd-pass632-{}-{n}.cfmd", std::process::id()));
    if mode == "durable" {
        let _ = std::fs::remove_file(&path);
    }
    let db = if mode == "durable" {
        Database::builder(&path).create_authoritative::<BenchSchema>()?
    } else {
        Database::memory::<BenchSchema>()?
    };
    let id = Id::<Record>::new(n as u128 / 2 + 1);
    let initial = Instant::now();
    let ctx = db.context::<BenchSchema>()?;
    for i in 0..n {
        ctx.add(
            |s| &s.records,
            Record {
                id: Id::new(i as u128 + 1),
                value: i64::try_from(i).expect("bounded"),
            },
        )?;
    }
    let stage = elapsed_us(initial);
    let start = Instant::now();
    ctx.commit()?;
    let commit = elapsed_us(start);
    drop(ctx);
    emit(mode, "insert_stage", n, &mut [stage]);
    emit(mode, "insert_commit", n, &mut [commit]);
    emit(mode, "insert_full_transaction", n, &mut [stage + commit]);
    let read = db.context::<BenchSchema>()?;
    assert!(read.records.get(Id::new(n as u128 + 1000))?.is_none());
    let mut read_us = Vec::with_capacity(reps);
    let mut count_us = Vec::with_capacity(reps);
    for _ in 0..reps {
        let start = Instant::now();
        black_box(read.records.require(id)?);
        read_us.push(elapsed_us(start));
        let start = Instant::now();
        assert_eq!(read.records.count()?, n);
        count_us.push(elapsed_us(start));
    }
    drop(read);
    emit(mode, "point_require", n, &mut read_us);
    emit(mode, "count", n, &mut count_us);
    let mut update_us = Vec::with_capacity(reps);
    for i in 0..reps {
        let start = Instant::now();
        let ctx = db.context::<BenchSchema>()?;
        ctx.set(
            |s| &s.records,
            id,
            RecordFields::value,
            i64::try_from(i + n).expect("bounded"),
        )?;
        ctx.commit()?;
        update_us.push(elapsed_us(start));
    }
    emit(mode, "point_set_full_transaction", n, &mut update_us);
    let read = db.context::<BenchSchema>()?;
    assert_eq!(
        read.records.require(id)?.value,
        i64::try_from(n + reps - 1).expect("bounded")
    );
    drop(read);
    drop(db);
    if mode == "durable" {
        let file_bytes = std::fs::metadata(&path)
            .expect("durable benchmark path must exist")
            .len();
        println!(
            "CFMD,{mode},storage_bytes_total,{n},1,{file_bytes},{file_bytes},{file_bytes},{file_bytes}"
        );
        let mut reopens = Vec::with_capacity(20);
        for _ in 0..20 {
            let start = Instant::now();
            let reopened = Database::builder(&path).open()?;
            let read = reopened.context::<BenchSchema>()?;
            assert_eq!(
                read.records.require(id)?.value,
                i64::try_from(n + reps - 1).expect("bounded")
            );
            drop(read);
            drop(reopened);
            reopens.push(elapsed_us(start));
        }
        emit(mode, "reopen_point_require", n, &mut reopens);
        let _ = std::fs::remove_file(path);
    }
    Ok(())
}

fn main() -> Result<()> {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "memory".into());
    let n = std::env::args()
        .nth(2)
        .unwrap_or_else(|| "64".into())
        .parse()
        .expect("size");
    let reps = std::env::args()
        .nth(3)
        .unwrap_or_else(|| "32".into())
        .parse()
        .expect("reps");
    assert!(mode == "durable" || mode == "memory");
    assert!((1..=512).contains(&n) && (5..=1000).contains(&reps));
    println!("engine,mode,operation,rows,samples,p50_us,p95_us,p99_us,mean_us");
    run(&mode, n, reps)
}
