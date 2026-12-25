use cfmd::__private::TransactionId;
use cfmd::{CfmdEntity, CommitOutcome, ErrorKind, Id, Schema, SourceNativeDatabase466, Storage};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont506.rowless.standard.item", authoritative)]
struct Item506 {
    #[cfmd(id)]
    id: Id<Item506>,
    label: String,
}

fn directory() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let path = std::env::temp_dir().join(format!(
        "cfmd-cont506-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&path);
    path
}

#[test]
fn standard_rowless_commit_accepts_source_journals_with_wal_identity() {
    let path = directory();
    let db = cfmd::native::builder(&path)
        .storage(cfmd::Storage::Directory)
        .schema(Schema::builder().object::<Item506>().build().unwrap())
        .create()
        .unwrap();
    let mut journal = db
        .source_intent472()
        .unwrap()
        .with_idempotency_key(TransactionId::new(506_001))
        .unwrap();
    journal
        .source_plan484()
        .unwrap()
        .create_flat481(Item506 {
            id: Id::new(1),
            label: "source".into(),
        })
        .unwrap();
    let mut conflict = db
        .source_intent472()
        .unwrap()
        .with_idempotency_key(TransactionId::new(506_001))
        .unwrap();
    conflict
        .source_plan484()
        .unwrap()
        .create_flat481(Item506 {
            id: Id::new(2),
            label: "changed".into(),
        })
        .unwrap();
    let mut stale = db
        .source_intent472()
        .unwrap()
        .with_idempotency_key(TransactionId::new(506_002))
        .unwrap();
    stale
        .source_plan484()
        .unwrap()
        .create_flat481(Item506 {
            id: Id::new(3),
            label: "stale".into(),
        })
        .unwrap();
    assert!(matches!(
        db.commit(&journal).unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert_eq!(
        db.objects::<Item506>()
            .unwrap()
            .get(Id::new(1))
            .unwrap()
            .unwrap()
            .value()
            .label,
        "source"
    );
    assert!(matches!(
        db.commit(&journal).unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    assert_eq!(
        db.commit(&conflict).unwrap_err().kind(),
        ErrorKind::TransactionConflict
    );
    assert_eq!(
        db.commit(&stale).unwrap_err().kind(),
        ErrorKind::StaleRevision
    );
    let foreign_path = directory();
    let foreign = cfmd::native::builder(&foreign_path)
        .storage(cfmd::Storage::Directory)
        .schema(Schema::builder().object::<Item506>().build().unwrap())
        .create()
        .unwrap();
    assert_eq!(
        foreign.commit(&journal).unwrap_err().kind(),
        ErrorKind::InvalidPlan
    );
    assert!(
        foreign
            .objects::<Item506>()
            .unwrap()
            .get(Id::new(1))
            .unwrap()
            .is_none()
    );
    drop(foreign);
    std::fs::remove_dir_all(foreign_path).unwrap();
    db.checkpoint_source_native466().unwrap();
    drop(db);
    let reopened = cfmd::native::builder(&path)
        .storage(cfmd::Storage::Directory)
        .open()
        .unwrap();
    assert_eq!(
        reopened
            .objects::<Item506>()
            .unwrap()
            .get(Id::new(1))
            .unwrap()
            .unwrap()
            .value()
            .label,
        "source"
    );
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn empty_source_journal_fails_closed_on_standard_commit() {
    let path = directory();
    let db = cfmd::native::builder(&path)
        .storage(cfmd::Storage::Directory)
        .schema(Schema::builder().object::<Item506>().build().unwrap())
        .create()
        .unwrap();
    let empty = db.source_intent472().unwrap();
    assert_eq!(
        db.commit(&empty).unwrap_err().kind(),
        ErrorKind::InvalidPlan
    );
    drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn rowless_scalar_commit_retries_at_old_epoch_without_reapplication() {
    let path = directory();
    let db = cfmd::native::builder(&path)
        .storage(cfmd::Storage::Directory)
        .schema(Schema::builder().object::<Item506>().build().unwrap())
        .create()
        .unwrap();
    let mut birth = db
        .source_intent472()
        .unwrap()
        .with_idempotency_key(TransactionId::new(506_101))
        .unwrap();
    birth
        .source_plan484()
        .unwrap()
        .create_flat481(Item506 {
            id: Id::new(10),
            label: "before".into(),
        })
        .unwrap();
    db.commit(&birth).unwrap();
    let original = db.objects::<Item506>().unwrap();
    let patch = original
        .stage_scalar_patch472(Id::new(10), |item| item.label(), String::from("after"))
        .unwrap();
    let mut journal = db
        .source_intent472()
        .unwrap()
        .with_idempotency_key(TransactionId::new(506_102))
        .unwrap();
    journal.add_source_scalar_patch473(patch).unwrap();
    assert!(matches!(
        db.commit(&journal).unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert_eq!(
        db.objects::<Item506>()
            .unwrap()
            .get(Id::new(10))
            .unwrap()
            .unwrap()
            .value()
            .label,
        "after"
    );
    assert!(matches!(
        db.commit(&journal).unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    db.checkpoint_source_native466().unwrap();
    drop(db);
    let reopened = cfmd::native::builder(&path)
        .storage(cfmd::Storage::Directory)
        .open()
        .unwrap();
    assert_eq!(
        reopened
            .objects::<Item506>()
            .unwrap()
            .get(Id::new(10))
            .unwrap()
            .unwrap()
            .value()
            .label,
        "after"
    );
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont525_standard_builder_issues_one_rowless_owner_with_wal_only_reopen() {
    let path = directory();
    let schema = Schema::builder().object::<Item506>().build().unwrap();
    let db: SourceNativeDatabase466 = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .schema(schema)
        .create()
        .unwrap();
    let mut birth = db
        .source_intent472()
        .unwrap()
        .with_idempotency_key(TransactionId::new(525_001))
        .unwrap();
    birth
        .source_plan484()
        .unwrap()
        .create_flat481(Item506 {
            id: Id::new(525),
            label: "builder-wal".into(),
        })
        .unwrap();
    assert!(matches!(
        db.commit(&birth).unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert!(matches!(
        db.commit(&birth).unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    drop(db); // No checkpoint after first WAL append.
    let reopened: SourceNativeDatabase466 = cfmd::native::builder(&path).open().unwrap(); // Storage::Auto resolves directory.
    assert_eq!(
        reopened
            .objects::<Item506>()
            .unwrap()
            .get(Id::new(525))
            .unwrap()
            .unwrap()
            .value()
            .label,
        "builder-wal"
    );
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont525_native_builder_admits_supported_backends_and_rejects_invalid_schema() {
    let path = directory();
    let schema = Schema::builder().object::<Item506>().build().unwrap();
    let missing_schema = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .create()
        .unwrap_err();
    assert_eq!(missing_schema.kind(), ErrorKind::InvalidSchema);
    assert!(!path.exists());

    let db: SourceNativeDatabase466 = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .schema(schema.clone())
        .create()
        .unwrap();
    drop(db);
    let incorrect_open = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .schema(schema.clone())
        .open()
        .unwrap_err();
    assert_eq!(incorrect_open.kind(), ErrorKind::InvalidSchema);
    let reopened = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .open()
        .unwrap();
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();

    let file = std::env::temp_dir().join(format!(
        "cfmd-cont525-native-singlefile-{}-{}.cfmd",
        std::process::id(),
        525_111_u64
    ));
    let _ = std::fs::remove_file(&file);
    let single = cfmd::native::builder(&file)
        .storage(Storage::SingleFile)
        .schema(schema)
        .create()
        .unwrap();
    drop(single);
    let recovered = cfmd::native::builder(&file)
        .storage(Storage::SingleFile)
        .open()
        .unwrap();
    assert!(
        recovered
            .objects::<Item506>()
            .unwrap()
            .get(Id::new(525))
            .unwrap()
            .is_none()
    );
    drop(recovered);
    std::fs::remove_file(file).unwrap();
}

#[test]
fn cont525_native_genesis_reopens_without_legacy_owner() {
    let path = directory();
    let db: SourceNativeDatabase466 = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .schema(Schema::builder().object::<Item506>().build().unwrap())
        .create()
        .unwrap();
    drop(db);
    let recovered: SourceNativeDatabase466 = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .open()
        .unwrap();
    assert!(
        recovered
            .objects::<Item506>()
            .unwrap()
            .get(Id::new(525))
            .unwrap()
            .is_none()
    );
    drop(recovered);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont526_rowless_builder_notifies_only_after_durable_publication_and_reopen() {
    use cfmd::{InProcessPublicationNotifier, PublicationNotifier};
    use std::sync::Arc;

    let path = directory();
    let wake = Arc::new(InProcessPublicationNotifier::default());
    let db: SourceNativeDatabase466 = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .schema(Schema::builder().object::<Item506>().build().unwrap())
        .publication_notifier(wake.clone())
        .create()
        .unwrap();
    let start = wake.generation();
    let mut commit = db
        .source_intent472()
        .unwrap()
        .with_idempotency_key(TransactionId::new(526_001))
        .unwrap();
    commit
        .source_plan484()
        .unwrap()
        .create_flat481(Item506 {
            id: Id::new(26),
            label: "wake-once".into(),
        })
        .unwrap();
    let mut conflict = db
        .source_intent472()
        .unwrap()
        .with_idempotency_key(TransactionId::new(526_001))
        .unwrap();
    conflict
        .source_plan484()
        .unwrap()
        .create_flat481(Item506 {
            id: Id::new(27),
            label: "different".into(),
        })
        .unwrap();
    assert!(matches!(
        db.commit(&commit).unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert_eq!(
        wake.generation(),
        start + 1,
        "durable WAL publish must wake exactly once"
    );
    assert!(matches!(
        db.commit(&commit).unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    assert_eq!(
        db.commit(&conflict).unwrap_err().kind(),
        ErrorKind::TransactionConflict
    );
    assert_eq!(
        wake.generation(),
        start + 1,
        "retry and conflict must not fabricate wakes"
    );
    drop(db); // Check WAL-only recovery with a different wake backend.

    let restored_wake = Arc::new(InProcessPublicationNotifier::default());
    let reopened: SourceNativeDatabase466 = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .publication_notifier(restored_wake.clone())
        .open()
        .unwrap();
    assert_eq!(
        restored_wake.generation(),
        0,
        "reopen must not replay old wake signals"
    );
    assert_eq!(
        reopened
            .objects::<Item506>()
            .unwrap()
            .get(Id::new(26))
            .unwrap()
            .unwrap()
            .value()
            .label,
        "wake-once"
    );
    let mut next = reopened
        .source_intent472()
        .unwrap()
        .with_idempotency_key(TransactionId::new(526_002))
        .unwrap();
    next.source_plan484()
        .unwrap()
        .create_flat481(Item506 {
            id: Id::new(28),
            label: "wake-after-reopen".into(),
        })
        .unwrap();
    assert!(matches!(
        reopened.commit(&next).unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert_eq!(restored_wake.generation(), 1);
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont526_native_builder_retains_wake_provider_across_commit() {
    use cfmd::{InProcessPublicationNotifier, PublicationNotifier};
    use std::sync::Arc;

    let path = directory();
    let wake = Arc::new(InProcessPublicationNotifier::default());
    let db: SourceNativeDatabase466 = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .schema(Schema::builder().object::<Item506>().build().unwrap())
        .publication_notifier(wake.clone())
        .create()
        .unwrap();
    let initial = wake.generation();
    let mut journal = db
        .source_intent472()
        .unwrap()
        .with_idempotency_key(TransactionId::new(526_101))
        .unwrap();
    journal
        .source_plan484()
        .unwrap()
        .create_flat481(Item506 {
            id: Id::new(29),
            label: "retained-provider".into(),
        })
        .unwrap();
    assert!(matches!(
        db.commit(&journal).unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert_eq!(wake.generation(), initial + 1);
    assert!(matches!(
        db.commit(&journal).unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    assert_eq!(wake.generation(), initial + 1);
    drop(db);
    let reopened = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .open()
        .unwrap();
    assert_eq!(
        reopened
            .objects::<Item506>()
            .unwrap()
            .get(Id::new(29))
            .unwrap()
            .unwrap()
            .value()
            .label,
        "retained-provider"
    );
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont526_builder_auto_uses_existing_directory_without_full_owner() {
    let path = directory();
    std::fs::create_dir_all(&path).unwrap();
    let db: SourceNativeDatabase466 = cfmd::native::builder(&path)
        .schema(Schema::builder().object::<Item506>().build().unwrap())
        .create()
        .unwrap();
    let mut journal = db
        .source_intent472()
        .unwrap()
        .with_idempotency_key(TransactionId::new(526_201))
        .unwrap();
    journal
        .source_plan484()
        .unwrap()
        .create_flat481(Item506 {
            id: Id::new(30),
            label: "resolved-directory".into(),
        })
        .unwrap();
    assert!(matches!(
        db.commit(&journal).unwrap(),
        CommitOutcome::Committed { .. }
    ));
    drop(db);
    let reopened: SourceNativeDatabase466 = cfmd::native::builder(&path).open().unwrap();
    assert_eq!(
        reopened
            .objects::<Item506>()
            .unwrap()
            .get(Id::new(30))
            .unwrap()
            .unwrap()
            .value()
            .label,
        "resolved-directory"
    );
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont545_default_read_context_is_source_native() {
    fn accepts_canonical_read(_: &cfmd::__private::ReadContext) {}

    let path = directory();
    let db = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .schema(Schema::builder().object::<Item506>().build().unwrap())
        .create()
        .unwrap();
    let pinned: cfmd::__private::ReadContext = db.snapshot().unwrap();
    accepts_canonical_read(&pinned);
    assert_eq!(pinned.revision().raw(), 1);
    drop(pinned);
    drop(db);
    std::fs::remove_dir_all(path).unwrap();
}
