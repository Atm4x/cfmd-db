use cfmd_runtime::{Database, EquivalenceId, Query, RelationId, TransactionId, Value};
use std::{env, fs, time::Instant};

fn milliseconds(t: Instant) -> f64 { t.elapsed().as_secs_f64() * 1000.0 }
fn rss_kib() -> u64 {
    fs::read_to_string("/proc/self/status").ok()
        .and_then(|s| s.lines().find_map(|line| line.strip_prefix("VmRSS:")
            .and_then(|tail| tail.split_whitespace().next())
            .and_then(|num| num.parse().ok())))
        .unwrap_or(0)
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 4 { return Err("usage: rnd113_public_metrics path read|mutate commit_count [target]".into()); }
    let path = &args[1];
    let mode = &args[2];
    let count: usize = args[3].parse()?;
    let target: i64 = args.get(4).map_or(Ok(10001), |v| v.parse())?;
    let users = RelationId::new(50101);
    let orders = RelationId::new(50102);
    let eq = EquivalenceId::new(50103);
    let file_before = fs::metadata(path)?.len();
    let started = Instant::now();
    let db = Database::open(path)?;
    println!("OPEN,{:.6},{}", milliseconds(started), rss_kib());
    let start = Instant::now();
    let point = db.snapshot()?.execute(&Query::scan(users).filter_eq(0, Value::I64(target), eq))?;
    let npoint = point.rows().len();
    println!("POINT,{:.6},{},{}", milliseconds(start),rss_kib(),npoint);
    if npoint != 1 { return Err("point cardinality wrong".into()); }
    drop(point);
    let start = Instant::now();
    let scan = db.snapshot()?.execute(&Query::scan(users))?;
    let nrows = scan.rows().len();
    println!("COUNT_SCAN,{:.6},{},{}", milliseconds(start),rss_kib(),nrows);
    drop(scan);
    if mode == "read" { return Ok(()); }
    if mode != "mutate" { return Err("invalid mode".into()); }
    for i in 0..count {
        let v = target + 2_000_000 + i as i64;
        let t = Instant::now();
        let mut p = db.plan()?;
        p.insert(orders, vec![Value::I64(v), Value::I64(v % 13)]);
        db.commit_plan(&p, TransactionId::new(110_000 + i as u128 * 3))?;
        println!("INSERT,{:.6},{}",milliseconds(t),rss_kib());
        let t = Instant::now();
        let mut p = db.plan()?;
        p.remove(users, vec![Value::I64(target), Value::I64(if i == 0 { target % 100 } else if i % 2 == 1 { 99 } else { 1 })]);
        p.insert(users, vec![Value::I64(target), Value::I64(if i % 2 == 0 { 99 } else { 1 })]);
        db.commit_plan(&p, TransactionId::new(110_001 + i as u128 * 3))?;
        println!("UPDATE_REPLACE,{:.6},{}",milliseconds(t),rss_kib());
        let t = Instant::now();
        let mut p = db.plan()?;
        p.remove(orders, vec![Value::I64(v), Value::I64(v % 13)]);
        db.commit_plan(&p, TransactionId::new(110_002 + i as u128 * 3))?;
        println!("DELETE,{:.6},{}",milliseconds(t),rss_kib());
    }
    let file_after = fs::metadata(path)?.len();
    println!("FILE,{file_before},{file_after},{}",rss_kib());
    Ok(())
}
