use cfmd::__private::TransactionId;
use cfmd::dynamic::{
    EquivalenceId, PrimitiveEquivalence, Query, RelationId, RelationSchema, Type, Value,
};
use cfmd::{
    Database, ExactRelationMutation, NativeQueryWatch529, Permission, PermissionSet, PrincipalId,
    Session, Storage,
};
use std::sync::atomic::{AtomicU64, Ordering};

const REL: RelationId = RelationId::new(945_91);
const I64EQ: EquivalenceId = EquivalenceId::new(945_92);
const F64EQ: EquivalenceId = EquivalenceId::new(945_93);
fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont945-sum-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}
fn create(path: &std::path::Path, storage: Storage) -> Database {
    let schema = cfmd::Schema::builder()
        .equivalence(I64EQ, PrimitiveEquivalence::I64Exact)
        .equivalence(F64EQ, PrimitiveEquivalence::F64Bitwise)
        .relation(RelationSchema::bag(
            REL,
            [Type::i64(), Type::f64()],
            [I64EQ, F64EQ],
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
        PrincipalId::new(945),
        PermissionSet::new()
            .with(Permission::ModelRead)
            .with(Permission::ReadRelation(REL))
            .with(Permission::Watch),
    ))
}
fn row(id: i64, value: f64) -> Vec<Value> {
    vec![Value::I64(id), Value::F64Bits(value.to_bits())]
}
fn commit(db: &Database, tx: u128, inserted: Vec<Vec<Value>>, removed: Vec<Vec<Value>>) {
    let epoch = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(tx),
        &epoch,
        &[ExactRelationMutation {
            relation: REL,
            inserted,
            removed,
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
fn query() -> Query {
    Query::scan(REL).group_exact_f64_sum([0], [I64EQ], 1, F64EQ)
}
fn sort_rows(mut rows: Vec<Vec<Value>>) -> Vec<Vec<Value>> {
    rows.sort_by_key(|row| match &row[0] {
        Value::I64(value) => *value,
        _ => unreachable!(),
    });
    rows
}

#[test]
fn exact_sum_group_matches_native_query_across_changes_and_reopen() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = create(&path, storage);
        let mut watch = NativeQueryWatch529::new(session(&db), query()).unwrap();
        commit(
            &db,
            945_901,
            vec![row(1, 0.1), row(1, 0.2), row(2, -0.25)],
            vec![],
        );
        let expected = db.snapshot().unwrap().execute(&query()).unwrap();
        let event = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(
            sort_rows(event.inserted().to_vec()),
            sort_rows(expected.rows().to_vec())
        );
        commit(&db, 945_902, vec![], vec![row(1, 0.2)]);
        let event = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(event.inserted(), &[row(1, 0.1)]);
        assert_eq!(event.removed().len(), 1);
        commit(&db, 945_903, vec![row(1, -0.1)], vec![]);
        let event = watch.try_recv_exact_transition532().unwrap().unwrap();
        let current = db.snapshot().unwrap().execute(&query()).unwrap();
        let at_one = current
            .rows()
            .iter()
            .find(|row| row[0] == Value::I64(1))
            .unwrap();
        assert_eq!(event.inserted(), &[at_one.clone()]);
        commit(&db, 945_904, vec![], vec![row(1, -0.1), row(1, 0.1)]);
        let event = watch.try_recv_exact_transition532().unwrap().unwrap();
        assert!(event.inserted().is_empty());
        assert_eq!(event.removed().len(), 1);
        drop(watch);
        drop(db);
        let reopened = cfmd::native::builder(&path)
            .storage(storage)
            .open()
            .unwrap();
        let mut restarted = NativeQueryWatch529::new(session(&reopened), query()).unwrap();
        assert_eq!(restarted.initial().rows(), &[row(2, -0.25)]);
        commit(&reopened, 945_905, vec![row(2, 0.25)], vec![]);
        let event = restarted.try_recv().unwrap().unwrap();
        let expected = reopened.snapshot().unwrap().execute(&query()).unwrap();
        assert_eq!(event.inserted(), expected.rows());
        drop(restarted);
        drop(reopened);
        cleanup(&path, storage);
    }
}

#[test]
fn global_exact_sum_retains_zero_row() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = create(&path, storage);
        let query = Query::scan(REL).group_exact_f64_sum([], [], 1, F64EQ);
        let mut watch = NativeQueryWatch529::new(session(&db), query.clone()).unwrap();
        let initial = db
            .snapshot()
            .unwrap()
            .execute(&query)
            .unwrap()
            .rows()
            .to_vec();
        assert_eq!(watch.initial().rows(), initial);
        commit(&db, 945_906, vec![row(1, 0.5), row(2, 0.25)], vec![]);
        let event = watch.try_recv_exact_transition532().unwrap().unwrap();
        let expected = db.snapshot().unwrap().execute(&query).unwrap();
        assert_eq!(event.inserted(), expected.rows());
        commit(&db, 945_907, vec![], vec![row(1, 0.5), row(2, 0.25)]);
        let event = watch.try_recv().unwrap().unwrap();
        assert_eq!(event.inserted(), initial);
        drop(watch);
        drop(db);
        cleanup(&path, storage);
    }
}

#[test]
fn exact_sum_differential_80_causal_transitions_per_backend() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = create(&path, storage);
        let q = query();
        let mut watch = NativeQueryWatch529::new(session(&db), q.clone()).unwrap();
        let mut observed = Vec::<Vec<Value>>::new();
        let mut source = Vec::<(i64, f64)>::new();
        let mut seed = 0x6a09e667f3bcc909u64;
        for step in 0..80u128 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let group_id = ((seed >> 11) % 5) as i64;
            let value = [0.25, -0.5, 0.75, 1.25, -1.0][((seed >> 18) % 5) as usize];
            let (inserted, removed) = if (seed >> 25) & 3 == 0 && !source.is_empty() {
                let index = ((seed >> 30) as usize) % source.len();
                let (key, value) = source.remove(index);
                (Vec::new(), vec![row(key, value)])
            } else {
                source.push((group_id, value));
                (vec![row(group_id, value)], Vec::new())
            };
            commit(&db, 945_1000 + step, inserted, removed);
            if let Some(event) = watch.try_recv_exact_transition532().unwrap() {
                for removed in event.removed() {
                    let index = observed
                        .iter()
                        .position(|row| row == removed)
                        .expect("sum removed absent group result");
                    observed.remove(index);
                }
                observed.extend(event.inserted().iter().cloned());
            }
            let expected = db.snapshot().unwrap().execute(&q).unwrap().rows().to_vec();
            assert_eq!(
                sort_rows(observed.clone()),
                sort_rows(expected),
                "exact sum diverged at step {step} on {storage:?}"
            );
        }
        drop(watch);
        drop(db);
        cleanup(&path, storage);
    }
}
