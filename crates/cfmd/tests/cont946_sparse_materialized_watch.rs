use cfmd::__private::TransactionId;
use cfmd::dynamic::{
    EquivalenceId, PrimitiveEquivalence, Query, RelationId, RelationSchema, Type, Value,
};
use cfmd::{
    Database, ExactRelationMutation, NativeQueryWatch529, Permission, PermissionSet, PrincipalId,
    Session, Storage,
};
use std::sync::atomic::{AtomicU64, Ordering};

const LEFT: RelationId = RelationId::new(946_10);
const RIGHT: RelationId = RelationId::new(946_11);
const EQ: EquivalenceId = EquivalenceId::new(946_12);

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont946-sparse-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn observe(db: &Database, query: Query) -> NativeQueryWatch529 {
    NativeQueryWatch529::new(
        db.session(Session::new(
            PrincipalId::new(946),
            PermissionSet::new()
                .with(Permission::ModelRead)
                .with(Permission::ReadRelation(LEFT))
                .with(Permission::ReadRelation(RIGHT))
                .with(Permission::Watch),
        )),
        query,
    )
    .unwrap()
}

fn row(value: i64) -> Vec<Value> {
    vec![Value::I64(value)]
}
fn group(value: i64, count: i64) -> Vec<Value> {
    vec![Value::I64(value), Value::I64(count)]
}

fn commit(db: &Database, tx: u128, mutations: Vec<ExactRelationMutation>) {
    db.commit_exact_source_native466(
        TransactionId::new(tx),
        &db.source_epoch466().unwrap(),
        &mutations,
    )
    .unwrap();
}

#[test]
fn high_cardinality_sparse_difference_and_group_observations_remain_native() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let schema = cfmd::Schema::builder()
            .equivalence(EQ, PrimitiveEquivalence::I64Exact)
            .relation(RelationSchema::bag(LEFT, [Type::i64()], [EQ]))
            .relation(RelationSchema::bag(RIGHT, [Type::i64()], [EQ]))
            .build()
            .unwrap();
        let db = Database::builder(&path)
            .storage(storage)
            .schema(schema)
            .create()
            .unwrap();
        commit(
            &db,
            946_100,
            vec![
                ExactRelationMutation {
                    relation: LEFT,
                    inserted: (0..1500).map(row).collect(),
                    removed: vec![],
                },
                ExactRelationMutation {
                    relation: RIGHT,
                    inserted: (0..750).map(row).collect(),
                    removed: vec![],
                },
            ],
        );
        let difference = Query::scan(LEFT).difference(Query::scan(RIGHT));
        let aggregate = Query::scan(LEFT).group_count([0], [EQ], EQ);
        let mut difference_watch = observe(&db, difference.clone());
        let mut group_watch = observe(&db, aggregate.clone());
        assert_eq!(difference_watch.initial().rows().len(), 750);
        assert_eq!(group_watch.initial().rows().len(), 1500);
        commit(
            &db,
            946_101,
            vec![
                ExactRelationMutation {
                    relation: LEFT,
                    inserted: vec![row(1499)],
                    removed: vec![],
                },
                ExactRelationMutation {
                    relation: RIGHT,
                    inserted: vec![row(1499)],
                    removed: vec![],
                },
            ],
        );
        assert!(
            difference_watch
                .try_recv_exact_transition532()
                .unwrap()
                .is_none()
        );
        let group_event = group_watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(group_event.removed(), &[group(1499, 1)]);
        assert_eq!(group_event.inserted(), &[group(1499, 2)]);
        commit(
            &db,
            946_102,
            vec![ExactRelationMutation {
                relation: RIGHT,
                inserted: vec![],
                removed: vec![row(1499)],
            }],
        );
        let delta = difference_watch
            .try_recv_exact_transition532()
            .unwrap()
            .unwrap();
        assert_eq!(delta.inserted(), &[row(1499)]);
        assert!(delta.removed().is_empty());
        assert!(
            group_watch
                .try_recv_exact_transition532()
                .unwrap()
                .is_none()
        );
        commit(
            &db,
            946_103,
            vec![ExactRelationMutation {
                relation: LEFT,
                inserted: vec![],
                removed: vec![row(1499)],
            }],
        );
        let delta = difference_watch
            .try_recv_exact_transition532()
            .unwrap()
            .unwrap();
        assert_eq!(delta.removed(), &[row(1499)]);
        let delta = group_watch.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(delta.removed(), &[group(1499, 2)]);
        assert_eq!(delta.inserted(), &[group(1499, 1)]);
        let fresh_difference = db.snapshot().unwrap().execute(&difference).unwrap();
        let fresh_group = db.snapshot().unwrap().execute(&aggregate).unwrap();
        assert_eq!(fresh_difference.rows().len(), 750);
        assert_eq!(fresh_group.rows().len(), 1500);
        drop(group_watch);
        drop(difference_watch);
        drop(db);
        match storage {
            Storage::Directory => std::fs::remove_dir_all(path).unwrap(),
            Storage::SingleFile => std::fs::remove_file(path).unwrap(),
            _ => unreachable!(),
        }
    }
}
