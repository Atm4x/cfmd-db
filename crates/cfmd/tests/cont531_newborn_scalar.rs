use std::sync::atomic::{AtomicU64, Ordering};

use cfmd::__private::TransactionId;
use cfmd::{CfmdEntity, CfmdSchema, CommitOutcome, EntitySet, ErrorKind, Id};

#[derive(Clone, Debug, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont531.newborn.owner", authoritative)]
struct Owner531 {
    #[cfmd(id)]
    id: Id<Owner531>,
    name: String,
    score: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont531.newborn.link", authoritative)]
struct Link531 {
    #[cfmd(id)]
    id: Id<Link531>,
    target: cfmd::Ref<Owner531>,
}

#[derive(CfmdSchema)]
struct Generated531 {
    owners: EntitySet<Owner531>,
    links: EntitySet<Link531>,
}

fn directory() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let path = std::env::temp_dir().join(format!(
        "cfmd-cont531-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&path);
    path
}

#[test]
fn newborn_fields_coalesce_into_one_carrier_birth_and_recover_from_wal() {
    let dir = directory();
    let db = cfmd::native::builder(&dir)
        .storage(cfmd::Storage::Directory)
        .schema(Generated531::definition().unwrap())
        .create()
        .unwrap();
    let ctx = db
        .context::<Generated531>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(531_101))
        .unwrap();
    ctx.add_in(
        |s| &s.owners,
        Owner531 {
            id: Id::new(1),
            name: "original".into(),
            score: 1,
        },
    )
    .unwrap();
    ctx.set_in(
        |s| &s.owners,
        Id::new(1),
        |p| p.name(),
        "updated".to_string(),
    )
    .unwrap();
    ctx.set_in(|s| &s.owners, Id::new(1), |p| p.score(), 22_i64)
        .unwrap();
    let speculative = ctx.owners.require(Id::new(1)).unwrap();
    assert_eq!((&*speculative.name, speculative.score), ("updated", 22));
    assert_eq!(ctx.owners.count().unwrap(), 1);
    assert!(matches!(
        ctx.commit().unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert!(matches!(
        ctx.commit().unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    drop(ctx);
    drop(db);
    let db = cfmd::native::builder(&dir)
        .storage(cfmd::Storage::Directory)
        .open()
        .unwrap();
    let fresh = db.context::<Generated531>().unwrap();
    let owner = fresh.owners.require(Id::new(1)).unwrap();
    assert_eq!((owner.name.as_str(), owner.score), ("updated", 22));
    assert_eq!(fresh.owners.count().unwrap(), 1);
    drop(fresh);
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn rejected_newborn_scalar_patch_preserves_staged_effect_and_speculative_world() {
    let dir = directory();
    let db = cfmd::native::builder(&dir)
        .storage(cfmd::Storage::Directory)
        .schema(Generated531::definition().unwrap())
        .create()
        .unwrap();
    let ctx = db
        .context::<Generated531>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(531_102))
        .unwrap();
    ctx.add(Owner531 {
        id: Id::new(2),
        name: "stable".into(),
        score: 7,
    })
    .unwrap();
    assert_eq!(
        ctx.set(
            Id::new(2),
            |p: &<Owner531 as cfmd::Object>::Proxy| p.name(),
            "stable".to_string()
        )
        .unwrap_err()
        .kind(),
        ErrorKind::InvalidPlan
    );
    assert_eq!(ctx.owners.require(Id::new(2)).unwrap().name, "stable");
    ctx.set(
        Id::new(2),
        |p: &<Owner531 as cfmd::Object>::Proxy| p.score(),
        8_i64,
    )
    .unwrap();
    assert_eq!(ctx.owners.require(Id::new(2)).unwrap().score, 8);
    assert!(matches!(
        ctx.commit().unwrap(),
        CommitOutcome::Committed { .. }
    ));
    drop(ctx);
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn competing_writer_cannot_rebase_stale_newborn_with_scalar_edits() {
    let dir = directory();
    let db = cfmd::native::builder(&dir)
        .storage(cfmd::Storage::Directory)
        .schema(Generated531::definition().unwrap())
        .create()
        .unwrap();
    let older = db
        .context::<Generated531>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(531_103))
        .unwrap();
    let newer = db
        .context::<Generated531>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(531_104))
        .unwrap();
    older
        .add(Owner531 {
            id: Id::new(3),
            name: "old".into(),
            score: 1,
        })
        .unwrap();
    older
        .set(
            Id::new(3),
            |p: &<Owner531 as cfmd::Object>::Proxy| p.score(),
            99_i64,
        )
        .unwrap();
    newer
        .add(Owner531 {
            id: Id::new(3),
            name: "winner".into(),
            score: 3,
        })
        .unwrap();
    assert!(matches!(
        newer.commit().unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert_eq!(older.commit().unwrap_err().kind(), ErrorKind::StaleRevision);
    let fresh = db.context::<Generated531>().unwrap();
    let live = fresh.owners.require(Id::new(3)).unwrap();
    assert_eq!((live.name.as_str(), live.score), ("winner", 3));
    drop(fresh);
    drop(older);
    drop(newer);
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn newborn_direct_ref_target_uses_same_plan_carrier_birth_and_wal() {
    let dir = directory();
    let db = cfmd::native::builder(&dir)
        .storage(cfmd::Storage::Directory)
        .schema(Generated531::definition().unwrap())
        .create()
        .unwrap();
    let ctx = db
        .context::<Generated531>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(531_105))
        .unwrap();
    ctx.add_in(
        |s| &s.owners,
        Owner531 {
            id: Id::new(12),
            name: "newborn".into(),
            score: 4,
        },
    )
    .unwrap();
    ctx.set_in(|s| &s.owners, Id::new(12), |p| p.score(), 5_i64)
        .unwrap();
    ctx.add_in(
        |s| &s.links,
        Link531 {
            id: Id::new(13),
            target: cfmd::Ref::new(Id::new(12)),
        },
    )
    .unwrap();
    let link = ctx.links.require(Id::new(13)).unwrap();
    assert_eq!(link.target.load().unwrap().score, 5);
    assert!(matches!(
        ctx.commit().unwrap(),
        CommitOutcome::Committed { .. }
    ));
    drop(ctx);
    drop(db);
    let db = cfmd::native::builder(&dir)
        .storage(cfmd::Storage::Directory)
        .open()
        .unwrap();
    let ctx = db.context::<Generated531>().unwrap();
    assert_eq!(
        ctx.links
            .require(Id::new(13))
            .unwrap()
            .target
            .load()
            .unwrap()
            .score,
        5
    );
    assert_eq!(ctx.owners.count().unwrap(), 1);
    drop(ctx);
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn staged_link_birth_with_absent_target_is_rejected_without_poisoning_scope() {
    let dir = directory();
    let db = cfmd::native::builder(&dir)
        .storage(cfmd::Storage::Directory)
        .schema(Generated531::definition().unwrap())
        .create()
        .unwrap();
    let ctx = db
        .context::<Generated531>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(531_106))
        .unwrap();
    assert_eq!(
        ctx.add(Link531 {
            id: Id::new(1),
            target: cfmd::Ref::new(Id::new(99)),
        })
        .unwrap_err()
        .kind(),
        ErrorKind::NotFound
    );
    assert_eq!(ctx.links.count().unwrap(), 0);
    ctx.add(Owner531 {
        id: Id::new(99),
        name: "safe".into(),
        score: 3,
    })
    .unwrap();
    ctx.add(Link531 {
        id: Id::new(1),
        target: cfmd::Ref::new(Id::new(99)),
    })
    .unwrap();
    assert_eq!(
        ctx.links
            .require(Id::new(1))
            .unwrap()
            .target
            .load()
            .unwrap()
            .name,
        "safe"
    );
    assert!(matches!(
        ctx.commit().unwrap(),
        CommitOutcome::Committed { .. }
    ));
    drop(ctx);
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cont1702_lazy_stage_view_preserves_captured_prefix_and_exact_death() {
    let dir = directory();
    let db = cfmd::native::builder(&dir)
        .storage(cfmd::Storage::Directory)
        .schema(Generated531::definition().unwrap())
        .create()
        .unwrap();
    let query = cfmd::dynamic::Query::scan(<Owner531 as cfmd::Object>::relation_id());
    let owner = |n: u128| Owner531 {
        id: Id::new(n),
        name: format!("owner-{n}"),
        score: n as i64,
    };
    let mut scope = db.scope488().unwrap();
    for n in 1..=32 {
        scope
            .stage(|p, _| p.create_flat481(owner(n)).map(|_| ()))
            .unwrap();
    }
    let old_view = scope.read();
    assert!(
        scope
            .stage(|p, _| {
                p.create_flat481(owner(99))?;
                p.create_flat481(owner(1))?;
                Ok(())
            })
            .is_err()
    );
    assert_eq!(scope.preview().unwrap().inserted_occurrences, 32);
    scope
        .stage(|p, read| {
            assert_eq!(read.observe489(&query)?.rows().len(), 32);
            p.create_flat481(owner(33))?;
            Ok(())
        })
        .unwrap();
    assert_eq!(scope.observation_count489(), 1);
    assert_eq!(old_view.execute(&query).unwrap().rows().len(), 32);
    assert_eq!(scope.execute(&query).unwrap().rows().len(), 33);
    assert!(matches!(
        scope.commit(&db, TransactionId::new(1_702_001)).unwrap(),
        CommitOutcome::Committed { .. }
    ));
    let mut next = db.scope488().unwrap();
    next.stage(|p, _| {
        p.delete_flat481::<Owner531>(Id::new(2))?;
        p.create_flat481(owner(34))?;
        Ok(())
    })
    .unwrap();
    let preview = next.preview().unwrap();
    assert_eq!(
        (preview.inserted_occurrences, preview.removed_occurrences),
        (1, 1)
    );
    assert!(
        next.read()
            .get_flat490::<Owner531>(Id::new(2))
            .unwrap()
            .is_none()
    );
    assert_eq!(
        next.read()
            .get_flat490::<Owner531>(Id::new(34))
            .unwrap()
            .unwrap()
            .score,
        34
    );
    assert!(matches!(
        next.commit(&db, TransactionId::new(1_702_002)).unwrap(),
        CommitOutcome::Committed { .. }
    ));
    drop(next);
    drop(scope);
    drop(old_view);
    drop(db);
    let reopened = cfmd::native::builder(&dir)
        .storage(cfmd::Storage::Directory)
        .open()
        .unwrap();
    let plan = reopened.scope488().unwrap();
    assert_eq!(plan.execute(&query).unwrap().rows().len(), 33);
    assert!(
        plan.read()
            .get_flat490::<Owner531>(Id::new(2))
            .unwrap()
            .is_none()
    );
    assert_eq!(
        plan.read()
            .get_flat490::<Owner531>(Id::new(34))
            .unwrap()
            .unwrap()
            .score,
        34
    );
    drop(plan);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}
