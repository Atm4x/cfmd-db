use cfmd_runtime::{
    Database, EquivalenceId, PrimitiveEquivalence, RelationId, RelationSchema, Schema,
    TransactionId, Type, Value,
};
use std::{fs, time::Instant};

fn rss_kib() -> usize {
    fs::read_to_string("/proc/self/status")
        .unwrap()
        .lines()
        .find(|line| line.starts_with("VmRSS:"))
        .unwrap()
        .split_ascii_whitespace()
        .nth(1)
        .unwrap()
        .parse()
        .unwrap()
}

fn main() {
    let n: usize = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "10000".into())
        .parse()
        .unwrap();
    let width: usize = std::env::args()
        .nth(2)
        .unwrap_or_else(|| "1".into())
        .parse()
        .unwrap();
    assert!((1..=16).contains(&width));
    let relation = RelationId::new(94000);
    let eq = EquivalenceId::new(94001);
    let schema = Schema::builder()
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(
            relation,
            vec![Type::i64(); width],
            vec![eq; width],
        ))
        .build()
        .unwrap();
    let db = Database::memory_from_schema(schema).unwrap();
    let after_init = rss_kib();
    let batch_size: usize = std::env::args()
        .nth(3)
        .unwrap_or_else(|| n.to_string())
        .parse()
        .unwrap();
    assert!(batch_size > 0);
    let mut staged_ms = 0.0;
    let mut commit_ms = 0.0;
    let mut after_staging = 0;
    let mut before_drop = 0;
    let mut after_drop = 0;
    for (batch_idx, start_row) in (0..n).step_by(batch_size).enumerate() {
        let started = Instant::now();
        let mut plan = db.plan().unwrap();
        for i in start_row..(start_row + batch_size).min(n) {
            plan.insert(
                relation,
                (0..width)
                    .map(|j| Value::I64(i as i64 + j as i64))
                    .collect(),
            );
        }
        staged_ms += started.elapsed().as_secs_f64() * 1000.0;
        after_staging = rss_kib();
        let started = Instant::now();
        db.commit_plan(&plan, TransactionId::new(batch_idx as u128 + 1))
            .unwrap();
        commit_ms += started.elapsed().as_secs_f64() * 1000.0;
        before_drop = rss_kib();
        drop(plan);
        after_drop = rss_kib();
    }
    if n <= 100_000 {
        let read = db.snapshot().unwrap();
        let actual = read.execute(&cfmd_runtime::Query::scan(relation)).unwrap();
        assert_eq!(actual.rows().len(), n);
    }
    println!(
        "n={n},width={width},staged_ms={staged_ms:.3},commit_ms={commit_ms:.3},rss_empty_kib={after_init},rss_staged_kib={after_staging},rss_committed_plan_kib={before_drop},rss_after_plan_drop_kib={after_drop},rss_after_optional_scan_kib={}",
        rss_kib()
    );
    std::hint::black_box(db);
}
