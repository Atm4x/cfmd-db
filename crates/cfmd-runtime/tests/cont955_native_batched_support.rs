use cfmd_runtime::{
    EquivalenceId, ExactRelationMutation, PrimitiveEquivalence, Query, RelationId, RelationResult,
    RelationSchema, Schema, SourceNativeDatabase466 as Database, TransactionId, Type, Value,
};
use std::sync::atomic::{AtomicU64, Ordering};

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont955-batch-{}-{}.cfmd",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

#[test]
fn native_bag_support_preserves_duplicate_order_and_cold_reopen() {
    let path = path();
    let relation = RelationId::new(955_101);
    let eq = EquivalenceId::new(955_102);
    let schema = Schema::builder()
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(relation, [Type::i64()], [eq]))
        .build()
        .unwrap();
    let db = Database::create(&path, schema).unwrap();
    let first = (0..2048_i64)
        .map(|i| vec![Value::I64(i * 31 % 37)])
        .collect::<Vec<_>>();
    let second = (0..256_i64)
        .map(|i| vec![Value::I64(i * 13 % 37)])
        .collect::<Vec<_>>();
    let epoch = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(955_103),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: first.clone(),
            removed: vec![],
        }],
    )
    .unwrap();
    let retained = db.snapshot().unwrap();
    let epoch = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(955_104),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: second.clone(),
            removed: vec![],
        }],
    )
    .unwrap();
    assert_eq!(
        retained.execute(&Query::scan(relation)).unwrap(),
        RelationResult::Bag(first.clone())
    );
    let expected = first.into_iter().chain(second).collect::<Vec<_>>();
    assert_eq!(
        db.snapshot()
            .unwrap()
            .execute(&Query::scan(relation))
            .unwrap(),
        RelationResult::Bag(expected.clone())
    );
    drop(retained);
    drop(db);
    let reopened = Database::open(&path).unwrap();
    assert_eq!(
        reopened
            .snapshot()
            .unwrap()
            .execute(&Query::scan(relation))
            .unwrap(),
        RelationResult::Bag(expected)
    );
    drop(reopened);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn native_set_support_deduplicates_permuted_batch_after_recovery() {
    let path = path();
    let relation = RelationId::new(955_105);
    let eq = EquivalenceId::new(955_106);
    let schema = Schema::builder()
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::set(relation, [Type::i64()], [eq]))
        .build()
        .unwrap();
    let db = Database::create(&path, schema).unwrap();
    let epoch = db.source_epoch466().unwrap();
    let rows = (0..1024_i64)
        .map(|i| vec![Value::I64(i * 257 % 1024)])
        .collect::<Vec<_>>();
    db.commit_exact_source_native466(
        TransactionId::new(955_107),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: rows,
            removed: vec![],
        }],
    )
    .unwrap();
    db.checkpoint_source_native466().unwrap();
    drop(db);
    let recovered = Database::open(&path).unwrap();
    let actual = recovered
        .snapshot()
        .unwrap()
        .execute(&Query::scan(relation))
        .unwrap();
    let values = actual
        .rows()
        .iter()
        .map(|row| match row.as_slice() {
            [Value::I64(value)] => *value,
            _ => panic!("unexpected set row"),
        })
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(values, (0..1024_i64).collect());
    drop(recovered);
    std::fs::remove_file(path).unwrap();
}
