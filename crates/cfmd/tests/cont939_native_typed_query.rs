use std::sync::atomic::{AtomicU64, Ordering};

use cfmd::__private::TransactionId;
use cfmd::dynamic::{EquivalenceId, PrimitiveEquivalence, RelationId, RelationSchema, Type, Value};
use cfmd::{
    Database, ErrorKind, ExactRelationMutation, Permission, PermissionSet, PrincipalId, Session,
    Storage,
};

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont939-native-typed-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn schema() -> cfmd::Schema {
    cfmd::Schema::builder()
        .equivalence(EquivalenceId::new(939_21), PrimitiveEquivalence::I64Exact)
        .equivalence(EquivalenceId::new(939_22), PrimitiveEquivalence::TextExact)
        .relation(RelationSchema::bag(
            RelationId::new(939_20),
            [Type::i64(), Type::text()],
            [EquivalenceId::new(939_21), EquivalenceId::new(939_22)],
        ))
        .build()
        .unwrap()
}

#[test]
fn public_carrier_native_typed_queries_prepare_execute_and_reopen() {
    struct Numbers;

    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db: Database = Database::builder(&path)
            .storage(storage)
            .schema(schema())
            .create()
            .unwrap();
        let epoch = db.source_epoch466().unwrap();
        db.commit_exact_source_native466(
            TransactionId::new(939_200),
            &epoch,
            &[ExactRelationMutation {
                relation: RelationId::new(939_20),
                inserted: vec![
                    vec![Value::I64(1), Value::Text("one".into())],
                    vec![Value::I64(2), Value::Text("two".into())],
                    vec![Value::I64(2), Value::Text("two-b".into())],
                ],
                removed: vec![],
            }],
        )
        .unwrap();

        {
            let reader = db.snapshot().unwrap();
            let relation = reader.relation::<Numbers>(RelationId::new(939_20)).unwrap();
            let number = relation.field::<i64>(0).unwrap();
            let word = relation.field::<String>(1).unwrap();
            let query = relation.query().filter(number.eq(2)).select((number, word));
            let prepared = query.prepare(&reader).unwrap();
            assert_eq!(
                prepared.all(&reader).unwrap(),
                vec![(2_i64, "two".to_owned()), (2_i64, "two-b".to_owned())]
            );
            assert_eq!(query.all(&reader).unwrap(), prepared.all(&reader).unwrap());
            assert_eq!(
                query.one_or_none(&reader).unwrap_err().kind(),
                ErrorKind::Cardinality
            );
            let next_epoch = db.source_epoch466().unwrap();
            db.commit_exact_source_native466(
                TransactionId::new(939_201),
                &next_epoch,
                &[ExactRelationMutation {
                    relation: RelationId::new(939_20),
                    inserted: vec![vec![Value::I64(2), Value::Text("later".into())]],
                    removed: vec![],
                }],
            )
            .unwrap();
            assert_eq!(
                prepared.all(&reader).unwrap().len(),
                2,
                "the prepared query must retain the original pinned snapshot"
            );
            assert_eq!(query.all(&db.snapshot().unwrap()).unwrap().len(), 3);
        }
        drop(db);
        let reopened = Database::builder(&path).storage(storage).open().unwrap();
        let reader = reopened.snapshot().unwrap();
        let relation = reader.relation::<Numbers>(RelationId::new(939_20)).unwrap();
        let number = relation.field::<i64>(0).unwrap();
        let query = relation.query().filter(number.eq(1)).select(number);
        assert_eq!(query.one(&reader).unwrap(), 1);

        let restricted = reopened.session(Session::new(
            PrincipalId::new(939),
            PermissionSet::new()
                .with(Permission::ReadRelation(RelationId::new(939_99)))
                .with(Permission::ModelRead),
        ));
        let limited = restricted.snapshot().unwrap();
        let relation = limited
            .relation::<Numbers>(RelationId::new(939_20))
            .unwrap();
        let number = relation.field::<i64>(0).unwrap();
        let query = relation.query().select(number);
        assert!(query.prepare(&limited).is_err());
        let authorized = Session::new(
            PrincipalId::new(940),
            PermissionSet::new()
                .with(Permission::ReadRelation(RelationId::new(939_20)))
                .with(Permission::ModelRead),
        );
        let allowed = reopened.session(authorized.clone()).snapshot().unwrap();
        let prepared = query.prepare(&allowed).unwrap();
        authorized.revoke().unwrap();
        assert!(
            prepared.all(&allowed).is_err(),
            "revoked authority must be rechecked on execution"
        );
        drop(allowed);
        drop(limited);
        drop(restricted);
        drop(reader);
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
