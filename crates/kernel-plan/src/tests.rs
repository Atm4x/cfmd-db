use super::execution::test_support::{
    execute_bound_typed_filter_for_test, execute_fused_filter_project_scan_for_test,
    join_batch_selection_is_ephemeral_for_test, merge_execution_stats_for_test,
    select_top_k_i64_positions_for_test, select_top_k_semantic_positions_for_test,
    typed_column_matches_bound_for_test,
};
use super::join_access::test_support::{
    JoinAccessKind, JoinAccessProbe, observe_right_join_access_for_test,
};
use super::multiway::test_support::{
    estimated_quotient_build_work_for_test, execute_multiway_join_candidate_for_test,
    execute_order_preserving_quotient_join_for_test, multiway_right_access_estimate_for_test,
    optimize_contiguous_multiway_join_for_test,
};
use super::native_relation::{
    materialize_native_row, native_row_count, push_native_row, remove_native_row,
};
use super::recovery::recover_runtime_bundle_with_policy_and_cores;
use super::runtime_impl::{ShadowChainTimes, assert_shadow_parity};
use super::storage_impl::UnifiedObservableAdvisorInputs;
use super::storage_impl::test_support::{
    I64IndexStateTestExt as _, PhysicalStoreTestExt as _, build_i64_index_state_for_test,
    native_semantic_column_work_units,
};

// Mechanical Pass167 test decomposition: textual includes preserve one shared test namespace.
include!("test_parts/segment_01.rs");
fn cont972_source_reader_grant(
    source: &DurableRuntime<kernel_revision::RowlessRevisionCandidate>,
    trust: &kernel_auth::TrustRootSet,
    policy: &kernel_durability::ReplicationPeerAuthPolicy,
    original: &kernel_durability::SignedReplicationPeerEvidence,
    signer_key: &ed25519_dalek::SigningKey,
) -> kernel_durability::SignedReplicationPeerEvidence {
    use ed25519_dalek::Signer as _;
    let kernel_durability::ReplicationPeerEvidence::SourceIssue(issue) = original.evidence else {
        panic!("native source issue required");
    };
    assert!(
        source
            .replication_native_source_birth_witness859(original)
            .unwrap()
    );
    source
        .replication_prepare_original_source_retirement968(trust, &issue)
        .unwrap();
    source
        .replication_capture_original_source_owner_roster969(trust, &issue)
        .unwrap();
    let (roster, fresh) = source
        .replication_original_source_owner_roster969(&issue)
        .unwrap()
        .unwrap();
    assert!(fresh);
    let evidence = kernel_durability::ReplicationPeerEvidence::ReaderCapability970(
        kernel_durability::ReplicationReaderCapability970 {
            reader: issue.origin,
            source: issue,
            birth_commitment: roster.birth_commitment,
            capability_id: kernel_auth::Sha256Digest([0x72; 32]),
        },
    );
    let signer = kernel_auth::key_id(signer_key.verifying_key().as_bytes());
    let message = kernel_durability::replication_peer_evidence_signing_message(
        policy.cluster,
        policy.trust_epoch,
        signer,
        &evidence,
    )
    .unwrap();
    let grant = kernel_durability::SignedReplicationPeerEvidence {
        trust_epoch: policy.trust_epoch,
        signer,
        evidence,
        signature: signer_key.sign(&message).to_bytes(),
    };
    source
        .record_authenticated_replication_peer_evidence563(trust, grant.clone())
        .unwrap();
    grant
}

struct Cont975ExternalFence {
    address: std::net::SocketAddr,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    worker: Option<std::thread::JoinHandle<()>>,
    anchor_address: std::net::SocketAddr,
    anchor_stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    anchor_worker: Option<std::thread::JoinHandle<()>>,
    anchor_directory: std::path::PathBuf,
    source_anchor_address: std::net::SocketAddr,
    source_anchor_stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    source_anchor_worker: Option<std::thread::JoinHandle<()>>,
    source_anchor_directory: std::path::PathBuf,
}

impl Cont975ExternalFence {
    fn anchor_trust() -> kernel_auth::TrustRootSet {
        Self::trust_for_seed(0x75)
    }

    fn trust_for_seed(seed: u8) -> kernel_auth::TrustRootSet {
        let key = ed25519_dalek::SigningKey::from_bytes(&[seed; 32]);
        kernel_auth::TrustRootSet::bootstrap(7, &[*key.verifying_key().as_bytes()]).unwrap()
    }

    fn new(
        state: &std::path::Path,
        source_trust: &kernel_auth::TrustRootSet,
        policy: &kernel_durability::ReplicationPeerAuthPolicy,
        signed: &kernel_durability::SignedReplicationPeerEvidence,
        issuer_key: &ed25519_dalek::SigningKey,
    ) -> Self {
        Self::new_with_seed(state, source_trust, policy, signed, issuer_key, 0x75)
    }

    fn new_with_seed(
        state: &std::path::Path,
        source_trust: &kernel_auth::TrustRootSet,
        policy: &kernel_durability::ReplicationPeerAuthPolicy,
        signed: &kernel_durability::SignedReplicationPeerEvidence,
        issuer_key: &ed25519_dalek::SigningKey,
        seed: u8,
    ) -> Self {
        Self::new_with_listener_and_generation1002(
            state,
            source_trust,
            policy,
            signed,
            issuer_key,
            seed,
            std::net::TcpListener::bind("127.0.0.1:0").unwrap(),
            None,
        )
    }

    fn new_with_listener_and_generation1002(
        state: &std::path::Path,
        source_trust: &kernel_auth::TrustRootSet,
        policy: &kernel_durability::ReplicationPeerAuthPolicy,
        signed: &kernel_durability::SignedReplicationPeerEvidence,
        issuer_key: &ed25519_dalek::SigningKey,
        seed: u8,
        listener: std::net::TcpListener,
        generation: Option<(kernel_auth::Sha256Digest, [u8; 32])>,
    ) -> Self {
        let address = listener.local_addr().unwrap();
        let key = ed25519_dalek::SigningKey::from_bytes(&[seed; 32]);
        let anchor = kernel_durability::WsfrTrustedIssuer983::from_verified_original(
            source_trust,
            policy,
            signed,
            issuer_key.verifying_key().to_bytes(),
        )
        .unwrap();
        let server = kernel_durability::TcpExternalFreshnessAuthorityServer::from_listener(
            listener,
            state,
            key.clone(),
        )
        .unwrap()
        .bootstrap_wsfr_trusted_issuers986(vec![anchor])
        .unwrap();
        let registry =
            kernel_durability::WitnessReaderRegistry982::open(state, key.clone()).unwrap();
        let head = registry.issuer_trust_head989().unwrap();
        drop(registry);
        let anchor_directory = state.with_extension("wa89-test-authority");
        let anchor_signer = ed25519_dalek::SigningKey::from_bytes(&[seed.wrapping_add(45); 32]);
        let responder = ed25519_dalek::SigningKey::from_bytes(&[seed.wrapping_add(90); 32]);
        let authority = kernel_durability::WsfrMonotoneAnchor989::bootstrap_admin989(
            &anchor_directory,
            anchor_signer.clone(),
            head,
        )
        .unwrap();
        drop(authority);
        let anchor_listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let anchor_server = kernel_durability::TcpWsfrAnchorReadServer990::from_listener(
            anchor_listener,
            &anchor_directory,
            anchor_signer.verifying_key().to_bytes(),
            key.verifying_key().to_bytes(),
            responder.clone(),
        )
        .unwrap();
        let anchor_address = anchor_server.local_addr().unwrap();
        let anchor_stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let anchor_stopped = std::sync::Arc::clone(&anchor_stop);
        let anchor_worker = std::thread::spawn(move || {
            while !anchor_stopped.load(std::sync::atomic::Ordering::Acquire) {
                let _ = anchor_server.serve_one();
            }
        });
        let remote = kernel_durability::TcpWsfrAnchorReadVerifier990::new(
            anchor_address,
            std::time::Duration::from_secs(3),
            anchor_signer.verifying_key().to_bytes(),
            key.verifying_key().to_bytes(),
            responder.verifying_key().to_bytes(),
        )
        .unwrap();
        let source_anchor_directory = state.with_extension("ws82-test-authority");
        let source_server = kernel_durability::TcpWsfrSourceStateAnchorServer992::from_listener(
            std::net::TcpListener::bind("127.0.0.1:0").unwrap(),
            &source_anchor_directory,
            key.verifying_key().to_bytes(),
            responder.clone(),
        )
        .unwrap();
        let source_server = if let Some((enrollment, authority_key)) = generation {
            source_server
                .with_generation_pins1008(authority_key, vec![(anchor.source(), enrollment)])
                .unwrap()
        } else {
            source_server
        };
        let source_anchor_address = source_server.local_addr().unwrap();
        let source_anchor_stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let source_stopped = std::sync::Arc::clone(&source_anchor_stop);
        let source_anchor_worker = std::thread::spawn(move || {
            while !source_stopped.load(std::sync::atomic::Ordering::Acquire) {
                let _ = source_server.serve_one();
            }
        });
        let source_verifier = kernel_durability::TcpWsfrSourceStateAnchorVerifier992::new(
            source_anchor_address,
            std::time::Duration::from_secs(3),
            key.verifying_key().to_bytes(),
            responder.verifying_key().to_bytes(),
        )
        .unwrap();
        let server = server
            .with_wsfr_remote_anchor990(remote)
            .unwrap()
            .with_wsfr_source_anchor992(source_verifier)
            .unwrap();
        let server = if let Some((enrollment, authority_key)) = generation {
            server
                .with_wsfr_generation_authority1001(
                    authority_key,
                    vec![(anchor.source(), enrollment)],
                )
                .unwrap()
        } else {
            server
        };
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let stopped = std::sync::Arc::clone(&stop);
        let worker = std::thread::spawn(move || {
            while !stopped.load(std::sync::atomic::Ordering::Acquire) {
                if let Err(error) = server.serve_one() {
                    eprintln!("CONT1002 witness TCP request rejected: {error:?}");
                }
            }
        });
        let mut external = Self::connect_to(address);
        kernel_durability::advance_independent_source_floor974(
            &mut external,
            &Self::trust_for_seed(seed),
            source_trust,
            policy,
            signed,
        )
        .unwrap();
        let witnessed = [kernel_durability::WsfrWitness982 {
            external: &external,
            trust: &Self::trust_for_seed(seed),
            pinned_signer: ed25519_dalek::SigningKey::from_bytes(&[seed; 32])
                .verifying_key()
                .to_bytes(),
        }];
        let open = kernel_durability::SignedWsfrTransition982::sign(
            anchor.source(),
            kernel_durability::WsfrTransitionKind982::Open,
            issuer_key,
        )
        .unwrap();
        witnessed[0]
            .external
            .wsfr982_transition(&open, witnessed[0].pinned_signer)
            .unwrap();
        Self {
            address,
            stop,
            worker: Some(worker),
            anchor_address,
            anchor_stop,
            anchor_worker: Some(anchor_worker),
            anchor_directory,
            source_anchor_address,
            source_anchor_stop,
            source_anchor_worker: Some(source_anchor_worker),
            source_anchor_directory,
        }
    }

    fn connect_to(
        address: std::net::SocketAddr,
    ) -> kernel_durability::TcpExternalFreshnessAuthority {
        kernel_durability::TcpExternalFreshnessAuthority::new(
            address,
            std::time::Duration::from_secs(3),
            std::time::Duration::from_secs(3),
        )
    }

    fn client(&self) -> kernel_durability::TcpExternalFreshnessAuthority {
        Self::connect_to(self.address)
    }
}

impl Drop for Cont975ExternalFence {
    fn drop(&mut self) {
        use kernel_durability::ExternalFreshnessAuthority as _;
        self.stop.store(true, std::sync::atomic::Ordering::Release);
        let mut wake = self.client();
        let _ = wake.read_signed([0; 32]);
        if let Some(worker) = self.worker.take() {
            worker.join().unwrap();
        }
        self.anchor_stop
            .store(true, std::sync::atomic::Ordering::Release);
        let _ = std::net::TcpStream::connect(self.anchor_address);
        if let Some(worker) = self.anchor_worker.take() {
            worker.join().unwrap();
        }
        self.source_anchor_stop
            .store(true, std::sync::atomic::Ordering::Release);
        let _ = std::net::TcpStream::connect(self.source_anchor_address);
        if let Some(worker) = self.source_anchor_worker.take() {
            worker.join().unwrap();
        }
        std::fs::remove_dir_all(&self.source_anchor_directory).unwrap();
        std::fs::remove_dir_all(&self.anchor_directory).unwrap();
    }
}

struct Cont977ReceiverFence {
    authority: kernel_durability::DurableRevisionStore,
    server: Cont975ExternalFence,
    secondary_server: Cont975ExternalFence,
    primary_client: kernel_durability::TcpExternalFreshnessAuthority,
    secondary_client: kernel_durability::TcpExternalFreshnessAuthority,
    primary_trust: kernel_auth::TrustRootSet,
    secondary_trust: kernel_auth::TrustRootSet,
    wsfr_source983: kernel_durability::WsfrSource982,
    wsfr_enrollment983: kernel_durability::ReceiverWitnessEnrollment980,
    owner_journals1005: std::path::PathBuf,
    generation_client1002: kernel_durability::TcpWsfrGenerationAuthorityClient999,
    generation_stop1002: std::sync::Arc<std::sync::atomic::AtomicBool>,
    generation_worker1002: Option<std::thread::JoinHandle<()>>,
    generation_endpoint1002: std::net::SocketAddr,
    generation_directory1002: std::path::PathBuf,
}

impl Cont977ReceiverFence {
    fn new(
        source_trust: &kernel_auth::TrustRootSet,
        policy: &kernel_durability::ReplicationPeerAuthPolicy,
        signed: &kernel_durability::SignedReplicationPeerEvidence,
        issuer_key: &ed25519_dalek::SigningKey,
    ) -> Self {
        let (context, registry, _) = planning_context();
        let initial = kernel_revision::Revision::build(
            kernel_types::RevisionId::new(977_001),
            &context,
            &registry,
            kernel_model::DatabaseState::default(),
        )
        .unwrap();
        let authority_dir = durable_test_dir("cont981-multi-receiver-authority");
        let mut authority =
            kernel_durability::DurableRevisionStore::create(&authority_dir, &initial, &registry)
                .unwrap();
        let members = policy.peer_keys.keys().copied().collect();
        authority
            .durably_install_replication_membership(
                kernel_durability::ReplicationMembershipChange {
                    next: kernel_durability::ReplicationMembership {
                        epoch: 1,
                        members,
                        quorum_size: policy.peer_keys.len(),
                    },
                    acknowledged_by_previous: std::collections::BTreeSet::new(),
                },
            )
            .unwrap();
        authority
            .durably_install_replication_peer_auth_policy(policy.clone(), source_trust)
            .unwrap();
        let state = durable_test_dir("cont981-first-external-source-floor");
        let second_state = durable_test_dir("cont981-second-external-source-floor");
        let primary_listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let secondary_listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let mut primary_client =
            Cont975ExternalFence::connect_to(primary_listener.local_addr().unwrap());
        let mut secondary_client =
            Cont975ExternalFence::connect_to(secondary_listener.local_addr().unwrap());
        let primary_trust = Cont975ExternalFence::anchor_trust();
        let secondary_trust = Cont975ExternalFence::trust_for_seed(0x76);
        let preview = [
            kernel_durability::IndependentSourceWitness979 {
                external: &mut primary_client,
                trust: &primary_trust,
            },
            kernel_durability::IndependentSourceWitness979 {
                external: &mut secondary_client,
                trust: &secondary_trust,
            },
        ];
        let wsfr_enrollment983 =
            kernel_durability::ReceiverWitnessEnrollment980::new(policy.cluster, &preview).unwrap();
        let generation_signer = ed25519_dalek::SigningKey::from_bytes(&[0xA7; 32]);
        let generation_key = generation_signer.verifying_key().to_bytes();
        let generation_directory1002 =
            durable_test_dir("cont1002-independent-generation-authority");
        let generation_server =
            kernel_durability::TcpWsfrGenerationAuthority999::from_listener_provisioned1000(
                std::net::TcpListener::bind("127.0.0.1:0").unwrap(),
                &generation_directory1002,
                generation_signer,
                vec![(
                    wsfr_enrollment983.commitment(),
                    vec![
                        ed25519_dalek::SigningKey::from_bytes(&[0x75; 32])
                            .verifying_key()
                            .to_bytes(),
                        ed25519_dalek::SigningKey::from_bytes(&[0x76; 32])
                            .verifying_key()
                            .to_bytes(),
                    ],
                )],
            )
            .unwrap();
        let generation_endpoint1002 = generation_server.local_addr().unwrap();
        let generation_stop1002 = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let generation_stopped = std::sync::Arc::clone(&generation_stop1002);
        let generation_worker1002 = std::thread::spawn(move || {
            while !generation_stopped.load(std::sync::atomic::Ordering::Acquire) {
                if let Err(error) = generation_server.serve_one() {
                    eprintln!("CONT1002 generation request rejected: {error:?}");
                }
            }
        });
        let generation_client1002 = kernel_durability::TcpWsfrGenerationAuthorityClient999::new(
            generation_endpoint1002,
            std::time::Duration::from_secs(3),
            generation_key,
        )
        .unwrap();
        let server = Cont975ExternalFence::new_with_listener_and_generation1002(
            &state,
            source_trust,
            policy,
            signed,
            issuer_key,
            0x75,
            primary_listener,
            Some((wsfr_enrollment983.commitment(), generation_key)),
        );
        let secondary_server = Cont975ExternalFence::new_with_listener_and_generation1002(
            &second_state,
            source_trust,
            policy,
            signed,
            issuer_key,
            0x76,
            secondary_listener,
            Some((wsfr_enrollment983.commitment(), generation_key)),
        );
        let witnesses = [
            kernel_durability::IndependentSourceWitness979 {
                external: &mut primary_client,
                trust: &primary_trust,
            },
            kernel_durability::IndependentSourceWitness979 {
                external: &mut secondary_client,
                trust: &secondary_trust,
            },
        ];
        authority
            .durably_pin_receiver_witness_enrollment980(&witnesses, policy.cluster)
            .unwrap();
        assert_eq!(
            wsfr_enrollment983,
            kernel_durability::ReceiverWitnessEnrollment980::new(policy.cluster, &witnesses)
                .unwrap()
        );
        let wsfr_source983 = kernel_durability::WsfrSource982::from_verified_original(
            source_trust,
            policy,
            signed,
            issuer_key.verifying_key().to_bytes(),
        )
        .unwrap();
        drop(witnesses);
        Self {
            authority,
            server,
            secondary_server,
            primary_client,
            secondary_client,
            primary_trust,
            secondary_trust,
            wsfr_source983,
            wsfr_enrollment983,
            owner_journals1005: durable_test_dir("cont1005-default-read-journals"),
            generation_client1002,
            generation_stop1002,
            generation_worker1002: Some(generation_worker1002),
            generation_endpoint1002,
            generation_directory1002,
        }
    }

    fn read<'a>(
        &'a mut self,
        grant: &'a kernel_durability::SignedReplicationPeerEvidence,
    ) -> kernel_durability::ForeignCheckpointRead972<'a> {
        static INTENT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let sequence = INTENT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let mut material = b"CFMD/CONT983/PLAN-READ".to_vec();
        material.extend_from_slice(&std::process::id().to_le_bytes());
        material.extend_from_slice(&sequence.to_le_bytes());
        let intent = kernel_auth::sha256(&material).0;
        let cohort = [
            kernel_durability::WsfrWitness982 {
                external: &self.primary_client,
                trust: &self.primary_trust,
                pinned_signer: ed25519_dalek::SigningKey::from_bytes(&[0x75; 32])
                    .verifying_key()
                    .to_bytes(),
            },
            kernel_durability::WsfrWitness982 {
                external: &self.secondary_client,
                trust: &self.secondary_trust,
                pinned_signer: ed25519_dalek::SigningKey::from_bytes(&[0x76; 32])
                    .verifying_key()
                    .to_bytes(),
            },
        ];
        let reader = ed25519_dalek::SigningKey::from_bytes(&[0x98; 32]);
        let slot = self.owner_journals1005.join(sequence.to_string());
        std::fs::create_dir(&slot).unwrap();
        std::fs::File::open(&self.owner_journals1005)
            .unwrap()
            .sync_all()
            .unwrap();
        let (wsfr, _) = kernel_durability::WsfrReadSession983::register_journaled1005(
            &cohort,
            &self.wsfr_enrollment983,
            self.wsfr_source983,
            intent,
            reader,
            &slot,
            &self.generation_client1002,
        )
        .unwrap();
        let witnesses = vec![
            kernel_durability::IndependentSourceWitness979 {
                external: &mut self.primary_client,
                trust: &self.primary_trust,
            },
            kernel_durability::IndependentSourceWitness979 {
                external: &mut self.secondary_client,
                trust: &self.secondary_trust,
            },
        ];
        kernel_durability::ForeignCheckpointRead972::original(
            grant,
            &mut self.authority,
            witnesses,
            wsfr,
        )
    }
}

impl Drop for Cont977ReceiverFence {
    fn drop(&mut self) {
        self.generation_stop1002
            .store(true, std::sync::atomic::Ordering::Release);
        let _ = std::net::TcpStream::connect(self.generation_endpoint1002);
        if let Some(worker) = self.generation_worker1002.take() {
            let _ = worker.join();
        }
        let _ = std::fs::remove_dir_all(&self.generation_directory1002);
        let _ = std::fs::remove_dir_all(&self.owner_journals1005);
    }
}

include!("test_parts/segment_02.rs");
include!("test_parts/segment_03.rs");
include!("test_parts/segment_04.rs");
include!("test_parts/segment_05.rs");
include!("test_parts/segment_06.rs");
include!("test_parts/segment_07.rs");
include!("test_parts/direct_join1126.rs");
include!("test_parts/key_product1127.rs");
include!("test_parts/union_product1133.rs");
include!("test_parts/structural_product1134.rs");
include!("test_parts/anti_product1135.rs");
include!("test_parts/rank_difference1136.rs");
include!("test_parts/typed_product1142.rs");

#[cfg(all(target_os = "linux", feature = "crash-injection-test"))]
include!("test_parts/native_receiver_cont909.rs");

include!("test_parts/typed_product1143.rs");
include!("test_parts/typed_product1144.rs");

include!("test_parts/parallel_ingress_i0001.rs");

include!("test_parts/parallel_ingress_i0002.rs");

include!("test_parts/parallel_ingress_i0003.rs");

include!("test_parts/parallel_ingress_i0004.rs");

include!("test_parts/parallel_ingress_i0005.rs");

include!("test_parts/parallel_ingress_i0006.rs");

include!("test_parts/parallel_ingress_i0007.rs");

include!("test_parts/parallel_ingress_i0008.rs");

include!("test_parts/parallel_ingress_i0009.rs");

include!("test_parts/parallel_ingress_i0010.rs");

include!("test_parts/parallel_ingress_i0011.rs");

include!("test_parts/parallel_ingress_i0012.rs");

include!("test_parts/parallel_ingress_i0013.rs");

include!("test_parts/parallel_ingress_i0014.rs");

include!("test_parts/parallel_ingress_i0015.rs");

include!("test_parts/parallel_ingress_i0016.rs");

include!("test_parts/parallel_ingress_i0017.rs");

include!("test_parts/parallel_ingress_i0018.rs");

include!("test_parts/parallel_history_h0001.rs");

include!("test_parts/parallel_ingress_i0019.rs");

include!("test_parts/cont1157_native_count.rs");
include!("test_parts/cont1158_native_pair.rs");
include!("test_parts/cont1159_native_mixed.rs");

include!("test_parts/cont1160_native_cohort.rs");

include!("test_parts/cont1161_cohort_lease.rs");

include!("test_parts/cont1162_stale_cohort.rs");

include!("test_parts/cont1163_recovered_cohort.rs");

include!("test_parts/cont1164_boundary_replacement.rs");

include!("test_parts/cont1165_payload_retention.rs");

include!("test_parts/cont1166_product_recut.rs");
include!("test_parts/cont1168_relation_group.rs");

include!("test_parts/cont1170_hidden_witness.rs");

include!("test_parts/cont1171_native_reduction.rs");
