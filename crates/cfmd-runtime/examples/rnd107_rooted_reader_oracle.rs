use cfmd_runtime::{Database, EquivalenceId, Query, RelationId, Value};
use std::{env, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    let path = args.get(1).ok_or("missing path")?;
    let n: i64 = args.get(2).ok_or("missing number of rows")?.parse()?;
    let t = Instant::now();
    let db = Database::open(path)?;
    println!("OPEN_MS={:.4}", t.elapsed().as_secs_f64() * 1e3);
    let s = db.snapshot()?;
    let a = RelationId::new(50101);
    let b = RelationId::new(50102);
    let eq = EquivalenceId::new(50103);
    let queries = [
        ("SCAN_COUNT", Query::scan(a).count(eq), 1_usize),
        ("GROUP_FILTER", Query::scan(a).filter_eq(1, Value::I64(42), eq), usize::try_from(n / 100)?),
        ("ABSENT", Query::scan(a).filter_eq(0, Value::I64(n + 1), eq), 0),
        ("PRESENT", Query::scan(a).filter_eq(0, Value::I64(n / 2), eq), 1),
        ("JOIN_COUNT", Query::scan(a).join_eq(Query::scan(b), 0, 0, eq).count(eq), 1),
        ("JOIN", Query::scan(a).join_eq(Query::scan(b), 0, 0, eq), usize::try_from(n)?),
    ];
    for (label, query, expected) in queries {
        let t = Instant::now();
        let value = s.execute(&query)?;
        println!("{} ms={:.4} rows={}", label, t.elapsed().as_secs_f64() * 1e3, value.rows().len());
        if value.rows().len() != expected {
            return Err(format!("{label} rows expected {expected}, received {}", value.rows().len()).into());
        }
        if label == "SCAN_COUNT" || label == "JOIN_COUNT" {
            if value.rows()[0] != vec![Value::I64(n)] {
                return Err(format!("{label} count mismatch").into());
            }
        }
    }
    Ok(())
}
