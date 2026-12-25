use std::{
    error::Error as StdError,
    fmt, fs,
    sync::Arc,
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use cfmd_host::{
    AuthenticationContext, AuthenticationDecision, Authenticator, AuthorizationDecision,
    AuthorizationGrant, Authorizer, ChannelBinding, DatabaseHostingExt, HostErrorCode,
    HostedServer, ServerLimits,
};
use cfmd_protocol::{
    CommitRequest, HostedRequest, IdempotencyKey, OpenWatchRequest, ProtocolErrorCode,
    ProtocolQuery, ProtocolValue, RelationMutation, SemanticRevision, SnapshotTarget,
    wire::{
        ProtocolHello, WireLimits, WireResponse, decode_hello_ack_frame, decode_response_frame,
        encode_hello_frame, encode_request_frame,
    },
};
use cfmd_runtime::{
    EquivalenceId, Permission, PermissionSet, PrimitiveEquivalence, PrincipalId, RelationId,
    RelationSchema, Schema, Type, native::Database,
};

#[derive(Debug)]
struct ProviderError;

impl fmt::Display for ProviderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("provider failure")
    }
}

impl StdError for ProviderError {}

struct TokenAuthenticator;

impl Authenticator<&'static str> for TokenAuthenticator {
    type Error = ProviderError;

    fn authenticate(
        &self,
        context: AuthenticationContext<'_, &'static str>,
    ) -> std::result::Result<AuthenticationDecision, Self::Error> {
        Ok(if *context.evidence() == "secret" {
            AuthenticationDecision::Authenticated(PrincipalId::new(41))
        } else {
            AuthenticationDecision::Reject
        })
    }
}

#[derive(Clone)]
struct FixedAuthorizer {
    permissions: PermissionSet,
}

impl Authorizer for FixedAuthorizer {
    type Error = ProviderError;

    fn authorize(
        &self,
        principal: PrincipalId,
    ) -> std::result::Result<AuthorizationDecision, Self::Error> {
        Ok(if principal == PrincipalId::new(41) {
            AuthorizationDecision::Grant(AuthorizationGrant::new(self.permissions.clone()))
        } else {
            AuthorizationDecision::Reject
        })
    }
}

fn fixture() -> (std::path::PathBuf, Database, RelationId) {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock before epoch")
        .as_nanos();
    let directory = std::env::temp_dir().join(format!("cfmd-host-{nonce}-{}", std::process::id()));
    fs::create_dir_all(&directory).expect("fixture directory");
    let relation = RelationId::new(400);
    let equivalence = EquivalenceId::new(401);
    let schema = Schema::builder()
        .equivalence(equivalence, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(relation, [Type::i64()], [equivalence]))
        .build()
        .expect("schema");
    let database = Database::create(&directory, schema).expect("database");
    (directory, database, relation)
}

fn permissions() -> PermissionSet {
    PermissionSet::from([
        Permission::Read,
        Permission::HistoricalRead,
        Permission::HistoryRead,
        Permission::Watch,
        Permission::Write,
    ])
}

fn server(
    database: &Database,
    permissions: PermissionSet,
    limits: ServerLimits,
) -> HostedServer<&'static str, TokenAuthenticator, FixedAuthorizer> {
    database.host_with_limits(TokenAuthenticator, FixedAuthorizer { permissions }, limits)
}

fn negotiate(connection: &cfmd_host::HostedConnection, limits: WireLimits) {
    let hello = encode_hello_frame(1, ProtocolHello::current(), limits).expect("hello");
    let response = connection.handle_frame(&hello).expect("hello response");
    let (_, ack) = decode_hello_ack_frame(&response, limits).expect("hello ack");
    assert_eq!(ack.protocol_version, 2);
}

#[test]
fn authentication_and_authorization_are_host_owned() {
    let (directory, database, relation) = fixture();
    let server = server(
        &database,
        PermissionSet::from([Permission::Read]),
        ServerLimits::default(),
    );

    let denied = server
        .connect(&"wrong")
        .err()
        .expect("invalid evidence denied");
    assert_eq!(denied.code(), HostErrorCode::AccessDenied);
    assert_eq!(server.active_connections(), 0);

    let connection = server.connect(&"secret").expect("authenticated connection");
    assert_eq!(connection.principal(), PrincipalId::new(41));
    assert_eq!(
        connection.permissions().expect("permissions"),
        PermissionSet::from([Permission::Read])
    );
    let wire_limits = server.limits().wire;
    negotiate(&connection, wire_limits);

    let commit = HostedRequest::Commit(CommitRequest {
        base_revision: 1,
        formation_semantic_revision: SemanticRevision::new(1, 1),
        idempotency_key: IdempotencyKey::new(900),
        mutations: vec![RelationMutation {
            relation: relation.raw(),
            inserted: vec![vec![ProtocolValue::I64(1)]],
            removed: vec![],
        }],
    });
    let request = encode_request_frame(7, &commit, wire_limits).expect("commit frame");
    let response = connection.handle_frame(&request).expect("wire response");
    let (_, response) = decode_response_frame(&response, wire_limits).expect("decode response");
    let WireResponse::Error { code, .. } = response else {
        panic!("read-only principal must not commit")
    };
    assert_eq!(code, ProtocolErrorCode::PermissionDenied);

    connection.close();
    assert_eq!(server.active_connections(), 0);
    drop(connection);
    drop(server);
    drop(directory);
}

#[test]
fn connection_admission_is_bounded_and_close_releases_capacity() {
    let (directory, database, _) = fixture();
    let limits = ServerLimits {
        max_connections: 1,
        ..ServerLimits::default()
    };
    let server = server(&database, permissions(), limits);
    let first = server.connect(&"secret").expect("first connection");
    assert_eq!(server.active_connections(), 1);

    let denied = server.connect(&"secret").err().expect("connection limit");
    assert_eq!(denied.code(), HostErrorCode::ConnectionLimit);
    first.close();
    assert_eq!(server.active_connections(), 0);

    let replacement = server.connect(&"secret").expect("replacement connection");
    assert_eq!(server.active_connections(), 1);
    server.close();
    assert!(server.is_closed());
    assert!(replacement.is_closed());
    assert_eq!(server.active_connections(), 0);
    let denied = server
        .connect(&"secret")
        .err()
        .expect("closed host rejects");
    assert_eq!(denied.code(), HostErrorCode::Closed);

    drop(replacement);
    drop(directory);
}

#[test]
fn disconnect_cancels_blocked_watch_and_in_flight_work_is_bounded() {
    let (directory, database, relation) = fixture();
    let limits = ServerLimits {
        max_in_flight_requests_per_connection: 1,
        ..ServerLimits::default()
    };
    let server = server(&database, permissions(), limits);
    let connection = server.connect(&"secret").expect("connection");
    let wire_limits = server.limits().wire;
    negotiate(&connection, wire_limits);

    let open = HostedRequest::OpenWatch(OpenWatchRequest {
        target: SnapshotTarget::Head,
        query: ProtocolQuery::Scan {
            relation: relation.raw(),
        },
    });
    let frame = encode_request_frame(2, &open, wire_limits).expect("open watch frame");
    let response = connection
        .handle_frame(&frame)
        .expect("open watch response");
    let (_, response) = decode_response_frame(&response, wire_limits).expect("decode watch open");
    let WireResponse::Success(cfmd_protocol::HostedResponse::WatchOpened(opened)) = response else {
        panic!("watch opened response")
    };

    let next = HostedRequest::NextWatch {
        subscription: opened.subscription,
    };
    let next_frame = encode_request_frame(3, &next, wire_limits).expect("next watch frame");
    let blocked_connection = Arc::clone(&connection);
    let waiter = thread::spawn(move || blocked_connection.handle_frame(&next_frame));

    for _ in 0..10_000 {
        if connection.in_flight_requests() == 1 {
            break;
        }
        thread::yield_now();
    }
    assert_eq!(connection.in_flight_requests(), 1);

    let status = HostedRequest::WatchStatus {
        subscription: opened.subscription,
    };
    let status_frame = encode_request_frame(4, &status, wire_limits).expect("status frame");
    let error = connection
        .handle_frame(&status_frame)
        .expect_err("second in-flight request must be bounded");
    assert_eq!(error.code(), ProtocolErrorCode::ResourceLimit);

    assert_eq!(server.active_requests1023(), 1);
    server.close();
    let response = waiter
        .join()
        .expect("waiter thread")
        .expect("watch error frame");
    let (_, response) =
        decode_response_frame(&response, wire_limits).expect("decode close response");
    let WireResponse::Error { code, .. } = response else {
        panic!("blocked watch must end with error")
    };
    assert!(matches!(
        code,
        ProtocolErrorCode::WatchClosed | ProtocolErrorCode::SessionClosed
    ));
    assert_eq!(server.active_connections(), 0);
    assert!(server.is_cutover_quiescent1023());
    assert!(connection.handle_frame(&status_frame).is_err());

    thread::sleep(Duration::from_millis(1));
    drop(connection);
    drop(server);
    drop(directory);
}

#[test]
fn transport_metadata_never_grants_identity_or_permissions() {
    let (directory, database, _) = fixture();
    let server = server(&database, permissions(), ServerLimits::default());

    // A transport may decide what evidence type it can supply, but only the
    // configured authenticator maps that evidence to a PrincipalId and only
    // the authorizer maps the principal to permissions.
    let denied = server
        .connect(&"127.0.0.1")
        .err()
        .expect("localhost is not trusted");
    assert_eq!(denied.code(), HostErrorCode::AccessDenied);
    assert_eq!(server.active_connections(), 0);

    drop(server);
    drop(directory);
}

#[derive(Clone)]
struct MutableAuthorizer {
    grant: Arc<std::sync::Mutex<AuthorizationGrant>>,
}

impl Authorizer for MutableAuthorizer {
    type Error = ProviderError;

    fn authorize(
        &self,
        principal: PrincipalId,
    ) -> std::result::Result<AuthorizationDecision, Self::Error> {
        if principal != PrincipalId::new(41) {
            return Ok(AuthorizationDecision::Reject);
        }
        Ok(AuthorizationDecision::Grant(
            self.grant.lock().expect("grant lock").clone(),
        ))
    }
}

struct BoundTokenAuthenticator;

impl Authenticator<&'static str> for BoundTokenAuthenticator {
    type Error = ProviderError;

    fn authenticate(
        &self,
        context: AuthenticationContext<'_, &'static str>,
    ) -> std::result::Result<AuthenticationDecision, Self::Error> {
        let expected = ChannelBinding::bound([7; 32]);
        Ok(
            if *context.evidence() == "secret" && context.channel_binding() == expected {
                AuthenticationDecision::Authenticated(PrincipalId::new(41))
            } else {
                AuthenticationDecision::Reject
            },
        )
    }
}

#[test]
fn channel_binding_is_explicit_and_authenticator_owned() {
    let (directory, database, _) = fixture();
    let server = database.host(
        BoundTokenAuthenticator,
        FixedAuthorizer {
            permissions: permissions(),
        },
    );

    let denied = server
        .connect(&"secret")
        .err()
        .expect("unbound evidence rejected");
    assert_eq!(denied.code(), HostErrorCode::AccessDenied);

    let connection = server
        .connect_bound(&"secret", [7; 32])
        .expect("bound authentication");
    assert_eq!(connection.channel_binding(), ChannelBinding::bound([7; 32]));
    connection.close();
    drop(connection);
    drop(server);
    drop(directory);
}

#[test]
fn authorization_refresh_revokes_watch_when_exact_read_footprint_disappears() {
    let (directory, database, relation) = fixture();
    let grant = Arc::new(std::sync::Mutex::new(
        AuthorizationGrant::new(permissions()),
    ));
    let authorizer = MutableAuthorizer {
        grant: Arc::clone(&grant),
    };
    let server = HostedServer::new(database, TokenAuthenticator, authorizer);
    let connection = server.connect(&"secret").expect("connection");
    let wire_limits = server.limits().wire;
    negotiate(&connection, wire_limits);

    let open = HostedRequest::OpenWatch(OpenWatchRequest {
        target: SnapshotTarget::Head,
        query: ProtocolQuery::Scan {
            relation: relation.raw(),
        },
    });
    let frame = encode_request_frame(50, &open, wire_limits).expect("open watch frame");
    let response = connection
        .handle_frame(&frame)
        .expect("open watch response");
    let (_, response) = decode_response_frame(&response, wire_limits).expect("decode open");
    let WireResponse::Success(cfmd_protocol::HostedResponse::WatchOpened(opened)) = response else {
        panic!("watch opened response")
    };

    let next = HostedRequest::NextWatch {
        subscription: opened.subscription,
    };
    let next_frame = encode_request_frame(51, &next, wire_limits).expect("next frame");
    let blocked = Arc::clone(&connection);
    let waiter = thread::spawn(move || blocked.handle_frame(&next_frame));
    for _ in 0..10_000 {
        if connection.in_flight_requests() == 1 {
            break;
        }
        thread::yield_now();
    }
    assert_eq!(connection.in_flight_requests(), 1);

    *grant.lock().expect("grant lock") = AuthorizationGrant::new(PermissionSet::from([
        Permission::Watch,
        Permission::HistoryRead,
    ]));
    server
        .refresh_authorization(&connection)
        .expect("refresh authorization");
    assert!(
        connection
            .permissions()
            .expect("permissions")
            .contains(Permission::Watch)
    );
    assert!(!connection.is_closed());

    let response = waiter
        .join()
        .expect("waiter")
        .expect("watch close response");
    let (_, response) = decode_response_frame(&response, wire_limits).expect("decode watch close");
    let WireResponse::Error { code, .. } = response else {
        panic!("watch must terminate after exact read-footprint revocation")
    };
    assert_eq!(code, ProtocolErrorCode::PermissionDenied);

    connection.close();
    drop(connection);
    drop(server);
    drop(directory);
}

#[test]
fn expiring_grant_can_be_scheduled_without_polling_and_wakes_waiters() {
    let (directory, database, relation) = fixture();
    let deadline = SystemTime::now() + Duration::from_secs(3_600);
    let grant = Arc::new(std::sync::Mutex::new(AuthorizationGrant::expiring(
        permissions(),
        deadline,
    )));
    let server = HostedServer::new(database, TokenAuthenticator, MutableAuthorizer { grant });
    let connection = server.connect(&"secret").expect("connection");
    assert_eq!(server.next_expiration(), Some(deadline));
    let wire_limits = server.limits().wire;
    negotiate(&connection, wire_limits);

    let open = HostedRequest::OpenWatch(OpenWatchRequest {
        target: SnapshotTarget::Head,
        query: ProtocolQuery::Scan {
            relation: relation.raw(),
        },
    });
    let frame = encode_request_frame(60, &open, wire_limits).expect("open frame");
    let response = connection.handle_frame(&frame).expect("open response");
    let (_, response) = decode_response_frame(&response, wire_limits).expect("decode open");
    let WireResponse::Success(cfmd_protocol::HostedResponse::WatchOpened(opened)) = response else {
        panic!("watch opened response")
    };
    let next = HostedRequest::NextWatch {
        subscription: opened.subscription,
    };
    let next_frame = encode_request_frame(61, &next, wire_limits).expect("next frame");
    let blocked = Arc::clone(&connection);
    let waiter = thread::spawn(move || blocked.handle_frame(&next_frame));
    for _ in 0..10_000 {
        if connection.in_flight_requests() == 1 {
            break;
        }
        thread::yield_now();
    }
    assert_eq!(connection.in_flight_requests(), 1);

    assert_eq!(server.expire_due(deadline), 1);
    assert!(connection.is_closed());
    let response = waiter
        .join()
        .expect("waiter")
        .expect("expiry response frame");
    let (_, response) = decode_response_frame(&response, wire_limits).expect("decode expiry");
    let WireResponse::Error { code, .. } = response else {
        panic!("expired watch must end with error")
    };
    assert!(matches!(
        code,
        ProtocolErrorCode::WatchClosed | ProtocolErrorCode::SessionClosed
    ));
    assert_eq!(server.active_connections(), 0);

    drop(connection);
    drop(server);
    drop(directory);
}

#[test]
fn graceful_drain_rejects_new_connections_but_preserves_existing_work() {
    let (directory, database, _) = fixture();
    let server = server(&database, permissions(), ServerLimits::default());
    let connection = server.connect(&"secret").expect("connection");
    let wire_limits = server.limits().wire;
    negotiate(&connection, wire_limits);

    server.drain();
    assert!(server.is_draining());
    assert!(!server.is_drained());
    let denied = server
        .connect(&"secret")
        .err()
        .expect("draining host rejects new connection");
    assert_eq!(denied.code(), HostErrorCode::Draining);

    let request = encode_request_frame(70, &HostedRequest::CurrentRevision, wire_limits)
        .expect("current revision frame");
    let response = connection
        .handle_frame(&request)
        .expect("existing connection remains usable");
    let (_, response) = decode_response_frame(&response, wire_limits).expect("decode response");
    assert!(matches!(
        response,
        WireResponse::Success(cfmd_protocol::HostedResponse::CurrentRevision { .. })
    ));

    connection.close();
    assert!(server.is_drained());
    server.close();
    assert!(server.is_closed());

    drop(connection);
    drop(server);
    drop(directory);
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "child of dedicated UID Plan transport fixture"]
fn cont1023_host_child() {
    use kernel_durability as kd;
    fn fixture_hex<const N: usize>(name: &str) -> [u8; N] {
        let encoded = std::env::var(name).unwrap();
        assert_eq!(encoded.len(), N * 2);
        std::array::from_fn(|i| u8::from_str_radix(&encoded[2 * i..2 * i + 2], 16).unwrap())
    }
    let connect_to = |address| {
        kd::TcpExternalFreshnessAuthority::new(
            address,
            Duration::from_secs(3),
            Duration::from_secs(3),
        )
    };
    let root = std::path::PathBuf::from(std::env::var_os("C1022_ROOT").unwrap());
    let mut keys = std::fs::read(root.join("keys")).unwrap();
    assert_eq!(keys.len(), 96);
    let reader = ed25519_dalek::SigningKey::from_bytes(keys[0..32].try_into().unwrap());
    let receiver = ed25519_dalek::SigningKey::from_bytes(keys[32..64].try_into().unwrap());
    let custodian = ed25519_dalek::SigningKey::from_bytes(keys[64..96].try_into().unwrap());
    keys.fill(0);
    let frame =
        kd::decode_signed_replication_transport_frame(&std::fs::read(root.join("frame")).unwrap())
            .unwrap();
    let origin = fixture_hex::<32>("C1022_ORIGIN");
    let installer = fixture_hex::<32>("C1022_INSTALLER");
    let cluster = kd::ReplicationClusterId(fixture_hex("C1022_CLUSTER"));
    let trust = kernel_auth::TrustRootSet::bootstrap(1, &[origin, installer]).unwrap();
    let policy = kd::ReplicationPeerAuthPolicy {
        cluster,
        trust_epoch: 1,
        peer_keys: [
            (kd::ReplicaId::new(1), kernel_auth::key_id(&origin)),
            (kd::ReplicaId::new(2), kernel_auth::key_id(&installer)),
        ]
        .into_iter()
        .collect(),
    };
    let mut w1 = connect_to(std::env::var("C1022_W1").unwrap().parse().unwrap());
    let mut w2 = connect_to(std::env::var("C1022_W2").unwrap().parse().unwrap());
    let wkeys = [0x75, 0x76].map(|v| {
        ed25519_dalek::SigningKey::from_bytes(&[v; 32])
            .verifying_key()
            .to_bytes()
    });
    let wtrust1 = kernel_auth::TrustRootSet::bootstrap(7, &[wkeys[0]]).unwrap();
    let wtrust2 = kernel_auth::TrustRootSet::bootstrap(7, &[wkeys[1]]).unwrap();
    let enrollment = kd::ReceiverWitnessEnrollment980::new(
        cluster,
        &[
            kd::IndependentSourceWitness979 {
                external: &mut w1,
                trust: &wtrust1,
            },
            kd::IndependentSourceWitness979 {
                external: &mut w2,
                trust: &wtrust2,
            },
        ],
    )
    .unwrap();
    let generation_key = fixture_hex("C1022_GENERATION_KEY");
    let generation = kd::TcpWsfrGenerationAuthorityClient999::new(
        std::env::var("C1022_GENERATION").unwrap().parse().unwrap(),
        std::time::Duration::from_secs(3),
        generation_key,
    )
    .unwrap();
    let kd::ReplicationTransportPayload::PeerEvidence(signed) = &frame.frame.payload else {
        panic!("fixture requires SourceIssue")
    };
    let admin = kd::TransportTargetPins1019::for_local_target1021(
        kd::WsfrTargetEvidencePins1014 {
            source: kd::WsfrSource982::from_verified_original(&trust, &policy, signed, origin)
                .unwrap(),
            enrollment: enrollment.commitment(),
            principal: reader.verifying_key().to_bytes(),
            generation_authority: generation_key,
            witness_keys: wkeys.to_vec(),
        },
        &root.join("authority"),
        &root.join("target"),
    )
    .unwrap();
    let pins = kd::TransportLanePins1014 {
        cluster: cluster.0,
        epoch: 1,
        sender: 1,
        membership_epoch: 1,
        sender_key: origin,
        receiver_key: receiver.verifying_key().to_bytes(),
        custodian_key: custodian.verifying_key().to_bytes(),
        authority_key: fixture_hex("C1022_AUTH_KEY"),
        target_roster_commitment1019: fixture_hex("C1022_ROSTER"),
    };
    let c = kd::StrictTargetCustodian1020::new(
        kd::TcpTransportSequenceClient1014 {
            pins,
            address: std::env::var("C1022_SERIALIZER").unwrap().parse().unwrap(),
        },
        vec![admin],
        receiver,
        custodian,
        vec![reader],
    )
    .unwrap();
    let mut service = cfmd_runtime::native::StrictNativeCustodyService1022::open(
        root,
        c,
        vec![
            cfmd_runtime::native::StrictCustodyWitness1022 {
                external: w1,
                trust: wtrust1,
                signer: wkeys[0],
            },
            cfmd_runtime::native::StrictCustodyWitness1022 {
                external: w2,
                trust: wtrust2,
                signer: wkeys[1],
            },
        ],
        generation,
        trust,
        policy,
        frame,
        [0xA1; 32],
        std::env::var("C1022_PROVISION").unwrap() == "1",
    )
    .unwrap();

    service.resume_committed_serving1023().unwrap();
    let server = HostedServer::from_strict_custody1023(
        service,
        TokenAuthenticator,
        FixedAuthorizer {
            permissions: permissions(),
        },
        ServerLimits::default(),
    )
    .unwrap();
    let connection = server.connect(&"secret").unwrap();
    let limits = server.limits().wire;
    negotiate(&connection, limits);
    let send = |id, request| {
        let encoded = encode_request_frame(id, &request, limits).unwrap();
        let (_, response) =
            decode_response_frame(&connection.handle_frame(&encoded).unwrap(), limits).unwrap();
        match response {
            WireResponse::Success(value) => value,
            other => panic!("hosted response {other:?}"),
        }
    };
    let mode = std::env::var("C1023_SERVING_MODE").unwrap();
    let current = |id| match send(id, HostedRequest::CurrentRevision) {
        cfmd_protocol::HostedResponse::CurrentRevision { revision } => revision,
        other => panic!("{other:?}"),
    };
    let scan = |id| match send(
        id,
        HostedRequest::Query(cfmd_protocol::QueryRequest {
            target: SnapshotTarget::Head,
            query: ProtocolQuery::Scan { relation: 100 },
        }),
    ) {
        cfmd_protocol::HostedResponse::Query(response) => response,
        other => panic!("{other:?}"),
    };
    if mode == "cont1023-host-write.log" {
        assert_eq!(current(2), 909_003);
        let before = scan(3);
        assert!(before.rows.contains(&vec![ProtocolValue::I64(13)]));
        let result = send(
            4,
            HostedRequest::Commit(CommitRequest {
                base_revision: 909_003,
                formation_semantic_revision: SemanticRevision::new(1, 1),
                idempotency_key: IdempotencyKey::new(909_004),
                mutations: vec![RelationMutation {
                    relation: 100,
                    inserted: vec![vec![ProtocolValue::I64(17)]],
                    removed: vec![vec![ProtocolValue::I64(13)]],
                }],
            }),
        );
        assert!(
            matches!(
                result,
                cfmd_protocol::HostedResponse::Commit(cfmd_protocol::CommitResponse::Committed {
                    revision: 909_004
                })
            ),
            "{result:?}"
        );
    } else {
        assert_eq!(mode, "cont1023-host-reopen.log");
    }
    assert_eq!(current(5), 909_004);
    let after = scan(6);
    assert!(after.rows.contains(&vec![ProtocolValue::I64(17)]));
    assert!(!after.rows.contains(&vec![ProtocolValue::I64(13)]));
    server.close();
    assert!(connection.is_closed());
    assert!(server.is_cutover_quiescent1023());
    println!("CONT1023 hosted native serving PASS");
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "old hosted application child of managed receiver cutover fixture"]
fn cont1024_legacy_host_child() {
    use std::io::{Read, Write};
    let path = std::path::PathBuf::from(std::env::var_os("C1024_LEGACY").unwrap());
    let target = std::path::PathBuf::from(std::env::var_os("C1024_TARGET").unwrap());
    let mode = std::env::var("C1024_MODE").unwrap();
    if mode == "denied" {
        assert!(Database::open(&path).is_err());
        assert!(
            std::fs::OpenOptions::new()
                .write(true)
                .open(path.join(".cfmd-durability.lock"))
                .is_err()
        );
        assert!(std::fs::read_dir(&path).is_err());
        println!("CONT1024 old hosted Database::open and raw pathname write denied");
        return;
    }
    let database = Database::open(&path).unwrap();
    let server = HostedServer::new(
        database,
        TokenAuthenticator,
        FixedAuthorizer {
            permissions: permissions(),
        },
    );
    let connection = server.connect(&"secret").unwrap();
    let limits = server.limits().wire;
    negotiate(&connection, limits);
    let send = |id, request| {
        let encoded = encode_request_frame(id, &request, limits).unwrap();
        let (_, response) =
            decode_response_frame(&connection.handle_frame(&encoded).unwrap(), limits).unwrap();
        match response {
            WireResponse::Success(value) => value,
            other => panic!("old hosted response {other:?}"),
        }
    };
    assert!(matches!(
        send(2, HostedRequest::CurrentRevision),
        cfmd_protocol::HostedResponse::CurrentRevision { revision: 909_002 }
    ));
    if mode == "hold" {
        println!("CONT1024 legacy runtime owns writer lock");
        std::io::stdout().flush().unwrap();
        let mut b = [0];
        std::io::stdin().read_exact(&mut b).unwrap();
        assert_eq!(b, [b'X']);
        server.close();
        assert!(server.is_cutover_quiescent1023());
        assert!(connection.is_closed());
        drop(connection);
        drop(server);
        println!("CONT1024 old hosted shutdown drained and released runtime");
        return;
    }
    assert_eq!(mode, "copy");
    assert!(Database::open(&target).is_err());
    let result = send(
        3,
        HostedRequest::Commit(CommitRequest {
            base_revision: 909_002,
            formation_semantic_revision: SemanticRevision::new(1, 1),
            idempotency_key: IdempotencyKey::new(909_003),
            mutations: vec![RelationMutation {
                relation: 100,
                inserted: vec![vec![ProtocolValue::I64(23)]],
                removed: vec![vec![ProtocolValue::I64(11)]],
            }],
        }),
    );
    assert!(
        matches!(
            result,
            cfmd_protocol::HostedResponse::Commit(cfmd_protocol::CommitResponse::Committed {
                revision: 909_003
            })
        ),
        "{result:?}"
    );
    server.close();
    assert!(server.is_cutover_quiescent1023());
    println!("CONT1024 unrelated old copy wrote locally, canonical target denied");
}

#[test]
fn cont1042_hosted_formation_and_retry_are_bound_to_original_semantic_world() {
    let (directory, database, relation) = fixture();
    let server = server(&database, permissions(), ServerLimits::default());
    let connection = server.connect(&"secret").unwrap();
    let limits = server.limits().wire;
    negotiate(&connection, limits);
    let send = |id, request| {
        let encoded = encode_request_frame(id, &request, limits).unwrap();
        decode_response_frame(&connection.handle_frame(&encoded).unwrap(), limits)
            .unwrap()
            .1
    };
    let head = || match send(2, HostedRequest::CurrentRevision) {
        WireResponse::Success(cfmd_protocol::HostedResponse::CurrentRevision { revision }) => {
            revision
        }
        other => panic!("{other:?}"),
    };
    let base = head();
    let commit = |id, formation, schema, env, tx, value| {
        send(
            id,
            HostedRequest::Commit(CommitRequest {
                base_revision: formation,
                formation_semantic_revision: SemanticRevision::new(schema, env),
                idempotency_key: IdempotencyKey::new(tx),
                mutations: vec![RelationMutation {
                    relation: relation.raw(),
                    inserted: vec![vec![ProtocolValue::I64(value)]],
                    removed: vec![],
                }],
            }),
        )
    };
    assert!(matches!(
        commit(3, base, 2, 1, 1042_300, 7),
        WireResponse::Error { .. }
    ));
    assert!(matches!(
        commit(4, base, 1, 2, 1042_300, 7),
        WireResponse::Error { .. }
    ));
    assert_eq!(head(), base);
    assert!(matches!(
        commit(5, base, 1, 1, 1042_300, 7),
        WireResponse::Success(cfmd_protocol::HostedResponse::Commit(
            cfmd_protocol::CommitResponse::Committed { .. }
        ))
    ));
    assert_eq!(head(), base + 1);
    assert!(matches!(
        commit(6, base, 1, 1, 1042_300, 7),
        WireResponse::Success(cfmd_protocol::HostedResponse::Commit(
            cfmd_protocol::CommitResponse::AlreadyCommitted { .. }
        ))
    ));
    assert!(matches!(
        commit(7, base + 1, 1, 1, 1042_300, 7),
        WireResponse::Error { .. }
    ));
    assert!(matches!(
        commit(8, base, 1, 1, 1042_300, 9),
        WireResponse::Error { .. }
    ));
    assert!(matches!(
        commit(9, base + 2, 1, 1, 1042_301, 9),
        WireResponse::Error { .. }
    ));
    assert_eq!(head(), base + 1);
    // Stale disjoint intent publishes at HEAD but retains its original formation identity.
    assert!(matches!(
        commit(10, base, 1, 1, 1042_301, 9),
        WireResponse::Success(cfmd_protocol::HostedResponse::Commit(
            cfmd_protocol::CommitResponse::Committed { .. }
        ))
    ));
    assert!(matches!(
        commit(11, base, 1, 1, 1042_301, 9),
        WireResponse::Success(cfmd_protocol::HostedResponse::Commit(
            cfmd_protocol::CommitResponse::AlreadyCommitted { .. }
        ))
    ));
    assert!(matches!(
        commit(12, base + 1, 1, 1, 1042_301, 9),
        WireResponse::Error { .. }
    ));
    assert_eq!(head(), base + 2);
    let result = send(
        13,
        HostedRequest::Query(cfmd_protocol::QueryRequest {
            target: SnapshotTarget::Head,
            query: ProtocolQuery::Scan {
                relation: relation.raw(),
            },
        }),
    );
    let WireResponse::Success(cfmd_protocol::HostedResponse::Query(response)) = result else {
        panic!("{result:?}")
    };
    assert_eq!(
        response.rows,
        vec![vec![ProtocolValue::I64(7)], vec![ProtocolValue::I64(9)]]
    );
    drop(connection);
    server.close();
    drop(server);
    drop(database);
    fs::remove_dir_all(directory).unwrap();
}
