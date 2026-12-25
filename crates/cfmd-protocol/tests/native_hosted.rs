use std::{
    fs,
    time::{SystemTime, UNIX_EPOCH},
};

use cfmd_protocol::{
    CommitRequest, CommitResponse, HostedRequest, HostedResponse, HostedSession, IdempotencyKey,
    OpenWatchRequest, ProtocolErrorCode, ProtocolQuery, ProtocolValue, QueryRequest,
    RelationMutation, SemanticRevision, SnapshotTarget,
    wire::{CAP_COMMIT, CAP_HISTORY, CAP_QUERY, CAP_WATCH, SERVER_CAPABILITIES},
};
use cfmd_runtime::{
    EquivalenceId, Permission, PermissionSet, PrimitiveEquivalence, PrincipalId, RelationId,
    RelationSchema, Schema, Session, Type, native::Database,
};

fn source_path(label: &str) -> std::path::PathBuf {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!(
        "cfmd-native-hosted-{label}-{timestamp}-{}",
        std::process::id()
    ))
}

fn database(path: &std::path::Path) -> (Database, RelationId) {
    fs::create_dir_all(path).unwrap();
    let relation = RelationId::new(780_001);
    let equivalence = EquivalenceId::new(780_002);
    let schema = Schema::builder()
        .equivalence(equivalence, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(relation, [Type::i64()], [equivalence]))
        .build()
        .unwrap();
    (Database::create(path, schema).unwrap(), relation)
}

fn hosted(database: &Database, principal: u128, permissions: PermissionSet) -> HostedSession {
    HostedSession::new(database.session(Session::new(PrincipalId::new(principal), permissions)))
}

fn commit(relation: RelationId, base: u64, key: u128, value: i64) -> HostedRequest {
    HostedRequest::Commit(CommitRequest {
        base_revision: base,
        formation_semantic_revision: SemanticRevision::new(1, 1),
        idempotency_key: IdempotencyKey::new(key),
        mutations: vec![RelationMutation {
            relation: relation.raw(),
            inserted: vec![vec![ProtocolValue::I64(value)]],
            removed: vec![],
        }],
    })
}

#[test]
fn native_hosted_write_query_exact_retry_and_cold_open() {
    let path = source_path("retry");
    let (db, relation) = database(&path);
    let writer = hosted(
        &db,
        1,
        PermissionSet::from([Permission::WriteRelation(relation)]),
    );
    let reader = hosted(
        &db,
        2,
        PermissionSet::from([Permission::ReadRelation(relation)]),
    );

    assert_eq!(
        writer.execute(commit(relation, 1, 501, 17)).unwrap(),
        HostedResponse::Commit(CommitResponse::Committed { revision: 2 })
    );
    assert_eq!(
        writer.execute(commit(relation, 1, 501, 17)).unwrap(),
        HostedResponse::Commit(CommitResponse::AlreadyCommitted { revision: 2 })
    );
    assert_eq!(
        writer
            .execute(commit(relation, 1, 501, 18))
            .unwrap_err()
            .code(),
        ProtocolErrorCode::TransactionConflict
    );
    assert_eq!(
        writer
            .execute(commit(relation, 1, 502, 17))
            .unwrap_err()
            .code(),
        ProtocolErrorCode::TransactionConflict
    );
    assert_eq!(
        reader
            .execute(commit(relation, 2, 503, 20))
            .unwrap_err()
            .code(),
        ProtocolErrorCode::PermissionDenied
    );
    assert_eq!(
        reader
            .execute(HostedRequest::History {
                target: SnapshotTarget::Head,
            })
            .unwrap_err()
            .code(),
        ProtocolErrorCode::PermissionDenied
    );
    let history_without_read = hosted(&db, 9, PermissionSet::from([Permission::HistoryRead]));
    assert_eq!(
        history_without_read
            .execute(HostedRequest::History {
                target: SnapshotTarget::Head,
            })
            .unwrap_err()
            .code(),
        ProtocolErrorCode::PermissionDenied
    );
    drop(history_without_read);
    let query = HostedRequest::Query(QueryRequest {
        target: SnapshotTarget::Head,
        query: ProtocolQuery::Scan {
            relation: relation.raw(),
        },
    });
    let HostedResponse::Query(result) = reader.execute(query.clone()).unwrap() else {
        panic!("query")
    };
    assert_eq!(result.revision, 2);
    assert_eq!(result.rows, vec![vec![ProtocolValue::I64(17)]]);
    let historian = hosted(
        &db,
        7,
        PermissionSet::from([Permission::ReadRelation(relation), Permission::HistoryRead]),
    );
    let HostedResponse::History {
        anchor_revision,
        entries,
    } = historian
        .execute(HostedRequest::History {
            target: SnapshotTarget::Head,
        })
        .unwrap()
    else {
        panic!("native history")
    };
    assert_eq!(anchor_revision, 2);
    let effect = entries
        .iter()
        .find(|entry| entry.idempotency_key == IdempotencyKey::new(501))
        .expect("native journal must conserve original effect");
    assert_eq!((effect.source_revision, effect.target_revision), (1, 2));
    assert_eq!(effect.changes.len(), 1);
    assert_eq!(effect.changes[0].relation, relation.raw());
    assert_eq!(
        effect.changes[0].inserted,
        vec![vec![ProtocolValue::I64(17)]]
    );
    drop(historian);
    assert_eq!(
        reader
            .execute(HostedRequest::Query(QueryRequest {
                target: SnapshotTarget::ContractHead {
                    schema_revision: 999
                },
                query: ProtocolQuery::Scan {
                    relation: relation.raw()
                },
            }))
            .unwrap_err()
            .code(),
        ProtocolErrorCode::ContractNotRepresentable
    );
    drop(reader);
    drop(writer);
    drop(db);

    let db = Database::open(&path).unwrap();
    let writer = hosted(
        &db,
        3,
        PermissionSet::from([Permission::WriteRelation(relation)]),
    );
    let reader = hosted(
        &db,
        4,
        PermissionSet::from([Permission::ReadRelation(relation)]),
    );
    assert_eq!(
        writer.execute(commit(relation, 1, 501, 17)).unwrap(),
        HostedResponse::Commit(CommitResponse::AlreadyCommitted { revision: 2 })
    );
    assert_eq!(
        reader.execute(query).unwrap(),
        HostedResponse::Query(result)
    );
    let historian = hosted(
        &db,
        8,
        PermissionSet::from([Permission::ReadRelation(relation), Permission::HistoryRead]),
    );
    let HostedResponse::History {
        anchor_revision,
        entries,
    } = historian
        .execute(HostedRequest::History {
            target: SnapshotTarget::Head,
        })
        .unwrap()
    else {
        panic!("cold-open native history")
    };
    assert_eq!(anchor_revision, 2);
    assert!(entries.iter().any(|entry| {
        entry.idempotency_key == IdempotencyKey::new(501)
            && entry
                .changes
                .iter()
                .any(|change| change.inserted == vec![vec![ProtocolValue::I64(17)]])
    }));
    drop(historian);
    drop(reader);
    drop(writer);
    drop(db);
    fs::remove_dir_all(path).unwrap();
}

#[test]
fn native_capabilities_join_watch_and_read_only_history() {
    assert_eq!(SERVER_CAPABILITIES & CAP_HISTORY, CAP_HISTORY);
    assert_eq!(SERVER_CAPABILITIES & CAP_WATCH, CAP_WATCH);
    assert_eq!(
        SERVER_CAPABILITIES & (CAP_QUERY | CAP_COMMIT),
        CAP_QUERY | CAP_COMMIT
    );
    let path = source_path("disabled");
    let (db, relation) = database(&path);
    let hosted = hosted(
        &db,
        8,
        PermissionSet::from([
            Permission::Read,
            Permission::Write,
            Permission::Watch,
            Permission::HistoryRead,
        ]),
    );
    let HostedResponse::History {
        anchor_revision,
        entries,
    } = hosted
        .execute(HostedRequest::History {
            target: SnapshotTarget::Head,
        })
        .unwrap()
    else {
        panic!("native historical source journal")
    };
    assert_eq!(anchor_revision, 1);
    assert!(entries.is_empty());
    let opened = hosted
        .execute(HostedRequest::OpenWatch(OpenWatchRequest {
            target: SnapshotTarget::Head,
            query: ProtocolQuery::Scan {
                relation: relation.raw(),
            },
        }))
        .unwrap();
    let HostedResponse::WatchOpened(opened) = opened else {
        panic!("native watch")
    };
    assert_eq!(opened.initial.revision, 1);
    hosted
        .execute(HostedRequest::CloseWatch {
            subscription: opened.subscription,
        })
        .unwrap();
    let HostedResponse::WatchOpened(join) = hosted
        .execute(HostedRequest::OpenWatch(OpenWatchRequest {
            target: SnapshotTarget::Head,
            query: ProtocolQuery::JoinEq {
                left: Box::new(ProtocolQuery::Scan {
                    relation: relation.raw(),
                }),
                right: Box::new(ProtocolQuery::Scan {
                    relation: relation.raw(),
                }),
                left_column: 0,
                right_column: 0,
                equivalence: 780_002,
            },
        }))
        .unwrap()
    else {
        panic!("native join derivative must open")
    };
    assert_eq!(join.initial.revision, 1);
    hosted
        .execute(HostedRequest::CloseWatch {
            subscription: join.subscription,
        })
        .unwrap();
    assert_eq!(
        hosted
            .execute(HostedRequest::OpenWatch(OpenWatchRequest {
                target: SnapshotTarget::Revision(1),
                query: ProtocolQuery::Scan {
                    relation: relation.raw()
                },
            }))
            .unwrap_err()
            .code(),
        ProtocolErrorCode::ContractNotRepresentable,
    );
    drop(hosted);
    drop(db);
    fs::remove_dir_all(path).unwrap();
}
