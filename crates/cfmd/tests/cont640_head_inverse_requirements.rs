use cfmd::__private::TransactionId;
use cfmd::dynamic::{EquivalenceId, PrimitiveEquivalence, RelationId, RelationSchema, Type, Value};
use cfmd::{CommitOutcome, ExactRelationMutation, Schema, Storage, native};
use std::sync::atomic::{AtomicU64, Ordering};

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont640-inverse-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn schema() -> (Schema, RelationId) {
    let relation = RelationId::new(640_101);
    let eq = EquivalenceId::new(640_102);
    (
        Schema::builder()
            .revisions(640, 1)
            .equivalence(eq, PrimitiveEquivalence::I64Exact)
            .relation(RelationSchema::bag(relation, [Type::i64()], [eq]))
            .build()
            .unwrap(),
        relation,
    )
}

#[test]
fn native_exact_head_inverse_requirements_survive_checkpoint_and_cold_reopen() {
    let dir = path();
    let _ = std::fs::remove_dir_all(&dir);
    let (schema, relation) = schema();
    let db: native::Database = native::builder(&dir)
        .storage(Storage::Directory)
        .schema(schema)
        .create()
        .unwrap();
    assert!(db.source_head_inverse_requirements640().unwrap().is_none());
    let stale = db.snapshot().unwrap();
    let epoch = db.source_epoch466().unwrap();
    let tx = TransactionId::new(640_103);
    assert!(matches!(
        db.commit_exact_source_native466(
            tx,
            &epoch,
            &[ExactRelationMutation {
                relation,
                inserted: vec![vec![Value::I64(5)], vec![Value::I64(5)]],
                removed: vec![],
            }]
        )
        .unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert!(stale.source_head_inverse_requirements640().is_err());
    let ready = db.source_head_inverse_requirements640().unwrap().unwrap();
    assert_eq!(ready.retire_count(), 2);
    assert_eq!(ready.reinstate_count(), 0);
    assert_eq!(ready.replace_count(), 0);
    assert!(ready.target_revision() > ready.source_revision());
    db.checkpoint_source_native466().unwrap();
    drop(stale);
    drop(db);
    let reopened: native::Database = native::builder(&dir)
        .storage(Storage::Directory)
        .open()
        .unwrap();
    assert_eq!(
        reopened.source_head_inverse_requirements640().unwrap(),
        Some(ready.clone())
    );
    let stale = reopened.snapshot().unwrap();
    let epoch = reopened.source_epoch466().unwrap();
    let tx = TransactionId::new(640_104);
    reopened
        .commit_exact_source_native466(
            tx,
            &epoch,
            &[ExactRelationMutation {
                relation,
                inserted: vec![vec![Value::I64(9)]],
                removed: vec![],
            }],
        )
        .unwrap();
    assert!(stale.source_head_inverse_requirements640().is_err());
    let new_head = reopened
        .source_head_inverse_requirements640()
        .unwrap()
        .unwrap();
    assert_ne!(ready.effect_id(), new_head.effect_id());
    assert_eq!(new_head.retire_count(), 1);
    drop(stale);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn native_head_inverse_requires_retired_occurrence_for_delete() {
    let dir = path();
    let _ = std::fs::remove_dir_all(&dir);
    let (schema, relation) = schema();
    let db: native::Database = native::builder(&dir)
        .storage(Storage::Directory)
        .schema(schema)
        .create()
        .unwrap();
    let epoch = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(640_120),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(11)]],
            removed: vec![],
        }],
    )
    .unwrap();
    let epoch = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(640_121),
        &epoch,
        &[ExactRelationMutation {
            relation,
            inserted: vec![],
            removed: vec![vec![Value::I64(11)]],
        }],
    )
    .unwrap();
    let head = db.source_head_inverse_requirements640().unwrap().unwrap();
    assert_eq!(head.retire_count(), 0);
    assert_eq!(head.reinstate_count(), 1);
    assert_eq!(head.replace_count(), 0);
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}

#[derive(Clone, Debug, PartialEq, Eq, cfmd::CfmdEntity)]
#[cfmd(key = "cont640.inverse.nonrelation.item", authoritative)]
struct Item640 {
    #[cfmd(id)]
    id: cfmd::Id<Item640>,
    value: i64,
}

#[derive(cfmd::CfmdSchema)]
struct Model640 {
    items: cfmd::EntitySet<Item640>,
}

#[test]
fn native_inverse_rejects_nonrelation_model_delta_without_implicit_fallback() {
    use cfmd::CfmdSchema;
    let dir = path();
    let _ = std::fs::remove_dir_all(&dir);
    let db: native::Database = native::builder(&dir)
        .storage(Storage::Directory)
        .schema(Model640::definition().unwrap())
        .create()
        .unwrap();
    let scope = db
        .context::<Model640>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(640_140))
        .unwrap();
    scope
        .add_in(
            |model| &model.items,
            Item640 {
                id: cfmd::Id::new(1),
                value: 15,
            },
        )
        .unwrap();
    assert!(matches!(
        scope.commit().unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert!(
        db.source_head_inverse_requirements640().is_err(),
        "a model-state mutation must not be silently downgraded to relation-only inverse"
    );
    drop(scope);
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}
