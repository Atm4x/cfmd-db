use cfmd::__private::TransactionId;
use cfmd::{
    CfmdEntity, CfmdSchema, CommitOutcome, EntitySet, ErrorKind, Id, SourceNativeDatabase466,
    Storage,
};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Debug, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont536.stable.owner", authoritative)]
struct Owner536 {
    #[cfmd(id)]
    id: Id<Owner536>,
    value: i64,
}

#[derive(CfmdSchema)]
struct Model536 {
    owners: EntitySet<Owner536>,
}

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let path = std::env::temp_dir().join(format!(
        "cfmd-cont536-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&path);
    path
}

fn create() -> (std::path::PathBuf, SourceNativeDatabase466) {
    let path = path();
    let db = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .create_authoritative::<Model536>()
        .unwrap();
    let mut seed = db.plan().unwrap();
    seed.create_flat481(Owner536 {
        id: Id::new(1),
        value: 10,
    })
    .unwrap();
    seed.create_flat481(Owner536 {
        id: Id::new(2),
        value: 20,
    })
    .unwrap();
    assert!(matches!(
        db.commit_plan(&seed, TransactionId::new(536_001)).unwrap(),
        CommitOutcome::Committed { .. }
    ));
    (path, db)
}

#[test]
fn disjoint_source_classes_reissue_at_head_without_double_wal() {
    let (path, db) = create();
    let mut first = db.plan().unwrap();
    let mut second = db.plan().unwrap();
    first
        .set_scalar::<Owner536, i64, _, _>(Id::new(1), |p| p.value(), 11)
        .unwrap();
    second
        .set_scalar::<Owner536, i64, _, _>(Id::new(2), |p| p.value(), 21)
        .unwrap();
    let source_revision = db.snapshot().unwrap().revision().raw();
    let a = db.commit_plan(&first, TransactionId::new(536_002)).unwrap();
    let b = db
        .commit_plan(&second, TransactionId::new(536_003))
        .unwrap();
    assert!(
        matches!(a, CommitOutcome::Committed { revision } if revision.raw() == source_revision + 1)
    );
    assert!(
        matches!(b, CommitOutcome::Committed { revision } if revision.raw() == source_revision + 2)
    );
    assert!(
        matches!(db.commit_plan(&second, TransactionId::new(536_003)).unwrap(),
        CommitOutcome::AlreadyCommitted { revision } if revision.raw() == source_revision + 2)
    );
    let mut changed = db.plan().unwrap();
    changed
        .set_scalar::<Owner536, i64, _, _>(Id::new(2), |p| p.value(), 22)
        .unwrap();
    assert_eq!(
        db.commit_plan(&changed, TransactionId::new(536_003))
            .unwrap_err()
            .kind(),
        ErrorKind::TransactionConflict
    );
    let view = db.context::<Model536>().unwrap();
    assert_eq!(view.owners.require(Id::new(1)).unwrap().value, 11);
    assert_eq!(view.owners.require(Id::new(2)).unwrap().value, 21);
    drop(view);
    drop(changed);
    drop(first);
    drop(second);
    drop(db);
    let reopened = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .open()
        .unwrap();
    let read = reopened.context::<Model536>().unwrap();
    assert_eq!(read.owners.require(Id::new(1)).unwrap().value, 11);
    assert_eq!(read.owners.require(Id::new(2)).unwrap().value, 21);
    drop(read);
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn same_source_class_conflicts_and_failed_txid_is_reusable() {
    let (path, db) = create();
    let mut stale = db.plan().unwrap();
    let mut competitor = db.plan().unwrap();
    stale
        .set_scalar::<Owner536, i64, _, _>(Id::new(1), |p| p.value(), 14)
        .unwrap();
    competitor
        .set_scalar::<Owner536, i64, _, _>(Id::new(1), |p| p.value(), 12)
        .unwrap();
    db.commit_plan(&competitor, TransactionId::new(536_004))
        .unwrap();
    assert_eq!(
        db.commit_plan(&stale, TransactionId::new(536_005))
            .unwrap_err()
            .kind(),
        ErrorKind::StaleRevision
    );
    let mut fresh = db.plan().unwrap();
    fresh
        .set_scalar::<Owner536, i64, _, _>(Id::new(1), |p| p.value(), 13)
        .unwrap();
    assert!(matches!(
        db.commit_plan(&fresh, TransactionId::new(536_005)).unwrap(),
        CommitOutcome::Committed { .. }
    ));
    let read = db.context::<Model536>().unwrap();
    assert_eq!(read.owners.require(Id::new(1)).unwrap().value, 13);
    drop(read);
    drop(stale);
    drop(competitor);
    drop(fresh);
    drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn stale_aba_value_restoration_does_not_recertify_original_occurrence() {
    let (path, db) = create();
    let mut stale = db.plan().unwrap();
    stale
        .set_scalar::<Owner536, i64, _, _>(Id::new(1), |p| p.value(), 15)
        .unwrap();
    let mut changed = db.plan().unwrap();
    changed
        .set_scalar::<Owner536, i64, _, _>(Id::new(1), |p| p.value(), 16)
        .unwrap();
    db.commit_plan(&changed, TransactionId::new(536_006))
        .unwrap();
    let mut restore = db.plan().unwrap();
    restore
        .set_scalar::<Owner536, i64, _, _>(Id::new(1), |p| p.value(), 10)
        .unwrap();
    db.commit_plan(&restore, TransactionId::new(536_007))
        .unwrap();
    assert_eq!(
        db.commit_plan(&stale, TransactionId::new(536_008))
            .unwrap_err()
            .kind(),
        ErrorKind::StaleRevision
    );
    assert_eq!(
        db.context::<Model536>()
            .unwrap()
            .owners
            .require(Id::new(1))
            .unwrap()
            .value,
        10
    );
    drop(stale);
    drop(changed);
    drop(restore);
    drop(db);
    std::fs::remove_dir_all(path).unwrap();
}
