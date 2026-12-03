use cfmd::__private::TransactionId;
use cfmd::dynamic::{
    EquivalenceId, PrimitiveEquivalence, Query, RelationId, RelationSchema, Type, Value,
};
use cfmd::{
    Database, ExactRelationMutation, NativeQueryWatch529, Permission, PermissionSet, PrincipalId,
    Session, Storage, WatchStatus,
};
use std::sync::atomic::{AtomicU64, Ordering};

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont934-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn create(path: &std::path::Path, storage: Storage) -> Database {
    let relation = RelationId::new(934_10);
    let eq = EquivalenceId::new(934_11);
    let schema = cfmd::Schema::builder()
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(relation, [Type::i64()], [eq]))
        .build()
        .unwrap();
    Database::builder(path)
        .storage(storage)
        .schema(schema)
        .create()
        .unwrap()
}

fn watch(db: &Database) -> NativeQueryWatch529 {
    let relation = RelationId::new(934_10);
    let session = Session::new(
        PrincipalId::new(934),
        PermissionSet::new()
            .with(Permission::Read)
            .with(Permission::ModelRead)
            .with(Permission::ReadRelation(relation))
            .with(Permission::Watch),
    );
    NativeQueryWatch529::new(db.session(session), Query::scan(relation)).unwrap()
}

fn commit(db: &Database, i: u64) {
    let epoch = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(934_1000 + i as u128),
        &epoch,
        &[ExactRelationMutation {
            relation: RelationId::new(934_10),
            inserted: vec![vec![Value::I64(i as i64)]],
            removed: vec![],
        }],
    )
    .unwrap();
}

#[test]
fn thousand_plus_exact_events_fit_single_page_and_survive_concurrent_publication() {
    let path = path();
    let db = create(&path, Storage::Directory);
    let mut receiver = watch(&db);
    for i in 0..1024 {
        commit(&db, i);
    }
    assert!(matches!(
        receiver.status().unwrap(),
        WatchStatus::Lagging {
            pending_transitions: 1024,
            ..
        }
    ));
    for i in 0..1024 {
        if i == 256 {
            for extra in 1024..1088 {
                commit(&db, extra);
            }
            assert!(matches!(
                receiver.status().unwrap(),
                WatchStatus::Lagging {
                    pending_transitions: 832,
                    ..
                }
            ));
        }
        let event = receiver.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(event.inserted(), &[vec![Value::I64(i as i64)]]);
        assert_eq!(
            event.target_revision().raw(),
            event.source_revision().raw() + 1
        );
        assert!(receiver.buffered_transition_count934() <= 64);
    }
    assert!(matches!(
        receiver.status().unwrap(),
        WatchStatus::Lagging {
            pending_transitions: 64,
            ..
        }
    ));
    for i in 1024..1088 {
        let event = receiver.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(event.inserted(), &[vec![Value::I64(i as i64)]]);
        assert!(receiver.buffered_transition_count934() <= 64);
    }
    assert!(receiver.try_recv_exact_transition532().unwrap().is_none());
    assert!(matches!(
        receiver.status().unwrap(),
        WatchStatus::Current { .. }
    ));
    drop(receiver);
    drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn bounded_page_exact_to_coalesced_and_cold_open_both_backends() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = create(&path, storage);
        let mut receiver = watch(&db);
        for i in 0..160 {
            commit(&db, i);
        }
        for i in 0..77 {
            let event = receiver.try_recv_exact_transition532().unwrap().unwrap();
            assert_eq!(event.inserted(), &[vec![Value::I64(i as i64)]]);
            assert!(receiver.buffered_transition_count934() <= 64);
        }
        let final_event = receiver.try_recv().unwrap().unwrap();
        let expected = (77..160).map(|i| vec![Value::I64(i)]).collect::<Vec<_>>();
        assert_eq!(final_event.inserted(), expected);
        assert!(receiver.try_recv().unwrap().is_none());
        drop(receiver);
        drop(db);
        let reopened = cfmd::native::builder(&path)
            .storage(storage)
            .open()
            .unwrap();
        let mut fresh = watch(&reopened);
        assert!(fresh.try_recv_exact_transition532().unwrap().is_none());
        commit(&reopened, 160);
        assert_eq!(
            fresh
                .try_recv_exact_transition532()
                .unwrap()
                .unwrap()
                .inserted(),
            &[vec![Value::I64(160)]]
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
#[ignore = "explicit high-backlog scaling check; not part of the normal CI budget"]
fn ten_thousand_exact_events_remain_bounded() {
    let path = path();
    let db = create(&path, Storage::Directory);
    let mut receiver = watch(&db);
    for i in 0..10_000 {
        commit(&db, i);
    }
    for i in 0..10_000 {
        let event = receiver.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(event.inserted(), &[vec![Value::I64(i)]]);
        assert!(receiver.buffered_transition_count934() <= 64);
    }
    drop(receiver);
    drop(db);
    std::fs::remove_dir_all(path).unwrap();
}
