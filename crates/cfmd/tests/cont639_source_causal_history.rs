use cfmd::__private::TransactionId;
use cfmd::dynamic::{EquivalenceId, PrimitiveEquivalence, RelationId, RelationSchema, Type, Value};
use cfmd::{CommitOutcome, ExactRelationMutation, Schema, Storage, native};
use std::sync::atomic::{AtomicU64, Ordering};

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont639-history-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

#[test]
fn native_causal_receipts_survive_checkpoint_reopen_without_revision_materialization() {
    let dir = path();
    let _ = std::fs::remove_dir_all(&dir);
    let relation = RelationId::new(639_001);
    let eq = EquivalenceId::new(639_002);
    let schema = Schema::builder()
        .revisions(639, 1)
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(relation, [Type::i64()], [eq]))
        .build()
        .unwrap();
    let db: native::Database = native::builder(&dir)
        .storage(Storage::Directory)
        .schema(schema)
        .create()
        .unwrap();
    let genesis = db.causal_history639().unwrap();
    assert_eq!(genesis.revision(), db.snapshot().unwrap().revision());
    let stale = db.snapshot().unwrap();
    let first_epoch = db.source_epoch466().unwrap();
    let first = [ExactRelationMutation {
        relation,
        inserted: vec![vec![Value::I64(6)], vec![Value::I64(6)]],
        removed: vec![],
    }];
    let first_tx = TransactionId::new(639_003);
    assert!(matches!(
        db.commit_exact_source_native466(first_tx, &first_epoch, &first)
            .unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert!(
        stale.causal_history639().is_err(),
        "stale formation must not become current history"
    );
    let current = db.snapshot().unwrap();
    let initial = current.causal_history639().unwrap();
    assert_eq!(initial.revision(), current.revision());
    let event = initial
        .entries()
        .iter()
        .find(|event| event.transaction() == first_tx)
        .expect("first native commit must have one durable causal identity");
    assert!(event.target_revision() > event.source_revision());
    assert!(
        initial
            .entries()
            .iter()
            .all(|entry| entry.prerequisites().iter().all(|parent| initial
                .entries()
                .iter()
                .any(|other| other.effect_id() == *parent)))
    );
    db.checkpoint_source_native466().unwrap();
    drop(current);
    drop(stale);
    drop(db);
    let reopened: native::Database = native::builder(&dir)
        .storage(Storage::Directory)
        .open()
        .unwrap();
    let recovered = reopened.causal_history639().unwrap();
    assert_eq!(
        initial, recovered,
        "checkpoint/reopen must preserve exact causal receipt graph"
    );
    let pinned = reopened.snapshot().unwrap();
    let next_epoch = reopened.source_epoch466().unwrap();
    let second = [ExactRelationMutation {
        relation,
        inserted: vec![vec![Value::I64(9)]],
        removed: vec![],
    }];
    let second_tx = TransactionId::new(639_004);
    reopened
        .commit_exact_source_native466(second_tx, &next_epoch, &second)
        .unwrap();
    assert!(
        pinned.causal_history639().is_err(),
        "an advanced head must reject stale root"
    );
    let advanced = reopened.causal_history639().unwrap();
    assert!(
        advanced
            .entries()
            .iter()
            .any(|entry| entry.transaction() == first_tx)
    );
    assert!(
        advanced
            .entries()
            .iter()
            .any(|entry| entry.transaction() == second_tx)
    );
    drop(reopened);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[derive(Clone, Debug, PartialEq, Eq, cfmd::CfmdEntity)]
#[cfmd(key = "cont639.typed.causal.item", authoritative)]
struct Item639 {
    #[cfmd(id)]
    id: cfmd::Id<Item639>,
    value: i64,
}

#[derive(cfmd::CfmdSchema)]
struct Model639 {
    items: cfmd::EntitySet<Item639>,
}

#[test]
fn native_typed_context_history_stays_bound_to_formation_root() {
    use cfmd::CfmdSchema;
    let dir = path();
    let db: native::Database = native::builder(&dir)
        .storage(Storage::Directory)
        .schema(Model639::definition().unwrap())
        .create()
        .unwrap();
    let old = db.context::<Model639>().unwrap();
    assert_eq!(
        old.causal_history639().unwrap().revision(),
        old.formation_revision()
    );
    let next = db
        .context::<Model639>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(639_020))
        .unwrap();
    next.add_in(
        |model| &model.items,
        Item639 {
            id: cfmd::Id::new(1),
            value: 5,
        },
    )
    .unwrap();
    assert!(matches!(
        next.commit().unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert!(old.causal_history639().is_err());
    assert!(next.causal_history639().is_err());
    let current = db.context::<Model639>().unwrap();
    let history = current.causal_history639().unwrap();
    assert_eq!(history.revision(), current.formation_revision());
    assert!(
        history
            .entries()
            .iter()
            .any(|entry| entry.transaction() == TransactionId::new(639_020))
    );
    drop(current);
    drop(next);
    drop(old);
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}
