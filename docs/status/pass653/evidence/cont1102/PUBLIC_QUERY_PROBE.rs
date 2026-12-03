use cfmd::{CommitOutcome, Database, Encryption, EncryptionKey, ErrorKind, ExactRelationMutation, Schema, Storage, TransactionId};
use cfmd::dynamic::{EquivalenceId, MigrationHistoryPolicy, MigrationModel, MigrationRelationRule, PrimitiveEquivalence, Query, RelationId, RelationSchema, Type, Value};
use cfmd_allocator::{AllocationSnapshot, HeapProbe, KernelAllocationCensus};
use std::sync::{Arc, Barrier, atomic::{AtomicBool, AtomicU64, Ordering}};
use std::time::Instant;

#[global_allocator]
static HEAP: HeapProbe = HeapProbe;
const R: RelationId = RelationId::new(1091_001);
const EQ: EquivalenceId = EquivalenceId::new(1091_002);
fn schema(rev: u64) -> Schema {
    Schema::builder().revisions(rev, 1).equivalence(EQ, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag_with_column_ids(R, [(cfmd::RelationColumnId::new(1091_100 + u128::from(rev)), Type::i64())], [EQ])).build().unwrap()
}
fn row(value: i64) -> Vec<Value> { vec![Value::I64(value)] }
fn commit(db: &Database, tx: u128, values: &[i64]) -> (u64, u64) {
    let mut retries = 0;
    loop {
        let epoch = db.source_epoch466().unwrap();
        match db.commit_exact_source_native466(TransactionId::new(tx), &epoch,
            &[ExactRelationMutation { relation: R, inserted: values.iter().copied().map(row).collect(), removed: Vec::new() }]) {
            Ok(CommitOutcome::Committed { revision }) => return (revision.raw(), retries),
            Err(e) if e.kind() == ErrorKind::StaleRevision => retries += 1,
            other => panic!("unexpected exact writer result: {other:?}"),
        }
        assert!(retries < 100_000);
    }
}
fn emit_alloc(domain: &str, a: AllocationSnapshot, b: AllocationSnapshot) {
    println!("ALLOC,{domain},{},{},{},{},{},{},{}", b.allocations-a.allocations, b.grows-a.grows,
        b.requested_bytes-a.requested_bytes, a.live_bytes, b.live_bytes, b.peak_live_bytes, b.adopted_bytes-a.adopted_bytes);
}
fn values(db: &Database) -> Vec<i64> {
    let snapshot = db.snapshot().unwrap();
    let result = snapshot.execute(&Query::scan(R)).unwrap();
    let mut xs: Vec<_> = result.rows().iter().map(|r| match r.as_slice() { [Value::I64(x)] => *x, _ => panic!("invalid row") }).collect();
    xs.sort_unstable(); xs
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let path = &args[1]; let n: u64 = args[2].parse().unwrap(); let writers: u64 = args[3].parse().unwrap();
    let limit: u64 = args[4].parse().unwrap(); let migrating = args[5] == "migration";
    assert!(writers > 0 && n > 0 && limit > 0);
    let mode: u8 = args[6].parse().unwrap();
    let storage = if mode == 0 { Storage::Directory } else { Storage::SingleFile };
    let encryption = if mode == 2 { Encryption::aes256_gcm_siv(EncryptionKey::from_bytes([0x32; 32]).unwrap()) } else { Encryption::None };
    let db = Database::builder(path).storage(storage).encryption(encryption.clone()).schema(schema(1)).create().unwrap();
    let mut expected: Vec<i64> = (0..n as i64).collect();
    for (i, seed) in expected.chunks(128).enumerate() { commit(&db, i as u128 + 1, seed); }
    let base = db.snapshot().unwrap().revision().raw();
    let pinned = db.snapshot().unwrap();
    let original = expected.clone();
    let prepared = migrating.then(|| {
        let model = MigrationModel::new(1102, schema(2)).relation(MigrationRelationRule::Query { target: R, query: Query::scan(R).project(vec![0]) });
        let plan = db.prepare_migration(&model).unwrap();
        assert_eq!(plan.plan().global_relation_rewrites(), 1);
        plan
    });
    let stop = Arc::new(AtomicBool::new(false)); let commits = Arc::new(AtomicU64::new(0));
    let barrier = Arc::new(Barrier::new(writers as usize + 1 + usize::from(migrating)));
    let mut workers = Vec::new();
    for worker in 0..writers {
        let (db, stop, commits, barrier) = (db.clone(), stop.clone(), commits.clone(), barrier.clone());
        workers.push(std::thread::spawn(move || {
            let mut samples = Vec::with_capacity(limit as usize);
            barrier.wait();
            for i in 0..limit {
                if migrating && stop.load(Ordering::Acquire) { break; }
                let value = (n + worker * limit + i) as i64;
                let start = Instant::now();
                let (revision, retries) = commit(&db, 1_000_000 + u128::from(worker*limit+i), &[value]);
                samples.push((value, revision, retries, start.elapsed().as_nanos()));
                commits.fetch_add(1, Ordering::Release);
            }
            samples
        }));
    }
    let reader = if migrating {
        let (db, stop, barrier) = (db.clone(), stop.clone(), barrier.clone());
        Some(std::thread::spawn(move || {
            let mut samples = Vec::new(); let mut prior = 0;
            barrier.wait();
            while !stop.load(Ordering::Acquire) {
                let start = Instant::now(); let snapshot = db.snapshot().unwrap();
                let revision = snapshot.revision().raw(); assert!(revision >= prior); prior = revision;
                samples.push((snapshot.schema_revision(), start.elapsed().as_nanos()));
                std::thread::sleep(std::time::Duration::from_micros(200));
            }
            samples
        }))
    } else { None };
    let h0 = HeapProbe::snapshot(); let d0 = KernelAllocationCensus::snapshot();
    let started = Instant::now(); barrier.wait();
    let (migration_status, migration_ns, cutover, before, after) = if let Some(prepared) = &prepared {
        while commits.load(Ordering::Acquire) < writers { std::thread::yield_now(); }
        let before = commits.load(Ordering::Acquire);
        let m = Instant::now();
        let outcome = db.execute_migration_online(prepared, TransactionId::new(99_999_999), MigrationHistoryPolicy::Forget, 2);
        let elapsed = m.elapsed().as_nanos(); let after = commits.load(Ordering::Acquire);
        stop.store(true, Ordering::Release);
        match outcome {
            Ok(CommitOutcome::Committed { revision }) => ("committed", elapsed, revision.raw(), before, after),
            Err(e) if e.kind() == ErrorKind::StaleRevision => ("stale", elapsed, 0, before, after),
            other => panic!("unexpected migration result: {other:?}"),
        }
    } else { ("none", 0, 0, 0, 0) };
    let mut all = Vec::new();
    for worker in workers { all.extend(worker.join().unwrap()); }
    let reads = reader.map(|reader| reader.join().unwrap()).unwrap_or_default();
    let wall = started.elapsed().as_nanos();
    let h1 = HeapProbe::snapshot(); let d1 = KernelAllocationCensus::snapshot();
    assert_eq!(all.len() as u64, commits.load(Ordering::Acquire));
    if !migrating { assert_eq!(all.len() as u64, writers*limit); }
    expected.extend(all.iter().map(|x| x.0)); expected.sort_unstable();
    assert_eq!(values(&db), expected);
    let final_rev = db.snapshot().unwrap().revision().raw();
    let final_schema = db.snapshot().unwrap().schema_revision();
    assert_eq!(final_schema, if cutover == 0 { 1 } else { 2 });
    assert_eq!(final_rev, base + all.len() as u64 + u64::from(cutover != 0));
    let mut revisions: Vec<_> = all.iter().map(|x| x.1).collect(); if cutover != 0 { revisions.push(cutover); }
    revisions.sort_unstable(); assert_eq!(revisions, (base+1..=final_rev).collect::<Vec<_>>());
    assert_eq!(pinned.schema_revision(), 1);
    assert_eq!(pinned.execute(&Query::scan(R)).unwrap().rows(), original.iter().copied().map(row).collect::<Vec<_>>());
    drop(pinned);
    assert_eq!(migration_status, "committed");
    drop(db);
    let db = Database::builder(path).storage(storage).encryption(encryption).open().unwrap();
    assert_eq!(values(&db), expected); assert_eq!(db.snapshot().unwrap().schema_revision(), final_schema);
    println!("CONT1102_PUBLIC_QUERY,{mode},PASS,{n},{writers},{migration_ns},{before},{after}");
    println!("ORACLE,PASS,{n},{writers},{limit},{migration_status},{wall},{migration_ns},{cutover},{before},{after},{final_rev},{}", all.len());
    for (_, revision, retries, ns) in all { println!("WRITE,{revision},{retries},{ns}"); }
    for (schema, ns) in reads { println!("READ,{schema},{ns}"); }
    emit_alloc("heap", h0, h1);
    macro_rules! domains { ($($d:ident),*) => { $(emit_alloc(stringify!($d),d0.$d,d1.$d);)* }; }
    domains!(persistent,native,physical,metadata,history,history_scratch,journal,codec,value);
}
