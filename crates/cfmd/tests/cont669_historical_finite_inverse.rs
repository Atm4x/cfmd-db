use cfmd::__private::TransactionId;
use cfmd::dynamic::{
    EquivalenceId, PrimitiveEquivalence, Query, RelationId, RelationSchema, Type, Value,
};
use cfmd::{CommitOutcome, ExactRelationMutation, Schema, Storage, native};
use std::sync::atomic::{AtomicU64, Ordering};

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont669-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn create() -> (native::Database, RelationId, std::path::PathBuf) {
    let dir = path();
    let relation = RelationId::new(669_001);
    let eq = EquivalenceId::new(669_002);
    let schema = Schema::builder()
        .revisions(669, 1)
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(relation, [Type::i64()], [eq]))
        .build()
        .unwrap();
    let db = native::builder(&dir)
        .storage(Storage::Directory)
        .schema(schema)
        .create()
        .unwrap();
    (db, relation, dir)
}

fn apply(db: &native::Database, relation: RelationId, tx: u128, add: &[i64], remove: &[i64]) {
    let source = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(tx),
        &source,
        &[ExactRelationMutation {
            relation,
            inserted: add.iter().map(|x| vec![Value::I64(*x)]).collect(),
            removed: remove.iter().map(|x| vec![Value::I64(*x)]).collect(),
        }],
    )
    .unwrap();
}

fn rows(db: &native::Database, relation: RelationId) -> Vec<Vec<Value>> {
    let mut rows = db
        .snapshot()
        .unwrap()
        .execute(&Query::scan(relation))
        .unwrap()
        .rows()
        .to_vec();
    rows.sort_by_key(|row| match row.first() {
        Some(Value::I64(value)) => *value,
        _ => i64::MIN,
    });
    rows
}

#[test]
fn cont669_disjoint_historical_inverse_commits_and_retries_across_checkpoint() {
    let (db, relation, dir) = create();
    apply(&db, relation, 669_011, &[1, 2], &[]);
    apply(&db, relation, 669_012, &[8], &[1]);
    let original = db.source_head_inverse_requirements640().unwrap().unwrap();
    apply(&db, relation, 669_013, &[9], &[]);
    assert!(
        db.commit_head_finite_inverse668(TransactionId::new(669_014), &original)
            .is_err()
    );
    assert!(matches!(
        db.commit_historical_finite_inverse669(TransactionId::new(669_014), &original)
            .unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert_eq!(
        rows(&db, relation),
        vec![
            vec![Value::I64(1)],
            vec![Value::I64(2)],
            vec![Value::I64(9)]
        ]
    );
    assert!(matches!(
        db.commit_historical_finite_inverse669(TransactionId::new(669_014), &original)
            .unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    drop(db);
    let db = native::builder(&dir)
        .storage(Storage::Directory)
        .open()
        .unwrap();
    assert!(matches!(
        db.commit_historical_finite_inverse669(TransactionId::new(669_014), &original)
            .unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    db.checkpoint_source_native466().unwrap();
    drop(db);
    let db = native::builder(&dir)
        .storage(Storage::Directory)
        .open()
        .unwrap();
    assert_eq!(
        rows(&db, relation),
        vec![
            vec![Value::I64(1)],
            vec![Value::I64(2)],
            vec![Value::I64(9)]
        ]
    );
    assert!(matches!(
        db.commit_historical_finite_inverse669(TransactionId::new(669_014), &original)
            .unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont669_conflicting_intervening_same_identity_rejects_without_publication() {
    let (db, relation, dir) = create();
    apply(&db, relation, 669_101, &[1, 2], &[]);
    apply(&db, relation, 669_102, &[8], &[1]);
    let original = db.source_head_inverse_requirements640().unwrap().unwrap();
    apply(&db, relation, 669_103, &[10], &[8]);
    let before = db.causal_history639().unwrap();
    assert!(
        db.commit_historical_finite_inverse669(TransactionId::new(669_104), &original)
            .is_err()
    );
    assert_eq!(db.causal_history639().unwrap(), before);
    assert_eq!(
        rows(&db, relation),
        vec![vec![Value::I64(2)], vec![Value::I64(10)]]
    );
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont669_disjoint_historical_inverse_rejects_reused_transaction_identity() {
    let (db, relation, dir) = create();
    apply(&db, relation, 669_201, &[1, 2], &[]);
    apply(&db, relation, 669_202, &[8], &[1]);
    let original = db.source_head_inverse_requirements640().unwrap().unwrap();
    apply(&db, relation, 669_203, &[9], &[]);
    assert!(
        db.commit_historical_finite_inverse669(TransactionId::new(669_203), &original)
            .is_err()
    );
    assert!(matches!(
        db.commit_historical_finite_inverse669(TransactionId::new(669_204), &original)
            .unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert!(
        db.commit_historical_finite_inverse669(
            TransactionId::new(669_204),
            &db.source_head_inverse_requirements640().unwrap().unwrap()
        )
        .is_err()
    );
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont669_bag_aba_cannot_impersonate_untouched_original_handle() {
    let (db, relation, dir) = create();
    apply(&db, relation, 669_301, &[1, 2], &[]);
    apply(&db, relation, 669_302, &[8], &[1]);
    let original = db.source_head_inverse_requirements640().unwrap().unwrap();
    apply(&db, relation, 669_303, &[1], &[8]);
    apply(&db, relation, 669_304, &[8], &[1]);
    let before = db.causal_history639().unwrap();
    assert!(
        db.commit_historical_finite_inverse669(TransactionId::new(669_305), &original)
            .is_err()
    );
    assert_eq!(db.causal_history639().unwrap(), before);
    assert_eq!(
        rows(&db, relation),
        vec![vec![Value::I64(2)], vec![Value::I64(8)]]
    );
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont669_disjoint_relations_with_overlapping_slot_numbers_are_independent() {
    let dir = path();
    let left = RelationId::new(669_401);
    let right = RelationId::new(669_402);
    let eq = EquivalenceId::new(669_403);
    let schema = Schema::builder()
        .revisions(669, 1)
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(left, [Type::i64()], [eq]))
        .relation(RelationSchema::bag(right, [Type::i64()], [eq]))
        .build()
        .unwrap();
    let db = native::builder(&dir)
        .storage(Storage::Directory)
        .schema(schema)
        .create()
        .unwrap();
    apply(&db, left, 669_411, &[1], &[]);
    apply(&db, left, 669_412, &[8], &[1]);
    let original = db.source_head_inverse_requirements640().unwrap().unwrap();
    apply(&db, right, 669_413, &[1], &[]);
    apply(&db, right, 669_414, &[8], &[1]);
    assert!(matches!(
        db.commit_historical_finite_inverse669(TransactionId::new(669_415), &original)
            .unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert_eq!(rows(&db, left), vec![vec![Value::I64(1)]]);
    assert_eq!(rows(&db, right), vec![vec![Value::I64(8)]]);
    drop(db);
    let db = native::builder(&dir)
        .storage(Storage::Directory)
        .open()
        .unwrap();
    assert!(matches!(
        db.commit_historical_finite_inverse669(TransactionId::new(669_415), &original)
            .unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}
