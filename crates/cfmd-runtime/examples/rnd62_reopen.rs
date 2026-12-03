use cfmd_runtime::{
    Database, EquivalenceId, PrimitiveEquivalence, RelationId, RelationSchema, Schema,
    TransactionId, Type, Value,
};
use std::{path::PathBuf, time::Instant};
fn rss() -> usize {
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
fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    assert!(
        args.len() >= 3,
        "usage: rnd62_reopen create|open|persist path [rows] [commits]"
    );
    let path = PathBuf::from(&args[2]);
    let start = Instant::now();
    if args[1] == "open" {
        let db = Database::open(&path).unwrap();
        println!(
            "phase=open ms={:.3} rss_kib={}",
            start.elapsed().as_secs_f64() * 1000.0,
            rss()
        );
        std::hint::black_box(db);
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
    let db = match args[1].as_str() {
        "create" => Database::create(&path, schema).unwrap(),
        "persist" => Database::memory_from_schema(schema).unwrap(),
        other => panic!("invalid mode {other}"),
    };
    for batch in 0..h {
        let begin = batch * n / h;
        let end = (batch + 1) * n / h;
        let mut plan = db.plan().unwrap();
        for i in begin..end {
            plan.insert(relation, vec![Value::I64(i as i64)]);
        }
        db.commit_plan(&plan, TransactionId::new((batch + 1) as u128))
            .unwrap();
    }
    if args[1] == "persist" {
        db.persist(&path).unwrap();
    }
    println!(
        "phase={} n={n} h={h} ms={:.3} rss_kib={}",
        args[1],
        start.elapsed().as_secs_f64() * 1000.0,
        rss()
    );
    std::hint::black_box(db);
}
