use cfmd::__private::TransactionId;
use cfmd::{
    CfmdEntity, CfmdSchema, CommitOutcome, Database, EntitySet, ErrorKind, Id, OwnedMany, Storage,
};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont951.child", authoritative)]
struct Child951 {
    #[cfmd(id)]
    id: Id<Child951>,
    value: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont951.keep", authoritative)]
struct Keep951 {
    #[cfmd(id)]
    id: Id<Keep951>,
    children: OwnedMany<Child951>,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont951.delete", authoritative)]
struct Delete951 {
    #[cfmd(id)]
    id: Id<Delete951>,
    #[cfmd(orphan = "delete")]
    children: OwnedMany<Child951>,
}

#[derive(CfmdSchema)]
struct Model951 {
    children: EntitySet<Child951>,
    keep: EntitySet<Keep951>,
    delete: EntitySet<Delete951>,
}

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont951-{}-{}",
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

fn children(owner: &Keep951) -> Vec<u128> {
    let mut ids = owner
        .children
        .load()
        .unwrap()
        .into_iter()
        .map(|value| value.id.raw())
        .collect::<Vec<_>>();
    ids.sort_unstable();
    ids
}

fn seed(db: &Database) {
    let scope = db
        .context::<Model951>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(951_100))
        .unwrap();
    for id in 1..=5 {
        scope
            .children
            .add(Child951 {
                id: Id::new(id),
                value: id as i64,
            })
            .unwrap();
    }
    for id in [10, 11] {
        scope
            .keep
            .add(Keep951 {
                id: Id::new(id),
                children: OwnedMany::empty(),
            })
            .unwrap();
    }
    scope
        .delete
        .add(Delete951 {
            id: Id::new(20),
            children: OwnedMany::new([Child951 {
                id: Id::new(50),
                value: 50,
            }]),
        })
        .unwrap();
    assert!(matches!(
        scope.commit().unwrap(),
        CommitOutcome::Committed { .. }
    ));
}

#[test]
fn native_owned_keep_replacement_tracks_exact_membership_and_preserves_orphans() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = Database::builder(&path)
            .storage(storage)
            .create_authoritative::<Model951>()
            .unwrap();
        seed(&db);
        let first = db
            .context::<Model951>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(951_101))
            .unwrap();
        first
            .keep
            .replace_owned_keep::<Child951>(
                Id::new(10),
                "children",
                [Id::new(1), Id::new(2), Id::new(3)],
            )
            .unwrap();
        assert_eq!(
            children(&first.keep.require(Id::new(10)).unwrap()),
            vec![1, 2, 3]
        );
        assert!(matches!(
            first.commit().unwrap(),
            CommitOutcome::Committed { .. }
        ));
        drop(first);
        let scope = db
            .context::<Model951>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(951_102))
            .unwrap();
        assert_eq!(
            scope
                .keep
                .replace_owned_keep::<Child951>(Id::new(10), "children", [Id::new(2), Id::new(2)])
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidPlan
        );
        assert_eq!(
            scope
                .keep
                .replace_owned_keep::<Child951>(Id::new(10), "children", [Id::new(2), Id::new(999)])
                .unwrap_err()
                .kind(),
            ErrorKind::NotFound
        );
        assert_eq!(
            children(&scope.keep.require(Id::new(10)).unwrap()),
            vec![1, 2, 3]
        );
        scope
            .keep
            .replace_owned_keep::<Child951>(Id::new(10), "children", [Id::new(2), Id::new(4)])
            .unwrap();
        assert_eq!(
            children(&scope.keep.require(Id::new(10)).unwrap()),
            vec![2, 4]
        );
        assert_eq!(
            scope
                .keep
                .replace_owned_keep::<Child951>(Id::new(10), "children", [Id::new(2)])
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidPlan
        );
        assert!(matches!(
            scope.commit().unwrap(),
            CommitOutcome::Committed { .. }
        ));
        drop(scope);
        drop(db);
        let reopened = Database::builder(&path).storage(storage).open().unwrap();
        let scope = reopened.context::<Model951>().unwrap();
        assert_eq!(
            children(&scope.keep.require(Id::new(10)).unwrap()),
            vec![2, 4]
        );
        for id in [1, 3] {
            assert_eq!(
                scope.children.require(Id::new(id)).unwrap().value,
                id as i64
            );
        }
        drop(scope);
        drop(reopened);
        cleanup(&path, storage);
    }
}

#[test]
fn native_owned_attach_detach_keep_and_transfer_share_one_exclusive_index() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = Database::builder(&path)
            .storage(storage)
            .create_authoritative::<Model951>()
            .unwrap();
        seed(&db);
        let first = db
            .context::<Model951>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(951_201))
            .unwrap();
        first
            .keep
            .attach_owned::<Child951>(Id::new(10), "children", Id::new(1))
            .unwrap();
        assert_eq!(
            first
                .keep
                .attach_owned::<Child951>(Id::new(11), "children", Id::new(1))
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidPlan
        );
        assert!(matches!(
            first.commit().unwrap(),
            CommitOutcome::Committed { .. }
        ));
        drop(first);
        let next = db
            .context::<Model951>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(951_202))
            .unwrap();
        next.keep
            .detach_owned_keep::<Child951>(Id::new(10), "children", Id::new(1))
            .unwrap();
        assert!(
            next.keep
                .require(Id::new(10))
                .unwrap()
                .children
                .load()
                .unwrap()
                .is_empty()
        );
        assert!(matches!(
            next.commit().unwrap(),
            CommitOutcome::Committed { .. }
        ));
        drop(next);
        let last = db
            .context::<Model951>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(951_203))
            .unwrap();
        last.attach_owned::<Keep951, Child951>(Id::new(11), "children", Id::new(1))
            .unwrap();
        assert_eq!(children(&last.keep.require(Id::new(11)).unwrap()), vec![1]);
        assert!(matches!(
            last.commit().unwrap(),
            CommitOutcome::Committed { .. }
        ));
        drop(last);
        drop(db);
        let reopened = Database::builder(&path).storage(storage).open().unwrap();
        let scope = reopened.context::<Model951>().unwrap();
        assert!(children(&scope.keep.require(Id::new(10)).unwrap()).is_empty());
        assert_eq!(children(&scope.keep.require(Id::new(11)).unwrap()), vec![1]);
        drop(scope);
        drop(reopened);
        cleanup(&path, storage);
    }
}

#[test]
fn native_owned_delete_orphan_remains_fail_closed_and_staging_is_atomic() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = Database::builder(&path)
            .storage(storage)
            .create_authoritative::<Model951>()
            .unwrap();
        seed(&db);
        let scope = db
            .context::<Model951>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(951_301))
            .unwrap();
        assert_eq!(
            scope
                .delete
                .detach_owned_keep::<Child951>(Id::new(20), "children", Id::new(50))
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidPlan
        );
        assert_eq!(
            scope
                .delete
                .replace_owned_keep::<Child951>(Id::new(20), "children", [])
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidPlan
        );
        assert_eq!(
            scope
                .keep
                .replace_owned_keep::<Child951>(Id::new(10), "children", [Id::new(50)])
                .unwrap_err()
                .kind(),
            ErrorKind::Cardinality
        );
        assert_eq!(
            scope
                .delete
                .require(Id::new(20))
                .unwrap()
                .children
                .load()
                .unwrap()
                .len(),
            1
        );
        scope
            .keep
            .attach_owned::<Child951>(Id::new(10), "children", Id::new(5))
            .unwrap();
        assert_eq!(children(&scope.keep.require(Id::new(10)).unwrap()), vec![5]);
        assert!(matches!(
            scope.commit().unwrap(),
            CommitOutcome::Committed { .. }
        ));
        drop(scope);
        drop(db);
        let reopened = Database::builder(&path).storage(storage).open().unwrap();
        let scope = reopened.context::<Model951>().unwrap();
        assert_eq!(
            scope
                .delete
                .require(Id::new(20))
                .unwrap()
                .children
                .load()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(children(&scope.keep.require(Id::new(10)).unwrap()), vec![5]);
        drop(scope);
        drop(reopened);
        cleanup(&path, storage);
    }
}

#[test]
fn native_owned_orphan_closure_is_one_scoped_wal_with_lifecycle_retirement() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = Database::builder(&path)
            .storage(storage)
            .create_authoritative::<Model951>()
            .unwrap();
        seed(&db);
        let scope = db
            .context::<Model951>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(951_401))
            .unwrap();
        scope
            .delete
            .delete_owned_orphan::<Child951>(Id::new(20), "children", Id::new(50))
            .unwrap();
        assert!(
            scope
                .delete
                .require(Id::new(20))
                .unwrap()
                .children
                .load()
                .unwrap()
                .is_empty()
        );
        assert!(scope.children.get(Id::new(50)).unwrap().is_none());
        assert_eq!(
            scope
                .keep
                .attach_owned::<Child951>(Id::new(10), "children", Id::new(1))
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidPlan
        );
        assert!(matches!(
            scope.commit().unwrap(),
            CommitOutcome::Committed { .. }
        ));
        drop(scope);
        drop(db);
        let reopened = Database::builder(&path).storage(storage).open().unwrap();
        let read = reopened.context::<Model951>().unwrap();
        assert!(read.children.get(Id::new(50)).unwrap().is_none());
        assert_eq!(read.children.count().unwrap(), 5);
        assert!(
            read.delete
                .require(Id::new(20))
                .unwrap()
                .children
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
fn native_graph_delete_uses_complete_owned_closure_and_preserves_keep_orphans() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = Database::builder(&path)
            .storage(storage)
            .create_authoritative::<Model951>()
            .unwrap();
        seed(&db);
        let scope = db
            .context::<Model951>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(951_501))
            .unwrap();
        scope.delete.delete_graph(Id::new(20)).unwrap();
        assert!(scope.delete.get(Id::new(20)).unwrap().is_none());
        assert!(scope.children.get(Id::new(50)).unwrap().is_none());
        assert!(matches!(
            scope.commit().unwrap(),
            CommitOutcome::Committed { .. }
        ));
        drop(scope);
        drop(db);
        let reopened = Database::builder(&path).storage(storage).open().unwrap();
        let read = reopened.context::<Model951>().unwrap();
        assert!(read.delete.get(Id::new(20)).unwrap().is_none());
        assert!(read.children.get(Id::new(50)).unwrap().is_none());
        assert_eq!(read.children.count().unwrap(), 5);
        drop(read);
        drop(reopened);
        cleanup(&path, storage);
    }
}
