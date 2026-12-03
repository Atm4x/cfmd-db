use cfmd::{native, full, CommitOutcome, ExactRelationMutation, Schema, Storage};
use cfmd::dynamic::{EquivalenceId, PrimitiveEquivalence, Query, RelationId, RelationSchema, Type, Value};
use cfmd::__private::TransactionId;
use std::sync::atomic::{AtomicU64, Ordering};

fn temporary_directory(label: &str) -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont638-{label}-{}-{}",
        std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn bag_schema(relation: RelationId, equivalence: EquivalenceId) -> Schema {
    Schema::builder().revisions(638, 1)
        .equivalence(equivalence, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(relation, [Type::i64()], [equivalence]))
        .build().unwrap()
}

#[test]
fn native_namespace_preserves_duplicate_bag_and_idempotency_across_checkpoint_reopen() {
    let path = temporary_directory("native");
    let _ = std::fs::remove_dir_all(&path);
    let relation = RelationId::new(638_001);
    let equivalence = EquivalenceId::new(638_002);
    let db: native::Database = native::builder(&path).storage(Storage::Directory)
        .schema(bag_schema(relation, equivalence)).create().unwrap();
    let epoch = db.source_epoch466().unwrap();
    let inserted = [ExactRelationMutation {
        relation,
        inserted: vec![vec![Value::I64(8)], vec![Value::I64(8)]],
        removed: vec![],
    }];
    assert!(matches!(db.commit_exact_source_native466(TransactionId::new(638_003), &epoch, &inserted).unwrap(), CommitOutcome::Committed { .. }));
    assert!(matches!(db.commit_exact_source_native466(TransactionId::new(638_003), &epoch, &inserted).unwrap(), CommitOutcome::AlreadyCommitted { .. }));
    assert_eq!(db.snapshot().unwrap().execute(&Query::scan(relation)).unwrap().rows().len(), 2);
    db.checkpoint_source_native466().unwrap();
    drop(db);

    let reopened: native::Database = native::builder(&path).storage(Storage::Directory).open().unwrap();
    assert_eq!(reopened.snapshot().unwrap().execute(&Query::scan(relation)).unwrap().rows(),
        &[vec![Value::I64(8)], vec![Value::I64(8)]]);
    assert!(matches!(reopened.commit_exact_source_native466(
        TransactionId::new(638_003), &epoch, &inserted).unwrap(), CommitOutcome::AlreadyCommitted { .. }));
    let live_epoch = reopened.source_epoch466().unwrap();
    let plus = [ExactRelationMutation {
        relation,
        inserted: vec![vec![Value::I64(9)]],
        removed: vec![],
    }];
    assert!(matches!(reopened.commit_exact_source_native466(TransactionId::new(638_004), &live_epoch, &plus).unwrap(), CommitOutcome::Committed { .. }));
    drop(reopened);
    let last = native::builder(&path).storage(Storage::Directory).open().unwrap();
    assert_eq!(last.snapshot().unwrap().execute(&Query::scan(relation)).unwrap().rows(),
        &[vec![Value::I64(8)], vec![Value::I64(8)], vec![Value::I64(9)]]);
    drop(last);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn full_namespace_keeps_explicit_historical_owner_for_compatible_consumers() {
    let path = temporary_directory("full");
    let _ = std::fs::remove_dir_all(&path);
    let relation = RelationId::new(638_011);
    let equivalence = EquivalenceId::new(638_012);
    let db: full::Database = full::builder(&path).storage(Storage::Directory)
        .schema(bag_schema(relation, equivalence)).create().unwrap();
    let expected_revision = db.snapshot().unwrap().revision();
    drop(db);
    let reopened: full::Database = full::builder(&path).storage(Storage::Directory).open().unwrap();
    assert_eq!(reopened.snapshot().unwrap().revision(), expected_revision);
    assert!(reopened.snapshot().unwrap().execute(&Query::scan(relation)).unwrap().rows().is_empty());
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}
