use cfmd::__private::TransactionId;
use cfmd::dynamic::{
    EquivalenceId, PrimitiveEquivalence, Query, RelationId, RelationSchema, Type, Value,
};
use cfmd::{
    Database, ExactRelationMutation, NativeQueryWatch529, Permission, PermissionSet, PrincipalId,
    Session, Storage,
};
use std::sync::atomic::{AtomicU64, Ordering};

const LEFT: RelationId = RelationId::new(94710);
const RIGHT: RelationId = RelationId::new(94720);
const EQ: EquivalenceId = EquivalenceId::new(94730);

fn temp() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont947-set-difference-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn open(path: &std::path::Path, storage: Storage) -> Database {
    let schema = cfmd::Schema::builder()
        .equivalence(EQ, PrimitiveEquivalence::TextAsciiCaseInsensitive)
        .relation(RelationSchema::set(LEFT, [Type::text()], [EQ]))
        .relation(RelationSchema::set(RIGHT, [Type::text()], [EQ]))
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
        PrincipalId::new(947),
        PermissionSet::new()
            .with(Permission::ModelRead)
            .with(Permission::ReadRelation(LEFT))
            .with(Permission::ReadRelation(RIGHT))
            .with(Permission::Watch),
    ))
}

fn row(text: &str) -> Vec<Value> {
    vec![Value::Text(text.into())]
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

#[test]
fn set_difference_two_relations_canonical_blocker_and_reopen() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = temp();
        let db = open(&path, storage);
        let query = Query::scan(LEFT).difference(Query::scan(RIGHT));
        commit(
            &db,
            947001,
            vec![
                (LEFT, vec![row("Alpha"), row("Beta")], vec![]),
                (RIGHT, vec![row("alpha")], vec![]),
            ],
        );
        let mut watch = NativeQueryWatch529::new(session(&db), query.clone()).unwrap();
        assert_eq!(watch.initial().rows(), &[row("Beta")]);
        let readiness = watch.readiness933();
        let generation = readiness.generation();
        commit(&db, 947002, vec![(RIGHT, vec![], vec![row("alpha")])]);
        assert!(readiness.generation() > generation);
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(delta.inserted(), &[row("Alpha")]);
        commit(&db, 947003, vec![(RIGHT, vec![row("beta")], vec![])]);
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(delta.removed(), &[row("Beta")]);
        commit(&db, 947004, vec![(LEFT, vec![], vec![row("Alpha")])]);
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(delta.removed(), &[row("Alpha")]);
        drop(watch);
        drop(db);
        let reopened = cfmd::native::builder(&path)
            .storage(storage)
            .open()
            .unwrap();
        let mut watch = NativeQueryWatch529::new(session(&reopened), query).unwrap();
        assert!(watch.initial().rows().is_empty());
        commit(&reopened, 947005, vec![(RIGHT, vec![], vec![row("beta")])]);
        let delta = watch.try_recv().unwrap().unwrap();
        assert_eq!(delta.inserted(), &[row("Beta")]);
        drop(watch);
        drop(reopened);
        cleanup(&path, storage);
    }
}

#[test]
fn set_difference_atomic_simultaneous_mutation_and_coalesced_cancellation() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = temp();
        let db = open(&path, storage);
        let query = Query::scan(LEFT).difference(Query::scan(RIGHT));
        let mut watch = NativeQueryWatch529::new(session(&db), query.clone()).unwrap();
        commit(
            &db,
            947101,
            vec![
                (LEFT, vec![row("gamma")], vec![]),
                (RIGHT, vec![row("GAMMA")], vec![]),
            ],
        );
        assert!(watch.try_recv_exact_transition532().unwrap().is_none());
        commit(&db, 947102, vec![(RIGHT, vec![], vec![row("GAMMA")])]);
        commit(&db, 947103, vec![(RIGHT, vec![row("GaMmA")], vec![])]);
        assert!(watch.try_recv().unwrap().is_none());
        assert_eq!(
            db.snapshot().unwrap().execute(&query).unwrap().rows().len(),
            0
        );
        drop(watch);
        drop(db);
        cleanup(&path, storage);
    }
}

#[test]
fn set_difference_rechecks_both_authorizations() {
    let path = temp();
    let db = open(&path, Storage::Directory);
    let query = Query::scan(LEFT).difference(Query::scan(RIGHT));
    let unauthorized = db.session(Session::new(
        PrincipalId::new(947),
        PermissionSet::new()
            .with(Permission::ModelRead)
            .with(Permission::ReadRelation(LEFT))
            .with(Permission::Watch),
    ));
    assert!(NativeQueryWatch529::new(unauthorized, query.clone()).is_err());
    let authorized = Session::new(
        PrincipalId::new(947),
        PermissionSet::new()
            .with(Permission::ModelRead)
            .with(Permission::ReadRelation(LEFT))
            .with(Permission::ReadRelation(RIGHT))
            .with(Permission::Watch),
    );
    let mut watch = NativeQueryWatch529::new(db.session(authorized.clone()), query).unwrap();
    authorized.revoke().unwrap();
    assert!(watch.try_recv().is_err());
    drop(watch);
    drop(db);
    cleanup(&path, Storage::Directory);
}

#[test]
fn set_union_two_relations_canonical_support_and_exact_transition() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = temp();
        let db = open(&path, storage);
        let query = Query::scan(LEFT).union(Query::scan(RIGHT));
        commit(
            &db,
            947201,
            vec![
                (LEFT, vec![row("Alpha")], vec![]),
                (RIGHT, vec![row("aLPHA")], vec![]),
            ],
        );
        let mut watch = NativeQueryWatch529::new(session(&db), query.clone()).unwrap();
        assert_eq!(watch.initial().rows().len(), 1);
        commit(&db, 947202, vec![(LEFT, vec![], vec![row("Alpha")])]);
        assert!(watch.try_recv_exact_transition532().unwrap().is_none());
        commit(&db, 947203, vec![(RIGHT, vec![], vec![row("aLPHA")])]);
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(delta.removed().len(), 1);
        assert!(delta.inserted().is_empty());
        commit(
            &db,
            947204,
            vec![
                (LEFT, vec![row("beta")], vec![]),
                (RIGHT, vec![row("BETA")], vec![]),
            ],
        );
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(delta.inserted().len(), 1);
        commit(
            &db,
            947205,
            vec![
                (RIGHT, vec![], vec![row("BETA")]),
                (LEFT, vec![], vec![row("beta")]),
            ],
        );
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
fn set_union_coalesced_replay_preserves_single_class() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = temp();
        let db = open(&path, storage);
        let query = Query::scan(LEFT).union(Query::scan(RIGHT));
        let mut watch = NativeQueryWatch529::new(session(&db), query.clone()).unwrap();
        commit(&db, 947301, vec![(LEFT, vec![row("ABC")], vec![])]);
        commit(&db, 947302, vec![(RIGHT, vec![row("abc")], vec![])]);
        commit(&db, 947303, vec![(LEFT, vec![], vec![row("ABC")])]);
        let delta = watch.try_recv().unwrap().unwrap();
        assert_eq!(delta.inserted().len(), 1);
        assert!(delta.removed().is_empty());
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
fn projected_set_watch_tracks_canonical_support_multiplicity() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = temp();
        let schema = cfmd::Schema::builder()
            .equivalence(EQ, PrimitiveEquivalence::I64Exact)
            .relation(RelationSchema::set(
                LEFT,
                [Type::i64(), Type::i64()],
                [EQ, EQ],
            ))
            .build()
            .unwrap();
        let db = Database::builder(&path)
            .storage(storage)
            .schema(schema)
            .create()
            .unwrap();
        let two = |a, b| vec![Value::I64(a), Value::I64(b)];
        let one = |a| vec![Value::I64(a)];
        commit(
            &db,
            947401,
            vec![(LEFT, vec![two(5, 1), two(5, 2), two(7, 3)], vec![])],
        );
        let query = Query::scan(LEFT).project([0]);
        let mut watch = NativeQueryWatch529::new(session(&db), query.clone()).unwrap();
        assert_eq!(watch.initial().rows().len(), 2);
        commit(&db, 947402, vec![(LEFT, vec![], vec![two(5, 1)])]);
        assert!(watch.try_recv_exact_transition532().unwrap().is_none());
        commit(&db, 947403, vec![(LEFT, vec![], vec![two(5, 2)])]);
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(delta.removed(), &[one(5)]);
        commit(
            &db,
            947404,
            vec![(LEFT, vec![two(5, 4), two(8, 1)], vec![])],
        );
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        let mut inserted = delta.inserted().to_vec();
        inserted.sort_by_key(|row| match row[0] {
            Value::I64(value) => value,
            _ => unreachable!(),
        });
        assert_eq!(inserted, vec![one(5), one(8)]);
        let current = db.snapshot().unwrap().execute(&query).unwrap();
        assert_eq!(current.rows().len(), 3);
        drop(watch);
        drop(db);
        let reopened = cfmd::native::builder(&path)
            .storage(storage)
            .open()
            .unwrap();
        let filter_query = Query::scan(LEFT)
            .filter_eq(1, Value::I64(4), EQ)
            .project([0]);
        let mut filtered =
            NativeQueryWatch529::new(session(&reopened), filter_query.clone()).unwrap();
        assert_eq!(filtered.initial().rows(), &[one(5)]);
        commit(&reopened, 947405, vec![(LEFT, vec![], vec![two(5, 4)])]);
        let delta = filtered.try_recv().unwrap().unwrap();
        assert_eq!(delta.removed(), &[one(5)]);
        drop(filtered);
        drop(reopened);
        cleanup(&path, storage);
    }
}

#[test]
fn row_local_distinct_of_filtered_projected_bag_uses_source_multiplicities() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = temp();
        let schema = cfmd::Schema::builder()
            .equivalence(EQ, PrimitiveEquivalence::I64Exact)
            .relation(RelationSchema::bag(
                LEFT,
                [Type::i64(), Type::i64()],
                [EQ, EQ],
            ))
            .build()
            .unwrap();
        let db = Database::builder(&path)
            .storage(storage)
            .schema(schema)
            .create()
            .unwrap();
        let two = |a, b| vec![Value::I64(a), Value::I64(b)];
        let one = |a| vec![Value::I64(a)];
        commit(
            &db,
            947501,
            vec![(LEFT, vec![two(5, 1), two(5, 1), two(5, 2)], vec![])],
        );
        let query = Query::scan(LEFT)
            .filter_eq(1, Value::I64(1), EQ)
            .project([0])
            .distinct([EQ]);
        let mut watch = NativeQueryWatch529::new(session(&db), query.clone()).unwrap();
        assert_eq!(watch.initial().rows(), &[one(5)]);
        commit(&db, 947502, vec![(LEFT, vec![], vec![two(5, 1)])]);
        assert!(watch.try_recv_exact_transition532().unwrap().is_none());
        commit(&db, 947503, vec![(LEFT, vec![], vec![two(5, 1)])]);
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(delta.removed(), &[one(5)]);
        commit(&db, 947504, vec![(LEFT, vec![two(7, 1)], vec![])]);
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(delta.inserted(), &[one(7)]);
        let fresh = db.snapshot().unwrap().execute(&query).unwrap();
        assert_eq!(fresh.rows(), &[one(7)]);
        drop(watch);
        drop(db);
        cleanup(&path, storage);
    }
}

#[test]
fn deterministic_set_binary_differential_against_native_executor() {
    use std::collections::BTreeSet;
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = temp();
        let db = open(&path, storage);
        let difference = Query::scan(LEFT).difference(Query::scan(RIGHT));
        let union = Query::scan(LEFT).union(Query::scan(RIGHT));
        let mut diff_watch = NativeQueryWatch529::new(session(&db), difference.clone()).unwrap();
        let mut union_watch = NativeQueryWatch529::new(session(&db), union.clone()).unwrap();
        let mut supports: [Vec<String>; 2] = [Vec::new(), Vec::new()];
        let mut observed_diff = BTreeSet::new();
        let mut observed_union = BTreeSet::new();
        let mut seed: u64 = 0x1234_5678_9abc_def0;
        for step in 0..120_u128 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let side = (seed & 1) as usize;
            let relation = if side == 0 { LEFT } else { RIGHT };
            let value = ((seed >> 11) % 9) as usize;
            let text = if (seed >> 19) & 1 == 0 {
                format!("NAME-{value}")
            } else {
                format!("name-{value}")
            };
            let existing = supports[side]
                .iter()
                .position(|source| source.eq_ignore_ascii_case(&text));
            let (inserted, removed) = if let Some(index) = existing {
                let old = supports[side].remove(index);
                (vec![], vec![row(&old)])
            } else {
                supports[side].push(text.clone());
                (vec![row(&text)], vec![])
            };
            commit(&db, 947600 + step, vec![(relation, inserted, removed)]);
            let deliver = |watch: &mut NativeQueryWatch529, observed: &mut BTreeSet<String>| {
                if let Some(event) = watch.try_recv_exact_transition532().unwrap() {
                    for entry in event.removed() {
                        let Value::Text(text) = &entry[0] else {
                            unreachable!()
                        };
                        assert!(observed.remove(&text.to_ascii_lowercase()));
                    }
                    for entry in event.inserted() {
                        let Value::Text(text) = &entry[0] else {
                            unreachable!()
                        };
                        assert!(observed.insert(text.to_ascii_lowercase()));
                    }
                }
            };
            deliver(&mut diff_watch, &mut observed_diff);
            deliver(&mut union_watch, &mut observed_union);
            let canonical = |query: &Query| {
                db.snapshot()
                    .unwrap()
                    .execute(query)
                    .unwrap()
                    .rows()
                    .iter()
                    .map(|entry| {
                        let Value::Text(text) = &entry[0] else {
                            unreachable!()
                        };
                        text.to_ascii_lowercase()
                    })
                    .collect::<BTreeSet<_>>()
            };
            assert_eq!(
                observed_diff,
                canonical(&difference),
                "set difference mismatch at step {step}"
            );
            assert_eq!(
                observed_union,
                canonical(&union),
                "set union mismatch at step {step}"
            );
        }
        drop(diff_watch);
        drop(union_watch);
        drop(db);
        cleanup(&path, storage);
    }
}

#[test]
fn set_union_same_relation_is_one_semantic_class() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = temp();
        let db = open(&path, storage);
        let query = Query::scan(LEFT).union(Query::scan(LEFT));
        let mut watch = NativeQueryWatch529::new(session(&db), query.clone()).unwrap();
        commit(&db, 947701, vec![(LEFT, vec![row("ABC")], vec![])]);
        let event = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(event.inserted().len(), 1);
        commit(&db, 947702, vec![(LEFT, vec![], vec![row("ABC")])]);
        let event = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(event.removed().len(), 1);
        drop(watch);
        drop(db);
        cleanup(&path, storage);
    }
}

#[test]
fn projected_set_difference_retains_multiple_left_supports() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = temp();
        let schema = cfmd::Schema::builder()
            .equivalence(EQ, PrimitiveEquivalence::I64Exact)
            .relation(RelationSchema::set(
                LEFT,
                [Type::i64(), Type::i64()],
                [EQ, EQ],
            ))
            .relation(RelationSchema::set(
                RIGHT,
                [Type::i64(), Type::i64()],
                [EQ, EQ],
            ))
            .build()
            .unwrap();
        let db = Database::builder(&path)
            .storage(storage)
            .schema(schema)
            .create()
            .unwrap();
        let pair = |a, b| vec![Value::I64(a), Value::I64(b)];
        let one = |a| vec![Value::I64(a)];
        commit(
            &db,
            947801,
            vec![
                (LEFT, vec![pair(5, 1), pair(5, 2)], vec![]),
                (RIGHT, vec![pair(5, 3)], vec![]),
            ],
        );
        let query = Query::scan(LEFT)
            .project([0])
            .difference(Query::scan(RIGHT).project([0]));
        let mut watch = NativeQueryWatch529::new(session(&db), query.clone()).unwrap();
        assert!(watch.initial().rows().is_empty());
        commit(&db, 947802, vec![(LEFT, vec![pair(7, 1)], vec![])]);
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(delta.inserted(), &[one(7)]);
        commit(&db, 947803, vec![(RIGHT, vec![], vec![pair(5, 3)])]);
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(delta.inserted(), &[one(5)]);
        commit(&db, 947804, vec![(LEFT, vec![], vec![pair(5, 1)])]);
        assert!(watch.try_recv_exact_transition532().unwrap().is_none());
        commit(&db, 947805, vec![(LEFT, vec![], vec![pair(5, 2)])]);
        let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(delta.removed(), &[one(5)]);
        assert_eq!(
            db.snapshot().unwrap().execute(&query).unwrap().rows(),
            &[one(7)]
        );
        drop(watch);
        drop(db);
        cleanup(&path, storage);
    }
}
