use cfmd::__private::TransactionId;
use cfmd::{CfmdEntity, CfmdSchema, CommitOutcome, EntitySet, ErrorKind, Id, Ref};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Debug, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont532.reference.target", authoritative)]
struct Target532 {
    #[cfmd(id)]
    id: Id<Target532>,
    label: String,
}

#[derive(Clone, Debug, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont532.reference.owner", authoritative)]
struct Link532 {
    #[cfmd(id)]
    id: Id<Link532>,
    required: Ref<Target532>,
    optional: Option<Ref<Target532>>,
}

#[derive(CfmdSchema)]
struct Generated532 {
    targets: EntitySet<Target532>,
    links: EntitySet<Link532>,
}

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let path = std::env::temp_dir().join(format!(
        "cfmd-cont532-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&path);
    path
}

fn target(id: u128) -> Target532 {
    Target532 {
        id: Id::new(id),
        label: format!("target-{id}"),
    }
}

fn link(id: u128, required: u128) -> Link532 {
    Link532 {
        id: Id::new(id),
        required: Ref::new(Id::new(required)),
        optional: None,
    }
}

#[test]
fn existing_source_owner_retargets_same_plan_birth_with_one_wal_and_reopen() {
    let dir = path();
    let db = cfmd::native::builder(&dir)
        .storage(cfmd::Storage::Directory)
        .schema(Generated532::definition().unwrap())
        .create()
        .unwrap();
    let mut genesis = db.plan().unwrap();
    genesis.create_flat481(target(1)).unwrap();
    genesis.create_flat481(link(10, 1)).unwrap();
    assert!(matches!(
        db.commit_plan(&genesis, TransactionId::new(532_101))
            .unwrap(),
        CommitOutcome::Committed { .. }
    ));
    let mut plan = db.plan().unwrap();
    plan.create_flat481(target(2)).unwrap();
    plan.set_reference(
        Id::<Link532>::new(10),
        |p| p.required(),
        Ref::<Target532>::new(Id::new(2)),
    )
    .unwrap();
    assert_eq!(plan.candidate().unwrap().preview().touched_relations, 2);
    assert!(matches!(
        db.commit_plan(&plan, TransactionId::new(532_102)).unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert!(matches!(
        db.commit_plan(&plan, TransactionId::new(532_102)).unwrap(),
        CommitOutcome::AlreadyCommitted { .. } | CommitOutcome::AlreadySatisfied { .. }
    ));
    drop(plan);
    drop(genesis);
    drop(db);
    let db = cfmd::native::builder(&dir)
        .storage(cfmd::Storage::Directory)
        .open()
        .unwrap();
    let view = db.context::<Generated532>().unwrap();
    let item = view.links.require(Id::new(10)).unwrap();
    assert_eq!(item.required.id().raw(), 2);
    assert_eq!(item.required.load().unwrap().label, "target-2");
    drop(view);
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn newborn_owner_reference_edits_coalesce_with_birth_and_mirror_optional_field() {
    let dir = path();
    let db = cfmd::native::builder(&dir)
        .storage(cfmd::Storage::Directory)
        .schema(Generated532::definition().unwrap())
        .create()
        .unwrap();
    let mut plan = db.plan().unwrap();
    plan.create_flat481(target(1)).unwrap();
    plan.create_flat481(target(2)).unwrap();
    plan.create_flat481(link(10, 1)).unwrap();
    plan.set_reference(
        Id::<Link532>::new(10),
        |p| p.required(),
        Ref::<Target532>::new(Id::new(2)),
    )
    .unwrap();
    plan.set_reference(
        Id::<Link532>::new(10),
        |p| p.optional(),
        Some(Ref::<Target532>::new(Id::new(1))),
    )
    .unwrap();
    assert_eq!(plan.candidate().unwrap().preview().inserted_occurrences, 3);
    assert_eq!(plan.candidate().unwrap().preview().removed_occurrences, 0);
    assert!(matches!(
        db.commit_plan(&plan, TransactionId::new(532_103)).unwrap(),
        CommitOutcome::Committed { .. }
    ));
    drop(plan);
    drop(db);
    let db = cfmd::native::builder(&dir)
        .storage(cfmd::Storage::Directory)
        .open()
        .unwrap();
    let view = db.context::<Generated532>().unwrap();
    let link = view.links.require(Id::new(10)).unwrap();
    assert_eq!(link.required.load().unwrap().label, "target-2");
    assert_eq!(link.optional.unwrap().load().unwrap().label, "target-1");
    drop(view);
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn missing_and_dead_same_plan_targets_fail_without_mutating_existing_birth() {
    let dir = path();
    let db = cfmd::native::builder(&dir)
        .storage(cfmd::Storage::Directory)
        .schema(Generated532::definition().unwrap())
        .create()
        .unwrap();
    let mut genesis = db.plan().unwrap();
    genesis.create_flat481(target(1)).unwrap();
    db.commit_plan(&genesis, TransactionId::new(532_104))
        .unwrap();
    let mut plan = db.plan().unwrap();
    plan.create_flat481(link(10, 1)).unwrap();
    let before = plan.candidate().unwrap().preview();
    assert_eq!(
        plan.set_reference(
            Id::<Link532>::new(10),
            |p| p.required(),
            Ref::<Target532>::new(Id::new(404))
        )
        .unwrap_err()
        .kind(),
        ErrorKind::NotFound
    );
    assert_eq!(
        plan.candidate().unwrap().preview().inserted_occurrences,
        before.inserted_occurrences
    );
    assert_eq!(
        plan.set_reference(
            Id::<Link532>::new(10),
            |p| p.required(),
            Ref::<Target532>::new(Id::new(1))
        )
        .unwrap_err()
        .kind(),
        ErrorKind::InvalidPlan
    );
    plan.delete_flat481(Id::<Target532>::new(1)).unwrap();
    assert_eq!(
        plan.set_reference(
            Id::<Link532>::new(10),
            |p| p.optional(),
            Some(Ref::<Target532>::new(Id::new(1)))
        )
        .unwrap_err()
        .kind(),
        ErrorKind::InvalidPlan
    );
    drop(plan);
    drop(genesis);
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn stale_source_owner_reference_cannot_rebase_over_competing_commit() {
    let dir = path();
    let db = cfmd::native::builder(&dir)
        .storage(cfmd::Storage::Directory)
        .schema(Generated532::definition().unwrap())
        .create()
        .unwrap();
    let mut genesis = db.plan().unwrap();
    genesis.create_flat481(target(1)).unwrap();
    genesis.create_flat481(link(10, 1)).unwrap();
    db.commit_plan(&genesis, TransactionId::new(532_105))
        .unwrap();
    let mut stale = db.plan().unwrap();
    stale.create_flat481(target(2)).unwrap();
    stale
        .set_reference(
            Id::<Link532>::new(10),
            |p| p.required(),
            Ref::<Target532>::new(Id::new(2)),
        )
        .unwrap();
    let mut competitor = db.plan().unwrap();
    competitor
        .set_reference(
            Id::<Link532>::new(10),
            |p| p.optional(),
            Some(Ref::<Target532>::new(Id::new(1))),
        )
        .unwrap();
    db.commit_plan(&competitor, TransactionId::new(532_106))
        .unwrap();
    assert_eq!(
        db.commit_plan(&stale, TransactionId::new(532_107))
            .unwrap_err()
            .kind(),
        ErrorKind::StaleRevision
    );
    let view = db.context::<Generated532>().unwrap();
    assert_eq!(
        view.links.require(Id::new(10)).unwrap().required.id().raw(),
        1
    );
    assert!(view.targets.get(Id::new(2)).unwrap().is_none());
    drop(view);
    drop(stale);
    drop(competitor);
    drop(genesis);
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn generated_rowless_reference_selector_stages_newborn_and_existing_owner_on_one_scope() {
    let dir = path();
    let db = cfmd::native::builder(&dir)
        .storage(cfmd::Storage::Directory)
        .schema(Generated532::definition().unwrap())
        .create()
        .unwrap();
    let birth = db
        .context::<Generated532>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(532_108))
        .unwrap();
    birth.add_in(|s| &s.targets, target(1)).unwrap();
    birth.add_in(|s| &s.links, link(10, 1)).unwrap();
    birth.add_in(|s| &s.targets, target(2)).unwrap();
    birth
        .set_reference_in(
            |s| &s.links,
            Id::new(10),
            |p| p.required(),
            Ref::<Target532>::new(Id::new(2)),
        )
        .unwrap();
    assert_eq!(
        birth
            .links
            .require(Id::new(10))
            .unwrap()
            .required
            .id()
            .raw(),
        2
    );
    birth.commit().unwrap();
    drop(birth);
    let update = db
        .context::<Generated532>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(532_109))
        .unwrap();
    update.add_in(|s| &s.targets, target(3)).unwrap();
    update
        .set_reference_in(
            |s| &s.links,
            Id::new(10),
            |p| p.optional(),
            Some(Ref::<Target532>::new(Id::new(3))),
        )
        .unwrap();
    assert_eq!(
        update
            .links
            .require(Id::new(10))
            .unwrap()
            .optional
            .unwrap()
            .id()
            .raw(),
        3
    );
    update.commit().unwrap();
    drop(update);
    drop(db);
    let db = cfmd::native::builder(&dir)
        .storage(cfmd::Storage::Directory)
        .open()
        .unwrap();
    let fresh = db.context::<Generated532>().unwrap();
    assert_eq!(
        fresh
            .links
            .require(Id::new(10))
            .unwrap()
            .optional
            .unwrap()
            .load()
            .unwrap()
            .label,
        "target-3"
    );
    drop(fresh);
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont1043_historical_objects_references_query_history_and_read_only_authority() {
    use cfmd::{
        Encryption, EncryptionKey, Object, Permission, PermissionSet, PrincipalId, Session, Storage,
    };
    for (storage, encryption) in [
        (Storage::Directory, Encryption::None),
        (Storage::SingleFile, Encryption::None),
        (
            Storage::SingleFile,
            Encryption::aes256_gcm_siv(EncryptionKey::from_bytes([32; 32]).unwrap()),
        ),
    ] {
        let dir = path();
        std::fs::create_dir(&dir).unwrap();
        let file = dir.join("db");
        let db = cfmd::native::builder(&file)
            .storage(storage)
            .encryption(encryption.clone())
            .schema(Generated532::definition().unwrap())
            .create()
            .unwrap();
        let mut birth = db.plan().unwrap();
        birth.create_flat481(target(1)).unwrap();
        birth.create_flat481(link(10, 1)).unwrap();
        db.commit_plan(&birth, TransactionId::new(1043_501))
            .unwrap();
        drop(birth);
        let revision = db.snapshot().unwrap().revision();
        let mut next = db.plan().unwrap();
        next.create_flat481(target(2)).unwrap();
        next.set_reference(
            Id::<Link532>::new(10),
            |p| p.required(),
            Ref::<Target532>::new(Id::new(2)),
        )
        .unwrap();
        db.commit_plan(&next, TransactionId::new(1043_502)).unwrap();
        drop(next);
        let check = |db: &cfmd::Database| {
            let historical = db.at(revision).unwrap();
            assert_eq!(historical.revision(), revision);
            let history = historical.history().unwrap();
            assert_eq!(history.revision(), revision);
            assert_eq!(history.entries().len(), 1);
            assert_eq!(
                history.entries()[0].transaction(),
                TransactionId::new(1043_501)
            );
            let links = historical.objects::<Link532>().unwrap();
            let link = links.get(Id::new(10)).unwrap().unwrap();
            assert_eq!(link.value().required.load().unwrap().label, "target-1");
            assert_eq!(
                link.ref_field::<Target532>("required")
                    .unwrap()
                    .unwrap()
                    .value()
                    .label,
                "target-1"
            );
            let targets = historical.objects::<Target532>().unwrap();
            assert!(targets.get(Id::new(2)).unwrap().is_none());
            assert_eq!(
                targets
                    .query()
                    .unwrap()
                    .select(|t| t.label())
                    .all()
                    .unwrap(),
                vec!["target-1".to_owned()]
            );
            assert_eq!(
                targets.patch473(Id::new(1)).unwrap_err().kind(),
                ErrorKind::PermissionDenied
            );
            let allowed = Session::new(
                PrincipalId::new(1043),
                PermissionSet::new()
                    .with(Permission::HistoricalRead)
                    .with(Permission::ModelRead)
                    .with(Permission::ReadRelation(Link532::relation_id()))
                    .with(Permission::ReadRelation(Target532::relation_id())),
            );
            let view = db.session(allowed.clone()).at(revision).unwrap();
            assert!(view.history().is_err());
            let link = view
                .objects::<Link532>()
                .unwrap()
                .get(Id::new(10))
                .unwrap()
                .unwrap();
            assert_eq!(link.value().required.load().unwrap().label, "target-1");
            allowed.revoke().unwrap();
            assert!(link.value().required.load().is_err());
            assert!(view.objects::<Target532>().is_err());
            assert_eq!(
                db.objects::<Link532>()
                    .unwrap()
                    .get(Id::new(10))
                    .unwrap()
                    .unwrap()
                    .value()
                    .required
                    .load()
                    .unwrap()
                    .label,
                "target-2"
            );
            historical
        };
        let pinned = check(&db);
        db.checkpoint_source_native466().unwrap();
        db.compact_obsolete_source_native938().unwrap();
        drop(db);
        for _ in 0..2 {
            let db = cfmd::native::builder(&file)
                .storage(storage)
                .encryption(encryption.clone())
                .open()
                .unwrap();
            check(&db);
        }
        let shared = pinned.clone();
        drop(pinned);
        assert_eq!(
            shared.history().unwrap().entries()[0].transaction(),
            TransactionId::new(1043_501)
        );
        assert_eq!(
            shared
                .objects::<Link532>()
                .unwrap()
                .get(Id::new(10))
                .unwrap()
                .unwrap()
                .value()
                .required
                .load()
                .unwrap()
                .label,
            "target-1"
        );
        drop(shared);
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn cont1054_source_backed_point_restores_retired_updated_and_unchanged_occurrences() {
    use cfmd::{Encryption, EncryptionKey, Storage};
    for (storage, encryption) in [
        (Storage::Directory, Encryption::None),
        (Storage::SingleFile, Encryption::None),
        (
            Storage::SingleFile,
            Encryption::aes256_gcm_siv(EncryptionKey::from_bytes([54; 32]).unwrap()),
        ),
    ] {
        let dir = path();
        std::fs::create_dir(&dir).unwrap();
        let file = dir.join("db");
        let db = cfmd::native::builder(&file)
            .storage(storage)
            .encryption(encryption.clone())
            .schema(Generated532::definition().unwrap())
            .create()
            .unwrap();
        let mut birth = db.plan().unwrap();
        for id in 1..=3 {
            birth.create_flat481(target(id)).unwrap();
        }
        db.commit_plan(&birth, TransactionId::new(1054_501))
            .unwrap();
        drop(birth);
        let old_revision = db.snapshot().unwrap().revision();
        let mut change = db.plan().unwrap();
        change.delete_flat481(Id::<Target532>::new(1)).unwrap();
        change
            .set_scalar(
                Id::<Target532>::new(2),
                |p| p.label(),
                "changed-2".to_owned(),
            )
            .unwrap();
        change.create_flat481(target(4)).unwrap();
        db.commit_plan(&change, TransactionId::new(1054_502))
            .unwrap();
        drop(change);
        let verify = |historical: &cfmd::HistoricalReadContext1043| {
            assert_eq!(historical.revision(), old_revision);
            let objects = historical.objects::<Target532>().unwrap();
            for id in 1..=3 {
                assert_eq!(
                    objects.get(Id::new(id)).unwrap().unwrap().value(),
                    &target(id)
                );
            }
            for missing in [4, 5, 999] {
                assert!(objects.get(Id::new(missing)).unwrap().is_none());
            }
            assert_eq!(
                objects
                    .all()
                    .unwrap()
                    .iter()
                    .map(|obj| obj.value().clone())
                    .collect::<Vec<_>>(),
                vec![target(1), target(2), target(3)]
            );
            assert_eq!(
                objects.patch473(Id::new(2)).unwrap_err().kind(),
                ErrorKind::PermissionDenied
            );
        };
        let old = db.at(old_revision).unwrap();
        verify(&old);
        let mut later = db.plan().unwrap();
        later
            .set_scalar(Id::<Target532>::new(3), |p| p.label(), "later-3".to_owned())
            .unwrap();
        later.create_flat481(target(5)).unwrap();
        db.commit_plan(&later, TransactionId::new(1054_503))
            .unwrap();
        drop(later);
        verify(&old);
        assert!(
            db.objects::<Target532>()
                .unwrap()
                .get(Id::new(1))
                .unwrap()
                .is_none()
        );
        assert_eq!(
            db.objects::<Target532>()
                .unwrap()
                .get(Id::new(2))
                .unwrap()
                .unwrap()
                .value()
                .label,
            "changed-2"
        );
        db.checkpoint_source_native466().unwrap();
        db.compact_obsolete_source_native938().unwrap();
        drop(db);
        verify(&old);
        let reopened = cfmd::native::builder(&file)
            .storage(storage)
            .encryption(encryption)
            .open()
            .unwrap();
        let cold = reopened.at(old_revision).unwrap();
        drop(reopened);
        verify(&cold);
        assert_eq!(cold.history().unwrap().entries().len(), 1);
        drop(cold);
        drop(old);
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn cont1066_exact_identity_point_enforces_full_footprint_even_on_absence() {
    use cfmd::{Object, Permission, PermissionSet, PrincipalId, Session, Storage};
    let dir = path();
    let db = cfmd::native::builder(&dir)
        .storage(Storage::Directory)
        .schema(Generated532::definition().unwrap())
        .create()
        .unwrap();
    let mut birth = db.plan().unwrap();
    birth.create_flat481(target(1)).unwrap();
    db.commit_plan(&birth, TransactionId::new(1066_501))
        .unwrap();
    drop(birth);
    let revision = db.snapshot().unwrap().revision();
    let mut next = db.plan().unwrap();
    next.set_scalar(Id::<Target532>::new(1), |p| p.label(), "new".to_owned())
        .unwrap();
    db.commit_plan(&next, TransactionId::new(1066_502)).unwrap();
    drop(next);
    let relation = Target532::relation_id();
    let field = db
        .snapshot()
        .unwrap()
        .schema()
        .unwrap()
        .relation(relation)
        .unwrap()
        .column_ids()[0];
    let partial = PermissionSet::new()
        .with(Permission::ModelRead)
        .with(Permission::HistoricalRead)
        .with(Permission::ReadField { relation, field });
    let full = PermissionSet::new()
        .with(Permission::ModelRead)
        .with(Permission::HistoricalRead)
        .with(Permission::ReadRelation(relation));
    let session = Session::new(PrincipalId::new(1066), partial.clone());
    let scoped = db.session(session.clone());
    let current = scoped.snapshot().unwrap().objects::<Target532>().unwrap();
    let historical = scoped.at(revision).unwrap().objects::<Target532>().unwrap();
    let context = scoped.context::<Generated532>().unwrap();
    for id in [1, 999] {
        assert_eq!(
            current.get(Id::new(id)).unwrap_err().kind(),
            ErrorKind::PermissionDenied
        );
        assert_eq!(
            historical.get(Id::new(id)).unwrap_err().kind(),
            ErrorKind::PermissionDenied
        );
        assert_eq!(
            context.targets.get(Id::new(id)).unwrap_err().kind(),
            ErrorKind::PermissionDenied
        );
    }
    session.refresh_permissions(full).unwrap();
    assert_eq!(
        current.get(Id::new(1)).unwrap().unwrap().value().label,
        "new"
    );
    assert_eq!(
        historical.get(Id::new(1)).unwrap().unwrap().value().label,
        "target-1"
    );
    assert_eq!(
        context.targets.get(Id::new(1)).unwrap().unwrap().label,
        "new"
    );
    assert!(current.get(Id::new(999)).unwrap().is_none());
    assert!(historical.get(Id::new(999)).unwrap().is_none());
    assert!(context.targets.get(Id::new(999)).unwrap().is_none());
    session.refresh_permissions(partial).unwrap();
    assert_eq!(
        current.get(Id::new(999)).unwrap_err().kind(),
        ErrorKind::PermissionDenied
    );
    assert_eq!(
        historical.get(Id::new(1)).unwrap_err().kind(),
        ErrorKind::PermissionDenied
    );
    session.revoke().unwrap();
    assert_eq!(
        context.targets.get(Id::new(1)).unwrap_err().kind(),
        ErrorKind::SessionRevoked
    );
    drop(context);
    drop(historical);
    drop(current);
    drop(scoped);
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}
