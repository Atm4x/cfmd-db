use cfmd::__private::TransactionId;
use cfmd::dynamic::{
    EquivalenceId, PrimitiveEquivalence, Query, RelationId, RelationSchema, Type, Value,
};
use cfmd::{CommitOutcome, ExactRelationMutation, Schema, Storage, native};
use std::sync::atomic::{AtomicU64, Ordering};

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont642-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn schema() -> (Schema, RelationId) {
    let relation = RelationId::new(642_001);
    let eq = EquivalenceId::new(642_002);
    (
        Schema::builder()
            .revisions(642, 1)
            .equivalence(eq, PrimitiveEquivalence::I64Exact)
            .relation(RelationSchema::bag(relation, [Type::i64()], [eq]))
            .build()
            .unwrap(),
        relation,
    )
}

#[test]
fn cont642_inverse_create_duplicates_commits_new_causal_effect_and_survives_reopen() {
    let dir = path();
    let _ = std::fs::remove_dir_all(&dir);
    let (schema, relation) = schema();
    let db: native::Database = native::builder(&dir)
        .storage(Storage::Directory)
        .schema(schema)
        .create()
        .unwrap();
    let epoch = db.source_epoch466().unwrap();
    let create = TransactionId::new(642_003);
    assert!(matches!(
        db.commit_exact_source_native466(
            create,
            &epoch,
            &[ExactRelationMutation {
                relation,
                inserted: vec![vec![Value::I64(7)], vec![Value::I64(7)]],
                removed: vec![],
            }]
        )
        .unwrap(),
        CommitOutcome::Committed { .. }
    ));
    let before = db.snapshot().unwrap();
    let history_before = before.causal_history639().unwrap();
    let inverse_ticket = before
        .source_head_inverse_requirements640()
        .unwrap()
        .unwrap();
    assert!(
        db.commit_head_create_inverse642(create, &inverse_ticket)
            .is_err()
    );
    let inverse_tx = TransactionId::new(642_004);
    assert!(matches!(
        db.commit_head_create_inverse642(inverse_tx, &inverse_ticket)
            .unwrap(),
        CommitOutcome::Committed { .. }
    ));
    let after = db.snapshot().unwrap();
    assert!(
        after
            .execute(&Query::scan(relation))
            .unwrap()
            .rows()
            .is_empty()
    );
    let history_after = after.causal_history639().unwrap();
    assert_eq!(
        history_after.entries().len(),
        history_before.entries().len() + 1
    );
    assert!(
        history_after
            .entries()
            .iter()
            .any(|event| event.transaction() == inverse_tx)
    );
    assert!(matches!(
        db.commit_head_create_inverse642(inverse_tx, &inverse_ticket)
            .unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    assert!(
        db.commit_head_create_inverse642(TransactionId::new(642_005), &inverse_ticket)
            .is_err()
    );
    drop(after);
    drop(before);
    drop(db);
    let reopened: native::Database = native::builder(&dir)
        .storage(Storage::Directory)
        .open()
        .unwrap();
    assert!(
        reopened
            .snapshot()
            .unwrap()
            .execute(&Query::scan(relation))
            .unwrap()
            .rows()
            .is_empty()
    );
    assert!(
        reopened
            .causal_history639()
            .unwrap()
            .entries()
            .iter()
            .any(|event| event.transaction() == inverse_tx)
    );
    assert!(matches!(
        reopened
            .commit_head_create_inverse642(inverse_tx, &inverse_ticket)
            .unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    reopened.checkpoint_source_native466().unwrap();
    drop(reopened);
    let checkpointed: native::Database = native::builder(&dir)
        .storage(Storage::Directory)
        .open()
        .unwrap();
    assert!(
        checkpointed
            .snapshot()
            .unwrap()
            .execute(&Query::scan(relation))
            .unwrap()
            .rows()
            .is_empty()
    );
    assert!(matches!(
        checkpointed
            .commit_head_create_inverse642(inverse_tx, &inverse_ticket)
            .unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    drop(checkpointed);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn cont642_inverse_rejects_wrong_relation_head_and_foreign_source() {
    let dir = path();
    let other_dir = path();
    let (schema, relation) = schema();
    let a: native::Database = native::builder(&dir)
        .storage(Storage::Directory)
        .schema(schema.clone())
        .create()
        .unwrap();
    let b: native::Database = native::builder(&other_dir)
        .storage(Storage::Directory)
        .schema(schema)
        .create()
        .unwrap();
    let foreign_epoch = b.source_epoch466().unwrap();
    b.commit_exact_source_native466(
        TransactionId::new(642_009),
        &foreign_epoch,
        &[ExactRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(99)]],
            removed: vec![],
        }],
    )
    .unwrap();
    let foreign = b.source_head_inverse_requirements640().unwrap().unwrap();
    assert!(
        a.commit_head_create_inverse642(TransactionId::new(642_010), &foreign)
            .is_err()
    );
    let epoch = a.source_epoch466().unwrap();
    a.commit_exact_source_native466(
        TransactionId::new(642_011),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(3)]],
            removed: vec![],
        }],
    )
    .unwrap();
    let epoch = a.source_epoch466().unwrap();
    a.commit_exact_source_native466(
        TransactionId::new(642_012),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: vec![],
            removed: vec![vec![Value::I64(3)]],
        }],
    )
    .unwrap();
    let latest = a.source_head_inverse_requirements640().unwrap().unwrap();
    assert!(
        a.commit_head_create_inverse642(TransactionId::new(642_013), &latest)
            .is_err()
    );
    drop(a);
    drop(b);
    std::fs::remove_dir_all(dir).unwrap();
    std::fs::remove_dir_all(other_dir).unwrap();
}

#[test]
fn cont642_inverse_later_equal_bag_create_preserves_prior_occurrence_across_wal() {
    let dir = path();
    let (schema, relation) = schema();
    let db: native::Database = native::builder(&dir)
        .storage(Storage::Directory)
        .schema(schema)
        .create()
        .unwrap();
    let epoch = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(642_040),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(13)]],
            removed: vec![],
        }],
    )
    .unwrap();
    let epoch = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(642_041),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(13)]],
            removed: vec![],
        }],
    )
    .unwrap();
    let proof = db.source_head_inverse_requirements640().unwrap().unwrap();
    assert_eq!(proof.retire_count(), 1);
    assert!(matches!(
        db.commit_head_create_inverse642(TransactionId::new(642_042), &proof)
            .unwrap(),
        CommitOutcome::Committed { .. }
    ));
    let current = db.snapshot().unwrap();
    assert_eq!(
        current.execute(&Query::scan(relation)).unwrap().rows(),
        &[vec![Value::I64(13)]]
    );
    drop(current);
    drop(db);
    let reopened: native::Database = native::builder(&dir)
        .storage(Storage::Directory)
        .open()
        .unwrap();
    assert_eq!(
        reopened
            .snapshot()
            .unwrap()
            .execute(&Query::scan(relation))
            .unwrap()
            .rows(),
        &[vec![Value::I64(13)]]
    );
    assert!(matches!(
        reopened
            .commit_head_create_inverse642(TransactionId::new(642_042), &proof)
            .unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    reopened.checkpoint_source_native466().unwrap();
    drop(reopened);
    let cold: native::Database = native::builder(&dir)
        .storage(Storage::Directory)
        .open()
        .unwrap();
    assert_eq!(
        cold.snapshot()
            .unwrap()
            .execute(&Query::scan(relation))
            .unwrap()
            .rows(),
        &[vec![Value::I64(13)]]
    );
    drop(cold);
    std::fs::remove_dir_all(dir).unwrap();
}
