use cfmd::dynamic::{
    EquivalenceId, MigrationColumnRule, MigrationHistoryPolicy, MigrationModel,
    MigrationRelationRule, MigrationValueExpr, PrimitiveEquivalence, Query, RelationId,
    RelationSchema, Type, Value,
};
use cfmd::{
    CommitOutcome, Database, Encryption, EncryptionKey, ErrorKind, ExactRelationMutation,
    MigrationObservationState, NativeQueryWatch529, Permission, PermissionSet, PrincipalId, Schema,
    Session, Storage, TransactionId,
};
use std::sync::atomic::{AtomicU64, Ordering};

const R: RelationId = RelationId::new(1086_001);
const S: RelationId = RelationId::new(1086_002);
const EQ: EquivalenceId = EquivalenceId::new(1086_003);

struct Fixture(std::path::PathBuf);
impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "cfmd1086-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
    fn path(&self) -> std::path::PathBuf {
        self.0.join("db")
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn schema(revision: u64) -> Schema {
    Schema::builder()
        .revisions(revision, 1)
        .equivalence(EQ, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(R, [Type::i64()], [EQ]))
        .relation(RelationSchema::bag(S, [Type::i64()], [EQ]))
        .build()
        .unwrap()
}
fn row(v: i64) -> Vec<Value> {
    vec![Value::I64(v)]
}
fn publish(
    db: &Database,
    tx: u128,
    relation: RelationId,
    insert: &[i64],
    remove: &[i64],
) -> cfmd::RevisionId {
    let epoch = db.source_epoch466().unwrap();
    let result = db
        .commit_exact_source_native466(
            TransactionId::new(tx),
            &epoch,
            &[ExactRelationMutation {
                relation,
                inserted: insert.iter().copied().map(row).collect(),
                removed: remove.iter().copied().map(row).collect(),
            }],
        )
        .unwrap();
    let CommitOutcome::Committed { revision } = result else {
        panic!("expected commit: {result:?}")
    };
    revision
}
fn permits() -> PermissionSet {
    PermissionSet::from([
        Permission::Read,
        Permission::ModelRead,
        Permission::ReadRelation(R),
        Permission::Watch,
    ])
}
#[test]
fn online_stale_prepared_rebases_exact_head_and_observes_durable_cutover() {
    for (storage, encryption) in [
        (Storage::Directory, Encryption::None),
        (Storage::SingleFile, Encryption::None),
        (
            Storage::SingleFile,
            Encryption::aes256_gcm_siv(EncryptionKey::from_bytes([86; 32]).unwrap()),
        ),
    ] {
        let fixture = Fixture::new();
        let path = fixture.path();
        let db = Database::builder(&path)
            .storage(storage)
            .encryption(encryption.clone())
            .schema(schema(1))
            .create()
            .unwrap();
        publish(&db, 1, R, &[1, 2, 2], &[]);
        let model = MigrationModel::new(86, schema(2));
        let prepared = db.prepare_migration(&model).unwrap();
        let unrelated = db
            .prepare_migration(&MigrationModel::new(87, schema(2)))
            .unwrap();
        assert_eq!(
            db.observe_migration(&prepared).unwrap().state(),
            MigrationObservationState::Prepared
        );
        let pinned = db.snapshot().unwrap();
        publish(&db, 2, R, &[3, 2], &[1]);
        let newest = publish(&db, 3, S, &[9], &[]);
        assert_eq!(
            db.observe_migration(&prepared).unwrap().state(),
            MigrationObservationState::StaleUnpublished
        );
        assert_eq!(
            db.execute_migration(
                &prepared,
                TransactionId::new(4),
                MigrationHistoryPolicy::Forget
            )
            .unwrap_err()
            .kind(),
            ErrorKind::StaleRevision
        );
        assert_eq!(
            db.execute_migration_online(
                &prepared,
                TransactionId::new(4),
                MigrationHistoryPolicy::Forget,
                0
            )
            .unwrap_err()
            .kind(),
            ErrorKind::InvalidPlan
        );
        let migrated = db
            .execute_migration_online(
                &prepared,
                TransactionId::new(4),
                MigrationHistoryPolicy::Forget,
                8,
            )
            .unwrap();
        let CommitOutcome::Committed { revision } = migrated else {
            panic!("expected migration: {migrated:?}")
        };
        assert_eq!(revision.raw(), newest.raw() + 1);
        assert_eq!(db.snapshot().unwrap().schema_revision(), 2);
        assert_eq!(
            pinned.execute(&Query::scan(R)).unwrap().rows(),
            &[row(1), row(2), row(2)]
        );
        assert_eq!(
            db.snapshot()
                .unwrap()
                .execute(&Query::scan(R))
                .unwrap()
                .rows(),
            &[row(2), row(2), row(3), row(2)]
        );
        assert_eq!(
            db.snapshot()
                .unwrap()
                .execute(&Query::scan(S))
                .unwrap()
                .rows(),
            &[row(9)]
        );
        let observation = db.observe_migration(&prepared).unwrap();
        assert_eq!(observation.state(), MigrationObservationState::CutOver);
        assert_eq!(
            observation.cutover().unwrap().published_revision(),
            revision
        );
        assert_eq!(
            db.observe_migration(&unrelated).unwrap().state(),
            MigrationObservationState::StaleUnpublished
        );
        assert_eq!(
            db.execute_migration_online(
                &unrelated,
                TransactionId::new(4),
                MigrationHistoryPolicy::Forget,
                8
            )
            .unwrap_err()
            .kind(),
            ErrorKind::TransactionConflict
        );
        assert_eq!(
            db.execute_migration_online(
                &unrelated,
                TransactionId::new(5),
                MigrationHistoryPolicy::Forget,
                8
            )
            .unwrap_err()
            .kind(),
            ErrorKind::StaleRevision
        );
        assert!(
            matches!(db.execute_migration_online(&prepared, TransactionId::new(4), MigrationHistoryPolicy::Forget, 8).unwrap(), CommitOutcome::AlreadyCommitted { revision: r } if r == revision)
        );
        publish(&db, 6, R, &[11], &[]);
        drop(pinned);
        drop(db);
        let db = Database::builder(&path)
            .storage(storage)
            .encryption(encryption.clone())
            .open()
            .unwrap();
        assert_eq!(
            db.snapshot()
                .unwrap()
                .execute(&Query::scan(R))
                .unwrap()
                .rows(),
            &[row(2), row(2), row(3), row(2), row(11)]
        );
        assert_eq!(db.snapshot().unwrap().schema_revision(), 2);
        // Forget explicitly grants no historical inversion across the cutover.
    }
}

#[test]
fn migratable_watch_keeps_exact_rows_and_live_permissions_across_neutral_cutovers() {
    let fixture = Fixture::new();
    let db = Database::builder(fixture.path())
        .storage(Storage::Directory)
        .schema(schema(1))
        .create()
        .unwrap();
    publish(&db, 1, R, &[1, 2, 2], &[]);
    let query = Query::scan(R);
    let session = Session::new(PrincipalId::new(86), permits());
    let restricted = db.session(session.clone());
    let mut watch = restricted.migratable_watch(&query).unwrap();
    let mut admin = db.migratable_watch(&query).unwrap();
    let mut ordinary = NativeQueryWatch529::new(restricted.clone(), query.clone()).unwrap();
    assert_eq!(watch.initial().rows(), &[row(1), row(2), row(2)]);
    let pre = publish(&db, 2, R, &[3], &[1]);
    let prepared = db
        .prepare_migration(&MigrationModel::new(86, schema(2)))
        .unwrap();
    let CommitOutcome::Committed { revision: cutover } = db
        .execute_migration_online(
            &prepared,
            TransactionId::new(3),
            MigrationHistoryPolicy::Forget,
            4,
        )
        .unwrap()
    else {
        panic!()
    };
    let after = publish(&db, 4, R, &[4], &[2]);
    assert_eq!(
        ordinary.try_recv().unwrap_err().kind(),
        ErrorKind::WatchUnavailable
    );
    let first = watch.try_recv_exact_transition532().unwrap().unwrap();
    assert_eq!(first.target_revision(), pre);
    assert_eq!(first.schema_revision(), 1);
    assert_eq!(first.inserted(), &[row(3)]);
    assert_eq!(first.removed(), &[row(1)]);
    let next = watch.try_recv_exact_transition532().unwrap().unwrap();
    assert_eq!(next.schema_revision(), 2);
    assert_eq!(next.source_revision(), cutover);
    assert_eq!(next.target_revision(), after);
    assert_eq!(next.inserted(), &[row(4)]);
    assert_eq!(next.removed(), &[row(2)]);
    let merged = admin.try_recv().unwrap().unwrap();
    assert_eq!(merged.schema_revision(), 2);
    assert_eq!(merged.target_revision(), after);
    assert_eq!(merged.inserted(), &[row(3), row(4)]);
    assert_eq!(merged.removed(), &[row(1), row(2)]);
    assert!(watch.try_recv().unwrap().is_none());
    session
        .refresh_permissions(PermissionSet::from([Permission::Watch]))
        .unwrap();
    publish(&db, 5, R, &[5], &[]);
    assert_eq!(
        watch.try_recv().unwrap_err().kind(),
        ErrorKind::PermissionDenied
    );
    session.refresh_permissions(permits()).unwrap();
    assert_eq!(watch.try_recv().unwrap().unwrap().inserted(), &[row(5)]);
}

#[test]
fn migratable_watch_rejects_value_changes_even_with_same_schema_definitions() {
    let fixture = Fixture::new();
    let db = Database::builder(fixture.path())
        .storage(Storage::Directory)
        .schema(schema(1))
        .create()
        .unwrap();
    publish(&db, 1, R, &[1, 2], &[]);
    let mut watch = db.migratable_watch(&Query::scan(R)).unwrap();
    let before = watch.status_revision();
    let target = Schema::builder()
        .revisions(2, 1)
        .equivalence(EQ, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag_with_column_ids(
            R,
            [(cfmd::RelationColumnId::new(1086_004), Type::i64())],
            [EQ],
        ))
        .relation(RelationSchema::bag(S, [Type::i64()], [EQ]))
        .build()
        .unwrap();
    let migration = MigrationModel::new(86, target).relation(MigrationRelationRule::Rows {
        source: R,
        target: R,
        columns: vec![MigrationColumnRule {
            source_columns: vec![0],
            target_column: 0,
            value: MigrationValueExpr::AddI64(
                Box::new(MigrationValueExpr::Column(0)),
                Box::new(MigrationValueExpr::Constant {
                    value: Value::I64(42),
                    ty: Type::i64(),
                }),
            ),
        }],
    });
    let prepared = db.prepare_migration(&migration).unwrap();
    db.execute_migration_online(
        &prepared,
        TransactionId::new(2),
        MigrationHistoryPolicy::Forget,
        4,
    )
    .unwrap();
    assert_eq!(
        db.snapshot()
            .unwrap()
            .execute(&Query::scan(R))
            .unwrap()
            .rows(),
        &[row(43), row(44)]
    );
    assert_eq!(
        watch.try_recv().unwrap_err().kind(),
        ErrorKind::WatchUnavailable
    );
    assert_eq!(watch.status_revision(), before);
}

#[test]
fn concurrent_writers_are_not_lost_at_online_migration_boundary() {
    let fixture = Fixture::new();
    let db = Database::builder(fixture.path())
        .storage(Storage::Directory)
        .schema(schema(1))
        .create()
        .unwrap();
    let seed: Vec<_> = (0..4096).collect();
    publish(&db, 1, R, &seed, &[]);
    let prepared = db
        .prepare_migration(&MigrationModel::new(86, schema(2)))
        .unwrap();
    let pinned = db.snapshot().unwrap();
    publish(&db, 2, S, &[42], &[]);
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
    let writer_barrier = barrier.clone();
    let writer = db.clone();
    let writer = std::thread::spawn(move || {
        writer_barrier.wait();
        let mut observed = Vec::new();
        for step in 0..24_u128 {
            loop {
                let epoch = writer.source_epoch466().unwrap();
                let result = writer.commit_exact_source_native466(
                    TransactionId::new(100 + step),
                    &epoch,
                    &[ExactRelationMutation {
                        relation: R,
                        inserted: vec![row(5000 + step as i64)],
                        removed: vec![],
                    }],
                );
                match result {
                    Ok(CommitOutcome::Committed { revision }) => {
                        observed.push(revision);
                        break;
                    }
                    Err(error) if error.kind() == ErrorKind::StaleRevision => continue,
                    other => panic!("unexpected concurrent writer result: {other:?}"),
                }
            }
        }
        observed
    });
    barrier.wait();
    let outcome = db.execute_migration_online(
        &prepared,
        TransactionId::new(3),
        MigrationHistoryPolicy::Forget,
        32,
    );
    let receipts = writer.join().unwrap();
    let CommitOutcome::Committed { revision: cutover } = outcome.unwrap() else {
        panic!("expected cutover")
    };
    assert_eq!(receipts.len(), 24);
    assert!(!receipts.contains(&cutover));
    let after = db.snapshot().unwrap();
    assert_eq!(after.schema_revision(), 2);
    let expected: Vec<_> = seed.iter().copied().chain(5000..5024).map(row).collect();
    assert_eq!(
        after.execute(&Query::scan(R)).unwrap().rows(),
        expected.as_slice()
    );
    assert_eq!(after.execute(&Query::scan(S)).unwrap().rows(), &[row(42)]);
    assert_eq!(pinned.schema_revision(), 1);
    assert_eq!(pinned.execute(&Query::scan(R)).unwrap().rows().len(), 4096);
    drop(after);
    drop(pinned);
    drop(db);
    let reopened = Database::builder(fixture.path())
        .storage(Storage::Directory)
        .open()
        .unwrap();
    assert_eq!(
        reopened
            .snapshot()
            .unwrap()
            .execute(&Query::scan(R))
            .unwrap()
            .rows(),
        expected.as_slice()
    );
}

#[test]
fn unsupported_volatile_cutover_rejects_before_prepare_and_keeps_serving() {
    let db = Database::create_volatile(schema(1)).unwrap();
    publish(&db, 1, R, &[1], &[]);
    let prepared = db
        .prepare_migration(&MigrationModel::new(86, schema(2)))
        .unwrap();
    assert!(
        db.execute_migration_online(
            &prepared,
            TransactionId::new(2),
            MigrationHistoryPolicy::Forget,
            4
        )
        .is_err()
    );
    publish(&db, 3, R, &[2], &[]);
    let live = db.snapshot().unwrap();
    assert_eq!(live.schema_revision(), 1);
    assert_eq!(
        live.execute(&Query::scan(R)).unwrap().rows(),
        &[row(1), row(2)]
    );
}

#[test]
fn row_local_online_transport_covers_exact_latest_bag_and_competing_writes() {
    let fixture = Fixture::new();
    let db = Database::builder(fixture.path())
        .storage(Storage::Directory)
        .schema(schema(1))
        .create()
        .unwrap();
    let seed: Vec<_> = (0..2048).map(|i| i / 2).collect();
    publish(&db, 1, R, &seed, &[]);
    let target = Schema::builder()
        .revisions(2, 1)
        .equivalence(EQ, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag_with_column_ids(
            R,
            [(cfmd::RelationColumnId::new(1086_004), Type::i64())],
            [EQ],
        ))
        .relation(RelationSchema::bag(S, [Type::i64()], [EQ]))
        .build()
        .unwrap();
    let model = MigrationModel::new(86, target).relation(MigrationRelationRule::Rows {
        source: R,
        target: R,
        columns: vec![MigrationColumnRule {
            source_columns: vec![0],
            target_column: 0,
            value: MigrationValueExpr::AddI64(
                Box::new(MigrationValueExpr::Column(0)),
                Box::new(MigrationValueExpr::Constant {
                    value: Value::I64(42),
                    ty: Type::i64(),
                }),
            ),
        }],
    });
    let prepared = db.prepare_migration(&model).unwrap();
    publish(&db, 2, R, &[3000, 3000], &[0]);
    publish(&db, 3, S, &[7, 7], &[]);
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
    let writer = db.clone();
    let worker_barrier = barrier.clone();
    let worker = std::thread::spawn(move || {
        worker_barrier.wait();
        let mut receipts = Vec::new();
        for i in 0..12_u128 {
            loop {
                let epoch = writer.source_epoch466().unwrap();
                let value = 4000 + i as i64;
                match writer.commit_exact_source_native466(
                    TransactionId::new(200 + i),
                    &epoch,
                    &[ExactRelationMutation {
                        relation: R,
                        inserted: vec![row(value)],
                        removed: vec![],
                    }],
                ) {
                    Ok(CommitOutcome::Committed { revision }) => {
                        receipts.push((revision, value));
                        break;
                    }
                    Err(e) if e.kind() == ErrorKind::StaleRevision => continue,
                    result => panic!("unexpected concurrent mutation: {result:?}"),
                }
            }
        }
        receipts
    });
    barrier.wait();
    let outcome = db.execute_migration_online(
        &prepared,
        TransactionId::new(4),
        MigrationHistoryPolicy::Forget,
        32,
    );
    let receipts = worker.join().unwrap();
    let CommitOutcome::Committed { revision: cutover } = outcome.unwrap() else {
        panic!("missing migration")
    };
    let mut expected: Vec<_> = seed
        .into_iter()
        .skip(1)
        .chain([3000, 3000])
        .map(|v| row(v + 42))
        .collect();
    expected.extend(
        receipts
            .into_iter()
            .map(|(revision, v)| row(if revision < cutover { v + 42 } else { v })),
    );
    assert_eq!(
        db.snapshot()
            .unwrap()
            .execute(&Query::scan(R))
            .unwrap()
            .rows(),
        expected.as_slice()
    );
    assert_eq!(
        db.snapshot()
            .unwrap()
            .execute(&Query::scan(S))
            .unwrap()
            .rows(),
        &[row(7), row(7)]
    );
    assert_eq!(
        db.observe_migration(&prepared)
            .unwrap()
            .cutover()
            .unwrap()
            .published_revision(),
        cutover
    );
    drop(db);
    let reopened = Database::builder(fixture.path())
        .storage(Storage::Directory)
        .open()
        .unwrap();
    assert_eq!(
        reopened
            .snapshot()
            .unwrap()
            .execute(&Query::scan(R))
            .unwrap()
            .rows(),
        expected.as_slice()
    );
}

#[test]
fn cont1091_competing_public_exact_writers_report_retryable_stale() {
    let fixture = Fixture::new();
    let db = Database::builder(fixture.path())
        .storage(Storage::SingleFile)
        .schema(schema(1))
        .create()
        .unwrap();
    let start = std::sync::Arc::new(std::sync::Barrier::new(4));
    let mut workers = Vec::new();
    for worker in 0..4_u128 {
        let (db, start) = (db.clone(), start.clone());
        workers.push(std::thread::spawn(move || {
            start.wait();
            for i in 0..16_u128 {
                let tx = 100 + worker * 16 + i;
                let mut count = 0;
                loop {
                    let source = db.source_epoch466().unwrap();
                    match db.commit_exact_source_native466(
                        TransactionId::new(tx),
                        &source,
                        &[ExactRelationMutation {
                            relation: R,
                            inserted: vec![row(tx as i64)],
                            removed: vec![],
                        }],
                    ) {
                        Ok(CommitOutcome::Committed { .. }) => break,
                        Err(error) if error.kind() == ErrorKind::StaleRevision => {
                            count += 1;
                            assert!(count < 4096);
                        }
                        other => panic!("unexpected exact source result: {other:?}"),
                    }
                }
            }
        }));
    }
    for worker in workers {
        worker.join().unwrap();
    }
    let verify = |db: &Database| {
        let snapshot = db.snapshot().unwrap();
        let values = snapshot.execute(&Query::scan(R)).unwrap();
        let mut actual = values.rows().to_vec();
        actual.sort_by_key(|r| match r.as_slice() {
            [Value::I64(v)] => *v,
            _ => panic!("unexpected row"),
        });
        assert_eq!(actual, (100..164).map(row).collect::<Vec<_>>());
    };
    verify(&db);
    drop(db);
    verify(
        &Database::builder(fixture.path())
            .storage(Storage::SingleFile)
            .open()
            .unwrap(),
    );
}

#[test]
fn cont1098_competing_online_migrations_share_one_publication_lane() {
    for (storage, encryption) in [
        (Storage::Directory, Encryption::None),
        (Storage::SingleFile, Encryption::None),
        (
            Storage::SingleFile,
            Encryption::aes256_gcm_siv(EncryptionKey::from_bytes([98; 32]).unwrap()),
        ),
    ] {
        let fixture = Fixture::new();
        let db = Database::builder(fixture.path())
            .storage(storage)
            .encryption(encryption.clone())
            .schema(schema(1))
            .create()
            .unwrap();
        let seed: Vec<_> = (0..4096).collect();
        let base = publish(&db, 1, R, &seed, &[]);
        let old = db.snapshot().unwrap();
        let a = db
            .prepare_migration(&MigrationModel::new(10981, schema(2)))
            .unwrap();
        let b = db
            .prepare_migration(&MigrationModel::new(10982, schema(3)))
            .unwrap();
        let start = std::sync::Arc::new(std::sync::Barrier::new(3));
        let left = {
            let (db, start, a) = (db.clone(), start.clone(), a.clone());
            std::thread::spawn(move || {
                start.wait();
                db.execute_migration_online(
                    &a,
                    TransactionId::new(2),
                    MigrationHistoryPolicy::Forget,
                    4,
                )
            })
        };
        let right = {
            let (db, start, b) = (db.clone(), start.clone(), b.clone());
            std::thread::spawn(move || {
                start.wait();
                db.execute_migration_online(
                    &b,
                    TransactionId::new(3),
                    MigrationHistoryPolicy::Forget,
                    4,
                )
            })
        };
        start.wait();
        let (schema_revision, winner, tx, committed) =
            match (left.join().unwrap(), right.join().unwrap()) {
                (Ok(CommitOutcome::Committed { revision }), Err(e))
                    if e.kind() == ErrorKind::StaleRevision =>
                {
                    (2, &a, 2, revision)
                }
                (Err(e), Ok(CommitOutcome::Committed { revision }))
                    if e.kind() == ErrorKind::StaleRevision =>
                {
                    (3, &b, 3, revision)
                }
                result => panic!("two online migrations did not linearize: {result:?}"),
            };
        assert_eq!(committed.raw(), base.raw() + 1);
        assert!(
            matches!(db.execute_migration_online(winner, TransactionId::new(tx), MigrationHistoryPolicy::Forget, 4).unwrap(), CommitOutcome::AlreadyCommitted { revision } if revision == committed)
        );
        assert_eq!(old.schema_revision(), 1);
        assert_eq!(db.snapshot().unwrap().schema_revision(), schema_revision);
        assert_eq!(
            old.execute(&Query::scan(R)).unwrap().rows(),
            seed.iter().copied().map(row).collect::<Vec<_>>()
        );
        publish(&db, 4, S, &[42], &[]);
        drop(old);
        drop(db);
        let cold = Database::builder(fixture.path())
            .storage(storage)
            .encryption(encryption)
            .open()
            .unwrap();
        assert_eq!(cold.snapshot().unwrap().schema_revision(), schema_revision);
        assert_eq!(cold.snapshot().unwrap().revision().raw(), base.raw() + 2);
        assert_eq!(
            cold.snapshot()
                .unwrap()
                .execute(&Query::scan(R))
                .unwrap()
                .rows(),
            seed.iter().copied().map(row).collect::<Vec<_>>()
        );
        assert_eq!(
            cold.snapshot()
                .unwrap()
                .execute(&Query::scan(S))
                .unwrap()
                .rows(),
            &[row(42)]
        );
    }
}

#[test]
fn cont1107_public_nonlinear_query_concurrent_cutover() {
    const JOIN: RelationId = RelationId::new(1107_001);
    const UNION: RelationId = RelationId::new(1107_002);
    const GROUP: RelationId = RelationId::new(1111_001);
    let mut all_pre_cutover = 0usize;
    let mut concurrent_successes = 0usize;
    for (mode, (storage, encryption)) in [
        (Storage::Directory, Encryption::None),
        (Storage::SingleFile, Encryption::None),
        (
            Storage::SingleFile,
            Encryption::aes256_gcm_siv(EncryptionKey::from_bytes([107; 32]).unwrap()),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        for workers in [1usize, 4, 16] {
            let fixture = Fixture::new();
            let path = fixture.path();
            let db = Database::builder(&path)
                .storage(storage)
                .encryption(encryption.clone())
                .schema(schema(1))
                .create()
                .unwrap();
            let seed: Vec<i64> = (0..4096).collect();
            let right: Vec<i64> = (0..16).collect();
            publish(&db, 1, R, &seed, &[]);
            publish(&db, 2, S, &right, &[]);
            let target = Schema::builder()
                .revisions(2, 1)
                .equivalence(EQ, PrimitiveEquivalence::I64Exact)
                .relation(RelationSchema::bag(R, [Type::i64()], [EQ]))
                .relation(RelationSchema::bag(S, [Type::i64()], [EQ]))
                .relation(RelationSchema::bag(
                    JOIN,
                    [Type::i64(), Type::i64()],
                    [EQ, EQ],
                ))
                .relation(RelationSchema::bag(UNION, [Type::i64()], [EQ]))
                .relation(RelationSchema::set(
                    GROUP,
                    [Type::i64(), Type::i64(), Type::i64()],
                    [EQ, EQ, EQ],
                ))
                .build()
                .unwrap();
            let model = MigrationModel::new(1107, target)
                .relation(MigrationRelationRule::Query {
                    target: JOIN,
                    query: Query::scan(R).join_eq(Query::scan(S), 0, 0, EQ),
                })
                .relation(MigrationRelationRule::Query {
                    target: UNION,
                    query: Query::scan(R).union(Query::scan(S)),
                })
                .relation(MigrationRelationRule::Query {
                    target: GROUP,
                    query: Query::scan(R)
                        .join_eq(Query::scan(S), 0, 0, EQ)
                        .project([1, 0])
                        .group_count([0, 1], [EQ, EQ], EQ),
                });
            let prepared = db.prepare_migration(&model).unwrap();
            let pinned = db.snapshot().unwrap();
            let barrier = std::sync::Arc::new(std::sync::Barrier::new(workers + 1));
            let mut threads = Vec::new();
            for worker in 0..workers {
                let db = db.clone();
                let barrier = barrier.clone();
                threads.push(std::thread::spawn(move || {
                    barrier.wait();
                    let mut receipts = Vec::new();
                    for step in 0..4usize {
                        let key = ((worker * 4 + step) % 16) as i64;
                        let tx = TransactionId::new((100 + worker * 4 + step) as u128);
                        let mut committed = false;
                        for _ in 0..4096 {
                            let epoch = db.source_epoch466().unwrap();
                            match db.commit_exact_source_native466(
                                tx,
                                &epoch,
                                &[ExactRelationMutation {
                                    relation: R,
                                    inserted: vec![row(key)],
                                    removed: vec![],
                                }],
                            ) {
                                Ok(CommitOutcome::Committed { revision }) => {
                                    receipts.push((revision, key));
                                    committed = true;
                                    break;
                                }
                                Err(e) if e.kind() == ErrorKind::StaleRevision => continue,
                                other => panic!("nonlinear writer: {other:?}"),
                            }
                        }
                        assert!(committed);
                    }
                    receipts
                }));
            }
            barrier.wait();
            let outcome = db.execute_migration_online(
                &prepared,
                TransactionId::new(3),
                MigrationHistoryPolicy::Forget,
                4,
            );
            let mut receipts = Vec::new();
            for thread in threads {
                receipts.extend(thread.join().unwrap());
            }
            receipts.sort_by_key(|(revision, _)| revision.raw());
            let (cutover, restarted) = match outcome {
                Ok(CommitOutcome::Committed { revision }) => {
                    concurrent_successes += 1;
                    (revision, false)
                }
                Err(e) if e.kind() == ErrorKind::StaleRevision => {
                    // Revocation may exhaust the finite attempt budget while
                    // writers are active. The same txid must remain uncommitted
                    // and the source must be complete before explicit retry.
                    let snap = db.snapshot().unwrap();
                    assert_eq!(snap.schema_revision(), 1);
                    assert_eq!(
                        snap.execute(&Query::scan(R)).unwrap().rows(),
                        seed.iter()
                            .copied()
                            .chain(receipts.iter().map(|(_, v)| *v))
                            .map(row)
                            .collect::<Vec<_>>()
                    );
                    drop(snap);
                    let CommitOutcome::Committed { revision } = db
                        .execute_migration_online(
                            &prepared,
                            TransactionId::new(3),
                            MigrationHistoryPolicy::Forget,
                            4,
                        )
                        .unwrap()
                    else {
                        panic!("revoked migration txid was published")
                    };
                    (revision, true)
                }
                other => panic!("expected cutover or retryable revocation: {other:?}"),
            };
            let before: Vec<_> = receipts
                .iter()
                .filter(|(revision, _)| *revision < cutover)
                .map(|(_, key)| *key)
                .collect();
            all_pre_cutover += before.len();
            assert_eq!(receipts.len(), workers * 4);
            assert!(receipts.iter().all(|(rev, _)| *rev != cutover));
            let expected_r: Vec<_> = seed
                .iter()
                .copied()
                .chain(receipts.iter().map(|(_, v)| *v))
                .map(row)
                .collect();
            let expected_union: Vec<_> = seed
                .iter()
                .copied()
                .chain(before.iter().copied())
                .chain(right.iter().copied())
                .map(row)
                .collect();
            let expected_join: Vec<_> = right
                .iter()
                .copied()
                .chain(before.iter().copied())
                .map(|v| vec![Value::I64(v), Value::I64(v)])
                .collect();
            let expected_group = (0..16i64)
                .map(|k| {
                    vec![
                        Value::I64(k),
                        Value::I64(k),
                        Value::I64(1 + before.iter().filter(|&&v| v == k).count() as i64),
                    ]
                })
                .collect::<Vec<_>>();
            let verify = |db: &Database| {
                let after = db.snapshot().unwrap();
                assert_eq!(after.schema_revision(), 2);
                assert_eq!(
                    after.execute(&Query::scan(R)).unwrap().rows(),
                    expected_r.as_slice()
                );
                assert_eq!(
                    after.execute(&Query::scan(UNION)).unwrap().rows(),
                    expected_union.as_slice()
                );
                assert_eq!(
                    after.execute(&Query::scan(JOIN)).unwrap().rows(),
                    expected_join.as_slice()
                );
                assert_eq!(
                    after.execute(&Query::scan(GROUP)).unwrap().rows(),
                    expected_group.as_slice()
                );
            };
            verify(&db);
            assert_eq!(pinned.schema_revision(), 1);
            assert_eq!(pinned.execute(&Query::scan(R)).unwrap().rows().len(), 4096);
            assert!(
                matches!(db.execute_migration_online(&prepared,TransactionId::new(3),MigrationHistoryPolicy::Forget,4).unwrap(),CommitOutcome::AlreadyCommitted{revision} if revision==cutover)
            );
            drop(pinned);
            drop(db);
            let cold = Database::builder(&path)
                .storage(storage)
                .encryption(encryption.clone())
                .open()
                .unwrap();
            verify(&cold);
            let historic = cold.snapshot().unwrap().revision();
            let removed = expected_union
                .iter()
                .filter(|r| **r == row(0) || **r == row(4095))
                .map(|r| match r[0] {
                    Value::I64(v) => v,
                    _ => unreachable!(),
                })
                .collect::<Vec<_>>();
            let edited = publish(&cold, 999, UNION, &[7777], &removed);
            let expected_current = expected_union
                .iter()
                .filter(|r| **r != row(0) && **r != row(4095))
                .cloned()
                .chain([row(7777)])
                .collect::<Vec<_>>();
            let check_history = |db: &Database| {
                let historical = db.at(historic).unwrap();
                assert_eq!(
                    historical.execute(&Query::scan(UNION)).unwrap().rows(),
                    expected_union.as_slice()
                );
                assert_eq!(
                    db.at(edited)
                        .unwrap()
                        .execute(&Query::scan(UNION))
                        .unwrap()
                        .rows(),
                    expected_current.as_slice()
                );
            };
            check_history(&cold);
            cold.checkpoint_source_native466().unwrap();
            cold.compact_obsolete_source_native938().unwrap();
            drop(cold);
            let cold = Database::builder(&path)
                .storage(storage)
                .encryption(encryption.clone())
                .open()
                .unwrap();
            check_history(&cold);
            drop(cold);
            println!(
                "CONT1110_PUBLIC_HISTORY,{mode},{workers},accepted_before={},deleted={},restarted={restarted},PASS",
                before.len(),
                removed.len()
            );
        }
    }
    assert!(
        all_pre_cutover > 0,
        "concurrency oracle observed no accepted source writes before cutover"
    );
    assert!(
        concurrent_successes > 0,
        "all concurrent attempts revoked; no direct concurrent cutover observed"
    );
}
