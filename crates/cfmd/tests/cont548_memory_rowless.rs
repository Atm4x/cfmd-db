use cfmd::__private::TransactionId;
use cfmd::{CfmdEntity, CommitOutcome, ErrorKind, Id, Schema, SourceNativeDatabase466};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont548.volatile.item", authoritative)]
struct VolatileItem548 {
    #[cfmd(id)]
    id: Id<VolatileItem548>,
    name: String,
}

#[test]
fn volatile_rowless_issues_one_physical_owner_and_exact_retry() {
    let schema = Schema::builder()
        .object::<VolatileItem548>()
        .build()
        .unwrap();
    let db: SourceNativeDatabase466 = SourceNativeDatabase466::create_volatile(schema).unwrap();
    assert!(db.is_memory());
    assert_eq!(db.snapshot().unwrap().revision().raw(), 1);
    let initial = db.snapshot().unwrap();
    let mut journal = db
        .source_intent472()
        .unwrap()
        .with_idempotency_key(TransactionId::new(548_001))
        .unwrap();
    journal
        .source_plan484()
        .unwrap()
        .create_flat481(VolatileItem548 {
            id: Id::new(1),
            name: "original".into(),
        })
        .unwrap();
    let mut conflict = db
        .source_intent472()
        .unwrap()
        .with_idempotency_key(TransactionId::new(548_001))
        .unwrap();
    conflict
        .source_plan484()
        .unwrap()
        .create_flat481(VolatileItem548 {
            id: Id::new(2),
            name: "different".into(),
        })
        .unwrap();
    let mut stale = db
        .source_intent472()
        .unwrap()
        .with_idempotency_key(TransactionId::new(548_002))
        .unwrap();
    stale
        .source_plan484()
        .unwrap()
        .create_flat481(VolatileItem548 {
            id: Id::new(3),
            name: "stale".into(),
        })
        .unwrap();
    assert_eq!(
        db.commit(&journal).unwrap(),
        CommitOutcome::Committed {
            revision: cfmd::RevisionId::new(2)
        }
    );
    assert_eq!(
        db.commit(&journal).unwrap(),
        CommitOutcome::AlreadyCommitted {
            revision: cfmd::RevisionId::new(2)
        }
    );
    assert_eq!(
        db.commit(&conflict).unwrap_err().kind(),
        ErrorKind::TransactionConflict
    );
    assert_eq!(
        db.commit(&stale).unwrap_err().kind(),
        ErrorKind::StaleRevision
    );
    assert_eq!(initial.revision().raw(), 1);
    assert_eq!(
        db.objects::<VolatileItem548>()
            .unwrap()
            .get(Id::new(1))
            .unwrap()
            .unwrap()
            .value()
            .name,
        "original"
    );
    assert!(db.is_memory());
}

#[test]
fn volatile_rowless_followup_stays_on_one_authority() {
    let db = SourceNativeDatabase466::create_volatile(
        Schema::builder()
            .object::<VolatileItem548>()
            .build()
            .unwrap(),
    )
    .unwrap();
    let mut create = db
        .source_intent472()
        .unwrap()
        .with_idempotency_key(TransactionId::new(548_101))
        .unwrap();
    create
        .source_plan484()
        .unwrap()
        .create_flat481(VolatileItem548 {
            id: Id::new(10),
            name: "before".into(),
        })
        .unwrap();
    db.commit(&create).unwrap();
    assert_eq!(
        db.commit(&create).unwrap(),
        CommitOutcome::AlreadyCommitted {
            revision: cfmd::RevisionId::new(2)
        }
    );
    let mut next = db
        .source_intent472()
        .unwrap()
        .with_idempotency_key(TransactionId::new(548_102))
        .unwrap();
    next.source_plan484()
        .unwrap()
        .create_flat481(VolatileItem548 {
            id: Id::new(11),
            name: "after".into(),
        })
        .unwrap();
    assert_eq!(
        db.commit(&next).unwrap(),
        CommitOutcome::Committed {
            revision: cfmd::RevisionId::new(3)
        }
    );
    assert_eq!(
        db.objects::<VolatileItem548>()
            .unwrap()
            .all()
            .unwrap()
            .len(),
        2
    );
    assert!(db.is_memory());
}
