use std::sync::atomic::{AtomicU64, Ordering};

use cfmd::__private::TransactionId;
use cfmd::dynamic::{
    EquivalenceId, PrimitiveEquivalence, Query, RelationId, RelationSchema, Type, Value,
};
use cfmd::{
    CfmdEntity, CfmdSchema, CommitOutcome, Database, DatabaseBuilder, EntitySet,
    ExactRelationMutation, Id, Schema, Storage,
};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cutover.native.record", authoritative)]
struct Record {
    #[cfmd(id)]
    id: Id<Record>,
    title: String,
}

#[derive(CfmdSchema)]
struct Records {
    records: EntitySet<Record>,
}

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-native-default-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn accepts_only_native(_: &cfmd::native::Database) {}

#[test]
fn default_object_first_database_is_carrier_native_across_recovery() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let builder: DatabaseBuilder = Database::builder(&path).storage(storage);
        let database: Database = builder.create_authoritative::<Records>().unwrap();
        accepts_only_native(&database);
        let context = database
            .context::<Records>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(9_001))
            .unwrap();
        context
            .add_in(
                |s| &s.records,
                Record {
                    id: Id::new(42),
                    title: "Carrier default".to_owned(),
                },
            )
            .unwrap();
        assert!(matches!(
            context.commit().unwrap(),
            CommitOutcome::Committed { .. }
        ));
        drop(context);
        drop(database);

        let reopened: Database = Database::open(&path).unwrap();
        accepts_only_native(&reopened);
        let snapshot = reopened.context::<Records>().unwrap();
        assert_eq!(
            snapshot.records.require(Id::new(42)).unwrap().title,
            "Carrier default"
        );
        drop(snapshot);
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
fn default_relational_database_commits_exact_carrier_effects_without_full_owner() {
    let path = path();
    let relation = RelationId::new(9_101);
    let eq = EquivalenceId::new(9_102);
    let schema = Schema::builder()
        .revisions(1, 1)
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(relation, [Type::i64()], [eq]))
        .build()
        .unwrap();
    let database: Database = Database::create(&path, schema).unwrap();
    accepts_only_native(&database);
    let epoch = database.source_epoch466().unwrap();
    database
        .commit_exact_source_native466(
            TransactionId::new(9_103),
            &epoch,
            &[ExactRelationMutation {
                relation,
                inserted: vec![vec![Value::I64(7)]],
                removed: vec![],
            }],
        )
        .unwrap();
    let rows = database
        .snapshot()
        .unwrap()
        .execute(&Query::scan(relation))
        .unwrap();
    assert_eq!(rows.rows(), &[vec![Value::I64(7)]]);
    drop(database);
    let recovered: Database = Database::open(&path).unwrap();
    assert_eq!(
        recovered
            .snapshot()
            .unwrap()
            .execute(&Query::scan(relation))
            .unwrap()
            .rows(),
        &[vec![Value::I64(7)]]
    );
    drop(recovered);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn native_default_reopens_physical_owner_without_legacy_constructor() {
    let path = path();
    let schema = Schema::builder().revisions(1, 1).build().unwrap();
    let native: Database = Database::builder(&path).schema(schema).create().unwrap();
    accepts_only_native(&native);
    native.source_epoch466().unwrap();
    drop(native);
    let reopened: Database = Database::open(&path).unwrap();
    accepts_only_native(&reopened);
    reopened.source_epoch466().unwrap();
    drop(reopened);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn cont1049_default_backup_restore_preserves_checkpointed_history_and_retry() {
    use cfmd::{Encryption, EncryptionKey};
    for encryption in [
        Encryption::None,
        Encryption::aes256_gcm_siv(EncryptionKey::from_bytes([49; 32]).unwrap()),
    ] {
        let source_path = path();
        let backup_path = source_path.with_extension("backup.cfmd");
        let restored_path = source_path.with_extension("restored.cfmd");
        let relation = RelationId::new(1049_101);
        let eq = EquivalenceId::new(1049_102);
        let schema = Schema::builder()
            .revisions(1049, 1)
            .equivalence(eq, PrimitiveEquivalence::I64Exact)
            .relation(RelationSchema::bag(relation, [Type::i64()], [eq]))
            .build()
            .unwrap();
        let db = Database::builder(&source_path)
            .storage(Storage::Directory)
            .schema(schema)
            .create()
            .unwrap();
        let first_source = db.source_epoch466().unwrap();
        let first = [ExactRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(4)], vec![Value::I64(4)]],
            removed: vec![],
        }];
        let CommitOutcome::Committed {
            revision: first_revision,
        } = db
            .commit_exact_source_native466(TransactionId::new(1049_103), &first_source, &first)
            .unwrap()
        else {
            panic!("first commit")
        };
        db.checkpoint_source_native466().unwrap();
        db.compact_obsolete_source_native938().unwrap();
        let second_source = db.source_epoch466().unwrap();
        let second = [ExactRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(9)]],
            removed: vec![vec![Value::I64(4)]],
        }];
        let CommitOutcome::Committed { revision: head } = db
            .commit_exact_source_native466(TransactionId::new(1049_104), &second_source, &second)
            .unwrap()
        else {
            panic!("second commit")
        };
        let history = db.causal_history639().unwrap();
        let query = Query::scan(relation);
        assert_eq!(
            db.at(first_revision)
                .unwrap()
                .execute(&query)
                .unwrap()
                .rows(),
            first[0].inserted.as_slice()
        );
        assert_eq!(
            db.backup_source_native_to613(&backup_path, &encryption)
                .unwrap()
                .revision(),
            head
        );
        assert_eq!(db.causal_history639().unwrap(), history);
        drop(db);
        std::fs::remove_dir_all(&source_path).unwrap();
        let backup_bytes = std::fs::read(&backup_path).unwrap();
        assert_eq!(
            Database::verify_source_native_backup612(&backup_path, &encryption)
                .unwrap()
                .revision(),
            head
        );
        let restored = Database::restore_source_native_backup612(
            &backup_path,
            &encryption,
            &restored_path,
            encryption.clone(),
        )
        .unwrap();
        assert_eq!(restored.causal_history639().unwrap(), history);
        assert_eq!(
            restored
                .at(first_revision)
                .unwrap()
                .execute(&query)
                .unwrap()
                .rows(),
            first[0].inserted.as_slice()
        );
        assert_eq!(
            restored.snapshot().unwrap().execute(&query).unwrap().rows(),
            &[vec![Value::I64(4)], vec![Value::I64(9)]]
        );
        assert!(
            matches!(restored.commit_exact_source_native466(TransactionId::new(1049_103), &first_source, &first).unwrap(), CommitOutcome::AlreadyCommitted { revision } if revision == first_revision)
        );
        assert!(
            matches!(restored.commit_exact_source_native466(TransactionId::new(1049_104), &second_source, &second).unwrap(), CommitOutcome::AlreadyCommitted { revision } if revision == head)
        );
        let tail_source = restored.source_epoch466().unwrap();
        let tail = [ExactRelationMutation {
            relation,
            inserted: vec![vec![Value::I64(12)]],
            removed: vec![],
        }];
        let CommitOutcome::Committed { revision: advanced } = restored
            .commit_exact_source_native466(TransactionId::new(1049_105), &tail_source, &tail)
            .unwrap()
        else {
            panic!("restored commit")
        };
        restored.checkpoint_source_native466().unwrap();
        restored.compact_obsolete_source_native938().unwrap();
        drop(restored);
        for _ in 0..2 {
            let restored = Database::builder(&restored_path)
                .storage(Storage::SingleFile)
                .encryption(encryption.clone())
                .open()
                .unwrap();
            assert_eq!(
                restored
                    .at(first_revision)
                    .unwrap()
                    .execute(&query)
                    .unwrap()
                    .rows(),
                first[0].inserted.as_slice()
            );
            assert_eq!(
                restored.snapshot().unwrap().execute(&query).unwrap().rows(),
                &[
                    vec![Value::I64(4)],
                    vec![Value::I64(9)],
                    vec![Value::I64(12)]
                ]
            );
            assert!(
                matches!(restored.commit_exact_source_native466(TransactionId::new(1049_105), &tail_source, &tail).unwrap(), CommitOutcome::AlreadyCommitted { revision } if revision == advanced)
            );
        }
        assert_eq!(std::fs::read(&backup_path).unwrap(), backup_bytes);
        std::fs::remove_file(backup_path).unwrap();
        std::fs::remove_file(restored_path).unwrap();
    }
}
