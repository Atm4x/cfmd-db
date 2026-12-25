use cfmd::__private::TransactionId;
use cfmd::dynamic::{
    EquivalenceId, PrimitiveEquivalence, Query, RelationId, RelationSchema, Type, Value,
};
use cfmd::{
    Database, ExactRelationMutation, NativeQueryWatch529, Permission, PermissionSet, PrincipalId,
    Session, Storage,
};
use std::sync::atomic::{AtomicU64, Ordering};

const L: RelationId = RelationId::new(949110);
const R: RelationId = RelationId::new(949120);
const TEXT_EQ: EquivalenceId = EquivalenceId::new(949130);
const INT_EQ: EquivalenceId = EquivalenceId::new(949140);

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont949-set-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}
fn open(path: &std::path::Path, storage: Storage, left_set: bool, right_set: bool) -> Database {
    let schema = cfmd::Schema::builder()
        .equivalence(TEXT_EQ, PrimitiveEquivalence::TextAsciiCaseInsensitive)
        .equivalence(INT_EQ, PrimitiveEquivalence::I64Exact)
        .relation(if left_set {
            RelationSchema::set(L, [Type::text(), Type::i64()], [TEXT_EQ, INT_EQ])
        } else {
            RelationSchema::bag(L, [Type::text(), Type::i64()], [TEXT_EQ, INT_EQ])
        })
        .relation(if right_set {
            RelationSchema::set(R, [Type::text(), Type::i64()], [TEXT_EQ, INT_EQ])
        } else {
            RelationSchema::bag(R, [Type::text(), Type::i64()], [TEXT_EQ, INT_EQ])
        })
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
        PrincipalId::new(949),
        PermissionSet::new()
            .with(Permission::ModelRead)
            .with(Permission::ReadRelation(L))
            .with(Permission::ReadRelation(R))
            .with(Permission::Watch),
    ))
}
fn row(k: &str, n: i64) -> Vec<Value> {
    vec![Value::Text(k.to_string()), Value::I64(n)]
}
fn commit(db: &Database, tx: u128, changes: Vec<(RelationId, Vec<Vec<Value>>, Vec<Vec<Value>>)>) {
    db.commit_exact_source_native466(
        TransactionId::new(tx),
        &db.source_epoch466().unwrap(),
        &changes
            .into_iter()
            .map(|(relation, inserted, removed)| ExactRelationMutation {
                relation,
                inserted,
                removed,
            })
            .collect::<Vec<_>>(),
    )
    .unwrap();
}
fn cleanup(path: &std::path::Path, storage: Storage) {
    match storage {
        Storage::Directory => std::fs::remove_dir_all(path).unwrap(),
        Storage::SingleFile => std::fs::remove_file(path).unwrap(),
        _ => unreachable!(),
    }
}
fn same_rows(actual: &[Vec<Value>], expected: &[Vec<Value>]) {
    let mut actual = actual.iter().map(|r| format!("{r:?}")).collect::<Vec<_>>();
    let mut expected = expected
        .iter()
        .map(|r| format!("{r:?}"))
        .collect::<Vec<_>>();
    actual.sort();
    expected.sort();
    assert_eq!(actual, expected);
}

#[test]
fn matched_two_set_sources_on_both_storage_backends() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = open(&path, storage, true, true);
        let query = Query::scan(L).join_eq(Query::scan(R), 0, 0, TEXT_EQ);
        commit(
            &db,
            9491001,
            vec![
                (L, vec![row("alpha", 1), row("beta", 2)], vec![]),
                (R, vec![row("ALPHA", 3), row("gamma", 4)], vec![]),
            ],
        );
        let mut watch = NativeQueryWatch529::new(session(&db), query.clone()).unwrap();
        same_rows(
            watch.initial().rows(),
            db.snapshot().unwrap().execute(&query).unwrap().rows(),
        );
        assert_eq!(watch.initial().rows().len(), 1);
        commit(&db, 9491002, vec![(R, vec![row("BETA", 5)], vec![])]);
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(delta.inserted().len(), 1);
        same_rows(
            delta.inserted(),
            &[row("beta", 2).into_iter().chain(row("BETA", 5)).collect()],
        );
        commit(&db, 9491003, vec![(L, vec![], vec![row("beta", 2)])]);
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(delta.removed().len(), 1);
        drop(watch);
        drop(db);
        let db = cfmd::native::builder(&path)
            .storage(storage)
            .open()
            .unwrap();
        let watch = NativeQueryWatch529::new(session(&db), query.clone()).unwrap();
        same_rows(
            watch.initial().rows(),
            db.snapshot().unwrap().execute(&query).unwrap().rows(),
        );
        drop(watch);
        drop(db);
        cleanup(&path, storage);
    }
}

#[test]
fn mixed_set_bag_join_and_antijoin_preserve_output_semantics() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = open(&path, storage, true, false);
        let join = Query::scan(L).join_eq(Query::scan(R), 0, 0, TEXT_EQ);
        let anti = Query::scan(L).anti_join(Query::scan(R), 0, 0, TEXT_EQ);
        let mut join_watch = NativeQueryWatch529::new(session(&db), join.clone()).unwrap();
        let mut anti_watch = NativeQueryWatch529::new(session(&db), anti.clone()).unwrap();
        commit(
            &db,
            9491101,
            vec![
                (L, vec![row("a", 7)], vec![]),
                (R, vec![row("A", 1), row("a", 1)], vec![]),
            ],
        );
        let delta = join_watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(delta.inserted().len(), 2);
        assert_eq!(anti_watch.try_recv_exact_transition532().unwrap(), None);
        commit(&db, 9491102, vec![(R, vec![], vec![row("A", 1)])]);
        assert_eq!(
            join_watch
                .try_recv_exact_transition532()
                .unwrap()
                .unwrap()
                .removed()
                .len(),
            1
        );
        assert!(anti_watch.try_recv_exact_transition532().unwrap().is_none());
        commit(&db, 9491103, vec![(R, vec![], vec![row("a", 1)])]);
        assert_eq!(
            anti_watch
                .try_recv_exact_transition532()
                .unwrap()
                .unwrap()
                .inserted()
                .len(),
            1
        );
        same_rows(
            join_watch
                .try_recv_exact_transition532()
                .unwrap()
                .unwrap()
                .removed(),
            &[row("a", 7).into_iter().chain(row("a", 1)).collect()],
        );
        same_rows(
            db.snapshot().unwrap().execute(&anti).unwrap().rows(),
            &[row("a", 7)],
        );
        drop(join_watch);
        drop(anti_watch);
        drop(db);
        cleanup(&path, storage);
    }
}

#[test]
fn set_side_projection_is_rejected_until_semantic_class_materialization() {
    let path = path();
    let db = open(&path, Storage::Directory, true, true);
    let query = Query::scan(L)
        .project([0])
        .join_eq(Query::scan(R).project([0]), 0, 0, TEXT_EQ);
    assert!(NativeQueryWatch529::new(session(&db), query).is_err());
    drop(db);
    cleanup(&path, Storage::Directory);
}

#[test]
fn set_filter_preserves_join_class_uniqueness_and_changes_both_sources() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = open(&path, storage, true, true);
        let query = Query::scan(L).filter_eq(1, Value::I64(7), INT_EQ).join_eq(
            Query::scan(R).filter_eq(1, Value::I64(10), INT_EQ),
            0,
            0,
            TEXT_EQ,
        );
        let mut watch = NativeQueryWatch529::new(session(&db), query.clone()).unwrap();
        commit(
            &db,
            9491201,
            vec![
                (L, vec![row("a", 7), row("A", 8)], vec![]),
                (R, vec![row("A", 10), row("a", 11)], vec![]),
            ],
        );
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(delta.inserted().len(), 1);
        same_rows(
            delta.inserted(),
            db.snapshot().unwrap().execute(&query).unwrap().rows(),
        );
        commit(&db, 9491202, vec![(R, vec![], vec![row("A", 10)])]);
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(delta.removed().len(), 1);
        assert!(
            db.snapshot()
                .unwrap()
                .execute(&query)
                .unwrap()
                .rows()
                .is_empty()
        );
        drop(watch);
        drop(db);
        cleanup(&path, storage);
    }
}

#[test]
fn mixed_bag_set_join_preserves_left_bag_multiplicity() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = open(&path, storage, false, true);
        let query = Query::scan(L).join_eq(Query::scan(R), 0, 0, TEXT_EQ);
        let anti = Query::scan(L).anti_join(Query::scan(R), 0, 0, TEXT_EQ);
        commit(
            &db,
            9491301,
            vec![
                (L, vec![row("a", 7), row("A", 8)], vec![]),
                (R, vec![row("ALPHA", 10), row("a", 11)], vec![]),
            ],
        );
        let mut join_watch = NativeQueryWatch529::new(session(&db), query.clone()).unwrap();
        let mut anti_watch = NativeQueryWatch529::new(session(&db), anti.clone()).unwrap();
        same_rows(
            join_watch.initial().rows(),
            db.snapshot().unwrap().execute(&query).unwrap().rows(),
        );
        assert_eq!(join_watch.initial().rows().len(), 2);
        assert_eq!(anti_watch.initial().rows().len(), 0);
        commit(&db, 9491302, vec![(R, vec![], vec![row("a", 11)])]);
        let delta = join_watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(delta.removed().len(), 2);
        let delta = anti_watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(delta.inserted().len(), 2);
        same_rows(anti_watch.initial().rows(), &[]);
        drop(join_watch);
        drop(anti_watch);
        drop(db);
        cleanup(&path, storage);
    }
}

#[test]
fn filtered_set_join_output_preserves_exact_set_membership() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = open(&path, storage, true, true);
        let query = Query::scan(L)
            .join_eq(Query::scan(R), 0, 0, TEXT_EQ)
            .filter_eq(1, Value::I64(7), INT_EQ);
        commit(
            &db,
            9491401,
            vec![
                (L, vec![row("a", 7), row("A", 8)], vec![]),
                (R, vec![row("A", 9)], vec![]),
            ],
        );
        let mut watch = NativeQueryWatch529::new(session(&db), query.clone()).unwrap();
        same_rows(
            watch.initial().rows(),
            db.snapshot().unwrap().execute(&query).unwrap().rows(),
        );
        assert_eq!(watch.initial().rows().len(), 1);
        commit(&db, 9491402, vec![(R, vec![], vec![row("A", 9)])]);
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(delta.removed().len(), 1);
        assert!(
            db.snapshot()
                .unwrap()
                .execute(&query)
                .unwrap()
                .rows()
                .is_empty()
        );
        assert!(
            NativeQueryWatch529::new(
                session(&db),
                Query::scan(L)
                    .join_eq(Query::scan(R), 0, 0, TEXT_EQ)
                    .project([0])
            )
            .is_err()
        );
        drop(watch);
        drop(db);
        cleanup(&path, storage);
    }
}
