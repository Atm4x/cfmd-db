use cfmd::dynamic::{
    EquivalenceId, PrimitiveEquivalence, Query, RelationId, RelationSchema, Type, Value,
};
use cfmd::{
    CommitOutcome, Database, Encryption, EncryptionKey, ErrorKind, ExactRelationMutation, Schema,
    Storage, TransactionId,
};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let root = std::env::temp_dir().join(format!(
            "cfmd-cont1042-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&root).unwrap();
        Self(root)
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
            Encryption::aes256_gcm_siv(EncryptionKey::from_bytes([42; 32]).unwrap()),
        ),
    ]
}
fn schema() -> (Schema, RelationId, RelationId) {
    let bag = RelationId::new(1042_001);
    let set = RelationId::new(1042_002);
    let eq = EquivalenceId::new(1042_003);
    let text = EquivalenceId::new(1042_004);
    (
        Schema::builder()
            .revisions(1042, 1)
            .equivalence(eq, PrimitiveEquivalence::I64Exact)
            .equivalence(text, PrimitiveEquivalence::TextAsciiCaseInsensitive)
            .relation(RelationSchema::bag(bag, [Type::i64()], [eq]))
            .relation(RelationSchema::set(set, [Type::text()], [text]))
            .build()
            .unwrap(),
        bag,
        set,
    )
}
fn bag_delta(relation: RelationId, add: &[i64], remove: &[i64]) -> ExactRelationMutation {
    ExactRelationMutation {
        relation,
        inserted: add.iter().map(|n| vec![Value::I64(*n)]).collect(),
        removed: remove.iter().map(|n| vec![Value::I64(*n)]).collect(),
    }
}
fn set_delta(relation: RelationId, add: &[&str], remove: &[&str]) -> ExactRelationMutation {
    ExactRelationMutation {
        relation,
        inserted: add.iter().map(|s| vec![Value::Text((*s).into())]).collect(),
        removed: remove
            .iter()
            .map(|s| vec![Value::Text((*s).into())])
            .collect(),
    }
}
fn rows(db: &Database, relation: RelationId) -> Vec<Vec<Value>> {
    db.snapshot()
        .unwrap()
        .execute(&Query::scan(relation))
        .unwrap()
        .rows()
        .to_vec()
}
fn copy_tree(source: &Path, target: &Path) {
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
#[test]
fn owner_bound_ingress_and_exact_retry_after_checkpoint_gc_and_two_reopens() {
    for (storage, encryption) in profiles() {
        let fixture = Fixture::new();
        let a = fixture.0.join("a");
        let b = fixture.0.join("b");
        let (schema, bag, set) = schema();
        let db = Database::builder(&a)
            .storage(storage)
            .encryption(encryption.clone())
            .schema(schema.clone())
            .create()
            .unwrap();
        let foreign = Database::builder(&b)
            .storage(storage)
            .encryption(encryption.clone())
            .schema(schema)
            .create()
            .unwrap();
        let source = db.source_epoch466().unwrap();
        let other = foreign.source_epoch466().unwrap();
        assert_eq!(source.revision(), other.revision());
        let tx = TransactionId::new(1042_010);
        let delta = [
            bag_delta(bag, &[5, 5, 7], &[]),
            set_delta(set, &["Alpha", "BETA"], &[]),
        ];
        assert_eq!(
            foreign
                .commit_exact_source_native466(tx, &source, &delta)
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidPlan
        );
        assert!(rows(&foreign, bag).is_empty());
        assert!(matches!(
            db.commit_exact_source_native466(tx, &source, &delta)
                .unwrap(),
            CommitOutcome::Committed { .. }
        ));
        foreign
            .commit_exact_source_native466(tx, &other, &delta)
            .unwrap();
        assert_eq!(
            foreign
                .commit_exact_source_native466(tx, &source, &delta)
                .unwrap_err()
                .kind(),
            ErrorKind::TransactionConflict
        );
        assert_eq!(
            db.commit_exact_source_native466(tx, &other, &delta)
                .unwrap_err()
                .kind(),
            ErrorKind::TransactionConflict
        );
        assert!(matches!(
            db.commit_exact_source_native466(tx, &source, &delta)
                .unwrap(),
            CommitOutcome::AlreadyCommitted { .. }
        ));
        let next = db.source_epoch466().unwrap();
        let pinned = db.snapshot().unwrap();
        let history = db.causal_history639().unwrap();
        assert_eq!(
            db.commit_exact_source_native466(tx, &next, &delta)
                .unwrap_err()
                .kind(),
            ErrorKind::TransactionConflict
        );
        assert!(
            db.commit_exact_source_native466(
                TransactionId::new(1042_011),
                &source,
                &[bag_delta(bag, &[12], &[])]
            )
            .is_err()
        );
        assert!(
            db.commit_exact_source_native466(tx, &source, &[bag_delta(bag, &[12], &[])])
                .is_err()
        );
        let tx2 = TransactionId::new(1042_012);
        assert!(
            db.commit_exact_source_native466(
                tx2,
                &next,
                &[bag_delta(bag, &[99], &[]), bag_delta(set, &[99], &[])]
            )
            .is_err()
        );
        assert_eq!(db.causal_history639().unwrap(), history);
        let next_delta = [
            bag_delta(bag, &[8], &[5]),
            set_delta(set, &["Gamma"], &["alpha"]),
        ];
        db.commit_exact_source_native466(tx2, &next, &next_delta)
            .unwrap();
        assert_eq!(
            pinned.execute(&Query::scan(bag)).unwrap().rows(),
            &[
                vec![Value::I64(5)],
                vec![Value::I64(5)],
                vec![Value::I64(7)]
            ]
        );
        drop(pinned);
        let expected_bag = rows(&db, bag);
        let expected_set = rows(&db, set);
        assert_eq!(
            expected_bag,
            vec![
                vec![Value::I64(5)],
                vec![Value::I64(7)],
                vec![Value::I64(8)]
            ]
        );
        assert_eq!(expected_set.len(), 2);
        assert!(expected_set.contains(&vec![Value::Text("BETA".into())]));
        assert!(expected_set.contains(&vec![Value::Text("Gamma".into())]));
        let closed = db.source_epoch466().unwrap();
        let history = db.causal_history639().unwrap();
        db.checkpoint_source_native466().unwrap();
        db.compact_obsolete_source_native938().unwrap();
        drop(db);
        drop(foreign);
        for _ in 0..2 {
            let db = Database::builder(&a)
                .storage(storage)
                .encryption(encryption.clone())
                .open()
                .unwrap();
            assert_eq!(rows(&db, bag), expected_bag);
            assert_eq!(rows(&db, set), expected_set);
            assert_eq!(db.causal_history639().unwrap(), history);
            assert!(matches!(
                db.commit_exact_source_native466(tx, &source, &delta)
                    .unwrap(),
                CommitOutcome::AlreadyCommitted { .. }
            ));
            assert!(matches!(
                db.commit_exact_source_native466(tx2, &next, &next_delta)
                    .unwrap(),
                CommitOutcome::AlreadyCommitted { .. }
            ));
            assert_eq!(
                db.commit_exact_source_native466(
                    TransactionId::new(1042_013),
                    &closed,
                    &[bag_delta(bag, &[11], &[])]
                )
                .unwrap_err()
                .kind(),
                ErrorKind::InvalidPlan
            );
            assert!(
                db.commit_exact_source_native466(tx, &other, &delta)
                    .is_err()
            );
            assert_eq!(db.causal_history639().unwrap(), history);
        }
    }
}
#[test]
fn atomic_multirelation_ingress_recovers_all_wal_cut_boundaries() {
    for (profile, (storage, encryption)) in profiles().into_iter().enumerate() {
        let fixture = Fixture::new();
        let path = fixture.0.join("source");
        let (schema, bag, set) = schema();
        let db = Database::builder(&path)
            .storage(storage)
            .encryption(encryption.clone())
            .schema(schema)
            .create()
            .unwrap();
        db.commit_exact_source_native466(
            TransactionId::new(1042_100),
            &db.source_epoch466().unwrap(),
            &[
                bag_delta(bag, &[3, 3, 7], &[]),
                set_delta(set, &["Alpha"], &[]),
            ],
        )
        .unwrap();
        let old_bag = rows(&db, bag);
        let old_set = rows(&db, set);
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
        let epoch = db.source_epoch466().unwrap();
        let tx = TransactionId::new(1042_101);
        let delta = [
            bag_delta(bag, &[9], &[3]),
            set_delta(set, &["Beta"], &["alpha"]),
        ];
        db.commit_exact_source_native466(tx, &epoch, &delta)
            .unwrap();
        let new_bag = rows(&db, bag);
        let new_set = rows(&db, set);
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
            let dst = if profile == 0 {
                copy_tree(&path, &target);
                target.join(wal.file_name().unwrap())
            } else {
                target.clone()
            };
            std::fs::write(&dst, &bytes[..cut]).unwrap();
            let recovered = Database::builder(&target)
                .storage(storage)
                .encryption(encryption.clone())
                .open()
                .unwrap_or_else(|e| panic!("profile {profile} cut {i}: {e:?}"));
            let committed = cut == bytes.len();
            assert_eq!(
                rows(&recovered, bag),
                if committed {
                    new_bag.clone()
                } else {
                    old_bag.clone()
                }
            );
            assert_eq!(
                rows(&recovered, set),
                if committed {
                    new_set.clone()
                } else {
                    old_set.clone()
                }
            );
            let count = recovered
                .causal_history639()
                .unwrap()
                .entries()
                .iter()
                .filter(|e| e.transaction() == tx)
                .count();
            assert_eq!(count, usize::from(committed));
            if committed {
                assert!(matches!(
                    recovered
                        .commit_exact_source_native466(tx, &epoch, &delta)
                        .unwrap(),
                    CommitOutcome::AlreadyCommitted { .. }
                ));
            } else {
                assert!(
                    recovered
                        .commit_exact_source_native466(tx, &epoch, &delta)
                        .is_err()
                );
                if i == 3 {
                    recovered.retire_recovered_prepare633(tx).unwrap();
                }
                let current = recovered.source_epoch466().unwrap();
                assert!(matches!(
                    recovered
                        .commit_exact_source_native466(tx, &current, &delta)
                        .unwrap_or_else(|e| panic!("profile {profile} cut {i}: {e:?}")),
                    CommitOutcome::Committed { .. }
                ));
                assert!(matches!(
                    recovered
                        .commit_exact_source_native466(tx, &current, &delta)
                        .unwrap(),
                    CommitOutcome::AlreadyCommitted { .. }
                ));
            }
            drop(recovered);
            let cold = Database::builder(&target)
                .storage(storage)
                .encryption(encryption.clone())
                .open()
                .unwrap();
            assert_eq!(rows(&cold, bag), new_bag);
            assert_eq!(rows(&cold, set), new_set);
            assert_eq!(
                cold.causal_history639()
                    .unwrap()
                    .entries()
                    .iter()
                    .filter(|e| e.transaction() == tx)
                    .count(),
                1
            );
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, cfmd::CfmdEntity)]
#[cfmd(key = "cont1042.ingress.child", authoritative)]
struct Child {
    #[cfmd(id)]
    id: cfmd::Id<Child>,
    value: i64,
}
#[derive(Debug, Clone, PartialEq, Eq, cfmd::CfmdEntity)]
#[cfmd(key = "cont1042.ingress.parent", authoritative)]
struct Parent {
    #[cfmd(id)]
    id: cfmd::Id<Parent>,
    #[cfmd(orphan = "delete")]
    children: cfmd::OwnedMany<Child>,
}
#[derive(cfmd::CfmdSchema)]
struct Model {
    parents: cfmd::EntitySet<Parent>,
    children: cfmd::EntitySet<Child>,
}

#[test]
fn typed_plan_candidate_ownership_and_mixed_commit_share_one_native_history() {
    use cfmd::{Id, Object, OwnedMany};
    for (storage, encryption) in profiles() {
        let fixture = Fixture::new();
        let path = fixture.0.join("typed");
        let db = Database::builder(&path)
            .storage(storage)
            .encryption(encryption.clone())
            .create_authoritative::<Model>()
            .unwrap();
        let pinned = db.snapshot().unwrap();
        let mut plan = db.plan().unwrap();
        let parent = Id::<Parent>::new(1);
        let child = Id::<Child>::new(2);
        plan.create_flat481(Parent {
            id: parent,
            children: OwnedMany::empty(),
        })
        .unwrap();
        plan.create_flat481(Child {
            id: child,
            value: 7,
        })
        .unwrap();
        plan.attach_newborn_owned483(parent, "children", child)
            .unwrap();
        let candidate = plan.candidate().unwrap();
        assert_eq!(
            candidate
                .execute(&Query::scan(Parent::relation_id()))
                .unwrap()
                .rows()
                .len(),
            1
        );
        assert_eq!(
            candidate
                .execute(&Query::scan(Child::relation_id()))
                .unwrap()
                .rows()
                .len(),
            1
        );
        assert!(
            pinned
                .execute(&Query::scan(Child::relation_id()))
                .unwrap()
                .rows()
                .is_empty()
        );
        let tx = TransactionId::new(1042_200);
        assert!(matches!(
            db.commit_plan(&plan, tx).unwrap(),
            CommitOutcome::Committed { .. }
        ));
        assert!(matches!(
            db.commit_plan(&plan, tx).unwrap(),
            CommitOutcome::AlreadyCommitted { .. }
        ));
        assert_eq!(db.causal_history639().unwrap().entries().len(), 1);
        assert_eq!(
            rows(&db, Child::relation_id()),
            candidate
                .execute(&Query::scan(Child::relation_id()))
                .unwrap()
                .rows()
        );
        assert!(
            pinned
                .execute(&Query::scan(Child::relation_id()))
                .unwrap()
                .rows()
                .is_empty()
        );
        drop(candidate);
        drop(plan);
        drop(pinned);
        let ctx = db.context::<Model>().unwrap();
        assert_eq!(
            ctx.parents
                .require(parent)
                .unwrap()
                .children
                .count()
                .unwrap(),
            1
        );
        assert_eq!(ctx.children.require(child).unwrap().value, 7);
        drop(ctx);
        let mut bad = db.plan().unwrap();
        let second = Id::<Parent>::new(3);
        bad.create_flat481(Parent {
            id: second,
            children: OwnedMany::empty(),
        })
        .unwrap();
        assert!(
            bad.attach_newborn_owned483(second, "children", child)
                .is_err()
        );
        drop(bad);
        assert!(
            db.context::<Model>()
                .unwrap()
                .parents
                .get(second)
                .unwrap()
                .is_none()
        );
        let ctx = db
            .context::<Model>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(1042_201))
            .unwrap();
        ctx.children
            .set(child, |child| child.value(), 9_i64)
            .unwrap();
        ctx.commit().unwrap();
        drop(ctx);
        db.checkpoint_source_native466().unwrap();
        db.compact_obsolete_source_native938().unwrap();
        drop(db);
        for _ in 0..2 {
            let db = Database::builder(&path)
                .storage(storage)
                .encryption(encryption.clone())
                .open()
                .unwrap();
            let ctx = db.context::<Model>().unwrap();
            assert_eq!(
                ctx.parents
                    .require(parent)
                    .unwrap()
                    .children
                    .count()
                    .unwrap(),
                1
            );
            assert_eq!(ctx.children.require(child).unwrap().value, 9);
            assert!(ctx.parents.get(second).unwrap().is_none());
            assert_eq!(db.causal_history639().unwrap().entries().len(), 2);
        }
    }
}

#[test]
fn hosted_old_world_exact_schema_transport_and_target_authority_survive_reopen() {
    use cfmd::dynamic::{
        MigrationColumnRule, MigrationHistoryPolicy, MigrationModel, MigrationRelationRule,
        MigrationValueExpr,
    };
    use cfmd::{Permission, PermissionSet, PrincipalId, Session};
    for (storage, encryption) in profiles() {
        let fixture = Fixture::new();
        let path = fixture.0.join("bridge");
        let old = RelationId::new(1042_401);
        let new = RelationId::new(1042_402);
        let eq = EquivalenceId::new(1042_403);
        let schema = |rev, relation| {
            Schema::builder()
                .revisions(rev, 1)
                .equivalence(eq, PrimitiveEquivalence::I64Exact)
                .relation(RelationSchema::bag(relation, [Type::i64()], [eq]))
                .build()
                .unwrap()
        };
        let db = Database::builder(&path)
            .storage(storage)
            .encryption(encryption.clone())
            .schema(schema(1042, old))
            .create()
            .unwrap();
        let before_migration = db.source_epoch466().unwrap().revision();
        let pre_tx = TransactionId::new(1042_410);
        let pre_delta = [bag_delta(old, &[1, 1], &[])];
        let old_writer = db.session(Session::new(
            PrincipalId::new(1042_414),
            PermissionSet::from([
                Permission::Read,
                Permission::ModelRead,
                Permission::HistoryRead,
                Permission::WriteRelation(old),
            ]),
        ));
        assert!(matches!(
            old_writer
                .commit_exact_relation_intent(before_migration, 1042, 1, pre_tx, &pre_delta)
                .unwrap(),
            CommitOutcome::Committed { .. }
        ));
        drop(old_writer);
        let formation = db.source_epoch466().unwrap().revision();
        let program = MigrationModel::new(1042_411, schema(1043, new)).relation(
            MigrationRelationRule::Rows {
                source: old,
                target: new,
                columns: vec![MigrationColumnRule {
                    source_columns: vec![0],
                    target_column: 0,
                    value: MigrationValueExpr::Column(0),
                }],
            },
        );
        let prepared = db.prepare_migration(&program).unwrap();
        db.execute_migration(
            &prepared,
            TransactionId::new(1042_412),
            MigrationHistoryPolicy::Forget,
        )
        .unwrap();
        drop(prepared);
        let migration_effect = db
            .causal_history639()
            .unwrap()
            .entries()
            .iter()
            .find(|e| e.transaction() == TransactionId::new(1042_412))
            .unwrap()
            .effect_id();
        assert!(
            db.commit_inverse(TransactionId::new(1042_417), migration_effect)
                .is_err()
        );
        let target_rights = || {
            PermissionSet::from([
                Permission::Read,
                Permission::ModelRead,
                Permission::HistoryRead,
                Permission::WriteRelation(new),
            ])
        };
        let tx = TransactionId::new(1042_413);
        let delta = [bag_delta(old, &[7], &[1])];
        let writer = db.session(Session::new(PrincipalId::new(1042_414), target_rights()));
        let denied = db.session(Session::new(
            PrincipalId::new(1042_415),
            PermissionSet::from([
                Permission::Read,
                Permission::ModelRead,
                Permission::HistoryRead,
                Permission::WriteRelation(old),
            ]),
        ));
        assert!(
            denied
                .commit_exact_relation_intent(formation, 1042, 1, tx, &delta)
                .is_err()
        );
        assert!(
            writer
                .commit_exact_relation_intent(formation, 1042, 2, tx, &delta)
                .is_err()
        );
        assert!(matches!(
            writer
                .commit_exact_relation_intent(before_migration, 1042, 1, pre_tx, &pre_delta)
                .unwrap(),
            CommitOutcome::AlreadyCommitted { .. }
        ));
        assert!(
            denied
                .commit_exact_relation_intent(before_migration, 1042, 1, pre_tx, &pre_delta)
                .is_err()
        );
        assert!(
            writer
                .commit_exact_relation_intent(
                    before_migration,
                    1042,
                    1,
                    pre_tx,
                    &[bag_delta(old, &[1], &[])]
                )
                .is_err()
        );
        assert!(
            writer
                .commit_exact_relation_intent(
                    before_migration,
                    1042,
                    1,
                    TransactionId::new(1042_416),
                    &pre_delta
                )
                .is_err()
        );
        assert_eq!(
            rows(&db, new),
            vec![vec![Value::I64(1)], vec![Value::I64(1)]]
        );
        assert!(matches!(
            writer
                .commit_exact_relation_intent(formation, 1042, 1, tx, &delta)
                .unwrap(),
            CommitOutcome::Committed { .. }
        ));
        assert!(matches!(
            writer
                .commit_exact_relation_intent(formation, 1042, 1, tx, &delta)
                .unwrap(),
            CommitOutcome::AlreadyCommitted { .. }
        ));
        assert_eq!(
            rows(&db, new),
            vec![vec![Value::I64(1)], vec![Value::I64(7)]]
        );
        assert!(
            writer
                .commit_exact_relation_intent(formation, 1042, 1, tx, &[bag_delta(old, &[9], &[1])])
                .is_err()
        );
        drop(denied);
        drop(writer);
        db.checkpoint_source_native466().unwrap();
        db.compact_obsolete_source_native938().unwrap();
        drop(db);
        for _ in 0..2 {
            let db = Database::builder(&path)
                .storage(storage)
                .encryption(encryption.clone())
                .open()
                .unwrap();
            let writer = db.session(Session::new(PrincipalId::new(1042_414), target_rights()));
            assert!(matches!(
                writer
                    .commit_exact_relation_intent(formation, 1042, 1, tx, &delta)
                    .unwrap(),
                CommitOutcome::AlreadyCommitted { .. }
            ));
            assert!(matches!(
                writer
                    .commit_exact_relation_intent(before_migration, 1042, 1, pre_tx, &pre_delta)
                    .unwrap(),
                CommitOutcome::AlreadyCommitted { .. }
            ));
            assert_eq!(
                rows(&db, new),
                vec![vec![Value::I64(1)], vec![Value::I64(7)]]
            );
        }
    }
}

#[test]
fn transported_satisfied_set_receipt_retries_without_a_second_effect() {
    use cfmd::dynamic::{
        MigrationColumnRule, MigrationHistoryPolicy, MigrationModel, MigrationRelationRule,
        MigrationValueExpr,
    };
    use cfmd::{Permission, PermissionSet, PrincipalId, Session};
    for (storage, encryption) in profiles() {
        let fixture = Fixture::new();
        let path = fixture.0.join("satisfied");
        let old = RelationId::new(1042_501);
        let new = RelationId::new(1042_502);
        let eq = EquivalenceId::new(1042_503);
        let schema = |rev, relation| {
            Schema::builder()
                .revisions(rev, 1)
                .equivalence(eq, PrimitiveEquivalence::TextAsciiCaseInsensitive)
                .relation(RelationSchema::set(relation, [Type::text()], [eq]))
                .build()
                .unwrap()
        };
        let db = Database::builder(&path)
            .storage(storage)
            .encryption(encryption.clone())
            .schema(schema(1042, old))
            .create()
            .unwrap();
        db.commit_exact_source_native466(
            TransactionId::new(1042_510),
            &db.source_epoch466().unwrap(),
            &[set_delta(old, &["Seed"], &[])],
        )
        .unwrap();
        let formation = db.source_epoch466().unwrap().revision();
        let program = MigrationModel::new(1042_511, schema(1043, new)).relation(
            MigrationRelationRule::Rows {
                source: old,
                target: new,
                columns: vec![MigrationColumnRule {
                    source_columns: vec![0],
                    target_column: 0,
                    value: MigrationValueExpr::Column(0),
                }],
            },
        );
        let prepared = db.prepare_migration(&program).unwrap();
        db.execute_migration(
            &prepared,
            TransactionId::new(1042_512),
            MigrationHistoryPolicy::Forget,
        )
        .unwrap();
        drop(prepared);
        let rights = || {
            PermissionSet::from([
                Permission::Read,
                Permission::ModelRead,
                Permission::HistoryRead,
                Permission::WriteRelation(new),
            ])
        };
        let writer = db.session(Session::new(PrincipalId::new(1042_513), rights()));
        let current = db.source_epoch466().unwrap().revision();
        writer
            .commit_exact_relation_intent(
                current,
                1043,
                1,
                TransactionId::new(1042_514),
                &[set_delta(new, &["Alpha"], &[])],
            )
            .unwrap();
        let tx = TransactionId::new(1042_515);
        let delta = [set_delta(old, &["alpha"], &[])];
        let history = db.causal_history639().unwrap();
        assert!(matches!(
            writer
                .commit_exact_relation_intent(formation, 1042, 1, tx, &delta)
                .unwrap(),
            CommitOutcome::AlreadySatisfied { .. }
        ));
        assert_eq!(db.causal_history639().unwrap(), history);
        let current = db.source_epoch466().unwrap().revision();
        writer
            .commit_exact_relation_intent(
                current,
                1043,
                1,
                TransactionId::new(1042_516),
                &[set_delta(new, &["Beta"], &[])],
            )
            .unwrap();
        assert!(matches!(
            writer
                .commit_exact_relation_intent(formation, 1042, 1, tx, &delta)
                .unwrap(),
            CommitOutcome::AlreadyCommitted { .. }
        ));
        assert!(
            writer
                .commit_exact_relation_intent(
                    formation,
                    1042,
                    1,
                    tx,
                    &[set_delta(old, &["ALPHA"], &[])]
                )
                .is_err()
        );
        let expected = rows(&db, new);
        let history = db.causal_history639().unwrap();
        drop(writer);
        db.checkpoint_source_native466().unwrap();
        db.compact_obsolete_source_native938().unwrap();
        drop(db);
        for _ in 0..2 {
            let db = Database::builder(&path)
                .storage(storage)
                .encryption(encryption.clone())
                .open()
                .unwrap();
            let writer = db.session(Session::new(PrincipalId::new(1042_513), rights()));
            assert!(matches!(
                writer
                    .commit_exact_relation_intent(formation, 1042, 1, tx, &delta)
                    .unwrap(),
                CommitOutcome::AlreadyCommitted { .. }
            ));
            assert_eq!(rows(&db, new), expected);
            assert_eq!(db.causal_history639().unwrap(), history);
        }
    }
}

#[test]
fn cont1054_source_backed_bag_fifo_gamma_alias_and_cross_relation_query_parity() {
    let eq = EquivalenceId::new(1054_003);
    let left = RelationId::new(1054_001);
    let right = RelationId::new(1054_002);
    let schema = Schema::builder()
        .revisions(1054, 1)
        .equivalence(eq, PrimitiveEquivalence::TextAsciiCaseInsensitive)
        .relation(RelationSchema::bag(left, [Type::text()], [eq]))
        .relation(RelationSchema::bag(right, [Type::text()], [eq]))
        .build()
        .unwrap();
    for (storage, encryption) in profiles() {
        let fixture = Fixture::new();
        let path = fixture.0.join("db");
        let db = Database::builder(&path)
            .storage(storage)
            .encryption(encryption.clone())
            .schema(schema.clone())
            .create()
            .unwrap();
        let commit = |db: &Database, tx, effects: &[ExactRelationMutation]| {
            db.commit_exact_source_native466(
                TransactionId::new(tx),
                &db.source_epoch466().unwrap(),
                effects,
            )
            .unwrap();
        };
        commit(
            &db,
            1054_100,
            &[
                set_delta(left, &["Alpha", "ALPHA", "Beta", "alpha"], &[]),
                set_delta(right, &["aLpHa", "Gamma"], &[]),
            ],
        );
        let initial = db.snapshot().unwrap();
        let rev = initial.revision();
        let queries = [
            Query::scan(left),
            Query::scan(right),
            Query::scan(left).filter_eq(0, Value::Text("alPHA".into()), eq),
            Query::scan(left).difference(Query::scan(right)),
            Query::scan(left).join_eq(Query::scan(right), 0, 0, eq),
            Query::scan(left).anti_join(Query::scan(right), 0, 0, eq),
        ];
        let expected = queries
            .iter()
            .map(|q| initial.execute(q).unwrap().rows().to_vec())
            .collect::<Vec<_>>();
        drop(initial);
        commit(
            &db,
            1054_101,
            &[
                set_delta(left, &["DELTA"], &["alpha"]),
                set_delta(right, &["beta"], &["ALPHA"]),
            ],
        );
        commit(
            &db,
            1054_102,
            &[
                set_delta(left, &["alpha"], &["ALPHA", "delta"]),
                set_delta(right, &[], &["gamma"]),
            ],
        );
        let check = |historical: &cfmd::HistoricalReadContext1043| {
            for (q, expected) in queries.iter().zip(&expected) {
                assert_eq!(historical.execute(q).unwrap().rows(), expected);
                let prepared = historical.prepare(q).unwrap();
                assert_eq!(
                    historical.execute_prepared(&prepared).unwrap().rows(),
                    expected
                );
            }
        };
        let pinned = db.at(rev).unwrap();
        check(&pinned);
        db.checkpoint_source_native466().unwrap();
        db.compact_obsolete_source_native938().unwrap();
        drop(db);
        check(&pinned);
        let reopened = Database::builder(&path)
            .storage(storage)
            .encryption(encryption)
            .open()
            .unwrap();
        let cold = reopened.at(rev).unwrap();
        drop(reopened);
        check(&cold);
    }
}

#[test]
fn cont1055_historical_set_signed_gamma_alias_across_revisions_and_reopen() {
    let (schema, bag, set) = schema();
    let query = Query::scan(set);
    for (storage, encryption) in profiles() {
        let fixture = Fixture::new();
        let path = fixture.0.join("db");
        let db = Database::builder(&path)
            .storage(storage)
            .encryption(encryption.clone())
            .schema(schema.clone())
            .create()
            .unwrap();
        let mut versions = Vec::new();
        for (i, (adds, removes)) in [
            (vec!["Alpha", "Beta", "Gamma"], vec![]),
            (vec!["Delta"], vec!["alpha", "bETA"]),
            (vec!["BETA", "ALPHA"], vec!["gamma"]),
            (vec!["GAMMA", "epsilon"], vec!["ALpha", "delta"]),
        ]
        .into_iter()
        .enumerate()
        {
            db.commit_exact_source_native466(
                TransactionId::new(1055_100 + i as u128),
                &db.source_epoch466().unwrap(),
                &[
                    set_delta(set, &adds, &removes),
                    bag_delta(bag, &[i as i64, i as i64], &[]),
                ],
            )
            .unwrap();
            let snapshot = db.snapshot().unwrap();
            versions.push((
                snapshot.revision(),
                snapshot.execute(&query).unwrap().rows().to_vec(),
                snapshot.execute(&Query::scan(bag)).unwrap().rows().to_vec(),
            ));
        }
        let check = |db: &Database| {
            for (revision, expected, expected_bag) in &versions {
                let historical = db.at(*revision).unwrap();
                assert_eq!(historical.execute(&query).unwrap().rows(), expected);
                assert_eq!(
                    historical.execute(&Query::scan(bag)).unwrap().rows(),
                    expected_bag
                );
            }
        };
        check(&db);
        db.checkpoint_source_native466().unwrap();
        db.compact_obsolete_source_native938().unwrap();
        drop(db);
        let reopened = Database::builder(&path)
            .storage(storage)
            .encryption(encryption)
            .open()
            .unwrap();
        check(&reopened);
    }
}
