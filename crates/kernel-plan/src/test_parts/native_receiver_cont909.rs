fn cont909_native_signed_input(
    origin: &std::path::Path,
    verifying: [u8; 32],
    installer_verifying: [u8; 32],
    signature: [u8; 64],
) -> (
    kernel_auth::TrustRootSet,
    kernel_durability::ReplicationPeerAuthPolicy,
    kernel_durability::SignedReplicationPeerEvidence,
) {
    let trust = kernel_auth::TrustRootSet::bootstrap(1, &[verifying, installer_verifying]).unwrap();
    let signer = kernel_auth::key_id(&verifying);
    let installer = kernel_auth::key_id(&installer_verifying);
    let policy = kernel_durability::ReplicationPeerAuthPolicy {
        cluster: kernel_durability::ReplicationClusterId([0x99; 32]),
        trust_epoch: 1,
        peer_keys: [
            (kernel_durability::ReplicaId::new(1), signer),
            (kernel_durability::ReplicaId::new(2), installer),
        ]
        .into_iter()
        .collect(),
    };
    let (store, _) = kernel_durability::DurableRevisionStore::open(origin).unwrap();
    let root = store
        .replication_original_generation_issue833()
        .unwrap()
        .unwrap();
    let material = store
        .replication_published_source_material830()
        .unwrap()
        .unwrap();
    let issued = kernel_durability::ReplicationSourceIssue834 {
        origin: kernel_durability::ReplicaId::new(1),
        branch: kernel_durability::ReplicationBranchId::new(909),
        membership_epoch: 1,
        source_generation: root.generation,
        checkpoint_revision: root.checkpoint_revision,
        manifest_root: root.immutable_root,
        semantic_digest: material.semantic_digest,
        physical_digest: material.physical_digest,
        retained_suffix_digest: material.retained_suffix_digest,
    };
    let evidence = kernel_durability::ReplicationPeerEvidence::SourceIssue(issued);
    let signed = kernel_durability::SignedReplicationPeerEvidence {
        trust_epoch: policy.trust_epoch,
        signer,
        evidence,
        signature,
    };
    (trust, policy, signed)
}

fn cont971_recorded_reader_grant(
    origin: &std::path::Path,
    source: kernel_durability::ReplicationSourceIssue834,
    reader_signer: kernel_auth::KeyId,
    signature: [u8; 64],
) -> kernel_durability::SignedReplicationPeerEvidence {
    let (store, _) = kernel_durability::DurableRevisionStore::open(origin).unwrap();
    let (roster, _) = store.original_source_owner_roster969(&source).unwrap();
    kernel_durability::SignedReplicationPeerEvidence {
        trust_epoch: 1,
        signer: reader_signer,
        evidence: kernel_durability::ReplicationPeerEvidence::ReaderCapability970(
            kernel_durability::ReplicationReaderCapability970 {
                reader: kernel_durability::ReplicaId::new(2),
                source,
                birth_commitment: roster.birth_commitment,
                capability_id: kernel_auth::Sha256Digest([0x71; 32]),
            },
        ),
        signature,
    }
}

fn cont909_hex_bytes<const N: usize>(name: &str) -> [u8; N] {
    let source = std::env::var(name).unwrap();
    assert_eq!(source.len(), N * 2);
    std::array::from_fn(|i| u8::from_str_radix(&source[i * 2..i * 2 + 2], 16).unwrap())
}

fn cont909_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}


struct Cont1003NativeCohort {
    primary: Cont975ExternalFence,
    secondary: Cont975ExternalFence,
    generation_client: kernel_durability::TcpWsfrGenerationAuthorityClient999,
    generation_stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    generation_worker: Option<std::thread::JoinHandle<()>>,
    generation_address: std::net::SocketAddr,
    generation_directory: std::path::PathBuf,
}

impl Cont1003NativeCohort {
    fn new(source_trust: &kernel_auth::TrustRootSet,
        policy: &kernel_durability::ReplicationPeerAuthPolicy,
        signed: &kernel_durability::SignedReplicationPeerEvidence,
        issuer: &ed25519_dalek::SigningKey,
    ) -> Self {
        let first_listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let second_listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let mut first_client = Cont975ExternalFence::connect_to(first_listener.local_addr().unwrap());
        let mut second_client = Cont975ExternalFence::connect_to(second_listener.local_addr().unwrap());
        let first_trust = Cont975ExternalFence::anchor_trust();
        let second_trust = Cont975ExternalFence::trust_for_seed(0x76);
        let enrollment = kernel_durability::ReceiverWitnessEnrollment980::new(
            policy.cluster, &[
                kernel_durability::IndependentSourceWitness979 { external: &mut first_client, trust: &first_trust },
                kernel_durability::IndependentSourceWitness979 { external: &mut second_client, trust: &second_trust },
            ],
        ).unwrap();
        let signer = ed25519_dalek::SigningKey::from_bytes(&[0xA9;32]);
        let authority_key = signer.verifying_key().to_bytes();
        let generation_directory = durable_test_dir("cont1003-native-generation-authority");
        let server = kernel_durability::TcpWsfrGenerationAuthority999::from_listener_provisioned1000(
            std::net::TcpListener::bind("127.0.0.1:0").unwrap(), &generation_directory,
            signer, vec![(enrollment.commitment(), vec![
                ed25519_dalek::SigningKey::from_bytes(&[0x75;32]).verifying_key().to_bytes(),
                ed25519_dalek::SigningKey::from_bytes(&[0x76;32]).verifying_key().to_bytes(),
            ])],
        ).unwrap();
        let generation_address = server.local_addr().unwrap();
        let generation_stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let stopped = std::sync::Arc::clone(&generation_stop);
        let generation_worker = std::thread::spawn(move || {
            while !stopped.load(std::sync::atomic::Ordering::Acquire) {
                if let Err(error) = server.serve_one() {
                    eprintln!("CONT1003 generation authority rejected request: {error:?}");
                }
            }
        });
        let generation_client = kernel_durability::TcpWsfrGenerationAuthorityClient999::new(
            generation_address, std::time::Duration::from_secs(3), authority_key,
        ).unwrap();
        let primary = Cont975ExternalFence::new_with_listener_and_generation1002(
            &durable_test_dir("cont975-external-source-floor"), source_trust, policy, signed,
            issuer, 0x75, first_listener, Some((enrollment.commitment(), authority_key)),
        );
        let secondary = Cont975ExternalFence::new_with_listener_and_generation1002(
            &durable_test_dir("cont981-second-external-sigkill-witness"), source_trust, policy,
            signed, issuer, 0x76, second_listener, Some((enrollment.commitment(), authority_key)),
        );
        Self { primary, secondary, generation_client, generation_stop,
            generation_worker: Some(generation_worker), generation_address, generation_directory }
    }
}

impl Drop for Cont1003NativeCohort {
    fn drop(&mut self) {
        self.generation_stop.store(true, std::sync::atomic::Ordering::Release);
        let _ = std::net::TcpStream::connect(self.generation_address);
        if let Some(worker) = self.generation_worker.take() { let _ = worker.join(); }
        let _ = std::fs::remove_dir_all(&self.generation_directory);
    }
}

fn cont1005_admission_slot(kind: &str) -> (std::path::PathBuf, [u8;32]) {
    let path = match std::env::var_os("CFMD_CONT1005_ADMISSION_SLOT") {
        Some(path) => {
            let path = std::path::PathBuf::from(path);
            match std::fs::create_dir(&path) {
                Ok(()) => {},
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {},
                Err(error) => panic!("cannot create admission slot: {error}"),
            }
            path
        },
        None => durable_test_dir(kind),
    };
    let path = std::fs::canonicalize(path).unwrap();
    std::fs::File::open(path.parent().unwrap()).unwrap().sync_all().unwrap();
    let mut material = b"CFMD/CONT1005/NATIVE-OWNER/".to_vec();
    material.extend_from_slice(kind.as_bytes());
    material.extend_from_slice(path.as_os_str().as_encoded_bytes());
    let grant = kernel_auth::sha256(&material).0;
    (path, grant)
}

fn cont1003_generation_from_environment() -> kernel_durability::TcpWsfrGenerationAuthorityClient999 {
    kernel_durability::TcpWsfrGenerationAuthorityClient999::new(
        std::env::var("CFMD_CONT1003_GENERATION_ADDR").unwrap().parse().unwrap(),
        std::time::Duration::from_secs(3),
        cont909_hex_bytes::<32>("CFMD_CONT1003_GENERATION_KEY"),
    ).unwrap()
}

fn cont984_wire_session(
    source_trust: &kernel_auth::TrustRootSet,
    policy: &kernel_durability::ReplicationPeerAuthPolicy,
    signed: &kernel_durability::SignedReplicationPeerEvidence,
    issuer_key: [u8; 32],
    first: &kernel_durability::TcpExternalFreshnessAuthority,
    second: &kernel_durability::TcpExternalFreshnessAuthority,
    generation: &kernel_durability::TcpWsfrGenerationAuthorityClient999,
) -> kernel_durability::WsfrReadSession983 {
    let (journal, grant_id) = cont1005_admission_slot("cont1005-wire-owner");
    let source = kernel_durability::WsfrSource982::from_verified_original(
        source_trust, policy, signed, issuer_key,
    ).unwrap();
    let first_trust = Cont975ExternalFence::anchor_trust();
    let second_trust = Cont975ExternalFence::trust_for_seed(0x76);
    let witnesses = [
        kernel_durability::WsfrWitness982 {
            external: first, trust: &first_trust,
            pinned_signer: ed25519_dalek::SigningKey::from_bytes(&[0x75;32]).verifying_key().to_bytes(),
        },
        kernel_durability::WsfrWitness982 {
            external: second, trust: &second_trust,
            pinned_signer: ed25519_dalek::SigningKey::from_bytes(&[0x76;32]).verifying_key().to_bytes(),
        },
    ];
    let mut first_client = first.clone();
    let mut second_client = second.clone();
    let enrollment = kernel_durability::ReceiverWitnessEnrollment980::new(
        policy.cluster, &[
            kernel_durability::IndependentSourceWitness979 { external: &mut first_client, trust: &first_trust },
            kernel_durability::IndependentSourceWitness979 { external: &mut second_client, trust: &second_trust },
        ],
    ).unwrap();
    let reader = ed25519_dalek::SigningKey::from_bytes(&[0x98;32]);
    let (session, _) = kernel_durability::WsfrReadSession983::register_journaled1005(
        &witnesses, &enrollment, source, grant_id, reader, &journal, generation,
    ).unwrap();
    session
}

fn cont985_source_session(
    source_trust: &kernel_auth::TrustRootSet,
    policy: &kernel_durability::ReplicationPeerAuthPolicy,
    signed: &kernel_durability::SignedReplicationPeerEvidence,
    issuer_signer: &ed25519_dalek::SigningKey,
    first: &kernel_durability::TcpExternalFreshnessAuthority,
    second: &kernel_durability::TcpExternalFreshnessAuthority,
    generation: &kernel_durability::TcpWsfrGenerationAuthorityClient999,
) -> kernel_durability::WsfrSourceExportSession985 {
    let (journal, grant_id) = cont1005_admission_slot("cont1005-source-export");
    let first_trust = Cont975ExternalFence::anchor_trust();
    let second_trust = Cont975ExternalFence::trust_for_seed(0x76);
    let witnesses = [
        kernel_durability::WsfrWitness982 {
            external: first, trust: &first_trust,
            pinned_signer: ed25519_dalek::SigningKey::from_bytes(&[0x75; 32]).verifying_key().to_bytes(),
        },
        kernel_durability::WsfrWitness982 {
            external: second, trust: &second_trust,
            pinned_signer: ed25519_dalek::SigningKey::from_bytes(&[0x76; 32]).verifying_key().to_bytes(),
        },
    ];
    let mut first_client = first.clone();
    let mut second_client = second.clone();
    let enrollment = kernel_durability::ReceiverWitnessEnrollment980::new(
        policy.cluster, &[
            kernel_durability::IndependentSourceWitness979 { external: &mut first_client, trust: &first_trust },
            kernel_durability::IndependentSourceWitness979 { external: &mut second_client, trust: &second_trust },
        ],
    ).unwrap();
    let (session, _) = kernel_durability::WsfrSourceExportSession985::register_journaled1005(
        &witnesses, &enrollment, source_trust, policy, signed, issuer_signer.clone(),
        grant_id, &journal, generation,
    ).unwrap();
    session
}

#[test]
fn cont909_native_plan_signed_crash_worker() {
    let Some(origin) = std::env::var_os("CFMD_CONT909_NATIVE_ORIGIN") else {
        return;
    };
    let receiver =
        std::path::PathBuf::from(std::env::var_os("CFMD_CONT909_NATIVE_RECEIVER").unwrap());
    let origin = std::path::PathBuf::from(origin);
    let verifying = cont909_hex_bytes::<32>("CFMD_CONT909_VERIFIER");
    let installer_verifying = cont909_hex_bytes::<32>("CFMD_CONT909_INSTALLER_VERIFIER");
    let signature = cont909_hex_bytes::<64>("CFMD_CONT909_SIGNATURE");
    let (trust, policy, signed) =
        cont909_native_signed_input(&origin, verifying, installer_verifying, signature);
    let kernel_durability::ReplicationPeerEvidence::SourceIssue(source) = signed.evidence else { unreachable!() };
    let reader_grant972 = cont971_recorded_reader_grant(&origin, source,
        kernel_auth::key_id(&installer_verifying),
        cont909_hex_bytes::<64>("CFMD_CONT971_READER_SIGNATURE"));
    let issuer_secret = cont909_hex_bytes::<32>("CFMD_CONT909_ISSUER_SECRET");
    let key = ed25519_dalek::SigningKey::from_bytes(&issuer_secret);
    let mut fence977 = Cont977ReceiverFence::new(&trust, &policy, &signed, &key);
    let result = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>
        ::receive_foreign_native_checkpoint901(&origin, &receiver, &trust, &policy, &signed, fence977.read(&reader_grant972));
    panic!("native crash worker survived SIGKILL: {result:?}");
}

#[test]
fn cont910_tcp_native_wire_origin_worker() {
    let Some(source_directory) = std::env::var_os("CFMD_CONT910_WIRE_ORIGIN") else {
        return;
    };
    let source_directory = std::path::PathBuf::from(source_directory);
    let verifier = cont909_hex_bytes::<32>("CFMD_CONT910_WIRE_VERIFIER");
    let installer = cont909_hex_bytes::<32>("CFMD_CONT910_WIRE_INSTALLER_VERIFIER");
    let signature = cont909_hex_bytes::<64>("CFMD_CONT910_WIRE_SIGNATURE");
    let (trust, policy, signed) = cont909_native_signed_input(
        &source_directory, verifier, installer, signature,
    );
    let kernel_durability::ReplicationPeerEvidence::SourceIssue(issue) = signed.evidence else {
        panic!("wire source worker requires issued source");
    };
    let mut stream = std::net::TcpStream::connect(
        std::env::var("CFMD_CONT910_WIRE_ENDPOINT").unwrap(),
    ).unwrap();
    let reader_grant = cont971_recorded_reader_grant(
        &source_directory, issue, kernel_auth::key_id(&installer),
        cont909_hex_bytes::<64>("CFMD_CONT971_READER_SIGNATURE"),
    );
    let issuer_signer = ed25519_dalek::SigningKey::from_bytes(
        &cont909_hex_bytes::<32>("CFMD_CONT910_ISSUER_SECRET"),
    );
    let first = Cont975ExternalFence::connect_to(
        std::env::var("CFMD_CONT975_EXTERNAL_ADDR").unwrap().parse().unwrap(),
    );
    let second = Cont975ExternalFence::connect_to(
        std::env::var("CFMD_CONT981_SECONDARY_ADDR").unwrap().parse().unwrap(),
    );
    let generation_client = cont1003_generation_from_environment();
    kernel_durability::DurableRevisionStore::write_foreign_checkpoint_wire910(
        &source_directory, &issue, &reader_grant,
        cont985_source_session(&trust, &policy, &signed, &issuer_signer, &first, &second, &generation_client),
        &mut stream,
    ).unwrap();
    stream.shutdown(std::net::Shutdown::Write).unwrap();
}


struct Cont965ObservedTcpRead {
    stream: std::net::TcpStream,
    first_byte: std::path::PathBuf,
    observed: bool,
}

impl std::io::Read for Cont965ObservedTcpRead {
    fn read(&mut self, data: &mut [u8]) -> std::io::Result<usize> {
        let amount = std::io::Read::read(&mut self.stream, data)?;
        if amount != 0 && !self.observed {
            use std::io::Write as _;
            let mut file = std::fs::File::create(&self.first_byte)?;
            file.write_all(b"read")?;
            file.sync_all()?;
            self.observed = true;
        }
        Ok(amount)
    }
}

#[test]
fn cont965_native_wire_receiver_sigkill_worker() {
    let Some(case_root) = std::env::var_os("CFMD_CONT965_CASE_ROOT") else {
        return;
    };
    use std::io::Write as _;
    let root = std::path::PathBuf::from(case_root);
    let issue_bytes = std::env::var("CFMD_CONT965_SOURCE_ISSUE").unwrap();
    let fields = issue_bytes.split('|').collect::<Vec<_>>();
    assert_eq!(fields.len(), 9);
    let number = |i: usize| fields[i].parse::<u64>().unwrap();
    let digest = |i: usize| kernel_auth::Sha256Digest(std::array::from_fn(|j| {
        u8::from_str_radix(&fields[i][j * 2..j * 2 + 2], 16).unwrap()
    }));
    let issue = kernel_durability::ReplicationSourceIssue834 {
        origin: kernel_durability::ReplicaId::new(number(0)),
        branch: kernel_durability::ReplicationBranchId::new(number(1) as u128),
        membership_epoch: number(2),
        source_generation: number(3),
        checkpoint_revision: RevisionId::new(number(4)),
        manifest_root: digest(5),
        semantic_digest: digest(6),
        physical_digest: digest(7),
        retained_suffix_digest: digest(8),
    };
    let verifier = cont909_hex_bytes::<32>("CFMD_CONT965_VERIFIER");
    let installer_verifier = cont909_hex_bytes::<32>("CFMD_CONT965_INSTALLER_VERIFIER");
    let signature = cont909_hex_bytes::<64>("CFMD_CONT965_SIGNATURE");
    let trust = kernel_auth::TrustRootSet::bootstrap(1, &[verifier, installer_verifier]).unwrap();
    let policy = kernel_durability::ReplicationPeerAuthPolicy {
        cluster: kernel_durability::ReplicationClusterId([0x99; 32]),
        trust_epoch: 1,
        peer_keys: [
            (kernel_durability::ReplicaId::new(1), kernel_auth::key_id(&verifier)),
            (kernel_durability::ReplicaId::new(2), kernel_auth::key_id(&installer_verifier)),
        ].into_iter().collect(),
    };
    let signed = kernel_durability::SignedReplicationPeerEvidence {
        trust_epoch: 1,
        signer: kernel_auth::key_id(&verifier),
        evidence: kernel_durability::ReplicationPeerEvidence::SourceIssue(issue),
        signature,
    };
    let remote_addr: std::net::SocketAddr = std::env::var("CFMD_CONT975_EXTERNAL_ADDR")
        .unwrap().parse().unwrap();
    let mut external = Cont975ExternalFence::connect_to(remote_addr);
    let secondary_addr: std::net::SocketAddr = std::env::var("CFMD_CONT981_SECONDARY_ADDR")
        .unwrap().parse().unwrap();
    let mut secondary = Cont975ExternalFence::connect_to(secondary_addr);
    let anchor_trust = Cont975ExternalFence::anchor_trust();
    let secondary_trust = Cont975ExternalFence::trust_for_seed(0x76);
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let ready_staging = root.join("ready-pending");
    let mut ready = std::fs::File::create(&ready_staging).unwrap();
    write!(ready, "{}", listener.local_addr().unwrap()).unwrap();
    ready.sync_all().unwrap();
    drop(ready);
    std::fs::rename(ready_staging, root.join("ready")).unwrap();
    let (wire, _) = listener.accept().unwrap();
    wire.set_read_timeout(Some(std::time::Duration::from_secs(20))).unwrap();
    let mut observed = Cont965ObservedTcpRead {
        stream: wire, first_byte: root.join("first-byte"), observed: false,
    };
    let (_, registry, _, _, base) = scan_runtime_bundle(909_001, 909_001, &[7, 7, 9]);
    let authority_dir = root.join("authority");
    let full_authority = DurableRuntime::create(base, &authority_dir, &registry).unwrap();
    full_authority.checkpoint().unwrap();
    let authority = full_authority.into_rowless_authority().unwrap();
    authority.install_replication_membership562(
        kernel_durability::ReplicationMembershipChange {
            next: kernel_durability::ReplicationMembership {
                epoch: 1,
                members: [kernel_durability::ReplicaId::new(1),
                    kernel_durability::ReplicaId::new(2)].into_iter().collect(),
                quorum_size: 2,
            },
            acknowledged_by_previous: BTreeSet::new(),
        },
    ).unwrap();
    authority.install_replication_peer_auth_policy563(policy.clone(), &trust).unwrap();
    let registrar_external = external.clone();
    let registrar_secondary = secondary.clone();
    let generation_client = cont1003_generation_from_environment();
    let mut witnesses = [
        kernel_durability::IndependentSourceWitness979 { external: &mut external, trust: &anchor_trust },
        kernel_durability::IndependentSourceWitness979 { external: &mut secondary, trust: &secondary_trust },
    ];
    authority.durably_pin_receiver_witness_enrollment980(&witnesses, policy.cluster).unwrap();
    let recovered = authority.receive_foreign_native_checkpoint_wire_fenced980(
            cont984_wire_session(&trust, &policy, &signed, verifier, &registrar_external, &registrar_secondary, &generation_client), &mut observed, &root.join("receiver"), &trust, &policy, &signed,
            &mut witnesses,
        ).unwrap();
    assert_eq!(recovered.snapshot().unwrap().revision_id(), issue.checkpoint_revision);
    drop(recovered);
    let mut installed = std::fs::File::create(root.join("installed")).unwrap();
    installed.write_all(b"published").unwrap();
    installed.sync_all().unwrap();
    drop(installed);
    loop { std::thread::park(); }
}

#[test]
fn cont909_real_native_plan_claim_sigkill_restores_signed_gamma_bag() {
    use ed25519_dalek::Signer as _;
    use std::os::unix::process::ExitStatusExt;
    use std::process::{Command, Stdio};
    let (context, registry, relation, _layout, root) =
        scan_runtime_bundle(909_001, 909_001, &[7, 7, 9]);
    let source_dir = durable_test_dir("cont909-native-issued-source");
    let full = DurableRuntime::create(root, &source_dir, &registry).unwrap();
    full.checkpoint().unwrap();
    let source = full.into_rowless_authority().unwrap();
    let delta = scan_delta(relation, &[11], &[7], &context, &registry);
    source
        .commit_relation_data(
            ClientTransactionId::new(909_002),
            &[RevisionRelationMutation {
                relation,
                delta: &delta,
                object_field_writes: &[],
                authorization: kernel_durability::DurableRelationAuthorization::default(),
            }],
            RevisionId::new(909_002),
        )
        .unwrap();
    source.checkpoint_rowless458().unwrap();
    use std::io::Read as _;
    let mut origin_seed = [0_u8; 32];
    let mut installer_seed = [0_u8; 32];
    let mut random = std::fs::File::open("/dev/urandom").unwrap();
    random.read_exact(&mut origin_seed).unwrap();
    random.read_exact(&mut installer_seed).unwrap();
    let key = ed25519_dalek::SigningKey::from_bytes(&origin_seed);
    let installer_key = ed25519_dalek::SigningKey::from_bytes(&installer_seed);
    origin_seed.fill(0);
    installer_seed.fill(0);
    let installer_verifying = *installer_key.verifying_key().as_bytes();
    let signer = kernel_auth::key_id(key.verifying_key().as_bytes());
    let installer = kernel_auth::key_id(&installer_verifying);
    let trust = kernel_auth::TrustRootSet::bootstrap(
        1,
        &[*key.verifying_key().as_bytes(), installer_verifying],
    )
    .unwrap();
    let installer = kernel_auth::key_id(&installer_verifying);
    let policy = kernel_durability::ReplicationPeerAuthPolicy {
        cluster: kernel_durability::ReplicationClusterId([0x99; 32]),
        trust_epoch: 1,
        peer_keys: [
            (kernel_durability::ReplicaId::new(1), signer),
            (kernel_durability::ReplicaId::new(2), installer),
        ]
        .into_iter()
        .collect(),
    };
    source
        .install_replication_membership562(kernel_durability::ReplicationMembershipChange {
            next: kernel_durability::ReplicationMembership {
                epoch: 1,
                members: [
                    kernel_durability::ReplicaId::new(1),
                    kernel_durability::ReplicaId::new(2),
                ]
                .into_iter()
                .collect(),
                quorum_size: 2,
            },
            acknowledged_by_previous: BTreeSet::new(),
        })
        .unwrap();
    source
        .install_replication_peer_auth_policy563(policy.clone(), &trust)
        .unwrap();
    let native_issue = source
        .replication_issue_and_admit_native_source847(
            &trust,
            kernel_durability::ReplicaId::new(1),
            kernel_durability::ReplicationBranchId::new(909),
            |message| key.sign(message).to_bytes(),
        )
        .unwrap()
        .expect("genuine native Plan source issue required");
    let evidence = kernel_durability::ReplicationPeerEvidence::SourceIssue(native_issue);
    let message = kernel_durability::replication_peer_evidence_signing_message(
        policy.cluster,
        policy.trust_epoch,
        signer,
        &evidence,
    )
    .unwrap();
    let signature = key.sign(&message).to_bytes();
    let signed = kernel_durability::SignedReplicationPeerEvidence {
        trust_epoch: policy.trust_epoch,
        signer,
        evidence,
        signature,
    };
    let cohort = Cont1003NativeCohort::new(&trust, &policy, &signed, &key);
    let external_service = &cohort.primary;
    let secondary_service = &cohort.secondary;
    let generation_client = cohort.generation_client.clone();
    let mut external = external_service.client();
    let anchor_trust = Cont975ExternalFence::anchor_trust();
    let mut secondary_external = secondary_service.client();
    let secondary_anchor_trust = Cont975ExternalFence::trust_for_seed(0x76);
    let registrar_external = external.clone();
    let registrar_secondary = secondary_external.clone();
    macro_rules! witness_pair {
        () => {[
            kernel_durability::IndependentSourceWitness979 { external: &mut external, trust: &anchor_trust },
            kernel_durability::IndependentSourceWitness979 { external: &mut secondary_external, trust: &secondary_anchor_trust },
        ]};
    }
    assert!(
        source
            .replication_native_source_birth_witness859(&signed)
            .unwrap()
    );
    assert!(source.replication_prepare_original_source_retirement968(&trust, &native_issue)
        .unwrap().is_some());
    assert!(source.replication_capture_original_source_owner_roster969(&trust, &native_issue)
        .unwrap().is_some());
    let (roster, current) = source.replication_original_source_owner_roster969(&native_issue)
        .unwrap().unwrap();
    assert!(current);
    let reader_cap = kernel_durability::ReplicationReaderCapability970 {
        reader: kernel_durability::ReplicaId::new(2),
        source: native_issue,
        birth_commitment: roster.birth_commitment,
        capability_id: kernel_auth::Sha256Digest([0x71; 32]),
    };
    let reader_evidence = kernel_durability::ReplicationPeerEvidence::ReaderCapability970(reader_cap);
    let reader_signature = installer_key.sign(&kernel_durability::replication_peer_evidence_signing_message(
        policy.cluster, policy.trust_epoch, installer, &reader_evidence,
    ).unwrap()).to_bytes();
    let signed_reader = kernel_durability::SignedReplicationPeerEvidence {
        trust_epoch: policy.trust_epoch, signer: installer,
        evidence: reader_evidence, signature: reader_signature,
    };
    source.record_authenticated_replication_peer_evidence563(&trust, signed_reader.clone()).unwrap();
    let reader_grant972 = signed_reader.clone();
    let mut fence977 = Cont977ReceiverFence::new(&trust, &policy, &signed, &key);
    let mut denied = Vec::new();
    assert!(source.replication_write_native_generation_wire914(&native_issue, &signed,
        cont985_source_session(&trust, &policy, &signed, &key, &registrar_external, &registrar_secondary, &generation_client),
        &mut denied).is_err());
    assert!(denied.is_empty(), "unsigned reader at live export emitted source bytes");
    let mut forged_reader = signed_reader.clone();
    forged_reader.signature[0] ^= 0x10;
    assert!(source.replication_write_native_generation_wire914(&native_issue, &forged_reader,
        cont985_source_session(&trust, &policy, &signed, &key, &registrar_external, &registrar_secondary, &generation_client),
        &mut denied).is_err());
    assert!(denied.is_empty());
    let mut relinquished = reader_cap;
    relinquished.capability_id = kernel_auth::Sha256Digest([0x72; 32]);
    let alternate_evidence = kernel_durability::ReplicationPeerEvidence::ReaderCapability970(relinquished);
    let signed_alternate = kernel_durability::SignedReplicationPeerEvidence {
        trust_epoch: policy.trust_epoch, signer: installer,
        signature: installer_key.sign(&kernel_durability::replication_peer_evidence_signing_message(
            policy.cluster, policy.trust_epoch, installer, &alternate_evidence,
        ).unwrap()).to_bytes(),
        evidence: alternate_evidence,
    };
    source.record_authenticated_replication_peer_evidence563(&trust, signed_alternate.clone()).unwrap();
    let released_evidence = kernel_durability::ReplicationPeerEvidence::ReaderRelease970(
        kernel_durability::ReplicationReaderRelease970 {
            admission: relinquished, handoff_digest: kernel_auth::Sha256Digest([0x73; 32]),
        },
    );
    let signed_release = kernel_durability::SignedReplicationPeerEvidence {
        trust_epoch: policy.trust_epoch, signer: installer,
        signature: installer_key.sign(&kernel_durability::replication_peer_evidence_signing_message(
            policy.cluster, policy.trust_epoch, installer, &released_evidence,
        ).unwrap()).to_bytes(),
        evidence: released_evidence,
    };
    source.record_authenticated_replication_peer_evidence563(&trust, signed_release).unwrap();
    assert!(source.replication_write_native_generation_wire914(
        &native_issue, &signed_alternate,
        cont985_source_session(&trust, &policy, &signed, &key, &registrar_external, &registrar_secondary, &generation_client),
        &mut denied,
    ).is_err(), "released reader exported from live source");
    assert!(denied.is_empty());

    let verifying = *key.verifying_key().as_bytes();
    let expected = source.snapshot().unwrap();
    let expected_image = expected
        .root()
        .physical_direct_root()
        .durable_physical_images324()
        .unwrap();
    assert!(
        expected_image
            .iter()
            .all(|image| image.bytes.starts_with(b"CFMDPHYS"))
    );
    let physical = expected
        .root()
        .physical_direct_root()
        .relation(relation)
        .unwrap();
    let expected_handles = physical.occurrence().occurrence_handles_in_logical_order();
    let expected_ids = expected_handles
        .iter()
        .map(|handle| physical.physical_id(*handle).unwrap())
        .collect::<Vec<_>>();
    assert!(expected_ids.iter().any(|id| id.generation > 0));
    drop(expected);
    let kernel_durability::ReplicationPeerEvidence::SourceIssue(signed_source) = &signed.evidence
    else { panic!("expected original signed SourceIssue") };
    let mut forged_source = *signed_source;
    forged_source.retained_suffix_digest.0[0] ^= 0x80;
    let mut rejected_wire = Vec::new();
    assert!(source.replication_write_native_generation_wire914(
        &forged_source, &signed_reader,
        cont985_source_session(&trust, &policy, &signed, &key, &registrar_external, &registrar_secondary, &generation_client),
        &mut rejected_wire,
    ).is_err());
    assert!(rejected_wire.is_empty());
    let mut stale_generation_claim = *signed_source;
    stale_generation_claim.physical_digest.0[0] ^= 1;
    let mut rejected_wire = Vec::new();
    assert!(source.replication_write_native_generation_wire914(
        &stale_generation_claim, &signed_reader,
        cont985_source_session(&trust, &policy, &signed, &key, &registrar_external, &registrar_secondary, &generation_client),
        &mut rejected_wire,
    ).is_err());
    assert!(rejected_wire.is_empty());
    let mut live_source_bytes = Vec::new();
    source.replication_write_native_generation_wire914(
        signed_source, &signed_reader,
        cont985_source_session(&trust, &policy, &signed, &key, &registrar_external, &registrar_secondary, &generation_client),
        &mut live_source_bytes,
    ).unwrap();
    drop(source);
    let (_, _, verified_input) =
        cont909_native_signed_input(&source_dir, verifying, installer_verifying, signature);
    assert_eq!(verified_input.evidence, signed.evidence,);
    let mut denied_reopen = Vec::new();
    assert!(kernel_durability::DurableRevisionStore::write_foreign_checkpoint_wire910(
        &source_dir, signed_source, &signed,
        cont985_source_session(&trust, &policy, &signed, &key, &registrar_external, &registrar_secondary, &generation_client),
        &mut denied_reopen,
    ).is_err());
    assert!(denied_reopen.is_empty(), "reopen exporter wrote bytes without reader grant");
    assert!(kernel_durability::DurableRevisionStore::write_foreign_checkpoint_wire910(
        &source_dir, signed_source, &signed_alternate,
        cont985_source_session(&trust, &policy, &signed, &key, &registrar_external, &registrar_secondary, &generation_client),
        &mut denied_reopen,
    ).is_err(), "released reader exported from cold source");
    assert!(denied_reopen.is_empty());
    let mut reopened_source_bytes = Vec::new();
    kernel_durability::DurableRevisionStore::write_foreign_checkpoint_wire910(
        &source_dir, signed_source, &signed_reader,
        cont985_source_session(&trust, &policy, &signed, &key, &registrar_external, &registrar_secondary, &generation_client),
        &mut reopened_source_bytes,
    ).unwrap();
    assert_eq!(live_source_bytes, reopened_source_bytes);
    let issue_fields = format!("{}|{}|{}|{}|{}|{}|{}|{}|{}",
        native_issue.origin.raw(), native_issue.branch.raw(), native_issue.membership_epoch,
        native_issue.source_generation, native_issue.checkpoint_revision.raw(),
        cont909_hex(&native_issue.manifest_root.0),
        cont909_hex(&native_issue.semantic_digest.0),
        cont909_hex(&native_issue.physical_digest.0),
        cont909_hex(&native_issue.retained_suffix_digest.0),
    );
    for case in 0..42usize {
        let case_root = durable_test_dir(&format!("cont965-receiver-sigkill-{case}"));
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "tests::cont965_native_wire_receiver_sigkill_worker", "--nocapture"])
            .env("CFMD_CONT965_CASE_ROOT", &case_root)
            .env("CFMD_CONT1005_ADMISSION_SLOT", case_root.join("read-admission"))
            .env("CFMD_CONT965_SOURCE_ISSUE", &issue_fields)
            .env("CFMD_CONT965_VERIFIER", cont909_hex(&verifying))
            .env("CFMD_CONT965_INSTALLER_VERIFIER", cont909_hex(&installer_verifying))
            .env("CFMD_CONT965_SIGNATURE", cont909_hex(&signature))
            .env("CFMD_CONT975_EXTERNAL_ADDR", external_service.address.to_string())
            .env("CFMD_CONT981_SECONDARY_ADDR", secondary_service.address.to_string())
            .env("CFMD_CONT1003_GENERATION_ADDR", cohort.generation_address.to_string())
            .env("CFMD_CONT1003_GENERATION_KEY", cont909_hex(&generation_client.pinned_authority_key()))
            .stdout(Stdio::null()).stderr(Stdio::null())
            .spawn().unwrap();
        let ready = case_root.join("ready");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !ready.is_file() {
            assert!(child.try_wait().unwrap().is_none(), "receiver died before TCP bind: {case}");
            assert!(std::time::Instant::now() < deadline, "receiver bind timeout: {case}");
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        let endpoint = std::fs::read_to_string(&ready).unwrap();
        if case < 21 {
            let mut socket = std::net::TcpStream::connect(endpoint).unwrap();
            let lengths = [1, 7, 8, 31, 256, 4096, reopened_source_bytes.len() - 1];
            let count = lengths[case % lengths.len()].min(reopened_source_bytes.len() - 1);
            use std::io::Write as _;
            socket.write_all(&reopened_source_bytes[..count]).unwrap();
            let first_byte = case_root.join("first-byte");
            while !first_byte.is_file() {
                assert!(child.try_wait().unwrap().is_none(), "receiver died before read: {case}");
                assert!(std::time::Instant::now() < deadline, "TCP read timeout: {case}");
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            assert!(!case_root.join("installed").exists());
        } else {
            let mut origin = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "tests::cont910_tcp_native_wire_origin_worker", "--nocapture"])
                .env("CFMD_CONT910_WIRE_ORIGIN", &source_dir)
                .env("CFMD_CONT910_WIRE_ENDPOINT", std::fs::read_to_string(&ready).unwrap())
                .env("CFMD_CONT1005_ADMISSION_SLOT", case_root.join("export-admission"))
                .env("CFMD_CONT910_WIRE_VERIFIER", cont909_hex(&verifying))
                .env("CFMD_CONT910_WIRE_INSTALLER_VERIFIER", cont909_hex(&installer_verifying))
                .env("CFMD_CONT910_WIRE_SIGNATURE", cont909_hex(&signature))
                .env("CFMD_CONT910_ISSUER_SECRET", cont909_hex(&key.to_bytes()))
                .env("CFMD_CONT971_READER_SIGNATURE", cont909_hex(&reader_signature))
                .env("CFMD_CONT975_EXTERNAL_ADDR", external_service.address.to_string())
                .env("CFMD_CONT981_SECONDARY_ADDR", secondary_service.address.to_string())
                .env("CFMD_CONT1003_GENERATION_ADDR", cohort.generation_address.to_string())
                .env("CFMD_CONT1003_GENERATION_KEY", cont909_hex(&generation_client.pinned_authority_key()))
                .stdout(Stdio::null()).stderr(Stdio::piped()).spawn().unwrap();
            let origin_exit = origin.wait_with_output().unwrap();
            assert!(origin_exit.status.success(), "origin {case}: {}",
                String::from_utf8_lossy(&origin_exit.stderr));
            let installed = case_root.join("installed");
            while !installed.is_file() {
                assert!(child.try_wait().unwrap().is_none(), "receiver died before publish: {case}");
                assert!(std::time::Instant::now() < deadline, "publish timeout: {case}");
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
        }
        child.kill().unwrap();
        assert_eq!(child.wait().unwrap().signal(), Some(9), "actual receiver SIGKILL: {case}");
        let receiver = case_root.join("receiver");
        if case < 21 {
            assert!(!receiver.exists(), "truncated TCP wire published a receiver: {case}");
        } else {
            for _ in 0..2 {
                let cold = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>
                    ::open_rowless_authority(&receiver).unwrap();
                assert_eq!(cold.snapshot().unwrap().revision_id(), RevisionId::new(909_002));
                assert_eq!(cold.snapshot().unwrap().root().physical_direct_root()
                    .durable_physical_images324().unwrap(), expected_image);
            }
        }
        std::fs::remove_dir_all(&case_root).unwrap();
    }
    let (_, receiver_registry, _, _, receiver_root) =
        scan_runtime_bundle(909_001, 909_001, &[7, 7, 9]);
    let authority_dir = durable_test_dir("cont911-native-wire-authority");
    let full_authority = DurableRuntime::create(
        receiver_root, &authority_dir, &receiver_registry,
    ).unwrap();
    full_authority.checkpoint().unwrap();
    let authority = full_authority.into_rowless_authority().unwrap();
    authority.install_replication_membership562(
        kernel_durability::ReplicationMembershipChange {
            next: kernel_durability::ReplicationMembership {
                epoch: 1,
                members: [
                    kernel_durability::ReplicaId::new(1),
                    kernel_durability::ReplicaId::new(2),
                ].into_iter().collect(),
                quorum_size: 2,
            },
            acknowledged_by_previous: BTreeSet::new(),
        },
    ).unwrap();
    authority.install_replication_peer_auth_policy563(policy.clone(), &trust).unwrap();
    authority.durably_pin_receiver_witness_enrollment980(&witness_pair!(), policy.cluster).unwrap();
    let unused_listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let unavailable_address = unused_listener.local_addr().unwrap();
    drop(unused_listener);
    let mut unreachable = Cont975ExternalFence::connect_to(unavailable_address);
    let unavailable_target = durable_test_dir("cont975-unavailable-floor-target");
    std::fs::remove_dir_all(&unavailable_target).unwrap();
    let mut unavailable_bytes = std::io::Cursor::new([0x43; 32]);
    assert!(authority.receive_foreign_native_checkpoint_wire_fenced980(
        cont984_wire_session(&trust, &policy, &signed, verifying, &registrar_external, &registrar_secondary, &generation_client), &mut unavailable_bytes, &unavailable_target, &trust, &policy, &signed,
        &mut [kernel_durability::IndependentSourceWitness979 { external: &mut unreachable, trust: &anchor_trust },
              kernel_durability::IndependentSourceWitness979 { external: &mut secondary_external, trust: &secondary_anchor_trust }],
    ).is_err());
    assert_eq!(unavailable_bytes.position(), 0);
    assert!(!unavailable_target.exists());
    let untrusted_anchor = kernel_auth::TrustRootSet::bootstrap(
        7, &[*ed25519_dalek::SigningKey::from_bytes(&[0x79; 32])
            .verifying_key().as_bytes()],
    ).unwrap();
    let mut unenrolled_multi = [
        kernel_durability::IndependentSourceWitness979 { external: &mut external, trust: &anchor_trust },
        kernel_durability::IndependentSourceWitness979 { external: &mut unreachable, trust: &untrusted_anchor },
    ];
    assert!(authority.receive_foreign_native_checkpoint_wire_fenced980(
        cont984_wire_session(&trust, &policy, &signed, verifying, &registrar_external, &registrar_secondary, &generation_client), &mut unavailable_bytes, &unavailable_target, &trust, &policy, &signed,
        &mut unenrolled_multi,
    ).is_err());
    assert_eq!(unavailable_bytes.position(), 0);
    assert!(!unavailable_target.exists());
    drop(unenrolled_multi);
    assert!(authority.receive_foreign_native_checkpoint_wire_fenced980(
        cont984_wire_session(&trust, &policy, &signed, verifying, &registrar_external, &registrar_secondary, &generation_client), &mut unavailable_bytes, &unavailable_target, &trust, &policy, &signed,
        &mut [kernel_durability::IndependentSourceWitness979 { external: &mut external, trust: &untrusted_anchor },
             kernel_durability::IndependentSourceWitness979 { external: &mut secondary_external, trust: &secondary_anchor_trust }],
    ).is_err());
    assert_eq!(unavailable_bytes.position(), 0);
    assert!(!unavailable_target.exists());
    // The sender's source directory is accessible only to the sender thread;
    // the receiving Plan API sees a TCP stream and the original signed issue.
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = listener.local_addr().unwrap();
    let mut sender = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "tests::cont910_tcp_native_wire_origin_worker", "--nocapture"])
        .env("CFMD_CONT910_WIRE_ORIGIN", &source_dir)
        .env("CFMD_CONT910_WIRE_ENDPOINT", endpoint.to_string())
        .env("CFMD_CONT1005_ADMISSION_SLOT", durable_test_dir("cont1005-origin-admission"))
        .env("CFMD_CONT910_WIRE_VERIFIER", cont909_hex(&verifying))
        .env("CFMD_CONT910_WIRE_INSTALLER_VERIFIER", cont909_hex(&installer_verifying))
        .env("CFMD_CONT910_WIRE_SIGNATURE", cont909_hex(&signature))
        .env("CFMD_CONT910_ISSUER_SECRET", cont909_hex(&key.to_bytes()))
        .env("CFMD_CONT971_READER_SIGNATURE", cont909_hex(&reader_signature))
        .env("CFMD_CONT975_EXTERNAL_ADDR", external_service.address.to_string())
        .env("CFMD_CONT981_SECONDARY_ADDR", secondary_service.address.to_string())
        .env("CFMD_CONT1003_GENERATION_ADDR", cohort.generation_address.to_string())
        .env("CFMD_CONT1003_GENERATION_KEY", cont909_hex(&generation_client.pinned_authority_key()))
        .stdout(Stdio::null()).stderr(Stdio::piped())
        .spawn().unwrap();
    let (mut wire_stream, _) = listener.accept().unwrap();
    wire_stream.set_read_timeout(Some(std::time::Duration::from_secs(15))).unwrap();
    let wire_dir = durable_test_dir("cont910-native-wire-receiver");
    std::fs::remove_dir_all(&wire_dir).unwrap();
    let frame = kernel_durability::ReplicationTransportFrame {
        cluster: policy.cluster,
        trust_epoch: policy.trust_epoch,
        sender: kernel_durability::ReplicaId::new(1),
        sequence: 1,
        payload: kernel_durability::ReplicationTransportPayload::PeerEvidence(signed.clone()),
    };
    let transport_signature = key.sign(
        &kernel_durability::replication_transport_signing_message(&frame).unwrap(),
    ).to_bytes();
    let signed_frame = kernel_durability::SignedReplicationTransportFrame {
        frame,
        signature: transport_signature,
    };
    let mut ingress = kernel_durability::ReplicationTransportIngress::new();
    let early_target = durable_test_dir("cont912-invalid-session-before-wire");
    std::fs::remove_dir_all(&early_target).unwrap();
    let mut invalid_frame = signed_frame.clone();
    invalid_frame.signature[0] ^= 0x80;
    let mut blocked_stream = std::io::Cursor::new([0x71u8; 64]);
    assert!(authority.receive_foreign_native_checkpoint_wire_session980(
        &mut ingress, &invalid_frame, cont984_wire_session(&trust, &policy, &signed, verifying, &registrar_external, &registrar_secondary, &generation_client), &mut blocked_stream, &early_target,
        &trust, &policy, &signed,
        &mut witness_pair!(),
        ).is_err());
    assert_eq!(blocked_stream.position(), 0);
    assert!(!early_target.exists());
    let mut wrong_sender = signed_frame.clone();
    wrong_sender.frame.sender = kernel_durability::ReplicaId::new(2);
    assert!(authority.receive_foreign_native_checkpoint_wire_session980(
        &mut ingress, &wrong_sender, cont984_wire_session(&trust, &policy, &signed, verifying, &registrar_external, &registrar_secondary, &generation_client), &mut blocked_stream, &early_target,
        &trust, &policy, &signed,
        &mut witness_pair!(),
        ).is_err());
    assert_eq!(blocked_stream.position(), 0);
    let mut wrong_payload = signed_frame.clone();
    wrong_payload.frame.payload = kernel_durability::ReplicationTransportPayload::Heartbeat(
        kernel_durability::ReplicationHeartbeat {
            membership_epoch: 1, term: 1, logical_tick: 1,
        },
    );
    wrong_payload.signature = key.sign(
        &kernel_durability::replication_transport_signing_message(&wrong_payload.frame).unwrap(),
    ).to_bytes();
    assert!(authority.receive_foreign_native_checkpoint_wire_session980(
        &mut ingress, &wrong_payload, cont984_wire_session(&trust, &policy, &signed, verifying, &registrar_external, &registrar_secondary, &generation_client), &mut blocked_stream, &early_target,
        &trust, &policy, &signed,
        &mut witness_pair!(),
        ).is_err());
    assert_eq!(blocked_stream.position(), 0);
    assert!(!early_target.exists());
    let incomplete_target = durable_test_dir("cont912-incomplete-session-source");
    std::fs::remove_dir_all(&incomplete_target).unwrap();
    let before_failure = ingress.clone();
    let mut truncated_stream = std::io::Cursor::new([0x43u8; 4]);
    assert!(authority.receive_foreign_native_checkpoint_wire_session980(
        &mut ingress, &signed_frame, cont984_wire_session(&trust, &policy, &signed, verifying, &registrar_external, &registrar_secondary, &generation_client), &mut truncated_stream, &incomplete_target,
        &trust, &policy, &signed,
        &mut witness_pair!(),
        ).is_err());
    assert_eq!(ingress, before_failure);
    assert!(!incomplete_target.exists());
    let native_wire = authority.receive_foreign_native_checkpoint_wire_session980(
        &mut ingress, &signed_frame, cont984_wire_session(&trust, &policy, &signed, verifying, &registrar_external, &registrar_secondary, &generation_client), &mut wire_stream, &wire_dir,
        &trust, &policy, &signed,
        &mut witness_pair!(),
        ).unwrap();
    let replay_target = durable_test_dir("cont912-replayed-session-target");
    std::fs::remove_dir_all(&replay_target).unwrap();
    assert!(authority.receive_foreign_native_checkpoint_wire_session980(
        &mut ingress, &signed_frame, cont984_wire_session(&trust, &policy, &signed, verifying, &registrar_external, &registrar_secondary, &generation_client), &mut blocked_stream, &replay_target,
        &trust, &policy, &signed,
        &mut witness_pair!(),
        ).is_err());
    assert_eq!(blocked_stream.position(), 0);
    assert!(!replay_target.exists());
    assert_eq!(native_wire.snapshot().unwrap().revision_id(), RevisionId::new(909_002));
    assert_eq!(native_wire.snapshot().unwrap().root().physical_direct_root()
        .durable_physical_images324().unwrap(), expected_image);
    drop(native_wire);
    let exit = sender.wait_with_output().unwrap();
    assert!(exit.status.success(), "TCP origin process: {}",
        String::from_utf8_lossy(&exit.stderr));
    let (mut wire_reopened, _) = kernel_durability::DurableRevisionStore::open(&wire_dir).unwrap();
    assert_eq!(wire_reopened.replication_original_generation_issue833().unwrap().unwrap().immutable_root,
        native_issue.manifest_root);
    drop(wire_reopened);
    std::fs::remove_dir_all(&wire_dir).unwrap();
    drop(authority);
    let authority_reopened = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>
        ::open_rowless_authority(&authority_dir).unwrap();
    // The signed sequence receipt is in the recovered original replication authority.
    // A fresh in-memory ingress after cold-open must not permit replay or read source bytes.
    let replayed_sequence = authority_reopened.replication_transport_committed_sequence913(
        1, kernel_durability::ReplicaId::new(1));
    assert_eq!(replayed_sequence, Some(1));
    let mut fresh_ingress = kernel_durability::ReplicationTransportIngress::new();
    let mut replay_bytes = std::io::Cursor::new(vec![0x77u8; 64]);
    let cold_replay_target = durable_test_dir("cont913-cold-replay-blocked");
    std::fs::remove_dir_all(&cold_replay_target).unwrap();
    assert!(authority_reopened.receive_foreign_native_checkpoint_wire_session980(
        &mut fresh_ingress, &signed_frame, cont984_wire_session(&trust, &policy, &signed, verifying, &registrar_external, &registrar_secondary, &generation_client), &mut replay_bytes, &cold_replay_target,
        &trust, &policy, &signed,
        &mut witness_pair!(),
        ).is_err());
    assert_eq!(replay_bytes.position(), 0);
    assert!(!cold_replay_target.exists());
    let mut no_bytes = std::io::Cursor::new(vec![0x55u8; 64]);
    let mut mismatched_policy = policy.clone();
    mismatched_policy.cluster = kernel_durability::ReplicationClusterId([0x42; 32]);
    let rejected_target = durable_test_dir("cont911-wire-mismatched-peer-policy");
    std::fs::remove_dir_all(&rejected_target).unwrap();
    assert!(authority_reopened.receive_foreign_native_checkpoint_wire_fenced980(
        cont984_wire_session(&trust, &policy, &signed, verifying, &registrar_external, &registrar_secondary, &generation_client), &mut no_bytes, &rejected_target, &trust, &mismatched_policy, &signed,
        &mut witness_pair!(),
        ).is_err());
    assert_eq!(no_bytes.position(), 0);
    assert!(!rejected_target.exists());
    let (_, stale_registry, _, _, stale_root) =
        scan_runtime_bundle(909_001, 909_001, &[7, 7, 9]);
    let stale_authority_dir = durable_test_dir("cont911-wire-epoch2-authority");
    let stale_full = DurableRuntime::create(
        stale_root, &stale_authority_dir, &stale_registry,
    ).unwrap();
    stale_full.checkpoint().unwrap();
    let stale_authority = stale_full.into_rowless_authority().unwrap();
    stale_authority.install_replication_membership562(
        kernel_durability::ReplicationMembershipChange {
            next: kernel_durability::ReplicationMembership {
                epoch: 2,
                members: [kernel_durability::ReplicaId::new(2)]
                    .into_iter().collect(),
                quorum_size: 1,
            },
            acknowledged_by_previous: BTreeSet::new(),
        },
    ).unwrap();
    stale_authority.install_replication_peer_auth_policy563(policy.clone(), &trust).unwrap();
    stale_authority.durably_pin_receiver_witness_enrollment980(&witness_pair!(), policy.cluster).unwrap();
    drop(stale_authority);
    let stale_reopened = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>
        ::open_rowless_authority(&stale_authority_dir).unwrap();
    let mut stale_wire = std::io::Cursor::new(vec![0x55u8; 64]);
    let stale_target = durable_test_dir("cont911-wire-epoch1-replay-target");
    std::fs::remove_dir_all(&stale_target).unwrap();
    assert!(stale_reopened.receive_foreign_native_checkpoint_wire_fenced980(
        cont984_wire_session(&trust, &policy, &signed, verifying, &registrar_external, &registrar_secondary, &generation_client), &mut stale_wire, &stale_target, &trust, &policy, &signed,
        &mut witness_pair!(),
        ).is_err());
    assert_eq!(stale_wire.position(), 0);
    assert!(!stale_target.exists());
    drop(stale_reopened);

    let mut intact_wire = Vec::new();
    kernel_durability::DurableRevisionStore::write_foreign_checkpoint_wire910(
        &source_dir, &native_issue, &signed_reader,
        cont985_source_session(&trust, &policy, &signed, &key, &registrar_external, &registrar_secondary, &generation_client),
        &mut intact_wire,
    ).unwrap();
    let mut altered_wire = intact_wire.clone();
    let changed = altered_wire.len() - 33;
    altered_wire[changed] ^= 0x40;
    let altered_dir = durable_test_dir("cont910-native-wire-corrupt");
    std::fs::remove_dir_all(&altered_dir).unwrap();
    assert!(authority_reopened.receive_foreign_native_checkpoint_wire_fenced980(
            cont984_wire_session(&trust, &policy, &signed, verifying, &registrar_external, &registrar_secondary, &generation_client), &mut std::io::Cursor::new(altered_wire), &altered_dir,
            &trust, &policy, &signed,
            &mut witness_pair!(),
        ).is_err());
    assert!(!altered_dir.exists());
    intact_wire.push(0x7f);
    let trailing_dir = durable_test_dir("cont910-native-wire-trailing");
    std::fs::remove_dir_all(&trailing_dir).unwrap();
    assert!(authority_reopened.receive_foreign_native_checkpoint_wire_fenced980(
            cont984_wire_session(&trust, &policy, &signed, verifying, &registrar_external, &registrar_secondary, &generation_client), &mut std::io::Cursor::new(intact_wire), &trailing_dir,
            &trust, &policy, &signed,
            &mut witness_pair!(),
        ).is_err());
    assert!(!trailing_dir.exists());
    let mut next_issue = native_issue;
    next_issue.source_generation += 1;
    next_issue.checkpoint_revision = RevisionId::new(native_issue.checkpoint_revision.raw() + 1);
    let next_evidence = kernel_durability::ReplicationPeerEvidence::SourceIssue(next_issue);
    let next_signature = key.sign(
        &kernel_durability::replication_peer_evidence_signing_message(
            policy.cluster, policy.trust_epoch, signer, &next_evidence,
        ).unwrap(),
    ).to_bytes();
    let next_signed = kernel_durability::SignedReplicationPeerEvidence {
        trust_epoch: policy.trust_epoch, signer, evidence: next_evidence,
        signature: next_signature,
    };
    assert!(kernel_durability::advance_independent_source_floor974(
        &mut external, &anchor_trust, &trust, &policy, &next_signed,
    ).unwrap());
    let stale_external_target = durable_test_dir("cont975-external-rolled-source-target");
    std::fs::remove_dir_all(&stale_external_target).unwrap();
    let mut stale_external_bytes = std::io::Cursor::new([0x43; 32]);
    assert!(authority_reopened.receive_foreign_native_checkpoint_wire_fenced980(
        cont984_wire_session(&trust, &policy, &signed, verifying, &registrar_external, &registrar_secondary, &generation_client), &mut stale_external_bytes, &stale_external_target, &trust, &policy, &signed,
        &mut witness_pair!(),
    ).is_err());
    assert_eq!(stale_external_bytes.position(), 0);
    assert!(!stale_external_target.exists());
    drop(authority_reopened);
    let receiver_dir = durable_test_dir("cont909-native-sigkill-receiver");
    std::fs::remove_dir_all(&receiver_dir).unwrap();
    let exit = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "tests::cont909_native_plan_signed_crash_worker",
            "--nocapture",
        ])
        .env("CFMD_CONT909_NATIVE_ORIGIN", &source_dir)
        .env("CFMD_CONT909_ISSUER_SECRET", cont909_hex(&key.to_bytes()))
        .env("CFMD_CONT909_NATIVE_RECEIVER", &receiver_dir)
        .env("CFMD_CONT909_VERIFIER", cont909_hex(&verifying))
        .env(
            "CFMD_CONT909_INSTALLER_VERIFIER",
            cont909_hex(&installer_verifying),
        )
        .env("CFMD_CONT909_SIGNATURE", cont909_hex(&signature))
        .env("CFMD_CONT971_READER_SIGNATURE", cont909_hex(&reader_signature))
        .env("CFMD_CONT908_KILL_AFTER_CLAIM", "1")
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    assert_eq!(
        exit.status.signal(),
        Some(9),
        "child must die after verified staging claim: {}",
        String::from_utf8_lossy(&exit.stderr)
    );
    assert!(!receiver_dir.exists());
    let (trust, policy, replayed) =
        cont909_native_signed_input(&source_dir, verifying, installer_verifying, signature);
    assert_eq!(replayed, signed);
    let stale = kernel_auth::TrustRootSet::bootstrap(
        2,
        &[*key.verifying_key().as_bytes(), installer_verifying],
    )
    .unwrap();
    assert!(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>
        ::receive_foreign_native_checkpoint901(
            &source_dir, &receiver_dir, &stale, &policy, &signed, fence977.read(&reader_grant972),
        ).is_err(), "stale trust must not adopt the orphan");
    assert!(!receiver_dir.exists());
    let recovered = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>
        ::receive_foreign_native_checkpoint901(
            &source_dir, &receiver_dir, &trust, &policy, &signed, fence977.read(&reader_grant972),
        ).unwrap();
    assert_eq!(
        recovered.snapshot().unwrap().revision_id(),
        RevisionId::new(909_002)
    );
    assert!(
        !recovered
            .replication_native_source_birth_witness859(&signed)
            .unwrap()
    );
    drop(recovered);
    let (mut receiver_durable, _) =
        kernel_durability::DurableRevisionStore::open(&receiver_dir).unwrap();
    receiver_durable
        .durably_install_replication_membership(kernel_durability::ReplicationMembershipChange {
            next: kernel_durability::ReplicationMembership {
                epoch: 1,
                members: [
                    kernel_durability::ReplicaId::new(1),
                    kernel_durability::ReplicaId::new(2),
                ]
                .into_iter()
                .collect(),
                quorum_size: 2,
            },
            acknowledged_by_previous: BTreeSet::new(),
        })
        .unwrap();
    receiver_durable
        .durably_install_replication_peer_auth_policy(policy.clone(), &trust)
        .unwrap();
    assert!(
        receiver_durable
            .replication_received_installed_source836(
                &trust,
                &native_issue,
                kernel_durability::ReplicaId::new(2),
                RevisionId::new(909_002),
            )
            .unwrap()
            .is_none()
    );
    receiver_durable
        .durably_record_authenticated_replication_peer_evidence(&trust, signed.clone())
        .unwrap();
    let installed = receiver_durable
        .replication_received_installed_source836(
            &trust,
            &native_issue,
            kernel_durability::ReplicaId::new(2),
            RevisionId::new(909_002),
        )
        .unwrap()
        .expect("independent installer must attest original native source");
    let receipt_evidence = kernel_durability::ReplicationPeerEvidence::InstalledSource(installed);
    let receipt_message = kernel_durability::replication_peer_evidence_signing_message(
        policy.cluster,
        policy.trust_epoch,
        installer,
        &receipt_evidence,
    )
    .unwrap();
    receiver_durable
        .durably_record_authenticated_replication_peer_evidence(
            &trust,
            kernel_durability::SignedReplicationPeerEvidence {
                trust_epoch: policy.trust_epoch,
                signer: installer,
                evidence: receipt_evidence,
                signature: installer_key.sign(&receipt_message).to_bytes(),
            },
        )
        .unwrap();
    assert!(receiver_durable.replication_verified_installed_source835(&trust, &installed));
    drop(receiver_durable);
    let detached = source_dir.with_extension("cont909-origin-detached");
    std::fs::rename(&source_dir, &detached).unwrap();
    for _ in 0..2 {
        let (durable, _) = kernel_durability::DurableRevisionStore::open(&receiver_dir).unwrap();
        assert!(durable.replication_verified_installed_source835(&trust, &installed));
        drop(durable);
        let runtime = DurableRuntime::open_rowless_authority(&receiver_dir).unwrap();
        let pinned = runtime.snapshot().unwrap();
        assert_eq!(pinned.revision_id(), RevisionId::new(909_002));
        assert_eq!(
            pinned
                .root()
                .physical_direct_root()
                .durable_physical_images324()
                .unwrap(),
            expected_image
        );
        let rel = pinned
            .root()
            .physical_direct_root()
            .relation(relation)
            .unwrap();
        let handles = rel.occurrence().occurrence_handles_in_logical_order();
        assert_eq!(handles, expected_handles);
        let ids = handles
            .iter()
            .map(|handle| rel.physical_id(*handle).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(ids, expected_ids);
    }
    std::fs::remove_dir_all(detached).unwrap();
    assert!(!source_dir.exists());
    let reverse = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>
        ::open_rowless_authority(&receiver_dir).unwrap();
    let source_inverse = reverse.source_head_inverse_requirements640(&reverse.snapshot().unwrap())
        .unwrap().expect("remote native HEAD must retain original mixed Carrier inverse");
    assert_eq!(source_inverse.target_revision, RevisionId::new(909_002));
    assert_eq!(source_inverse.requirements.len(), 2);
    assert!(source_inverse.requirements.iter().any(|step| matches!(step,
        kernel_semantics::CarrierInverseRequirement640::Retire { .. })));
    assert!(source_inverse.requirements.iter().any(|step| matches!(step,
        kernel_semantics::CarrierInverseRequirement640::Reinstate { .. })));
    let inverse_tx = ClientTransactionId::new(909_003);
    assert!(reverse.commit_source_head_mixed_inverse965(
        inverse_tx, source_inverse.effect_id, source_inverse.target_revision, 1,
    ).is_err());
    assert!(matches!(reverse.commit_source_head_mixed_inverse965(
        inverse_tx, source_inverse.effect_id, source_inverse.target_revision,
        source_inverse.requirements.len(),
    ), Ok(DurableRuntimeCommitOutcome::Committed(_))));
    assert!(matches!(reverse.commit_source_head_mixed_inverse965(
        inverse_tx, source_inverse.effect_id, source_inverse.target_revision,
        source_inverse.requirements.len(),
    ), Ok(DurableRuntimeCommitOutcome::AlreadyCommitted { .. })));
    drop(reverse);
    for _ in 0..2 {
        let reopened = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>
            ::open_rowless_authority(&receiver_dir).unwrap();
        let pinned = reopened.snapshot().unwrap();
        assert_eq!(pinned.revision_id(), RevisionId::new(909_003));
        let mut values = pinned.root().physical_direct_root().relation(relation).unwrap()
            .ordered().unwrap().into_iter().map(|(_, row)| match row.as_slice() {
                [Value::I64(value)] => *value,
                _ => panic!("remote inverse must restore I64 Bag"),
            }).collect::<Vec<_>>();
        values.sort_unstable();
        assert_eq!(values, vec![7, 7, 9]);
        drop(pinned);
    }
    let (mut receiver_journal, _) = kernel_durability::DurableRevisionStore
        ::open(&receiver_dir).unwrap();
    receiver_journal.durably_commit_replication_transport913(&trust, &signed_frame).unwrap();
    drop(receiver_journal);
    for _ in 0..2 {
        let fenced = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>
            ::open_rowless_authority(&receiver_dir).unwrap();
        let stale_target = receiver_dir.with_extension("cont965-stale-target");
        assert!(!stale_target.exists());
        let mut malicious_stream = std::io::Cursor::new(reopened_source_bytes.as_slice());
        let mut fresh_ingress = kernel_durability::ReplicationTransportIngress::new();
        assert!(fenced.receive_foreign_native_checkpoint_wire_session980(
            &mut fresh_ingress, &signed_frame, cont984_wire_session(&trust, &policy, &signed, verifying, &registrar_external, &registrar_secondary, &generation_client), &mut malicious_stream, &stale_target,
            &trust, &policy, &signed,
            &mut witness_pair!(),
        ).is_err());
        assert_eq!(malicious_stream.position(), 0);
        assert!(!stale_target.exists());
        assert_eq!(fenced.replication_transport_committed_sequence913(
            1, kernel_durability::ReplicaId::new(1)), Some(1));
        assert_eq!(fenced.snapshot().unwrap().revision_id(), RevisionId::new(909_003));
    }
    std::fs::remove_dir_all(receiver_dir).unwrap();
}


#[cfg(target_os="linux")]
#[test]
fn cont1021_real_strict_native_plan_transfer_and_recovery() {
    cont1022_native_fixture(None);
}

#[cfg(target_os="linux")]
#[test]
#[ignore = "requires root fixture to launch two separate nonprivileged UIDs"]
fn cont1022_os_custody_process_restart() {
    cont1022_native_fixture(Some(true));
}

#[cfg(target_os="linux")]
#[test]
#[ignore = "requires root fixture to launch two separate nonprivileged UIDs"]
fn cont1022_os_custody_normal_transfer(){cont1022_native_fixture(Some(false));}

#[cfg(target_os="linux")]
fn cont1022_native_fixture(os_service:Option<bool>) {
    cont1026_native_fixture(os_service, false, false);
}

#[cfg(target_os="linux")]
#[test]
#[ignore="requires root to transfer the exact source namespace between distinct UIDs"]
fn cont1026_os_source_custody() {
    cont1026_native_fixture(None, true, false);
}

#[cfg(target_os="linux")]
#[test]
#[ignore="requires root and independent Linux UIDs; unresolved external WSFR intent"]
fn cont1026_os_source_custody_live_intent_blocks_retirement() {
    cont1026_native_fixture(None, true, true);
}

#[cfg(target_os="linux")]
fn cont1026_native_fixture(os_service:Option<bool>, source_service:bool, stalled_read:bool) {
    use ed25519_dalek::Signer as _;
    use kernel_durability as kd;
    let (context, registry, relation, _layout, root) =
        scan_runtime_bundle(909_001, 909_001, &[7, 7, 9]);
    let base=durable_test_dir("cont1021-strict-native-plan");
    let source_root=base.join("source-custody1026");
    let source_dir=if source_service {std::fs::create_dir(&source_root).unwrap(); source_root.join("source")}else{base.join("origin")};
    std::fs::create_dir(&source_dir).unwrap();
    let full = DurableRuntime::create(root, &source_dir, &registry).unwrap();
    full.checkpoint().unwrap();
    let source = full.into_rowless_authority().unwrap();
    let delta = scan_delta(relation, &[11], &[7], &context, &registry);
    source
        .commit_relation_data(
            ClientTransactionId::new(909_002),
            &[RevisionRelationMutation {
                relation,
                delta: &delta,
                object_field_writes: &[],
                authorization: kernel_durability::DurableRelationAuthorization::default(),
            }],
            RevisionId::new(909_002),
        )
        .unwrap();
    source.checkpoint_rowless458().unwrap();
    use std::io::Read as _;
    let mut origin_seed = [0_u8; 32];
    let mut installer_seed = [0_u8; 32];
    let mut random = std::fs::File::open("/dev/urandom").unwrap();
    random.read_exact(&mut origin_seed).unwrap();
    random.read_exact(&mut installer_seed).unwrap();
    let key = ed25519_dalek::SigningKey::from_bytes(&origin_seed);
    let installer_key = ed25519_dalek::SigningKey::from_bytes(&installer_seed);
    origin_seed.fill(0);
    installer_seed.fill(0);
    let installer_verifying = *installer_key.verifying_key().as_bytes();
    let signer = kernel_auth::key_id(key.verifying_key().as_bytes());
    let installer = kernel_auth::key_id(&installer_verifying);
    let trust = kernel_auth::TrustRootSet::bootstrap(
        1,
        &[*key.verifying_key().as_bytes(), installer_verifying],
    )
    .unwrap();
    let installer = kernel_auth::key_id(&installer_verifying);
    let policy = kernel_durability::ReplicationPeerAuthPolicy {
        cluster: kernel_durability::ReplicationClusterId([0x99; 32]),
        trust_epoch: 1,
        peer_keys: [
            (kernel_durability::ReplicaId::new(1), signer),
            (kernel_durability::ReplicaId::new(2), installer),
        ]
        .into_iter()
        .collect(),
    };
    source
        .install_replication_membership562(kernel_durability::ReplicationMembershipChange {
            next: kernel_durability::ReplicationMembership {
                epoch: 1,
                members: [
                    kernel_durability::ReplicaId::new(1),
                    kernel_durability::ReplicaId::new(2),
                ]
                .into_iter()
                .collect(),
                quorum_size: 2,
            },
            acknowledged_by_previous: BTreeSet::new(),
        })
        .unwrap();
    source
        .install_replication_peer_auth_policy563(policy.clone(), &trust)
        .unwrap();
    let native_issue = source
        .replication_issue_and_admit_native_source847(
            &trust,
            kernel_durability::ReplicaId::new(1),
            kernel_durability::ReplicationBranchId::new(909),
            |message| key.sign(message).to_bytes(),
        )
        .unwrap()
        .expect("genuine native Plan source issue required");
    let evidence = kernel_durability::ReplicationPeerEvidence::SourceIssue(native_issue);
    let message = kernel_durability::replication_peer_evidence_signing_message(
        policy.cluster,
        policy.trust_epoch,
        signer,
        &evidence,
    )
    .unwrap();
    let signature = key.sign(&message).to_bytes();
    let signed = kernel_durability::SignedReplicationPeerEvidence {
        trust_epoch: policy.trust_epoch,
        signer,
        evidence,
        signature,
    };
    let cohort = Cont1003NativeCohort::new(&trust, &policy, &signed, &key);
    let generation_client=cohort.generation_client.clone();
    let mut external=cohort.primary.client();
    let anchor_trust = Cont975ExternalFence::anchor_trust();
    let mut secondary_external = cohort.secondary.client();
    let secondary_anchor_trust = Cont975ExternalFence::trust_for_seed(0x76);
    let registrar_external = external.clone();
    let registrar_secondary = secondary_external.clone();
    macro_rules! witness_pair {
        () => {[
            kernel_durability::IndependentSourceWitness979 { external: &mut external, trust: &anchor_trust },
            kernel_durability::IndependentSourceWitness979 { external: &mut secondary_external, trust: &secondary_anchor_trust },
        ]};
    }
    assert!(
        source
            .replication_native_source_birth_witness859(&signed)
            .unwrap()
    );
    assert!(source.replication_prepare_original_source_retirement968(&trust, &native_issue)
        .unwrap().is_some());
    assert!(source.replication_capture_original_source_owner_roster969(&trust, &native_issue)
        .unwrap().is_some());
    let (roster, current) = source.replication_original_source_owner_roster969(&native_issue)
        .unwrap().unwrap();
    assert!(current);
    let reader_cap = kernel_durability::ReplicationReaderCapability970 {
        reader: kernel_durability::ReplicaId::new(2),
        source: native_issue,
        birth_commitment: roster.birth_commitment,
        capability_id: kernel_auth::Sha256Digest([0x71; 32]),
    };
    let reader_evidence = kernel_durability::ReplicationPeerEvidence::ReaderCapability970(reader_cap);
    let reader_signature = installer_key.sign(&kernel_durability::replication_peer_evidence_signing_message(
        policy.cluster, policy.trust_epoch, installer, &reader_evidence,
    ).unwrap()).to_bytes();
    let signed_reader = kernel_durability::SignedReplicationPeerEvidence {
        trust_epoch: policy.trust_epoch, signer: installer,
        evidence: reader_evidence, signature: reader_signature,
    };
    fn copy_fixture_tree(from:&std::path::Path,to:&std::path::Path){
        std::fs::create_dir(to).unwrap();
        for entry in std::fs::read_dir(from).unwrap(){let entry=entry.unwrap();let dest=to.join(entry.file_name());
            if entry.file_type().unwrap().is_dir(){copy_fixture_tree(&entry.path(),&dest);}else{assert!(entry.file_type().unwrap().is_file());std::fs::copy(entry.path(),dest).unwrap();}}
    }
    let old_source=base.join("old-unprovisioned-source");
    if os_service.is_none(){copy_fixture_tree(&source_dir,&old_source);}
    // A real legacy application owns an exact pre-provisioning copy of the
    // original generation, under a root-controlled, dedicated namespace.
    let managed_legacy=if os_service.is_some(){
        use std::os::unix::fs::PermissionsExt;
        let gate=base.join("legacy-gate1024");let stale_gate=base.join("stale-gate1024");
        for path in [&base,&gate,&stale_gate]{if path!=&base{std::fs::create_dir(path).unwrap();}std::fs::set_permissions(path,std::fs::Permissions::from_mode(0o755)).unwrap();}
        let legacy=gate.join("database");let stale=stale_gate.join("database");
        for path in [&legacy,&stale]{copy_fixture_tree(&source_dir,path);
            assert!(std::process::Command::new("chown").args(["-R","61022:61022"]).arg(path).status().unwrap().success());}
        Some((legacy,stale))
    }else{None};
    let mut random_key=||{let mut seed=[0;32];random.read_exact(&mut seed).unwrap();let key=ed25519_dalek::SigningKey::from_bytes(&seed);seed.fill(0);key};
    let source_receiver=random_key();let source_custodian=random_key();let source_serializer=random_key();
    let mut invalid_source=signed.clone();invalid_source.signature[0]^=1;
    assert!(kd::TransportHistoricalSourcePin1025::for_signed_source(&source_dir,&policy,&trust,&invalid_source).is_err());
    let source_pin=kd::TransportHistoricalSourcePin1025::for_signed_source(&source_dir,&policy,&trust,&signed).unwrap();
    let source_pins=kd::TransportLanePins1014{cluster:policy.cluster.0,epoch:1,sender:2,membership_epoch:1,sender_key:installer_verifying,receiver_key:source_receiver.verifying_key().to_bytes(),custodian_key:source_custodian.verifying_key().to_bytes(),authority_key:source_serializer.verifying_key().to_bytes(),target_roster_commitment1019:source_pin.commitment()};
    let source_ledger=kd::TransportSequenceLedger1014::provision_historical_source1025(&base.join("source-ledger"),source_pins,source_serializer.clone(),source_pin).unwrap();
    let source_listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();let source_addr=source_listener.local_addr().unwrap();
    let mut source_server=kd::TcpTransportSequenceServer1014::new(source_listener,source_ledger);
    let source_stop=std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));let source_state=source_stop.clone();
    let source_worker=Worker{stop:source_stop,addr:source_addr,thread:Some(std::thread::spawn(move||while !source_state.load(std::sync::atomic::Ordering::Acquire){let _=source_server.serve_one();}))};
    let source_client=kd::TcpTransportSequenceClient1014{pins:source_pins,address:source_addr};
    let reader_frame=kd::ReplicationTransportFrame{cluster:policy.cluster,trust_epoch:1,sender:kd::ReplicaId::new(2),sequence:1,payload:kd::ReplicationTransportPayload::PeerEvidence(signed_reader.clone())};
    let reader_signature=installer_key.sign(&kd::replication_transport_signing_message(&reader_frame).unwrap()).to_bytes();
    let reader_transport=kd::SignedReplicationTransportFrame{frame:reader_frame,signature:reader_signature};
    assert!(source.commit_independent_replication_transport1023(&trust,&reader_transport,&source_client,&source_receiver).is_err());
    if !source_service {
        source.provision_independent_replication_lane1023(&source_client,&source_receiver).unwrap();
        source.commit_independent_replication_transport1023(&trust,&reader_transport,&source_client,&source_receiver).unwrap();
        source.commit_independent_replication_transport1023(&trust,&reader_transport,&source_client,&source_receiver).unwrap();
        assert!(source.record_authenticated_replication_peer_evidence563(&trust,signed_reader.clone()).is_err());
        assert_eq!(source_client.observe(&kd::TransportSequenceQuery1014::new(&source_pins,1,&source_receiver).unwrap()).unwrap().highwater,1);
    }

    if os_service.is_none() && !source_service {
        let restored=DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&old_source).unwrap();
        assert!(restored.provision_independent_replication_lane1023(&source_client,&source_receiver).is_err());
        assert!(restored.commit_independent_replication_transport1023(&trust,&reader_transport,&source_client,&source_receiver).is_err());
        println!("CONT1023 restored unprovisioned source cannot rejoin advanced independent ingress");
    }
    let expected=source.snapshot().unwrap();
    let expected_revision=expected.revision_id();
    let expected_image=expected.root().physical_direct_root().durable_physical_images324().unwrap();
    let physical=expected.root().physical_direct_root().relation(relation).unwrap();
    let expected_ids=physical.occurrence().occurrence_handles_in_logical_order().iter().map(|h|physical.physical_id(*h).unwrap()).collect::<Vec<_>>();
    assert!(expected_ids.iter().any(|id|id.generation>0));
    drop(expected);
    let mut bytes=Vec::new();
    let source_fixture=if source_service {
        let enrollment=kd::ReceiverWitnessEnrollment980::new(policy.cluster,&witness_pair!()).unwrap();
        let witness_keys=[0x75,0x76].map(|v|ed25519_dalek::SigningKey::from_bytes(&[v;32]).verifying_key().to_bytes());
        let views=[kd::WsfrWitness982{external:&external,trust:&anchor_trust,pinned_signer:witness_keys[0]},kd::WsfrWitness982{external:&secondary_external,trust:&secondary_anchor_trust,pinned_signer:witness_keys[1]}];
        let wsfr_source=kd::WsfrSource982::from_verified_original(&trust,&policy,&signed,key.verifying_key().to_bytes()).unwrap();
        assert!(kd::observe_witness_source1026(&views[..1],&enrollment,wsfr_source,&key,generation_client.pinned_authority_key()).is_err());
        assert!(kd::observe_witness_source1026(&views,&enrollment,wsfr_source,&installer_key,generation_client.pinned_authority_key()).is_err());
        assert!(kd::observe_witness_source1026(&views,&enrollment,wsfr_source,&key,[0x81;32]).is_err());
        let receipts=kd::observe_witness_source1026(&views,&enrollment,wsfr_source,&key,generation_client.pinned_authority_key()).unwrap();
        assert!(receipts.iter().all(|r|r.phase==kd::WsfrPhase982::Open&&r.live_intents==0));
        drop(source);
        let fixture=Cont1026SourceFixture::new(&base,&source_root,&signed,&key,&source_receiver,&source_client,
            registrar_external.endpoint976(),registrar_secondary.endpoint976(),cohort.generation_address,generation_client.pinned_authority_key());
        let process=fixture.spawn("provision",source_client.address);
        assert_eq!(fixture.request(&process,b'S',None),[1]);
        assert_eq!(fixture.request(&process,b'E',Some(&reader_transport)),[0]);
        assert_eq!(fixture.request(&process,b'O',Some(&reader_transport)),[1]);
        assert_eq!(fixture.request(&process,b'O',Some(&reader_transport)),[1]);
        assert_eq!(source_client.observe(&kd::TransportSequenceQuery1014::new(&source_pins,1,&source_receiver).unwrap()).unwrap().highwater,1);
        assert!(kd::SourceCustody1011::acquire(&source_dir).is_err());
        let lock=std::fs::OpenOptions::new().read(true).write(true).open(source_dir.join(".cfmd-durability.lock")).unwrap();
        assert!(lock.try_lock().is_err());drop(lock);
        let mut reply=fixture.request(&process,b'E',Some(&reader_transport));assert_eq!(reply.pop(),Some(1));assert!(!reply.is_empty());bytes=reply;
        assert_eq!(fixture.request(&process,b'E',Some(&reader_transport)),[0]);
        assert_eq!(fixture.request(&process,b'L',Some(&reader_transport)),[1]);
        assert_eq!(fixture.request(&process,b'F',None),[0]);
        drop(process);
        let process=fixture.spawn("serve",source_client.address);
        assert_eq!(fixture.request(&process,b'S',None),[1]);
        assert_eq!(fixture.request(&process,b'E',Some(&reader_transport)),[0]);
        drop(process);
        let restored=DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&old_source).unwrap();
        assert!(restored.provision_independent_replication_lane1023(&source_client,&source_receiver).is_err());
        assert!(restored.commit_independent_replication_transport1023(&trust,&reader_transport,&source_client,&source_receiver).is_err());drop(restored);
        println!("CONT1026 original source lifetime custody, old writer exclusion, independent reader admission, native wire export and cold reattach PASS");
        Some(fixture)
    }else{
        source.replication_write_native_generation_wire914(&native_issue,&signed_reader,
            cont985_source_session(&trust,&policy,&signed,&key,&registrar_external,&registrar_secondary,&generation_client),&mut bytes).unwrap();
        drop(source);None
    };
    let frame=kd::ReplicationTransportFrame{cluster:policy.cluster,trust_epoch:1,sender:kd::ReplicaId::new(1),sequence:1,payload:kd::ReplicationTransportPayload::PeerEvidence(signed.clone())};
    let signature=key.sign(&kd::replication_transport_signing_message(&frame).unwrap()).to_bytes();
    let signed_frame=kd::SignedReplicationTransportFrame{frame,signature};
    let (_,receiver_registry,_,_,receiver_root)=scan_runtime_bundle(909_001,909_001,&[7,7,9]);
    let custody_root=if os_service.is_some() {let path=base.join("custody");std::fs::create_dir(&path).unwrap();path}else{base.clone()};
    let authority_dir=custody_root.join("authority");std::fs::create_dir(&authority_dir).unwrap();
    let full=DurableRuntime::create(receiver_root,&authority_dir,&receiver_registry).unwrap();full.checkpoint().unwrap();
    let authority=full.into_rowless_authority().unwrap();
    authority.install_replication_membership562(kd::ReplicationMembershipChange{next:kd::ReplicationMembership{epoch:1,members:[kd::ReplicaId::new(1),kd::ReplicaId::new(2)].into_iter().collect(),quorum_size:2},acknowledged_by_previous:BTreeSet::new()}).unwrap();
    authority.install_replication_peer_auth_policy563(policy.clone(),&trust).unwrap();
    authority.durably_pin_receiver_witness_enrollment980(&witness_pair!(),policy.cluster).unwrap();
    let enrollment=kd::ReceiverWitnessEnrollment980::new(policy.cluster,&witness_pair!()).unwrap();
    let wkeys=[0x75,0x76].map(|v|ed25519_dalek::SigningKey::from_bytes(&[v;32]).verifying_key().to_bytes());
    let mut new_key=||{let mut seed=[0;32];random.read_exact(&mut seed).unwrap();let key=ed25519_dalek::SigningKey::from_bytes(&seed);seed.fill(0);key};
    let reader_key=new_key();let receiver_key=new_key();let custodian_key=new_key();let serializer_key=new_key();
    let target=custody_root.join("target");
    let admin=kd::TransportTargetPins1019::for_local_target1021(kd::WsfrTargetEvidencePins1014{
        source:kd::WsfrSource982::from_verified_original(&trust,&policy,&signed,key.verifying_key().to_bytes()).unwrap(),
        enrollment:enrollment.commitment(),principal:reader_key.verifying_key().to_bytes(),generation_authority:generation_client.pinned_authority_key(),witness_keys:wkeys.to_vec()},&authority_dir,&target).unwrap();
    let pins=kd::TransportLanePins1014{cluster:policy.cluster.0,epoch:1,sender:1,membership_epoch:1,sender_key:key.verifying_key().to_bytes(),receiver_key:receiver_key.verifying_key().to_bytes(),custodian_key:custodian_key.verifying_key().to_bytes(),authority_key:serializer_key.verifying_key().to_bytes(),target_roster_commitment1019:kd::TransportTargetPins1019::roster_commitment(std::slice::from_ref(&admin)).unwrap()};
    let ledger_path=base.join("ledger");
    let mut managed_spec=None;
    let ledger=if let Some((legacy,stale))=&managed_legacy{
        use std::os::unix::fs::PermissionsExt;
        let spec=kd::ManagedCutoverSpec1024::for_receiver(&pins,&admin,legacy,&signed_frame).unwrap();
        let mut old=cont1024_spawn_legacy(legacy,&target,"hold");
        old.wait_ready();
        let mut ledger=kd::TransportSequenceLedger1014::provision_managed_target1024(&ledger_path,pins,serializer_key.clone(),vec![admin.clone()],spec.clone(),legacy).unwrap();
        assert!(ledger.try_drain_managed_target1024().is_err(),"legacy runtime must still own its real writer lock");
        assert_eq!(std::fs::metadata(legacy.parent().unwrap()).unwrap().permissions().mode()&0o777,0o700);
        assert!(!ledger_path.join("managed-cutover-drained1024").exists());
        assert_eq!(cont1024_observe_once(ledger,pins,&receiver_key).phase,kd::ManagedCutoverPhase1024::Closing);
        // Independent serializer restart while the old process still owns its
        // storage: it must neither provision again nor become Drained.
        assert!(kd::TransportSequenceLedger1014::open_with_targets1019(&ledger_path,pins,serializer_key.clone(),vec![admin.clone()]).is_err());
        let mut ledger=kd::TransportSequenceLedger1014::open_managed_target1024(&ledger_path,pins,serializer_key.clone(),vec![admin.clone()],spec.clone(),legacy).unwrap();
        assert!(ledger.try_drain_managed_target1024().is_err());
        cont1024_spawn_legacy(legacy,&target,"denied").finish(false);
        old.finish(true);
        // A changed retained native tail must not be discarded by activation.
        // This is a fixture-only modification; the original source is untouched.
        let causal=legacy.join(format!("causal-{:020}.cfna",native_issue.source_generation));
        let exact=std::fs::read(&causal).unwrap();let mut bad=exact.clone();bad.push(0x73);
        std::fs::write(&causal,&bad).unwrap();assert!(ledger.try_drain_managed_target1024().is_err());
        assert!(!ledger_path.join("managed-cutover-drained1024").exists());std::fs::write(&causal,&exact).unwrap();
        ledger.try_drain_managed_target1024().unwrap();ledger.try_drain_managed_target1024().unwrap();
        assert_eq!(cont1024_observe_once(ledger,pins,&receiver_key).phase,kd::ManagedCutoverPhase1024::Drained);
        let ledger=kd::TransportSequenceLedger1014::open_managed_target1024(&ledger_path,pins,serializer_key.clone(),vec![admin.clone()],spec.clone(),legacy).unwrap();
        assert_eq!(spec.legacy_uid(),61022);assert!(stale.is_dir());
        managed_spec=Some(spec);
        println!("CONT1024 actual legacy process, durable Closing restart, pathname denial, exact native-tail drain, independent Drained restart PASS");
        ledger
    }else{kd::TransportSequenceLedger1014::provision_with_targets1019(&ledger_path,pins,serializer_key.clone(),vec![admin.clone()]).unwrap()};
    let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();let addr=listener.local_addr().unwrap();
    let mut server=kd::TcpTransportSequenceServer1014::new(listener,ledger);
    struct Worker{stop:std::sync::Arc<std::sync::atomic::AtomicBool>,addr:std::net::SocketAddr,thread:Option<std::thread::JoinHandle<()>>}
    impl Drop for Worker {fn drop(&mut self){self.stop.store(true,std::sync::atomic::Ordering::Release);let _=std::net::TcpStream::connect(self.addr);if let Some(t)=self.thread.take(){let _=t.join();}}}
    let stop=std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));let state=stop.clone();
    let worker=Worker{stop,addr,thread:Some(std::thread::spawn(move||while !state.load(std::sync::atomic::Ordering::Acquire){let _=server.serve_one();}))};
    let client=kd::TcpTransportSequenceClient1014{pins,address:addr};
    if let Some(crash)=os_service {
        drop(source_worker);
        cont1022_run_os_service(authority,&base,&custody_root,&bytes,&signed_frame,&policy,&key.verifying_key().to_bytes(),&installer_verifying,&reader_key,&receiver_key,&custodian_key,pins,&admin,addr,cohort.primary.address,cohort.secondary.address,cohort.generation_address,generation_client.pinned_authority_key(),crash);
        let (legacy,stale)=managed_legacy.as_ref().unwrap();let spec=managed_spec.unwrap();
        let active=client.observe_managed_target1024(&kd::TransportSequenceQuery1014::new(&pins,1,&receiver_key).unwrap()).unwrap();
        assert_eq!(active.phase,kd::ManagedCutoverPhase1024::Active);assert_eq!(active.spec,spec);
        cont1024_spawn_legacy(legacy,&target,"denied").finish(false);
        cont1024_spawn_legacy(stale,&target,"copy").finish(false);
        // Ordinary old copies can have local writes, but cannot take over the
        // managed physical resource or its independently pinned activation.
        drop(worker);
        let replacement=kd::ManagedCutoverSpec1024::for_receiver(&pins,&admin,stale,&signed_frame).unwrap();
        assert_ne!(replacement,spec);
        assert!(kd::TransportSequenceLedger1014::open_managed_target1024(&ledger_path,pins,serializer_key.clone(),vec![admin.clone()],replacement.clone(),stale).is_err());
        // The divergent, locally writable old snapshot is also rejected by
        // original-generation equivalence if independently tested for drain.
        let mut divergent=kd::TransportSequenceLedger1014::provision_managed_target1024(&base.join("divergent-ledger1024"),pins,serializer_key.clone(),vec![admin.clone()],replacement,stale).unwrap();
        assert!(divergent.try_drain_managed_target1024().is_err());drop(divergent);
        let drain_path=ledger_path.join("managed-cutover-drained1024");let exact=std::fs::read(&drain_path).unwrap();let mut bad=exact.clone();bad[10]^=1;
        std::fs::write(&drain_path,&bad).unwrap();
        assert!(kd::TransportSequenceLedger1014::open_managed_target1024(&ledger_path,pins,serializer_key.clone(),vec![admin.clone()],spec.clone(),legacy).is_err());
        std::fs::remove_file(&drain_path).unwrap();
        assert!(kd::TransportSequenceLedger1014::open_managed_target1024(&ledger_path,pins,serializer_key.clone(),vec![admin.clone()],spec.clone(),legacy).is_err());
        std::fs::write(&drain_path,&exact).unwrap();
        assert!(kd::TransportSequenceLedger1014::open_with_targets1019(&ledger_path,pins,serializer_key.clone(),vec![admin.clone()]).is_err());
        let ledger=kd::TransportSequenceLedger1014::open_managed_target1024(&ledger_path,pins,serializer_key,vec![admin.clone()],spec.clone(),legacy).unwrap();
        let reopened=cont1024_observe_once(ledger,pins,&receiver_key);assert_eq!(reopened.phase,kd::ManagedCutoverPhase1024::Active);assert_eq!(reopened.committed_head,active.committed_head);assert_eq!(reopened.spec,spec);
        cont1024_spawn_legacy(legacy,&target,"denied").finish(false);
        println!("CONT1024 Active restart exact, missing/corrupt drain denied, old path denied and divergent copy unable to rebind/activate PASS");
        drop(cohort);std::fs::remove_dir_all(base).unwrap();return;
    }
    assert!(kd::StrictTargetCustodian1020::new(client.clone(),vec![admin.clone()],receiver_key.clone(),custodian_key.clone(),vec![]).is_err());
    let custodian=kd::StrictTargetCustodian1020::new(client.clone(),vec![admin.clone()],receiver_key.clone(),custodian_key,vec![reader_key]).unwrap();
    assert!(custodian.require_managed_cutover1024(&authority_dir,&target,&signed_frame,None,61021,false).is_err());
    authority.provision_strict_native_target1021(&custodian).unwrap();
    let journal=base.join("owner");std::fs::create_dir(&journal).unwrap();
    let grant=[0xA1;32];let mut ingress=kd::ReplicationTransportIngress::new();let mut invalid=std::io::Cursor::new(&bytes);
    let early_witnesses=[kd::WsfrWitness982{external:&external,trust:&anchor_trust,pinned_signer:wkeys[0]},kd::WsfrWitness982{external:&secondary_external,trust:&secondary_anchor_trust,pinned_signer:wkeys[1]}];
    assert!(authority.resume_strict_native_serving1023(&custodian,&early_witnesses,&enrollment,grant,&journal,&generation_client,&target,&trust,&policy,&signed_frame).is_err());
    let wrong_target=base.join("wrong-target");
    assert!(authority.receive_strict_native_checkpoint_wire1021(&custodian,grant,&journal,&generation_client,&mut invalid,&wrong_target,&trust,&policy,&signed_frame,&mut ingress,&mut witness_pair!()).is_err());
    assert_eq!(invalid.position(),0);assert!(!wrong_target.exists());assert!(!journal.join("request.wgj1").exists());
    let mut forged=signed_frame.clone();forged.signature[0]^=1;
    assert!(authority.receive_strict_native_checkpoint_wire1021(&custodian,grant,&journal,&generation_client,&mut invalid,&target,&trust,&policy,&forged,&mut ingress,&mut witness_pair!()).is_err());
    assert_eq!(invalid.position(),0);assert!(!target.exists());assert!(!journal.join("request.wgj1").exists());
    let receiver=authority.receive_strict_native_checkpoint_wire1021(&custodian,grant,&journal,&generation_client,&mut std::io::Cursor::new(bytes),&target,&trust,&policy,&signed_frame,&mut ingress,&mut witness_pair!()).unwrap();
    let assert_runtime=|runtime:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>|{
        let actual=runtime.snapshot().unwrap();assert_eq!(actual.revision_id(),expected_revision);
        assert_eq!(actual.root().physical_direct_root().durable_physical_images324().unwrap(),expected_image);
        let physical=actual.root().physical_direct_root().relation(relation).unwrap();
        assert_eq!(physical.occurrence().occurrence_handles_in_logical_order().iter().map(|h|physical.physical_id(*h).unwrap()).collect::<Vec<_>>(),expected_ids);
    };
    assert_runtime(&receiver);drop(receiver);
    #[cfg(target_os="linux")]
    {
        let ack_target=base.join("ack-target-material");copy_fixture_tree(&target,&ack_target);
        // An actual, independently registered target-side read grant without
        // completion is deliberately retained in the negative retirement case.
        let stalled=stalled_read.then(||cont984_wire_session(&trust,&policy,&signed,key.verifying_key().to_bytes(),&registrar_external,&registrar_secondary,&generation_client));
        cont1025_exercise_historical_ack(&base,&source_dir,&ack_target,&old_source,&trust,&policy,&signed,&key.verifying_key().to_bytes(),&installer_key,&source_receiver,&source_client,source_fixture.as_ref(),&reader_transport,stalled_read);
        drop(stalled);
        if stalled_read {
            let enrollment=kd::ReceiverWitnessEnrollment980::new(policy.cluster,&witness_pair!()).unwrap();
            let views=[kd::WsfrWitness982{external:&external,trust:&anchor_trust,pinned_signer:wkeys[0]},kd::WsfrWitness982{external:&secondary_external,trust:&secondary_anchor_trust,pinned_signer:wkeys[1]}];
            let wsfr_source=kd::WsfrSource982::from_verified_original(&trust,&policy,&signed,key.verifying_key().to_bytes()).unwrap();
            let receipts=kd::observe_witness_source1026(&views,&enrollment,wsfr_source,&key,generation_client.pinned_authority_key()).unwrap();
            assert!(receipts.iter().all(|r|r.phase==kd::WsfrPhase982::Frozen&&r.live_intents==1));
            println!("CONT1026 exact known local Release cannot retire with one independently live read; Drop does not clear intent PASS");
        }
    }
    if source_service {
        drop(authority);drop(worker);drop(source_worker);drop(cohort);std::fs::remove_dir_all(base).unwrap();
        return;
    }
    drop(source_worker);
    #[cfg(target_os="linux")]
    {
        let ledger_path=base.join("source-ledger");
        let last=ledger_path.join("event-00000000000000000003.bin");
        let exact=std::fs::read(&last).unwrap();let mut bad=exact.clone();*bad.last_mut().unwrap()^=1;
        std::fs::write(&last,&bad).unwrap();
        assert!(kd::TransportSequenceLedger1014::open_historical_source1025(&ledger_path,source_pins,source_serializer.clone(),source_pin).is_err());
        std::fs::write(&last,&exact).unwrap();
        assert!(kd::TransportSequenceLedger1014::open(&ledger_path,source_pins,source_serializer.clone()).is_err());
        let ledger=kd::TransportSequenceLedger1014::open_historical_source1025(&ledger_path,source_pins,source_serializer,source_pin).unwrap();drop(ledger);
    }
    let blocked=DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&target).err().expect("strict target must not open generically");
    assert!(format!("{blocked:?}").contains("strict target requires custodian serving admission"));
    let blocked=DurableRuntime::open(&target).err().expect("strict target must not open through full recovery");
    assert!(format!("{blocked:?}").contains("strict target requires custodian serving admission"));
    let query=kd::TransportSequenceQuery1014::new(&pins,1,&receiver_key).unwrap();let observed=client.observe(&query).unwrap();
    assert_eq!(observed.record.as_ref().unwrap().phase,kd::TransportSequencePhase1014::TargetCommitted);
    assert!(observed.prepared1016().is_some());observed.verify_retained_target1019(&query,&pins,&[admin]).unwrap();
    assert!(journal.join("completion.wxc1").exists());assert!(journal.join("release.cw98").exists());
    for k in wkeys{assert!(journal.join(format!("release-{}.receipt",cont909_hex(&k))).exists());}
    drop(authority);
    let authority=DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&authority_dir).unwrap();
    assert_eq!(authority.replication_transport_committed_sequence913(1,kd::ReplicaId::new(1)),Some(1));
    let witnesses=[kd::WsfrWitness982{external:&external,trust:&anchor_trust,pinned_signer:wkeys[0]},kd::WsfrWitness982{external:&secondary_external,trust:&secondary_anchor_trust,pinned_signer:wkeys[1]}];
    let marker=target.join(".cfmd-strict-target1022");let exact_marker=std::fs::read(&marker).unwrap();
    let mut altered=exact_marker.clone();altered[5]^=1;std::fs::write(&marker,altered).unwrap();
    assert!(authority.recover_strict_native_checkpoint1021(&custodian,&witnesses,&enrollment,grant,&journal,&generation_client,&target,&trust,&policy,&signed_frame,None).is_err());
    std::fs::remove_file(&marker).unwrap();
    assert!(authority.recover_strict_native_checkpoint1021(&custodian,&witnesses,&enrollment,grant,&journal,&generation_client,&target,&trust,&policy,&signed_frame,None).is_err());
    std::fs::write(&marker,&exact_marker).unwrap();
    for _ in 0..2 {let reopened=authority.recover_strict_native_checkpoint1021(&custodian,&witnesses,&enrollment,grant,&journal,&generation_client,&target,&trust,&policy,&signed_frame,None).unwrap();assert_runtime(&reopened);drop(reopened);}
    let resume=||authority.resume_strict_native_serving1023(&custodian,&witnesses,&enrollment,grant,&journal,&generation_client,&target,&trust,&policy,&signed_frame);
    let receipt_path=journal.join(format!("release-{}.receipt",cont909_hex(&wkeys[0])));
    let exact_receipt=std::fs::read(&receipt_path).unwrap();
    std::fs::remove_file(&receipt_path).unwrap();
    assert!(resume().is_err());assert!(!receipt_path.exists(),"serving must not repair Release");
    let mut bad_receipt=exact_receipt.clone();bad_receipt[5]^=1;std::fs::write(&receipt_path,bad_receipt).unwrap();
    assert!(resume().is_err());std::fs::write(&receipt_path,&exact_receipt).unwrap();
    let serving=resume().unwrap();assert_runtime(&serving);
    let next=RevisionId::new(expected_revision.raw()+1);
    let delta=scan_delta(relation,&[13],&[9],&context,&registry);
    serving.commit_relation_data(ClientTransactionId::new(909_003),&[RevisionRelationMutation{relation,delta:&delta,object_field_writes:&[],authorization:kd::DurableRelationAuthorization::default()}],next).unwrap();
    let after=serving.snapshot().unwrap();assert_eq!(after.revision_id(),next);
    let mutated_image=after.root().physical_direct_root().durable_physical_images324().unwrap();drop(after);
    drop(serving);
    assert!(authority.recover_strict_native_checkpoint1021(&custodian,&witnesses,&enrollment,grant,&journal,&generation_client,&target,&trust,&policy,&signed_frame,None).is_err(),"transfer repair must not accept changed initial image");
    let serving=resume().unwrap();let after=serving.snapshot().unwrap();assert_eq!(after.revision_id(),next);
    assert_eq!(after.root().physical_direct_root().durable_physical_images324().unwrap(),mutated_image);drop(after);
    assert!(serving.release_causal_history_rowless938().is_err(),"original serving lineage must not be discarded");
    serving.checkpoint_rowless458().unwrap();drop(serving);
    let serving=resume().unwrap();let after=serving.snapshot().unwrap();assert_eq!(after.revision_id(),next);
    assert_eq!(after.root().physical_direct_root().durable_physical_images324().unwrap(),mutated_image);drop(after);drop(serving);
    let mut corrupt=exact_marker.clone();corrupt[5]^=1;std::fs::write(&marker,corrupt).unwrap();assert!(resume().is_err());
    std::fs::remove_file(&marker).unwrap();assert!(resume().is_err());std::fs::write(&marker,&exact_marker).unwrap();
    assert!(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&target).is_err());
    assert_eq!(client.observe(&kd::TransportSequenceQuery1014::new(&pins,1,&receiver_key).unwrap()).unwrap().record,observed.record);
    drop(worker);assert!(resume().is_err(),"cold serving requires online independent authority");
    drop(authority);drop(cohort);std::fs::remove_dir_all(base).unwrap();
    println!("CONT1021 actual strict Plan/Gamma/Bag transfer, cold reopen and two idempotent recoveries PASS; CONT1023 independent serving admission, native mutation/WAL recovery/checkpoint recovery, receipt/marker/authority denial PASS");
}

#[cfg(target_os="linux")]
fn cont1024_observe_once(ledger:kernel_durability::TransportSequenceLedger1014,pins:kernel_durability::TransportLanePins1014,receiver:&ed25519_dalek::SigningKey)->kernel_durability::ManagedCutoverObservation1024{
    use kernel_durability as kd;
    let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();let address=listener.local_addr().unwrap();
    let mut server=kd::TcpTransportSequenceServer1014::new(listener,ledger);
    let thread=std::thread::spawn(move||server.serve_one().unwrap());
    let observation=kd::TcpTransportSequenceClient1014{pins,address}.observe_managed_target1024(&kd::TransportSequenceQuery1014::new(&pins,1,receiver).unwrap()).unwrap();
    thread.join().unwrap();observation
}

#[cfg(target_os="linux")]
struct Cont1024LegacyProcess{child:std::process::Child,output:std::io::BufReader<std::process::ChildStdout>}
#[cfg(target_os="linux")]
impl Cont1024LegacyProcess{
    fn wait_ready(&mut self){use std::io::BufRead;let mut line=String::new();loop{line.clear();assert_ne!(self.output.read_line(&mut line).unwrap(),0,"old process exited before lock");print!("{line}");if line.contains("CONT1024 legacy runtime owns writer lock"){break;}}}
    fn finish(mut self,release:bool){use std::io::{Read,Write};if release{self.child.stdin.as_mut().unwrap().write_all(b"X").unwrap();}drop(self.child.stdin.take());let mut output=String::new();self.output.read_to_string(&mut output).unwrap();let status=self.child.wait().unwrap();println!("{output}");assert!(status.success(),"legacy child {status}");}
}
#[cfg(target_os="linux")]
impl Drop for Cont1024LegacyProcess{fn drop(&mut self){let _=self.child.kill();let _=self.child.wait();}}
#[cfg(target_os="linux")]
fn cont1024_spawn_legacy(path:&std::path::Path,target:&std::path::Path,mode:&str)->Cont1024LegacyProcess{
    use std::os::unix::process::CommandExt;
    let (binary,test)=if let Some(host)=std::env::var_os("C1023_HOST_TEST_BINARY"){(std::path::PathBuf::from(host),"cont1024_legacy_host_child")}else{(std::env::current_exe().unwrap(),"tests::cont1024_legacy_writer_child")};
    let mut child=std::process::Command::new(binary).args(["--exact",test,"--ignored","--nocapture","--test-threads=1"])
        .uid(61022).gid(61022).env_clear().env("C1024_LEGACY",path).env("C1024_TARGET",target).env("C1024_MODE",mode)
        .stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::inherit()).spawn().unwrap();
    let output=std::io::BufReader::new(child.stdout.take().unwrap());Cont1024LegacyProcess{child,output}
}
#[cfg(target_os="linux")]
#[test]
#[ignore="legacy runtime child of managed receiver cutover fixture"]
fn cont1024_legacy_writer_child(){
    use std::io::{Read,Write};
    let path=std::path::PathBuf::from(std::env::var_os("C1024_LEGACY").unwrap());let target=std::path::PathBuf::from(std::env::var_os("C1024_TARGET").unwrap());
    let mode=std::env::var("C1024_MODE").unwrap();
    if mode=="denied"{assert!(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&path).is_err());assert!(DurableRuntime::open(&path).is_err());assert!(std::fs::OpenOptions::new().write(true).open(path.join(".cfmd-durability.lock")).is_err());return;}
    let runtime=DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&path).unwrap();assert_eq!(runtime.snapshot().unwrap().revision_id(),RevisionId::new(909_002));
    if mode=="hold"{println!("CONT1024 legacy runtime owns writer lock");std::io::stdout().flush().unwrap();let mut b=[0];std::io::stdin().read_exact(&mut b).unwrap();assert_eq!(b,[b'X']);drop(runtime);return;}
    assert_eq!(mode,"copy");assert!(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&target).is_err());
    let (context,registry,relation,_,_)=scan_runtime_bundle(909_001,909_001,&[7,7,9]);let delta=scan_delta(relation,&[23],&[11],&context,&registry);
    runtime.commit_relation_data(ClientTransactionId::new(909_003),&[RevisionRelationMutation{relation,delta:&delta,object_field_writes:&[],authorization:kernel_durability::DurableRelationAuthorization::default()}],RevisionId::new(909_003)).unwrap();
    assert_eq!(runtime.snapshot().unwrap().revision_id(),RevisionId::new(909_003));println!("CONT1024 unrelated copy local write, canonical target denied");
}

#[cfg(target_os="linux")]
fn cont1022_run_os_service(old_authority:DurableRuntime<kernel_revision::RowlessRevisionCandidate>,base:&std::path::Path,root:&std::path::Path,bytes:&[u8],frame:&kernel_durability::SignedReplicationTransportFrame,
    policy:&kernel_durability::ReplicationPeerAuthPolicy,origin:&[u8;32],installer:&[u8;32],reader:&ed25519_dalek::SigningKey,
    receiver:&ed25519_dalek::SigningKey,custodian:&ed25519_dalek::SigningKey,pins:kernel_durability::TransportLanePins1014,
    admin:&kernel_durability::TransportTargetPins1019,upstream:std::net::SocketAddr,witness1:std::net::SocketAddr,witness2:std::net::SocketAddr,
    generation:std::net::SocketAddr,generation_key:[u8;32],crash:bool) {
    use kernel_durability as kd;
    use std::io::{Read,Write};
    use std::os::unix::{fs::PermissionsExt,process::CommandExt};
    use std::sync::{Arc,atomic::{AtomicBool,Ordering}};
    use std::time::{Duration,Instant};
    const OWNER:u32=61021;const CLIENT:u32=61022;
    assert!(std::fs::read_to_string("/proc/self/status").unwrap().lines().any(|l|l.starts_with("Uid:\t0\t0\t0\t0")),"root is required for this explicit fixture");
    let set_mode=|path:&std::path::Path,mode|std::fs::set_permissions(path,std::fs::Permissions::from_mode(mode)).unwrap();
    set_mode(base,0o755);set_mode(root,0o700);set_mode(&root.join("authority"),0o700);
    std::fs::create_dir(root.join("owner")).unwrap();set_mode(&root.join("owner"),0o700);
    let mut seeds=Vec::new();for k in [reader,receiver,custodian]{seeds.extend_from_slice(&k.to_bytes());}
    std::fs::write(root.join("keys"),&seeds).unwrap();seeds.fill(0);set_mode(&root.join("keys"),0o600);
    std::fs::write(root.join("frame"),kd::encode_signed_replication_transport_frame(frame).unwrap()).unwrap();set_mode(&root.join("frame"),0o600);
    std::fs::write(base.join("wire"),bytes).unwrap();set_mode(&base.join("wire"),0o644);
    let socket_dir=base.join("socket");std::fs::create_dir(&socket_dir).unwrap();set_mode(&socket_dir,0o755);
    let socket=socket_dir.join("custody.sock");
    assert!(std::process::Command::new("chown").args(["-R",&format!("{OWNER}:{OWNER}")]).arg(root).arg(&socket_dir).status().unwrap().success());

    // Intercept only the first actual observation, before the upstream ledger
    // sees it. The service is killed while its published directory exists.
    let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();let proxy_addr=listener.local_addr().unwrap();
    let stop=Arc::new(AtomicBool::new(false));let stopped=stop.clone();
    let (seen_tx,seen_rx)=std::sync::mpsc::sync_channel(1);let (resume_tx,resume_rx)=std::sync::mpsc::sync_channel(1);
    let proxy=std::thread::spawn(move||{
        let mut first=crash;
        while !stopped.load(Ordering::Acquire){
            let (mut from,_)=listener.accept().unwrap();
            from.set_read_timeout(Some(Duration::from_secs(10))).unwrap();from.set_write_timeout(Some(Duration::from_secs(10))).unwrap();
            let mut b=Vec::new();if (&mut from).take(128*1024).read_to_end(&mut b).is_err()||b.is_empty(){continue;}
            if first&&b.starts_with(b"TSO9") {first=false;seen_tx.send(()).unwrap();let _=resume_rx.recv_timeout(Duration::from_secs(60));continue;}
            let Ok(mut to)=std::net::TcpStream::connect(upstream)else{continue};
            to.set_read_timeout(Some(Duration::from_secs(10))).unwrap();to.set_write_timeout(Some(Duration::from_secs(10))).unwrap();
            if to.write_all(&b).is_err()||to.shutdown(std::net::Shutdown::Write).is_err(){continue;}
            let mut response=Vec::new();if to.read_to_end(&mut response).is_ok(){let _=from.write_all(&response);}
        }
    });
    struct ProxyGuard{stop:Arc<AtomicBool>,addr:std::net::SocketAddr,resume:std::sync::mpsc::SyncSender<()>,join:Option<std::thread::JoinHandle<()>>}
    impl Drop for ProxyGuard{fn drop(&mut self){self.stop.store(true,Ordering::Release);let _=self.resume.try_send(());let _=std::net::TcpStream::connect(self.addr);if let Some(j)=self.join.take(){let _=j.join();}}}
    let proxy_guard=ProxyGuard{stop,addr:proxy_addr,resume:resume_tx,join:Some(proxy)};
    struct ChildGuard(std::process::Child);
    impl Drop for ChildGuard{fn drop(&mut self){let _=self.0.kill();let _=self.0.wait();}}
    let exe=std::env::current_exe().unwrap();
    let spawn=|provision:bool,mode:&str|{
        let log=std::fs::File::create(base.join(if mode.is_empty(){if provision{"custody-first.log"}else{"custody-restarted.log"}}else{mode})).unwrap();
        let (binary,test)=if mode.starts_with("cont1023-host-") {(std::path::PathBuf::from(std::env::var_os("C1023_HOST_TEST_BINARY").unwrap()),"cont1023_host_child")}else{(exe.clone(),"tests::cont1022_custody_child")};
        let child=std::process::Command::new(binary).args(["--exact",test,"--ignored","--nocapture","--test-threads=1"])
            .uid(OWNER).gid(OWNER).env_clear().env("C1022_ROOT",root).env("C1022_SOCKET",&socket)
            .env("C1022_ORIGIN",cont909_hex(origin)).env("C1022_INSTALLER",cont909_hex(installer)).env("C1022_CLUSTER",cont909_hex(&policy.cluster.0))
            .env("C1022_AUTH_KEY",cont909_hex(&pins.authority_key)).env("C1022_ROSTER",cont909_hex(&pins.target_roster_commitment1019))
            .env("C1022_GENERATION_KEY",cont909_hex(&generation_key)).env("C1022_SERIALIZER",proxy_addr.to_string())
            .env("C1022_W1",witness1.to_string()).env("C1022_W2",witness2.to_string()).env("C1022_GENERATION",generation.to_string())
            .env("C1022_PROVISION",if provision{"1"}else{"0"}).env("C1023_SERVING_MODE",mode).stdout(log.try_clone().unwrap()).stderr(log).spawn().unwrap();
        ChildGuard(child)
    };
    let wait_ready=|child:&mut ChildGuard,provision:bool|{
        let start=Instant::now();while !std::fs::symlink_metadata(&socket).is_ok_and(|m|m.permissions().mode()&0o777==0o666){if let Some(status)=child.0.try_wait().unwrap(){panic!("custodian exited {status}: {}",std::fs::read_to_string(base.join(if provision{"custody-first.log"}else{"custody-restarted.log"})).unwrap());}assert!(start.elapsed()<Duration::from_secs(30),"custodian not ready");std::thread::sleep(Duration::from_millis(20));}
    };
    let mut service=spawn(true,"");
    let start=Instant::now();
    while !std::fs::read_to_string(base.join("custody-first.log")).is_ok_and(|s|s.contains("CONT1023 opening custody authority")) {
        assert!(service.0.try_wait().unwrap().is_none());assert!(start.elapsed()<Duration::from_secs(30));std::thread::sleep(Duration::from_millis(10));
    }
    let locked=std::fs::OpenOptions::new().read(true).write(true).open(root.join("authority/.cfmd-durability.lock")).unwrap();
    assert!(locked.try_lock().is_err());assert!(!socket.exists());
    drop(old_authority);wait_ready(&mut service,true);
    println!("CONT1023 old authority ownership drained before custody open");
    let call=|op:&str,pid:u32|{
        std::process::Command::new(&exe).args(["--exact","tests::cont1022_client_child","--ignored","--nocapture","--test-threads=1"])
            .uid(CLIENT).gid(CLIENT).env_clear().env("C1022_ROOT",root).env("C1022_SOCKET",&socket).env("C1022_WIRE",base.join("wire"))
            .env("C1022_PID",pid.to_string()).env("C1022_OP",op).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().unwrap()
    };
    let check=|child:std::process::Child|{let out=child.wait_with_output().unwrap();assert!(out.status.success(),"{} {}",String::from_utf8_lossy(&out.stdout),String::from_utf8_lossy(&out.stderr));};
    check(call("status-denied",service.0.id()));check(call("unknown",service.0.id()));
    let remote=kd::TcpTransportSequenceClient1014{address:upstream,pins};let query=||kd::TransportSequenceQuery1014::new(&pins,1,receiver).unwrap();
    let target=root.join("target");
    if crash {
    let transfer=call("transfer-interrupted",service.0.id());
    seen_rx.recv_timeout(Duration::from_secs(45)).expect("no observation reached proxy");
    assert!(target.is_dir());
    let blocked=DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&target).err().unwrap();assert!(format!("{blocked:?}").contains("strict target requires custodian serving admission"));
    let blocked=DurableRuntime::open(&target).err().unwrap();assert!(format!("{blocked:?}").contains("strict target requires custodian serving admission"));
    let before=remote.observe(&query()).unwrap();assert_eq!(before.highwater,0);assert_eq!(before.record.as_ref().unwrap().phase,kd::TransportSequencePhase1014::Prepared);
    assert!(!root.join("owner/release.cw98").exists());
    assert_eq!(remote.observe_managed_target1024(&query()).unwrap().phase,kd::ManagedCutoverPhase1024::Drained);
    service.0.kill().unwrap();let status=service.0.wait().unwrap();use std::os::unix::process::ExitStatusExt;assert_eq!(status.signal(),Some(9));
    proxy_guard.resume.send(()).unwrap();check(transfer);std::fs::remove_file(&socket).unwrap();
    let mut restarted=spawn(false,"");wait_ready(&mut restarted,false);
    check(call("status-denied",restarted.0.id()));
    let marker=target.join(".cfmd-strict-target1022");let exact=std::fs::read(&marker).unwrap();let mut bad=exact.clone();bad[6]^=1;
    std::fs::write(&marker,bad).unwrap();check(call("recover-denied",restarted.0.id()));assert_eq!(remote.observe(&query()).unwrap().record,before.record);
    std::fs::write(&marker,&exact).unwrap();
    check(call("recover",restarted.0.id()));check(call("status",restarted.0.id()));check(call("recover",restarted.0.id()));
    restarted.0.kill().unwrap();restarted.0.wait().unwrap();std::fs::remove_file(&socket).unwrap();
    } else {
        check(call("transfer",service.0.id()));check(call("status",service.0.id()));
        service.0.kill().unwrap();service.0.wait().unwrap();std::fs::remove_file(&socket).unwrap();
    }
    let exact_query=query();let after=remote.observe(&exact_query).unwrap();assert_eq!(after.highwater,1);assert_eq!(after.record.as_ref().unwrap().phase,kd::TransportSequencePhase1014::TargetCommitted);
    after.verify_retained_target1019(&exact_query,&pins,std::slice::from_ref(admin)).unwrap();
    let active=remote.observe_managed_target1024(&query()).unwrap();assert_eq!(active.phase,kd::ManagedCutoverPhase1024::Active);assert_eq!(active.committed_head,after.record.as_ref().unwrap().head());
    assert!(root.join("owner/completion.wxc1").exists());assert!(root.join("owner/release.cw98").exists());for k in &admin.wsfr.witness_keys{assert!(root.join(format!("owner/release-{}.receipt",cont909_hex(k))).exists());}
    // Reattach from a fully committed local checkpoint in a third process.
    let mut reopened=spawn(false,"");wait_ready(&mut reopened,false);check(call("status-denied",reopened.0.id()));
    check(call("recover",reopened.0.id()));check(call("status",reopened.0.id()));
    assert_eq!(remote.observe(&query()).unwrap().record,after.record);
    reopened.0.kill().unwrap();reopened.0.wait().unwrap();std::fs::remove_file(&socket).unwrap();
    for mode in ["cont1023-mutate.log","cont1023-resume.log"] {
        let mut serving=spawn(false,mode);let status=serving.0.wait().unwrap();
        let log=std::fs::read_to_string(base.join(mode)).unwrap();assert!(status.success(),"{mode}: {status}: {log}");
        assert!(log.contains("CONT1023 dedicated UID native serving PASS"),"{log}");
    }
    if std::env::var_os("C1023_HOST_TEST_BINARY").is_some() {
        for mode in ["cont1023-host-write.log","cont1023-host-reopen.log"] {
            let mut hosted=spawn(false,mode);let status=hosted.0.wait().unwrap();
            let log=std::fs::read_to_string(base.join(mode)).unwrap();println!("{mode}: {log}");
            assert!(status.success()&&log.contains("CONT1023 hosted native serving PASS"),"{mode}: {status}: {log}");
        }
    }
    assert!(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&target).is_err());
    assert_eq!(remote.observe(&query()).unwrap().record,after.record);
    println!("CONT1022 separate UID custody, {} transfer, cold process restart + exact recovery, Release PASS; CONT1023 trusted serving handoff, write/checkpoint and fresh process resume PASS",if crash{"SIGKILL before commit"}else{"normal"});
}

#[cfg(target_os="linux")]
#[test]
#[ignore = "child entrypoint for explicit UID process fixture"]
fn cont1022_custody_child(){
    use kernel_durability as kd;
    use std::os::unix::fs::PermissionsExt;
    let root=std::path::PathBuf::from(std::env::var_os("C1022_ROOT").unwrap());
    let mut keys=std::fs::read(root.join("keys")).unwrap();assert_eq!(keys.len(),96);
    let reader=ed25519_dalek::SigningKey::from_bytes(keys[0..32].try_into().unwrap());let receiver=ed25519_dalek::SigningKey::from_bytes(keys[32..64].try_into().unwrap());let custodian=ed25519_dalek::SigningKey::from_bytes(keys[64..96].try_into().unwrap());keys.fill(0);
    let frame=kd::decode_signed_replication_transport_frame(&std::fs::read(root.join("frame")).unwrap()).unwrap();
    let origin=cont909_hex_bytes::<32>("C1022_ORIGIN");let installer=cont909_hex_bytes::<32>("C1022_INSTALLER");let cluster=kd::ReplicationClusterId(cont909_hex_bytes("C1022_CLUSTER"));
    let trust=kernel_auth::TrustRootSet::bootstrap(1,&[origin,installer]).unwrap();
    let policy=kd::ReplicationPeerAuthPolicy{cluster,trust_epoch:1,peer_keys:[(kd::ReplicaId::new(1),kernel_auth::key_id(&origin)),(kd::ReplicaId::new(2),kernel_auth::key_id(&installer))].into_iter().collect()};
    let mut w1=Cont975ExternalFence::connect_to(std::env::var("C1022_W1").unwrap().parse().unwrap());let mut w2=Cont975ExternalFence::connect_to(std::env::var("C1022_W2").unwrap().parse().unwrap());
    let wkeys=[0x75,0x76].map(|v|ed25519_dalek::SigningKey::from_bytes(&[v;32]).verifying_key().to_bytes());
    let wtrust1=kernel_auth::TrustRootSet::bootstrap(7,&[wkeys[0]]).unwrap();let wtrust2=kernel_auth::TrustRootSet::bootstrap(7,&[wkeys[1]]).unwrap();
    let enrollment=kd::ReceiverWitnessEnrollment980::new(cluster,&[kd::IndependentSourceWitness979{external:&mut w1,trust:&wtrust1},kd::IndependentSourceWitness979{external:&mut w2,trust:&wtrust2}]).unwrap();
    let generation_key=cont909_hex_bytes("C1022_GENERATION_KEY");let generation=kd::TcpWsfrGenerationAuthorityClient999::new(std::env::var("C1022_GENERATION").unwrap().parse().unwrap(),std::time::Duration::from_secs(3),generation_key).unwrap();
    let kd::ReplicationTransportPayload::PeerEvidence(signed)=&frame.frame.payload else{panic!("fixture requires SourceIssue")};
    let admin=kd::TransportTargetPins1019::for_local_target1021(kd::WsfrTargetEvidencePins1014{source:kd::WsfrSource982::from_verified_original(&trust,&policy,signed,origin).unwrap(),enrollment:enrollment.commitment(),principal:reader.verifying_key().to_bytes(),generation_authority:generation_key,witness_keys:wkeys.to_vec()},&root.join("authority"),&root.join("target")).unwrap();
    let pins=kd::TransportLanePins1014{cluster:cluster.0,epoch:1,sender:1,membership_epoch:1,sender_key:origin,receiver_key:receiver.verifying_key().to_bytes(),custodian_key:custodian.verifying_key().to_bytes(),authority_key:cont909_hex_bytes("C1022_AUTH_KEY"),target_roster_commitment1019:cont909_hex_bytes("C1022_ROSTER")};
    let c=kd::StrictTargetCustodian1020::new(kd::TcpTransportSequenceClient1014{pins,address:std::env::var("C1022_SERIALIZER").unwrap().parse().unwrap()},vec![admin],receiver,custodian,vec![reader]).unwrap();
    println!("CONT1023 opening custody authority");
    std::io::Write::flush(&mut std::io::stdout()).unwrap();
    let mut service=crate::StrictNativeCustodyService1022::open(root,c,vec![crate::StrictCustodyWitness1022{external:w1,trust:wtrust1,signer:wkeys[0]},crate::StrictCustodyWitness1022{external:w2,trust:wtrust2,signer:wkeys[1]}],generation,trust,policy,frame,[0xA1;32],std::env::var("C1022_PROVISION").unwrap()=="1").unwrap();
    let mode=std::env::var("C1023_SERVING_MODE").unwrap_or_default();
    if !mode.is_empty() {
        service.resume_committed_serving1023().unwrap();
        let runtime=service.into_serving_runtime1023().unwrap();
        let root=std::path::PathBuf::from(std::env::var_os("C1022_ROOT").unwrap());
        let authority_lock=std::fs::OpenOptions::new().read(true).write(true).open(root.join("authority/.cfmd-durability.lock")).unwrap();
        assert!(authority_lock.try_lock().is_err(),"serving handoff must retain original receiver authority lock");
        let (context,registry,relation,_,_)=scan_runtime_bundle(909_001,909_001,&[7,7,9]);
        if mode=="cont1023-mutate.log" {
            let before=runtime.snapshot().unwrap().revision_id();assert_eq!(before,RevisionId::new(909_002));
            let delta=scan_delta(relation,&[13],&[9],&context,&registry);
            runtime.commit_relation_data(ClientTransactionId::new(909_003),&[RevisionRelationMutation{relation,delta:&delta,object_field_writes:&[],authorization:kd::DurableRelationAuthorization::default()}],RevisionId::new(909_003)).unwrap();
            runtime.checkpoint_rowless458().unwrap();
        } else {assert_eq!(mode,"cont1023-resume.log");}
        let snapshot=runtime.snapshot().unwrap();assert_eq!(snapshot.revision_id(),RevisionId::new(909_003));
        assert!(runtime.release_causal_history_rowless938().is_err());
        println!("CONT1023 dedicated UID native serving PASS");return;
    }
    let socket=std::path::PathBuf::from(std::env::var_os("C1022_SOCKET").unwrap());let listener=std::os::unix::net::UnixListener::bind(&socket).unwrap();std::fs::set_permissions(&socket,std::fs::Permissions::from_mode(0o666)).unwrap();
    loop{let _=service.serve_one(&listener);}
}

#[cfg(target_os="linux")]
#[test]
#[ignore = "client entrypoint for explicit UID process fixture"]
fn cont1022_client_child(){
    use std::io::{Read,Write};
    let root=std::path::PathBuf::from(std::env::var_os("C1022_ROOT").unwrap());let pid=std::env::var("C1022_PID").unwrap();
    assert!(std::fs::read(root.join("keys")).is_err());assert!(std::fs::read_dir(root.join("authority")).is_err());assert!(std::fs::read_dir(root.join("owner")).is_err());
    assert!(std::fs::OpenOptions::new().write(true).create_new(true).open(root.join("target/forged")).is_err());
    assert!(std::fs::rename(root.join("target"),root.join("replaced")).is_err());
    assert!(std::fs::File::open(format!("/proc/{pid}/mem")).is_err());assert!(std::fs::read_dir(format!("/proc/{pid}/fd")).is_err());
    assert!(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(root.join("target")).is_err());
    assert!(DurableRuntime::open(root.join("target")).is_err());
    let op=std::env::var("C1022_OP").unwrap();let mut s=std::os::unix::net::UnixStream::connect(std::env::var_os("C1022_SOCKET").unwrap()).unwrap();s.set_read_timeout(Some(std::time::Duration::from_secs(60))).unwrap();
    match op.as_str(){"transfer"|"transfer-interrupted"=>{s.write_all(b"T").unwrap();s.write_all(&std::fs::read(std::env::var_os("C1022_WIRE").unwrap()).unwrap()).unwrap();},"status"|"status-denied"=>s.write_all(b"S").unwrap(),"recover"|"recover-denied"=>s.write_all(b"R").unwrap(),"unknown"=>s.write_all(b"X").unwrap(),_=>panic!("fixture operation")};s.shutdown(std::net::Shutdown::Write).unwrap();
    let mut response=[0;1];let result=s.read_exact(&mut response);
    if op=="transfer-interrupted"{assert!(result.is_err()||response==[0]);}else{result.unwrap();assert_eq!(response,[u8::from(op=="status"||op=="recover"||op=="transfer")]);}
}

#[cfg(target_os="linux")]
fn cont1025_exercise_historical_ack(base:&std::path::Path,source_dir:&std::path::Path,target:&std::path::Path,old_source:&std::path::Path,
    trust:&kernel_auth::TrustRootSet,policy:&kernel_durability::ReplicationPeerAuthPolicy,signed_issue:&kernel_durability::SignedReplicationPeerEvidence,origin:&[u8;32],
    installer:&ed25519_dalek::SigningKey,receiver:&ed25519_dalek::SigningKey,client:&kernel_durability::TcpTransportSequenceClient1014,
    source_fixture:Option<&Cont1026SourceFixture>,reader_transport:&kernel_durability::SignedReplicationTransportFrame,stalled_read:bool){
    use kernel_durability as kd;
    use ed25519_dalek::Signer as _;
    use std::{io::{Read,Write},net::{TcpListener,TcpStream,Shutdown},os::unix::process::ExitStatusExt,time::Duration};
    let kd::ReplicationPeerEvidence::SourceIssue(issue)=signed_issue.evidence else{panic!("fixture source")};
    let (mut target_store,_)=kd::DurableRevisionStore::open(target).unwrap();
    target_store.durably_install_replication_membership(kd::ReplicationMembershipChange{next:kd::ReplicationMembership{epoch:1,members:[kd::ReplicaId::new(1),kd::ReplicaId::new(2)].into_iter().collect(),quorum_size:2},acknowledged_by_previous:BTreeSet::new()}).unwrap();
    target_store.durably_install_replication_peer_auth_policy(policy.clone(),trust).unwrap();
    target_store.durably_record_authenticated_replication_peer_evidence(trust,signed_issue.clone()).unwrap();
    let installed=target_store.replication_received_installed_source836(trust,&issue,kd::ReplicaId::new(2),issue.checkpoint_revision).unwrap().expect("actual installed native material");
    let sign_peer=|evidence|kd::SignedReplicationPeerEvidence{trust_epoch:1,signer:kernel_auth::key_id(installer.verifying_key().as_bytes()),signature:installer.sign(&kd::replication_peer_evidence_signing_message(policy.cluster,1,kernel_auth::key_id(installer.verifying_key().as_bytes()),&evidence).unwrap()).to_bytes(),evidence};
    let sign_frame=|peer,sequence|{let frame=kd::ReplicationTransportFrame{cluster:policy.cluster,trust_epoch:1,sender:kd::ReplicaId::new(2),sequence,payload:kd::ReplicationTransportPayload::PeerEvidence(peer)};kd::SignedReplicationTransportFrame{signature:installer.sign(&kd::replication_transport_signing_message(&frame).unwrap()).to_bytes(),frame}};
    let installed_peer=sign_peer(kd::ReplicationPeerEvidence::InstalledSource(installed));
    target_store.durably_record_authenticated_replication_peer_evidence(trust,installed_peer.clone()).unwrap();
    let installed_frame=sign_frame(installed_peer,2);
    if let Some(fixture)=source_fixture {
        let process=fixture.spawn("serve",client.address);
        assert_eq!(fixture.request(&process,b'O',Some(&installed_frame)),[1]);drop(process);
    }
    let source=DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(source_dir).unwrap();
    if source_fixture.is_none(){source.commit_independent_replication_transport1023(trust,&installed_frame,client,receiver).unwrap();}
    let map=source.replication_original_historical_inverse_replacement918(trust,&issue,&mut target_store,kd::ReplicaId::new(2),issue.checkpoint_revision).unwrap().expect("actual native Carrier owner map");
    let count=source.replication_record_native_historical_replacements922(trust,&issue,&mut target_store,kd::ReplicaId::new(2),issue.checkpoint_revision).unwrap().unwrap();
    assert_eq!(count,map.original_carrier_inverse.len());
    let effect=*map.original_carrier_inverse.keys().next().expect("original Carrier");
    let ack=target_store.receiver_historical_ack_payload923(&issue,kd::ReplicaId::new(2),effect).unwrap();drop(target_store);
    let peer=sign_peer(kd::ReplicationPeerEvidence::HistoricalOwnerAck923(ack));let signed=sign_frame(peer.clone(),3);
    assert!(source.commit_independent_replication_transport1023(trust,&signed,client,receiver).is_err());
    assert!(source.replication_accept_native_historical_ack923(trust,peer).is_err());
    assert!(kd::TransportSequenceAdmission1017::new(&client.pins,[0;32],&signed,None,receiver).is_err());
    assert!(source.replication_recover_native_historical_ack1025(trust,&signed,client,receiver).is_err());
    let mut wrong=ack;wrong.target_revision=RevisionId::new(ack.target_revision.raw()+1);
    assert!(source.replication_commit_native_historical_ack1025(trust,&sign_frame(sign_peer(kd::ReplicationPeerEvidence::HistoricalOwnerAck923(wrong)),3),client,receiver).is_err());
    let mut wrong=ack;wrong.source.retained_suffix_digest.0[0]^=1;
    assert!(source.replication_commit_native_historical_ack1025(trust,&sign_frame(sign_peer(kd::ReplicationPeerEvidence::HistoricalOwnerAck923(wrong)),3),client,receiver).is_err());
    let stale=DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(old_source).unwrap();
    assert!(stale.replication_commit_native_historical_ack1025(trust,&signed,client,receiver).is_err());drop(stale);
    fn clone_source(from:&std::path::Path,to:&std::path::Path){
        std::fs::create_dir(to).unwrap();
        for entry in std::fs::read_dir(from).unwrap(){let entry=entry.unwrap();let dest=to.join(entry.file_name());if entry.file_type().unwrap().is_dir(){clone_source(&entry.path(),&dest);}else{assert!(entry.file_type().unwrap().is_file());std::fs::copy(entry.path(),dest).unwrap();}}
    }
    let fork=base.join("provisioned-source-copy1025");clone_source(source_dir,&fork);
    let cloned=DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&fork).unwrap();
    assert_eq!(cloned.replication_transport_committed_sequence913(1,kd::ReplicaId::new(2)),Some(2));
    let denied=cloned.replication_commit_native_historical_ack1025(trust,&signed,client,receiver).unwrap_err();
    assert!(format!("{denied:?}").contains("source resource/cut not independently pinned"),"{denied:?}");drop(cloned);
    assert_eq!(client.observe(&kd::TransportSequenceQuery1014::new(&client.pins,3,receiver).unwrap()).unwrap().highwater,2);
    drop(source);
    let file=base.join("historical-ack1025.frame");std::fs::write(&file,kd::encode_signed_replication_transport_frame(&signed).unwrap()).unwrap();
    let proxy=TcpListener::bind("127.0.0.1:0").unwrap();let address=proxy.local_addr().unwrap();let upstream=client.address;
    let (hit_tx,hit_rx)=std::sync::mpsc::channel();let (release_tx,release_rx)=std::sync::mpsc::channel();
    let proxy_worker=std::thread::spawn(move||loop{
        let (mut incoming,_)=proxy.accept().unwrap();incoming.set_read_timeout(Some(Duration::from_secs(8))).unwrap();let mut request=Vec::new();incoming.read_to_end(&mut request).unwrap();
        let mut remote=TcpStream::connect(upstream).unwrap();remote.set_read_timeout(Some(Duration::from_secs(8))).unwrap();remote.write_all(&request).unwrap();remote.shutdown(Shutdown::Write).unwrap();
        let mut response=Vec::new();remote.read_to_end(&mut response).unwrap();assert_eq!(response.first(),Some(&1));
        if request.starts_with(b"TAP9"){hit_tx.send(()).unwrap();release_rx.recv_timeout(Duration::from_secs(20)).unwrap();break;}
        incoming.write_all(&response).unwrap();
    });
    let pins=client.pins;
    if let Some(fixture)=source_fixture {
        let mut process=fixture.spawn("serve",address);
        let mut request=fixture.request_child(&process,b'O',Some(&signed));
        hit_rx.recv_timeout(Duration::from_secs(35)).expect("custodied ACK committed independently before lost reply");
        process.child.kill().unwrap();assert_eq!(process.child.wait().unwrap().signal(),Some(9));
        release_tx.send(()).unwrap();proxy_worker.join().unwrap();
        assert!(request.wait().unwrap().success());assert!(std::fs::read(&fixture.output).unwrap().is_empty());
    }else{
        let mut child=std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact","tests::cont1025_historical_ack_child","--ignored","--nocapture"])
            .env("C1025_SOURCE",source_dir).env("C1025_FRAME",&file).env("C1025_ORIGIN",cont909_hex(origin))
            .env("C1025_INSTALLER",cont909_hex(&pins.sender_key)).env("C1025_RECEIVER",cont909_hex(&receiver.to_bytes())).env("C1025_CUSTODIAN",cont909_hex(&pins.custodian_key))
            .env("C1025_AUTHORITY",cont909_hex(&pins.authority_key)).env("C1025_PIN",cont909_hex(&pins.target_roster_commitment1019)).env("C1025_CLUSTER",cont909_hex(&pins.cluster))
            .env("C1025_ADDR",address.to_string()).spawn().unwrap();
        hit_rx.recv_timeout(Duration::from_secs(35)).expect("native ACK committed independently before lost reply");child.kill().unwrap();assert_eq!(child.wait().unwrap().signal(),Some(9));release_tx.send(()).unwrap();proxy_worker.join().unwrap();
    }
    let q=||kd::TransportSequenceQuery1014::new(&pins,3,receiver).unwrap();let remote=client.observe(&q()).unwrap();assert_eq!(remote.highwater,3);assert!(remote.evidence1019().starts_with(b"HAP5"));assert_eq!(remote.signed_frame1017().unwrap(),signed);
    let (mut local,_)=kd::DurableRevisionStore::open(source_dir).unwrap();assert_eq!(local.replication_transport_committed_sequence913(1,kd::ReplicaId::new(2)),Some(2));assert!(!local.source_historical_ack923(&ack));
    assert!(local.recover_next_retained_ordinary_transport1017(trust,3,client,receiver).is_err());drop(local);
    if let Some(fixture)=source_fixture {
        let process=fixture.spawn("serve",client.address);
        assert_eq!(fixture.request(&process,b'S',None),[0]);
        assert_eq!(fixture.request(&process,b'O',Some(&signed)),[0]);
        assert_eq!(fixture.request(&process,b'E',Some(reader_transport)),[0]);
        let mut wrong=signed.clone();wrong.signature[0]^=1;
        assert_eq!(fixture.request(&process,b'R',Some(&wrong)),[0]);
        assert_eq!(fixture.request(&process,b'R',Some(&signed)),[1]);
        assert_eq!(fixture.request(&process,b'O',Some(&signed)),[1]);
        assert_eq!(fixture.request(&process,b'S',None),[1]);drop(process);
        let process=fixture.spawn("serve",client.address);assert_eq!(fixture.request(&process,b'S',None),[1]);drop(process);
    }else{
        let source=DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(source_dir).unwrap();
        source.replication_recover_native_historical_ack1025(trust,&signed,client,receiver).unwrap();
        source.replication_commit_native_historical_ack1025(trust,&signed,client,receiver).unwrap();drop(source);
    }
    for _ in 0..2{let (cold,_)=kd::DurableRevisionStore::open(source_dir).unwrap();assert!(cold.source_historical_ack923(&ack));assert_eq!(cold.replication_transport_committed_sequence913(1,kd::ReplicaId::new(2)),Some(3));drop(cold);}
    assert_eq!(client.observe(&q()).unwrap().record,remote.record);
    println!("CONT1025 actual native Carrier Historical ACK, remote commit/SIGKILL, typed prefix repair and exact cold replay PASS");
    if let Some(fixture)=source_fixture {
        let kd::ReplicationTransportPayload::PeerEvidence(reader)=&reader_transport.frame.payload else{panic!("fixture reader")};
        let kd::ReplicationPeerEvidence::ReaderCapability970(capability)=reader.evidence else{panic!("fixture capability")};
        let mut next=capability;next.capability_id.0[0]^=1;
        let next_reader=sign_frame(sign_peer(kd::ReplicationPeerEvidence::ReaderCapability970(next)),4);
        fixture.partial_freeze(client.address);
        let process=fixture.spawn("serve",client.address);
        assert_eq!(fixture.request(&process,b'O',Some(&next_reader)),[0]);
        assert_eq!(fixture.request(&process,b'E',Some(reader_transport)),[0]);drop(process);
        let process=fixture.spawn("freeze",client.address);
        assert_eq!(fixture.request(&process,b'O',Some(&next_reader)),[0]);
        assert_eq!(fixture.request(&process,b'E',Some(reader_transport)),[0]);
        let release=kd::ReplicationReaderRelease970{admission:capability,handoff_digest:kernel_auth::Sha256Digest([0xA7;32])};
        let release_frame=sign_frame(sign_peer(kd::ReplicationPeerEvidence::ReaderRelease970(release)),4);
        assert_eq!(fixture.request(&process,b'O',Some(&release_frame)),[1]);drop(process);
        let process=fixture.spawn(if stalled_read{"retire-denied"}else{"retire"},client.address);
        let after=sign_frame(sign_peer(kd::ReplicationPeerEvidence::ReaderCapability970(next)),5);
        assert_eq!(fixture.request(&process,b'O',Some(&after)),[0]);
        assert_eq!(fixture.request(&process,b'E',Some(reader_transport)),[0]);drop(process);
        let process=fixture.spawn("serve",client.address);
        assert_eq!(fixture.request(&process,b'S',None),[1]);assert_eq!(fixture.request(&process,b'O',Some(&after)),[0]);drop(process);
        let local=DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(source_dir).unwrap();
        assert_eq!(local.replication_native_source_issue834(issue.origin,issue.branch).unwrap(),Some(issue));
        assert_eq!(local.replication_transport_committed_sequence913(1,kd::ReplicaId::new(2)),Some(4));drop(local);
        assert_eq!(client.observe(&kd::TransportSequenceQuery1014::new(&pins,5,receiver).unwrap()).unwrap().highwater,4);
        cont1024_spawn_legacy(source_dir,source_dir,"denied").finish(false);
        println!("CONT1026 partial freeze/SIGKILL, cold independent admission denial, known reader Release, source preserved; retirement {} PASS",if stalled_read{"denied with unresolved independent read"}else{"confirmed for zero-intent cohort"});
    }
}

#[cfg(target_os="linux")]
#[test]
#[ignore="native historical ACK process crash worker"]
fn cont1025_historical_ack_child(){
    use kernel_durability as kd;
    let source=std::path::PathBuf::from(std::env::var_os("C1025_SOURCE").unwrap());
    let signed=kd::decode_signed_replication_transport_frame(&std::fs::read(std::env::var_os("C1025_FRAME").unwrap()).unwrap()).unwrap();
    let receiver=ed25519_dalek::SigningKey::from_bytes(&cont909_hex_bytes("C1025_RECEIVER"));
    let installer=cont909_hex_bytes("C1025_INSTALLER");let origin=cont909_hex_bytes("C1025_ORIGIN");
    let trust=kernel_auth::TrustRootSet::bootstrap(1,&[origin,installer]).unwrap();
    let pins=kd::TransportLanePins1014{cluster:cont909_hex_bytes("C1025_CLUSTER"),epoch:1,sender:2,membership_epoch:1,sender_key:installer,receiver_key:receiver.verifying_key().to_bytes(),custodian_key:cont909_hex_bytes("C1025_CUSTODIAN"),authority_key:cont909_hex_bytes("C1025_AUTHORITY"),target_roster_commitment1019:cont909_hex_bytes("C1025_PIN")};
    let client=kd::TcpTransportSequenceClient1014{pins,address:std::env::var("C1025_ADDR").unwrap().parse().unwrap()};
    let runtime=DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&source).unwrap();
    runtime.replication_commit_native_historical_ack1025(&trust,&signed,&client,&receiver).unwrap();
    panic!("expected SIGKILL before local joint commit");
}

#[cfg(target_os="linux")]
struct Cont1026SourceFixture {
    root: std::path::PathBuf,
    socket: std::path::PathBuf,
    input: std::path::PathBuf,
    output: std::path::PathBuf,
    origin: [u8;32],
    pins: kernel_durability::TransportLanePins1014,
    w1: std::net::SocketAddr,
    w2: std::net::SocketAddr,
    generation: std::net::SocketAddr,
    generation_key: [u8;32],
}
#[cfg(target_os="linux")]
struct Cont1026SourceProcess { child: std::process::Child }
#[cfg(target_os="linux")]
impl Drop for Cont1026SourceProcess {fn drop(&mut self){let _=self.child.kill();let _=self.child.wait();}}
#[cfg(target_os="linux")]
impl Cont1026SourceFixture {
    fn new(base:&std::path::Path,root:&std::path::Path,signed:&kernel_durability::SignedReplicationPeerEvidence,
        issuer:&ed25519_dalek::SigningKey,receiver:&ed25519_dalek::SigningKey,client:&kernel_durability::TcpTransportSequenceClient1014,
        w1:std::net::SocketAddr,w2:std::net::SocketAddr,generation:std::net::SocketAddr,generation_key:[u8;32])->Self {
        use std::os::unix::fs::PermissionsExt;
        use ed25519_dalek::Signer as _;
        use kernel_durability as kd;
        let mode=|p:&std::path::Path,m|std::fs::set_permissions(p,std::fs::Permissions::from_mode(m)).unwrap();
        let chown=|p:&std::path::Path,user:&str|assert!(std::process::Command::new("chown").args(["-R",user]).arg(p).status().unwrap().success());
        mode(base,0o755);mode(root,0o755);
        let source=root.join("source");mode(&source,0o700);chown(&source,"61022:61022");
        let mut old=cont1024_spawn_legacy(&source,&source,"hold");old.wait_ready();mode(root,0o700);
        let lock=std::fs::OpenOptions::new().read(true).write(true).open(source.join(".cfmd-durability.lock")).unwrap();
        assert!(lock.try_lock().is_err());old.finish(true);lock.try_lock().unwrap();drop(lock);
        cont1024_spawn_legacy(&source,&source,"denied").finish(false);
        std::fs::create_dir(root.join("owner")).unwrap();mode(&root.join("owner"),0o700);
        let mut keys=[issuer.to_bytes(),receiver.to_bytes()].concat();std::fs::write(root.join("keys"),&keys).unwrap();keys.fill(0);mode(&root.join("keys"),0o600);
        let frame=kd::ReplicationTransportFrame{cluster:kd::ReplicationClusterId(client.pins.cluster),trust_epoch:1,sender:kd::ReplicaId::new(1),sequence:1,payload:kd::ReplicationTransportPayload::PeerEvidence(signed.clone())};
        let frame=kd::SignedReplicationTransportFrame{signature:issuer.sign(&kd::replication_transport_signing_message(&frame).unwrap()).to_bytes(),frame};
        std::fs::write(root.join("frame"),kd::encode_signed_replication_transport_frame(&frame).unwrap()).unwrap();mode(&root.join("frame"),0o600);
        chown(root,"61023:61023");
        let socket_dir=base.join("source-socket1026");std::fs::create_dir(&socket_dir).unwrap();mode(&socket_dir,0o755);chown(&socket_dir,"61023:61023");
        let client_dir=base.join("source-client1026");std::fs::create_dir(&client_dir).unwrap();mode(&client_dir,0o700);chown(&client_dir,"61022:61022");
        Self{root:root.to_owned(),socket:socket_dir.join("source.sock"),input:base.join("source-peer1026.frame"),output:client_dir.join("response"),origin:issuer.verifying_key().to_bytes(),pins:client.pins,w1,w2,generation,generation_key}
    }
    fn command(&self,mode:&str,address:std::net::SocketAddr)->std::process::Command{
        use std::os::unix::process::CommandExt;
        let mut cmd=std::process::Command::new(std::env::current_exe().unwrap());
        cmd.args(["--exact","tests::cont1026_source_custody_child","--ignored","--nocapture","--test-threads=1"])
            .uid(61023).gid(61023).env_clear().env("C1026_ROOT",&self.root).env("C1026_SOCKET",&self.socket)
            .env("C1026_ORIGIN",cont909_hex(&self.origin)).env("C1026_INSTALLER",cont909_hex(&self.pins.sender_key))
            .env("C1026_CUSTODIAN",cont909_hex(&self.pins.custodian_key)).env("C1026_AUTHORITY",cont909_hex(&self.pins.authority_key))
            .env("C1026_PIN",cont909_hex(&self.pins.target_roster_commitment1019)).env("C1026_CLUSTER",cont909_hex(&self.pins.cluster))
            .env("C1026_W1",self.w1.to_string()).env("C1026_W2",self.w2.to_string()).env("C1026_GENERATION",self.generation.to_string())
            .env("C1026_GENERATION_KEY",cont909_hex(&self.generation_key)).env("C1026_SERIALIZER",address.to_string()).env("C1026_MODE",mode);
        cmd
    }
    fn spawn(&self,mode:&str,address:std::net::SocketAddr)->Cont1026SourceProcess{
        use std::os::unix::fs::PermissionsExt;
        let _=std::fs::remove_file(&self.socket);
        let mut p=Cont1026SourceProcess{child:self.command(mode,address).spawn().unwrap()};
        let deadline=std::time::Instant::now()+std::time::Duration::from_secs(60);
        loop{
            if std::fs::metadata(&self.socket).is_ok_and(|m|m.permissions().mode()&0o777==0o666){return p;}
            assert!(p.child.try_wait().unwrap().is_none(),"source service exited before ready: {mode}");
            assert!(std::time::Instant::now()<deadline,"source service readiness timeout");std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }
    fn partial_freeze(&self,address:std::net::SocketAddr){
        use std::os::unix::process::ExitStatusExt;
        use kernel_durability as kd;
        let status=self.command("partial",address).env("CFMD_CONT1026_KILL_AFTER_FIRST_FREEZE","1").status().unwrap();assert_eq!(status.signal(),Some(9));
        let mut keys=std::fs::read(self.root.join("keys")).unwrap();let issuer=ed25519_dalek::SigningKey::from_bytes(keys[..32].try_into().unwrap());keys.fill(0);
        let frame=kd::decode_signed_replication_transport_frame(&std::fs::read(self.root.join("frame")).unwrap()).unwrap();let kd::ReplicationTransportPayload::PeerEvidence(signed)=frame.frame.payload else{panic!("fixture original issue")};
        let cluster=kd::ReplicationClusterId(self.pins.cluster);let trust=kernel_auth::TrustRootSet::bootstrap(1,&[self.origin,self.pins.sender_key]).unwrap();
        let policy=kd::ReplicationPeerAuthPolicy{cluster,trust_epoch:1,peer_keys:[(kd::ReplicaId::new(1),kernel_auth::key_id(&self.origin)),(kd::ReplicaId::new(2),kernel_auth::key_id(&self.pins.sender_key))].into_iter().collect()};
        let source=kd::WsfrSource982::from_verified_original(&trust,&policy,&signed,self.origin).unwrap();
        let wkeys=[0x75,0x76].map(|v|ed25519_dalek::SigningKey::from_bytes(&[v;32]).verifying_key().to_bytes());
        let trusts=[Cont975ExternalFence::anchor_trust(),Cont975ExternalFence::trust_for_seed(0x76)];
        let mut w1=Cont975ExternalFence::connect_to(self.w1);let mut w2=Cont975ExternalFence::connect_to(self.w2);
        let enrollment=kd::ReceiverWitnessEnrollment980::new(cluster,&[kd::IndependentSourceWitness979{external:&mut w1,trust:&trusts[0]},kd::IndependentSourceWitness979{external:&mut w2,trust:&trusts[1]}]).unwrap();
        let views=[kd::WsfrWitness982{external:&w1,trust:&trusts[0],pinned_signer:wkeys[0]},kd::WsfrWitness982{external:&w2,trust:&trusts[1],pinned_signer:wkeys[1]}];
        let receipts=kd::observe_witness_source1026(&views,&enrollment,source,&issuer,self.generation_key).unwrap();
        assert_eq!(receipts[0].phase,kd::WsfrPhase982::Frozen);assert_eq!(receipts[1].phase,kd::WsfrPhase982::Open);
        assert!(self.command("provision-denied",address).status().unwrap().success());
        println!("CONT1026 actual freeze method SIGKILL after witness 1/2, fresh signed Frozen/Open and new provision denial PASS");
    }
    fn request_child(&self,p:&Cont1026SourceProcess,op:u8,frame:Option<&kernel_durability::SignedReplicationTransportFrame>)->std::process::Child {
        use std::os::unix::{fs::PermissionsExt,process::CommandExt};
        let bytes=frame.map(|f|kernel_durability::encode_signed_replication_transport_frame(f).unwrap()).unwrap_or_default();
        std::fs::write(&self.input,bytes).unwrap();std::fs::set_permissions(&self.input,std::fs::Permissions::from_mode(0o644)).unwrap();let _=std::fs::remove_file(&self.output);
        std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact","tests::cont1026_source_client_child","--ignored","--nocapture","--test-threads=1"])
            .uid(61022).gid(61022).env_clear().env("C1026_ROOT",&self.root).env("C1026_SOCKET",&self.socket).env("C1026_PID",p.child.id().to_string())
            .env("C1026_INPUT",&self.input).env("C1026_OUTPUT",&self.output).env("C1026_OP",char::from(op).to_string()).spawn().unwrap()
    }
    fn request(&self,p:&Cont1026SourceProcess,op:u8,frame:Option<&kernel_durability::SignedReplicationTransportFrame>)->Vec<u8>{assert!(self.request_child(p,op,frame).wait().unwrap().success());std::fs::read(&self.output).unwrap()}
}
#[cfg(target_os="linux")]
#[test]
#[ignore="dedicated UID original source custodian child"]
fn cont1026_source_custody_child(){
    use kernel_durability as kd;
    use std::os::unix::fs::PermissionsExt;
    let root=std::path::PathBuf::from(std::env::var_os("C1026_ROOT").unwrap());let mut keys=std::fs::read(root.join("keys")).unwrap();assert_eq!(keys.len(),64);
    let issuer=ed25519_dalek::SigningKey::from_bytes(keys[0..32].try_into().unwrap());let receiver=ed25519_dalek::SigningKey::from_bytes(keys[32..64].try_into().unwrap());keys.fill(0);
    let frame=kd::decode_signed_replication_transport_frame(&std::fs::read(root.join("frame")).unwrap()).unwrap();
    let kd::ReplicationTransportPayload::PeerEvidence(signed)=frame.frame.payload else{panic!("fixture original issue")};
    let origin=cont909_hex_bytes::<32>("C1026_ORIGIN");let installer=cont909_hex_bytes::<32>("C1026_INSTALLER");let cluster=kd::ReplicationClusterId(cont909_hex_bytes("C1026_CLUSTER"));
    let trust=kernel_auth::TrustRootSet::bootstrap(1,&[origin,installer]).unwrap();
    let policy=kd::ReplicationPeerAuthPolicy{cluster,trust_epoch:1,peer_keys:[(kd::ReplicaId::new(1),kernel_auth::key_id(&origin)),(kd::ReplicaId::new(2),kernel_auth::key_id(&installer))].into_iter().collect()};
    let w1=Cont975ExternalFence::connect_to(std::env::var("C1026_W1").unwrap().parse().unwrap());let w2=Cont975ExternalFence::connect_to(std::env::var("C1026_W2").unwrap().parse().unwrap());
    let wkeys=[0x75,0x76].map(|v|ed25519_dalek::SigningKey::from_bytes(&[v;32]).verifying_key().to_bytes());
    let wtrust1=kernel_auth::TrustRootSet::bootstrap(7,&[wkeys[0]]).unwrap();let wtrust2=kernel_auth::TrustRootSet::bootstrap(7,&[wkeys[1]]).unwrap();
    let generation=kd::TcpWsfrGenerationAuthorityClient999::new(std::env::var("C1026_GENERATION").unwrap().parse().unwrap(),std::time::Duration::from_secs(3),cont909_hex_bytes("C1026_GENERATION_KEY")).unwrap();
    let pins=kd::TransportLanePins1014{cluster:cluster.0,epoch:1,sender:2,membership_epoch:1,sender_key:installer,receiver_key:receiver.verifying_key().to_bytes(),custodian_key:cont909_hex_bytes("C1026_CUSTODIAN"),authority_key:cont909_hex_bytes("C1026_AUTHORITY"),target_roster_commitment1019:cont909_hex_bytes("C1026_PIN")};
    let mode=std::env::var("C1026_MODE").unwrap();
    let lane=crate::StrictSourceLane1026{client:kd::TcpTransportSequenceClient1014{pins,address:std::env::var("C1026_SERIALIZER").unwrap().parse().unwrap()},receiver};
    let service=crate::StrictNativeSourceCustodyService1026::open(root,vec![lane],vec![crate::StrictCustodyWitness1022{external:w1,trust:wtrust1,signer:wkeys[0]},crate::StrictCustodyWitness1022{external:w2,trust:wtrust2,signer:wkeys[1]}],generation,trust,policy,signed,issuer,mode=="provision"||mode=="provision-denied");
    if mode=="provision-denied"{assert!(matches!(service,Err(ref err) if format!("{err:?}").contains("cannot provision a closed reader cohort")));return;}
    let mut service=service.unwrap();
    if mode=="partial"{service.freeze_reader_admission1026().unwrap();panic!("expected SIGKILL in actual freeze after first witness");}
    if mode=="freeze"{service.freeze_reader_admission1026().unwrap();assert!(service.retire_reader_cohort1026().is_err());}
    if mode=="retire"{assert!(!service.retire_reader_cohort1026().unwrap().permits_source_unlink());}
    if mode=="retire-denied"{assert!(format!("{:?}",service.retire_reader_cohort1026().unwrap_err()).contains("independent read cohort is not frozen and drained"));}
    let socket=std::path::PathBuf::from(std::env::var_os("C1026_SOCKET").unwrap());let listener=std::os::unix::net::UnixListener::bind(&socket).unwrap();std::fs::set_permissions(&socket,std::fs::Permissions::from_mode(0o666)).unwrap();
    loop{let _=service.serve_one(&listener);}
}
#[cfg(target_os="linux")]
#[test]
#[ignore="untrusted UID original source client"]
fn cont1026_source_client_child(){
    use std::io::{Read,Write};
    let root=std::path::PathBuf::from(std::env::var_os("C1026_ROOT").unwrap());let pid=std::env::var("C1026_PID").unwrap();
    assert!(std::fs::read(root.join("keys")).is_err());assert!(std::fs::read_dir(root.join("source")).is_err());assert!(std::fs::read_dir(root.join("owner")).is_err());
    assert!(std::fs::OpenOptions::new().write(true).create_new(true).open(root.join("source/forged")).is_err());assert!(std::fs::rename(root.join("source"),root.join("replaced")).is_err());
    assert!(std::fs::File::open(format!("/proc/{pid}/mem")).is_err());assert!(std::fs::read_dir(format!("/proc/{pid}/fd")).is_err());
    assert!(DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(root.join("source")).is_err());assert!(DurableRuntime::open(root.join("source")).is_err());
    let mut s=std::os::unix::net::UnixStream::connect(std::env::var_os("C1026_SOCKET").unwrap()).unwrap();s.set_read_timeout(Some(std::time::Duration::from_secs(60))).unwrap();
    s.write_all(std::env::var("C1026_OP").unwrap().as_bytes()).unwrap();s.write_all(&std::fs::read(std::env::var_os("C1026_INPUT").unwrap()).unwrap()).unwrap();s.shutdown(std::net::Shutdown::Write).unwrap();
    let mut response=Vec::new();if let Err(e)=s.read_to_end(&mut response){assert!(response.is_empty()&&e.kind()==std::io::ErrorKind::ConnectionReset,"{e:?}");}
    std::fs::write(std::env::var_os("C1026_OUTPUT").unwrap(),response).unwrap();
}
