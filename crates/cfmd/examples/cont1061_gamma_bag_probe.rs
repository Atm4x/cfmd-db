use cfmd::dynamic::{
    EquivalenceId, PrimitiveEquivalence, Query, RelationId, RelationSchema, Type, Value,
};
use cfmd::{CommitOutcome, Database, ExactRelationMutation, Schema, Storage, TransactionId};
use cfmd_allocator::{HeapProbe, KernelAllocationCensus};
use std::time::Instant;

#[global_allocator]
static HEAP: HeapProbe = HeapProbe;
const L: RelationId = RelationId::new(1061101);
const R: RelationId = RelationId::new(1061102);
const TEXT_EQ: EquivalenceId = EquivalenceId::new(1061103);
const INT_EQ: EquivalenceId = EquivalenceId::new(1061104);
fn row(g: u64, upper: bool, value: u64) -> Vec<Value> {
    vec![
        Value::Text(format!("{}{g}", if upper { 'K' } else { 'k' })),
        Value::I64(value as i64),
    ]
}
fn phase<T>(name: &str, cycle: i64, f: impl FnOnce() -> T) -> T {
    let a = HeapProbe::snapshot();
    let domains = KernelAllocationCensus::snapshot();
    let started = Instant::now();
    let result = f();
    let ns = started.elapsed().as_nanos();
    let b = HeapProbe::snapshot();
    let after = KernelAllocationCensus::snapshot();
    println!("SAMPLE,{name},{cycle},{ns}");
    macro_rules! emit {
        ($name:expr,$a:expr,$b:expr) => {{
            let a = $a;
            let b = $b;
            println!(
                "ALLOC,{name},{cycle},{},{},{},{},{},{},{}",
                $name,
                b.allocations - a.allocations,
                b.grows - a.grows,
                b.requested_bytes - a.requested_bytes,
                a.live_bytes,
                b.live_bytes,
                b.peak_live_bytes
            );
        }};
    }
    emit!("heap", a, b);
    emit!("persistent", domains.persistent, after.persistent);
    emit!("metadata", domains.metadata, after.metadata);
    emit!("native", domains.native, after.native);
    emit!("physical", domains.physical, after.physical);
    emit!("history", domains.history, after.history);
    emit!(
        "history_scratch",
        domains.history_scratch,
        after.history_scratch
    );
    emit!("codec", domains.codec, after.codec);
    emit!("journal", domains.journal, after.journal);
    emit!("value", domains.value, after.value);
    result
}
fn emit_rows(op: &str, cycle: i64, rows: &[Vec<Value>]) {
    for r in rows {
        print!("ROW,{op},{cycle}");
        for v in r {
            match v {
                Value::Text(s) => print!(",{s}"),
                Value::I64(i) => print!(",{i}"),
                _ => panic!("unexpected value"),
            }
        }
        println!();
    }
    println!("COUNT,{op},{cycle},{}", rows.len());
}
fn commit(
    db: &Database,
    tx: u128,
    mutations: &[ExactRelationMutation],
) -> Result<(), Box<dyn std::error::Error>> {
    let outcome = db.commit_exact_source_native466(
        TransactionId::new(tx),
        &db.source_epoch466()?,
        mutations,
    )?;
    assert!(
        matches!(outcome, CommitOutcome::Committed { .. }),
        "{outcome:?}"
    );
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    let path = &args[1];
    let n = args[2].parse::<u64>()?;
    let cycles = args[3].parse::<u64>()?;
    assert!(n >= 128 && n % 128 == 0 && cycles <= n / 4);
    let schema = Schema::builder()
        .equivalence(TEXT_EQ, PrimitiveEquivalence::TextAsciiCaseInsensitive)
        .equivalence(INT_EQ, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(
            L,
            [Type::text(), Type::i64()],
            [TEXT_EQ, INT_EQ],
        ))
        .relation(RelationSchema::bag(
            R,
            [Type::text(), Type::i64()],
            [TEXT_EQ, INT_EQ],
        ))
        .build()?;
    let db = Database::builder(path)
        .storage(Storage::SingleFile)
        .schema(schema)
        .create()?;
    let mut tx = 1u128;
    let join = Query::scan(L).join_eq(Query::scan(R), 0, 0, TEXT_EQ);
    let anti = Query::scan(L).anti_join(Query::scan(R), 0, 0, TEXT_EQ);
    let left = Query::scan(L);
    let right = Query::scan(R);
    phase("seed", -1, || -> Result<(), Box<dyn std::error::Error>> {
        for first in (0..n / 4).step_by(32) {
            let mut l = Vec::new();
            let mut r = Vec::new();
            for g in first..first + 32 {
                l.extend([
                    row(g, true, 2 * g),
                    row(g, false, 2 * g),
                    row(g, true, 2 * g + 1),
                    row(g, false, 2 * g + 1),
                ]);
                if g % 4 != 3 {
                    r.extend([row(g, true, g), row(g, false, g)]);
                }
            }
            commit(
                &db,
                tx,
                &[
                    ExactRelationMutation {
                        relation: L,
                        inserted: l,
                        removed: vec![],
                    },
                    ExactRelationMutation {
                        relation: R,
                        inserted: r,
                        removed: vec![],
                    },
                ],
            )?;
            tx += 1;
        }
        Ok(())
    })?;
    let seed_revision = db.snapshot()?.revision();
    for cycle in 0..cycles {
        let c = cycle as i64;
        let result = phase("join", c, || db.snapshot()?.execute(&join))?;
        emit_rows("join", c, result.rows());
        drop(result);
        let result = phase("anti", c, || db.snapshot()?.execute(&anti))?;
        emit_rows("anti", c, result.rows());
        drop(result);
        phase("mixed", c, || {
            let l = ExactRelationMutation {
                relation: L,
                inserted: vec![row(cycle, true, 2 * cycle)],
                removed: vec![row(cycle, false, 2 * cycle)],
            };
            let (inserted, removed) = if cycle % 4 == 3 {
                (
                    vec![row(cycle, true, cycle), row(cycle, false, cycle)],
                    vec![],
                )
            } else {
                (
                    vec![],
                    vec![row(cycle, false, cycle), row(cycle, false, cycle)],
                )
            };
            commit(
                &db,
                tx,
                &[
                    l,
                    ExactRelationMutation {
                        relation: R,
                        inserted,
                        removed,
                    },
                ],
            )
        })?;
        tx += 1;
    }
    drop(db);
    let db = phase("reopen", -1, || {
        Database::builder(path).storage(Storage::SingleFile).open()
    })?;
    for (name, q) in [
        ("left", &left),
        ("right", &right),
        ("final_join", &join),
        ("final_anti", &anti),
    ] {
        let r = phase(name, -1, || db.snapshot()?.execute(q))?;
        emit_rows(name, -1, r.rows());
    }
    let history = phase("history_admit", -1, || db.at(seed_revision))?;
    for (name, q) in [
        ("history_left", &left),
        ("history_right", &right),
        ("history_join", &join),
        ("history_anti", &anti),
    ] {
        let r = phase(name, -1, || history.execute(q))?;
        emit_rows(name, -1, r.rows());
    }
    let receipts = phase("receipts", -1, || db.causal_history639())?;
    for e in receipts.entries() {
        println!("RECEIPT,{}", e.transaction().raw());
    }
    assert_eq!(receipts.entries().len() as u128, tx - 1);
    println!("COMPLETE");
    Ok(())
}
