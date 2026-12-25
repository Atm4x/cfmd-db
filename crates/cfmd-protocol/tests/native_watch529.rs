use cfmd_protocol::{
    CommitRequest, HostedRequest, HostedResponse, HostedSession, IdempotencyKey, OpenWatchRequest,
    ProtocolErrorCode, ProtocolQuery, ProtocolValue, RelationMutation, SemanticRevision,
    SnapshotTarget, WatchStatusDto,
};
use cfmd_runtime::{
    EquivalenceId, Permission, PermissionSet, PrimitiveEquivalence, PrincipalId, RelationId,
    RelationSchema, Schema, Session, Type, native::Database,
};
use std::{
    fs,
    time::{SystemTime, UNIX_EPOCH},
};

fn path(label: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "cfmd-cont929-{label}-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}
fn fixture(path: &std::path::Path) -> (Database, RelationId, EquivalenceId) {
    fs::create_dir_all(path).unwrap();
    let relation = RelationId::new(929_001);
    let text_equivalence = EquivalenceId::new(929_002);
    let int_equivalence = EquivalenceId::new(929_003);
    let schema = Schema::builder()
        .equivalence(
            text_equivalence,
            PrimitiveEquivalence::TextAsciiCaseInsensitive,
        )
        .equivalence(int_equivalence, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(
            relation,
            [Type::text(), Type::i64()],
            [text_equivalence, int_equivalence],
        ))
        .build()
        .unwrap();
    (
        Database::create(path, schema).unwrap(),
        relation,
        text_equivalence,
    )
}
fn hosted(db: &Database, permissions: &[Permission]) -> HostedSession {
    HostedSession::new(db.session(Session::new(
        PrincipalId::new(929),
        permissions.iter().copied().collect(),
    )))
}
fn commit(
    hosted: &HostedSession,
    relation: RelationId,
    base: u64,
    key: u128,
    inserted: Vec<Vec<ProtocolValue>>,
    removed: Vec<Vec<ProtocolValue>>,
) {
    let result = hosted
        .execute(HostedRequest::Commit(CommitRequest {
            base_revision: base,
            formation_semantic_revision: SemanticRevision::new(1, 1),
            idempotency_key: IdempotencyKey::new(key),
            mutations: vec![RelationMutation {
                relation: relation.raw(),
                inserted,
                removed,
            }],
        }))
        .unwrap();
    assert!(matches!(result, HostedResponse::Commit(_)));
}
fn row(text: &str, value: i64) -> Vec<ProtocolValue> {
    vec![ProtocolValue::Text(text.into()), ProtocolValue::I64(value)]
}

#[test]
fn native_watch_projects_equivalent_filter_over_source_certified_history() {
    let directory = path("projection");
    let (db, relation, equivalence) = fixture(&directory);
    let writer = hosted(&db, &[Permission::WriteRelation(relation)]);
    let reader = hosted(
        &db,
        &[Permission::ReadRelation(relation), Permission::Watch],
    );
    let query = ProtocolQuery::Project {
        input: Box::new(ProtocolQuery::FilterEq {
            input: Box::new(ProtocolQuery::Scan {
                relation: relation.raw(),
            }),
            column: 0,
            value: ProtocolValue::Text("alpha".into()),
            equivalence: equivalence.raw(),
        }),
        columns: vec![1],
    };
    let HostedResponse::WatchOpened(opened) = reader
        .execute(HostedRequest::OpenWatch(OpenWatchRequest {
            target: SnapshotTarget::Head,
            query,
        }))
        .unwrap()
    else {
        panic!("watch must open")
    };
    assert_eq!(opened.initial.revision, 1);
    assert!(opened.initial.rows.is_empty());
    let subscription = opened.subscription;
    commit(&writer, relation, 1, 9291, vec![row("BeTa", 5)], vec![]);
    commit(&writer, relation, 2, 9292, vec![row("ALPHA", 9)], vec![]);
    let HostedResponse::WatchEvent(event) = reader
        .execute(HostedRequest::NextWatch { subscription })
        .unwrap()
    else {
        panic!("delta")
    };
    assert_eq!((event.source_revision, event.target_revision), (1, 3));
    assert_eq!(event.inserted, vec![vec![ProtocolValue::I64(9)]]);
    assert!(event.removed.is_empty());
    commit(&writer, relation, 3, 9293, vec![], vec![row("ALPHA", 9)]);
    let HostedResponse::WatchEvent(event) = reader
        .execute(HostedRequest::NextWatch { subscription })
        .unwrap()
    else {
        panic!("remove delta")
    };
    assert_eq!((event.source_revision, event.target_revision), (3, 4));
    assert!(event.inserted.is_empty());
    assert_eq!(event.removed, vec![vec![ProtocolValue::I64(9)]]);
    assert_eq!(
        reader
            .execute(HostedRequest::WatchStatus { subscription })
            .unwrap(),
        HostedResponse::WatchStatus {
            subscription,
            status: WatchStatusDto::Current { revision: 4 }
        }
    );
    reader
        .execute(HostedRequest::CloseWatch { subscription })
        .unwrap();
    drop(reader);
    drop(writer);
    drop(db);
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn native_watch_denies_history_privilege_escalation_and_supports_projected_distinct() {
    let directory = path("authorization");
    let (db, relation, _equivalence) = fixture(&directory);
    let watch = hosted(
        &db,
        &[Permission::ReadRelation(relation), Permission::Watch],
    );
    assert_eq!(
        watch
            .execute(HostedRequest::History {
                target: SnapshotTarget::Head
            })
            .unwrap_err()
            .code(),
        ProtocolErrorCode::PermissionDenied
    );
    let HostedResponse::WatchOpened(opened) = watch
        .execute(HostedRequest::OpenWatch(OpenWatchRequest {
            target: SnapshotTarget::Head,
            query: ProtocolQuery::Distinct {
                input: Box::new(ProtocolQuery::Scan {
                    relation: relation.raw(),
                }),
                column_equivalences: vec![929_002, 929_003],
            },
        }))
        .unwrap()
    else {
        panic!("source-native distinct scan must open")
    };
    watch
        .execute(HostedRequest::CloseWatch {
            subscription: opened.subscription,
        })
        .unwrap();
    let HostedResponse::WatchOpened(projected) = watch
        .execute(HostedRequest::OpenWatch(OpenWatchRequest {
            target: SnapshotTarget::Head,
            query: ProtocolQuery::Distinct {
                input: Box::new(ProtocolQuery::Project {
                    input: Box::new(ProtocolQuery::Scan {
                        relation: relation.raw(),
                    }),
                    columns: vec![0, 1],
                }),
                column_equivalences: vec![929_002, 929_003],
            },
        }))
        .unwrap()
    else {
        panic!("certified projected distinct must open")
    };
    assert!(projected.initial.is_set);
    watch
        .execute(HostedRequest::CloseWatch {
            subscription: projected.subscription,
        })
        .unwrap();
    let scan = || ProtocolQuery::Scan {
        relation: relation.raw(),
    };
    let nested_join = ProtocolQuery::JoinEq {
        left: Box::new(ProtocolQuery::JoinEq {
            left: Box::new(scan()),
            right: Box::new(scan()),
            left_column: 0,
            right_column: 0,
            equivalence: 929_002,
        }),
        right: Box::new(scan()),
        left_column: 0,
        right_column: 0,
        equivalence: 929_002,
    };
    assert!(matches!(
        watch
            .execute(HostedRequest::Query(cfmd_protocol::QueryRequest {
                target: SnapshotTarget::Head,
                query: nested_join.clone(),
            }))
            .unwrap(),
        HostedResponse::Query(_)
    ));
    assert_eq!(
        watch
            .execute(HostedRequest::OpenWatch(OpenWatchRequest {
                target: SnapshotTarget::Head,
                query: nested_join,
            }))
            .unwrap_err()
            .code(),
        ProtocolErrorCode::WatchUnavailable
    );
    drop(watch);
    drop(db);
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn native_watch_revocation_cancels_blocked_waiter_without_full_owner() {
    use std::{
        sync::{Arc, Barrier},
        thread,
    };
    let directory = path("revocation");
    let (db, relation, _) = fixture(&directory);
    let session = Session::new(
        PrincipalId::new(930),
        PermissionSet::from([Permission::ReadRelation(relation), Permission::Watch]),
    );
    let hosted = HostedSession::new(db.session(session.clone()));
    let HostedResponse::WatchOpened(opened) = hosted
        .execute(HostedRequest::OpenWatch(OpenWatchRequest {
            target: SnapshotTarget::Head,
            query: ProtocolQuery::Scan {
                relation: relation.raw(),
            },
        }))
        .unwrap()
    else {
        panic!("watch")
    };
    let sub = opened.subscription;
    let barrier = Arc::new(Barrier::new(2));
    let clone = hosted.clone();
    let waiter_barrier = Arc::clone(&barrier);
    let waiter = thread::spawn(move || {
        waiter_barrier.wait();
        clone.execute(HostedRequest::NextWatch { subscription: sub })
    });
    barrier.wait();
    for _ in 0..20_000 {
        if hosted
            .execute(HostedRequest::WatchStatus { subscription: sub })
            .err()
            .is_some_and(|error| error.code() == ProtocolErrorCode::InvalidRequest)
        {
            break;
        }
        thread::yield_now();
    }
    session
        .refresh_permissions(PermissionSet::from([Permission::ReadRelation(relation)]))
        .unwrap();
    hosted.reauthorize_watches().unwrap();
    let error = waiter.join().unwrap().unwrap_err();
    assert!(matches!(
        error.code(),
        ProtocolErrorCode::WatchClosed | ProtocolErrorCode::PermissionDenied
    ));
    assert_eq!(
        hosted
            .execute(HostedRequest::WatchStatus { subscription: sub })
            .unwrap_err()
            .code(),
        ProtocolErrorCode::PermissionDenied
    );
    drop(hosted);
    drop(db);
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn native_watch_reopens_against_source_journal_without_history_read() {
    let directory = path("cold_open");
    let (db, relation, _) = fixture(&directory);
    let writer = hosted(&db, &[Permission::WriteRelation(relation)]);
    commit(&writer, relation, 1, 9301, vec![row("a", 1)], vec![]);
    drop(writer);
    drop(db);
    let reopened = Database::open(&directory).unwrap();
    let reader = hosted(
        &reopened,
        &[Permission::ReadRelation(relation), Permission::Watch],
    );
    let HostedResponse::WatchOpened(opened) = reader
        .execute(HostedRequest::OpenWatch(OpenWatchRequest {
            target: SnapshotTarget::Head,
            query: ProtocolQuery::Scan {
                relation: relation.raw(),
            },
        }))
        .unwrap()
    else {
        panic!("watch")
    };
    assert_eq!(opened.initial.revision, 2);
    assert_eq!(opened.initial.rows, vec![row("a", 1)]);
    let writer = hosted(&reopened, &[Permission::WriteRelation(relation)]);
    commit(&writer, relation, 2, 9302, vec![row("b", 2)], vec![]);
    let HostedResponse::WatchEvent(event) = reader
        .execute(HostedRequest::NextWatch {
            subscription: opened.subscription,
        })
        .unwrap()
    else {
        panic!("watch")
    };
    assert_eq!((event.source_revision, event.target_revision), (2, 3));
    assert_eq!(event.inserted, vec![row("b", 2)]);
    drop(reader);
    drop(writer);
    drop(reopened);
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn native_watch_receives_external_publication_without_polling() {
    use std::{
        sync::{Arc, Barrier},
        thread,
    };
    let directory = path("notification");
    let (db, relation, _) = fixture(&directory);
    let reader = hosted(
        &db,
        &[Permission::ReadRelation(relation), Permission::Watch],
    );
    let writer = hosted(&db, &[Permission::WriteRelation(relation)]);
    let HostedResponse::WatchOpened(opened) = reader
        .execute(HostedRequest::OpenWatch(OpenWatchRequest {
            target: SnapshotTarget::Head,
            query: ProtocolQuery::Scan {
                relation: relation.raw(),
            },
        }))
        .unwrap()
    else {
        panic!("watch")
    };
    let subscription = opened.subscription;
    let barrier = Arc::new(Barrier::new(2));
    let waiter_barrier = Arc::clone(&barrier);
    let clone = reader.clone();
    let worker = thread::spawn(move || {
        waiter_barrier.wait();
        clone.execute(HostedRequest::NextWatch { subscription })
    });
    barrier.wait();
    commit(&writer, relation, 1, 9310, vec![row("wake", 3)], vec![]);
    let HostedResponse::WatchEvent(event) = worker.join().unwrap().unwrap() else {
        panic!("woken")
    };
    assert_eq!((event.source_revision, event.target_revision), (1, 2));
    assert_eq!(event.inserted, vec![row("wake", 3)]);
    drop(reader);
    drop(writer);
    drop(db);
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn native_set_watch_coalesces_gamma_equivalent_insert_and_remove_across_revisions() {
    let directory = path("set-gamma-coalescence");
    fs::create_dir_all(&directory).unwrap();
    let relation = RelationId::new(929_701);
    let equivalence = EquivalenceId::new(929_702);
    let schema = Schema::builder()
        .equivalence(equivalence, PrimitiveEquivalence::TextAsciiCaseInsensitive)
        .relation(RelationSchema::set(relation, [Type::text()], [equivalence]))
        .build()
        .unwrap();
    let db = Database::create(&directory, schema).unwrap();
    let writer = hosted(&db, &[Permission::WriteRelation(relation)]);
    let watch = hosted(
        &db,
        &[Permission::ReadRelation(relation), Permission::Watch],
    );
    let HostedResponse::WatchOpened(opened) = watch
        .execute(HostedRequest::OpenWatch(OpenWatchRequest {
            target: SnapshotTarget::Head,
            query: ProtocolQuery::Scan {
                relation: relation.raw(),
            },
        }))
        .unwrap()
    else {
        panic!("watch must open");
    };
    assert!(opened.initial.rows.is_empty());
    commit(
        &writer,
        relation,
        1,
        929_703,
        vec![vec![ProtocolValue::Text("Alpha".into())]],
        vec![],
    );
    commit(
        &writer,
        relation,
        2,
        929_704,
        vec![vec![ProtocolValue::Text("Beta".into())]],
        vec![vec![ProtocolValue::Text("aLpHa".into())]],
    );
    let HostedResponse::WatchEvent(delta) = watch
        .execute(HostedRequest::NextWatch {
            subscription: opened.subscription,
        })
        .unwrap()
    else {
        panic!("expected set delta");
    };
    assert_eq!((delta.source_revision, delta.target_revision), (1, 3));
    assert!(delta.removed.is_empty());
    assert_eq!(
        delta.inserted,
        vec![vec![ProtocolValue::Text("Beta".into())]]
    );
    assert_eq!(
        watch
            .execute(HostedRequest::WatchStatus {
                subscription: opened.subscription,
            })
            .unwrap(),
        HostedResponse::WatchStatus {
            subscription: opened.subscription,
            status: WatchStatusDto::Current { revision: 3 },
        }
    );
    drop(watch);
    drop(writer);
    drop(db);
    fs::remove_dir_all(directory).unwrap();
}
