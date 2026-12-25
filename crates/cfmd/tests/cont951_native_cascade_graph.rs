use cfmd::__private::TransactionId;
use cfmd::{
    CfmdEntity, CfmdSchema, CommitOutcome, Database, EntitySet, ErrorKind, Id, Many, OwnedMany,
    Storage,
};
use cfmd::{Object, Permission, PermissionSet, PrincipalId, Session};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont951.cascade.leaf", authoritative)]
struct Leaf951 {
    #[cfmd(id)]
    id: Id<Leaf951>,
    value: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont951.cascade.branch", authoritative)]
struct Branch951 {
    #[cfmd(id)]
    id: Id<Branch951>,
    #[cfmd(orphan = "delete")]
    leaves: OwnedMany<Leaf951>,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont951.cascade.root", authoritative)]
struct Root951 {
    #[cfmd(id)]
    id: Id<Root951>,
    #[cfmd(orphan = "delete")]
    branches: OwnedMany<Branch951>,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont951.cascade.keep", authoritative)]
struct KeepRoot951 {
    #[cfmd(id)]
    id: Id<KeepRoot951>,
    branches: OwnedMany<Branch951>,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont951.cascade.watcher", authoritative)]
struct Watcher951 {
    #[cfmd(id)]
    id: Id<Watcher951>,
    leaves: Many<Leaf951>,
}

#[derive(CfmdSchema)]
struct ModelCascade951 {
    leaves: EntitySet<Leaf951>,
    branches: EntitySet<Branch951>,
    roots: EntitySet<Root951>,
    keep: EntitySet<KeepRoot951>,
    watchers: EntitySet<Watcher951>,
}

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont951-cascade-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}
fn cleanup(path: &std::path::Path, storage: Storage) {
    match storage {
        Storage::Directory => std::fs::remove_dir_all(path).unwrap(),
        Storage::SingleFile => {
            std::fs::remove_file(path).unwrap();
            let wal = path.with_extension("cfmw");
            if wal.exists() {
                std::fs::remove_file(wal).unwrap();
            }
        }
        Storage::Auto => unreachable!(),
    }
}
fn populate(db: &Database) {
    let seed = db
        .context::<ModelCascade951>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(951_701))
        .unwrap();
    seed.roots
        .add(Root951 {
            id: Id::new(1),
            branches: OwnedMany::new([Branch951 {
                id: Id::new(2),
                leaves: OwnedMany::new([
                    Leaf951 {
                        id: Id::new(3),
                        value: 30,
                    },
                    Leaf951 {
                        id: Id::new(4),
                        value: 40,
                    },
                ]),
            }]),
        })
        .unwrap();
    seed.keep
        .add(KeepRoot951 {
            id: Id::new(5),
            branches: OwnedMany::new([Branch951 {
                id: Id::new(6),
                leaves: OwnedMany::new([Leaf951 {
                    id: Id::new(7),
                    value: 70,
                }]),
            }]),
        })
        .unwrap();
    seed.watchers
        .add(Watcher951 {
            id: Id::new(8),
            leaves: Many::empty(),
        })
        .unwrap();
    seed.commit().unwrap();
}

#[test]
fn nested_owned_orphan_closure_retires_all_descendants_without_touching_other_roots() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = Database::builder(&path)
            .storage(storage)
            .create_authoritative::<ModelCascade951>()
            .unwrap();
        populate(&db);
        let scope = db
            .context::<ModelCascade951>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(951_702))
            .unwrap();
        scope
            .roots
            .delete_owned_orphan::<Branch951>(Id::new(1), "branches", Id::new(2))
            .unwrap();
        assert!(scope.branches.get(Id::new(2)).unwrap().is_none());
        for id in [3, 4] {
            assert!(scope.leaves.get(Id::new(id)).unwrap().is_none());
        }
        assert!(
            scope
                .roots
                .require(Id::new(1))
                .unwrap()
                .branches
                .load()
                .unwrap()
                .is_empty()
        );
        assert!(matches!(
            scope.commit().unwrap(),
            CommitOutcome::Committed { .. }
        ));
        drop(scope);
        drop(db);
        let reopened = Database::builder(&path).storage(storage).open().unwrap();
        let read = reopened.context::<ModelCascade951>().unwrap();
        assert!(read.branches.get(Id::new(2)).unwrap().is_none());
        assert_eq!(read.branches.count().unwrap(), 1);
        assert_eq!(read.leaves.count().unwrap(), 1);
        assert_eq!(read.leaves.require(Id::new(7)).unwrap().value, 70);
        drop(read);
        drop(reopened);
        cleanup(&path, storage);
    }
}

#[test]
fn keep_policy_root_delete_leaves_its_branch_and_descendants_alive() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = Database::builder(&path)
            .storage(storage)
            .create_authoritative::<ModelCascade951>()
            .unwrap();
        populate(&db);
        let scope = db
            .context::<ModelCascade951>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(951_703))
            .unwrap();
        scope.keep.delete_graph(Id::new(5)).unwrap();
        assert!(scope.keep.get(Id::new(5)).unwrap().is_none());
        assert!(scope.branches.get(Id::new(6)).unwrap().is_some());
        assert!(scope.leaves.get(Id::new(7)).unwrap().is_some());
        assert!(matches!(
            scope.commit().unwrap(),
            CommitOutcome::Committed { .. }
        ));
        drop(scope);
        drop(db);
        let reopened = Database::builder(&path).storage(storage).open().unwrap();
        let read = reopened.context::<ModelCascade951>().unwrap();
        assert!(read.keep.get(Id::new(5)).unwrap().is_none());
        assert_eq!(
            read.branches
                .require(Id::new(6))
                .unwrap()
                .leaves
                .load()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(read.leaves.require(Id::new(7)).unwrap().value, 70);
        drop(read);
        drop(reopened);
        cleanup(&path, storage);
    }
}

fn cascade_permissions951() -> PermissionSet {
    let owner_relation = Root951::many_fields()
        .into_iter()
        .find(|field| field.name() == "branches")
        .unwrap()
        .relation();
    let branch_relation = Branch951::many_fields()
        .into_iter()
        .find(|field| field.name() == "leaves")
        .unwrap()
        .relation();
    let keep_relation = KeepRoot951::many_fields()
        .into_iter()
        .find(|field| field.name() == "branches")
        .unwrap()
        .relation();
    let watcher_relation = Watcher951::many_fields()
        .into_iter()
        .find(|field| field.name() == "leaves")
        .unwrap()
        .relation();
    PermissionSet::new()
        .with(Permission::ReadRelation(watcher_relation))
        .with(Permission::ReadRelation(Watcher951::relation_id()))
        .with(Permission::Read)
        .with(Permission::ModelRead)
        .with(Permission::ReadRelation(owner_relation))
        .with(Permission::ReadRelation(branch_relation))
        .with(Permission::ReadRelation(keep_relation))
        .with(Permission::ReadRelation(Root951::relation_id()))
        .with(Permission::ReadRelation(Branch951::relation_id()))
        .with(Permission::ReadRelation(Leaf951::relation_id()))
        .with(Permission::ReadRelation(KeepRoot951::relation_id()))
        .with(Permission::WriteRelation(owner_relation))
        .with(Permission::WriteRelation(branch_relation))
        .with(Permission::WriteRelation(Branch951::relation_id()))
        .with(Permission::WriteRelation(Leaf951::relation_id()))
        .with(Permission::DeleteObject(Branch951::relation_id()))
        .with(Permission::DeleteObject(Leaf951::relation_id()))
}

#[test]
fn revoked_session_cannot_publish_a_previously_certified_cascade() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = Database::builder(&path)
            .storage(storage)
            .create_authoritative::<ModelCascade951>()
            .unwrap();
        populate(&db);
        let permissions = cascade_permissions951();
        let session = Session::new(PrincipalId::new(951_704), permissions);
        let scope = db
            .session(session.clone())
            .context::<ModelCascade951>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(951_704))
            .unwrap();
        scope
            .roots
            .delete_owned_orphan::<Branch951>(Id::new(1), "branches", Id::new(2))
            .unwrap();
        session.revoke().unwrap();
        assert_eq!(
            scope.commit().unwrap_err().kind(),
            ErrorKind::SessionRevoked
        );
        drop(scope);
        drop(db);
        let reopened = Database::builder(&path).storage(storage).open().unwrap();
        let read = reopened.context::<ModelCascade951>().unwrap();
        assert!(read.branches.get(Id::new(2)).unwrap().is_some());
        assert!(read.leaves.get(Id::new(3)).unwrap().is_some());
        drop(read);
        drop(reopened);
        cleanup(&path, storage);
    }
}

#[test]
fn incident_many_edge_is_removed_by_the_certified_owned_cascade() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = Database::builder(&path)
            .storage(storage)
            .create_authoritative::<ModelCascade951>()
            .unwrap();
        populate(&db);
        let attach = db
            .context::<ModelCascade951>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(951_705))
            .unwrap();
        attach
            .attach_many::<Watcher951, Leaf951>(Id::new(8), "leaves", Id::new(3))
            .unwrap();
        attach.commit().unwrap();
        drop(attach);
        let denied = db
            .context::<ModelCascade951>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(951_706))
            .unwrap();
        denied
            .roots
            .delete_owned_orphan::<Branch951>(Id::new(1), "branches", Id::new(2))
            .unwrap();
        assert!(denied.branches.get(Id::new(2)).unwrap().is_none());
        assert!(
            denied
                .watchers
                .require(Id::new(8))
                .unwrap()
                .leaves
                .load()
                .unwrap()
                .is_empty()
        );
        denied.commit().unwrap();
        drop(denied);
        drop(db);
        let reopened = Database::builder(&path).storage(storage).open().unwrap();
        let read = reopened.context::<ModelCascade951>().unwrap();
        assert!(read.branches.get(Id::new(2)).unwrap().is_none());
        assert!(read.leaves.get(Id::new(3)).unwrap().is_none());
        assert!(
            read.watchers
                .require(Id::new(8))
                .unwrap()
                .leaves
                .load()
                .unwrap()
                .is_empty()
        );
        drop(read);
        drop(reopened);
        cleanup(&path, storage);
    }
}

#[test]
fn stale_owned_closure_cannot_delete_a_newer_source_formation() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = Database::builder(&path)
            .storage(storage)
            .create_authoritative::<ModelCascade951>()
            .unwrap();
        populate(&db);
        let old = db
            .context::<ModelCascade951>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(951_707))
            .unwrap();
        old.roots
            .delete_owned_orphan::<Branch951>(Id::new(1), "branches", Id::new(2))
            .unwrap();
        let fresh = db
            .context::<ModelCascade951>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(951_708))
            .unwrap();
        fresh
            .leaves
            .set(Id::new(3), |leaf| leaf.value(), 99_i64)
            .unwrap();
        fresh.commit().unwrap();
        drop(fresh);
        assert!(old.commit().is_err());
        drop(old);
        drop(db);
        let reopened = Database::builder(&path).storage(storage).open().unwrap();
        let read = reopened.context::<ModelCascade951>().unwrap();
        assert!(read.branches.get(Id::new(2)).unwrap().is_some());
        assert_eq!(read.leaves.require(Id::new(3)).unwrap().value, 99);
        drop(read);
        drop(reopened);
        cleanup(&path, storage);
    }
}

#[test]
fn restricted_session_requires_delete_authority_for_every_owned_descendant() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = Database::builder(&path)
            .storage(storage)
            .create_authoritative::<ModelCascade951>()
            .unwrap();
        populate(&db);
        let leaf_delete_missing = Session::new(
            PrincipalId::new(951_710),
            PermissionSet::new()
                .with(Permission::ReadRelation(Root951::relation_id()))
                .with(Permission::ReadRelation(Branch951::relation_id()))
                .with(Permission::ReadRelation(Leaf951::relation_id()))
                .with(Permission::ModelRead)
                .with(Permission::Read),
        );
        let restricted = db
            .session(leaf_delete_missing)
            .context::<ModelCascade951>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(951_710))
            .unwrap();
        assert_eq!(
            restricted
                .roots
                .delete_owned_orphan::<Branch951>(Id::new(1), "branches", Id::new(2))
                .unwrap_err()
                .kind(),
            ErrorKind::PermissionDenied
        );
        drop(restricted);
        let full = db.context::<ModelCascade951>().unwrap();
        assert!(full.branches.get(Id::new(2)).unwrap().is_some());
        drop(full);
        drop(db);
        let reopened = Database::builder(&path).storage(storage).open().unwrap();
        let read = reopened.context::<ModelCascade951>().unwrap();
        assert!(read.leaves.get(Id::new(3)).unwrap().is_some());
        drop(read);
        drop(reopened);
        cleanup(&path, storage);
    }
}
