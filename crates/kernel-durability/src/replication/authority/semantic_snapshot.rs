use std::collections::{BTreeMap, BTreeSet};

use kernel_auth::{KeyId, Sha256Digest};
use kernel_change::RevisionEffectId;
use kernel_types::RevisionId;

use super::{
    AuthenticatedRecoveryAckIndex, CheckpointInstallWitness, MembershipVoteIndex,
    ReplicationAuthorityJournal,
};
use crate::replication::{
    DurableSequencerOrder, ReplicaId, ReplicatedEffectEnvelope, ReplicationAuthenticationReceipt,
    ReplicationBranchHead, ReplicationBranchId, ReplicationDecisionLock, ReplicationDecisionVote,
    ReplicationJointMembershipAck, ReplicationJointMembershipCertificate,
    ReplicationLeaderCertificate, ReplicationLockSummary, ReplicationMembership,
    ReplicationPeerAuthPolicy, ReplicationQuorumAvailability, ReplicationQuorumCertificate,
    SignedReplicationPeerEvidence,
};

mod codec;
#[cfg(test)]
use codec::roundtrip_records;
pub(super) use codec::{
    SemanticAuthorityRecordDecoder, decode_begin as decode_semantic_base_begin,
    decode_end as decode_semantic_base_end,
};

/// Exact semantic state produced by replaying replication authority.
///
/// Physical journal ownership, pending/live frame buffers and poison state are deliberately
/// excluded: they are persistence mechanics, not authority semantics.  Keeping this projection
/// explicit is the first half of semantic compaction: any future compact wire image must restore
/// exactly this state, rather than retaining historical frames merely because they happened to be
/// the path by which the state was reached.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ReplicationAuthoritySemanticSnapshot {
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
        super::observed_external_floor978::ObservedExternalFloor978,
    >,
    historical_trust_anchor861: Option<crate::replication::HistoricalTrustAnchor861>,
    historical_trust_transitions861: Vec<crate::replication::HistoricalTrustTransition860>,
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
    owner_rosters969: BTreeMap<
        (u64, ReplicaId, ReplicationBranchId, u64),
        crate::replication::OriginalSourceOwnerRoster969,
    >,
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
        BTreeMap<(u64, ReplicaId), super::transport_lane1015::TransportLaneCheckpoint1015>,
    transport_commits913: BTreeMap<(u64, ReplicaId), (u64, Sha256Digest)>,
    transport_slots1012: BTreeMap<[u8; 32], super::TransportSlotReceipt1012>,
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
        super::remote_floor925::PinnedSourceFloor925,
    >,
    source_installations: BTreeMap<
        (u64, ReplicaId, ReplicationBranchId, u64, ReplicaId),
        SignedReplicationPeerEvidence,
    >,
    quorum_availability: Option<ReplicationQuorumAvailability>,
    published_effects: BTreeSet<RevisionEffectId>,
    published_branches: BTreeMap<ReplicationBranchId, ReplicationBranchHead>,
}

impl ReplicationAuthoritySemanticSnapshot {
    pub(crate) fn capture(journal: &ReplicationAuthorityJournal) -> Self {
        // Deliberately exhaustive: adding authority state to the journal must make this model stop
        // compiling until the semantic projection is updated. Physical-only fields are named and
        // discarded explicitly rather than hidden behind `..`.
        let ReplicationAuthorityJournal {
            path: _,
            file: _,
            single_file_capture: _,
            pending_single_file_frames: _,
            live_single_file_frames: _,
            semantic_base_replay: _,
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
            poisoned: _,
        } = journal;
        Self {
            effects: effects.clone(),
            branches: branches.clone(),
            revision_frontiers: revision_frontiers.clone(),
            ordered_slots: ordered_slots.clone(),
            sequencer_epochs: sequencer_epochs.clone(),
            memberships: memberships.clone(),
            current_membership_epoch: *current_membership_epoch,
            quorum_certificates: quorum_certificates.clone(),
            effect_votes: effect_votes.clone(),
            membership_votes: membership_votes.clone(),
            membership_vote_successors: membership_vote_successors.clone(),
            promised_terms: promised_terms.clone(),
            highest_promised_terms: highest_promised_terms.clone(),
            leader_votes: leader_votes.clone(),
            leader_certificates: leader_certificates.clone(),
            decision_votes: decision_votes.clone(),
            decision_locks: decision_locks.clone(),
            highest_decision_lock_term: *highest_decision_lock_term,
            joint_membership_certificates: joint_membership_certificates.clone(),
            peer_auth_policy: peer_auth_policy.clone(),
            external_receiver_enrollment976: *external_receiver_enrollment976,
            receiver_witness_enrollment980: receiver_witness_enrollment980.clone(),
            observed_external_floors978: observed_external_floors978.clone(),
            historical_trust_anchor861: historical_trust_anchor861.clone(),
            historical_trust_transitions861: historical_trust_transitions861.clone(),
            authenticated_evidence: authenticated_evidence.clone(),
            authenticated_evidence_index: authenticated_evidence_index.clone(),
            joint_membership_acks: joint_membership_acks.clone(),
            recovery_acks: recovery_acks.clone(),
            recovery_lock_frontiers: recovery_lock_frontiers.clone(),
            checkpoint_install_acks: checkpoint_install_acks.clone(),
            source_issues: source_issues.clone(),
            native_source_births859: native_source_births859.clone(),
            retirement_preparations968: retirement_preparations968.clone(),
            owner_rosters969: owner_rosters969.clone(),
            reader_admissions970: reader_admissions970.clone(),
            reader_releases970: reader_releases970.clone(),
            source_installations: source_installations.clone(),
            transport_lanes1015: transport_lanes1015.clone(),
            transport_commits913: transport_commits913.clone(),
            transport_slots1012: transport_slots1012.clone(),
            historical_replacements922: historical_replacements922.clone(),
            source_historical_acks923: source_historical_acks923.clone(),
            pinned_remote_source_floors925: pinned_remote_source_floors925.clone(),
            quorum_availability: *quorum_availability,
            published_effects: published_effects.clone(),
            published_branches: published_branches.clone(),
        }
    }

    pub(super) fn restore(self, journal: &mut ReplicationAuthorityJournal) {
        journal.effects = self.effects;
        journal.branches = self.branches;
        journal.revision_frontiers = self.revision_frontiers;
        journal.ordered_slots = self.ordered_slots;
        journal.sequencer_epochs = self.sequencer_epochs;
        journal.memberships = self.memberships;
        journal.current_membership_epoch = self.current_membership_epoch;
        journal.quorum_certificates = self.quorum_certificates;
        journal.effect_votes = self.effect_votes;
        journal.membership_votes = self.membership_votes;
        journal.membership_vote_successors = self.membership_vote_successors;
        journal.promised_terms = self.promised_terms;
        journal.highest_promised_terms = self.highest_promised_terms;
        journal.leader_votes = self.leader_votes;
        journal.leader_certificates = self.leader_certificates;
        journal.decision_votes = self.decision_votes;
        journal.decision_locks = self.decision_locks;
        journal.highest_decision_lock_term = self.highest_decision_lock_term;
        journal.joint_membership_certificates = self.joint_membership_certificates;
        journal.peer_auth_policy = self.peer_auth_policy;
        journal.external_receiver_enrollment976 = self.external_receiver_enrollment976;
        journal.receiver_witness_enrollment980 = self.receiver_witness_enrollment980;
        journal.observed_external_floors978 = self.observed_external_floors978;
        journal.historical_trust_anchor861 = self.historical_trust_anchor861;
        journal.historical_trust_transitions861 = self.historical_trust_transitions861;
        journal.authenticated_evidence = self.authenticated_evidence;
        journal.authenticated_evidence_index = self.authenticated_evidence_index;
        journal.joint_membership_acks = self.joint_membership_acks;
        journal.recovery_acks = self.recovery_acks;
        journal.recovery_lock_frontiers = self.recovery_lock_frontiers;
        journal.checkpoint_install_acks = self.checkpoint_install_acks;
        journal.source_issues = self.source_issues;
        journal.native_source_births859 = self.native_source_births859;
        journal.retirement_preparations968 = self.retirement_preparations968;
        journal.owner_rosters969 = self.owner_rosters969;
        journal.reader_admissions970 = self.reader_admissions970;
        journal.reader_releases970 = self.reader_releases970;
        journal.source_installations = self.source_installations;
        journal.transport_lanes1015 = self.transport_lanes1015;
        journal.transport_commits913 = self.transport_commits913;
        journal.transport_slots1012 = self.transport_slots1012;
        journal.historical_replacements922 = self.historical_replacements922;
        journal.source_historical_acks923 = self.source_historical_acks923;
        journal.pinned_remote_source_floors925 = self.pinned_remote_source_floors925;
        journal.quorum_availability = self.quorum_availability;
        journal.published_effects = self.published_effects;
        journal.published_branches = self.published_branches;
    }

    /// A retained joint transport event must still own its semantic projection
    /// after compaction. Monotone promises may have advanced, immutable votes
    /// and source-qualified effects must retain their exact values.
    fn validate_joint_peer_projection1018(
        &self,
        signed: &SignedReplicationPeerEvidence,
    ) -> Result<(), &'static str> {
        use crate::replication::ReplicationPeerEvidence as E;
        let promised = |epoch, voter, term| {
            self.promised_terms
                .get(&(epoch, voter))
                .is_some_and(|v| *v >= term)
                && self
                    .highest_promised_terms
                    .get(&epoch)
                    .is_some_and(|v| *v >= term)
        };
        let ok = match &signed.evidence {
            E::TermPromise(v) => promised(v.membership_epoch, v.voter, v.term),
            E::LeaderVote(v) => {
                promised(v.membership_epoch, v.voter, v.term)
                    && self
                        .leader_votes
                        .get(&(v.membership_epoch, v.term, v.voter))
                        == Some(&v.candidate)
            }
            E::EffectVote(v) => self.effects.get(&v.effect).is_some_and(|e| {
                self.effect_votes
                    .get(&(v.membership_epoch, e.ordered_by.position, v.voter))
                    == Some(v)
                    && e.vote_digest1044().ok() == Some(v.effect_digest)
            }),
            E::MembershipVote(v) => {
                let index =
                    super::membership_vote_index(v).map_err(|_| "joint membership vote index")?;
                self.membership_votes
                    .get(&(v.previous_membership_epoch, v.voter))
                    == Some(&index)
                    && self.membership_vote_successors.get(&index.successor_digest) == Some(&v.next)
            }
            E::DecisionVote(v) => {
                self.decision_votes
                    .get(&(v.membership_epoch, v.term, v.position, v.voter))
                    == Some(v)
            }
            E::JointMembershipAck(v) => {
                self.joint_membership_acks.get(&(
                    v.previous_membership_epoch,
                    v.next_membership_epoch,
                    v.voter,
                )) == Some(v)
            }
            E::RecoveryAck(v) => {
                let digest = crate::replication::codec::recovery_lock_frontier_digest(&v.locks)
                    .map_err(|_| "joint recovery frontier digest")?;
                self.recovery_acks
                    .get(&(v.membership_epoch, v.recovery_term, v.voter))
                    .is_some_and(|a| a.leader == v.leader && a.lock_frontier_digest == digest)
                    && self.recovery_lock_frontiers.get(&digest) == Some(&v.locks)
            }
            E::CheckpointInstallAck(v) => self
                .checkpoint_install_acks
                .get(&(v.membership_epoch, v.voter, v.source_generation))
                .is_some_and(|w| w.ack() == *v && w.signed().is_some()),
            E::InstalledSource(v) => {
                self.source_installations.get(&(
                    v.source.membership_epoch,
                    v.source.origin,
                    v.source.branch,
                    v.source.source_generation,
                    v.installer,
                )) == Some(signed)
            }
            E::ReaderCapability970(v) => {
                self.reader_admissions970
                    .get(&super::reader_capability970::capability_key970(v))
                    == Some(signed)
            }
            E::ReaderRelease970(v) => {
                self.reader_releases970
                    .get(&super::reader_capability970::capability_key970(
                        &v.admission,
                    ))
                    == Some(signed)
            }
            E::SourceIssue(v) => {
                self.source_issues.get(&(
                    v.membership_epoch,
                    v.origin,
                    v.branch,
                    v.source_generation,
                )) == Some(signed)
            }
            E::HistoricalOwnerAck923(v) => {
                self.source_historical_acks923.get(&(
                    v.source.membership_epoch,
                    v.source.origin,
                    v.source.branch,
                    v.source.source_generation,
                    v.installer,
                    v.effect,
                )) == Some(signed)
            }
        };
        if ok {
            Ok(())
        } else {
            Err("joint transport missing semantic authority projection")
        }
    }

    /// Returns history-bearing semantic cardinalities which cannot be assumed bounded merely
    /// because the append journal is compacted.  In particular, replicated effects remain part of
    /// the causal API and therefore establish a lower bound for any exact semantic snapshot.
    #[cfg(test)]
    pub(super) fn retained_history_shape(&self) -> (usize, usize, usize, usize) {
        (
            self.effects.len(),
            self.revision_frontiers.len(),
            self.decision_locks.len(),
            self.memberships.len(),
        )
    }
}

#[cfg(test)]
impl ReplicationAuthorityJournal {
    pub(crate) fn test_joint_projection_omission1018(&self) {
        let snapshot = ReplicationAuthoritySemanticSnapshot::capture(self);
        let mut incomplete = snapshot.clone();
        incomplete.promised_terms.clear();
        assert!(codec::roundtrip_records(&incomplete).is_err());
        let mut incomplete = snapshot.clone();
        incomplete.authenticated_evidence.clear();
        assert!(codec::roundtrip_records(&incomplete).is_err());
        let mut incomplete = snapshot.clone();
        incomplete.membership_vote_successors.clear();
        assert!(codec::roundtrip_records(&incomplete).is_err());
        let mut incomplete = snapshot;
        incomplete.recovery_lock_frontiers.clear();
        assert!(codec::roundtrip_records(&incomplete).is_err());
    }

    pub(crate) fn test_historical_joint_omissions1025(&self) {
        let snapshot = ReplicationAuthoritySemanticSnapshot::capture(self);
        let mut incomplete = snapshot.clone();
        incomplete.source_historical_acks923.clear();
        assert!(codec::roundtrip_records(&incomplete).is_err());
        let mut incomplete = snapshot.clone();
        incomplete
            .transport_lanes1015
            .values_mut()
            .for_each(|lane| lane.records.clear());
        assert!(codec::roundtrip_records(&incomplete).is_err());
        let mut incomplete = snapshot;
        incomplete.native_source_births859.clear();
        assert!(codec::roundtrip_records(&incomplete).is_err());
    }

    #[cfg(test)]
    pub(crate) fn test_semantic_snapshot_roundtrip(
        &self,
    ) -> Result<(), crate::runtime::DurabilityError> {
        let snapshot = ReplicationAuthoritySemanticSnapshot::capture(self);
        let expected = snapshot.clone();
        let decoded = roundtrip_records(&snapshot)?;
        assert_eq!(expected, decoded);
        let mut direct = Self::open_single_file("semantic-carrier-direct", &[], &[])?;
        snapshot.install_without_physical_carrier(&mut direct)?;
        assert_eq!(direct.single_file_live_frame_count(), 0);
        assert_eq!(
            expected,
            ReplicationAuthoritySemanticSnapshot::capture(&direct)
        );

        let mut restored = Self::open_single_file(self.path(), &[], &[])?;
        snapshot.install_as_semantic_base(&mut restored)?;
        let frames = restored
            .single_file_live_frames_prefix(restored.single_file_live_frame_count())?
            .to_vec();
        let mut streamed = Vec::new();
        snapshot.for_each_semantic_base_frame(&mut |frame| {
            streamed.push(frame.to_vec());
            Ok(())
        })?;
        assert_eq!(streamed, frames);
        assert!(frames.len() >= 3);
        let mut incomplete = Self::open_single_file("semantic-carrier-incomplete", &[], &[])?;
        let empty = ReplicationAuthoritySemanticSnapshot::capture(&incomplete);
        incomplete.replay_single_file_live_frames(&frames[..frames.len() - 1])?;
        assert_eq!(
            empty,
            ReplicationAuthoritySemanticSnapshot::capture(&incomplete)
        );
        assert!(matches!(
            incomplete.ensure_semantic_base_complete(),
            Err(crate::runtime::DurabilityError::Corruption {
                reason: "replication semantic authority base is truncated",
                ..
            })
        ));

        let mut replayed = Self::open_single_file("semantic-carrier-replay", &[], &[])?;
        replayed.replay_single_file_live_frames(&frames)?;
        assert_eq!(
            expected,
            ReplicationAuthoritySemanticSnapshot::capture(&replayed)
        );
        Ok(())
    }

    pub(crate) fn test_semantic_snapshot_retained_history_shape(
        &self,
    ) -> (usize, usize, usize, usize) {
        ReplicationAuthoritySemanticSnapshot::capture(self).retained_history_shape()
    }

    pub(crate) fn test_semantic_carrier_encoded_len(&self) -> usize {
        usize::try_from(
            ReplicationAuthoritySemanticSnapshot::capture(self)
                .record_stats()
                .expect("test semantic carrier record stats")
                .1,
        )
        .expect("semantic carrier length fits usize")
    }

    pub(crate) fn test_semantic_carrier_record_stats(&self) -> (usize, u64, usize) {
        ReplicationAuthoritySemanticSnapshot::capture(self)
            .record_stats()
            .expect("test semantic carrier record stats")
    }
}

impl super::segments::ReplicationAuthorityFrameSource for ReplicationAuthoritySemanticSnapshot {
    fn is_empty(&self) -> bool {
        false
    }

    fn for_each_frame(
        &self,
        emit: &mut dyn FnMut(&[u8]) -> Result<(), crate::runtime::DurabilityError>,
    ) -> Result<(), crate::runtime::DurabilityError> {
        self.for_each_semantic_base_frame(emit)
    }
}
