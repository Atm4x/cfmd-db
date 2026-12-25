use cfmd::TransactionId;
use cfmd::dynamic::{
    EquivalenceId, PrimitiveEquivalence, Query, RelationId, RelationSchema, Type, Value,
};
use cfmd::{
    CfmdEntity, CfmdSchema, CommitOutcome, Database, Encryption, EncryptionKey, EntitySet,
    ExactRelationMutation, Id, OwnedMany, Schema, Storage,
};
use std::sync::atomic::{AtomicU64, Ordering};

struct Fixture(std::path::PathBuf);
impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let root = std::env::temp_dir().join(format!(
            "cfmd-cont1041-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&root).unwrap();
        Self(root)
    }
    fn path(&self) -> std::path::PathBuf {
        self.0.join("db")
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn profiles() -> [(Storage, Encryption); 3] {
    [
        (Storage::Directory, Encryption::None),
        (Storage::SingleFile, Encryption::None),
        (
            Storage::SingleFile,
            Encryption::aes256_gcm_siv(EncryptionKey::from_bytes([41; 32]).unwrap()),
        ),
    ]
}
fn effect(db: &Database, tx: u128) -> u128 {
    db.causal_history639()
        .unwrap()
        .entries()
        .iter()
        .find(|e| e.transaction() == TransactionId::new(tx))
        .unwrap()
        .effect_id()
}
fn apply(db: &Database, relation: RelationId, tx: u128, add: &[i64], remove: &[i64]) {
    let source = db.source_epoch466().unwrap();
    db.commit_exact_source_native466(
        TransactionId::new(tx),
        &source,
        &[ExactRelationMutation {
            relation,
            inserted: add.iter().map(|n| vec![Value::I64(*n)]).collect(),
            removed: remove.iter().map(|n| vec![Value::I64(*n)]).collect(),
        }],
    )
    .unwrap();
}
fn rows(db: &Database, relation: RelationId) -> Vec<i64> {
    let mut result = db
        .snapshot()
        .unwrap()
        .execute(&Query::scan(relation))
        .unwrap()
        .rows()
        .iter()
        .map(|r| match r[0] {
            Value::I64(n) => n,
            _ => panic!(),
        })
        .collect::<Vec<_>>();
    result.sort_unstable();
    result
}

#[test]
fn retained_bag_and_set_inverse_from_cold_history_redo_retry_and_conflict() {
    for (storage, encryption) in profiles() {
        for bag in [false, true] {
            let fixture = Fixture::new();
            let path = fixture.path();
            let relation = RelationId::new(1041_001);
            let eq = EquivalenceId::new(1041_002);
            let schema = Schema::builder()
                .revisions(1041, 1)
                .equivalence(eq, PrimitiveEquivalence::I64Exact)
                .relation(if bag {
                    RelationSchema::bag(relation, [Type::i64()], [eq])
                } else {
                    RelationSchema::set(relation, [Type::i64()], [eq])
                })
                .build()
                .unwrap();
            let db = Database::builder(&path)
                .storage(storage)
                .encryption(encryption.clone())
                .schema(schema)
                .create()
                .unwrap();
            apply(&db, relation, 101, &[1, 2], &[]);
            apply(&db, relation, 102, &[8], &[1]);
            db.checkpoint_source_native466().unwrap();
            apply(&db, relation, 103, &[9], &[]);
            db.checkpoint_source_native466().unwrap();
            db.compact_obsolete_source_native938().unwrap();
            drop(db);
            let db = Database::builder(&path)
                .storage(storage)
                .encryption(encryption.clone())
                .open()
                .unwrap();
            let original = effect(&db, 102);
            let pinned = db.snapshot().unwrap();
            assert!(matches!(
                db.commit_inverse(TransactionId::new(104), original)
                    .unwrap(),
                CommitOutcome::Committed { .. }
            ));
            assert_eq!(rows(&db, relation), vec![1, 2, 9]);
            assert_eq!(
                pinned.execute(&Query::scan(relation)).unwrap().rows().len(),
                3
            );
            assert!(matches!(
                db.commit_inverse(TransactionId::new(104), original)
                    .unwrap(),
                CommitOutcome::AlreadyCommitted { .. }
            ));
            let before = db.causal_history639().unwrap();
            assert!(
                db.commit_inverse(TransactionId::new(105), original)
                    .is_err()
            );
            assert_eq!(db.causal_history639().unwrap(), before);
            assert!(
                db.commit_inverse(TransactionId::new(104), effect(&db, 103))
                    .is_err()
            );
            assert_eq!(db.causal_history639().unwrap(), before);
            let undo = effect(&db, 104);
            assert!(matches!(
                db.commit_inverse(TransactionId::new(106), undo).unwrap(),
                CommitOutcome::Committed { .. }
            ));
            assert_eq!(rows(&db, relation), vec![2, 8, 9]);
            drop(pinned);
            apply(&db, relation, 107, &[10], &[]);
            db.checkpoint_source_native466().unwrap();
            db.compact_obsolete_source_native938().unwrap();
            drop(db);
            for _ in 0..2 {
                let db = Database::builder(&path)
                    .storage(storage)
                    .encryption(encryption.clone())
                    .open()
                    .unwrap();
                assert_eq!(rows(&db, relation), vec![2, 8, 9, 10]);
                assert!(matches!(
                    db.commit_inverse(TransactionId::new(104), original)
                        .unwrap(),
                    CommitOutcome::AlreadyCommitted { .. }
                ));
                assert!(matches!(
                    db.commit_inverse(TransactionId::new(106), undo).unwrap(),
                    CommitOutcome::AlreadyCommitted { .. }
                ));
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont1041.child", authoritative)]
struct Child {
    #[cfmd(id)]
    id: Id<Child>,
    value: i64,
}
#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont1041.parent", authoritative)]
struct Parent {
    #[cfmd(id)]
    id: Id<Parent>,
    #[cfmd(orphan = "delete")]
    children: OwnedMany<Child>,
}
#[derive(CfmdSchema)]
struct Model {
    parents: EntitySet<Parent>,
    children: EntitySet<Child>,
}

#[test]
fn object_first_cascade_inverse_and_redo_from_history_after_gc() {
    for (storage, encryption) in profiles() {
        object_first_cascade_inverse_and_redo_profile(storage, encryption, true);
    }
}

#[test]
fn object_first_cascade_inverse_and_redo_across_singlefile_rotations() {
    object_first_cascade_inverse_and_redo_profile(Storage::SingleFile, Encryption::None, false);
}

fn object_first_cascade_inverse_and_redo_profile(
    storage: Storage,
    encryption: Encryption,
    compact: bool,
) {
    let fixture = Fixture::new();
    let path = fixture.path();
    let db = Database::builder(&path)
        .storage(storage)
        .encryption(encryption.clone())
        .create_authoritative::<Model>()
        .unwrap();
    let seed = db
        .context::<Model>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(201))
        .unwrap();
    seed.parents
        .add(Parent {
            id: Id::new(1),
            children: OwnedMany::new([
                Child {
                    id: Id::new(2),
                    value: 20,
                },
                Child {
                    id: Id::new(3),
                    value: 30,
                },
            ]),
        })
        .unwrap();
    seed.parents
        .add(Parent {
            id: Id::new(4),
            children: OwnedMany::new([Child {
                id: Id::new(5),
                value: 50,
            }]),
        })
        .unwrap();
    seed.commit().unwrap();
    drop(seed);
    let before = db.snapshot().unwrap();
    let delete = db
        .context::<Model>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(202))
        .unwrap();
    delete
        .parents
        .delete_owned_orphan::<Child>(Id::new(1), "children", Id::new(2))
        .unwrap();
    delete.commit().unwrap();
    drop(delete);
    assert!(
        db.context::<Model>()
            .unwrap()
            .children
            .get(Id::new(2))
            .unwrap()
            .is_none()
    );
    assert_eq!(
        before
            .objects::<Child>()
            .unwrap()
            .get(Id::new(2))
            .unwrap()
            .unwrap()
            .value()
            .value,
        20
    );
    drop(before);
    let disjoint = db
        .context::<Model>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(203))
        .unwrap();
    disjoint
        .children
        .set(Id::new(5), |c| c.value(), 55_i64)
        .unwrap();
    disjoint.commit().unwrap();
    drop(disjoint);
    db.checkpoint_source_native466().unwrap();
    if compact {
        db.compact_obsolete_source_native938().unwrap();
    }
    drop(db);
    let db = Database::builder(&path)
        .storage(storage)
        .encryption(encryption.clone())
        .open()
        .unwrap();
    let original = effect(&db, 202);
    assert!(matches!(
        db.commit_inverse(TransactionId::new(204), original)
            .unwrap(),
        CommitOutcome::Committed { .. }
    ));
    let ctx = db.context::<Model>().unwrap();
    assert_eq!(ctx.children.require(Id::new(2)).unwrap().value, 20);
    assert_eq!(ctx.children.require(Id::new(5)).unwrap().value, 55);
    assert_eq!(
        ctx.parents
            .require(Id::new(1))
            .unwrap()
            .children
            .count()
            .unwrap(),
        2
    );
    drop(ctx);
    let undo = effect(&db, 204);
    assert!(matches!(
        db.commit_inverse(TransactionId::new(205), undo).unwrap(),
        CommitOutcome::Committed { .. }
    ));
    assert!(
        db.context::<Model>()
            .unwrap()
            .children
            .get(Id::new(2))
            .unwrap()
            .is_none()
    );
    db.checkpoint_source_native466().unwrap();
    if compact {
        db.compact_obsolete_source_native938().unwrap();
    }
    drop(db);
    let db = Database::builder(&path)
        .storage(storage)
        .encryption(encryption.clone())
        .open()
        .unwrap();
    assert!(matches!(
        db.commit_inverse(TransactionId::new(204), original)
            .unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    assert!(matches!(
        db.commit_inverse(TransactionId::new(205), undo).unwrap(),
        CommitOutcome::AlreadyCommitted { .. }
    ));
    let ctx = db.context::<Model>().unwrap();
    assert!(ctx.children.get(Id::new(2)).unwrap().is_none());
    assert_eq!(ctx.children.require(Id::new(5)).unwrap().value, 55);
    assert_eq!(
        ctx.parents
            .require(Id::new(1))
            .unwrap()
            .children
            .count()
            .unwrap(),
        1
    );
}

#[test]
fn forgotten_or_unknown_history_cannot_publish_inverse() {
    let fixture = Fixture::new();
    let path = fixture.path();
    let relation = RelationId::new(1041_101);
    let eq = EquivalenceId::new(1041_102);
    let schema = Schema::builder()
        .revisions(1041, 1)
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(relation, [Type::i64()], [eq]))
        .build()
        .unwrap();
    let db = Database::builder(&path)
        .storage(Storage::Directory)
        .schema(schema)
        .create()
        .unwrap();
    apply(&db, relation, 301, &[1], &[]);
    let original = effect(&db, 301);
    let before = db.causal_history639().unwrap();
    assert!(db.commit_inverse(TransactionId::new(302), 0).is_err());
    assert_eq!(db.causal_history639().unwrap(), before);
    assert!(
        db.release_causal_history_source_native938()
            .unwrap()
            .is_some()
    );
    db.compact_obsolete_source_native938().unwrap();
    drop(db);
    let db = Database::builder(&path)
        .storage(Storage::Directory)
        .open()
        .unwrap();
    assert!(
        db.commit_inverse(TransactionId::new(303), original)
            .is_err()
    );
    assert_eq!(rows(&db, relation), vec![1]);
    apply(&db, relation, 304, &[2], &[]);
    let next = effect(&db, 304);
    db.commit_inverse(TransactionId::new(305), next).unwrap();
    assert_eq!(rows(&db, relation), vec![1]);
}

#[test]
fn gamma_set_inverse_recovers_original_representative_and_rejects_rebirth_conflict() {
    for (storage, encryption) in profiles() {
        let fixture = Fixture::new();
        let path = fixture.path();
        let relation = RelationId::new(1041_201);
        let eq = EquivalenceId::new(1041_202);
        let schema = Schema::builder()
            .revisions(1041, 1)
            .equivalence(eq, PrimitiveEquivalence::TextAsciiCaseInsensitive)
            .relation(RelationSchema::set(relation, [Type::text()], [eq]))
            .build()
            .unwrap();
        let db = Database::builder(&path)
            .storage(storage)
            .encryption(encryption.clone())
            .schema(schema)
            .create()
            .unwrap();
        let apply = |db: &Database, tx, add: &[&str], remove: &[&str]| {
            let epoch = db.source_epoch466().unwrap();
            db.commit_exact_source_native466(
                TransactionId::new(tx),
                &epoch,
                &[ExactRelationMutation {
                    relation,
                    inserted: add.iter().map(|s| vec![Value::Text((*s).into())]).collect(),
                    removed: remove
                        .iter()
                        .map(|s| vec![Value::Text((*s).into())])
                        .collect(),
                }],
            )
            .unwrap();
        };
        apply(&db, 401, &["Alpha", "BETA"], &[]);
        apply(&db, 402, &["New"], &["alpha"]);
        apply(&db, 403, &["Other"], &[]);
        db.checkpoint_source_native466().unwrap();
        drop(db);
        let db = Database::builder(&path)
            .storage(storage)
            .encryption(encryption)
            .open()
            .unwrap();
        let original = effect(&db, 402);
        db.commit_inverse(TransactionId::new(404), original)
            .unwrap();
        let result = db
            .snapshot()
            .unwrap()
            .execute(&Query::scan(relation))
            .unwrap();
        assert_eq!(result.rows().len(), 3);
        assert!(result.rows().contains(&vec![Value::Text("Alpha".into())]));
        assert!(result.rows().contains(&vec![Value::Text("BETA".into())]));
        apply(&db, 405, &[], &["ALPHA"]);
        let deleted = effect(&db, 405);
        apply(&db, 406, &["alpha"], &[]);
        let before = db.causal_history639().unwrap();
        assert!(db.commit_inverse(TransactionId::new(407), deleted).is_err());
        assert_eq!(db.causal_history639().unwrap(), before);
    }
}

#[test]
fn native_cfna_inverse_torn_record_never_publishes_partial_state() {
    fn copy_tree(source: &std::path::Path, target: &std::path::Path) {
        std::fs::create_dir_all(target).unwrap();
        for entry in std::fs::read_dir(source).unwrap() {
            let entry = entry.unwrap();
            let dst = target.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy_tree(&entry.path(), &dst);
            } else {
                std::fs::copy(entry.path(), dst).unwrap();
            }
        }
    }
    let fixture = Fixture::new();
    let path = fixture.path();
    let relation = RelationId::new(1041_301);
    let eq = EquivalenceId::new(1041_302);
    let schema = Schema::builder()
        .revisions(1041, 1)
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(relation, [Type::i64()], [eq]))
        .build()
        .unwrap();
    let db = Database::builder(&path)
        .storage(Storage::Directory)
        .schema(schema)
        .create()
        .unwrap();
    apply(&db, relation, 501, &[1, 2], &[]);
    apply(&db, relation, 502, &[8], &[1]);
    let original = effect(&db, 502);
    let wal = std::fs::read_dir(&path)
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.extension().is_some_and(|e| e == "cfna"))
        .unwrap();
    let before = std::fs::metadata(&wal).unwrap().len() as usize;
    db.commit_inverse(TransactionId::new(503), original)
        .unwrap();
    let bytes = std::fs::read(&wal).unwrap();
    assert!(bytes.len() > before + 2);
    drop(db);
    for (i, cut) in [
        before,
        before + 1,
        (before + bytes.len()) / 2,
        bytes.len() - 1,
        bytes.len(),
    ]
    .into_iter()
    .enumerate()
    {
        let target = fixture.0.join(format!("torn-{i}"));
        copy_tree(&path, &target);
        std::fs::write(target.join(wal.file_name().unwrap()), &bytes[..cut]).unwrap();
        let recovered = Database::builder(&target)
            .storage(Storage::Directory)
            .open()
            .unwrap_or_else(|e| panic!("cut {i} ({cut}): {e:?}"));
        let committed = recovered
            .causal_history639()
            .unwrap()
            .entries()
            .iter()
            .any(|e| e.transaction() == TransactionId::new(503));
        assert_eq!(committed, cut == bytes.len());
        assert_eq!(
            rows(&recovered, relation),
            if committed { vec![1, 2] } else { vec![2, 8] }
        );
        if committed {
            assert!(matches!(
                recovered
                    .commit_inverse(TransactionId::new(503), original)
                    .unwrap(),
                CommitOutcome::AlreadyCommitted { .. }
            ));
        } else {
            if i == 3 {
                let other = effect(&recovered, 501);
                assert!(
                    recovered
                        .commit_inverse(TransactionId::new(503), other)
                        .is_err()
                );
                assert_eq!(rows(&recovered, relation), vec![2, 8]);
            }
            assert!(matches!(
                recovered
                    .commit_inverse(TransactionId::new(503), original)
                    .unwrap_or_else(|e| panic!("retry at cut {i} ({cut}): {e:?}")),
                CommitOutcome::Committed { .. }
            ));
        }
        drop(recovered);
        let cold = Database::builder(&target)
            .storage(Storage::Directory)
            .open()
            .unwrap();
        assert_eq!(rows(&cold, relation), vec![1, 2]);
        assert!(matches!(
            cold.commit_inverse(TransactionId::new(503), original)
                .unwrap(),
            CommitOutcome::AlreadyCommitted { .. }
        ));
    }
    let target = fixture.0.join("corrupt-full-frame");
    copy_tree(&path, &target);
    let mut corrupt = bytes.clone();
    *corrupt.last_mut().unwrap() ^= 1;
    std::fs::write(target.join(wal.file_name().unwrap()), &corrupt).unwrap();
    assert!(
        Database::builder(&target)
            .storage(Storage::Directory)
            .open()
            .is_err()
    );
    assert_eq!(
        std::fs::read(target.join(wal.file_name().unwrap())).unwrap(),
        corrupt
    );
}

#[test]
fn native_mixed_inverse_retries_after_torn_commit_in_all_profiles() {
    fn copy_tree(source: &std::path::Path, target: &std::path::Path) {
        std::fs::create_dir_all(target).unwrap();
        for entry in std::fs::read_dir(source).unwrap() {
            let entry = entry.unwrap();
            let dst = target.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy_tree(&entry.path(), &dst);
            } else {
                std::fs::copy(entry.path(), dst).unwrap();
            }
        }
    }
    for (profile, (storage, encryption)) in profiles().into_iter().enumerate() {
        let fixture = Fixture::new();
        let path = fixture.path();
        let db = Database::builder(&path)
            .storage(storage)
            .encryption(encryption.clone())
            .create_authoritative::<Model>()
            .unwrap();
        let seed = db
            .context::<Model>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(601))
            .unwrap();
        seed.parents
            .add(Parent {
                id: Id::new(1),
                children: OwnedMany::new([Child {
                    id: Id::new(2),
                    value: 20,
                }]),
            })
            .unwrap();
        seed.commit().unwrap();
        drop(seed);
        let delete = db
            .context::<Model>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(602))
            .unwrap();
        delete
            .parents
            .delete_owned_orphan::<Child>(Id::new(1), "children", Id::new(2))
            .unwrap();
        delete.commit().unwrap();
        drop(delete);
        let original = effect(&db, 602);
        let wal = if profile == 0 {
            std::fs::read_dir(&path)
                .unwrap()
                .map(|e| e.unwrap().path())
                .find(|p| p.extension().is_some_and(|e| e == "cfna"))
                .unwrap()
        } else {
            path.clone()
        };
        let before = std::fs::metadata(&wal).unwrap().len() as usize;
        db.commit_inverse(TransactionId::new(603), original)
            .unwrap();
        let bytes = std::fs::read(&wal).unwrap();
        assert!(bytes.len() > before + 2);
        drop(db);
        for (i, cut) in [
            before,
            before + 1,
            (before + bytes.len()) / 2,
            bytes.len() - 1,
            bytes.len(),
        ]
        .into_iter()
        .enumerate()
        {
            let target = fixture.0.join(format!("mixed-{profile}-{i}"));
            let target_wal = if profile == 0 {
                copy_tree(&path, &target);
                target.join(wal.file_name().unwrap())
            } else {
                target.clone()
            };
            std::fs::write(&target_wal, &bytes[..cut]).unwrap();
            let recovered = Database::builder(&target)
                .storage(storage)
                .encryption(encryption.clone())
                .open()
                .unwrap_or_else(|e| panic!("mixed profile {profile}, cut {i}: {e:?}"));
            let committed = cut == bytes.len();
            let ctx = recovered.context::<Model>().unwrap();
            assert_eq!(ctx.children.get(Id::new(2)).unwrap().is_some(), committed);
            assert_eq!(
                ctx.parents
                    .require(Id::new(1))
                    .unwrap()
                    .children
                    .count()
                    .unwrap(),
                usize::from(committed)
            );
            drop(ctx);
            let outcome = recovered
                .commit_inverse(TransactionId::new(603), original)
                .unwrap();
            assert_eq!(
                matches!(outcome, CommitOutcome::AlreadyCommitted { .. }),
                committed
            );
            drop(recovered);
            let cold = Database::builder(&target)
                .storage(storage)
                .encryption(encryption.clone())
                .open()
                .unwrap();
            let ctx = cold.context::<Model>().unwrap();
            assert_eq!(ctx.children.require(Id::new(2)).unwrap().value, 20);
            assert_eq!(
                ctx.parents
                    .require(Id::new(1))
                    .unwrap()
                    .children
                    .count()
                    .unwrap(),
                1
            );
            drop(ctx);
            assert!(matches!(
                cold.commit_inverse(TransactionId::new(603), original)
                    .unwrap(),
                CommitOutcome::AlreadyCommitted { .. }
            ));
        }
    }
}
