use cfmd::__private::TransactionId;
use cfmd::dynamic::{
    EquivalenceId, PrimitiveEquivalence, Query, RelationId, RelationSchema, Type, Value,
};
use cfmd::{CommitOutcome, ExactRelationMutation, Schema, Storage, native};
use std::sync::atomic::{AtomicU64, Ordering};

fn copy_tree(source: &std::path::Path, target: &std::path::Path) {
    std::fs::create_dir_all(target).unwrap();
    for entry in std::fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        let destination = target.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &destination);
        } else {
            std::fs::copy(entry.path(), destination).unwrap();
        }
    }
}

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont668-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

#[test]
fn cont668_public_finite_head_inverse_preserves_bag_and_idempotency_across_checkpoint() {
    let dir = path();
    let relation = RelationId::new(668_001);
    let eq = EquivalenceId::new(668_002);
    let schema = Schema::builder()
        .revisions(668, 1)
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(relation, [Type::i64()], [eq]))
        .build()
        .unwrap();
    let db: native::Database = native::builder(&dir)
        .storage(Storage::Directory)
        .schema(schema)
        .create()
        .unwrap();
    let epoch = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(668_101),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(3)], vec![Value::I64(4)]],
            removed: vec![],
        }],
    )
    .unwrap();
    let epoch = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(668_102),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(8)]],
            removed: vec![vec![Value::I64(3)]],
        }],
    )
    .unwrap();
    let ticket = db.source_head_inverse_requirements640().unwrap().unwrap();
    assert_eq!(ticket.retire_count(), 1);
    assert_eq!(ticket.reinstate_count(), 1);
    assert_eq!(ticket.replace_count(), 0);
    assert!(matches!(
        db.commit_head_finite_inverse668(TransactionId::new(668_103), &ticket)
            .unwrap(),
        CommitOutcome::Committed { .. }
    ));
    let result = db
        .snapshot()
        .unwrap()
        .execute(&Query::scan(relation))
        .unwrap();
    assert_eq!(
        result
            .rows()
            .iter()
            .filter(|row| **row == vec![Value::I64(3)])
            .count(),
        1
    );
    assert_eq!(
        result
            .rows()
            .iter()
            .filter(|row| **row == vec![Value::I64(4)])
            .count(),
        1
    );
    assert_eq!(result.rows().len(), 2);
    assert!(matches!(
        db.commit_head_finite_inverse668(TransactionId::new(668_103), &ticket)
            .unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    assert!(
        db.commit_head_finite_inverse668(TransactionId::new(668_104), &ticket)
            .is_err()
    );
    drop(db);
    let reopened: native::Database = native::builder(&dir)
        .storage(Storage::Directory)
        .open()
        .unwrap();
    assert!(matches!(
        reopened
            .commit_head_finite_inverse668(TransactionId::new(668_103), &ticket)
            .unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    reopened.checkpoint_source_native466().unwrap();
    drop(reopened);
    let checkpointed: native::Database = native::builder(&dir)
        .storage(Storage::Directory)
        .open()
        .unwrap();
    assert!(matches!(
        checkpointed
            .commit_head_finite_inverse668(TransactionId::new(668_103), &ticket)
            .unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    drop(checkpointed);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont668_torn_mixed_inverse_wal_never_partially_changes_bag_head() {
    let dir = path();
    let relation = RelationId::new(668_201);
    let eq = EquivalenceId::new(668_202);
    let schema = Schema::builder()
        .revisions(668, 1)
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(relation, [Type::i64()], [eq]))
        .build()
        .unwrap();
    let db: native::Database = native::builder(&dir)
        .storage(Storage::Directory)
        .schema(schema)
        .create()
        .unwrap();
    let epoch = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(668_211),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(3)], vec![Value::I64(4)]],
            removed: vec![],
        }],
    )
    .unwrap();
    let epoch = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(668_212),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(8)]],
            removed: vec![vec![Value::I64(3)]],
        }],
    )
    .unwrap();
    let ticket = db.source_head_inverse_requirements640().unwrap().unwrap();
    let wal = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|file| {
            file.extension().is_some_and(|ext| ext == "cfna")
                && std::fs::metadata(file).unwrap().len() > 0
        })
        .unwrap();
    let before = std::fs::read(&wal).unwrap();
    db.commit_head_finite_inverse668(TransactionId::new(668_213), &ticket)
        .unwrap();
    let after = std::fs::read(&wal).unwrap();
    assert!(after.len() > before.len());
    drop(db);
    let cuts = [
        before.len(),
        before.len() + 1,
        (before.len() + after.len()) / 2,
        after.len() - 1,
        after.len(),
    ];
    let mut pre_count = 0;
    let mut post_count = 0;
    for cut in cuts {
        let probe = path();
        copy_tree(&dir, &probe);
        std::fs::write(probe.join(wal.file_name().unwrap()), &after[..cut]).unwrap();
        {
            let recovered = native::builder(&probe)
                .storage(Storage::Directory)
                .open()
                .unwrap();
            let inverse_committed = recovered
                .causal_history639()
                .unwrap()
                .entries()
                .iter()
                .any(|event| event.transaction() == TransactionId::new(668_213));
            assert_eq!(inverse_committed, cut == after.len());
            let result = recovered
                .snapshot()
                .unwrap()
                .execute(&Query::scan(relation))
                .unwrap();
            let rows = result.rows();
            if inverse_committed {
                post_count += 1;
                assert_eq!(rows.len(), 2);
                assert!(rows.iter().any(|row| *row == vec![Value::I64(3)]));
                assert!(rows.iter().any(|row| *row == vec![Value::I64(4)]));
                assert!(matches!(
                    recovered
                        .commit_head_finite_inverse668(TransactionId::new(668_213), &ticket)
                        .unwrap(),
                    CommitOutcome::AlreadyCommitted { .. }
                ));
            } else {
                pre_count += 1;
                assert_eq!(rows.len(), 2);
                assert!(rows.iter().any(|row| *row == vec![Value::I64(8)]));
                assert!(rows.iter().any(|row| *row == vec![Value::I64(4)]));
            }
        }
        std::fs::remove_dir_all(probe).unwrap();
    }
    assert!(pre_count > 0 && post_count > 0);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont668_set_swap_finite_inverse_restores_source_set_without_intermediate_conflict() {
    let dir = path();
    let relation = RelationId::new(668_301);
    let eq = EquivalenceId::new(668_302);
    let schema = Schema::builder()
        .revisions(668, 1)
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::set(relation, [Type::i64()], [eq]))
        .build()
        .unwrap();
    let db: native::Database = native::builder(&dir)
        .storage(Storage::Directory)
        .schema(schema)
        .create()
        .unwrap();
    let epoch = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(668_311),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(1)], vec![Value::I64(2)]],
            removed: vec![],
        }],
    )
    .unwrap();
    let epoch = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(668_312),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(3)]],
            removed: vec![vec![Value::I64(1)]],
        }],
    )
    .unwrap();
    let ticket = db.source_head_inverse_requirements640().unwrap().unwrap();
    assert_eq!(
        (
            ticket.retire_count(),
            ticket.reinstate_count(),
            ticket.replace_count()
        ),
        (1, 1, 0)
    );
    assert!(matches!(
        db.commit_head_finite_inverse668(TransactionId::new(668_313), &ticket)
            .unwrap(),
        CommitOutcome::Committed { .. }
    ));
    let result = db
        .snapshot()
        .unwrap()
        .execute(&Query::scan(relation))
        .unwrap();
    assert_eq!(result.rows().len(), 2);
    assert!(result.rows().iter().any(|row| *row == vec![Value::I64(1)]));
    assert!(result.rows().iter().any(|row| *row == vec![Value::I64(2)]));
    assert!(
        db.commit_head_finite_inverse668(TransactionId::new(668_314), &ticket)
            .is_err()
    );
    drop(db);
    let reopened: native::Database = native::builder(&dir)
        .storage(Storage::Directory)
        .open()
        .unwrap();
    assert!(matches!(
        reopened
            .commit_head_finite_inverse668(TransactionId::new(668_313), &ticket)
            .unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}
