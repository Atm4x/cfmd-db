use cfmd::__private::TransactionId;
use cfmd::dynamic::{
    EquivalenceId, PrimitiveEquivalence, Query, RelationId, RelationSchema, Type, Value,
};
use cfmd::{
    Database, ExactRelationMutation, NativeQueryWatch529, Permission, PermissionSet, PrincipalId,
    Session, Storage,
};
use std::sync::atomic::{AtomicU64, Ordering};

const L: RelationId = RelationId::new(94910);
const R: RelationId = RelationId::new(94920);
const TEXT_EQ: EquivalenceId = EquivalenceId::new(94930);
const INT_EQ: EquivalenceId = EquivalenceId::new(94940);

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont949-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}
fn open(path: &std::path::Path, storage: Storage) -> Database {
    let schema = cfmd::Schema::builder()
        .equivalence(TEXT_EQ, PrimitiveEquivalence::TextAsciiCaseInsensitive)
        .equivalence(INT_EQ, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(
            L,
            [Type::text(), Type::i64()],
            [TEXT_EQ, INT_EQ],
        ))
        .relation(RelationSchema::bag(
            R,
            [Type::text(), Type::i64()],
            [TEXT_EQ, INT_EQ],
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
fn transformed_join_projects_duplicate_pairs_and_filters_both_sides() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = open(&path, storage);
        let query = Query::scan(L)
            .join_eq(Query::scan(R), 0, 0, TEXT_EQ)
            .filter_eq(1, Value::I64(7), INT_EQ)
            .filter_eq(3, Value::I64(10), INT_EQ)
            .project([0]);
        commit(
            &db,
            949101,
            vec![
                (L, vec![row("a", 7), row("a", 7), row("a", 8)], vec![]),
                (R, vec![row("A", 10), row("a", 11)], vec![]),
            ],
        );
        let mut watch = NativeQueryWatch529::new(session(&db), query.clone()).unwrap();
        same_rows(
            watch.initial().rows(),
            db.snapshot().unwrap().execute(&query).unwrap().rows(),
        );
        assert_eq!(watch.initial().rows().len(), 2);
        commit(&db, 949102, vec![(R, vec![row("A", 10)], vec![])]);
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        same_rows(
            delta.inserted(),
            &[vec![Value::Text("a".into())], vec![Value::Text("a".into())]],
        );
        commit(&db, 949103, vec![(L, vec![], vec![row("a", 7)])]);
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        same_rows(
            delta.removed(),
            &[vec![Value::Text("a".into())], vec![Value::Text("a".into())]],
        );
        drop(watch);
        drop(db);
        cleanup(&path, storage);
    }
}

#[test]
fn transformed_antijoin_emits_filtered_projection_only_on_zero_crossing() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = open(&path, storage);
        let query = Query::scan(L)
            .anti_join(Query::scan(R), 0, 0, TEXT_EQ)
            .filter_eq(1, Value::I64(7), INT_EQ)
            .project([0]);
        let mut watch = NativeQueryWatch529::new(session(&db), query.clone()).unwrap();
        commit(
            &db,
            949201,
            vec![(L, vec![row("a", 7), row("a", 8)], vec![])],
        );
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        same_rows(delta.inserted(), &[vec![Value::Text("a".into())]]);
        commit(
            &db,
            949202,
            vec![(R, vec![row("A", 1), row("a", 2)], vec![])],
        );
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        same_rows(delta.removed(), &[vec![Value::Text("a".into())]]);
        commit(&db, 949203, vec![(R, vec![], vec![row("A", 1)])]);
        assert!(watch.try_recv_exact_transition532().unwrap().is_none());
        commit(&db, 949204, vec![(R, vec![], vec![row("a", 2)])]);
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        same_rows(delta.inserted(), &[vec![Value::Text("a".into())]]);
        same_rows(
            db.snapshot().unwrap().execute(&query).unwrap().rows(),
            &[vec![Value::Text("a".into())]],
        );
        drop(watch);
        drop(db);
        cleanup(&path, storage);
    }
}

#[test]
fn transformed_join_differential_multi_step_with_outer_project_and_filter() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = open(&path, storage);
        let query = Query::scan(L)
            .join_eq(Query::scan(R), 0, 0, TEXT_EQ)
            .project([0, 1, 3])
            .filter_eq(1, Value::I64(7), INT_EQ)
            .project([0, 2]);
        let mut watch = NativeQueryWatch529::new(session(&db), query.clone()).unwrap();
        let mut observed = watch.initial().rows().to_vec();
        let mut left = Vec::<Vec<Value>>::new();
        let mut right = Vec::<Vec<Value>>::new();
        for step in 0..100_u128 {
            let relation = if step % 2 == 0 { L } else { R };
            let live = if relation == L { &mut left } else { &mut right };
            let (inserted, removed) = if step % 5 == 0 && !live.is_empty() {
                (vec![], vec![live.remove(0)])
            } else {
                let entry = row(
                    if step % 3 == 0 { "x" } else { "y" },
                    if relation == L {
                        if step % 4 == 0 { 8 } else { 7 }
                    } else {
                        step as i64
                    },
                );
                live.push(entry.clone());
                (vec![entry], vec![])
            };
            commit(&db, 949300 + step, vec![(relation, inserted, removed)]);
            if let Some(delta) = watch.try_recv().unwrap() {
                for removed in delta.removed() {
                    let pos = observed.iter().position(|x| x == removed).unwrap();
                    observed.remove(pos);
                }
                observed.extend(delta.inserted().iter().cloned());
            }
            same_rows(
                &observed,
                db.snapshot().unwrap().execute(&query).unwrap().rows(),
            );
        }
        drop(watch);
        drop(db);
        cleanup(&path, storage);
    }
}

#[test]
fn transformed_join_authorizes_both_sources_and_rechecks_revocation() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = open(&path, storage);
        let query = Query::scan(L)
            .join_eq(Query::scan(R), 0, 0, TEXT_EQ)
            .project([0, 2])
            .filter_eq(0, Value::Text("a".into()), TEXT_EQ);
        let unauthorized = Session::new(
            PrincipalId::new(949),
            PermissionSet::new()
                .with(Permission::ModelRead)
                .with(Permission::ReadRelation(L))
                .with(Permission::Watch),
        );
        assert!(NativeQueryWatch529::new(db.session(unauthorized), query.clone()).is_err());
        let granted = Session::new(
            PrincipalId::new(949),
            PermissionSet::new()
                .with(Permission::ModelRead)
                .with(Permission::ReadRelation(L))
                .with(Permission::ReadRelation(R))
                .with(Permission::Watch),
        );
        let mut watch = NativeQueryWatch529::new(db.session(granted.clone()), query).unwrap();
        commit(
            &db,
            9494001,
            vec![
                (L, vec![row("a", 7)], vec![]),
                (R, vec![row("A", 10)], vec![]),
            ],
        );
        granted.revoke().unwrap();
        assert!(watch.try_recv().is_err());
        drop(watch);
        drop(db);
        cleanup(&path, storage);
    }
}
