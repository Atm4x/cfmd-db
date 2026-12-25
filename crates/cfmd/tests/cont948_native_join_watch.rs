use cfmd::__private::TransactionId;
use cfmd::dynamic::{
    EquivalenceId, PrimitiveEquivalence, Query, RelationId, RelationSchema, Type, Value,
};
use cfmd::{
    Database, ExactRelationMutation, NativeQueryWatch529, Permission, PermissionSet, PrincipalId,
    Session, Storage,
};
use std::sync::atomic::{AtomicU64, Ordering};

const L: RelationId = RelationId::new(94810);
const R: RelationId = RelationId::new(94820);
const TEXT_EQ: EquivalenceId = EquivalenceId::new(94830);
const INT_EQ: EquivalenceId = EquivalenceId::new(94840);

fn tmp() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont948-join-{}-{}",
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
        PrincipalId::new(948),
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
fn joined(a: (&str, i64), b: (&str, i64)) -> Vec<Value> {
    [row(a.0, a.1), row(b.0, b.1)].concat()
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
fn same_bag(actual: &[Vec<Value>], expected: &[Vec<Value>]) {
    let mut a = actual.iter().map(|r| format!("{r:?}")).collect::<Vec<_>>();
    let mut b = expected
        .iter()
        .map(|r| format!("{r:?}"))
        .collect::<Vec<_>>();
    a.sort();
    b.sort();
    assert_eq!(a, b);
}

#[test]
fn native_join_two_sources_multiplicity_and_reopen() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = tmp();
        let db = open(&path, storage);
        let query = Query::scan(L).join_eq(Query::scan(R), 0, 0, TEXT_EQ);
        commit(
            &db,
            948001,
            vec![
                (L, vec![row("Alpha", 1), row("alpha", 2)], vec![]),
                (R, vec![row("ALPHA", 3)], vec![]),
            ],
        );
        let mut watch = NativeQueryWatch529::new(session(&db), query.clone()).unwrap();
        same_bag(
            watch.initial().rows(),
            &[
                joined(("Alpha", 1), ("ALPHA", 3)),
                joined(("alpha", 2), ("ALPHA", 3)),
            ],
        );
        let readiness = watch.readiness933();
        let before = readiness.generation();
        commit(&db, 948002, vec![(R, vec![row("aLPHa", 4)], vec![])]);
        assert!(readiness.generation() > before);
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        same_bag(
            delta.inserted(),
            &[
                joined(("Alpha", 1), ("aLPHa", 4)),
                joined(("alpha", 2), ("aLPHa", 4)),
            ],
        );
        assert!(delta.removed().is_empty());
        commit(&db, 948003, vec![(L, vec![], vec![row("alpha", 2)])]);
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        same_bag(
            delta.removed(),
            &[
                joined(("alpha", 2), ("ALPHA", 3)),
                joined(("alpha", 2), ("aLPHa", 4)),
            ],
        );
        drop(watch);
        drop(db);
        let db = cfmd::native::builder(&path)
            .storage(storage)
            .open()
            .unwrap();
        let watch = NativeQueryWatch529::new(session(&db), query.clone()).unwrap();
        same_bag(
            watch.initial().rows(),
            db.snapshot().unwrap().execute(&query).unwrap().rows(),
        );
        drop(watch);
        drop(db);
        cleanup(&path, storage);
    }
}

#[test]
fn native_join_both_sides_same_transaction_and_cancelled_coalescing() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = tmp();
        let db = open(&path, storage);
        let query = Query::scan(L).join_eq(Query::scan(R), 0, 0, TEXT_EQ);
        let mut watch = NativeQueryWatch529::new(session(&db), query.clone()).unwrap();
        commit(
            &db,
            948101,
            vec![
                (L, vec![row("k", 1)], vec![]),
                (R, vec![row("K", 2)], vec![]),
            ],
        );
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        same_bag(delta.inserted(), &[joined(("k", 1), ("K", 2))]);
        commit(
            &db,
            948102,
            vec![
                (L, vec![row("key", 1)], vec![]),
                (R, vec![row("KEY", 2)], vec![]),
            ],
        );
        commit(
            &db,
            948103,
            vec![
                (L, vec![], vec![row("key", 1)]),
                (R, vec![], vec![row("KEY", 2)]),
            ],
        );
        assert!(watch.try_recv().unwrap().is_none());
        commit(
            &db,
            948104,
            vec![
                (L, vec![], vec![row("k", 1)]),
                (R, vec![], vec![row("K", 2)]),
            ],
        );
        let delta = watch.try_recv().unwrap().unwrap();
        same_bag(delta.removed(), &[joined(("k", 1), ("K", 2))]);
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
fn native_join_filtered_projected_sources_and_authorization() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = tmp();
        let db = open(&path, storage);
        let query = Query::scan(L)
            .filter_eq(1, Value::I64(7), INT_EQ)
            .project([0])
            .join_eq(Query::scan(R).project([0]), 0, 0, TEXT_EQ);
        let unauthorized = db.session(Session::new(
            PrincipalId::new(948),
            PermissionSet::new()
                .with(Permission::ModelRead)
                .with(Permission::ReadRelation(L))
                .with(Permission::Watch),
        ));
        assert!(NativeQueryWatch529::new(unauthorized, query.clone()).is_err());
        let authorized = Session::new(
            PrincipalId::new(948),
            PermissionSet::new()
                .with(Permission::ModelRead)
                .with(Permission::ReadRelation(L))
                .with(Permission::ReadRelation(R))
                .with(Permission::Watch),
        );
        let mut watch =
            NativeQueryWatch529::new(db.session(authorized.clone()), query.clone()).unwrap();
        commit(
            &db,
            948201,
            vec![
                (L, vec![row("x", 7), row("X", 8)], vec![]),
                (R, vec![row("X", 9)], vec![]),
            ],
        );
        let delta = watch.try_recv().unwrap().unwrap();
        same_bag(
            delta.inserted(),
            &[vec![Value::Text("x".into()), Value::Text("X".into())]],
        );
        authorized.revoke().unwrap();
        assert!(watch.try_recv().is_err());
        drop(watch);
        drop(db);
        cleanup(&path, storage);
    }
}

#[test]
fn native_join_deterministic_differential_100_changes() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = tmp();
        let db = open(&path, storage);
        let query = Query::scan(L).join_eq(Query::scan(R), 0, 0, TEXT_EQ);
        let mut watch = NativeQueryWatch529::new(session(&db), query.clone()).unwrap();
        let mut left = Vec::<Vec<Value>>::new();
        let mut right = Vec::<Vec<Value>>::new();
        let mut observed = Vec::<Vec<Value>>::new();
        for step in 0..100_u128 {
            let target = if step % 2 == 0 { L } else { R };
            let live = if target == L { &mut left } else { &mut right };
            let (ins, rem) = if step % 5 == 0 && !live.is_empty() {
                (vec![], vec![live.remove(0)])
            } else {
                let r = row(
                    if step % 3 == 0 {
                        "A"
                    } else if step % 3 == 1 {
                        "a"
                    } else {
                        "b"
                    },
                    step as i64,
                );
                live.push(r.clone());
                (vec![r], vec![])
            };
            commit(&db, 948300 + step, vec![(target, ins, rem)]);
            if let Some(delta) = watch.try_recv().unwrap() {
                for row in delta.removed() {
                    let index = observed.iter().position(|r| r == row).unwrap();
                    observed.remove(index);
                }
                observed.extend(delta.inserted().iter().cloned());
            }
            let expected = db.snapshot().unwrap().execute(&query).unwrap();
            same_bag(&observed, expected.rows());
        }
        drop(watch);
        drop(db);
        cleanup(&path, storage);
    }
}

#[test]
fn native_antijoin_right_membership_and_multiplicity() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = tmp();
        let db = open(&path, storage);
        let query = Query::scan(L).anti_join(Query::scan(R), 0, 0, TEXT_EQ);
        commit(
            &db,
            948401,
            vec![(L, vec![row("Alpha", 1), row("aLPHa", 2)], vec![])],
        );
        let mut watch = NativeQueryWatch529::new(session(&db), query.clone()).unwrap();
        same_bag(watch.initial().rows(), &[row("Alpha", 1), row("aLPHa", 2)]);
        commit(&db, 948402, vec![(R, vec![row("ALPHA", 3)], vec![])]);
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        same_bag(delta.removed(), &[row("Alpha", 1), row("aLPHa", 2)]);
        commit(&db, 948403, vec![(R, vec![row("alpha", 4)], vec![])]);
        assert!(watch.try_recv_exact_transition532().unwrap().is_none());
        commit(&db, 948404, vec![(R, vec![], vec![row("ALPHA", 3)])]);
        assert!(watch.try_recv_exact_transition532().unwrap().is_none());
        commit(&db, 948405, vec![(R, vec![], vec![row("alpha", 4)])]);
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        same_bag(delta.inserted(), &[row("Alpha", 1), row("aLPHa", 2)]);
        drop(watch);
        drop(db);
        cleanup(&path, storage);
    }
}

#[test]
fn native_antijoin_self_relation_and_simultaneous_changes() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = tmp();
        let db = open(&path, storage);
        let query = Query::scan(L).anti_join(Query::scan(L), 0, 0, TEXT_EQ);
        let mut watch = NativeQueryWatch529::new(session(&db), query.clone()).unwrap();
        commit(
            &db,
            948501,
            vec![(L, vec![row("x", 1), row("X", 2)], vec![])],
        );
        assert!(watch.try_recv_exact_transition532().unwrap().is_none());
        commit(&db, 948502, vec![(L, vec![], vec![row("x", 1)])]);
        assert!(watch.try_recv_exact_transition532().unwrap().is_none());
        commit(&db, 948503, vec![(L, vec![], vec![row("X", 2)])]);
        assert!(watch.try_recv_exact_transition532().unwrap().is_none());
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
fn native_antijoin_deterministic_differential_100_changes() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = tmp();
        let db = open(&path, storage);
        let query = Query::scan(L).anti_join(Query::scan(R), 0, 0, TEXT_EQ);
        let mut watch = NativeQueryWatch529::new(session(&db), query.clone()).unwrap();
        let mut left = Vec::<Vec<Value>>::new();
        let mut right = Vec::<Vec<Value>>::new();
        let mut observed = Vec::<Vec<Value>>::new();
        for step in 0..100_u128 {
            let target = if step % 2 == 0 { L } else { R };
            let live = if target == L { &mut left } else { &mut right };
            let (ins, rem) = if step % 5 == 0 && !live.is_empty() {
                (vec![], vec![live.remove(0)])
            } else {
                let r = row(
                    if step % 3 == 0 {
                        "A"
                    } else if step % 3 == 1 {
                        "a"
                    } else {
                        "b"
                    },
                    step as i64,
                );
                live.push(r.clone());
                (vec![r], vec![])
            };
            commit(&db, 948600 + step, vec![(target, ins, rem)]);
            if let Some(delta) = watch.try_recv().unwrap() {
                for row in delta.removed() {
                    let index = observed.iter().position(|r| r == row).unwrap();
                    observed.remove(index);
                }
                observed.extend(delta.inserted().iter().cloned());
            }
            same_bag(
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
fn native_inner_self_join_counts_cross_term_exactly_once() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = tmp();
        let db = open(&path, storage);
        let query = Query::scan(L).join_eq(Query::scan(L), 0, 0, TEXT_EQ);
        let mut watch = NativeQueryWatch529::new(session(&db), query.clone()).unwrap();
        commit(
            &db,
            948701,
            vec![(L, vec![row("same", 1), row("SAME", 2)], vec![])],
        );
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(delta.inserted().len(), 4);
        same_bag(
            delta.inserted(),
            db.snapshot().unwrap().execute(&query).unwrap().rows(),
        );
        commit(&db, 948702, vec![(L, vec![row("Same", 3)], vec![])]);
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(delta.inserted().len(), 5);
        commit(&db, 948703, vec![(L, vec![], vec![row("SAME", 2)])]);
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(delta.removed().len(), 5);
        assert_eq!(
            db.snapshot().unwrap().execute(&query).unwrap().rows().len(),
            4
        );
        drop(watch);
        drop(db);
        cleanup(&path, storage);
    }
}

#[test]
fn native_join_projection_retains_duplicate_physical_supports() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = tmp();
        let db = open(&path, storage);
        commit(
            &db,
            948801,
            vec![
                (L, vec![row("m", 1), row("m", 2)], vec![]),
                (R, vec![row("M", 3)], vec![]),
            ],
        );
        let query = Query::scan(L)
            .project([0])
            .join_eq(Query::scan(R).project([0]), 0, 0, TEXT_EQ);
        let mut watch = NativeQueryWatch529::new(session(&db), query.clone()).unwrap();
        assert_eq!(watch.initial().rows().len(), 2);
        commit(&db, 948802, vec![(L, vec![], vec![row("m", 1)])]);
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(delta.removed().len(), 1);
        assert_eq!(
            db.snapshot().unwrap().execute(&query).unwrap().rows().len(),
            1
        );
        drop(watch);
        drop(db);
        cleanup(&path, storage);
    }
}

#[test]
fn set_source_join_admits_injective_scans_only() {
    let path = tmp();
    let schema = cfmd::Schema::builder()
        .equivalence(TEXT_EQ, PrimitiveEquivalence::TextAsciiCaseInsensitive)
        .equivalence(INT_EQ, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::set(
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
    let db = Database::builder(&path)
        .storage(Storage::Directory)
        .schema(schema)
        .create()
        .unwrap();
    assert!(
        NativeQueryWatch529::new(
            session(&db),
            Query::scan(L).join_eq(Query::scan(R), 0, 0, TEXT_EQ)
        )
        .is_ok()
    );
    assert!(
        NativeQueryWatch529::new(
            session(&db),
            Query::scan(L).anti_join(Query::scan(R), 0, 0, TEXT_EQ)
        )
        .is_ok()
    );
    assert!(
        NativeQueryWatch529::new(
            session(&db),
            Query::scan(L)
                .project([0])
                .join_eq(Query::scan(R), 0, 0, TEXT_EQ)
        )
        .is_err()
    );
    drop(db);
    cleanup(&path, Storage::Directory);
}
