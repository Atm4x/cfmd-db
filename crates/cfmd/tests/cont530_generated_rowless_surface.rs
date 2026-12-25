use cfmd::__private::TransactionId;
use std::sync::atomic::{AtomicU64, Ordering};

use cfmd::{CfmdEntity, CfmdSchema, CommitOutcome, EntitySet, ErrorKind, Id};

#[derive(Clone, Debug, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont530.generated.owner", authoritative)]
struct Owner530 {
    #[cfmd(id)]
    id: Id<Owner530>,
    name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont530.generated.link", authoritative)]
struct Link530 {
    #[cfmd(id)]
    id: Id<Link530>,
    owner: cfmd::Ref<Owner530>,
}

#[derive(CfmdSchema)]
struct Generated530 {
    owners: EntitySet<Owner530>,
    links: EntitySet<Link530>,
}

#[derive(CfmdSchema)]
struct Partial530 {
    owners: EntitySet<Owner530>,
}

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let path = std::env::temp_dir().join(format!(
        "cfmd-cont530-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&path);
    path
}

#[test]
fn generated_rowless_surface_reads_and_writes_from_one_physical_scope() {
    let dir = path();
    let db = cfmd::native::builder(&dir)
        .storage(cfmd::Storage::Directory)
        .schema(Generated530::definition().unwrap())
        .create()
        .unwrap();
    let ctx = db
        .context::<Generated530>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(530_101))
        .unwrap();
    assert!(ctx.owners.get(Id::new(1)).unwrap().is_none());
    assert!(ctx.owners.all().unwrap().is_empty());
    ctx.add_in(
        |s| &s.owners,
        Owner530 {
            id: Id::new(1),
            name: "one".to_string(),
        },
    )
    .unwrap();
    ctx.add_in(
        |s| &s.owners,
        Owner530 {
            id: Id::new(2),
            name: "two".to_string(),
        },
    )
    .unwrap();
    assert_eq!(ctx.owners.count().unwrap(), 2);
    assert_eq!(ctx.owners.all().unwrap().len(), 2);
    assert_eq!(ctx.owners.require(Id::new(1)).unwrap().name, "one");
    assert_eq!(ctx.owners.query().unwrap().all().unwrap().len(), 2);
    assert!(matches!(
        ctx.commit().unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert!(matches!(
        ctx.commit().unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    drop(ctx);
    let edit = db
        .context::<Generated530>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(530_104))
        .unwrap();
    edit.set_in(
        |s| &s.owners,
        Id::new(1),
        |p| p.name(),
        "updated".to_string(),
    )
    .unwrap();
    assert_eq!(
        edit.owners.get(Id::new(1)).unwrap().unwrap().name,
        "updated"
    );
    edit.remove_id_in(|s| &s.owners, Id::new(2)).unwrap();
    assert_eq!(edit.owners.count().unwrap(), 1);
    assert!(matches!(
        edit.commit().unwrap(),
        CommitOutcome::Committed { .. }
    ));
    drop(edit);
    drop(db);
    let reopened = cfmd::native::builder(&dir)
        .storage(cfmd::Storage::Directory)
        .open()
        .unwrap();
    let live = reopened.context::<Generated530>().unwrap();
    assert_eq!(live.owners.count().unwrap(), 1);
    assert_eq!(live.owners.require(Id::new(1)).unwrap().name, "updated");
    assert!(live.owners.get(Id::new(2)).unwrap().is_none());
    drop(live);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn generated_rowless_rejects_foreign_collection_and_preserves_its_scope() {
    let dir = path();
    let db = cfmd::native::builder(&dir)
        .storage(cfmd::Storage::Directory)
        .schema(Generated530::definition().unwrap())
        .create()
        .unwrap();
    let first = db
        .context::<Partial530>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(530_102))
        .unwrap();
    let foreign = Box::leak(Box::new(db.context::<Partial530>().unwrap()));
    assert_eq!(
        first
            .add_in(
                |_| &foreign.owners,
                Owner530 {
                    id: Id::new(3),
                    name: "bad".into()
                }
            )
            .unwrap_err()
            .kind(),
        ErrorKind::ContractNotRepresentable
    );
    assert_eq!(
        first
            .set_in(|_| &foreign.owners, Id::new(3), |o| o.name(), "bad".into())
            .unwrap_err()
            .kind(),
        ErrorKind::ContractNotRepresentable
    );
    assert_eq!(
        first
            .remove_id_in(|_| &foreign.owners, Id::<Owner530>::new(3))
            .unwrap_err()
            .kind(),
        ErrorKind::ContractNotRepresentable
    );
    first
        .add_in(
            |s| &s.owners,
            Owner530 {
                id: Id::new(3),
                name: "good".into(),
            },
        )
        .unwrap();
    assert_eq!(first.owners.require(Id::new(3)).unwrap().name, "good");
    assert!(matches!(
        first.commit().unwrap(),
        CommitOutcome::Committed { .. }
    ));
    drop(first);
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn generated_rowless_reference_reads_bind_to_speculative_physical_world() {
    let dir = path();
    let db = cfmd::native::builder(&dir)
        .storage(cfmd::Storage::Directory)
        .schema(Generated530::definition().unwrap())
        .create()
        .unwrap();
    let birth = db
        .context::<Generated530>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(530_105))
        .unwrap();
    birth
        .add_in(
            |s| &s.owners,
            Owner530 {
                id: Id::new(5),
                name: "target".into(),
            },
        )
        .unwrap();
    birth.commit().unwrap();
    drop(birth);
    let ctx = db
        .context::<Generated530>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(530_103))
        .unwrap();
    ctx.add_in(
        |s| &s.links,
        Link530 {
            id: Id::new(6),
            owner: cfmd::Ref::new(Id::new(5)),
        },
    )
    .unwrap();
    let link = ctx.links.require(Id::new(6)).unwrap();
    assert_eq!(link.owner.load().unwrap().name, "target");
    assert_eq!(ctx.links.all().unwrap().len(), 1);
    assert!(matches!(
        ctx.commit().unwrap(),
        CommitOutcome::Committed { .. }
    ));
    drop(ctx);
    drop(db);
    let reopened = cfmd::native::builder(&dir)
        .storage(cfmd::Storage::Directory)
        .open()
        .unwrap();
    let ctx = reopened.context::<Generated530>().unwrap();
    assert_eq!(
        ctx.links
            .require(Id::new(6))
            .unwrap()
            .owner
            .load()
            .unwrap()
            .name,
        "target"
    );
    drop(ctx);
    drop(reopened);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn generated_collection_remains_on_its_pinned_physical_epoch_after_competing_commit() {
    let dir = path();
    let db = cfmd::native::builder(&dir)
        .storage(cfmd::Storage::Directory)
        .schema(Generated530::definition().unwrap())
        .create()
        .unwrap();
    let older = db
        .context::<Generated530>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(530_106))
        .unwrap();
    let newer = db
        .context::<Generated530>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(530_107))
        .unwrap();
    assert_eq!(older.owners.count().unwrap(), 0);
    newer
        .add_in(
            |s| &s.owners,
            Owner530 {
                id: Id::new(8),
                name: "newer".into(),
            },
        )
        .unwrap();
    newer.commit().unwrap();
    assert_eq!(older.owners.count().unwrap(), 0);
    assert!(older.owners.get(Id::new(8)).unwrap().is_none());
    older
        .add_in(
            |s| &s.owners,
            Owner530 {
                id: Id::new(9),
                name: "old".into(),
            },
        )
        .unwrap();
    assert_eq!(older.owners.count().unwrap(), 1);
    assert_eq!(older.commit().unwrap_err().kind(), ErrorKind::StaleRevision);
    let fresh = db.context::<Generated530>().unwrap();
    assert_eq!(fresh.owners.count().unwrap(), 1);
    assert!(fresh.owners.get(Id::new(9)).unwrap().is_none());
    assert_eq!(fresh.owners.require(Id::new(8)).unwrap().name, "newer");
    drop(fresh);
    drop(older);
    drop(newer);
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}
