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
        "cfmd-cont643-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn schema() -> (Schema, RelationId) {
    let relation = RelationId::new(643_001);
    let eq = EquivalenceId::new(643_002);
    (
        Schema::builder()
            .revisions(643, 1)
            .equivalence(eq, PrimitiveEquivalence::I64Exact)
            .relation(RelationSchema::bag(relation, [Type::i64()], [eq]))
            .build()
            .unwrap(),
        relation,
    )
}

#[test]
fn cont643_delete_reinstate_fresh_occurrence_survives_cold_reopen_checkpoint_and_retry() {
    let dir = path();
    let _ = std::fs::remove_dir_all(&dir);
    let (schema, relation) = schema();
    let db: native::Database = native::builder(&dir)
        .storage(Storage::Directory)
        .schema(schema)
        .create()
        .unwrap();
    let epoch = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(643_101),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(13)], vec![Value::I64(13)]],
            removed: vec![],
        }],
    )
    .unwrap();
    let epoch = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(643_102),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: vec![],
            removed: vec![vec![Value::I64(13)]],
        }],
    )
    .unwrap();
    let inverse = db.source_head_inverse_requirements640().unwrap().unwrap();
    assert_eq!(inverse.retire_count(), 0);
    assert_eq!(inverse.reinstate_count(), 1);
    assert_eq!(inverse.replace_count(), 0);
    let undo = TransactionId::new(643_103);
    assert!(matches!(
        db.commit_head_delete_inverse643(undo, &inverse).unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert_eq!(
        db.snapshot()
            .unwrap()
            .execute(&Query::scan(relation))
            .unwrap()
            .rows(),
        &[vec![Value::I64(13)], vec![Value::I64(13)]]
    );
    assert!(matches!(
        db.commit_head_delete_inverse643(undo, &inverse).unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    assert!(
        db.commit_head_delete_inverse643(TransactionId::new(643_104), &inverse)
            .is_err()
    );
    assert!(
        db.commit_head_create_inverse642(TransactionId::new(643_105), &inverse)
            .is_err()
    );
    drop(db);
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
        &[vec![Value::I64(13)], vec![Value::I64(13)]]
    );
    assert!(matches!(
        cold.commit_head_delete_inverse643(undo, &inverse).unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    cold.checkpoint_source_native466().unwrap();
    drop(cold);
    let checkpointed: native::Database = native::builder(&dir)
        .storage(Storage::Directory)
        .open()
        .unwrap();
    assert_eq!(
        checkpointed
            .snapshot()
            .unwrap()
            .execute(&Query::scan(relation))
            .unwrap()
            .rows(),
        &[vec![Value::I64(13)], vec![Value::I64(13)]]
    );
    assert!(matches!(
        checkpointed
            .commit_head_delete_inverse643(undo, &inverse)
            .unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    drop(checkpointed);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont643_reinstate_rejects_foreign_source_stale_head_and_transaction_collision() {
    let dir = path();
    let other = path();
    let (schema, relation) = schema();
    let a: native::Database = native::builder(&dir)
        .storage(Storage::Directory)
        .schema(schema.clone())
        .create()
        .unwrap();
    let b: native::Database = native::builder(&other)
        .storage(Storage::Directory)
        .schema(schema)
        .create()
        .unwrap();
    let epoch = b.source_epoch466().unwrap();
    b.commit_exact_source_native466(
        TransactionId::new(643_201),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(3)]],
            removed: vec![],
        }],
    )
    .unwrap();
    let epoch = b.source_epoch466().unwrap();
    b.commit_exact_source_native466(
        TransactionId::new(643_202),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: vec![],
            removed: vec![vec![Value::I64(3)]],
        }],
    )
    .unwrap();
    let foreign = b.source_head_inverse_requirements640().unwrap().unwrap();
    assert!(
        a.commit_head_delete_inverse643(TransactionId::new(643_203), &foreign)
            .is_err()
    );
    let epoch = a.source_epoch466().unwrap();
    a.commit_exact_source_native466(
        TransactionId::new(643_204),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(9)]],
            removed: vec![],
        }],
    )
    .unwrap();
    let epoch = a.source_epoch466().unwrap();
    a.commit_exact_source_native466(
        TransactionId::new(643_205),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: vec![],
            removed: vec![vec![Value::I64(9)]],
        }],
    )
    .unwrap();
    let ticket = a.source_head_inverse_requirements640().unwrap().unwrap();
    assert!(
        a.commit_head_delete_inverse643(TransactionId::new(643_205), &ticket)
            .is_err()
    );
    let epoch = a.source_epoch466().unwrap();
    a.commit_exact_source_native466(
        TransactionId::new(643_206),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(42)]],
            removed: vec![],
        }],
    )
    .unwrap();
    assert!(
        a.commit_head_delete_inverse643(TransactionId::new(643_207), &ticket)
            .is_err()
    );
    assert_eq!(
        a.snapshot()
            .unwrap()
            .execute(&Query::scan(relation))
            .unwrap()
            .rows(),
        &[vec![Value::I64(42)]]
    );
    drop(a);
    drop(b);
    std::fs::remove_dir_all(dir).unwrap();
    std::fs::remove_dir_all(other).unwrap();
}

#[test]
fn cont643_torn_native_reinstate_wal_is_never_partially_published() {
    let dir = path();
    let (schema, relation) = schema();
    let db: native::Database = native::builder(&dir)
        .storage(Storage::Directory)
        .schema(schema)
        .create()
        .unwrap();
    let epoch = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(643_301),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(11)], vec![Value::I64(11)]],
            removed: vec![],
        }],
    )
    .unwrap();
    let epoch = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(643_302),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: vec![],
            removed: vec![vec![Value::I64(11)]],
        }],
    )
    .unwrap();
    let ticket = db.source_head_inverse_requirements640().unwrap().unwrap();
    let wal = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| {
            path.extension().is_some_and(|ext| ext == "cfna")
                && std::fs::metadata(path).unwrap().len() > 0
        })
        .unwrap();
    let before = std::fs::read(&wal).unwrap();
    db.commit_head_delete_inverse643(TransactionId::new(643_303), &ticket)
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
    let mut recovered_cases = 0;
    let mut committed_cases = 0;
    let mut prior_cases = 0;
    for (index, cut) in cuts.into_iter().enumerate() {
        let probe = path();
        copy_tree(&dir, &probe);
        std::fs::write(probe.join(wal.file_name().unwrap()), &after[..cut]).unwrap();
        {
            let reopened = native::builder(&probe)
                .storage(Storage::Directory)
                .open()
                .unwrap();
            recovered_cases += 1;
            let rows = reopened
                .snapshot()
                .unwrap()
                .execute(&Query::scan(relation))
                .unwrap();
            let inverse_committed = reopened
                .causal_history639()
                .unwrap()
                .entries()
                .iter()
                .any(|event| event.transaction() == TransactionId::new(643_303));
            assert_eq!(inverse_committed, cut == after.len());
            assert_eq!(
                rows.rows().len(),
                if inverse_committed { 2 } else { 1 },
                "torn inverse must not separate Physical Bag publication from Γ/WAL: probe {index}"
            );
            if inverse_committed {
                committed_cases += 1;
                assert!(matches!(
                    reopened
                        .commit_head_delete_inverse643(TransactionId::new(643_303), &ticket)
                        .unwrap(),
                    CommitOutcome::AlreadyCommitted { .. }
                ));
            } else {
                prior_cases += 1;
            }
        }
        std::fs::remove_dir_all(probe).unwrap();
    }
    assert!(
        recovered_cases > 0 && committed_cases > 0 && prior_cases > 0,
        "both the prior head and fully committed inverse must be recoverable"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont643_reinstate_multi_relation_bag_preserves_causal_multiplicity() {
    let dir = path();
    let r1 = RelationId::new(643_501);
    let r2 = RelationId::new(643_502);
    let eq = EquivalenceId::new(643_503);
    let schema = Schema::builder()
        .revisions(643, 1)
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(r1, [Type::i64()], [eq]))
        .relation(RelationSchema::bag(r2, [Type::i64()], [eq]))
        .build()
        .unwrap();
    let db: native::Database = native::builder(&dir)
        .storage(Storage::Directory)
        .schema(schema)
        .create()
        .unwrap();
    let epoch = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(643_504),
        &epoch,
        &[
            ExactRelationMutation {
                relation: r1,
                inserted: vec![vec![Value::I64(4)], vec![Value::I64(4)]],
                removed: vec![],
            },
            ExactRelationMutation {
                relation: r2,
                inserted: vec![vec![Value::I64(8)], vec![Value::I64(8)]],
                removed: vec![],
            },
        ],
    )
    .unwrap();
    let epoch = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(643_505),
        &epoch,
        &[
            ExactRelationMutation {
                relation: r1,
                inserted: vec![],
                removed: vec![vec![Value::I64(4)]],
            },
            ExactRelationMutation {
                relation: r2,
                inserted: vec![],
                removed: vec![vec![Value::I64(8)]],
            },
        ],
    )
    .unwrap();
    let receipt = db.source_head_inverse_requirements640().unwrap().unwrap();
    assert_eq!(receipt.reinstate_count(), 2);
    assert!(matches!(
        db.commit_head_delete_inverse643(TransactionId::new(643_506), &receipt)
            .unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert_eq!(
        db.snapshot()
            .unwrap()
            .execute(&Query::scan(r1))
            .unwrap()
            .rows(),
        &[vec![Value::I64(4)], vec![Value::I64(4)]]
    );
    assert_eq!(
        db.snapshot()
            .unwrap()
            .execute(&Query::scan(r2))
            .unwrap()
            .rows(),
        &[vec![Value::I64(8)], vec![Value::I64(8)]]
    );
    drop(db);
    let cold: native::Database = native::builder(&dir)
        .storage(Storage::Directory)
        .open()
        .unwrap();
    assert_eq!(
        cold.snapshot()
            .unwrap()
            .execute(&Query::scan(r1))
            .unwrap()
            .rows()
            .len(),
        2
    );
    assert_eq!(
        cold.snapshot()
            .unwrap()
            .execute(&Query::scan(r2))
            .unwrap()
            .rows()
            .len(),
        2
    );
    assert!(matches!(
        cold.commit_head_delete_inverse643(TransactionId::new(643_506), &receipt)
            .unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    drop(cold);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont643_reinstate_bag_multiplicity_property_matrix() {
    for count in 1..=8usize {
        let dir = path();
        let (schema, relation) = schema();
        let db: native::Database = native::builder(&dir)
            .storage(Storage::Directory)
            .schema(schema)
            .create()
            .unwrap();
        let value = vec![Value::I64(77)];
        let epoch = db.source_epoch466().unwrap();
        db.commit_exact_source_native466(
            TransactionId::new(643_601),
            &epoch,
            &[ExactRelationMutation {
                relation,
                inserted: vec![value.clone(); count],
                removed: vec![],
            }],
        )
        .unwrap();
        let deleted = count.div_ceil(2);
        let epoch = db.source_epoch466().unwrap();
        db.commit_exact_source_native466(
            TransactionId::new(643_602),
            &epoch,
            &[ExactRelationMutation {
                relation,
                inserted: vec![],
                removed: vec![value.clone(); deleted],
            }],
        )
        .unwrap();
        let ticket = db.source_head_inverse_requirements640().unwrap().unwrap();
        assert_eq!(ticket.reinstate_count(), deleted);
        assert!(matches!(
            db.commit_head_delete_inverse643(TransactionId::new(643_603), &ticket)
                .unwrap(),
            CommitOutcome::Committed { .. }
        ));
        assert_eq!(
            db.snapshot()
                .unwrap()
                .execute(&Query::scan(relation))
                .unwrap()
                .rows()
                .len(),
            count
        );
        drop(db);
        let cold: native::Database = native::builder(&dir)
            .storage(Storage::Directory)
            .open()
            .unwrap();
        assert_eq!(
            cold.snapshot()
                .unwrap()
                .execute(&Query::scan(relation))
                .unwrap()
                .rows()
                .len(),
            count
        );
        assert!(matches!(
            cold.commit_head_delete_inverse643(TransactionId::new(643_603), &ticket)
                .unwrap(),
            CommitOutcome::AlreadyCommitted { .. }
        ));
        drop(cold);
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn cont643_torn_native_retire_wal_preserves_causal_head_atomicity() {
    let dir = path();
    let (schema, relation) = schema();
    let db: native::Database = native::builder(&dir)
        .storage(Storage::Directory)
        .schema(schema)
        .create()
        .unwrap();
    for index in 0..2u128 {
        let epoch = db.source_epoch466().unwrap();
        db.commit_exact_source_native466(
            TransactionId::new(643_801 + index),
            &epoch,
            &[ExactRelationMutation {
                relation,
                inserted: vec![vec![Value::I64(13)]],
                removed: vec![],
            }],
        )
        .unwrap();
    }
    let ticket = db.source_head_inverse_requirements640().unwrap().unwrap();
    let wal = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| {
            path.extension().is_some_and(|ext| ext == "cfna")
                && std::fs::metadata(path).unwrap().len() > 0
        })
        .unwrap();
    let before = std::fs::read(&wal).unwrap();
    db.commit_head_create_inverse642(TransactionId::new(643_803), &ticket)
        .unwrap();
    let after = std::fs::read(&wal).unwrap();
    drop(db);
    assert!(after.len() > before.len());
    let cuts = [
        before.len(),
        before.len() + 1,
        (before.len() + after.len()) / 2,
        after.len() - 1,
        after.len(),
    ];
    let mut before_cases = 0;
    let mut after_cases = 0;
    for cut in cuts {
        let probe = path();
        copy_tree(&dir, &probe);
        std::fs::write(probe.join(wal.file_name().unwrap()), &after[..cut]).unwrap();
        {
            let reopened = native::builder(&probe)
                .storage(Storage::Directory)
                .open()
                .unwrap();
            let inverse_committed = reopened
                .causal_history639()
                .unwrap()
                .entries()
                .iter()
                .any(|event| event.transaction() == TransactionId::new(643_803));
            assert_eq!(inverse_committed, cut == after.len());
            let count = reopened
                .snapshot()
                .unwrap()
                .execute(&Query::scan(relation))
                .unwrap()
                .rows()
                .len();
            assert_eq!(
                count,
                if inverse_committed { 1 } else { 2 },
                "torn retire must keep the exact previous or complete new causal state"
            );
            if inverse_committed {
                after_cases += 1;
            } else {
                before_cases += 1;
            }
        }
        std::fs::remove_dir_all(probe).unwrap();
    }
    assert!(before_cases > 0 && after_cases > 0);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont643_reinstate_set_semantics_retains_exact_uniqueness() {
    let dir = path();
    let relation = RelationId::new(643_901);
    let eq = EquivalenceId::new(643_902);
    let schema = Schema::builder()
        .revisions(643, 1)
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
        TransactionId::new(643_903),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(17)]],
            removed: vec![],
        }],
    )
    .unwrap();
    let epoch = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(643_904),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: vec![],
            removed: vec![vec![Value::I64(17)]],
        }],
    )
    .unwrap();
    let ticket = db.source_head_inverse_requirements640().unwrap().unwrap();
    assert!(matches!(
        db.commit_head_delete_inverse643(TransactionId::new(643_905), &ticket)
            .unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert_eq!(
        db.snapshot()
            .unwrap()
            .execute(&Query::scan(relation))
            .unwrap()
            .rows(),
        &[vec![Value::I64(17)]]
    );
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
        &[vec![Value::I64(17)]]
    );
    assert!(matches!(
        reopened
            .commit_head_delete_inverse643(TransactionId::new(643_905), &ticket)
            .unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}
