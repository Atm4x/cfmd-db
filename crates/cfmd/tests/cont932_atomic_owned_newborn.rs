use cfmd::__private::TransactionId;
use cfmd::{CfmdEntity, CfmdSchema, CommitOutcome, EntitySet, Id, OwnedMany, Storage};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont932.target", authoritative)]
struct Target932 {
    #[cfmd(id)]
    id: Id<Target932>,
    label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont932.owner", authoritative)]
struct Owner932 {
    #[cfmd(id)]
    id: Id<Owner932>,
    #[cfmd(orphan = "delete")]
    members: OwnedMany<Target932>,
}

#[derive(CfmdSchema)]
struct Model932 {
    owners: EntitySet<Owner932>,
    targets: EntitySet<Target932>,
}

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont932-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

#[test]
fn one_wal_publishes_newborn_parent_child_and_owned_link_atomically() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = cfmd::native::builder(&path)
            .storage(storage)
            .schema(Model932::definition().unwrap())
            .create()
            .unwrap();
        let tx = TransactionId::new(932_001);
        let context = db
            .context::<Model932>()
            .unwrap()
            .with_idempotency_key(tx)
            .unwrap();
        context
            .add(Owner932 {
                id: Id::new(10),
                members: OwnedMany::empty(),
            })
            .unwrap();
        context
            .add(Target932 {
                id: Id::new(11),
                label: "newborn".into(),
            })
            .unwrap();
        context
            .attach_newborn_owned(Id::<Owner932>::new(10), "members", Id::<Target932>::new(11))
            .unwrap();
        assert!(matches!(
            context.commit().unwrap(),
            CommitOutcome::Committed { .. }
        ));
        assert!(matches!(
            context.commit().unwrap(),
            CommitOutcome::AlreadyCommitted { .. }
        ));
        drop(context);
        assert_eq!(
            db.context::<Model932>()
                .unwrap()
                .owners
                .require(Id::new(10))
                .unwrap()
                .members
                .load()
                .unwrap()
                .len(),
            1
        );
        let history = db.snapshot().unwrap().native_history528().unwrap();
        assert_eq!(history.entries().len(), 1);
        drop(db);
        let reopened = cfmd::native::builder(&path)
            .storage(storage)
            .open()
            .unwrap();
        assert_eq!(
            reopened
                .context::<Model932>()
                .unwrap()
                .owners
                .require(Id::new(10))
                .unwrap()
                .members
                .load()
                .unwrap()[0]
                .label,
            "newborn"
        );
        assert_eq!(
            reopened
                .snapshot()
                .unwrap()
                .native_history528()
                .unwrap()
                .entries()
                .len(),
            1
        );
        drop(reopened);
        match storage {
            Storage::Directory => std::fs::remove_dir_all(path).unwrap(),
            Storage::SingleFile => {
                std::fs::remove_file(&path).unwrap();
                let wal = path.with_extension("cfmw");
                if wal.exists() {
                    std::fs::remove_file(wal).unwrap();
                }
            }
            Storage::Auto => unreachable!(),
        }
    }
}

#[test]
fn two_newborn_owners_cannot_take_one_newborn_target_in_one_plan() {
    let path = path();
    let db = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .schema(Model932::definition().unwrap())
        .create()
        .unwrap();
    let context = db
        .context::<Model932>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(932_002))
        .unwrap();
    context
        .add(Owner932 {
            id: Id::new(20),
            members: OwnedMany::empty(),
        })
        .unwrap();
    context
        .add(Owner932 {
            id: Id::new(21),
            members: OwnedMany::empty(),
        })
        .unwrap();
    context
        .add(Target932 {
            id: Id::new(22),
            label: "target".into(),
        })
        .unwrap();
    context
        .attach_newborn_owned(Id::<Owner932>::new(20), "members", Id::<Target932>::new(22))
        .unwrap();
    assert!(
        context
            .attach_newborn_owned(Id::<Owner932>::new(21), "members", Id::<Target932>::new(22))
            .is_err()
    );
    context.commit().unwrap();
    assert_eq!(
        db.context::<Model932>()
            .unwrap()
            .owners
            .require(Id::new(20))
            .unwrap()
            .members
            .count()
            .unwrap(),
        1
    );
    assert_eq!(
        db.context::<Model932>()
            .unwrap()
            .owners
            .require(Id::new(21))
            .unwrap()
            .members
            .count()
            .unwrap(),
        0
    );
    drop(context);
    drop(db);
    std::fs::remove_dir_all(path).unwrap();
}
