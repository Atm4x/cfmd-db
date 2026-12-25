use cfmd::__private::TransactionId;
use cfmd::{
    CfmdEntity, CfmdSchema, CommitOutcome, Database, EntitySet, ErrorKind, Id, Many, OwnedMany,
    Storage,
};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont950.child", authoritative)]
struct Child950 {
    #[cfmd(id)]
    id: Id<Child950>,
    value: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont950.parent", authoritative)]
struct Parent950 {
    #[cfmd(id)]
    id: Id<Parent950>,
    children: Many<Child950>,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont950.owned_parent", authoritative)]
struct OwnedParent950 {
    #[cfmd(id)]
    id: Id<OwnedParent950>,
    #[cfmd(orphan = "delete")]
    children: OwnedMany<Child950>,
}

#[derive(CfmdSchema)]
struct Model950 {
    children: EntitySet<Child950>,
    parents: EntitySet<Parent950>,
    owned: EntitySet<OwnedParent950>,
}

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont950-{}-{}",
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

fn ids(values: &Parent950) -> Vec<u128> {
    let mut found = values
        .children
        .load()
        .unwrap()
        .into_iter()
        .map(|value| value.id.raw())
        .collect::<Vec<_>>();
    found.sort_unstable();
    found
}

#[test]
fn native_many_replace_is_atomic_across_staging_and_cold_open() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = Database::builder(&path)
            .storage(storage)
            .create_authoritative::<Model950>()
            .unwrap();
        let seed = db
            .context::<Model950>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(950_001))
            .unwrap();
        for n in 1..=3 {
            seed.children
                .add(Child950 {
                    id: Id::new(n),
                    value: n as i64,
                })
                .unwrap();
        }
        seed.parents
            .add(Parent950 {
                id: Id::new(50),
                children: Many::empty(),
            })
            .unwrap();
        seed.owned
            .add(OwnedParent950 {
                id: Id::new(60),
                children: OwnedMany::empty(),
            })
            .unwrap();
        assert!(matches!(
            seed.commit().unwrap(),
            CommitOutcome::Committed { .. }
        ));
        drop(seed);

        let scope = db
            .context::<Model950>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(950_002))
            .unwrap();
        scope
            .parents
            .replace_many::<Child950>(Id::new(50), "children", [Id::new(1), Id::new(2)])
            .unwrap();
        assert_eq!(
            ids(&scope.parents.require(Id::new(50)).unwrap()),
            vec![1, 2]
        );
        assert_eq!(
            scope
                .parents
                .replace_many::<Child950>(Id::new(50), "children", [Id::new(2)])
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidPlan
        );
        assert_eq!(
            scope
                .parents
                .replace_many::<Child950>(Id::new(50), "bad_field", [Id::new(3)])
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidSchema
        );
        assert_eq!(
            ids(&scope.parents.require(Id::new(50)).unwrap()),
            vec![1, 2]
        );
        assert!(matches!(
            scope.commit().unwrap(),
            CommitOutcome::Committed { .. }
        ));
        drop(scope);

        let replace = db
            .context::<Model950>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(950_003))
            .unwrap();
        assert_eq!(
            replace
                .parents
                .replace_many::<Child950>(Id::new(50), "children", [Id::new(2), Id::new(2)])
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidPlan
        );
        assert_eq!(
            replace
                .parents
                .replace_many::<Child950>(Id::new(50), "children", [Id::new(2), Id::new(999)])
                .unwrap_err()
                .kind(),
            ErrorKind::NotFound
        );
        assert_eq!(
            replace
                .owned
                .replace_many::<Child950>(Id::new(60), "children", [Id::new(3)])
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidPlan
        );
        assert_eq!(
            ids(&replace.parents.require(Id::new(50)).unwrap()),
            vec![1, 2]
        );
        replace
            .replace_many::<Parent950, Child950>(Id::new(50), "children", [Id::new(2), Id::new(3)])
            .unwrap();
        assert_eq!(
            ids(&replace.parents.require(Id::new(50)).unwrap()),
            vec![2, 3]
        );
        assert!(matches!(
            replace.commit().unwrap(),
            CommitOutcome::Committed { .. }
        ));
        drop(replace);

        let newborn = db
            .context::<Model950>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(950_004))
            .unwrap();
        newborn
            .children
            .add(Child950 {
                id: Id::new(4),
                value: 4,
            })
            .unwrap();
        newborn
            .parents
            .replace_many::<Child950>(Id::new(50), "children", [Id::new(3), Id::new(4)])
            .unwrap();
        assert_eq!(
            ids(&newborn.parents.require(Id::new(50)).unwrap()),
            vec![3, 4]
        );
        assert!(matches!(
            newborn.commit().unwrap(),
            CommitOutcome::Committed { .. }
        ));
        drop(newborn);

        let same = db
            .context::<Model950>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(950_005))
            .unwrap();
        same.parents
            .replace_many::<Child950>(Id::new(50), "children", [Id::new(3), Id::new(4)])
            .unwrap();
        same.children
            .set(Id::new(4), |c| c.value(), 44_i64)
            .unwrap();
        assert!(matches!(
            same.commit().unwrap(),
            CommitOutcome::Committed { .. }
        ));
        drop(same);

        let attach = db
            .context::<Model950>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(950_006))
            .unwrap();
        attach
            .children
            .add(Child950 {
                id: Id::new(5),
                value: 55,
            })
            .unwrap();
        attach
            .attach_many::<Parent950, Child950>(Id::new(50), "children", Id::new(5))
            .unwrap();
        assert_eq!(
            ids(&attach.parents.require(Id::new(50)).unwrap()),
            vec![3, 4, 5]
        );
        assert!(matches!(
            attach.commit().unwrap(),
            CommitOutcome::Committed { .. }
        ));
        drop(attach);
        drop(db);

        let reopened = Database::builder(&path).storage(storage).open().unwrap();
        let reader = reopened.context::<Model950>().unwrap();
        assert_eq!(
            ids(&reader.parents.require(Id::new(50)).unwrap()),
            vec![3, 4, 5]
        );
        assert_eq!(reader.children.count().unwrap(), 5);
        assert_eq!(reader.children.require(Id::new(4)).unwrap().value, 44);
        drop(reader);
        drop(reopened);
        cleanup(&path, storage);
    }
}

#[test]
fn native_many_replacement_respects_session_and_revocation() {
    use cfmd::{Object, Permission, PermissionSet, PrincipalId, Session};
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = Database::builder(&path)
            .storage(storage)
            .create_authoritative::<Model950>()
            .unwrap();
        let seed = db
            .context::<Model950>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(950_101))
            .unwrap();
        for n in [1, 2] {
            seed.children
                .add(Child950 {
                    id: Id::new(n),
                    value: n as i64,
                })
                .unwrap();
        }
        seed.parents
            .add(Parent950 {
                id: Id::new(50),
                children: Many::empty(),
            })
            .unwrap();
        seed.commit().unwrap();
        drop(seed);

        let readonly = Session::new(
            PrincipalId::new(950_101),
            PermissionSet::new()
                .with(Permission::Read)
                .with(Permission::ModelRead),
        );
        let scoped_readonly = db
            .session(readonly)
            .context::<Model950>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(950_102))
            .unwrap();
        assert_eq!(
            scoped_readonly
                .parents
                .replace_many::<Child950>(Id::new(50), "children", [Id::new(1)])
                .unwrap_err()
                .kind(),
            ErrorKind::PermissionDenied
        );
        drop(scoped_readonly);

        let many = Parent950::many_fields()
            .into_iter()
            .find(|field| field.name() == "children")
            .unwrap();
        let writer = Session::new(
            PrincipalId::new(950_102),
            PermissionSet::new()
                .with(Permission::Read)
                .with(Permission::ModelRead)
                .with(Permission::Write)
                .with(Permission::ReadRelation(many.relation()))
                .with(Permission::WriteRelation(many.relation())),
        );
        let revoked = db
            .session(writer.clone())
            .context::<Model950>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(950_103))
            .unwrap();
        revoked
            .parents
            .replace_many::<Child950>(Id::new(50), "children", [Id::new(1)])
            .unwrap();
        writer.revoke().unwrap();
        assert_eq!(
            revoked.commit().unwrap_err().kind(),
            ErrorKind::SessionRevoked
        );
        assert!(
            db.context::<Model950>()
                .unwrap()
                .parents
                .require(Id::new(50))
                .unwrap()
                .children
                .load()
                .unwrap()
                .is_empty()
        );
        drop(revoked);
        drop(db);
        let reopened = Database::builder(&path).storage(storage).open().unwrap();
        assert!(
            reopened
                .context::<Model950>()
                .unwrap()
                .parents
                .require(Id::new(50))
                .unwrap()
                .children
                .load()
                .unwrap()
                .is_empty()
        );
        drop(reopened);
        cleanup(&path, storage);
    }
}

#[test]
fn native_owned_transfer_preserves_exclusive_owner_and_orphan_lifecycle() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = Database::builder(&path)
            .storage(storage)
            .create_authoritative::<Model950>()
            .unwrap();
        let seed = db
            .context::<Model950>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(950_201))
            .unwrap();
        seed.owned
            .add(OwnedParent950 {
                id: Id::new(60),
                children: OwnedMany::new([Child950 {
                    id: Id::new(7),
                    value: 77,
                }]),
            })
            .unwrap();
        seed.owned
            .add(OwnedParent950 {
                id: Id::new(61),
                children: OwnedMany::empty(),
            })
            .unwrap();
        seed.commit().unwrap();
        drop(seed);

        let change = db
            .context::<Model950>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(950_202))
            .unwrap();
        assert_eq!(
            change
                .owned
                .transfer_owned(Id::new(61), Id::new(60), "children", Id::<Child950>::new(7))
                .unwrap_err()
                .kind(),
            ErrorKind::Cardinality
        );
        change
            .owned
            .transfer_owned::<Child950>(Id::new(60), Id::new(61), "children", Id::new(7))
            .unwrap();
        assert_eq!(
            change
                .owned
                .transfer_owned(Id::new(60), Id::new(61), "children", Id::<Child950>::new(7))
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidPlan
        );
        assert!(
            change
                .owned
                .require(Id::new(60))
                .unwrap()
                .children
                .load()
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            change
                .owned
                .require(Id::new(61))
                .unwrap()
                .children
                .load()
                .unwrap()[0]
                .id
                .raw(),
            7
        );
        assert!(matches!(
            change.commit().unwrap(),
            CommitOutcome::Committed { .. }
        ));
        drop(change);
        drop(db);

        let reopened = Database::builder(&path).storage(storage).open().unwrap();
        let read = reopened.context::<Model950>().unwrap();
        assert!(
            read.owned
                .require(Id::new(60))
                .unwrap()
                .children
                .load()
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            read.owned
                .require(Id::new(61))
                .unwrap()
                .children
                .load()
                .unwrap()[0]
                .id
                .raw(),
            7
        );
        assert_eq!(read.children.require(Id::new(7)).unwrap().value, 77);
        drop(read);
        drop(reopened);
        cleanup(&path, storage);
    }
}
