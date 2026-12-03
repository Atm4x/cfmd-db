use cfmd_runtime::{
    Database, EquivalenceId, PrimitiveEquivalence, RelationId, RelationSchema, Schema,
    TransactionId, Type, Value,
};
use std::{path::PathBuf, time::Instant};

fn rss() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .unwrap()
        .lines()
        .find(|l| l.starts_with("VmRSS:"))
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap()
        .parse()
        .unwrap()
}
fn sample(phase: &str, start: &Instant) {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let field = |name: &str| {
        status
            .lines()
            .find_map(|line| {
                line.strip_prefix(name)
                    .and_then(|s| s.split_whitespace().next())
                    .and_then(|v| v.parse::<u64>().ok())
            })
            .unwrap_or(0)
    };
    println!(
        "phase={phase} ms={:.3} rss_kib={} data_kib={} swap_kib={} threads={}",
        start.elapsed().as_secs_f64() * 1000.0,
        rss(),
        field("VmData:"),
        field("VmSwap:"),
        field("Threads:")
    );
}
fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    assert!(
        args.len() >= 3,
        "usage: cont235_memory_census create|open|persist path [rows] [commits]"
    );
    let start = Instant::now();
    sample("start", &start);
    let path = PathBuf::from(&args[2]);
    if args[1] == "open" {
        {
            let db = Database::open(&path).unwrap();
            sample("opened", &start);
            std::hint::black_box(&db);
        }
        sample("dropped", &start);
        return;
    }
    let n: usize = args.get(3).map(|s| s.parse().unwrap()).unwrap_or(10_000);
    let h: usize = args.get(4).map(|s| s.parse().unwrap()).unwrap_or(1);
    assert!(n > 0 && h > 0 && h <= n);
    let relation = RelationId::new(94000);
    let eq = EquivalenceId::new(94001);
    let schema = Schema::builder()
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(relation, vec![Type::i64()], vec![eq]))
        .build()
        .unwrap();
    {
        let db = match args[1].as_str() {
            "create" => Database::create(&path, schema).unwrap(),
            "memory" => Database::memory_from_schema(schema).unwrap(),
            "persist" => Database::memory_from_schema(schema).unwrap(),
            other => panic!("invalid mode {other}"),
        };
        sample("schema", &start);
        for batch in 0..h {
            let begin = batch * n / h;
            let end = (batch + 1) * n / h;
            let mut plan = db.plan().unwrap();
            for i in begin..end {
                plan.insert(relation, vec![Value::I64(i as i64)]);
            }
            sample(&format!("planned_{batch}"), &start);
            db.commit_plan(&plan, TransactionId::new((batch + 1) as u128))
                .unwrap();
            sample(&format!("committed_{batch}"), &start);
        }
        if args[1] == "persist" {
            db.persist(&path).unwrap();
            sample("persisted", &start);
        }
        std::hint::black_box(&db);
    }
    sample("dropped", &start);
}
