use cfmd::__private::TransactionId;
use cfmd::{CfmdEntity, CfmdSchema, CommitOutcome, Database, EntitySet, Id, Object, Storage};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont943.entity", authoritative)]
struct Record943 {
    #[cfmd(id)]
    id: Id<Record943>,
    score: i64,
    group: String,
}

#[derive(CfmdSchema)]
struct Model943 {
    records: EntitySet<Record943>,
}

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont943-{}-{}",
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

#[test]
fn generated_entity_set_queries_staged_carrier_and_stays_pinned() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = Database::builder(&path)
            .storage(storage)
            .create_authoritative::<Model943>()
            .unwrap();
        let writer = db
            .context::<Model943>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(943_001))
            .unwrap();
        for (id, score, group) in [(1, 3, "a"), (2, 3, "a"), (3, 10, "b")] {
            writer
                .add(Record943 {
                    id: Id::new(id),
                    score,
                    group: group.into(),
                })
                .unwrap();
        }
        assert!(matches!(
            writer.commit().unwrap(),
            CommitOutcome::Committed { .. }
        ));
        drop(writer);

        let scoped = db
            .context::<Model943>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(943_002))
            .unwrap();
        assert_eq!(scoped.records.get(Id::new(3)).unwrap().unwrap().score, 10);
        assert_eq!(scoped.records.get(Id::new(3)).unwrap().unwrap().score, 10);
        assert!(scoped.records.get(Id::new(999)).unwrap().is_none());
        let old = scoped.records.query().unwrap();
        assert_eq!(old.count().unwrap(), 3);
        assert_eq!(
            scoped
                .records
                .where_(|r| r.score().eq(3))
                .unwrap()
                .count()
                .unwrap(),
            2
        );
        assert_eq!(
            scoped
                .records
                .top(1, |r| r.score())
                .unwrap()
                .one()
                .unwrap()
                .id
                .raw(),
            3
        );
        assert_eq!(
            scoped
                .records
                .bottom(1, |r| r.score())
                .unwrap()
                .count()
                .unwrap(),
            2
        );
        let mut by_group = scoped
            .records
            .group_by(|r| r.group())
            .unwrap()
            .count()
            .all()
            .unwrap();
        by_group.sort();
        assert_eq!(by_group, vec![("a".into(), 2), ("b".into(), 1)]);
        assert_eq!(
            scoped
                .records
                .select(|r| r.score())
                .unwrap()
                .count()
                .unwrap(),
            3
        );

        scoped
            .records
            .set(Id::<Record943>::new(3), |r| r.score(), 17_i64)
            .unwrap();
        assert_eq!(scoped.records.get(Id::new(3)).unwrap().unwrap().score, 17);
        assert_eq!(
            old.one_or_none().unwrap_err().kind(),
            cfmd::ErrorKind::Cardinality
        );
        assert_eq!(old.top(1, |r| r.score()).one().unwrap().score, 10);
        assert_eq!(
            scoped
                .records
                .where_(|r| r.score().eq(17))
                .unwrap()
                .one()
                .unwrap()
                .id
                .raw(),
            3
        );
        let staged = scoped.records.query().unwrap();
        assert_eq!(staged.top(1, |r| r.score()).one().unwrap().score, 17);
        assert_eq!(
            scoped
                .records
                .select(|r| r.score())
                .unwrap()
                .one_or_none()
                .unwrap_err()
                .kind(),
            cfmd::ErrorKind::Cardinality
        );
        scoped
            .records
            .add(Record943 {
                id: Id::new(4),
                score: 17,
                group: "c".into(),
            })
            .unwrap();
        assert_eq!(scoped.records.query().unwrap().count().unwrap(), 4);
        assert!(matches!(
            scoped.commit().unwrap(),
            CommitOutcome::Committed { .. }
        ));
        drop(scoped);
        drop(db);
        let reopened = Database::builder(&path).storage(storage).open().unwrap();
        let records = reopened.context::<Model943>().unwrap();
        assert_eq!(
            records
                .records
                .where_(|r| r.score().eq(17))
                .unwrap()
                .count()
                .unwrap(),
            2
        );
        let removing = reopened
            .context::<Model943>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(943_003))
            .unwrap();
        removing.records.remove_id(Id::new(4)).unwrap();
        assert_eq!(removing.records.query().unwrap().count().unwrap(), 3);
        removing.commit().unwrap();
        drop(removing);
        drop(records);
        drop(reopened);
        cleanup(&path, storage);
    }
}

#[test]
fn native_typed_session_enforces_live_read_and_publication_authority() {
    use cfmd::{ErrorKind, Permission, PermissionSet, PrincipalId, Session};
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = Database::builder(&path)
            .storage(storage)
            .create_authoritative::<Model943>()
            .unwrap();
        let reader = Session::new(
            PrincipalId::new(943_10),
            PermissionSet::new()
                .with(Permission::Read)
                .with(Permission::ModelRead)
                .with(Permission::ReadRelation(Record943::relation_id())),
        );
        let readonly = db
            .session(reader.clone())
            .context::<Model943>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(943_010))
            .unwrap();
        assert_eq!(readonly.records.query().unwrap().count().unwrap(), 0);
        let denied = match readonly.records.add(Record943 {
            id: Id::new(10),
            score: 10,
            group: "r".into(),
        }) {
            Err(error) => error,
            Ok(()) => readonly.commit().unwrap_err(),
        };
        assert_eq!(denied.kind(), ErrorKind::PermissionDenied);
        assert_eq!(
            db.context::<Model943>().unwrap().records.count().unwrap(),
            0
        );

        let writer = Session::new(
            PrincipalId::new(943_20),
            PermissionSet::new()
                .with(Permission::Read)
                .with(Permission::ModelRead)
                .with(Permission::ReadRelation(Record943::relation_id()))
                .with(Permission::Write),
        );
        let authorized = db
            .session(writer.clone())
            .context::<Model943>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(943_011))
            .unwrap();
        authorized
            .records
            .add(Record943 {
                id: Id::new(11),
                score: 11,
                group: "w".into(),
            })
            .unwrap();
        assert!(matches!(
            authorized.commit().unwrap(),
            CommitOutcome::Committed { .. }
        ));
        assert_eq!(
            db.context::<Model943>().unwrap().records.count().unwrap(),
            1
        );

        let warmed = db.session(reader.clone()).context::<Model943>().unwrap();
        assert_eq!(warmed.records.get(Id::new(11)).unwrap().unwrap().score, 11);
        assert!(warmed.records.get(Id::new(999)).unwrap().is_none());
        reader.revoke().unwrap();
        assert_eq!(
            warmed.records.get(Id::new(11)).unwrap_err().kind(),
            ErrorKind::SessionRevoked
        );
        assert_eq!(
            warmed.records.get(Id::new(999)).unwrap_err().kind(),
            ErrorKind::SessionRevoked
        );
        drop(warmed);

        let revoked = db
            .session(writer.clone())
            .context::<Model943>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(943_012))
            .unwrap();
        revoked
            .records
            .add(Record943 {
                id: Id::new(12),
                score: 12,
                group: "w".into(),
            })
            .unwrap();
        writer.revoke().unwrap();
        assert_eq!(
            revoked.commit().unwrap_err().kind(),
            ErrorKind::SessionRevoked
        );
        assert_eq!(
            db.context::<Model943>().unwrap().records.count().unwrap(),
            1
        );
        drop(revoked);
        drop(authorized);
        drop(readonly);
        drop(db);
        let reopened = Database::builder(&path).storage(storage).open().unwrap();
        assert_eq!(
            reopened
                .context::<Model943>()
                .unwrap()
                .records
                .query()
                .unwrap()
                .one()
                .unwrap()
                .score,
            11
        );
        drop(reopened);
        cleanup(&path, storage);
    }
}
