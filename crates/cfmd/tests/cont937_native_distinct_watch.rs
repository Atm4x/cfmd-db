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
        "cfmd-cont937-distinct-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}
fn create(path: &std::path::Path, storage: Storage) -> Database {
    let schema = cfmd::Schema::builder()
        .equivalence(EquivalenceId::new(937_21), PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(
            RelationId::new(937_20),
            [Type::i64()],
            [EquivalenceId::new(937_21)],
        ))
        .build()
        .unwrap();
    Database::builder(path)
        .storage(storage)
        .schema(schema)
        .create()
        .unwrap()
}
fn watch(db: &Database) -> NativeQueryWatch529 {
    let session = db.session(Session::new(
        PrincipalId::new(937),
        PermissionSet::new()
            .with(Permission::Read)
            .with(Permission::ModelRead)
            .with(Permission::ReadRelation(RelationId::new(937_20)))
            .with(Permission::Watch),
    ));
    NativeQueryWatch529::new(
        session,
        Query::scan(RelationId::new(937_20)).distinct(vec![EquivalenceId::new(937_21)]),
    )
    .unwrap()
}
fn commit(db: &Database, key: u128, inserts: &[i64], removes: &[i64]) {
    let epoch = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(key),
        &epoch,
        &[ExactRelationMutation {
            relation: RelationId::new(937_20),
            inserted: inserts.iter().map(|v| vec![Value::I64(*v)]).collect(),
            removed: removes.iter().map(|v| vec![Value::I64(*v)]).collect(),
        }],
    )
    .unwrap();
}

#[test]
fn distinct_tracks_source_multiplicity_across_commits_and_cold_open() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = create(&path, storage);
        let mut receiver = watch(&db);
        assert!(receiver.initial().rows().is_empty());
        commit(&db, 937_201, &[7], &[]);
        assert_eq!(
            receiver
                .try_recv_exact_transition532()
                .unwrap()
                .unwrap()
                .inserted(),
            &[vec![Value::I64(7)]]
        );
        commit(&db, 937_202, &[7], &[]);
        assert!(receiver.try_recv_exact_transition532().unwrap().is_none());
        commit(&db, 937_203, &[], &[7]);
        assert!(receiver.try_recv_exact_transition532().unwrap().is_none());
        commit(&db, 937_204, &[], &[7]);
        assert_eq!(
            receiver
                .try_recv_exact_transition532()
                .unwrap()
                .unwrap()
                .removed(),
            &[vec![Value::I64(7)]]
        );
        commit(&db, 937_205, &[9, 9], &[]);
        assert_eq!(
            receiver
                .try_recv_exact_transition532()
                .unwrap()
                .unwrap()
                .inserted(),
            &[vec![Value::I64(9)]]
        );
        drop(receiver);
        drop(db);
        let reopened = cfmd::native::builder(&path)
            .storage(storage)
            .open()
            .unwrap();
        let mut fresh = watch(&reopened);
        assert_eq!(fresh.initial().rows(), &[vec![Value::I64(9)]]);
        commit(&reopened, 937_206, &[], &[9]);
        assert!(fresh.try_recv_exact_transition532().unwrap().is_none());
        commit(&reopened, 937_207, &[], &[9]);
        assert_eq!(
            fresh
                .try_recv_exact_transition532()
                .unwrap()
                .unwrap()
                .removed(),
            &[vec![Value::I64(9)]]
        );
        drop(fresh);
        drop(reopened);
        match storage {
            Storage::Directory => std::fs::remove_dir_all(path).unwrap(),
            Storage::SingleFile => std::fs::remove_file(path).unwrap(),
            _ => unreachable!(),
        }
    }
}

#[test]
fn distinct_uses_compiled_semantic_equivalence_not_rust_row_equality() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let relation = RelationId::new(937_30);
        let eq = EquivalenceId::new(937_31);
        let schema = cfmd::Schema::builder()
            .equivalence(eq, PrimitiveEquivalence::TextAsciiCaseInsensitive)
            .relation(RelationSchema::bag(relation, [Type::text()], [eq]))
            .build()
            .unwrap();
        let db = Database::builder(&path)
            .storage(storage)
            .schema(schema)
            .create()
            .unwrap();
        let session = db.session(Session::new(
            PrincipalId::new(937),
            PermissionSet::new()
                .with(Permission::Read)
                .with(Permission::ModelRead)
                .with(Permission::ReadRelation(relation))
                .with(Permission::Watch),
        ));
        let mut receiver =
            NativeQueryWatch529::new(session, Query::scan(relation).distinct(vec![eq])).unwrap();
        for (key, inserts, removes) in [
            (937_301, vec!["AbC"], Vec::new()),
            (937_302, vec!["abc"], Vec::new()),
            (937_303, Vec::new(), vec!["AbC"]),
            (937_304, Vec::new(), vec!["abc"]),
        ] {
            let epoch = db.source_epoch466().unwrap();
            db.commit_exact_source_native466(
                TransactionId::new(key),
                &epoch,
                &[ExactRelationMutation {
                    relation,
                    inserted: inserts
                        .iter()
                        .map(|text| vec![Value::Text((*text).into())])
                        .collect(),
                    removed: removes
                        .iter()
                        .map(|text| vec![Value::Text((*text).into())])
                        .collect(),
                }],
            )
            .unwrap();
            let event = receiver.try_recv_exact_transition532().unwrap();
            if key == 937_301 {
                assert_eq!(event.unwrap().inserted().len(), 1);
            } else if key == 937_304 {
                assert_eq!(event.unwrap().removed().len(), 1);
            } else {
                assert!(event.is_none());
            }
        }
        drop(receiver);
        drop(db);
        match storage {
            Storage::Directory => std::fs::remove_dir_all(path).unwrap(),
            Storage::SingleFile => std::fs::remove_file(path).unwrap(),
            _ => unreachable!(),
        }
    }
}

#[test]
fn distinct_coalesced_backlog_crosses_multiple_bounded_pages_without_multiplicity_loss() {
    let path = path();
    let db = create(&path, Storage::Directory);
    let mut receiver = watch(&db);
    for i in 0..130 {
        commit(&db, 937_401 + i, &[42], &[]);
    }
    let event = receiver.try_recv().unwrap().unwrap();
    assert_eq!(event.inserted(), &[vec![Value::I64(42)]]);
    assert!(event.removed().is_empty());
    assert!(receiver.buffered_transition_count934() <= 64);
    for i in 0..130 {
        commit(&db, 937_601 + i, &[], &[42]);
    }
    let event = receiver.try_recv().unwrap().unwrap();
    assert_eq!(event.removed(), &[vec![Value::I64(42)]]);
    assert!(event.inserted().is_empty());
    assert!(receiver.try_recv().unwrap().is_none());
    drop(receiver);
    drop(db);
    std::fs::remove_dir_all(path).unwrap();
}
