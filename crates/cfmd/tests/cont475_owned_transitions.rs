use std::sync::atomic::{AtomicU64, Ordering};
use cfmd::{CfmdEntity, full::Database as Database, Id, OwnedMany, Object, Schema};
use cfmd::__private::{RowCodec, TransactionId};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont475.owned.target", authoritative)]
struct Item475 {
    #[cfmd(id)] id: Id<Item475>,
    name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont475.owned.cascade", authoritative)]
struct CascadeOwner475 {
    #[cfmd(id)] id: Id<CascadeOwner475>,
    #[cfmd(orphan = "delete")]
    children: OwnedMany<Item475>,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont475.owned.keep", authoritative)]
struct KeepOwner475 {
    #[cfmd(id)] id: Id<KeepOwner475>,
    children: OwnedMany<Item475>,
}

fn initial() -> (cfmd::SourceNativeDatabase466, std::path::PathBuf) {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let path = std::env::temp_dir().join(format!("cfmd-cont475-{}-{}",
        std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    std::fs::create_dir_all(&path).unwrap();
    let full = Database::create(&path, Schema::builder()
        .object::<Item475>().object::<CascadeOwner475>()
        .object::<KeepOwner475>().build().unwrap()).unwrap();
    let mut plan = full.plan().unwrap();
    for id in [1, 2] {
        plan.create_object(Item475::relation_id(), Item475 {
            id: Id::new(id), name: format!("item-{id}"),
        }.into_row()).unwrap();
    }
    for id in [10, 11] {
        plan.create_object(CascadeOwner475::relation_id(), CascadeOwner475 {
            id: Id::new(id), children: OwnedMany::empty(),
        }.into_row()).unwrap();
    }
    plan.create_object(KeepOwner475::relation_id(), KeepOwner475 {
        id: Id::new(20), children: OwnedMany::empty(),
    }.into_row()).unwrap();
    full.commit_plan(&plan, TransactionId::new(475_100)).unwrap();
    drop(plan);
    full.checkpoint_for_source_handoff470().unwrap();
    (full.into_source_native_authority470().unwrap(), path)
}

#[test]
fn source_owned_attach_transfer_maintains_exclusive_owner_and_pinned_snapshot() {
    let (db, path) = initial();
    let old = db.snapshot().unwrap().detach_source_native468().unwrap();
    let owners = old.source_objects469::<CascadeOwner475>().unwrap();
    let initial = owners.stage_owned_edge475::<Item475>("children", Id::new(1),
        None, Some(Id::new(10))).unwrap();
    db.commit_source_owned_edge475(TransactionId::new(475_101), initial).unwrap();
    assert_eq!(db.objects::<CascadeOwner475>().unwrap().get(Id::new(10)).unwrap()
        .unwrap().value().children.count().unwrap(), 1);
    assert_eq!(owners.get(Id::new(10)).unwrap().unwrap()
        .value().children.count().unwrap(), 0);
    assert!(db.objects::<KeepOwner475>().unwrap().stage_owned_edge475::<Item475>(
        "children", Id::new(1), None, Some(Id::new(20))).is_err());
    assert!(db.objects::<CascadeOwner475>().unwrap().stage_owned_edge475::<Item475>(
        "children", Id::new(1), Some(Id::new(11)), Some(Id::new(10))).is_err());
    assert!(db.objects::<CascadeOwner475>().unwrap().stage_owned_edge475::<Item475>(
        "children", Id::new(1), Some(Id::new(10)), None).is_err());
    let current = db.objects::<CascadeOwner475>().unwrap();
    let transfer = current.stage_owned_edge475::<Item475>("children", Id::new(1),
        Some(Id::new(10)), Some(Id::new(11))).unwrap();
    db.commit_source_owned_edge475(TransactionId::new(475_102), transfer).unwrap();
    assert_eq!(db.objects::<CascadeOwner475>().unwrap().get(Id::new(10)).unwrap()
        .unwrap().value().children.count().unwrap(), 0);
    assert_eq!(db.objects::<CascadeOwner475>().unwrap().get(Id::new(11)).unwrap()
        .unwrap().value().children.count().unwrap(), 1);
    assert!(db.objects::<Item475>().unwrap().get(Id::new(1)).unwrap().is_some());
    db.checkpoint_source_native466().unwrap();
    drop(db);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert_eq!(reopened.objects::<CascadeOwner475>().unwrap().get(Id::new(11))
        .unwrap().unwrap().value().children.count().unwrap(), 1);
    assert_eq!(owners.get(Id::new(10)).unwrap().unwrap()
        .value().children.count().unwrap(), 0);
    drop(reopened); drop(current); drop(owners); drop(old);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn source_owned_keep_detach_preserves_target_and_rejects_cross_owner() {
    let (db, path) = initial();
    let keep = db.objects::<KeepOwner475>().unwrap();
    let attach = keep.stage_owned_edge475::<Item475>("children", Id::new(2),
        None, Some(Id::new(20))).unwrap();
    db.commit_source_owned_edge475(TransactionId::new(475_103), attach).unwrap();
    assert!(db.objects::<CascadeOwner475>().unwrap().stage_owned_edge475::<Item475>(
        "children", Id::new(2), None, Some(Id::new(10))).is_err());
    let keep = db.objects::<KeepOwner475>().unwrap();
    let detach = keep.stage_owned_edge475::<Item475>("children", Id::new(2),
        Some(Id::new(20)), None).unwrap();
    db.commit_source_owned_edge475(TransactionId::new(475_104), detach).unwrap();
    assert!(db.objects::<Item475>().unwrap().get(Id::new(2)).unwrap().is_some());
    assert_eq!(db.objects::<KeepOwner475>().unwrap().get(Id::new(20)).unwrap()
        .unwrap().value().children.count().unwrap(), 0);
    drop(keep); drop(db);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn source_owned_stale_and_foreign_owner_fail_closed() {
    let (db, path) = initial();
    let (other, other_path) = initial();
    let pinned = db.objects::<CascadeOwner475>().unwrap();
    let stale = pinned.stage_owned_edge475::<Item475>("children", Id::new(1),
        None, Some(Id::new(10))).unwrap();
    let foreign = other.objects::<CascadeOwner475>().unwrap()
        .stage_owned_edge475::<Item475>("children", Id::new(1), None,
            Some(Id::new(10))).unwrap();
    assert!(db.commit_source_owned_edge475(TransactionId::new(475_105), foreign).is_err());
    let first = pinned.stage_owned_edge475::<Item475>("children", Id::new(2),
        None, Some(Id::new(10))).unwrap();
    db.commit_source_owned_edge475(TransactionId::new(475_106), first).unwrap();
    assert!(db.commit_source_owned_edge475(TransactionId::new(475_107), stale).is_err());
    assert!(db.objects::<CascadeOwner475>().unwrap().stage_owned_edge475::<Item475>(
        "children", Id::new(200), None, Some(Id::new(10))).is_err());
    assert!(db.objects::<CascadeOwner475>().unwrap().stage_owned_edge475::<Item475>(
        "children", Id::new(1), None, Some(Id::new(200))).is_err());
    drop(pinned); drop(db); drop(other);
    std::fs::remove_dir_all(path).unwrap();
    std::fs::remove_dir_all(other_path).unwrap();
}
