use cfmd::__private::TransactionId;
use cfmd::dynamic::{
    EquivalenceId, PrimitiveEquivalence, Query, RelationId, RelationSchema, Type, Value,
};
use cfmd::{
    Database, ExactRelationMutation, NativeQueryWatch529, Permission, PermissionSet, PrincipalId,
    Session, Storage, WatchStatus,
};
use std::{
    future::Future,
    pin::pin,
    sync::atomic::{AtomicU64, Ordering},
    task::{Context, Poll, Waker},
};

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont933-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn create(path: &std::path::Path, storage: Storage) -> Database {
    let relation = RelationId::new(933_10);
    let other = RelationId::new(933_11);
    let eq = EquivalenceId::new(933_12);
    let schema = cfmd::Schema::builder()
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(relation, [Type::i64()], [eq]))
        .relation(RelationSchema::bag(other, [Type::i64()], [eq]))
        .build()
        .unwrap();
    Database::builder(path)
        .storage(storage)
        .schema(schema)
        .create()
        .unwrap()
}

fn watch(db: &Database) -> NativeQueryWatch529 {
    let relation = RelationId::new(933_10);
    let session = Session::new(
        PrincipalId::new(933),
        PermissionSet::new()
            .with(Permission::Read)
            .with(Permission::ModelRead)
            .with(Permission::ReadRelation(relation))
            .with(Permission::Watch),
    );
    NativeQueryWatch529::new(db.session(session), Query::scan(relation)).unwrap()
}

fn commit(db: &Database, relation: RelationId, i: u64) {
    let epoch = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(933_1000 + i as u128),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(i as i64)]],
            removed: vec![],
        }],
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

#[test]
fn certified_suffix_delivers_backlog_once_and_switches_to_coalesced_without_loss() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = create(&path, storage);
        let mut observer = watch(&db);
        for i in 0..48 {
            commit(&db, RelationId::new(933_10), i);
        }
        assert!(matches!(
            observer.status().unwrap(),
            WatchStatus::Lagging {
                pending_transitions: 48,
                ..
            }
        ));
        for i in 0..24 {
            let event = observer.try_recv_exact_transition532().unwrap().unwrap();
            assert_eq!(event.inserted(), &[vec![Value::I64(i as i64)]]);
            assert_eq!(
                event.target_revision().raw(),
                event.source_revision().raw() + 1
            );
        }
        let coalesced = observer.try_recv().unwrap().unwrap();
        let expected = (24..48).map(|v| vec![Value::I64(v)]).collect::<Vec<_>>();
        assert_eq!(coalesced.inserted(), expected);
        assert!(observer.try_recv_exact_transition532().unwrap().is_none());
        assert!(matches!(
            observer.status().unwrap(),
            WatchStatus::Current { .. }
        ));
        drop(observer);
        drop(db);
        cleanup(&path, storage);
    }
}

#[test]
fn cancelled_awaitable_does_not_lose_next_source_revision() {
    let path = path();
    let db = create(&path, Storage::Directory);
    let mut observer = watch(&db);
    {
        let mut wait = pin!(observer.next_exact_transition933());
        let mut cx = Context::from_waker(Waker::noop());
        assert!(matches!(wait.as_mut().poll(&mut cx), Poll::Pending));
    }
    commit(&db, RelationId::new(933_10), 99);
    {
        let mut wait = pin!(observer.next_exact_transition933());
        let mut cx = Context::from_waker(Waker::noop());
        let Poll::Ready(Ok(event)) = wait.as_mut().poll(&mut cx) else {
            panic!("source notification did not resume cancelled waiter")
        };
        assert_eq!(event.inserted(), &[vec![Value::I64(99)]]);
    }
    assert!(observer.try_recv_exact_transition532().unwrap().is_none());
    drop(observer);
    drop(db);
    cleanup(&path, Storage::Directory);
}

#[test]
fn unrelated_durable_transitions_advance_cursor_without_synthetic_events() {
    let path = path();
    let db = create(&path, Storage::Directory);
    let mut observer = watch(&db);
    for i in 0..24 {
        commit(&db, RelationId::new(933_11), i * 2);
        commit(&db, RelationId::new(933_10), i * 2 + 1);
    }
    for i in 0..24 {
        let event = observer.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(event.inserted(), &[vec![Value::I64((i * 2 + 1) as i64)]]);
    }
    assert!(observer.try_recv_exact_transition532().unwrap().is_none());
    drop(observer);
    drop(db);
    cleanup(&path, Storage::Directory);
}

#[test]
#[ignore = "measurement only: explicit backlog size and process load must be recorded"]
fn bench_exact_backlog_drain_not_replaying_entire_ideal_per_event() {
    use std::time::Instant;
    for count in [64_u64, 256, 1024] {
        let path = path();
        let db = create(&path, Storage::Directory);
        let mut observer = watch(&db);
        for i in 0..count {
            commit(&db, RelationId::new(933_10), i);
        }
        let start = Instant::now();
        for i in 0..count {
            let event = observer.try_recv_exact_transition532().unwrap().unwrap();
            assert_eq!(event.inserted(), &[vec![Value::I64(i as i64)]]);
        }
        let elapsed = start.elapsed();
        println!(
            "CONT933 exact backlog n={count} drain_us={} us_per_event={:.2}",
            elapsed.as_micros(),
            elapsed.as_secs_f64() * 1_000_000.0 / count as f64
        );
        drop(observer);
        drop(db);
        cleanup(&path, Storage::Directory);
    }
}
