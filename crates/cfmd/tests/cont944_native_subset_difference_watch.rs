use cfmd::__private::TransactionId;
use cfmd::dynamic::{
    EquivalenceId, PrimitiveEquivalence, Query, RelationId, RelationSchema, Type, Value,
};
use cfmd::{
    Database, ExactRelationMutation, NativeQueryWatch529, Permission, PermissionSet, PrincipalId,
    Session, Storage,
};
use std::sync::atomic::{AtomicU64, Ordering};

const REL: RelationId = RelationId::new(944_10);
const EQ: EquivalenceId = EquivalenceId::new(944_11);

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont944-difference-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn create(path: &std::path::Path, storage: Storage, set: bool) -> Database {
    let relation = if set {
        RelationSchema::set(REL, [Type::i64()], [EQ])
    } else {
        RelationSchema::bag(REL, [Type::i64()], [EQ])
    };
    let schema = cfmd::Schema::builder()
        .equivalence(EQ, PrimitiveEquivalence::I64Exact)
        .relation(relation)
        .build()
        .unwrap();
    Database::builder(path)
        .storage(storage)
        .schema(schema)
        .create()
        .unwrap()
}

fn observer(db: &Database, query: Query) -> NativeQueryWatch529 {
    let session = db.session(Session::new(
        PrincipalId::new(944),
        PermissionSet::new()
            .with(Permission::Read)
            .with(Permission::ModelRead)
            .with(Permission::ReadRelation(REL))
            .with(Permission::Watch),
    ));
    NativeQueryWatch529::new(session, query).unwrap()
}

fn commit(db: &Database, transaction: u128, inserted: &[i64], removed: &[i64]) {
    let epoch = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(transaction),
        &epoch,
        &[ExactRelationMutation {
            relation: REL,
            inserted: inserted
                .iter()
                .map(|value| vec![Value::I64(*value)])
                .collect(),
            removed: removed
                .iter()
                .map(|value| vec![Value::I64(*value)])
                .collect(),
        }],
    )
    .unwrap();
}

fn difference() -> Query {
    Query::scan(REL).difference(Query::scan(REL).filter_eq(0, Value::I64(7), EQ))
}

fn cleanup(path: &std::path::Path, storage: Storage) {
    match storage {
        Storage::Directory => std::fs::remove_dir_all(path).unwrap(),
        Storage::SingleFile => std::fs::remove_file(path).unwrap(),
        _ => unreachable!(),
    }
}

#[test]
fn native_subset_difference_bag_is_exact_through_reopen_and_duplicates() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = create(&path, storage, false);
        let mut watch = observer(&db, difference());
        assert!(watch.initial().rows().is_empty());
        commit(&db, 944_101, &[7, 3, 3], &[]);
        let event = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(
            event.inserted(),
            &[vec![Value::I64(3)], vec![Value::I64(3)]]
        );
        assert!(event.removed().is_empty());
        commit(&db, 944_102, &[], &[7]);
        assert!(watch.try_recv_exact_transition532().unwrap().is_none());
        commit(&db, 944_103, &[], &[3]);
        let event = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(event.removed(), &[vec![Value::I64(3)]]);
        drop(watch);
        drop(db);
        let reopened = cfmd::native::builder(&path)
            .storage(storage)
            .open()
            .unwrap();
        let mut watch = observer(&reopened, difference());
        assert_eq!(watch.initial().rows(), &[vec![Value::I64(3)]]);
        commit(&reopened, 944_104, &[7, 5], &[]);
        let event = watch.try_recv().unwrap().unwrap();
        assert_eq!(event.inserted(), &[vec![Value::I64(5)]]);
        assert!(event.removed().is_empty());
        drop(watch);
        drop(reopened);
        cleanup(&path, storage);
    }
}

#[test]
fn native_subset_difference_set_tracks_actual_support() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = create(&path, storage, true);
        let mut watch = observer(&db, difference());
        commit(&db, 944_201, &[7, 3], &[]);
        let event = watch.try_recv().unwrap().unwrap();
        assert_eq!(event.inserted(), &[vec![Value::I64(3)]]);
        commit(&db, 944_202, &[], &[7]);
        assert!(watch.try_recv().unwrap().is_none());
        commit(&db, 944_203, &[], &[3]);
        let event = watch.try_recv().unwrap().unwrap();
        assert_eq!(event.removed(), &[vec![Value::I64(3)]]);
        drop(watch);
        drop(db);
        cleanup(&path, storage);
    }
}

#[test]
fn native_difference_supports_same_relation_general_bag_shapes() {
    let path = path();
    let db = create(&path, Storage::Directory, false);
    let session = || {
        db.session(Session::new(
            PrincipalId::new(944),
            PermissionSet::new()
                .with(Permission::Read)
                .with(Permission::ModelRead)
                .with(Permission::ReadRelation(REL))
                .with(Permission::Watch),
        ))
    };
    let query = Query::scan(REL)
        .filter_eq(0, Value::I64(7), EQ)
        .difference(Query::scan(REL));
    assert!(NativeQueryWatch529::new(session(), query).is_ok());
    let query = Query::scan(REL).difference(Query::scan(REL).project([0]));
    assert!(NativeQueryWatch529::new(session(), query).is_ok());
    drop(db);
    cleanup(&path, Storage::Directory);
}
