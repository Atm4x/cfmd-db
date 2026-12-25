use cfmd::__private::TransactionId;
use cfmd::dynamic::{
    EquivalenceId, PrimitiveEquivalence, Query, RelationId, RelationSchema, Type, Value,
};
use cfmd::{
    CfmdEntity, CfmdSchema, EntitySet, ExactRelationMutation, Id, NativeQueryWatch529, Permission,
    PermissionSet, PrincipalId, Session, Storage,
};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont932.watch.object", authoritative)]
struct Record932 {
    #[cfmd(id)]
    id: Id<Record932>,
    text: String,
}

#[derive(CfmdSchema)]
struct Model932 {
    records: EntitySet<Record932>,
}

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-watch-cont932-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn watch(db: &cfmd::Database, relation: RelationId) -> NativeQueryWatch529 {
    let session = Session::new(
        PrincipalId::new(932),
        PermissionSet::new()
            .with(Permission::Read)
            .with(Permission::ModelRead)
            .with(Permission::ReadRelation(relation))
            .with(Permission::Watch),
    );
    NativeQueryWatch529::new(db.session(session), Query::scan(relation)).unwrap()
}

#[test]
fn exact_transition_native_watch_keeps_one_original_revision_per_delivery() {
    let path = path();
    let relation = RelationId::new(932_100);
    let eq = EquivalenceId::new(932_101);
    let schema = cfmd::Schema::builder()
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(relation, [Type::i64()], [eq]))
        .build()
        .unwrap();
    let db = cfmd::Database::builder(&path)
        .storage(Storage::Directory)
        .schema(schema)
        .create()
        .unwrap();
    let mut each = watch(&db, relation);
    let mut coalesced = watch(&db, relation);
    for value in [7, 8, 9] {
        let epoch = db.source_epoch466().unwrap();
        db.commit_exact_source_native466(
            TransactionId::new(932_200 + value as u128),
            &epoch,
            &[ExactRelationMutation {
                relation,
                inserted: vec![vec![Value::I64(value)]],
                removed: vec![],
            }],
        )
        .unwrap();
    }
    for value in [7, 8, 9] {
        let event = each.try_recv_exact_transition532().unwrap().unwrap();
        assert_eq!(event.inserted(), &[vec![Value::I64(value)]]);
        assert!(event.removed().is_empty());
        assert_eq!(
            event.target_revision().raw(),
            event.source_revision().raw() + 1
        );
    }
    assert!(each.try_recv_exact_transition532().unwrap().is_none());
    let merged = coalesced.try_recv().unwrap().unwrap();
    assert_eq!(
        merged.inserted(),
        &[
            vec![Value::I64(7)],
            vec![Value::I64(8)],
            vec![Value::I64(9)]
        ]
    );
    assert!(coalesced.try_recv().unwrap().is_none());
    drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn native_object_watch_accepts_certified_mixed_birth_and_scalar_replacement() {
    let path = path();
    let db = cfmd::Database::builder(&path)
        .storage(Storage::Directory)
        .schema(Model932::definition().unwrap())
        .create()
        .unwrap();
    let mut watch = watch(&db, <Record932 as cfmd::Object>::relation_id());
    let born = db
        .context::<Model932>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(932_400))
        .unwrap();
    born.add(Record932 {
        id: Id::new(1),
        text: "old".into(),
    })
    .unwrap();
    born.commit().unwrap();
    let edit = db
        .context::<Model932>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(932_401))
        .unwrap();
    edit.set(
        Id::<Record932>::new(1),
        |record| record.text(),
        "new".to_owned(),
    )
    .unwrap();
    edit.commit().unwrap();
    let birth = watch.try_recv_exact_transition532().unwrap().unwrap();
    assert_eq!(birth.inserted().len(), 1);
    assert_eq!(birth.removed().len(), 0);
    let update = watch.try_recv_exact_transition532().unwrap().unwrap();
    assert_eq!(update.inserted().len(), 1);
    assert_eq!(update.removed().len(), 1);
    assert_eq!(update.source_revision(), birth.target_revision());
    drop(watch);
    drop(edit);
    drop(born);
    drop(db);
    std::fs::remove_dir_all(path).unwrap();
}
