use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::path::PathBuf;

use kernel_auth::{KeyId, Sha256Digest, sha256};
use kernel_change::RevisionEffectId;
use kernel_types::RevisionId;
use sha2::Sha256;

use super::codec::encode_membership_vote;
use super::{
    DurableSequencerOrder, ReplicaId, ReplicatedEffectEnvelope, ReplicationAuthenticationReceipt,
    ReplicationBranchHead, ReplicationBranchId, ReplicationCheckpointInstallAck828,
    ReplicationDecisionLock, ReplicationDecisionVote, ReplicationInstalledSource835,
    ReplicationJointMembershipAck, ReplicationJointMembershipCertificate,
    ReplicationLeaderCertificate, ReplicationLockSummary, ReplicationMembership,
    ReplicationMembershipVote, ReplicationPeerAuthPolicy, ReplicationQuorumAvailability,
    ReplicationQuorumCertificate, ReplicationSourceIssue834, SignedReplicationPeerEvidence,
    replication_membership_digest,
};
use crate::runtime::DurabilityError;

fn corruption(offset: usize, reason: &'static str) -> DurabilityError {
    DurabilityError::Corruption { offset, reason }
}

fn membership_vote_index(
    vote: &ReplicationMembershipVote,
) -> Result<MembershipVoteIndex, DurabilityError> {
    let successor_digest = replication_membership_digest(&vote.next)?;
    let payload_digest = sha256(&encode_membership_vote(vote)?);
    Ok(MembershipVoteIndex {
        term: vote.term,
        successor_digest,
        payload_digest,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct AuthenticatedRecoveryAckIndex {
    leader: ReplicaId,
    trust_epoch: u64,
    payload_digest: Sha256Digest,
    lock_frontier_digest: Sha256Digest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct MembershipVoteIndex {
    term: u64,
    successor_digest: Sha256Digest,
    payload_digest: Sha256Digest,
}

#[derive(Debug)]
struct SemanticAuthorityBaseReplay {
    expected_records: usize,
    record_count: usize,
    canonical_len: u64,
    hasher: Sha256,
    decoder: semantic_snapshot::SemanticAuthorityRecordDecoder,
}

#[derive(Debug)]
pub(crate) struct ReplicationAuthorityJournal {
    path: PathBuf,
    file: Option<File>,
    single_file_capture: bool,
    pending_single_file_frames: Vec<Vec<u8>>,
    live_single_file_frames: Vec<Vec<u8>>,
    semantic_base_replay: Option<SemanticAuthorityBaseReplay>,
    effects: BTreeMap<RevisionEffectId, ReplicatedEffectEnvelope>,
    branches: BTreeMap<ReplicationBranchId, ReplicationBranchHead>,
    revision_frontiers: BTreeMap<RevisionId, BTreeSet<RevisionEffectId>>,
    ordered_slots: BTreeMap<DurableSequencerOrder, RevisionEffectId>,
    sequencer_epochs: BTreeMap<ReplicaId, u64>,
    memberships: BTreeMap<u64, ReplicationMembership>,
    current_membership_epoch: Option<u64>,
    quorum_certificates: BTreeMap<RevisionEffectId, ReplicationQuorumCertificate>,
    effect_votes: BTreeMap<(u64, u64, ReplicaId), crate::replication::ReplicationEffectVote>,
    membership_votes: BTreeMap<(u64, ReplicaId), MembershipVoteIndex>,
    membership_vote_successors: BTreeMap<Sha256Digest, ReplicationMembership>,
    promised_terms: BTreeMap<(u64, ReplicaId), u64>,
    highest_promised_terms: BTreeMap<u64, u64>,
    leader_votes: BTreeMap<(u64, u64, ReplicaId), ReplicaId>,
    leader_certificates: BTreeMap<(u64, u64), ReplicationLeaderCertificate>,
    decision_votes: BTreeMap<(u64, u64, u64, ReplicaId), ReplicationDecisionVote>,
    decision_locks: BTreeMap<u64, ReplicationDecisionLock>,
    highest_decision_lock_term: u64,
    joint_membership_certificates: BTreeMap<u64, ReplicationJointMembershipCertificate>,
    peer_auth_policy: Option<ReplicationPeerAuthPolicy>,
    external_receiver_enrollment976: Option<crate::ReceiverExternalEnrollment976>,
    receiver_witness_enrollment980: Option<crate::ReceiverWitnessEnrollment980>,
    observed_external_floors978: BTreeMap<
        (ReplicaId, ReplicationBranchId),
        observed_external_floor978::ObservedExternalFloor978,
    >,
    historical_trust_anchor861: Option<super::HistoricalTrustAnchor861>,
    historical_trust_transitions861: Vec<super::HistoricalTrustTransition860>,
    authenticated_evidence: BTreeMap<Sha256Digest, ReplicationAuthenticationReceipt>,
    authenticated_evidence_index: BTreeMap<(u64, ReplicaId, Sha256Digest), KeyId>,
    joint_membership_acks: BTreeMap<(u64, u64, ReplicaId), ReplicationJointMembershipAck>,
    recovery_acks: BTreeMap<(u64, u64, ReplicaId), AuthenticatedRecoveryAckIndex>,
    recovery_lock_frontiers: BTreeMap<Sha256Digest, Vec<ReplicationLockSummary>>,
    checkpoint_install_acks: BTreeMap<(u64, ReplicaId, u64), CheckpointInstallWitness>,
    source_issues:
        BTreeMap<(u64, ReplicaId, ReplicationBranchId, u64), SignedReplicationPeerEvidence>,
    native_source_births859: BTreeMap<(u64, ReplicaId, ReplicationBranchId, u64), Sha256Digest>,
    retirement_preparations968: BTreeMap<(u64, ReplicaId, ReplicationBranchId, u64), Sha256Digest>,
    owner_rosters969:
        BTreeMap<(u64, ReplicaId, ReplicationBranchId, u64), super::OriginalSourceOwnerRoster969>,
    reader_admissions970: BTreeMap<
        (
            u64,
            ReplicaId,
            ReplicationBranchId,
            u64,
            ReplicaId,
            Sha256Digest,
        ),
        SignedReplicationPeerEvidence,
    >,
    reader_releases970: BTreeMap<
        (
            u64,
            ReplicaId,
            ReplicationBranchId,
            u64,
            ReplicaId,
            Sha256Digest,
        ),
        SignedReplicationPeerEvidence,
    >,
    transport_lanes1015:
        BTreeMap<(u64, ReplicaId), transport_lane1015::TransportLaneCheckpoint1015>,
    transport_commits913: BTreeMap<(u64, ReplicaId), (u64, Sha256Digest)>,
    transport_slots1012: BTreeMap<[u8; 32], TransportSlotReceipt1012>,
    historical_replacements922: BTreeMap<
        (
            u64,
            ReplicaId,
            ReplicationBranchId,
            u64,
            ReplicaId,
            RevisionEffectId,
        ),
        (RevisionId, RevisionId, Sha256Digest),
    >,
    source_historical_acks923: BTreeMap<
        (
            u64,
            ReplicaId,
            ReplicationBranchId,
            u64,
            ReplicaId,
            RevisionEffectId,
        ),
        SignedReplicationPeerEvidence,
    >,
    pinned_remote_source_floors925: BTreeMap<
        (
            ReplicaId,
            ReplicationBranchId,
            ReplicaId,
            u64,
            u64,
            RevisionEffectId,
        ),
        remote_floor925::PinnedSourceFloor925,
    >,
    source_installations: BTreeMap<
        (u64, ReplicaId, ReplicationBranchId, u64, ReplicaId),
        SignedReplicationPeerEvidence,
    >,
    quorum_availability: Option<ReplicationQuorumAvailability>,
    published_effects: BTreeSet<RevisionEffectId>,
    published_branches: BTreeMap<ReplicationBranchId, ReplicationBranchHead>,
    poisoned: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum CheckpointInstallWitness {
    Legacy(ReplicationCheckpointInstallAck828),
    Signed {
        ack: ReplicationCheckpointInstallAck828,
        trust_epoch: u64,
        signer: KeyId,
        signature: [u8; 64],
    },
}

impl CheckpointInstallWitness {
    pub(super) fn ack(&self) -> ReplicationCheckpointInstallAck828 {
        match self {
            Self::Legacy(ack) | Self::Signed { ack, .. } => *ack,
        }
    }

    pub(super) fn signed(&self) -> Option<SignedReplicationPeerEvidence> {
        let Self::Signed {
            ack,
            trust_epoch,
            signer,
            signature,
        } = self
        else {
            return None;
        };
        Some(SignedReplicationPeerEvidence {
            trust_epoch: *trust_epoch,
            signer: *signer,
            evidence: crate::replication::ReplicationPeerEvidence::CheckpointInstallAck(*ack),
            signature: *signature,
        })
    }
}

mod authentication;
mod causal_owner915;
mod composite_closure896;
pub(crate) use causal_owner915::project_local_effects916;
mod availability;
mod decision;
mod effects;
mod election;
mod historical_trust;
mod joint_transport1018;
mod journal_io;
mod lifecycle;
mod membership;
mod replay;
mod transport_commit913;
mod transport_lane1015;
#[cfg(all(test, target_os = "linux"))]
pub(crate) use joint_transport1018::joint_crash1018;
pub(crate) use transport_commit913::TransportSlotReceipt1012;
mod historical_replacement922;
pub(crate) mod observed_external_floor978;
mod owner_roster969;
mod reader_capability970;
mod receiver_enrollment976;
mod remote_floor925;
mod segments;
mod semantic_snapshot;
mod source_retirement968;
mod witness_enrollment980;
pub(crate) use semantic_snapshot::ReplicationAuthoritySemanticSnapshot;

pub(crate) use segments::{
    ReplicationAuthorityFrameSlice, ReplicationAuthorityFrameSource,
    ReplicationAuthorityLocatorRoot, ReplicationAuthoritySegmentExtent,
    ReplicationAuthoritySegmentId, ReplicationAuthoritySegmentPlan, locator_stored_len,
    recover_locator_chain, replay_indexed_segment_object_chain, write_locator_node,
    write_segment_object,
};

impl ReplicationAuthorityJournal {
    /// Fail-closed and exhaustive. Adding a new journal field makes this
    /// projection fail to compile until its retention ownership is classified.
    pub(crate) fn retention_pins827(&self) -> super::ReplicationRetentionPins827 {
        let Self {
            path: _,
            file: _,
            single_file_capture: _,
            pending_single_file_frames,
            live_single_file_frames,
            semantic_base_replay,
            effects,
            branches,
            revision_frontiers,
            ordered_slots,
            sequencer_epochs,
            memberships,
            current_membership_epoch,
            quorum_certificates,
            effect_votes,
            membership_votes,
            membership_vote_successors,
            promised_terms,
            highest_promised_terms,
            leader_votes,
            leader_certificates,
            decision_votes,
            decision_locks,
            highest_decision_lock_term,
            joint_membership_certificates,
            peer_auth_policy,
            external_receiver_enrollment976,
            receiver_witness_enrollment980,
            observed_external_floors978,
            historical_trust_anchor861,
            historical_trust_transitions861,
            authenticated_evidence,
            authenticated_evidence_index,
            joint_membership_acks,
            recovery_acks,
            recovery_lock_frontiers,
            checkpoint_install_acks,
            source_issues,
            native_source_births859,
            retirement_preparations968,
            owner_rosters969,
            reader_admissions970,
            reader_releases970,
            source_installations,
            transport_lanes1015,
            transport_commits913,
            transport_slots1012,
            historical_replacements922,
            source_historical_acks923,
            pinned_remote_source_floors925,
            quorum_availability,
            published_effects,
            published_branches,
            poisoned,
        } = self;
        super::ReplicationRetentionPins827 {
            causal: effects.len()
                + branches.len()
                + revision_frontiers.len()
                + ordered_slots.len()
                + sequencer_epochs.len(),
            membership: memberships.len()
                + usize::from(current_membership_epoch.is_some())
                + membership_votes.len()
                + membership_vote_successors.len()
                + joint_membership_certificates.len()
                + joint_membership_acks.len(),
            consensus: quorum_certificates.len()
                + effect_votes.len()
                + promised_terms.len()
                + highest_promised_terms.len()
                + leader_votes.len()
                + leader_certificates.len()
                + decision_votes.len()
                + decision_locks.len()
                + usize::from(*highest_decision_lock_term != 0)
                + usize::from(quorum_availability.is_some()),
            authentication: usize::from(external_receiver_enrollment976.is_some())
                + usize::from(receiver_witness_enrollment980.is_some())
                + usize::from(peer_auth_policy.is_some())
                + usize::from(historical_trust_anchor861.is_some())
                + historical_trust_transitions861.len()
                + authenticated_evidence.len()
                + observed_external_floors978.len()
                + authenticated_evidence_index.len(),
            recovery: recovery_acks.len()
                + recovery_lock_frontiers.len()
                + checkpoint_install_acks.len()
                + source_issues.len()
                + native_source_births859.len()
                + retirement_preparations968.len()
                + owner_rosters969.len()
                + reader_admissions970.len()
                + reader_releases970.len()
                + source_installations.len()
                + transport_lanes1015
                    .values()
                    .map(|lane| 1 + lane.records.len())
                    .sum::<usize>()
                + transport_commits913.len()
                + transport_slots1012.len()
                + historical_replacements922.len()
                + source_historical_acks923.len()
                + pinned_remote_source_floors925.len(),
            publication: published_effects.len() + published_branches.len(),
            storage: pending_single_file_frames.len()
                + live_single_file_frames.len()
                + usize::from(semantic_base_replay.is_some())
                + usize::from(*poisoned),
        }
    }

    /// Derived from the one replayed authority. Missing source-generation keys
    /// for causal/consensus/membership readers remain unresolved, never guessed.
    pub(crate) fn dependency_frontier830(&self) -> super::ReplicationDependencyFrontier830 {
        let total = self.retention_pins827();
        let mut frontier = super::ReplicationDependencyFrontier830 {
            unresolved: total,
            total,
            ..Default::default()
        };
        for (&(epoch, voter, generation), witness) in &self.checkpoint_install_acks {
            frontier
                .checkpoint_install_claims
                .entry(generation)
                .or_default()
                .entry(epoch)
                .or_default()
                .insert(voter);
            if witness.signed().is_some() {
                frontier
                    .retained_signature_claims
                    .entry(generation)
                    .or_default()
                    .entry(epoch)
                    .or_default()
                    .insert(voter);
            }
            frontier.unresolved.recovery -= 1;
        }
        for key in self.source_issues.keys() {
            frontier.source_issues.insert(*key);
            frontier.unresolved.recovery -= 1;
        }
        for (&(epoch, origin, branch, generation, installer), _) in &self.source_installations {
            frontier
                .source_installation_claims
                .entry((epoch, origin, branch, generation))
                .or_default()
                .insert(installer);
            frontier.unresolved.recovery -= 1;
        }
        // Each attributed owner was first recorded with an exact effect ID.
        // The immutable source binding was admitted with that original effect;
        // no revision-id guessing or second authority is involved.
        let source_of = |effect: &RevisionEffectId| {
            self.effects.get(effect).and_then(|envelope| {
                envelope
                    .source_binding
                    .map(|binding| super::ReplicatedSourceKey831 {
                        origin: envelope.origin,
                        branch: envelope.branch,
                        membership_epoch: binding.membership_epoch,
                        source_generation: binding.material.source_generation,
                    })
            })
        };
        let mut add_owner =
            |effect: &RevisionEffectId, owner: super::ReplicationSourceOwner837, category: u8| {
                if let Some(source) = source_of(effect) {
                    frontier
                        .source_owners
                        .entry(source)
                        .or_default()
                        .insert(owner);
                    match category {
                        0 => frontier.unresolved.causal -= 1,
                        1 => frontier.unresolved.consensus -= 1,
                        2 => frontier.unresolved.publication -= 1,
                        _ => unreachable!(),
                    }
                }
            };
        use super::ReplicationSourceOwner837 as Owner;
        for effect in self.effects.keys() {
            add_owner(effect, Owner::CausalEffect(*effect), 0);
        }
        for (slot, effect) in &self.ordered_slots {
            add_owner(effect, Owner::SequencerSlot(*slot), 0);
        }
        for effect in self.quorum_certificates.keys() {
            add_owner(effect, Owner::QuorumCertificate(*effect), 1);
        }
        for (&(epoch, position, voter), vote) in &self.effect_votes {
            add_owner(&vote.effect, Owner::EffectVote(epoch, position, voter), 1);
        }
        for (&(epoch, term, position, voter), vote) in &self.decision_votes {
            add_owner(
                &vote.effect,
                Owner::DecisionVote(epoch, term, position, voter),
                1,
            );
        }
        for (&position, lock) in &self.decision_locks {
            add_owner(&lock.effect, Owner::DecisionLock(position), 1);
        }
        for effect in &self.published_effects {
            add_owner(effect, Owner::PublishedEffect(*effect), 2);
        }
        frontier.composite_readers = composite_closure896::composite_views896(self);
        frontier.expected_composite_readers =
            self.branches.len() + self.revision_frontiers.len() + self.published_branches.len();
        // Branch heads, revision frontiers and all source-free protocols still
        // pin their original records. Source attribution never discharges them.
        debug_assert!(frontier.conserves_authority());
        frontier
    }

    pub(crate) fn verified_source_issue834(
        &self,
        trust: &kernel_auth::TrustRootSet,
        expected: &ReplicationSourceIssue834,
    ) -> bool {
        let Some(policy) = &self.peer_auth_policy else {
            return false;
        };
        if trust.epoch() != policy.trust_epoch || self.poisoned {
            return false;
        }
        let Some(signed) = self.source_issues.get(&(
            expected.membership_epoch,
            expected.origin,
            expected.branch,
            expected.source_generation,
        )) else {
            return false;
        };
        if signed.evidence != crate::replication::ReplicationPeerEvidence::SourceIssue(*expected)
            || signed.trust_epoch != policy.trust_epoch
            || policy.peer_keys.get(&expected.origin) != Some(&signed.signer)
        {
            return false;
        }
        let Ok(receipt) = crate::replication::codec::authentication_receipt(signed) else {
            return false;
        };
        if self.authenticated_evidence.get(&receipt.proof_digest) != Some(&receipt)
            || self.authenticated_evidence_index.get(&(
                receipt.trust_epoch,
                receipt.voter,
                receipt.payload_digest,
            )) != Some(&receipt.signer)
        {
            return false;
        }
        let Ok(message) = crate::replication::replication_peer_evidence_signing_message(
            policy.cluster,
            signed.trust_epoch,
            signed.signer,
            &signed.evidence,
        ) else {
            return false;
        };
        trust
            .verify_message(signed.signer, &message, &signed.signature)
            .is_ok()
    }

    pub(crate) fn verified_signed_source_issue845(
        &self,
        trust: &kernel_auth::TrustRootSet,
        expected: &ReplicationSourceIssue834,
    ) -> Option<(super::ReplicationClusterId, SignedReplicationPeerEvidence)> {
        if !self.verified_source_issue834(trust, expected) {
            return None;
        }
        let policy = self.peer_auth_policy.as_ref()?;
        let signed = self.source_issues.get(&(
            expected.membership_epoch,
            expected.origin,
            expected.branch,
            expected.source_generation,
        ))?;
        Some((policy.cluster, signed.clone()))
    }

    /// Independently verifies both the first issuer and the installer's exact
    /// original signature and receipt, including after semantic compaction.
    /// This is an authenticated observation, NEVER permission to erase history.
    pub(crate) fn verified_installed_source835(
        &self,
        trust: &kernel_auth::TrustRootSet,
        expected: &ReplicationInstalledSource835,
    ) -> bool {
        if !self.verified_source_issue834(trust, &expected.source) || self.poisoned {
            return false;
        }
        let Some(policy) = &self.peer_auth_policy else {
            return false;
        };
        let key = (
            expected.source.membership_epoch,
            expected.source.origin,
            expected.source.branch,
            expected.source.source_generation,
            expected.installer,
        );
        let Some(signed) = self.source_installations.get(&key) else {
            return false;
        };
        if signed.evidence
            != crate::replication::ReplicationPeerEvidence::InstalledSource(*expected)
            || signed.trust_epoch != policy.trust_epoch
            || policy.peer_keys.get(&expected.installer) != Some(&signed.signer)
        {
            return false;
        }
        let Ok(receipt) = crate::replication::codec::authentication_receipt(signed) else {
            return false;
        };
        if self.authenticated_evidence.get(&receipt.proof_digest) != Some(&receipt)
            || self.authenticated_evidence_index.get(&(
                receipt.trust_epoch,
                receipt.voter,
                receipt.payload_digest,
            )) != Some(&receipt.signer)
        {
            return false;
        }
        let Ok(message) = crate::replication::replication_peer_evidence_signing_message(
            policy.cluster,
            signed.trust_epoch,
            signed.signer,
            &signed.evidence,
        ) else {
            return false;
        };
        trust
            .verify_message(signed.signer, &message, &signed.signature)
            .is_ok()
    }

    /// This witnesses only unanimous signed peer statements. It never grants
    /// retention release: the caller must additionally verify its local source,
    /// current checkpoint generation, actual installation and rejoin fencing.
    pub(crate) fn has_signed_checkpoint_install_coverage828(
        &self,
        expected: &ReplicationCheckpointInstallAck828,
    ) -> bool {
        let Some(membership) = self.current_membership() else {
            return false;
        };
        let Some(policy) = &self.peer_auth_policy else {
            return false;
        };
        if membership.epoch != expected.membership_epoch
            || self.memberships.len() != 1
            || !self.joint_membership_certificates.is_empty()
            || !self.membership_votes.is_empty()
            || !self.membership_vote_successors.is_empty()
            || !self.joint_membership_acks.is_empty()
            || !self.pending_single_file_frames.is_empty()
            || self.poisoned
        {
            return false;
        }
        membership.members.iter().all(|voter| {
            let Some(ack) = self.checkpoint_install_acks.get(&(
                expected.membership_epoch,
                *voter,
                expected.source_generation,
            )) else {
                return false;
            };
            let mut peer_expected = *expected;
            peer_expected.voter = *voter;
            if ack.ack() != peer_expected || ack.signed().is_none() {
                return false;
            }
            let Ok((_, payload)) = crate::replication::codec::encode_peer_evidence(
                &crate::replication::ReplicationPeerEvidence::CheckpointInstallAck(ack.ack()),
            ) else {
                return false;
            };
            let digest = sha256(&payload);
            self.authenticated_evidence_index
                .get(&(policy.trust_epoch, *voter, digest))
                == policy.peer_keys.get(voter)
        })
    }

    pub(crate) fn checkpoint_install_ack828(
        &self,
        membership_epoch: u64,
        voter: ReplicaId,
        source_generation: u64,
    ) -> Option<ReplicationCheckpointInstallAck828> {
        self.checkpoint_install_acks
            .get(&(membership_epoch, voter, source_generation))
            .map(CheckpointInstallWitness::ack)
    }

    /// Independently re-verifies every retained original Ed25519 signature against
    /// caller-supplied trust roots after any compaction or cold replay. A legacy
    /// carrier record without raw signature can never satisfy this predicate.
    pub(crate) fn verified_checkpoint_install_coverage829(
        &self,
        trust: &kernel_auth::TrustRootSet,
        expected: &ReplicationCheckpointInstallAck828,
    ) -> bool {
        if !self.has_signed_checkpoint_install_coverage828(expected) {
            return false;
        }
        let Some(policy) = &self.peer_auth_policy else {
            return false;
        };
        if trust.epoch() != policy.trust_epoch {
            return false;
        }
        let Some(membership) = self.current_membership() else {
            return false;
        };
        membership.members.iter().all(|voter| {
            let Some(signed) = self
                .checkpoint_install_acks
                .get(&(
                    expected.membership_epoch,
                    *voter,
                    expected.source_generation,
                ))
                .and_then(CheckpointInstallWitness::signed)
            else {
                return false;
            };
            if signed.trust_epoch != policy.trust_epoch
                || policy.peer_keys.get(voter) != Some(&signed.signer)
            {
                return false;
            }
            let Ok(receipt) = crate::replication::codec::authentication_receipt(&signed) else {
                return false;
            };
            if self.authenticated_evidence.get(&receipt.proof_digest) != Some(&receipt)
                || self.authenticated_evidence_index.get(&(
                    receipt.trust_epoch,
                    *voter,
                    receipt.payload_digest,
                )) != Some(&receipt.signer)
            {
                return false;
            }
            let Ok(message) = crate::replication::replication_peer_evidence_signing_message(
                policy.cluster,
                signed.trust_epoch,
                signed.signer,
                &signed.evidence,
            ) else {
                return false;
            };
            trust
                .verify_message(signed.signer, &message, &signed.signature)
                .is_ok()
        })
    }

    pub(crate) fn checkpoint_install_signed_evidence829(
        &self,
        membership_epoch: u64,
        voter: ReplicaId,
        source_generation: u64,
    ) -> Option<SignedReplicationPeerEvidence> {
        self.checkpoint_install_acks
            .get(&(membership_epoch, voter, source_generation))
            .and_then(CheckpointInstallWitness::signed)
    }

    #[cfg(test)]
    pub(crate) fn test_demote_checkpoint_witness829(
        &mut self,
        epoch: u64,
        voter: ReplicaId,
        generation: u64,
    ) {
        let witness = self
            .checkpoint_install_acks
            .get_mut(&(epoch, voter, generation))
            .expect("existing checkpoint witness");
        *witness = CheckpointInstallWitness::Legacy(witness.ack());
    }

    #[cfg(test)]
    pub(crate) fn test_tamper_checkpoint_witness_and_receipt829(
        &mut self,
        epoch: u64,
        voter: ReplicaId,
        generation: u64,
    ) {
        let witness = self
            .checkpoint_install_acks
            .get_mut(&(epoch, voter, generation))
            .expect("existing checkpoint witness");
        let old = witness.signed().expect("signed witness");
        let old_receipt = crate::replication::codec::authentication_receipt(&old).unwrap();
        let CheckpointInstallWitness::Signed { signature, .. } = witness else {
            unreachable!("signed witness");
        };
        signature[0] ^= 0x80;
        let changed = witness.signed().unwrap();
        let new_receipt = crate::replication::codec::authentication_receipt(&changed).unwrap();
        self.authenticated_evidence
            .remove(&old_receipt.proof_digest);
        self.authenticated_evidence
            .insert(new_receipt.proof_digest, new_receipt);
        assert_eq!(old_receipt.payload_digest, new_receipt.payload_digest);
        assert_eq!(old_receipt.signer, new_receipt.signer);
    }

    /// Original persisted source identity for a replicated causal effect.
    pub(crate) fn effect_envelope(
        &self,
        effect: RevisionEffectId,
    ) -> Option<&ReplicatedEffectEnvelope> {
        self.effects.get(&effect)
    }

    /// Project exact signed-source provenance from the ONE original journal.
    /// This rejects unsigned source bindings and never treats sibling-local
    /// RevisionEffectId values as globally unique. It is not a merge permit.
    pub(crate) fn authenticated_branch_effect852(
        &self,
        trust: &kernel_auth::TrustRootSet,
        source: &ReplicationSourceIssue834,
        id: RevisionEffectId,
    ) -> Option<super::AuthenticatedBranchEffect852> {
        if !self.verified_source_issue834(trust, source) {
            return None;
        }
        let envelope = self.effects.get(&id)?;
        let binding = envelope.source_binding?;
        if envelope.origin != source.origin
            || envelope.branch != source.branch
            || envelope.effect.id != id
            || envelope.effect.validate_identity().is_err()
            || binding.membership_epoch != source.membership_epoch
            || binding.material.source_generation != source.source_generation
            || binding.material.checkpoint_revision != source.checkpoint_revision
            || binding.material.semantic_digest != source.semantic_digest
            || binding.material.physical_digest != source.physical_digest
            || binding.material.retained_suffix_digest != source.retained_suffix_digest
        {
            return None;
        }
        Some(super::AuthenticatedBranchEffect852 {
            source: super::ReplicatedSourceKey831 {
                origin: envelope.origin,
                branch: envelope.branch,
                membership_epoch: binding.membership_epoch,
                source_generation: binding.material.source_generation,
            },
            manifest_root: source.manifest_root,
            effect: id,
            source_revision: envelope.effect.source_revision,
            target_revision: envelope.effect.target_revision,
        })
    }

    pub(crate) fn source_frontier831(&self) -> super::ReplicatedSourceFrontier831 {
        let mut frontier = super::ReplicatedSourceFrontier831 {
            total_effects: self.effects.len(),
            ..Default::default()
        };
        for (id, envelope) in &self.effects {
            if let Some(binding) = envelope.source_binding {
                let key = super::ReplicatedSourceKey831 {
                    origin: envelope.origin,
                    branch: envelope.branch,
                    membership_epoch: binding.membership_epoch,
                    source_generation: binding.material.source_generation,
                };
                frontier.by_source.entry(key).or_default().insert(*id);
            } else {
                frontier.unattributed.insert(*id);
            }
            for predecessor in &envelope.effect.prerequisites {
                frontier.total_prerequisites += 1;
                let edge = (*id, *predecessor);
                if let Some(required) = self.effects.get(predecessor)
                    && let Some(binding) = required.source_binding
                {
                    let key = super::ReplicatedSourceKey831 {
                        origin: required.origin,
                        branch: required.branch,
                        membership_epoch: binding.membership_epoch,
                        source_generation: binding.material.source_generation,
                    };
                    frontier
                        .requires_by_source
                        .entry(key)
                        .or_default()
                        .insert(edge);
                } else {
                    frontier.unresolved_prerequisites.insert(edge);
                }
            }
        }
        frontier
    }

    /// A quorum-recovery acknowledgement is not a snapshot-availability proof.
    /// No remote source may be omitted merely because no replicated effect exists.
    pub(crate) fn has_retention_dependents734(&self) -> bool {
        self.retention_pins827().is_pinned()
    }
}

#[cfg(test)]
mod retention_pins827_tests {
    use super::*;
    use crate::replication::{ReplicationClusterId, ReplicationRetentionPins827};

    #[test]
    fn cont827_exhaustive_authority_pin_categories_are_independently_detected() {
        let mut journal =
            ReplicationAuthorityJournal::open_single_file("cont827-retention-audit", &[], &[])
                .unwrap();
        assert_eq!(
            journal.retention_pins827(),
            ReplicationRetentionPins827::default()
        );
        assert!(!journal.has_retention_dependents734());

        journal
            .revision_frontiers
            .insert(RevisionId::new(1), BTreeSet::new());
        assert_eq!(journal.retention_pins827().causal, 1);
        assert!(journal.has_retention_dependents734());
        journal.revision_frontiers.clear();

        journal.memberships.insert(
            1,
            ReplicationMembership {
                epoch: 1,
                members: BTreeSet::from([ReplicaId::new(1)]),
                quorum_size: 1,
            },
        );
        assert_eq!(journal.retention_pins827().membership, 1);
        journal.memberships.clear();

        journal.highest_decision_lock_term = 2;
        assert_eq!(journal.retention_pins827().consensus, 1);
        journal.highest_decision_lock_term = 0;

        journal.peer_auth_policy = Some(ReplicationPeerAuthPolicy {
            cluster: ReplicationClusterId([1; 32]),
            trust_epoch: 1,
            peer_keys: BTreeMap::from([(ReplicaId::new(1), KeyId([2; 32]))]),
        });
        assert_eq!(journal.retention_pins827().authentication, 1);
        journal.peer_auth_policy = None;

        journal
            .recovery_lock_frontiers
            .insert(Sha256Digest([3; 32]), Vec::new());
        assert_eq!(journal.retention_pins827().recovery, 1);
        journal.recovery_lock_frontiers.clear();

        journal.published_effects.insert(RevisionEffectId(1));
        assert_eq!(journal.retention_pins827().publication, 1);
        journal.published_effects.clear();

        journal.live_single_file_frames.push(vec![4]);
        assert_eq!(journal.retention_pins827().storage, 1);
        journal.live_single_file_frames.clear();
        assert_eq!(
            journal.retention_pins827(),
            ReplicationRetentionPins827::default()
        );
        assert!(!journal.has_retention_dependents734());
    }
}
