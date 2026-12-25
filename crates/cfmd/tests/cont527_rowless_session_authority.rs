use cfmd::__private::TransactionId;
use cfmd::{
    CfmdEntity, CommitOutcome, ErrorKind, Id, Object, Permission, PermissionSet, PrincipalId,
    Schema, Session, Storage,
};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont527.session.owner", authoritative)]
struct SessionOwner527 {
    #[cfmd(id)]
    id: Id<SessionOwner527>,
    value: String,
}

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let path = std::env::temp_dir().join(format!(
        "cfmd-cont527-session-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&path);
    path
}

fn session(n: u128, permissions: &[Permission]) -> Session {
    Session::new(
        PrincipalId::new(n),
        permissions
            .iter()
            .fold(PermissionSet::new(), |set, permission| {
                set.with(*permission)
            }),
    )
}

#[test]
fn rowless_session_is_real_bounded_owner_and_recovery_is_native() {
    let path = path();
    let db = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .schema(
            Schema::builder()
                .object::<SessionOwner527>()
                .build()
                .unwrap(),
        )
        .create()
        .unwrap();
    let view_only = db.session(session(527_1, &[Permission::Read, Permission::ModelRead]));
    assert_eq!(
        view_only.snapshot().unwrap().revision(),
        db.snapshot().unwrap().revision()
    );
    assert_eq!(
        view_only.plan().unwrap_err().kind(),
        ErrorKind::PermissionDenied
    );

    let rights = [Permission::Read, Permission::ModelRead, Permission::Write];
    let writer: cfmd::SessionDatabase = db.session(session(527_2, &rights));
    let mut plan = writer.plan().unwrap();
    plan.create_flat481(SessionOwner527 {
        id: Id::new(1),
        value: "alpha".into(),
    })
    .unwrap();
    assert_eq!(
        view_only
            .commit_plan(&plan, TransactionId::new(527_1))
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidPlan
    );
    writer.session().revoke().unwrap();
    assert_eq!(
        writer
            .commit_plan(&plan, TransactionId::new(527_2))
            .unwrap_err()
            .kind(),
        ErrorKind::SessionRevoked
    );
    assert!(
        db.objects::<SessionOwner527>()
            .unwrap()
            .get(Id::new(1))
            .unwrap()
            .is_none()
    );

    drop(plan);
    let write_only = db.session(session(527_3, &[Permission::Write]));
    assert_eq!(
        write_only.snapshot().unwrap_err().kind(),
        ErrorKind::PermissionDenied
    );
    assert!(write_only.plan().is_ok());
    let permitted = db.session(session(527_30, &rights));
    let mut plan = permitted.plan().unwrap();
    plan.create_flat481(SessionOwner527 {
        id: Id::new(1),
        value: "alpha".into(),
    })
    .unwrap();
    assert!(matches!(
        permitted
            .commit_plan(&plan, TransactionId::new(527_3))
            .unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert!(matches!(
        permitted
            .commit_plan(&plan, TransactionId::new(527_3))
            .unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    assert_eq!(
        view_only
            .objects::<SessionOwner527>()
            .unwrap()
            .get(Id::new(1))
            .unwrap()
            .unwrap()
            .value()
            .value,
        "alpha"
    );
    drop(plan);
    drop(permitted);
    drop(write_only);
    drop(writer);
    drop(view_only);
    db.checkpoint_source_native466().unwrap();
    drop(db);
    let reopened = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .open()
        .unwrap();
    assert_eq!(
        reopened
            .objects::<SessionOwner527>()
            .unwrap()
            .get(Id::new(1))
            .unwrap()
            .unwrap()
            .value()
            .value,
        "alpha"
    );
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn rowless_session_source_journal_revalidates_authority_at_commit() {
    let path = path();
    let db = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .schema(
            Schema::builder()
                .object::<SessionOwner527>()
                .build()
                .unwrap(),
        )
        .create()
        .unwrap();
    let limited = db.session(session(527_4, &[Permission::Read, Permission::ModelRead]));
    assert_eq!(
        limited.source_intent472().unwrap_err().kind(),
        ErrorKind::PermissionDenied
    );
    let narrowly_authorized = db.session(session(
        527_5,
        &[Permission::WriteRelation(SessionOwner527::relation_id())],
    ));
    let journal = narrowly_authorized.source_intent472().unwrap();
    assert_eq!(
        narrowly_authorized.commit(&journal).unwrap_err().kind(),
        ErrorKind::InvalidPlan
    );

    let writer = db.session(session(
        527_6,
        &[Permission::Read, Permission::ModelRead, Permission::Write],
    ));
    let mut journal = writer
        .source_intent472()
        .unwrap()
        .with_idempotency_key(TransactionId::new(527_6))
        .unwrap();
    journal
        .source_plan484()
        .unwrap()
        .create_flat481(SessionOwner527 {
            id: Id::new(2),
            value: "journal".into(),
        })
        .unwrap();
    assert_eq!(
        narrowly_authorized.commit(&journal).unwrap_err().kind(),
        ErrorKind::InvalidPlan
    );
    writer.session().revoke().unwrap();
    assert_eq!(
        writer.commit(&journal).unwrap_err().kind(),
        ErrorKind::SessionRevoked
    );
    assert!(
        db.objects::<SessionOwner527>()
            .unwrap()
            .get(Id::new(2))
            .unwrap()
            .is_none()
    );

    let live = db.session(session(
        527_7,
        &[Permission::Read, Permission::ModelRead, Permission::Write],
    ));
    let mut plan = live.plan().unwrap();
    plan.create_flat481(SessionOwner527 {
        id: Id::new(2),
        value: "wal-only".into(),
    })
    .unwrap();
    live.session()
        .refresh_permissions(
            PermissionSet::new()
                .with(Permission::Read)
                .with(Permission::ModelRead),
        )
        .unwrap();
    assert_eq!(
        live.commit_plan(&plan, TransactionId::new(527_7))
            .unwrap_err()
            .kind(),
        ErrorKind::PermissionDenied
    );
    assert!(
        db.objects::<SessionOwner527>()
            .unwrap()
            .get(Id::new(2))
            .unwrap()
            .is_none()
    );
    live.session()
        .refresh_permissions(
            PermissionSet::new()
                .with(Permission::Read)
                .with(Permission::ModelRead)
                .with(Permission::Write),
        )
        .unwrap();
    assert!(matches!(
        live.commit_plan(&plan, TransactionId::new(527_7)).unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert!(matches!(
        live.commit_plan(&plan, TransactionId::new(527_7)).unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    let mut journal = live
        .source_intent472()
        .unwrap()
        .with_idempotency_key(TransactionId::new(527_8))
        .unwrap();
    journal
        .source_plan484()
        .unwrap()
        .create_flat481(SessionOwner527 {
            id: Id::new(3),
            value: "journal-wal".into(),
        })
        .unwrap();
    assert!(matches!(
        live.commit(&journal).unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert!(matches!(
        live.commit(&journal).unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    drop(journal);
    drop(plan);
    drop(live);
    drop(writer);
    drop(narrowly_authorized);
    drop(limited);
    drop(db);
    let reopened = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .open()
        .unwrap();
    assert_eq!(
        reopened
            .objects::<SessionOwner527>()
            .unwrap()
            .get(Id::new(2))
            .unwrap()
            .unwrap()
            .value()
            .value,
        "wal-only"
    );
    assert_eq!(
        reopened
            .objects::<SessionOwner527>()
            .unwrap()
            .get(Id::new(3))
            .unwrap()
            .unwrap()
            .value()
            .value,
        "journal-wal"
    );
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont528_exact_relation_footprint_allows_scoped_writer_and_rechecks_revocation() {
    let path = path();
    let db = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .schema(
            Schema::builder()
                .object::<SessionOwner527>()
                .build()
                .unwrap(),
        )
        .create()
        .unwrap();
    let seeder = db.session(session(
        528_1,
        &[Permission::Read, Permission::ModelRead, Permission::Write],
    ));
    let mut birth = seeder.plan().unwrap();
    birth
        .create_flat481(SessionOwner527 {
            id: Id::new(1),
            value: "initial".into(),
        })
        .unwrap();
    seeder
        .commit_plan(&birth, TransactionId::new(528_1))
        .unwrap();
    drop(birth);
    drop(seeder);

    let relation = SessionOwner527::relation_id();
    let writer = db.session(session(
        528_2,
        &[
            Permission::Read,
            Permission::ModelRead,
            Permission::WriteRelation(relation),
        ],
    ));
    let mut plan = writer.plan().unwrap();
    plan.set_scalar(
        Id::<SessionOwner527>::new(1),
        |item| item.value(),
        String::from("scoped"),
    )
    .unwrap();
    let foreign = db.session(session(
        528_3,
        &[
            Permission::Read,
            Permission::ModelRead,
            Permission::WriteRelation(cfmd::dynamic::RelationId::new(528_000)),
        ],
    ));
    assert_eq!(
        foreign
            .commit_plan(&plan, TransactionId::new(528_3))
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidPlan
    );
    writer
        .session()
        .refresh_permissions(
            PermissionSet::new()
                .with(Permission::Read)
                .with(Permission::ModelRead)
                .with(Permission::WriteRelation(cfmd::dynamic::RelationId::new(
                    528_000,
                ))),
        )
        .unwrap();
    assert_eq!(
        writer
            .commit_plan(&plan, TransactionId::new(528_4))
            .unwrap_err()
            .kind(),
        ErrorKind::PermissionDenied
    );
    assert_eq!(
        db.objects::<SessionOwner527>()
            .unwrap()
            .get(Id::new(1))
            .unwrap()
            .unwrap()
            .value()
            .value,
        "initial"
    );
    writer
        .session()
        .refresh_permissions(
            PermissionSet::new()
                .with(Permission::Read)
                .with(Permission::ModelRead)
                .with(Permission::WriteRelation(relation)),
        )
        .unwrap();
    assert!(matches!(
        writer
            .commit_plan(&plan, TransactionId::new(528_4))
            .unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert!(matches!(
        writer
            .commit_plan(&plan, TransactionId::new(528_4))
            .unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    assert_eq!(
        db.objects::<SessionOwner527>()
            .unwrap()
            .get(Id::new(1))
            .unwrap()
            .unwrap()
            .value()
            .value,
        "scoped"
    );
    drop(plan);
    drop(writer);
    drop(foreign);
    drop(db);
    let reopened = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .open()
        .unwrap();
    assert_eq!(
        reopened
            .objects::<SessionOwner527>()
            .unwrap()
            .get(Id::new(1))
            .unwrap()
            .unwrap()
            .value()
            .value,
        "scoped"
    );
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont528_native_admin_checkpoint_requires_live_control_plane_permission() {
    use cfmd::{
        DatabaseControlCredential, DatabaseControlPermission as Control,
        DatabaseControlPermissionSet as ControlSet,
    };
    let path = path();
    let db = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .schema(
            Schema::builder()
                .object::<SessionOwner527>()
                .build()
                .unwrap(),
        )
        .create()
        .unwrap();
    let mut plan = db.plan().unwrap();
    plan.create_flat481(SessionOwner527 {
        id: Id::new(20),
        value: "admin".into(),
    })
    .unwrap();
    db.commit_plan(&plan, TransactionId::new(528_20)).unwrap();
    drop(plan);

    let data_writer = db.session(session(528_10, &[Permission::Read, Permission::Write]));
    assert_eq!(
        data_writer.snapshot().unwrap().revision(),
        db.snapshot().unwrap().revision()
    );
    let wrong = DatabaseControlCredential::authenticated(
        PrincipalId::new(528_11),
        ControlSet::new().with(Control::Export),
    );
    let limited_admin = db.admin_session(wrong.session());
    assert_eq!(
        limited_admin.checkpoint().unwrap_err().kind(),
        ErrorKind::PermissionDenied
    );
    let control = DatabaseControlCredential::authenticated(
        PrincipalId::new(528_12),
        ControlSet::new().with(Control::PersistenceTransition),
    );
    let admin: cfmd::AdminDatabase = db.admin_session(control.session());
    control
        .rotate_permissions(ControlSet::new().with(Control::Export))
        .unwrap();
    assert_eq!(
        admin.checkpoint().unwrap_err().kind(),
        ErrorKind::PermissionDenied
    );
    control
        .rotate_permissions(ControlSet::new().with(Control::PersistenceTransition))
        .unwrap();
    assert_eq!(
        admin.checkpoint().unwrap(),
        db.snapshot().unwrap().revision()
    );
    control.revoke().unwrap();
    assert_eq!(
        admin.checkpoint().unwrap_err().kind(),
        ErrorKind::PermissionDenied
    );
    drop(admin);
    drop(limited_admin);
    drop(data_writer);
    drop(db);
    let reopened = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .open()
        .unwrap();
    assert_eq!(
        reopened
            .objects::<SessionOwner527>()
            .unwrap()
            .get(Id::new(20))
            .unwrap()
            .unwrap()
            .value()
            .value,
        "admin"
    );
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont528_exact_scalar_field_does_not_require_whole_relation_write() {
    let path = path();
    let schema = Schema::builder()
        .object::<SessionOwner527>()
        .build()
        .unwrap();
    let relation = SessionOwner527::relation_id();
    let owner_schema = schema
        .relations()
        .find(|candidate| candidate.id() == relation)
        .unwrap();
    let field = owner_schema.column_ids()[1];
    let wrong_field = owner_schema.column_ids()[0];
    let db = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .schema(schema)
        .create()
        .unwrap();
    let mut birth = db.plan().unwrap();
    birth
        .create_flat481(SessionOwner527 {
            id: Id::new(5),
            value: "old".into(),
        })
        .unwrap();
    db.commit_plan(&birth, TransactionId::new(528_50)).unwrap();
    drop(birth);

    let only_field = db.session(session(
        528_51,
        &[
            Permission::Read,
            Permission::ModelRead,
            Permission::WriteField { relation, field },
        ],
    ));
    let mut plan = only_field.plan().unwrap();
    plan.set_scalar(
        Id::<SessionOwner527>::new(5),
        |item| item.value(),
        String::from("exact-field"),
    )
    .unwrap();
    only_field
        .session()
        .refresh_permissions(
            PermissionSet::new()
                .with(Permission::Read)
                .with(Permission::ModelRead)
                .with(Permission::WriteField {
                    relation,
                    field: wrong_field,
                }),
        )
        .unwrap();
    assert_eq!(
        only_field
            .commit_plan(&plan, TransactionId::new(528_51))
            .unwrap_err()
            .kind(),
        ErrorKind::PermissionDenied
    );
    only_field
        .session()
        .refresh_permissions(
            PermissionSet::new()
                .with(Permission::Read)
                .with(Permission::ModelRead)
                .with(Permission::WriteField { relation, field }),
        )
        .unwrap();
    assert!(matches!(
        only_field
            .commit_plan(&plan, TransactionId::new(528_51))
            .unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert!(matches!(
        only_field
            .commit_plan(&plan, TransactionId::new(528_51))
            .unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    assert_eq!(
        db.objects::<SessionOwner527>()
            .unwrap()
            .get(Id::new(5))
            .unwrap()
            .unwrap()
            .value()
            .value,
        "exact-field"
    );
    drop(plan);
    drop(only_field);
    drop(db);
    let reopened = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .open()
        .unwrap();
    assert_eq!(
        reopened
            .objects::<SessionOwner527>()
            .unwrap()
            .get(Id::new(5))
            .unwrap()
            .unwrap()
            .value()
            .value,
        "exact-field"
    );
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}
