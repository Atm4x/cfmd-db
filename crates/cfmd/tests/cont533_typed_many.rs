use cfmd::__private::TransactionId;
use cfmd::{
    CfmdEntity, CfmdSchema, EntitySet, ErrorKind, Id, Many, OwnedMany, SourceNativeDatabase466,
};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont533.target", authoritative)]
struct Target533 {
    #[cfmd(id)]
    id: Id<Target533>,
    label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont533.owner", authoritative)]
struct Owner533 {
    #[cfmd(id)]
    id: Id<Owner533>,
    members: Many<Target533>,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont533.exclusive", authoritative)]
struct Exclusive533 {
    #[cfmd(id)]
    id: Id<Exclusive533>,
    #[cfmd(orphan = "delete")]
    members: OwnedMany<Target533>,
}

#[derive(CfmdSchema)]
struct Model533 {
    targets: EntitySet<Target533>,
    owners: EntitySet<Owner533>,
    exclusives: EntitySet<Exclusive533>,
}

fn directory() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let path = std::env::temp_dir().join(format!(
        "cfmd-cont533-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&path);
    path
}

fn setup() -> (SourceNativeDatabase466, std::path::PathBuf) {
    let path = directory();
    let db = cfmd::native::builder(&path)
        .storage(cfmd::Storage::Directory)
        .schema(Model533::definition().unwrap())
        .create()
        .unwrap();
    let mut plan = db.plan().unwrap();
    for id in [1, 2, 3] {
        plan.create_flat481(Target533 {
            id: Id::new(id),
            label: format!("t{id}"),
        })
        .unwrap();
    }
    plan.create_flat481(Owner533 {
        id: Id::new(10),
        members: Many::empty(),
    })
    .unwrap();
    db.commit_plan(&plan, TransactionId::new(533_001)).unwrap();
    (db, path)
}

#[test]
fn typed_nonowning_many_attach_detach_and_wal_reopen() {
    let (db, path) = setup();
    let context = db
        .context::<Model533>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(533_002))
        .unwrap();
    assert_eq!(context.targets.count().unwrap(), 3);
    context
        .attach_many(Id::<Owner533>::new(10), "members", Id::<Target533>::new(1))
        .unwrap();
    assert!(
        context
            .attach_many(
                Id::<Owner533>::new(10),
                "members",
                Id::<Target533>::new(404)
            )
            .is_err()
    );
    context
        .attach_many(Id::<Owner533>::new(10), "members", Id::<Target533>::new(2))
        .unwrap();
    context.commit().unwrap();
    drop(context);
    let owner = db
        .context::<Model533>()
        .unwrap()
        .owners
        .require(Id::new(10))
        .unwrap();
    assert_eq!(owner.members.count().unwrap(), 2);
    drop(owner);
    let context = db
        .context::<Model533>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(533_003))
        .unwrap();
    context
        .detach_many(Id::<Owner533>::new(10), "members", Id::<Target533>::new(1))
        .unwrap();
    assert!(
        context
            .detach_many(Id::<Owner533>::new(10), "members", Id::<Target533>::new(1))
            .is_err()
    );
    context.commit().unwrap();
    drop(context);
    drop(db);
    let reopened = cfmd::native::builder(&path)
        .storage(cfmd::Storage::Directory)
        .open()
        .unwrap();
    let owner = reopened
        .context::<Model533>()
        .unwrap()
        .owners
        .require(Id::new(10))
        .unwrap();
    assert_eq!(owner.members.load().unwrap().len(), 1);
    assert_eq!(owner.members.load().unwrap()[0].id.raw(), 2);
    drop(owner);
    drop(reopened);
    std::fs::remove_dir_all(&path).unwrap();
}

#[test]
fn typed_newborn_owned_exclusivity_and_no_partial_stage() {
    let (db, path) = setup();
    let context = db
        .context::<Model533>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(533_004))
        .unwrap();
    context
        .add(Exclusive533 {
            id: Id::new(30),
            members: OwnedMany::empty(),
        })
        .unwrap();
    context
        .add(Exclusive533 {
            id: Id::new(31),
            members: OwnedMany::empty(),
        })
        .unwrap();
    context
        .attach_newborn_owned(
            Id::<Exclusive533>::new(30),
            "members",
            Id::<Target533>::new(1),
        )
        .unwrap();
    assert_eq!(
        context
            .attach_newborn_owned(
                Id::<Exclusive533>::new(31),
                "members",
                Id::<Target533>::new(1)
            )
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidPlan
    );
    context
        .attach_newborn_owned(
            Id::<Exclusive533>::new(31),
            "members",
            Id::<Target533>::new(2),
        )
        .unwrap();
    context.commit().unwrap();
    drop(context);
    drop(db);
    let reopened = cfmd::native::builder(&path)
        .storage(cfmd::Storage::Directory)
        .open()
        .unwrap();
    let context = reopened.context::<Model533>().unwrap();
    assert_eq!(
        context
            .exclusives
            .require(Id::new(30))
            .unwrap()
            .members
            .count()
            .unwrap(),
        1
    );
    assert_eq!(
        context
            .exclusives
            .require(Id::new(31))
            .unwrap()
            .members
            .count()
            .unwrap(),
        1
    );
    drop(context);
    drop(reopened);
    std::fs::remove_dir_all(&path).unwrap();
}

#[test]
fn typed_newborn_nonowning_rejects_stale_and_undeclared_edges() {
    let (db, path) = setup();
    let context = db
        .context::<Model533>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(533_005))
        .unwrap();
    context
        .add(Owner533 {
            id: Id::new(11),
            members: Many::empty(),
        })
        .unwrap();
    context
        .attach_newborn_many(Id::<Owner533>::new(11), "members", Id::<Target533>::new(3))
        .unwrap();
    assert!(
        context
            .attach_newborn_many(Id::<Owner533>::new(11), "missing", Id::<Target533>::new(1))
            .is_err()
    );
    context.commit().unwrap();
    let stale = db
        .context::<Model533>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(533_006))
        .unwrap();
    stale
        .attach_many(Id::<Owner533>::new(10), "members", Id::<Target533>::new(1))
        .unwrap();
    let mut competitor = db.plan().unwrap();
    competitor
        .create_flat481(Target533 {
            id: Id::new(999),
            label: "extra".into(),
        })
        .unwrap();
    db.commit_plan(&competitor, TransactionId::new(533_007))
        .unwrap();
    assert!(stale.commit().is_err());
    drop(stale);
    drop(context);
    drop(db);
    std::fs::remove_dir_all(&path).unwrap();
}
