use cfmd::__private::TransactionId;
use cfmd::dynamic::{
    EquivalenceId, PrimitiveEquivalence, Query, RelationId, RelationSchema, Type, Value,
};
use cfmd::{
    Database, ExactRelationMutation, NativeQueryWatch529, Permission, PermissionSet, PrincipalId,
    Session, Storage,
};
use std::sync::atomic::{AtomicU64, Ordering};

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont937-union-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn create(path: &std::path::Path, storage: Storage) -> Database {
    let schema = cfmd::Schema::builder()
        .equivalence(EquivalenceId::new(937_11), PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(
            RelationId::new(937_10),
            [Type::i64()],
            [EquivalenceId::new(937_11)],
        ))
        .build()
        .unwrap();
    Database::builder(path)
        .storage(storage)
        .schema(schema)
        .create()
        .unwrap()
}

fn session(db: &Database) -> cfmd::SessionDatabase {
    db.session(Session::new(
        PrincipalId::new(937),
        PermissionSet::new()
            .with(Permission::Read)
            .with(Permission::ModelRead)
            .with(Permission::ReadRelation(RelationId::new(937_10)))
            .with(Permission::Watch),
    ))
}

fn commit(db: &Database, key: u128, inserts: &[i64], removes: &[i64]) {
    let epoch = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(key),
        &epoch,
        &[ExactRelationMutation {
            relation: RelationId::new(937_10),
            inserted: inserts.iter().map(|v| vec![Value::I64(*v)]).collect(),
            removed: removes.iter().map(|v| vec![Value::I64(*v)]).collect(),
        }],
    )
    .unwrap();
}

fn union_query() -> Query {
    let rel = RelationId::new(937_10);
    Query::scan(rel).union(Query::scan(rel).filter_eq(0, Value::I64(7), EquivalenceId::new(937_11)))
}

#[test]
fn source_native_bag_union_preserves_multiplicity_and_cancelled_deltas_on_both_backends() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = create(&path, storage);
        let mut receiver = NativeQueryWatch529::new(session(&db), union_query()).unwrap();
        assert!(receiver.initial().rows().is_empty());
        commit(&db, 937_100, &[7, 3], &[]);
        let event = receiver.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(
            event.inserted(),
            &[
                vec![Value::I64(7)],
                vec![Value::I64(7)],
                vec![Value::I64(3)]
            ]
        );
        assert!(event.removed().is_empty());
        commit(&db, 937_101, &[], &[7]);
        let event = receiver.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(event.removed(), &[vec![Value::I64(7)], vec![Value::I64(7)]]);
        assert!(event.inserted().is_empty());
        assert!(receiver.try_recv_exact_transition532().unwrap().is_none());
        drop(receiver);
        drop(db);
        let reopened = cfmd::native::builder(&path)
            .storage(storage)
            .open()
            .unwrap();
        let mut restarted = NativeQueryWatch529::new(session(&reopened), union_query()).unwrap();
        assert_eq!(restarted.initial().rows(), &[vec![Value::I64(3)]]);
        commit(&reopened, 937_102, &[7], &[]);
        let event = restarted.try_recv().unwrap().unwrap();
        assert_eq!(
            event.inserted(),
            &[vec![Value::I64(7)], vec![Value::I64(7)]]
        );
        drop(restarted);
        drop(reopened);
        match storage {
            Storage::Directory => std::fs::remove_dir_all(path).unwrap(),
            Storage::SingleFile => std::fs::remove_file(path).unwrap(),
            _ => unreachable!(),
        }
    }
}

#[test]
fn source_native_bag_union_across_two_relations_tracks_both_publication_sources() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let left = RelationId::new(937_10);
        let right = RelationId::new(937_99);
        let eq = EquivalenceId::new(937_11);
        let schema = cfmd::Schema::builder()
            .equivalence(eq, PrimitiveEquivalence::I64Exact)
            .relation(RelationSchema::bag(left, [Type::i64()], [eq]))
            .relation(RelationSchema::bag(right, [Type::i64()], [eq]))
            .build()
            .unwrap();
        let db = Database::builder(&path)
            .storage(storage)
            .schema(schema)
            .create()
            .unwrap();
        let observe = |db: &Database| {
            db.session(Session::new(
                PrincipalId::new(937),
                PermissionSet::new()
                    .with(Permission::Read)
                    .with(Permission::ModelRead)
                    .with(Permission::ReadRelation(left))
                    .with(Permission::ReadRelation(right))
                    .with(Permission::Watch),
            ))
        };
        let query = || Query::scan(left).union(Query::scan(right));
        let mut receiver = NativeQueryWatch529::new(observe(&db), query()).unwrap();
        let readiness = receiver.readiness933();
        let before = readiness.generation();
        let insert = |database: &Database, tx, relation, ins: Vec<i64>, rem: Vec<i64>| {
            let epoch = database.source_epoch466().unwrap();
            database
                .commit_exact_source_native466(
                    TransactionId::new(tx),
                    &epoch,
                    &[ExactRelationMutation {
                        relation,
                        inserted: ins.into_iter().map(|v| vec![Value::I64(v)]).collect(),
                        removed: rem.into_iter().map(|v| vec![Value::I64(v)]).collect(),
                    }],
                )
                .unwrap();
        };
        insert(&db, 937_201, right, vec![3, 3], vec![]);
        assert!(readiness.generation() > before);
        let event = receiver.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(
            event.inserted(),
            &[vec![Value::I64(3)], vec![Value::I64(3)]]
        );
        insert(&db, 937_202, left, vec![3, 7], vec![]);
        let event = receiver.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(
            event.inserted(),
            &[vec![Value::I64(3)], vec![Value::I64(7)]]
        );
        insert(&db, 937_203, right, vec![], vec![3]);
        let event = receiver.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(event.removed(), &[vec![Value::I64(3)]]);
        drop(receiver);
        drop(db);
        let reopened = cfmd::native::builder(&path)
            .storage(storage)
            .open()
            .unwrap();
        let mut restarted = NativeQueryWatch529::new(observe(&reopened), query()).unwrap();
        assert_eq!(restarted.initial().rows().len(), 3);
        insert(&reopened, 937_204, right, vec![9], vec![]);
        let event = restarted.try_recv().unwrap().unwrap();
        assert_eq!(event.inserted(), &[vec![Value::I64(9)]]);
        drop(restarted);
        drop(reopened);
        match storage {
            Storage::Directory => std::fs::remove_dir_all(path).unwrap(),
            Storage::SingleFile => std::fs::remove_file(path).unwrap(),
            _ => unreachable!(),
        }
    }
}

#[test]
fn source_native_union_rejects_unmatched_set_and_bag_sources() {
    let path = path();
    let left = RelationId::new(937_10);
    let right = RelationId::new(937_99);
    let eq = EquivalenceId::new(937_11);
    let schema = cfmd::Schema::builder()
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(left, [Type::i64()], [eq]))
        .relation(RelationSchema::set(right, [Type::i64()], [eq]))
        .build()
        .unwrap();
    let db = Database::builder(&path)
        .storage(Storage::Directory)
        .schema(schema)
        .create()
        .unwrap();
    let session = db.session(Session::new(
        PrincipalId::new(937),
        PermissionSet::new()
            .with(Permission::Read)
            .with(Permission::ModelRead)
            .with(Permission::ReadRelation(left))
            .with(Permission::ReadRelation(right))
            .with(Permission::Watch),
    ));
    assert!(
        NativeQueryWatch529::new(session, Query::scan(left).union(Query::scan(right))).is_err()
    );
    drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn multi_relation_union_authorizes_both_sources_and_rechecks_revocation() {
    let path = path();
    let left = RelationId::new(937_10);
    let right = RelationId::new(937_99);
    let eq = EquivalenceId::new(937_11);
    let schema = cfmd::Schema::builder()
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(left, [Type::i64()], [eq]))
        .relation(RelationSchema::bag(right, [Type::i64()], [eq]))
        .build()
        .unwrap();
    let db = Database::builder(&path)
        .storage(Storage::Directory)
        .schema(schema)
        .create()
        .unwrap();
    let query = || Query::scan(left).union(Query::scan(right));
    let insufficient = Session::new(
        PrincipalId::new(937),
        PermissionSet::new()
            .with(Permission::ModelRead)
            .with(Permission::ReadRelation(left))
            .with(Permission::Watch),
    );
    assert!(NativeQueryWatch529::new(db.session(insufficient), query()).is_err());
    let permitted = Session::new(
        PrincipalId::new(937),
        PermissionSet::new()
            .with(Permission::ModelRead)
            .with(Permission::ReadRelation(left))
            .with(Permission::ReadRelation(right))
            .with(Permission::Watch),
    );
    let mut watch = NativeQueryWatch529::new(db.session(permitted.clone()), query()).unwrap();
    assert!(permitted.revoke().unwrap());
    assert!(watch.try_recv().is_err());
    drop(watch);
    drop(db);
    std::fs::remove_dir_all(path).unwrap();
}
