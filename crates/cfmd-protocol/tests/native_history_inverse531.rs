use std::sync::atomic::{AtomicU64, Ordering};

use cfmd_protocol::{
    HostedRequest, HostedResponse, HostedSession, ProtocolQuery, ProtocolValue, QueryRequest,
    SnapshotTarget,
};
use cfmd_runtime::TransactionId;
use cfmd_runtime::Value;
use cfmd_runtime::{
    EquivalenceId, ExactRelationMutation, Permission, PermissionSet, PrimitiveEquivalence,
    PrincipalId, RelationId, RelationSchema, Schema, Session, Storage, Type, native::Database,
};

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-history-inverse531-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn reader(db: &Database, relations: &[RelationId]) -> HostedSession {
    let mut permissions = vec![Permission::HistoricalRead];
    permissions.extend(relations.iter().copied().map(Permission::ReadRelation));
    HostedSession::new(db.session(Session::new(
        PrincipalId::new(531),
        permissions.into_iter().collect(),
    )))
}

fn rows(
    host: &HostedSession,
    relation: RelationId,
    revision: u64,
) -> Vec<Vec<cfmd_protocol::ProtocolValue>> {
    let result = host
        .execute(HostedRequest::Query(QueryRequest {
            target: SnapshotTarget::Revision(revision),
            query: ProtocolQuery::Scan {
                relation: relation.raw(),
            },
        }))
        .unwrap();
    let HostedResponse::Query(rows) = result else {
        panic!("expected historical query");
    };
    assert_eq!(rows.revision, revision);
    rows.rows
}

#[test]
fn native_historical_inverse_of_mixed_bag_and_set_deletions_survives_cold_open() {
    let bag = RelationId::new(531_100);
    let set = RelationId::new(531_101);
    let eq = EquivalenceId::new(531_102);
    let schema = Schema::builder()
        .revisions(1, 1)
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(bag, [Type::i64()], [eq]))
        .relation(RelationSchema::set(set, [Type::i64()], [eq]))
        .build()
        .unwrap();
    for storage in [Storage::Directory, Storage::SingleFile] {
        let p = path();
        let db = Database::builder(&p)
            .storage(storage)
            .schema(schema.clone())
            .create()
            .unwrap();
        let values = [
            (vec![1, 2], vec![], vec![11, 22], vec![]),
            (vec![3], vec![1], vec![33], vec![11]),
            (vec![4], vec![2], vec![44], vec![22]),
        ];
        for (i, (bi, br, si, sr)) in values.into_iter().enumerate() {
            let epoch = db.source_epoch466().unwrap();
            db.commit_exact_source_native466(
                TransactionId::new(531_200 + i as u128),
                &epoch,
                &[
                    ExactRelationMutation {
                        relation: bag,
                        inserted: bi.into_iter().map(|v| vec![Value::I64(v)]).collect(),
                        removed: br.into_iter().map(|v| vec![Value::I64(v)]).collect(),
                    },
                    ExactRelationMutation {
                        relation: set,
                        inserted: si.into_iter().map(|v| vec![Value::I64(v)]).collect(),
                        removed: sr.into_iter().map(|v| vec![Value::I64(v)]).collect(),
                    },
                ],
            )
            .unwrap();
        }
        let check = |db: &Database| {
            let host = reader(db, &[bag, set]);
            for (revision, expected_bag, expected_set) in [
                (1, vec![], vec![]),
                (2, vec![1, 2], vec![11, 22]),
                (3, vec![2, 3], vec![22, 33]),
                (4, vec![3, 4], vec![33, 44]),
            ] {
                let b: Vec<i64> = rows(&host, bag, revision)
                    .into_iter()
                    .map(|row| {
                        let [cfmd_protocol::ProtocolValue::I64(n)] = row.as_slice() else {
                            panic!("bag row");
                        };
                        *n
                    })
                    .collect();
                let mut s: Vec<i64> = rows(&host, set, revision)
                    .into_iter()
                    .map(|row| {
                        let [cfmd_protocol::ProtocolValue::I64(n)] = row.as_slice() else {
                            panic!("set row");
                        };
                        *n
                    })
                    .collect();
                s.sort();
                assert_eq!(b, expected_bag, "bag revision {revision}");
                assert_eq!(s, expected_set, "set revision {revision}");
            }
            assert!(
                host.execute(HostedRequest::Query(QueryRequest {
                    target: SnapshotTarget::Revision(5),
                    query: ProtocolQuery::Scan {
                        relation: bag.raw()
                    },
                }))
                .is_err()
            );
        };
        check(&db);
        drop(db);
        let reopened = Database::builder(&p).storage(storage).open().unwrap();
        check(&reopened);
        drop(reopened);
        match storage {
            Storage::Directory => std::fs::remove_dir_all(&p).unwrap(),
            Storage::SingleFile => {
                std::fs::remove_file(&p).unwrap();
                let wal = p.with_extension("cfmw");
                if wal.exists() {
                    std::fs::remove_file(wal).unwrap();
                }
            }
            Storage::Auto => unreachable!(),
        }
    }
}

#[test]
fn native_historical_set_inverse_uses_semantic_class_not_rust_equality() {
    let p = path();
    let relation = RelationId::new(531_300);
    let eq = EquivalenceId::new(531_301);
    let schema = Schema::builder()
        .revisions(1, 1)
        .equivalence(eq, PrimitiveEquivalence::TextAsciiCaseInsensitive)
        .relation(RelationSchema::set(relation, [Type::text()], [eq]))
        .build()
        .unwrap();
    let db = Database::builder(&p)
        .storage(Storage::Directory)
        .schema(schema)
        .create()
        .unwrap();
    for (i, (inserted, removed)) in [
        (vec!["Alpha"], vec![]),
        (vec!["Beta"], vec!["aLpHa"]),
        (vec!["gamma"], vec!["bEtA"]),
    ]
    .into_iter()
    .enumerate()
    {
        let epoch = db.source_epoch466().unwrap();
        db.commit_exact_source_native466(
            TransactionId::new(531_400 + i as u128),
            &epoch,
            &[ExactRelationMutation {
                relation,
                inserted: inserted
                    .into_iter()
                    .map(|v| vec![Value::Text(v.into())])
                    .collect(),
                removed: removed
                    .into_iter()
                    .map(|v| vec![Value::Text(v.into())])
                    .collect(),
            }],
        )
        .unwrap();
    }
    let host = reader(&db, &[relation]);
    for (revision, expected) in [
        (1, None),
        (2, Some("Alpha")),
        (3, Some("Beta")),
        (4, Some("gamma")),
    ] {
        let result = rows(&host, relation, revision);
        if let Some(expected) = expected {
            assert_eq!(result.len(), 1);
            let [cfmd_protocol::ProtocolValue::Text(text)] = result[0].as_slice() else {
                panic!("set text");
            };
            assert_eq!(
                text, expected,
                "historical representative must remain the exact originally stored value"
            );
        } else {
            assert!(result.is_empty());
        }
    }
    drop(host);
    drop(db);
    let db = Database::open(&p).unwrap();
    let host = reader(&db, &[relation]);
    assert!(rows(&host, relation, 1).is_empty());
    assert_eq!(rows(&host, relation, 2).len(), 1);
    drop(host);
    drop(db);
    std::fs::remove_dir_all(p).unwrap();
}

#[test]
fn cont1043_historical_native_algebra_exact_fifo_checkpoint_and_authority() {
    use cfmd_runtime::{Encryption, EncryptionKey, Query, RevisionId};
    let bag = RelationId::new(1043_001);
    let set = RelationId::new(1043_002);
    let eq = EquivalenceId::new(1043_003);
    let schema = Schema::builder()
        .revisions(1, 1)
        .equivalence(eq, PrimitiveEquivalence::TextAsciiCaseInsensitive)
        .relation(RelationSchema::bag(bag, [Type::text()], [eq]))
        .relation(RelationSchema::set(set, [Type::text()], [eq]))
        .build()
        .unwrap();
    for (storage, encryption) in [
        (Storage::Directory, Encryption::None),
        (Storage::SingleFile, Encryption::None),
        (
            Storage::SingleFile,
            Encryption::aes256_gcm_siv(EncryptionKey::from_bytes([43; 32]).unwrap()),
        ),
    ] {
        let root = path();
        std::fs::create_dir(&root).unwrap();
        let p = root.join("db");
        let db = Database::builder(&p)
            .storage(storage)
            .encryption(encryption.clone())
            .schema(schema.clone())
            .create()
            .unwrap();
        let delta = |relation, add: &[&str], remove: &[&str]| ExactRelationMutation {
            relation,
            inserted: add.iter().map(|s| vec![Value::Text((*s).into())]).collect(),
            removed: remove
                .iter()
                .map(|s| vec![Value::Text((*s).into())])
                .collect(),
        };
        let scan = Query::scan(bag);
        let joined = scan
            .clone()
            .join_eq(Query::scan(set), 0, 0, eq)
            .project(vec![0]);
        let filtered = scan
            .clone()
            .filter_eq(0, Value::Text("ALPHA".into()), eq)
            .project(vec![0]);
        let queries = [scan, joined, filtered, Query::scan(set)];
        let mut snapshots = Vec::new();
        for (i, (a, r, b, s)) in [
            (
                &["Alpha", "BETA", "alpha"][..],
                &[][..],
                &["alpha", "beta"][..],
                &[][..],
            ),
            (
                &["Gamma"][..],
                &["ALPHA"][..],
                &["gamma"][..],
                &["beta"][..],
            ),
            (
                &["DELTA"][..],
                &["BETA"][..],
                &["delta"][..],
                &["ALPHA"][..],
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let epoch = db.source_epoch466().unwrap();
            db.commit_exact_source_native466(
                TransactionId::new(1043_010 + i as u128),
                &epoch,
                &[delta(bag, a, r), delta(set, b, s)],
            )
            .unwrap();
            let snapshot = db.snapshot().unwrap();
            snapshots.push((
                snapshot.revision(),
                queries
                    .iter()
                    .map(|q| snapshot.execute(q).unwrap())
                    .collect::<Vec<_>>(),
            ));
        }
        let check = |db: &Database| {
            let current = db.snapshot().unwrap();
            for (revision, results) in &snapshots {
                for (q, expected) in queries.iter().zip(results) {
                    assert_eq!(
                        &current.query_at(*revision, q).unwrap(),
                        expected,
                        "profile {storage:?}, rev {revision:?}"
                    );
                }
            }
            let historical = snapshots[0].0;
            let limited = db.session(Session::new(
                PrincipalId::new(1043),
                PermissionSet::from([Permission::HistoricalRead, Permission::ReadRelation(bag)]),
            ));
            let read = limited.snapshot().unwrap();
            assert!(read.query_at(historical, &queries[0]).is_ok());
            assert!(read.query_at(historical, &queries[1]).is_err());
            let nohistory = db.session(Session::new(
                PrincipalId::new(1044),
                PermissionSet::from([Permission::ReadRelation(bag)]),
            ));
            assert!(
                nohistory
                    .snapshot()
                    .unwrap()
                    .query_at(historical, &queries[0])
                    .is_err()
            );
            assert!(
                current
                    .query_at(RevisionId::new(current.revision().raw() + 1), &queries[0])
                    .is_err()
            );
            assert!(
                reader(db, &[bag, set])
                    .execute(HostedRequest::History {
                        target: SnapshotTarget::Revision(historical.raw())
                    })
                    .is_err()
            );
            let history_host = HostedSession::new(db.session(Session::new(
                PrincipalId::new(1045),
                PermissionSet::from([
                    Permission::HistoricalRead,
                    Permission::HistoryRead,
                    Permission::ReadRelation(bag),
                ]),
            )));
            let HostedResponse::History {
                anchor_revision,
                entries,
            } = history_host
                .execute(HostedRequest::History {
                    target: SnapshotTarget::Revision(historical.raw()),
                })
                .unwrap()
            else {
                panic!("expected anchored history")
            };
            assert_eq!(anchor_revision, historical.raw());
            assert_eq!(entries.len(), 1);
            assert_eq!(entries[0].target_revision, historical.raw());
            assert!(
                entries[0]
                    .changes
                    .iter()
                    .any(|change| change.relation == bag.raw() && change.inserted.len() == 3)
            );
            let hosted = reader(db, &[bag, set]);
            let result = hosted
                .execute(HostedRequest::Query(QueryRequest {
                    target: SnapshotTarget::Revision(historical.raw()),
                    query: ProtocolQuery::Project {
                        input: Box::new(ProtocolQuery::FilterEq {
                            input: Box::new(ProtocolQuery::Scan {
                                relation: bag.raw(),
                            }),
                            column: 0,
                            value: ProtocolValue::Text("ALPHA".into()),
                            equivalence: eq.raw(),
                        }),
                        columns: vec![0],
                    },
                }))
                .unwrap();
            let HostedResponse::Query(result) = result else {
                panic!("query response")
            };
            assert_eq!(
                result.rows,
                vec![
                    vec![ProtocolValue::Text("Alpha".into())],
                    vec![ProtocolValue::Text("alpha".into())]
                ]
            );
        };
        check(&db);
        db.checkpoint_source_native466().unwrap();
        db.compact_obsolete_source_native938().unwrap();
        drop(db);
        for _ in 0..2 {
            let db = Database::builder(&p)
                .storage(storage)
                .encryption(encryption.clone())
                .open()
                .unwrap();
            check(&db);
        }
        let db = Database::builder(&p)
            .storage(storage)
            .encryption(encryption)
            .open()
            .unwrap();
        assert!(
            db.release_causal_history_source_native938()
                .unwrap()
                .is_some()
        );
        assert!(
            db.snapshot()
                .unwrap()
                .query_at(snapshots[0].0, &queries[0])
                .is_err()
        );
        drop(db);
        std::fs::remove_dir_all(root).unwrap();
    }
}

#[test]
fn cont1043_forget_migration_does_not_grant_retired_epoch_reads() {
    use cfmd_runtime::{
        Encryption, EncryptionKey, MigrationColumnRule, MigrationHistoryPolicy, MigrationModel,
        MigrationRelationRule, MigrationValueExpr, Query,
    };
    let old = RelationId::new(1043_101);
    let new = RelationId::new(1043_102);
    let eq = EquivalenceId::new(1043_103);
    let schema = |revision, relation| {
        Schema::builder()
            .revisions(revision, 1)
            .equivalence(eq, PrimitiveEquivalence::I64Exact)
            .relation(RelationSchema::bag(relation, [Type::i64()], [eq]))
            .build()
            .unwrap()
    };
    for (storage, encryption) in [
        (Storage::Directory, Encryption::None),
        (Storage::SingleFile, Encryption::None),
        (
            Storage::SingleFile,
            Encryption::aes256_gcm_siv(EncryptionKey::from_bytes([43; 32]).unwrap()),
        ),
    ] {
        let root = path();
        std::fs::create_dir(&root).unwrap();
        let p = root.join("db");
        let db = Database::builder(&p)
            .storage(storage)
            .encryption(encryption.clone())
            .schema(schema(1, old))
            .create()
            .unwrap();
        db.commit_exact_source_native466(
            TransactionId::new(1043_110),
            &db.source_epoch466().unwrap(),
            &[ExactRelationMutation {
                relation: old,
                inserted: vec![vec![Value::I64(1)], vec![Value::I64(2)]],
                removed: vec![],
            }],
        )
        .unwrap();
        let pre = db.snapshot().unwrap().revision();
        let program =
            MigrationModel::new(1043_111, schema(2, new)).relation(MigrationRelationRule::Rows {
                source: old,
                target: new,
                columns: vec![MigrationColumnRule {
                    source_columns: vec![0],
                    target_column: 0,
                    value: MigrationValueExpr::Column(0),
                }],
            });
        let prepared = db.prepare_migration(&program).unwrap();
        db.execute_migration(
            &prepared,
            TransactionId::new(1043_112),
            MigrationHistoryPolicy::Forget,
        )
        .unwrap();
        drop(prepared);
        let migrated = db.snapshot().unwrap().revision();
        db.commit_exact_source_native466(
            TransactionId::new(1043_113),
            &db.source_epoch466().unwrap(),
            &[ExactRelationMutation {
                relation: new,
                inserted: vec![vec![Value::I64(3)]],
                removed: vec![vec![Value::I64(1)]],
            }],
        )
        .unwrap();
        let check = |db: &Database| {
            let snapshot = db.snapshot().unwrap();
            assert!(snapshot.query_at(pre, &Query::scan(old)).is_err());
            assert_eq!(
                snapshot
                    .query_at(migrated, &Query::scan(new))
                    .unwrap()
                    .rows(),
                &[vec![Value::I64(1)], vec![Value::I64(2)]]
            );
            assert_eq!(
                snapshot.execute(&Query::scan(new)).unwrap().rows(),
                &[vec![Value::I64(2)], vec![Value::I64(3)]]
            );
        };
        check(&db);
        db.checkpoint_source_native466().unwrap();
        db.compact_obsolete_source_native938().unwrap();
        drop(db);
        for _ in 0..2 {
            let db = Database::builder(&p)
                .storage(storage)
                .encryption(encryption.clone())
                .open()
                .unwrap();
            check(&db);
        }
        if matches!(encryption, Encryption::None) == false {
            assert!(
                Database::builder(&p)
                    .storage(storage)
                    .encryption(Encryption::aes256_gcm_siv(
                        EncryptionKey::from_bytes([44; 32]).unwrap()
                    ))
                    .open()
                    .is_err()
            );
        }
        std::fs::remove_dir_all(root).unwrap();
    }
}
