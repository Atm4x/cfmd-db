fn ingress_i0009_remote_case(profile: u64, staged: bool, baseline: bool, writers: usize) {
    use ed25519_dalek::{Signer, SigningKey};
    use kernel_auth::{TrustRootSet, key_id};
    use kernel_durability::{
        DurableRemoteAdoption566, DurableRevisionEffectRecord, DurableSequencerOrder,
        ReplicatedEffectEnvelope, ReplicaId, ReplicationBranchId, ReplicationMembership,
        ReplicationMembershipChange, ReplicationPeerAuthPolicy, ReplicationPeerEvidence,
        ReplicationClusterId, ReplicationQuorumCertificate, ReplicationEffectVote,
        SignedReplicationPeerEvidence, replicated_effect_id,
        replication_peer_evidence_signing_message,
    };
    use std::collections::{BTreeMap, BTreeSet};
    use kernel_durability::{TcpTransportSequenceClient1014, TcpTransportSequenceServer1014,
        TransportLanePins1014, TransportSequenceLedger1014, TransportSequenceQuery1014,
        ReplicationTransportFrame, ReplicationTransportPayload, SignedReplicationTransportFrame,
        replication_transport_signing_message};
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;
    use std::sync::Arc;

    {
        let encrypted = profile == 2;
        let case = durable_test_dir(&format!("ingress-i0009-remote-{profile}-{staged}-{baseline}-{writers}"));
        let file = case.join("database.cfmd");
        let encryption = if encrypted {
            kernel_durability::StorageEncryption::aes256_gcm_siv(
                kernel_durability::StorageEncryptionKey::try_new([0x69; 32]).unwrap(),
            )
        } else {
            kernel_durability::StorageEncryption::None
        };
        let source_id = RevisionId::new(56_900);
        let target_id = RevisionId::new(56_901);
        let txid = ClientTransactionId::new(56_901);
        let (context, registry, relation, _, root) =
            scan_runtime_bundle(56_900, 66_900, &[1, 1, 4]);
        let (mutations_delta, _) = (scan_delta(relation, &[8], &[1], &context, &registry), ());
        let mutations = [RevisionRelationMutation {
            relation, delta: &mutations_delta, object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }];

        let origin_path = case.join("origin");
        let (_, _, _, _, origin_root) = scan_runtime_bundle(56_900, 66_900, &[1, 1, 4]);
        let source_native = DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(
            origin_root, &origin_path, &registry,
        ).unwrap();
        for (transaction, formation, mutation) in [
            (txid, source_id, &mutations[..]),
        ] {
            assert!(matches!(source_native.commit_current_schema_intent411(
                transaction, formation, context.revision(), mutation, &DurableModelDelta::default(),
            ).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
        }
        let source_handles = source_native.snapshot().unwrap().physical_direct_root().relation(relation).unwrap().occurrence().occurrence_handles_in_logical_order();
        drop(source_native);
        let (source_store, source_scan) = DurableRevisionStore::open(&origin_path).unwrap();
        assert_eq!(source_scan.durable_revision(), target_id);
        let source_record = |revision| {
            let id = *source_store.revision_effect_frontier(revision).unwrap().first().unwrap();
            source_store.revision_effect_record(id).unwrap().clone()
        };
        let first_source_record = source_record(target_id);
        drop(source_store);

        let open = || if profile == 0 {
            DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_rowless_authority(&file)
        } else {
            DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::open_single_file_rowless_authority558(&file, &encryption)
        };
        let native = if profile == 0 {
            DurableRuntime::<kernel_revision::RowlessRevisionCandidate>::create_rowless_authority(root, &file, &registry).unwrap()
        } else {
            let physical = root.durable_physical_checkpoint188().unwrap();
            let materializations = root.durable_materialization_specs();
            let recipes = root.durable_physical_artifact_specs();
            let cores = root.physical_direct_root().durable_artifact_cores176().unwrap();
            let mut bootstrap = kernel_durability::DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
                &file, &encryption, root.revision(), &materializations, &recipes, &cores, &registry,
            ).unwrap();
            bootstrap.rotate_checkpoint_with_exact_physical188(
                root.revision(), &materializations, &recipes, &cores, &physical,
            ).unwrap();
            drop(bootstrap);
            open().unwrap()
        };
        native.install_replication_membership562(ReplicationMembershipChange {
            next: ReplicationMembership {
                epoch: 1, members: [1, 2, 3].into_iter().map(ReplicaId::new).collect(),
                quorum_size: 2,
            },
            acknowledged_by_previous: BTreeSet::new(),
        }).unwrap();
        let keys: Vec<_> = [61_u8, 62, 63].into_iter()
            .map(|seed| SigningKey::from_bytes(&[seed; 32])).collect();
        let trust = TrustRootSet::bootstrap(1, &keys.iter()
            .map(|key| *key.verifying_key().as_bytes()).collect::<Vec<_>>()).unwrap();
        let policy = ReplicationPeerAuthPolicy {
            cluster: ReplicationClusterId([0x69; 32]), trust_epoch: 1,
            peer_keys: keys.iter().enumerate().map(|(idx, key)| {
                (ReplicaId::new(idx as u64 + 1), key_id(key.verifying_key().as_bytes()))
            }).collect::<BTreeMap<_, _>>(),
        };
        native.install_replication_peer_auth_policy563(policy.clone(), &trust).unwrap();
        let origin = ReplicaId::new(69);
        let effect = replicated_effect_id(origin, 1);
        let branch = ReplicationBranchId::new(69);
        let envelope = ReplicatedEffectEnvelope {
            source_binding: None,
            origin, origin_sequence: 1, branch,
            effect: DurableRevisionEffectRecord {
                atomic_group1213: None,
                id: effect, prerequisites: BTreeSet::new(),
                transaction_epoch: kernel_durability::IdempotencyEpoch::ZERO,
                transaction_id: txid,
                intent: first_source_record.intent.clone(),
                change: first_source_record.change.canonical_causal_projection(),
                source_revision: source_id, target_revision: target_id,
            },
            ordered_by: DurableSequencerOrder {
                sequencer: ReplicaId::new(99), epoch: 7, position: 1,
            },
        };
        let exact_digest = envelope.vote_digest1044().unwrap();
        native.ingest_replicated_effect564(envelope.clone()).unwrap();
        assert_eq!(native.replicated_effect_digest1044(effect).unwrap(), exact_digest);
        let adoption = DurableRemoteAdoption566 { remote_effect: effect, branch };
        assert!(native.adopt_published_remote_relation_data569(
            txid, source_id, context.revision(), adoption, &mutations,
        ).is_err(), "no write before quorum-published remote certificate");
        let mut lanes = Vec::new();
        for (idx, key) in keys.iter().take(2).enumerate() {
            let voter = idx as u64 + 1;
            let receiver = SigningKey::from_bytes(&[71;32]);
            let custodian = SigningKey::from_bytes(&[72;32]);
            let authority = SigningKey::from_bytes(&[73;32]);
            let pins = TransportLanePins1014 { cluster: policy.cluster.0, epoch: 1, sender: voter,
                membership_epoch: 1, sender_key: key.verifying_key().to_bytes(),
                receiver_key: receiver.verifying_key().to_bytes(), custodian_key: custodian.verifying_key().to_bytes(),
                authority_key: authority.verifying_key().to_bytes(), target_roster_commitment1019: [0;32] };
            let ledger = TransportSequenceLedger1014::provision(&case.join(format!("lane-{voter}")),pins,authority).unwrap();
            let listener=TcpListener::bind("127.0.0.1:0").unwrap(); listener.set_nonblocking(true).unwrap();
            let client=TcpTransportSequenceClient1014 { address: listener.local_addr().unwrap(), pins };
            let stop=Arc::new(AtomicBool::new(false)); let done=Arc::clone(&stop);
            let worker=std::thread::spawn(move || { let mut server=TcpTransportSequenceServer1014::new(listener,ledger);
                while !done.load(Ordering::Acquire) { let _=server.serve_one(); std::thread::sleep(Duration::from_millis(1)); } });
            native.provision_independent_replication_lane1023(&client,&receiver).unwrap();
            let frame = |effect_digest| {
                let evidence = ReplicationPeerEvidence::EffectVote(ReplicationEffectVote { voter: ReplicaId::new(voter), effect, membership_epoch: 1, effect_digest });
                let signer = key_id(key.verifying_key().as_bytes());
                let message = replication_peer_evidence_signing_message(policy.cluster,policy.trust_epoch,signer,&evidence).unwrap();
                let peer = SignedReplicationPeerEvidence { trust_epoch: 1, signer, evidence, signature: key.sign(&message).to_bytes() };
                let frame = ReplicationTransportFrame { cluster: policy.cluster, trust_epoch: 1, sender: ReplicaId::new(voter), sequence: 1,
                    payload: ReplicationTransportPayload::PeerEvidence(peer) };
                SignedReplicationTransportFrame { signature: key.sign(&replication_transport_signing_message(&frame).unwrap()).to_bytes(), frame }
            };
            let mut wrong = exact_digest; wrong.0[0] ^= 1;
            assert!(native.commit_independent_replication_transport1023(&trust,&frame(wrong),&client,&receiver).is_err());
            assert!(client.observe(&TransportSequenceQuery1014::new(&pins,1,&receiver).unwrap()).unwrap().record.is_none());
            let exact = frame(exact_digest);
            native.commit_independent_replication_transport1023(&trust,&exact,&client,&receiver).unwrap();
            native.commit_independent_replication_transport1023(&trust,&exact,&client,&receiver).unwrap();
            if idx == 0 {
                assert!(native.certify_replicated_effect_quorum564(ReplicationQuorumCertificate { effect, membership_epoch: 1,
                    acknowledged_by: [ReplicaId::new(1),ReplicaId::new(2)].into_iter().collect() }).is_err());
            }
            lanes.push((stop,worker,client,receiver,exact));
        }
        native.certify_replicated_effect_quorum564(ReplicationQuorumCertificate {
            effect, membership_epoch: 1,
            acknowledged_by: [ReplicaId::new(1), ReplicaId::new(2)].into_iter().collect(),
        }).unwrap();
        native.publish_replicated_effect564(effect).unwrap();
        let mut target = context.clone();
        target.schema = Schema::new(SchemaRevisionId::new(56_990));
        target.schema.define_relation_with_column_ids(context.schema.relation(relation).unwrap().clone(), vec![sid(56_991)]).unwrap();
        let program = kernel_transport::SchemaMigrationProgram::new(target.clone(), vec![], vec![
            kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite {
                target_relation: relation,
                transform: RelExpr::Union { left: Box::new(RelExpr::Scan(relation)), right: Box::new(RelExpr::Scan(relation)) },
            }),
        ]);
        let complement = DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule {
            source_schema: context.schema.revision, target_schema: target.schema.revision,
            lens_spec: kernel_lens::LensSpecId(sid(56_992)), semantic_pins: kernel_lens::SemanticManifestId(sid(56_993)),
            encoding_version: 1, complement: Value::Unit,
        }, kernel_lens::ComplementRetention::Forever);
        let wrong_delta = scan_delta(relation, &[99], &[1], &context, &registry);
        let wrong_mutations = [RevisionRelationMutation { relation, delta: &wrong_delta, object_field_writes: &[], authorization: kernel_durability::DurableRelationAuthorization::default() }];
        let wrong_branch = DurableRemoteAdoption566 { branch: ReplicationBranchId::new(70), ..adoption };
        let sorted = |rows: &[Vec<Value>]| {
            let mut values = rows.iter().map(|r| match r[0] { Value::I64(v) => v, _ => panic!() }).collect::<Vec<_>>(); values.sort(); values
        };
        let verify = |head: &RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>, expected: &[i64], migrated: bool| {
            let rows = head.physical_direct_root().relation(relation).unwrap().ordered().unwrap().into_iter().map(|(_, v)| v).collect::<Vec<_>>();
            let mut wanted = expected.to_vec(); wanted.sort();
            assert_eq!(sorted(&rows), wanted);
            assert_eq!(sorted(head.materialization(test_materialization_id()).unwrap().output_value(if migrated { &target } else { &context }, &registry).unwrap().rows()), wanted);
            assert!(head.violation_state().is_zero());
            cont1089_verify_semantic_oracle(head, &registry);
        };
        let mut attempts = 0;
        let mut initial_credit = None;
        let mut remote_debit = None;
        let mut local_debit = None;
        let second_delta = scan_delta(relation, &[9], &[4], &context, &registry);
        let second_mutations = [RevisionRelationMutation { relation, delta: &second_delta, object_field_writes: &[], authorization: kernel_durability::DurableRelationAuthorization::default() }];
        let migration = native.test_migrate_schema_progress_mode1115(ClientTransactionId::new(56_998), &context, &program, &complement, 4, staged, |attempt, candidate| {
            attempts += 1;
            if attempt == 0 {
                assert_eq!(native.test_lease_building_i0005(), Some(!staged));
                verify(&candidate.target, &[1,1,4,1,1,4], true);
                let before = native.test_lease_remaining1098().unwrap(); initial_credit = Some(before);
                if !baseline {
                    for (proof, edits) in [(wrong_branch, &mutations[..]), (adoption, &wrong_mutations[..]), (DurableRemoteAdoption566 { remote_effect: replicated_effect_id(origin, 2), branch }, &mutations[..])] {
                        assert!(native.adopt_published_remote_relation_data569(txid, source_id, context.revision(), proof, edits).is_err());
                        assert_eq!(native.test_lease_remaining1098(), Some(before));
                        assert_eq!(native.snapshot().unwrap().revision_id(), source_id);
                    }
                }
                let barrier = std::sync::Barrier::new(writers);
                let outcomes = std::thread::scope(|scope| {
                    let workers = (0..writers).map(|_|scope.spawn(||{
                        barrier.wait(); native.adopt_published_remote_relation_data569(txid,source_id,context.revision(),adoption,&mutations).unwrap()
                    })).collect::<Vec<_>>();
                    workers.into_iter().map(|worker|worker.join().unwrap()).collect::<Vec<_>>()
                });
                assert_eq!(outcomes.iter().filter(|r| matches!(r,DurableRuntimeCommitOutcome::Committed(_))).count(),1);
                assert_eq!(outcomes.iter().filter(|r| matches!(r,DurableRuntimeCommitOutcome::AlreadyCommitted{..})).count(),writers-1);
                if baseline { assert!(native.test_lease_remaining1098().is_none()); return; }
                let after = native.test_lease_remaining1098().unwrap();
                remote_debit=Some(after);
                assert_eq!(before.0 - after.0, 1); assert_eq!(before.1 - after.1, 18);
                assert_eq!(before.2 - after.2, native.test_source_wire1111(source_id,target_id)+4*160);
                assert!(before.3 > after.3);
                let snap = native.snapshot().unwrap(); assert_eq!(snap.revision_id(), target_id);
                assert_eq!(snap.physical_direct_root().relation(relation).unwrap().occurrence().occurrence_handles_in_logical_order(), source_handles);
                verify(snap.root(), &[1,4,8], false);
                assert!(matches!(native.adopt_published_remote_relation_data569(txid, source_id, context.revision(), adoption, &mutations).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
                assert!(native.adopt_published_remote_relation_data569(txid, source_id, context.revision(), wrong_branch, &mutations).is_err());
                assert_eq!(native.test_lease_remaining1098(), Some(after));
                println!("I0009 charge profile={profile} staged={staged} writers={writers} records={} coordinates={} bytes={} work={}", before.0-after.0, before.1-after.1, before.2-after.2, before.3-after.3);
            } else if attempt == 1 {
                assert!(!baseline);
                verify(&candidate.target, &[1,4,8,1,4,8], true);
                assert_eq!(native.test_lease_building_i0005(), Some(false));
                assert_eq!(native.test_lease_remaining1098(),remote_debit,"capture precedes retirement of this prefix");
                let before=native.test_lease_remaining1098().unwrap();
                let tx=ClientTransactionId::new(56_997);
                assert!(matches!(native.commit_current_schema_intent411(tx,target_id,context.revision(),&second_mutations,&DurableModelDelta::default()).unwrap(),DurableRuntimeCommitOutcome::Committed(_)));
                let after=native.test_lease_remaining1098().unwrap(); assert_eq!(before.0-after.0,1);
                local_debit=Some((before.0-after.0,before.1-after.1,before.2-after.2,before.3-after.3));
                assert!(matches!(native.commit_current_schema_intent411(tx,target_id,context.revision(),&second_mutations,&DurableModelDelta::default()).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));
                assert_eq!(native.test_lease_remaining1098(),Some(after));
                verify(native.snapshot().unwrap().root(), &[1,8,9],false);
            } else {
                assert_eq!(attempt,2);
                let init=initial_credit.unwrap();let debt=local_debit.unwrap();
                assert_eq!(native.test_lease_remaining1098(),Some((init.0-debt.0,init.1-debt.1,init.2-debt.2,init.3-debt.3)),"only the synchronized remote prefix is refunded; local suffix remains charged");
                verify(&candidate.target,&[1,8,9,1,8,9],true);
            }
        });
        if baseline { assert!(migration.is_err()); assert_eq!(attempts, 1); }
        else { migration.unwrap(); assert_eq!(attempts, 3); }
        drop(native);
        let cold = open().unwrap();
        assert!(matches!(cold.adopt_published_remote_relation_data569(txid, source_id, context.revision(), adoption, &mutations).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
        assert!(cold.adopt_published_remote_relation_data569(txid, source_id, context.revision(), wrong_branch, &mutations).is_err());
        if baseline { verify(cold.snapshot().unwrap().root(), &[1,4,8], false); }
        else {
            verify(cold.snapshot().unwrap().root(), &[1,8,9,1,8,9], true);
            assert_eq!(cold.snapshot().unwrap().revision_id(), RevisionId::new(56_903));
            let next_delta = scan_delta(relation, &[10], &[1], &target, &registry);
            let next_mutations = [RevisionRelationMutation { relation, delta: &next_delta, object_field_writes: &[], authorization: kernel_durability::DurableRelationAuthorization::default() }];
            assert!(matches!(cold.commit_current_schema_intent411(ClientTransactionId::new(56_999), RevisionId::new(56_903), target.revision(), &next_mutations, &DurableModelDelta::default()).unwrap(), DurableRuntimeCommitOutcome::Committed(_)));
            verify(cold.snapshot().unwrap().root(), &[8,9,1,8,9,10], true);
            match cold.checkpoint_rowless458() {
                Ok(_) => { cold.compact_obsolete_generations_rowless456().unwrap(); println!("I0009 checkpoint PASS profile={profile} staged={staged}"); },
                Err(error) => { println!("I0009 checkpoint BLOCKED profile={profile} staged={staged}: {error:?}"); },
            }
        }
        drop(cold);
        let cold = open().unwrap();
        verify(cold.snapshot().unwrap().root(), if baseline { &[1,4,8] } else { &[8,9,1,8,9,10] }, !baseline);
        assert!(matches!(cold.adopt_published_remote_relation_data569(txid, source_id, context.revision(), adoption, &mutations).unwrap(), DurableRuntimeCommitOutcome::AlreadyCommitted { .. }));
        drop(cold);
        for (stop,worker,_,_,_) in lanes { stop.store(true,Ordering::Release); worker.join().unwrap(); }
        std::fs::remove_dir_all(case).unwrap();
        println!("I0009 remote profile={profile} staged={staged} baseline={baseline} writers={writers} PASS");
    }
}

#[test]
fn ingress_i0009_remote_rolling_lease() {
    if std::env::var_os("CFMD_I0009_BASELINE").is_some() { ingress_i0009_remote_case(0, false, true, 1); return; }
    for profile in 0..3 { for staged in [false,true] { ingress_i0009_remote_case(profile, staged, false, 1); } }
}

#[test]
fn ingress_i0009_remote_concurrent_retry() {
    for profile in 0..3 { for staged in [false,true] { for writers in [4,16] { ingress_i0009_remote_case(profile, staged, false, writers); } } }
}

#[test]
#[cfg(target_os = "linux")]
fn ingress_i0009_cascade_crash_worker() {
    let Some(file) = std::env::var_os("CFMD_INGRESS_I0009_CASCADE_FILE") else { return; };
    let mode = std::env::var("CFMD_INGRESS_I0009_CASCADE_MODE").unwrap().parse().unwrap();
    let staged = std::env::var("CFMD_INGRESS_I0009_CASCADE_STAGED").unwrap() == "1";
    ingress_i0009_object_cascade_case_at(mode, staged, false, true, true, Some(std::path::Path::new(&file)), false);
    panic!("missed cascade crash boundary");
}

#[test]
#[cfg(target_os = "linux")]
fn ingress_i0009_literal_cascade_crash_matrix() {
    cont1153_cascade_crash_cases(&["before_prepare", "after_prepare", "after_commit"], None);
}

#[test]
#[cfg(target_os = "linux")]
fn cont1153_cascade_reprepare_crash_matrix() {
    for fault in ["before_write", "torn_body", "torn_root", "after_sync"] {
        cont1153_cascade_crash_cases(&["after_prepare"], Some(fault));
    }
}

#[test]
#[cfg(target_os = "linux")]
fn cont1153_cascade_reprepare_worker() {
    let Some(file) = std::env::var_os("CFMD_CONT1153_CASCADE_RETRY_FILE") else { return; };
    let mode: u64 = std::env::var("CFMD_INGRESS_I0009_CASCADE_MODE").unwrap().parse().unwrap();
    let staged = std::env::var("CFMD_INGRESS_I0009_CASCADE_STAGED").unwrap() == "1";
    let base = 2_109_000 + mode*100 + u64::from(staged)*10;
    let cold = cont1115_bootstrap_open(std::path::Path::new(&file), mode);
    let head = cold.snapshot().unwrap();
    let context = head.source_semantic_context460();
    let edge = sid(base+7);
    let delta = RelationDelta { inserted: vec![], removed: vec![vec![
        Value::HistoricalEntityId { entity_type: sid(base+1), id: EntityId::new(u128::from(base+33)) },
        Value::HistoricalEntityId { entity_type: sid(base+2), id: EntityId::new(u128::from(base+34)) },
    ]], result_type: RelExpr::Scan(edge).typecheck(context, cold.semantic_registry()).unwrap() };
    let edits = [RevisionRelationMutation { relation: edge, delta: &delta,
        authorization: kernel_durability::DurableRelationAuthorization { relation_write:true,..Default::default() }, object_field_writes: &[] }];
    cold.commit_current_schema_cascade_intent455(ClientTransactionId::new(u128::from(base+51)), RevisionId::new(base), context.revision(), &edits, &DurableModelDelta::default()).unwrap();
    panic!("missed cascade replacement PREPARE crash boundary");
}

#[cfg(target_os = "linux")]
fn cont1153_cascade_crash_cases(points: &[&str], replacement_fault: Option<&str>) {
    for mode in 0..3u64 { for staged in [false,true] { for &point in points {
        let base=2_109_000+mode*100+u64::from(staged)*10;
        let dir=durable_test_dir(&format!("ingress-i0009-cascade-crash-{mode}-{staged}-{point}"));
        let file=if mode==0{dir.join("db")}else{dir.join("db.cfmd")}; let marker=dir.join("marker");
        ingress_i0009_object_cascade_case_at(mode, staged, false, true, true, Some(&file), true);
        let seed=cont1115_bootstrap_open(&file,mode);
        let initial=seed.snapshot().unwrap(); let context=initial.source_semantic_context460().clone(); let registry=seed.semantic_registry().clone();
        let removed_entities=BTreeSet::from([EntityId::new(u128::from(base+34)),EntityId::new(u128::from(base+35))]);
        let kinds=[sid(base+1),sid(base+2),sid(base+3)]; let objects=[sid(base+4),sid(base+5),sid(base+6)];
        let edges=[sid(base+7),sid(base+8)]; let bag=sid(base+9);
        let (_,_,left,right,_)=two_relation_context();
        let relations=objects.into_iter().chain(edges).chain([bag,left,right]).collect::<Vec<_>>();
        let initial_state=initial.rowless_revision().clone_non_relation_state();
        let mut expected=initial_state.clone();
        {
            let target=expected.non_relation_mut();
            for (kind,entity) in [(kinds[1],EntityId::new(u128::from(base+34))),(kinds[2],EntityId::new(u128::from(base+35)))] {
                assert!(target.lifecycle.entities.remove(&entity)); assert!(target.lifecycle.roots.remove(&entity));
                assert!(target.carriers.get_mut(&kind).unwrap().remove(&entity));
            }
            target.fields.remove_owners(&removed_entities);
        }
        let before_rows=relations.iter().map(|&r|(r,initial.physical_direct_root().relation(r).unwrap().ordered().unwrap())).collect::<BTreeMap<_,_>>();
        let has_deleted=|row:&Vec<Value>|row.iter().any(|v|matches!(v,Value::HistoricalEntityId{id,..} if removed_entities.contains(id)));
        let expected_rows=before_rows.iter().map(|(&rel,rows)|(rel,rows.iter().filter(|(_,row)|!has_deleted(row)).cloned().collect::<Vec<_>>())).collect::<BTreeMap<_,_>>();
        drop(initial); drop(seed);
        let mut child=std::process::Command::new(std::env::current_exe().unwrap())
            .arg("--exact").arg("tests::ingress_i0009_cascade_crash_worker").arg("--nocapture")
            .env("CFMD_INGRESS_I0009_CASCADE_FILE",&file).env("CFMD_INGRESS_I0009_CASCADE_MODE",mode.to_string())
            .env("CFMD_INGRESS_I0009_CASCADE_STAGED",if staged{"1"}else{"0"})
            .env("CFMD_CONT1118_MIXED_FAULT",point).env("CFMD_CONT1118_MIXED_MARKER",&marker)
            .env_remove("CFMD_ALLOC_PHASES").spawn().unwrap();
        let deadline=std::time::Instant::now()+std::time::Duration::from_secs(30);
        while !marker.is_file(){
            if let Some(status)=child.try_wait().unwrap(){panic!("cascade child exited before {mode}/{staged}/{point}: {status}");}
            if std::time::Instant::now()>=deadline{child.kill().unwrap();child.wait().unwrap();panic!("cascade crash timeout {point}");}
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        child.kill().unwrap();child.wait().unwrap();std::fs::remove_file(&marker).unwrap();
        if let Some(fault) = replacement_fault {
            assert_eq!(point, "after_prepare");
            let child = std::process::Command::new(std::env::current_exe().unwrap())
                .arg("--exact").arg("tests::cont1153_cascade_reprepare_worker").arg("--nocapture")
                .env("CFMD_CONT1153_CASCADE_RETRY_FILE", &file)
                .env("CFMD_INGRESS_I0009_CASCADE_MODE", mode.to_string())
                .env("CFMD_INGRESS_I0009_CASCADE_STAGED", if staged { "1" } else { "0" })
                .env("CFMD_CONT1153_REPREPARE_FAULT", fault)
                .env("CFMD_CONT1153_REPREPARE_MARKER", &marker)
                .env_remove("CFMD_CONT1118_MIXED_FAULT").env_remove("CFMD_CONT1118_MIXED_MARKER")
                .env_remove("CFMD_ALLOC_PHASES").spawn().unwrap();
            cont1152_wait_kill(child, &marker, "cascade replacement PREPARE");
        }
        let verify=|cold:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>,committed:bool|{
            let head=cold.snapshot().unwrap(); assert_eq!(head.revision_id(),RevisionId::new(base+u64::from(committed)));
            assert_eq!(head.source_semantic_context460(),&context);
            assert_eq!(&head.rowless_revision().clone_non_relation_state(),if committed{&expected}else{&initial_state});
            for rel in &relations {assert_eq!(&head.physical_direct_root().relation(*rel).unwrap().ordered().unwrap(),if committed{&expected_rows[rel]}else{&before_rows[rel]});}
            let mat=kernel_types::MaterializationId::new(u128::from(base+44));
            assert_eq!(head.materialization(mat).unwrap().output_value(&context,&registry).unwrap().rows(),&[vec![Value::I64(2)]]);
            let sem=head.rowless_revision(); let reader=PinnedDirectRelationRead::bind(head.physical_direct_root(),head.revision_id()).unwrap();
            let rebuilt=kernel_revision::RowlessRevisionCandidate::build_checkpoint_from_admitted_source(sem.id(),&context,&registry,sem.clone_non_relation_state(),&reader).unwrap();
            assert!(sem.dense_type_extents().equivalent_memberships1052(rebuilt.dense_type_extents()));
            assert!(kernel_validation::dynamic_violation_measure_from_source(&context,&registry,rebuilt.non_relation_view().fields,rebuilt.dense_type_extents(),&reader,rebuilt.model_rule_witnesses()).unwrap().is_zero());
            assert!(head.violation_state().is_zero());
        };
        let cold=cont1115_bootstrap_open(&file,mode); let committed=point=="after_commit"; verify(&cold,committed);
        let delta=RelationDelta{inserted:vec![],removed:vec![vec![Value::HistoricalEntityId{entity_type:kinds[0],id:EntityId::new(u128::from(base+33))},Value::HistoricalEntityId{entity_type:kinds[1],id:EntityId::new(u128::from(base+34))}]],result_type:RelExpr::Scan(edges[0]).typecheck(&context,&registry).unwrap()};
        let edits=[RevisionRelationMutation{relation:edges[0],delta:&delta,authorization:kernel_durability::DurableRelationAuthorization{relation_write:true,..Default::default()},object_field_writes:&[]}];
        let tx=ClientTransactionId::new(u128::from(base+51));
        let retry=cold.commit_current_schema_cascade_intent455(tx,RevisionId::new(base),context.revision(),&edits,&DurableModelDelta::default());
        let outcome=retry.unwrap();
        assert_eq!(matches!(outcome,DurableRuntimeCommitOutcome::AlreadyCommitted{..}),committed);
        verify(&cold,true);
        drop(cold);let cold=cont1115_bootstrap_open(&file,mode);verify(&cold,true);
        assert!(matches!(cold.commit_current_schema_cascade_intent455(tx,RevisionId::new(base),context.revision(),&edits,&DurableModelDelta::default()).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));
        verify(&cold,true);drop(cold);
        std::fs::remove_dir_all(dir).unwrap();
        println!("CONT1153 cascade crash mode={mode} staged={staged} point={point} fault={replacement_fault:?} recovery PASS retry=PASS");
    }}}
}
