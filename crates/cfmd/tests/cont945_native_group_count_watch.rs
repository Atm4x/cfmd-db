use cfmd::__private::TransactionId;
use cfmd::dynamic::{
    EquivalenceId, PrimitiveEquivalence, Query, RelationId, RelationSchema, Type, Value,
};
use cfmd::{
    Database, ExactRelationMutation, NativeQueryWatch529, Permission, PermissionSet, PrincipalId,
    Session, Storage,
};
use std::sync::atomic::{AtomicU64, Ordering};

const REL: RelationId = RelationId::new(945_70);
const EQ: EquivalenceId = EquivalenceId::new(945_71);

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont945-group-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}
fn create(path: &std::path::Path, storage: Storage, columns: usize) -> Database {
    let schema = cfmd::Schema::builder().equivalence(EQ, PrimitiveEquivalence::I64Exact);
    let schema = if columns == 1 {
        schema.relation(RelationSchema::bag(REL, [Type::i64()], [EQ]))
    } else {
        schema.relation(RelationSchema::bag(
            REL,
            [Type::i64(), Type::i64()],
            [EQ, EQ],
        ))
    }
    .build()
    .unwrap();
    Database::builder(path)
        .storage(storage)
        .schema(schema)
        .create()
        .unwrap()
}
fn observe(db: &Database, query: Query) -> NativeQueryWatch529 {
    NativeQueryWatch529::new(
        db.session(Session::new(
            PrincipalId::new(945),
            PermissionSet::new()
                .with(Permission::ModelRead)
                .with(Permission::ReadRelation(REL))
                .with(Permission::Watch),
        )),
        query,
    )
    .unwrap()
}
fn commit(db: &Database, tx: u128, added: Vec<Vec<Value>>, removed: Vec<Vec<Value>>) {
    let epoch = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(tx),
        &epoch,
        &[ExactRelationMutation {
            relation: REL,
            inserted: added,
            removed,
        }],
    )
    .unwrap();
}
fn row(n: i64) -> Vec<Value> {
    vec![Value::I64(n)]
}
fn group(n: i64, count: i64) -> Vec<Value> {
    vec![Value::I64(n), Value::I64(count)]
}
fn sort(mut rows: Vec<Vec<Value>>) -> Vec<Vec<Value>> {
    rows.sort_by_key(|row| {
        row.iter()
            .map(|v| match v {
                Value::I64(x) => *x,
                _ => 0,
            })
            .collect::<Vec<_>>()
    });
    rows
}
fn cleanup(path: &std::path::Path, storage: Storage) {
    match storage {
        Storage::Directory => std::fs::remove_dir_all(path).unwrap(),
        Storage::SingleFile => std::fs::remove_file(path).unwrap(),
        _ => unreachable!(),
    }
}

#[test]
fn exact_group_by_count_delta_and_reopen() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = create(&path, storage, 1);
        let query = || Query::scan(REL).group_count([0], [EQ], EQ);
        let mut watch = observe(&db, query());
        assert!(watch.initial().rows().is_empty());
        commit(&db, 945_701, vec![row(7), row(7), row(3)], vec![]);
        let event = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(
            sort(event.inserted().to_vec()),
            sort(vec![group(7, 2), group(3, 1)])
        );
        commit(&db, 945_702, vec![], vec![row(7)]);
        let event = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(event.removed(), &[group(7, 2)]);
        assert_eq!(event.inserted(), &[group(7, 1)]);
        commit(&db, 945_703, vec![], vec![row(7), row(3)]);
        let event = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(
            sort(event.removed().to_vec()),
            sort(vec![group(7, 1), group(3, 1)])
        );
        drop(watch);
        drop(db);
        let reopened = cfmd::native::builder(&path)
            .storage(storage)
            .open()
            .unwrap();
        let mut watch = observe(&reopened, query());
        assert!(watch.initial().rows().is_empty());
        commit(&reopened, 945_704, vec![row(9)], vec![]);
        assert_eq!(
            watch.try_recv().unwrap().unwrap().inserted(),
            &[group(9, 1)]
        );
        drop(watch);
        drop(reopened);
        cleanup(&path, storage);
    }
}

#[test]
fn global_count_has_zero_row_and_updates_exactly() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = create(&path, storage, 1);
        let mut watch = observe(&db, Query::scan(REL).count(EQ));
        assert_eq!(watch.initial().rows(), &[row(0)]);
        commit(&db, 945_705, vec![row(5), row(5)], vec![]);
        let event = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(event.removed(), &[row(0)]);
        assert_eq!(event.inserted(), &[row(2)]);
        commit(&db, 945_706, vec![], vec![row(5), row(5)]);
        let event = watch.try_recv().unwrap().unwrap();
        assert_eq!(event.removed(), &[row(2)]);
        assert_eq!(event.inserted(), &[row(0)]);
        drop(watch);
        drop(db);
        cleanup(&path, storage);
    }
}

#[test]
fn grouped_count_after_filter_and_projection_and_coalesced_cancel() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = create(&path, storage, 2);
        let query = Query::scan(REL)
            .filter_eq(1, Value::I64(1), EQ)
            .project([0])
            .group_count([0], [EQ], EQ);
        let mut watch = observe(&db, query);
        commit(
            &db,
            945_707,
            vec![
                vec![Value::I64(8), Value::I64(1)],
                vec![Value::I64(8), Value::I64(0)],
            ],
            vec![],
        );
        let event = watch.try_recv().unwrap().unwrap();
        assert_eq!(event.inserted(), &[group(8, 1)]);
        commit(
            &db,
            945_708,
            vec![vec![Value::I64(8), Value::I64(1)]],
            vec![],
        );
        commit(
            &db,
            945_709,
            vec![],
            vec![vec![Value::I64(8), Value::I64(1)]],
        );
        assert!(watch.try_recv().unwrap().is_none());
        drop(watch);
        drop(db);
        cleanup(&path, storage);
    }
}

#[test]
fn grouped_watch_denies_unauthorized_and_revoked_session() {
    let path = path();
    let db = create(&path, Storage::Directory, 1);
    let query = || Query::scan(REL).group_count([0], [EQ], EQ);
    let insufficient = Session::new(
        PrincipalId::new(945),
        PermissionSet::new()
            .with(Permission::ModelRead)
            .with(Permission::Watch),
    );
    assert!(NativeQueryWatch529::new(db.session(insufficient), query()).is_err());
    let session = Session::new(
        PrincipalId::new(945),
        PermissionSet::new()
            .with(Permission::ModelRead)
            .with(Permission::ReadRelation(REL))
            .with(Permission::Watch),
    );
    let mut watch = NativeQueryWatch529::new(db.session(session.clone()), query()).unwrap();
    assert!(session.revoke().unwrap());
    assert!(watch.try_recv().is_err());
    drop(watch);
    drop(db);
    cleanup(&path, Storage::Directory);
}

#[test]
fn grouped_count_differential_120_causal_transitions_per_backend() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = create(&path, storage, 1);
        let query = Query::scan(REL).group_count([0], [EQ], EQ);
        let mut watch = observe(&db, query.clone());
        let mut observed = Vec::<Vec<Value>>::new();
        let mut source = Vec::<i64>::new();
        let mut seed = 0xa24baed4963ee407u64;
        for step in 0..120u128 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let value = ((seed >> 13) % 8) as i64;
            let (inserted, removed) = if seed & 3 == 0 && !source.is_empty() {
                let index = ((seed >> 26) as usize) % source.len();
                (Vec::new(), vec![row(source.remove(index))])
            } else {
                source.push(value);
                (vec![row(value)], Vec::new())
            };
            commit(&db, 945_800 + step, inserted, removed);
            if let Some(event) = watch.try_recv_exact_transition532().unwrap() {
                for removed in event.removed() {
                    let index = observed
                        .iter()
                        .position(|row| row == removed)
                        .expect("group count removed absent result");
                    observed.remove(index);
                }
                observed.extend(event.inserted().iter().cloned());
            }
            let expected = db
                .snapshot()
                .unwrap()
                .execute(&query)
                .unwrap()
                .rows()
                .to_vec();
            assert_eq!(
                sort(observed.clone()),
                sort(expected),
                "group count diverged on step {step} in {storage:?}"
            );
        }
        drop(watch);
        drop(db);
        cleanup(&path, storage);
    }
}
