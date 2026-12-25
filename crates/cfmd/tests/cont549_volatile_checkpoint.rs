use cfmd::__private::TransactionId;
use cfmd::{CfmdEntity, CommitOutcome, ErrorKind, Id, Schema, SourceNativeDatabase466};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont549.volatile.checkpoint.item", authoritative)]
struct VolatileCheckpointItem549 {
    #[cfmd(id)]
    id: Id<VolatileCheckpointItem549>,
    name: String,
}

fn create_item(db: &SourceNativeDatabase466, id: u128, tx: u128) -> cfmd::IntentJournal {
    let mut intent = db
        .source_intent472()
        .unwrap()
        .with_idempotency_key(TransactionId::new(tx))
        .unwrap();
    intent
        .source_plan484()
        .unwrap()
        .create_flat481(VolatileCheckpointItem549 {
            id: Id::new(id),
            name: format!("item{id}"),
        })
        .unwrap();
    intent
}

#[test]
fn source_issued_volatile_checkpoint_preserves_retry_and_pinned_epochs() {
    let db = SourceNativeDatabase466::create_volatile(
        Schema::builder()
            .object::<VolatileCheckpointItem549>()
            .build()
            .unwrap(),
    )
    .unwrap();
    let pinned = db.snapshot().unwrap();
    let first = create_item(&db, 1, 549_001);
    let stale = create_item(&db, 2, 549_002);
    assert_eq!(
        db.commit(&first).unwrap(),
        CommitOutcome::Committed {
            revision: cfmd::RevisionId::new(2),
        }
    );
    assert_eq!(
        db.checkpoint_source_native466().unwrap(),
        cfmd::RevisionId::new(2)
    );
    assert_eq!(
        db.commit(&first).unwrap(),
        CommitOutcome::AlreadyCommitted {
            revision: cfmd::RevisionId::new(2),
        }
    );
    assert_eq!(
        db.commit(&stale).unwrap_err().kind(),
        ErrorKind::StaleRevision
    );
    let second = create_item(&db, 3, 549_003);
    assert_eq!(
        db.commit(&second).unwrap(),
        CommitOutcome::Committed {
            revision: cfmd::RevisionId::new(3),
        }
    );
    assert_eq!(
        db.checkpoint_source_native466().unwrap(),
        cfmd::RevisionId::new(3)
    );
    assert_eq!(
        db.commit(&first).unwrap(),
        CommitOutcome::AlreadyCommitted {
            revision: cfmd::RevisionId::new(2),
        }
    );
    let conflicting = create_item(&db, 4, 549_001);
    assert_eq!(
        db.commit(&conflicting).unwrap_err().kind(),
        ErrorKind::TransactionConflict
    );
    assert_eq!(pinned.revision().raw(), 1);
    assert_eq!(
        db.objects::<VolatileCheckpointItem549>()
            .unwrap()
            .all()
            .unwrap()
            .len(),
        2
    );
    assert!(db.is_memory());
}

#[test]
fn repeated_volatile_checkpoint_keeps_single_wal_and_live_owner() {
    let db = SourceNativeDatabase466::create_volatile(
        Schema::builder()
            .object::<VolatileCheckpointItem549>()
            .build()
            .unwrap(),
    )
    .unwrap();
    for _ in 0..3 {
        assert_eq!(
            db.checkpoint_source_native466().unwrap(),
            cfmd::RevisionId::new(1)
        );
    }
    let plan = create_item(&db, 10, 549_010);
    assert_eq!(
        db.commit(&plan).unwrap(),
        CommitOutcome::Committed {
            revision: cfmd::RevisionId::new(2),
        }
    );
    assert_eq!(
        db.checkpoint_source_native466().unwrap(),
        cfmd::RevisionId::new(2)
    );
    assert_eq!(
        db.commit(&plan).unwrap(),
        CommitOutcome::AlreadyCommitted {
            revision: cfmd::RevisionId::new(2),
        }
    );
    let next = create_item(&db, 11, 549_011);
    assert_eq!(
        db.commit(&next).unwrap(),
        CommitOutcome::Committed {
            revision: cfmd::RevisionId::new(3),
        }
    );
    assert_eq!(
        db.objects::<VolatileCheckpointItem549>()
            .unwrap()
            .all()
            .unwrap()
            .len(),
        2
    );
}
