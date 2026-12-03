use std::{fs, sync::atomic::{AtomicU64, Ordering}};

use cfmd::{CfmdEntity, CfmdSchema, CommitOutcome, full::Database as Database, EntitySet, ErrorKind, Id, Storage};
use cfmd::__private::TransactionId;

#[derive(Clone, Debug, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont535.source.authoritative", authoritative)]
struct Entity535 {
    #[cfmd(id)]
    id: Id<Entity535>,
    title: String,
}

#[derive(CfmdSchema)]
struct Authoritative535 {
    entities: EntitySet<Entity535>,
}

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont535-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

#[test]
fn rowless_authoritative_builder_issues_one_typed_physical_owner_and_recovers() {
    let path = path();
    let db = cfmd::native::builder(&path).storage(Storage::Directory)
        .create_authoritative::<Authoritative535>().unwrap();
    let ctx = db.context::<Authoritative535>().unwrap()
        .with_idempotency_key(TransactionId::new(535_1)).unwrap();
    ctx.add_in(|s| &s.entities, Entity535 { id: Id::new(1), title: "physical".into() }).unwrap();
    assert_eq!(ctx.entities.count().unwrap(), 1);
    assert!(matches!(ctx.commit().unwrap(), CommitOutcome::Committed { .. }));
    assert!(matches!(ctx.commit().unwrap(), CommitOutcome::AlreadyCommitted { .. }));
    drop(ctx);
    drop(db);
    let reopened = cfmd::native::builder(&path).storage(Storage::Directory).open().unwrap();
    assert_eq!(reopened.context::<Authoritative535>().unwrap()
        .entities.require(Id::new(1)).unwrap().title, "physical");
    drop(reopened);
    fs::remove_dir_all(path).unwrap();
}

#[test]
fn rowless_authoritative_schema_conflict_fails_without_creating_storage() {
    let path = path();
    let error = cfmd::native::builder(&path).storage(Storage::Directory)
        .schema(Authoritative535::definition().unwrap())
        .create_authoritative::<Authoritative535>().unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidSchema);
    assert!(!path.exists());
}

#[test]
fn full_and_rowless_authoritative_builders_keep_explicit_separate_owner_types() {
    let full_path = path();
    let native_path = path();
    let full: Database = Database::builder(&full_path).storage(Storage::Directory)
        .create_authoritative::<Authoritative535>().unwrap();
    let native = cfmd::native::builder(&native_path)
        .storage(Storage::Directory)
        .create_authoritative::<Authoritative535>().unwrap();
    assert!(full.context::<Authoritative535>().is_ok());
    assert!(native.context::<Authoritative535>().is_ok());
    drop(full);
    drop(native);
    fs::remove_dir_all(full_path).unwrap();
    fs::remove_dir_all(native_path).unwrap();
}
