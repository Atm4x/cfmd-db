use cfmd::__private::TransactionId;
use cfmd::dynamic::{
    EquivalenceId, PrimitiveEquivalence, Query, RelationId, RelationSchema, Type, Value,
};
use cfmd::{
    Database, ExactRelationMutation, NativeQueryWatch529, Permission, PermissionSet, PrincipalId,
    Session, Storage,
};
use std::sync::atomic::{AtomicU64, Ordering};

const L: RelationId = RelationId::new(945_10);
const R: RelationId = RelationId::new(945_20);
const EQ: EquivalenceId = EquivalenceId::new(945_30);

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont945-difference-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn create(path: &std::path::Path, storage: Storage, two_columns: bool) -> Database {
    let schema = cfmd::Schema::builder().equivalence(EQ, PrimitiveEquivalence::I64Exact);
    let schema = if two_columns {
        schema
            .relation(RelationSchema::bag(L, [Type::i64(), Type::i64()], [EQ, EQ]))
            .relation(RelationSchema::bag(R, [Type::i64(), Type::i64()], [EQ, EQ]))
    } else {
        schema
            .relation(RelationSchema::bag(L, [Type::i64()], [EQ]))
            .relation(RelationSchema::bag(R, [Type::i64()], [EQ]))
    }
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
        PrincipalId::new(945),
        PermissionSet::new()
            .with(Permission::ModelRead)
            .with(Permission::ReadRelation(L))
            .with(Permission::ReadRelation(R))
            .with(Permission::Watch),
    ))
}

fn commit(db: &Database, tx: u128, effects: Vec<(RelationId, Vec<Vec<Value>>, Vec<Vec<Value>>)>) {
    let epoch = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(tx),
        &epoch,
        &effects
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
fn row(n: i64) -> Vec<Value> {
    vec![Value::I64(n)]
}
fn rows(ns: &[i64]) -> Vec<Vec<Value>> {
    ns.iter().copied().map(row).collect()
}
fn cleanup(path: &std::path::Path, storage: Storage) {
    match storage {
        Storage::Directory => std::fs::remove_dir_all(path).unwrap(),
        Storage::SingleFile => std::fs::remove_file(path).unwrap(),
        _ => unreachable!(),
    }
}

#[test]
fn general_cross_relation_bag_difference_monus_and_reopen() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = create(&path, storage, false);
        commit(
            &db,
            945_001,
            vec![(L, rows(&[7, 7, 3]), vec![]), (R, rows(&[7]), vec![])],
        );
        let q = || Query::scan(L).difference(Query::scan(R));
        let mut watch = NativeQueryWatch529::new(session(&db), q()).unwrap();
        assert_eq!(watch.initial().rows(), &rows(&[7, 3]));
        let readiness = watch.readiness933();
        let old = readiness.generation();
        commit(&db, 945_002, vec![(R, rows(&[7]), vec![])]);
        assert!(readiness.generation() > old);
        let event = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(event.removed(), &rows(&[7]));
        assert!(event.inserted().is_empty());
        commit(&db, 945_003, vec![(L, rows(&[7]), vec![])]);
        let event = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(event.inserted(), &rows(&[7]));
        commit(&db, 945_004, vec![(R, vec![], rows(&[7]))]);
        let event = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(event.inserted(), &rows(&[7]));
        commit(&db, 945_005, vec![(L, vec![], rows(&[7, 3]))]);
        let event = watch.try_recv_exact_transition532().unwrap().unwrap();
        let mut actual = event.removed().to_vec();
        actual.sort_by_key(|row| match &row[0] {
            Value::I64(number) => *number,
            _ => unreachable!(),
        });
        assert_eq!(actual, rows(&[3, 7]));
        drop(watch);
        drop(db);
        let reopened = cfmd::native::builder(&path)
            .storage(storage)
            .open()
            .unwrap();
        let mut watch = NativeQueryWatch529::new(session(&reopened), q()).unwrap();
        assert_eq!(watch.initial().rows(), &rows(&[7]));
        commit(&reopened, 945_006, vec![(R, vec![], rows(&[7]))]);
        let event = watch.try_recv().unwrap().unwrap();
        assert_eq!(event.inserted(), &rows(&[7]));
        drop(watch);
        drop(reopened);
        cleanup(&path, storage);
    }
}

#[test]
fn projected_filtered_bag_difference_and_atomic_two_relation_transition() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = create(&path, storage, true);
        let q = || {
            Query::scan(L)
                .filter_eq(1, Value::I64(1), EQ)
                .project([0])
                .difference(Query::scan(R).filter_eq(1, Value::I64(2), EQ).project([0]))
        };
        let mut watch = NativeQueryWatch529::new(session(&db), q()).unwrap();
        commit(
            &db,
            945_101,
            vec![
                (
                    L,
                    vec![
                        vec![Value::I64(5), Value::I64(1)],
                        vec![Value::I64(5), Value::I64(0)],
                    ],
                    vec![],
                ),
                (R, vec![vec![Value::I64(5), Value::I64(2)]], vec![]),
            ],
        );
        assert!(watch.try_recv_exact_transition532().unwrap().is_none());
        commit(
            &db,
            945_102,
            vec![(L, vec![vec![Value::I64(5), Value::I64(1)]], vec![])],
        );
        let event = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(event.inserted(), &rows(&[5]));
        commit(
            &db,
            945_103,
            vec![(R, vec![vec![Value::I64(5), Value::I64(2)]], vec![])],
        );
        let event = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(event.removed(), &rows(&[5]));
        drop(watch);
        drop(db);
        cleanup(&path, storage);
    }
}

#[test]
fn coalesced_monus_cancels_intermediate_transitions() {
    let path = path();
    let db = create(&path, Storage::Directory, false);
    let mut watch =
        NativeQueryWatch529::new(session(&db), Query::scan(L).difference(Query::scan(R))).unwrap();
    commit(&db, 945_201, vec![(L, rows(&[9]), vec![])]);
    commit(&db, 945_202, vec![(R, rows(&[9]), vec![])]);
    assert!(watch.try_recv().unwrap().is_none());
    commit(&db, 945_203, vec![(R, vec![], rows(&[9]))]);
    let event = watch.try_recv().unwrap().unwrap();
    assert_eq!(event.inserted(), &rows(&[9]));
    drop(watch);
    drop(db);
    cleanup(&path, Storage::Directory);
}

#[test]
fn cross_relation_monus_requires_both_read_rights_and_rechecks_revocation() {
    let path = path();
    let db = create(&path, Storage::Directory, false);
    let q = || Query::scan(L).difference(Query::scan(R));
    let insufficient = Session::new(
        PrincipalId::new(945),
        PermissionSet::new()
            .with(Permission::ModelRead)
            .with(Permission::ReadRelation(L))
            .with(Permission::Watch),
    );
    assert!(NativeQueryWatch529::new(db.session(insufficient), q()).is_err());
    let permitted = Session::new(
        PrincipalId::new(945),
        PermissionSet::new()
            .with(Permission::ModelRead)
            .with(Permission::ReadRelation(L))
            .with(Permission::ReadRelation(R))
            .with(Permission::Watch),
    );
    let mut watch = NativeQueryWatch529::new(db.session(permitted.clone()), q()).unwrap();
    assert!(permitted.revoke().unwrap());
    assert!(watch.try_recv().is_err());
    drop(watch);
    drop(db);
    cleanup(&path, Storage::Directory);
}

#[test]
fn deterministic_monotone_and_inverse_transition_differential_against_native_query() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = create(&path, storage, false);
        let query = Query::scan(L).difference(Query::scan(R));
        let mut watch = NativeQueryWatch529::new(session(&db), query.clone()).unwrap();
        let mut observed: Vec<Vec<Value>> = watch.initial().rows().to_vec();
        let mut left: Vec<i64> = Vec::new();
        let mut right: Vec<i64> = Vec::new();
        let mut seed = 0x9e3779b97f4a7c15u64;
        for step in 0..120u128 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let relation = if (seed & 1) == 0 { L } else { R };
            let target = if relation == L { &mut left } else { &mut right };
            let value = ((seed >> 17) % 6) as i64;
            let remove = (seed >> 26) & 3 == 0 && !target.is_empty();
            let (add, delete) = if remove {
                let index = ((seed >> 31) as usize) % target.len();
                (Vec::new(), rows(&[target.remove(index)]))
            } else {
                target.push(value);
                (rows(&[value]), Vec::new())
            };
            commit(&db, 945_300 + step, vec![(relation, add, delete)]);
            if let Some(event) = watch.try_recv_exact_transition532().unwrap() {
                for removed in event.removed() {
                    let index = observed
                        .iter()
                        .position(|row| row == removed)
                        .expect("watch removed absent row");
                    observed.remove(index);
                }
                observed.extend(event.inserted().iter().cloned());
            }
            let mut actual = db
                .snapshot()
                .unwrap()
                .execute(&query)
                .unwrap()
                .rows()
                .to_vec();
            actual.sort_by_key(|row| match &row[0] {
                Value::I64(number) => *number,
                _ => unreachable!(),
            });
            observed.sort_by_key(|row| match &row[0] {
                Value::I64(number) => *number,
                _ => unreachable!(),
            });
            assert_eq!(observed, actual, "mismatch at step {step} on {storage:?}");
        }
        drop(watch);
        drop(db);
        cleanup(&path, storage);
    }
}

#[test]
fn nontrivial_semantic_equivalence_controls_blockers() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let schema = cfmd::Schema::builder()
            .equivalence(EQ, PrimitiveEquivalence::TextAsciiCaseInsensitive)
            .relation(RelationSchema::bag(L, [Type::text()], [EQ]))
            .relation(RelationSchema::bag(R, [Type::text()], [EQ]))
            .build()
            .unwrap();
        let db = Database::builder(&path)
            .storage(storage)
            .schema(schema)
            .create()
            .unwrap();
        commit(
            &db,
            945_501,
            vec![
                (L, vec![vec![Value::Text("Alice".into())]], vec![]),
                (R, vec![vec![Value::Text("ALICE".into())]], vec![]),
            ],
        );
        let mut watch =
            NativeQueryWatch529::new(session(&db), Query::scan(L).difference(Query::scan(R)))
                .unwrap();
        assert!(watch.initial().rows().is_empty());
        commit(
            &db,
            945_502,
            vec![(R, vec![], vec![vec![Value::Text("ALICE".into())]])],
        );
        let event = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(event.inserted(), &[vec![Value::Text("Alice".into())]]);
        commit(
            &db,
            945_503,
            vec![(R, vec![vec![Value::Text("aLiCe".into())]], vec![])],
        );
        let event = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(event.removed(), &[vec![Value::Text("Alice".into())]]);
        drop(watch);
        drop(db);
        cleanup(&path, storage);
    }
}
