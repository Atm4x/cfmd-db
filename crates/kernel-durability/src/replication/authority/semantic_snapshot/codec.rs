use std::collections::{BTreeMap, BTreeSet};

use kernel_auth::{KeyId, Sha256Digest};
use kernel_change::RevisionEffectId;
use kernel_types::RevisionId;
use sha2::{Digest, Sha256};

use super::{super::CheckpointInstallWitness, ReplicationAuthoritySemanticSnapshot};
use crate::binary_codec::{Cursor, push_len, push_u64, push_u128};
use crate::replication::codec::{
    KIND_SEMANTIC_AUTHORITY_BASE_BEGIN, KIND_SEMANTIC_AUTHORITY_BASE_END,
    KIND_SEMANTIC_AUTHORITY_BASE_RECORD, authentication_receipt, decode_checkpoint_install_ack828,
    decode_decision_lock, decode_decision_vote, decode_ingest, decode_joint_membership_certificate,
    decode_leader_certificate, decode_membership_successor_owner, decode_peer_auth_policy,
    decode_quorum_certificate, decode_recovery_lock_frontier_owner, decode_signed_peer_evidence,
    encode_checkpoint_install_ack828, encode_decision_lock, encode_decision_vote, encode_ingest,
    encode_joint_membership_certificate, encode_leader_certificate,
    encode_membership_successor_owner, encode_peer_auth_policy, encode_quorum_certificate,
    encode_recovery_lock_frontier_owner, encode_signed_peer_evidence,
};
use crate::replication::{
    DurableSequencerOrder, ReplicaId, ReplicationAuthenticationReceipt, ReplicationBranchHead,
    ReplicationBranchId, ReplicationJointMembershipAck, ReplicationQuorumAvailability,
    ReplicationQuorumLoss, replication_membership_digest,
};
use crate::runtime::{CodecError, DurabilityError};

pub(super) const CARRIER_VERSION: u8 = 11;

const RECORD_EFFECT: u8 = 1;
const RECORD_BRANCH: u8 = 2;
const RECORD_REVISION_FRONTIER: u8 = 3;
const RECORD_ORDERED_SLOT: u8 = 4;
const RECORD_SEQUENCER_EPOCH: u8 = 5;
const RECORD_MEMBERSHIP: u8 = 6;
const RECORD_CURRENT_MEMBERSHIP: u8 = 7;
const RECORD_QUORUM_CERTIFICATE: u8 = 8;
const RECORD_EFFECT_VOTE: u8 = 9;
const RECORD_MEMBERSHIP_VOTE: u8 = 10;
const RECORD_MEMBERSHIP_SUCCESSOR: u8 = 11;
const RECORD_PROMISED_TERM: u8 = 12;
const RECORD_HIGHEST_PROMISED_TERM: u8 = 13;
const RECORD_LEADER_VOTE: u8 = 14;
const RECORD_LEADER_CERTIFICATE: u8 = 15;
const RECORD_DECISION_VOTE: u8 = 16;
const RECORD_DECISION_LOCK: u8 = 17;
const RECORD_HIGHEST_DECISION_LOCK_TERM: u8 = 18;
const RECORD_JOINT_MEMBERSHIP_CERTIFICATE: u8 = 19;
const RECORD_PEER_AUTH_POLICY: u8 = 20;
const RECORD_AUTHENTICATED_EVIDENCE: u8 = 21;
const RECORD_AUTHENTICATED_EVIDENCE_INDEX: u8 = 22;
const RECORD_JOINT_MEMBERSHIP_ACK: u8 = 23;
const RECORD_RECOVERY_ACK: u8 = 24;
const RECORD_RECOVERY_LOCK_FRONTIER: u8 = 25;
const RECORD_QUORUM_AVAILABILITY: u8 = 26;
const RECORD_PUBLISHED_EFFECT: u8 = 27;
const RECORD_PUBLISHED_BRANCH: u8 = 28;
const RECORD_CHECKPOINT_INSTALL_ACK: u8 = 29;
const RECORD_SIGNED_CHECKPOINT_INSTALL: u8 = 30;
const RECORD_SIGNED_SOURCE_ISSUE: u8 = 31;
const RECORD_SIGNED_SOURCE_INSTALL: u8 = 32;
const RECORD_NATIVE_SOURCE_BIRTH: u8 = 33;
const RECORD_HISTORICAL_TRUST_ANCHOR: u8 = 34;
const RECORD_HISTORICAL_TRUST_TRANSITION: u8 = 35;
const RECORD_TRANSPORT_COMMIT913: u8 = 36;
const RECORD_HISTORICAL_REPLACEMENT922: u8 = 37;
const RECORD_SIGNED_HISTORICAL_ACK923: u8 = 38;
const RECORD_REMOTE_SOURCE_FLOOR925: u8 = 39;
const RECORD_SOURCE_RETIREMENT_PREPARE968: u8 = 40;
const RECORD_SOURCE_OWNER_ROSTER969: u8 = 41;
const RECORD_READER_ADMISSION970: u8 = 42;
const RECORD_READER_RELEASE970: u8 = 43;
const RECORD_RECEIVER_EXTERNAL_ENROLLMENT976: u8 = 44;
const RECORD_OBSERVED_EXTERNAL_FLOOR978: u8 = 45;
const RECORD_RECEIVER_WITNESS_ENROLLMENT980: u8 = 46;
const RECORD_TRANSPORT_SLOT1012: u8 = 47;
const RECORD_TRANSPORT_LANE1015: u8 = 48;
const RECORD_TRANSPORT_ANCHORED1015: u8 = 49;

const SINGLETON_CURRENT_MEMBERSHIP: u8 = 1 << 0;
const SINGLETON_HIGHEST_DECISION_LOCK_TERM: u8 = 1 << 1;
const SINGLETON_PEER_AUTH_POLICY: u8 = 1 << 2;
const SINGLETON_QUORUM_AVAILABILITY: u8 = 1 << 3;
const REQUIRED_SINGLETONS: u8 = SINGLETON_CURRENT_MEMBERSHIP
    | SINGLETON_HIGHEST_DECISION_LOCK_TERM
    | SINGLETON_PEER_AUTH_POLICY
    | SINGLETON_QUORUM_AVAILABILITY;

fn push_digest(out: &mut Vec<u8>, digest: Sha256Digest) {
    out.extend_from_slice(&digest.0);
}

fn take_digest(cursor: &mut Cursor<'_>) -> Result<Sha256Digest, &'static str> {
    Ok(Sha256Digest(
        cursor
            .take(32)?
            .try_into()
            .map_err(|_| "sha256 digest decode")?,
    ))
}

fn push_key(out: &mut Vec<u8>, key: KeyId) {
    out.extend_from_slice(&key.0);
}

fn take_key(cursor: &mut Cursor<'_>) -> Result<KeyId, &'static str> {
    Ok(KeyId(
        cursor.take(32)?.try_into().map_err(|_| "key id decode")?,
    ))
}

fn insert_unique<K: Ord, V>(
    map: &mut BTreeMap<K, V>,
    key: K,
    value: V,
    reason: &'static str,
) -> Result<(), &'static str> {
    if map.insert(key, value).is_some() {
        Err(reason)
    } else {
        Ok(())
    }
}

fn decode_bool(cursor: &mut Cursor<'_>, reason: &'static str) -> Result<bool, &'static str> {
    match cursor.u8()? {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(reason),
    }
}

fn singleton_once(seen: &mut u8, bit: u8, reason: &'static str) -> Result<(), &'static str> {
    if *seen & bit != 0 {
        Err(reason)
    } else {
        *seen |= bit;
        Ok(())
    }
}

fn emit_record(
    emit: &mut impl FnMut(&[u8]) -> Result<(), DurabilityError>,
    record: &[u8],
) -> Result<(), DurabilityError> {
    if record.len() > crate::binary_codec::MAX_CANONICAL_PAYLOAD_LEN {
        return Err(DurabilityError::PayloadTooLarge);
    }
    emit(record)
}

fn emit_blob_record(
    emit: &mut impl FnMut(&[u8]) -> Result<(), DurabilityError>,
    tag: u8,
    blob: Vec<u8>,
) -> Result<(), DurabilityError> {
    let mut record = Vec::new();
    record
        .try_reserve_exact(1_usize.saturating_add(blob.len()))
        .map_err(|_| DurabilityError::PayloadTooLarge)?;
    record.push(tag);
    record.extend(blob);
    emit_record(emit, &record)
}

impl ReplicationAuthoritySemanticSnapshot {
    pub(super) fn record_count(&self) -> Result<usize, DurabilityError> {
        let mut count = 4_usize;
        for len in [
            self.effects.len(),
            self.branches.len(),
            self.revision_frontiers.len(),
            self.ordered_slots.len(),
            self.sequencer_epochs.len(),
            self.memberships.len(),
            self.quorum_certificates.len(),
            self.effect_votes.len(),
            self.membership_votes.len(),
            self.membership_vote_successors.len(),
            self.promised_terms.len(),
            self.highest_promised_terms.len(),
            self.leader_votes.len(),
            self.leader_certificates.len(),
            self.decision_votes.len(),
            self.decision_locks.len(),
            self.joint_membership_certificates.len(),
            self.authenticated_evidence.len(),
            usize::from(self.external_receiver_enrollment976.is_some()),
            usize::from(self.receiver_witness_enrollment980.is_some()),
            self.observed_external_floors978.len(),
            self.authenticated_evidence_index.len(),
            self.joint_membership_acks.len(),
            self.recovery_acks.len(),
            self.recovery_lock_frontiers.len(),
            self.checkpoint_install_acks.len(),
            self.source_issues.len(),
            self.native_source_births859.len(),
            self.retirement_preparations968.len(),
            self.owner_rosters969.len(),
            self.reader_admissions970.len(),
            self.reader_releases970.len(),
            usize::from(self.historical_trust_anchor861.is_some()),
            self.historical_trust_transitions861.len(),
            self.source_installations.len(),
            self.transport_lanes1015
                .values()
                .map(|lane| 1 + lane.records.len())
                .sum(),
            self.transport_commits913.len(),
            self.transport_slots1012.len(),
            self.historical_replacements922.len() + self.source_historical_acks923.len(),
            self.pinned_remote_source_floors925.len(),
            self.published_effects.len(),
            self.published_branches.len(),
        ] {
            count = count
                .checked_add(len)
                .ok_or(DurabilityError::PayloadTooLarge)?;
        }
        Ok(count)
    }

    pub(super) fn for_each_record(
        &self,
        mut emit: impl FnMut(&[u8]) -> Result<(), DurabilityError>,
    ) -> Result<(), DurabilityError> {
        self.emit_causal_records(&mut emit)?;
        self.emit_membership_records(&mut emit)?;
        self.emit_election_records(&mut emit)?;
        self.emit_decision_records(&mut emit)?;
        self.emit_security_records(&mut emit)?;
        self.emit_recovery_records(&mut emit)?;
        self.emit_publication_records(&mut emit)
    }

    fn emit_causal_records(
        &self,
        emit: &mut impl FnMut(&[u8]) -> Result<(), DurabilityError>,
    ) -> Result<(), DurabilityError> {
        for (id, envelope) in &self.effects {
            if envelope.effect.id != *id {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "replication semantic effect key disagrees with envelope",
                });
            }
            emit_blob_record(emit, RECORD_EFFECT, encode_ingest(envelope)?)?;
        }
        for (id, head) in &self.branches {
            if head.branch != *id {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "replication semantic branch key disagrees with head",
                });
            }
            let mut record = vec![RECORD_BRANCH];
            push_u128(&mut record, id.raw());
            push_u64(&mut record, head.head_revision.raw());
            push_u128(&mut record, head.head_effect.0);
            record.push(u8::from(head.retired));
            emit_record(emit, &record)?;
        }
        for (revision, frontier) in &self.revision_frontiers {
            let mut record = vec![RECORD_REVISION_FRONTIER];
            push_u64(&mut record, revision.raw());
            push_len(&mut record, frontier.len())?;
            for effect in frontier {
                push_u128(&mut record, effect.0);
            }
            emit_record(emit, &record)?;
        }
        Ok(())
    }

    fn emit_membership_records(
        &self,
        emit: &mut impl FnMut(&[u8]) -> Result<(), DurabilityError>,
    ) -> Result<(), DurabilityError> {
        for (order, effect) in &self.ordered_slots {
            let mut record = vec![RECORD_ORDERED_SLOT];
            push_u64(&mut record, order.sequencer.raw());
            push_u64(&mut record, order.epoch);
            push_u64(&mut record, order.position);
            push_u128(&mut record, effect.0);
            emit_record(emit, &record)?;
        }
        for (replica, epoch) in &self.sequencer_epochs {
            let mut record = vec![RECORD_SEQUENCER_EPOCH];
            push_u64(&mut record, replica.raw());
            push_u64(&mut record, *epoch);
            emit_record(emit, &record)?;
        }
        for membership in self.memberships.values() {
            let digest = replication_membership_digest(membership)?;
            emit_blob_record(
                emit,
                RECORD_MEMBERSHIP,
                encode_membership_successor_owner(membership, digest)?,
            )?;
        }
        let mut current = vec![RECORD_CURRENT_MEMBERSHIP];
        match self.current_membership_epoch {
            Some(epoch) => {
                current.push(1);
                push_u64(&mut current, epoch);
            }
            None => current.push(0),
        }
        emit_record(emit, &current)?;
        for certificate in self.quorum_certificates.values() {
            emit_blob_record(
                emit,
                RECORD_QUORUM_CERTIFICATE,
                encode_quorum_certificate(certificate)?,
            )?;
        }
        for ((epoch, position, voter), vote) in &self.effect_votes {
            let mut record = vec![RECORD_EFFECT_VOTE];
            push_u64(&mut record, *epoch);
            push_u64(&mut record, *position);
            push_u64(&mut record, voter.raw());
            push_u128(&mut record, vote.effect.0);
            push_digest(&mut record, vote.effect_digest);
            emit_record(emit, &record)?;
        }
        for ((epoch, voter), index) in &self.membership_votes {
            let mut record = vec![RECORD_MEMBERSHIP_VOTE];
            push_u64(&mut record, *epoch);
            push_u64(&mut record, voter.raw());
            push_u64(&mut record, index.term);
            push_digest(&mut record, index.successor_digest);
            push_digest(&mut record, index.payload_digest);
            emit_record(emit, &record)?;
        }
        for (digest, membership) in &self.membership_vote_successors {
            emit_blob_record(
                emit,
                RECORD_MEMBERSHIP_SUCCESSOR,
                encode_membership_successor_owner(membership, *digest)?,
            )?;
        }
        Ok(())
    }

    fn emit_election_records(
        &self,
        emit: &mut impl FnMut(&[u8]) -> Result<(), DurabilityError>,
    ) -> Result<(), DurabilityError> {
        for ((epoch, voter), term) in &self.promised_terms {
            let mut record = vec![RECORD_PROMISED_TERM];
            push_u64(&mut record, *epoch);
            push_u64(&mut record, voter.raw());
            push_u64(&mut record, *term);
            emit_record(emit, &record)?;
        }
        for (epoch, term) in &self.highest_promised_terms {
            let mut record = vec![RECORD_HIGHEST_PROMISED_TERM];
            push_u64(&mut record, *epoch);
            push_u64(&mut record, *term);
            emit_record(emit, &record)?;
        }
        for ((epoch, term, voter), candidate) in &self.leader_votes {
            let mut record = vec![RECORD_LEADER_VOTE];
            push_u64(&mut record, *epoch);
            push_u64(&mut record, *term);
            push_u64(&mut record, voter.raw());
            push_u64(&mut record, candidate.raw());
            emit_record(emit, &record)?;
        }
        for certificate in self.leader_certificates.values() {
            emit_blob_record(
                emit,
                RECORD_LEADER_CERTIFICATE,
                encode_leader_certificate(certificate)?,
            )?;
        }
        Ok(())
    }

    fn emit_decision_records(
        &self,
        emit: &mut impl FnMut(&[u8]) -> Result<(), DurabilityError>,
    ) -> Result<(), DurabilityError> {
        for vote in self.decision_votes.values() {
            emit_blob_record(emit, RECORD_DECISION_VOTE, encode_decision_vote(vote))?;
        }
        for lock in self.decision_locks.values() {
            emit_blob_record(emit, RECORD_DECISION_LOCK, encode_decision_lock(lock)?)?;
        }
        let mut highest = vec![RECORD_HIGHEST_DECISION_LOCK_TERM];
        push_u64(&mut highest, self.highest_decision_lock_term);
        emit_record(emit, &highest)?;
        for certificate in self.joint_membership_certificates.values() {
            emit_blob_record(
                emit,
                RECORD_JOINT_MEMBERSHIP_CERTIFICATE,
                encode_joint_membership_certificate(certificate)?,
            )?;
        }
        Ok(())
    }

    fn emit_security_records(
        &self,
        emit: &mut impl FnMut(&[u8]) -> Result<(), DurabilityError>,
    ) -> Result<(), DurabilityError> {
        let mut policy_record = vec![RECORD_PEER_AUTH_POLICY];
        match &self.peer_auth_policy {
            Some(policy) => {
                policy_record.push(1);
                policy_record.extend_from_slice(&encode_peer_auth_policy(policy)?);
            }
            None => policy_record.push(0),
        }
        emit_record(emit, &policy_record)?;
        if let Some(enrollment) = &self.receiver_witness_enrollment980 {
            if self
                .peer_auth_policy
                .as_ref()
                .is_none_or(|p| p.cluster != enrollment.cluster)
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "witness enrollment lacks matching peer policy",
                });
            }
            emit_blob_record(
                emit,
                RECORD_RECEIVER_WITNESS_ENROLLMENT980,
                enrollment.encode(),
            )?;
        }
        if let Some(enrollment) = self.external_receiver_enrollment976 {
            if self
                .peer_auth_policy
                .as_ref()
                .is_none_or(|p| p.cluster != enrollment.cluster)
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "receiver enrollment cluster has no matching peer policy",
                });
            }
            emit_blob_record(
                emit,
                RECORD_RECEIVER_EXTERNAL_ENROLLMENT976,
                crate::source_external_fence974::encode_enrollment976(enrollment),
            )?;
        }
        for observed in self.observed_external_floors978.values() {
            emit_blob_record(
                emit,
                RECORD_OBSERVED_EXTERNAL_FLOOR978,
                super::super::observed_external_floor978::encode_observed978(*observed),
            )?;
        }
        if let Some(anchor) = &self.historical_trust_anchor861 {
            emit_blob_record(
                emit,
                RECORD_HISTORICAL_TRUST_ANCHOR,
                crate::replication::historical_trust_journal::encode_trust_anchor861(anchor)?,
            )?;
            for transition in &self.historical_trust_transitions861 {
                emit_blob_record(
                    emit,
                    RECORD_HISTORICAL_TRUST_TRANSITION,
                    crate::replication::historical_trust_journal::encode_trust_transition861(
                        transition,
                    )?,
                )?;
            }
        } else if !self.historical_trust_transitions861.is_empty() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "trust transitions without anchored genesis",
            });
        }
        for (digest, receipt) in &self.authenticated_evidence {
            let mut record = vec![RECORD_AUTHENTICATED_EVIDENCE];
            push_digest(&mut record, *digest);
            push_digest(&mut record, receipt.proof_digest);
            push_digest(&mut record, receipt.payload_digest);
            push_u64(&mut record, receipt.trust_epoch);
            push_u64(&mut record, receipt.voter.raw());
            push_key(&mut record, receipt.signer);
            emit_record(emit, &record)?;
        }
        for ((epoch, voter, digest), key) in &self.authenticated_evidence_index {
            let mut record = vec![RECORD_AUTHENTICATED_EVIDENCE_INDEX];
            push_u64(&mut record, *epoch);
            push_u64(&mut record, voter.raw());
            push_digest(&mut record, *digest);
            push_key(&mut record, *key);
            emit_record(emit, &record)?;
        }
        Ok(())
    }

    fn emit_recovery_records(
        &self,
        emit: &mut impl FnMut(&[u8]) -> Result<(), DurabilityError>,
    ) -> Result<(), DurabilityError> {
        for (key, signed) in &self.source_issues {
            let crate::replication::ReplicationPeerEvidence::SourceIssue(issue) = &signed.evidence
            else {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "origin source issue semantic kind mismatch",
                });
            };
            if *key
                != (
                    issue.membership_epoch,
                    issue.origin,
                    issue.branch,
                    issue.source_generation,
                )
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "origin source issue semantic key mismatch",
                });
            }
            emit_blob_record(
                emit,
                RECORD_SIGNED_SOURCE_ISSUE,
                encode_signed_peer_evidence(signed)?,
            )?;
        }
        for (key, digest) in &self.native_source_births859 {
            let Some(signed) = self.source_issues.get(key) else {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "orphan native source birth in semantic authority",
                });
            };
            let receipt = authentication_receipt(signed)?;
            if receipt.proof_digest != *digest {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "native source birth semantic proof mismatch",
                });
            }
            emit_blob_record(
                emit,
                RECORD_NATIVE_SOURCE_BIRTH,
                encode_signed_peer_evidence(signed)?,
            )?;
        }
        for (&(epoch, origin, branch, generation), &birth) in &self.retirement_preparations968 {
            let key = (epoch, origin, branch, generation);
            let Some(signed) = self.source_issues.get(&key) else {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "retirement preparation has no source issue",
                });
            };
            if self.native_source_births859.get(&key) != Some(&birth) {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "retirement preparation lost original birth commitment",
                });
            }
            let crate::replication::ReplicationPeerEvidence::SourceIssue(issue) = signed.evidence
            else {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "retirement preparation wrong issue kind",
                });
            };
            emit_blob_record(
                emit,
                RECORD_SOURCE_RETIREMENT_PREPARE968,
                super::super::source_retirement968::encode_preparation968(&issue, birth),
            )?;
        }
        for (key, roster) in &self.owner_rosters969 {
            if *key
                != (
                    roster.source.membership_epoch,
                    roster.source.origin,
                    roster.source.branch,
                    roster.source.source_generation,
                )
                || self.retirement_preparations968.get(key) != Some(&roster.birth_commitment)
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "semantic owner roster has no source-qualified preparation",
                });
            }
            emit_blob_record(
                emit,
                RECORD_SOURCE_OWNER_ROSTER969,
                super::super::owner_roster969::encode_roster969(roster)?,
            )?;
        }
        for (key, signed) in &self.reader_admissions970 {
            let crate::replication::ReplicationPeerEvidence::ReaderCapability970(value) =
                signed.evidence
            else {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "reader admission semantic kind mismatch",
                });
            };
            if *key != super::super::reader_capability970::capability_key970(&value) {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "reader admission semantic key mismatch",
                });
            }
            emit_blob_record(
                emit,
                RECORD_READER_ADMISSION970,
                encode_signed_peer_evidence(signed)?,
            )?;
        }
        for (key, signed) in &self.reader_releases970 {
            let crate::replication::ReplicationPeerEvidence::ReaderRelease970(value) =
                signed.evidence
            else {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "reader release semantic kind mismatch",
                });
            };
            if *key != super::super::reader_capability970::capability_key970(&value.admission)
                || !self.reader_admissions970.contains_key(key)
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "reader release lacks admission",
                });
            }
            emit_blob_record(
                emit,
                RECORD_READER_RELEASE970,
                encode_signed_peer_evidence(signed)?,
            )?;
        }
        for (key, lane) in &self.transport_lanes1015 {
            if *key != (lane.pins.epoch, ReplicaId::new(lane.pins.sender)) {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "transport lane key mismatch",
                });
            }
            emit_blob_record(emit, RECORD_TRANSPORT_LANE1015, lane.genesis.clone())?;
            for record in &lane.records {
                emit_blob_record(
                    emit,
                    RECORD_TRANSPORT_ANCHORED1015,
                    super::super::transport_lane1015::encode_commit1015(&lane.pins, record),
                )?;
            }
        }
        for ((epoch, sender), (sequence, proof)) in &self.transport_commits913 {
            let mut record = vec![RECORD_TRANSPORT_COMMIT913];
            push_u64(&mut record, *epoch);
            push_u64(&mut record, sender.raw());
            push_u64(&mut record, *sequence);
            push_digest(&mut record, *proof);
            emit_record(emit, &record)?;
        }
        for (slot, receipt) in &self.transport_slots1012 {
            if slot != &receipt.execution {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "transport slot key mismatch",
                });
            }
            emit_blob_record(emit, RECORD_TRANSPORT_SLOT1012, receipt.encode())?;
        }
        for (key, signed) in &self.source_installations {
            let crate::replication::ReplicationPeerEvidence::InstalledSource(value) =
                &signed.evidence
            else {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "source installation semantic kind mismatch",
                });
            };
            if *key
                != (
                    value.source.membership_epoch,
                    value.source.origin,
                    value.source.branch,
                    value.source.source_generation,
                    value.installer,
                )
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "source installation semantic key mismatch",
                });
            }
            emit_blob_record(
                emit,
                RECORD_SIGNED_SOURCE_INSTALL,
                encode_signed_peer_evidence(signed)?,
            )?;
        }
        for (&key, &(src_rev, dst_rev, digest)) in &self.historical_replacements922 {
            let (epoch, origin, branch, generation, installer, effect) = key;
            if self
                .source_issues
                .get(&(epoch, origin, branch, generation))
                .is_none()
                || self
                    .source_installations
                    .get(&(epoch, origin, branch, generation, installer))
                    .is_none()
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "orphan historical replacement semantic owner",
                });
            }
            let mut record = vec![RECORD_HISTORICAL_REPLACEMENT922];
            push_u64(&mut record, epoch);
            push_u64(&mut record, origin.raw());
            push_u128(&mut record, branch.raw());
            push_u64(&mut record, generation);
            push_u64(&mut record, installer.raw());
            push_u128(&mut record, effect.0);
            push_u64(&mut record, src_rev.raw());
            push_u64(&mut record, dst_rev.raw());
            push_digest(&mut record, digest);
            emit_record(emit, &record)?;
        }
        for (&(epoch, origin, branch, generation, installer, effect), signed) in
            &self.source_historical_acks923
        {
            let crate::replication::ReplicationPeerEvidence::HistoricalOwnerAck923(ack) =
                signed.evidence
            else {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "source historical ACK evidence type mismatch",
                });
            };
            if (epoch, origin, branch, generation, installer, effect)
                != (
                    ack.source.membership_epoch,
                    ack.source.origin,
                    ack.source.branch,
                    ack.source.source_generation,
                    ack.installer,
                    ack.effect,
                )
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "source historical ACK key mismatch",
                });
            }
            emit_blob_record(
                emit,
                RECORD_SIGNED_HISTORICAL_ACK923,
                encode_signed_peer_evidence(signed)?,
            )?;
        }
        for floor in self.pinned_remote_source_floors925.values() {
            emit_blob_record(
                emit,
                RECORD_REMOTE_SOURCE_FLOOR925,
                super::super::remote_floor925::encode_remote_source_floor925(floor),
            )?;
        }
        for (key, witness) in &self.checkpoint_install_acks {
            let ack = witness.ack();
            if *key != (ack.membership_epoch, ack.voter, ack.source_generation) {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "checkpoint install semantic key mismatch",
                });
            }
            match witness {
                CheckpointInstallWitness::Legacy(_) => {
                    emit_blob_record(
                        emit,
                        RECORD_CHECKPOINT_INSTALL_ACK,
                        encode_checkpoint_install_ack828(&ack),
                    )?;
                }
                CheckpointInstallWitness::Signed { .. } => {
                    let signed = witness.signed().expect("signed checkpoint witness");
                    emit_blob_record(
                        emit,
                        RECORD_SIGNED_CHECKPOINT_INSTALL,
                        encode_signed_peer_evidence(&signed)?,
                    )?;
                }
            }
        }
        for ((previous, next, voter), ack) in &self.joint_membership_acks {
            let mut record = vec![RECORD_JOINT_MEMBERSHIP_ACK];
            push_u64(&mut record, *previous);
            push_u64(&mut record, *next);
            push_u64(&mut record, voter.raw());
            push_u64(&mut record, ack.term);
            push_u64(&mut record, ack.leader.raw());
            push_digest(&mut record, ack.next_membership_digest);
            emit_record(emit, &record)?;
        }
        for ((epoch, term, voter), ack) in &self.recovery_acks {
            let mut record = vec![RECORD_RECOVERY_ACK];
            push_u64(&mut record, *epoch);
            push_u64(&mut record, *term);
            push_u64(&mut record, voter.raw());
            push_u64(&mut record, ack.leader.raw());
            push_u64(&mut record, ack.trust_epoch);
            push_digest(&mut record, ack.payload_digest);
            push_digest(&mut record, ack.lock_frontier_digest);
            emit_record(emit, &record)?;
        }
        for (digest, locks) in &self.recovery_lock_frontiers {
            emit_blob_record(
                emit,
                RECORD_RECOVERY_LOCK_FRONTIER,
                encode_recovery_lock_frontier_owner(locks, *digest)?,
            )?;
        }
        let mut availability = vec![RECORD_QUORUM_AVAILABILITY];
        match self.quorum_availability {
            None => availability.push(0),
            Some(ReplicationQuorumAvailability::Available {
                membership_epoch,
                term,
            }) => {
                availability.push(1);
                push_u64(&mut availability, membership_epoch);
                push_u64(&mut availability, term);
            }
            Some(ReplicationQuorumAvailability::Lost(ReplicationQuorumLoss {
                membership_epoch,
                observed_term,
            })) => {
                availability.push(2);
                push_u64(&mut availability, membership_epoch);
                push_u64(&mut availability, observed_term);
            }
        }
        emit_record(emit, &availability)
    }

    fn emit_publication_records(
        &self,
        emit: &mut impl FnMut(&[u8]) -> Result<(), DurabilityError>,
    ) -> Result<(), DurabilityError> {
        for effect in &self.published_effects {
            let mut record = vec![RECORD_PUBLISHED_EFFECT];
            push_u128(&mut record, effect.0);
            emit_record(emit, &record)?;
        }
        for (id, head) in &self.published_branches {
            if head.branch != *id {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "published replication branch key disagrees with head",
                });
            }
            let mut record = vec![RECORD_PUBLISHED_BRANCH];
            push_u128(&mut record, id.raw());
            push_u64(&mut record, head.head_revision.raw());
            push_u128(&mut record, head.head_effect.0);
            record.push(u8::from(head.retired));
            emit_record(emit, &record)?;
        }
        Ok(())
    }

    fn empty() -> Self {
        Self {
            effects: BTreeMap::new(),
            branches: BTreeMap::new(),
            revision_frontiers: BTreeMap::new(),
            ordered_slots: BTreeMap::new(),
            sequencer_epochs: BTreeMap::new(),
            memberships: BTreeMap::new(),
            current_membership_epoch: None,
            quorum_certificates: BTreeMap::new(),
            effect_votes: BTreeMap::new(),
            membership_votes: BTreeMap::new(),
            membership_vote_successors: BTreeMap::new(),
            promised_terms: BTreeMap::new(),
            highest_promised_terms: BTreeMap::new(),
            leader_votes: BTreeMap::new(),
            leader_certificates: BTreeMap::new(),
            decision_votes: BTreeMap::new(),
            decision_locks: BTreeMap::new(),
            highest_decision_lock_term: 0,
            joint_membership_certificates: BTreeMap::new(),
            peer_auth_policy: None,
            external_receiver_enrollment976: None,
            receiver_witness_enrollment980: None,
            observed_external_floors978: BTreeMap::new(),
            historical_trust_anchor861: None,
            historical_trust_transitions861: Vec::new(),
            authenticated_evidence: BTreeMap::new(),
            authenticated_evidence_index: BTreeMap::new(),
            joint_membership_acks: BTreeMap::new(),
            recovery_acks: BTreeMap::new(),
            recovery_lock_frontiers: BTreeMap::new(),
            checkpoint_install_acks: BTreeMap::new(),
            source_issues: BTreeMap::new(),
            native_source_births859: BTreeMap::new(),
            retirement_preparations968: BTreeMap::new(),
            owner_rosters969: BTreeMap::new(),
            reader_admissions970: BTreeMap::new(),
            reader_releases970: BTreeMap::new(),
            source_installations: BTreeMap::new(),
            transport_lanes1015: BTreeMap::new(),
            transport_commits913: BTreeMap::new(),
            transport_slots1012: BTreeMap::new(),
            historical_replacements922: BTreeMap::new(),
            source_historical_acks923: BTreeMap::new(),
            pinned_remote_source_floors925: BTreeMap::new(),
            quorum_availability: None,
            published_effects: BTreeSet::new(),
            published_branches: BTreeMap::new(),
        }
    }

    pub(crate) fn for_each_semantic_base_frame(
        &self,
        emit: &mut dyn FnMut(&[u8]) -> Result<(), DurabilityError>,
    ) -> Result<(), DurabilityError> {
        let expected_records = self.record_count()?;
        let begin = encode_begin(expected_records)?;
        let begin_frame = super::super::journal_io::encode_replication_frame(
            KIND_SEMANTIC_AUTHORITY_BASE_BEGIN,
            &begin,
        )?;
        emit(&begin_frame)?;

        let mut hasher = Sha256::new();
        let mut record_count = 0_usize;
        let mut canonical_len = 0_u64;
        self.for_each_record(|record| {
            let len = u64::try_from(record.len()).map_err(|_| DurabilityError::PayloadTooLarge)?;
            hasher.update(len.to_le_bytes());
            hasher.update(record);
            canonical_len = canonical_len
                .checked_add(8)
                .and_then(|value| value.checked_add(len))
                .ok_or(DurabilityError::PayloadTooLarge)?;
            record_count = record_count
                .checked_add(1)
                .ok_or(DurabilityError::PayloadTooLarge)?;
            let frame = super::super::journal_io::encode_replication_frame(
                KIND_SEMANTIC_AUTHORITY_BASE_RECORD,
                record,
            )?;
            emit(&frame)
        })?;
        if record_count != expected_records {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "replication semantic carrier record count changed during encoding",
            });
        }
        let digest: [u8; 32] = hasher.finalize().into();
        let end = encode_end(canonical_len, digest);
        let end_frame = super::super::journal_io::encode_replication_frame(
            KIND_SEMANTIC_AUTHORITY_BASE_END,
            &end,
        )?;
        emit(&end_frame)
    }

    pub(crate) fn install_without_physical_carrier(
        &self,
        journal: &mut super::ReplicationAuthorityJournal,
    ) -> Result<(), DurabilityError> {
        if !journal.is_empty_authority() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "replication semantic carrier target is not empty",
            });
        }
        self.clone().restore(journal);
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn install_as_semantic_base(
        &self,
        journal: &mut super::ReplicationAuthorityJournal,
    ) -> Result<(), DurabilityError> {
        if !journal.is_empty_authority() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "replication semantic carrier target is not empty",
            });
        }
        let expected_records = self.record_count()?;
        let begin = encode_begin(expected_records)?;
        journal.append_frame(KIND_SEMANTIC_AUTHORITY_BASE_BEGIN, &begin)?;

        let mut hasher = Sha256::new();
        let mut record_count = 0_usize;
        let mut canonical_len = 0_u64;
        self.for_each_record(|record| {
            let len = u64::try_from(record.len()).map_err(|_| DurabilityError::PayloadTooLarge)?;
            hasher.update(len.to_le_bytes());
            hasher.update(record);
            canonical_len = canonical_len
                .checked_add(8)
                .and_then(|value| value.checked_add(len))
                .ok_or(DurabilityError::PayloadTooLarge)?;
            record_count = record_count
                .checked_add(1)
                .ok_or(DurabilityError::PayloadTooLarge)?;
            journal.append_frame(KIND_SEMANTIC_AUTHORITY_BASE_RECORD, record)
        })?;
        if record_count != expected_records {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "replication semantic carrier record count changed during encoding",
            });
        }
        let digest: [u8; 32] = hasher.finalize().into();
        let end = encode_end(canonical_len, digest);
        journal.append_frame(KIND_SEMANTIC_AUTHORITY_BASE_END, &end)?;

        self.clone().restore(journal);
        let frames = journal.take_pending_single_file_frames();
        journal.commit_single_file_frames(frames);
        Ok(())
    }

    #[cfg(test)]
    pub(super) fn record_stats(&self) -> Result<(usize, u64, usize), DurabilityError> {
        let mut count = 0_usize;
        let mut canonical_len = 0_u64;
        let mut max_record = 0_usize;
        self.for_each_record(|record| {
            count = count
                .checked_add(1)
                .ok_or(DurabilityError::PayloadTooLarge)?;
            let len = u64::try_from(record.len()).map_err(|_| DurabilityError::PayloadTooLarge)?;
            canonical_len = canonical_len
                .checked_add(8)
                .and_then(|value| value.checked_add(len))
                .ok_or(DurabilityError::PayloadTooLarge)?;
            max_record = max_record.max(record.len());
            Ok(())
        })?;
        Ok((count, canonical_len, max_record))
    }
}

#[derive(Debug)]
pub(in crate::replication::authority) struct SemanticAuthorityRecordDecoder {
    snapshot: ReplicationAuthoritySemanticSnapshot,
    seen_singletons: u8,
}

impl SemanticAuthorityRecordDecoder {
    pub(in crate::replication::authority) fn new() -> Self {
        Self {
            snapshot: ReplicationAuthoritySemanticSnapshot::empty(),
            seen_singletons: 0,
        }
    }

    pub(in crate::replication::authority) fn apply_record(
        &mut self,
        record: &[u8],
    ) -> Result<(), &'static str> {
        let (&tag, payload) = record
            .split_first()
            .ok_or("empty replication semantic authority record")?;
        match tag {
            RECORD_EFFECT..=RECORD_REVISION_FRONTIER => self.apply_causal_record(tag, payload),
            RECORD_ORDERED_SLOT..=RECORD_CURRENT_MEMBERSHIP => {
                self.apply_membership_state_record(tag, payload)
            }
            RECORD_QUORUM_CERTIFICATE..=RECORD_MEMBERSHIP_SUCCESSOR => {
                self.apply_membership_vote_record(tag, payload)
            }
            RECORD_PROMISED_TERM..=RECORD_LEADER_CERTIFICATE => {
                self.apply_election_record(tag, payload)
            }
            RECORD_DECISION_VOTE..=RECORD_JOINT_MEMBERSHIP_CERTIFICATE => {
                self.apply_decision_record(tag, payload)
            }
            RECORD_PEER_AUTH_POLICY..=RECORD_AUTHENTICATED_EVIDENCE_INDEX
            | RECORD_HISTORICAL_TRUST_ANCHOR
            | RECORD_HISTORICAL_TRUST_TRANSITION
            | RECORD_TRANSPORT_COMMIT913
            | RECORD_TRANSPORT_SLOT1012
            | RECORD_TRANSPORT_LANE1015
            | RECORD_TRANSPORT_ANCHORED1015
            | RECORD_RECEIVER_EXTERNAL_ENROLLMENT976
            | RECORD_OBSERVED_EXTERNAL_FLOOR978
            | RECORD_RECEIVER_WITNESS_ENROLLMENT980 => self.apply_security_record(tag, payload),
            RECORD_JOINT_MEMBERSHIP_ACK..=RECORD_QUORUM_AVAILABILITY
            | RECORD_CHECKPOINT_INSTALL_ACK
            | RECORD_SIGNED_CHECKPOINT_INSTALL
            | RECORD_SIGNED_SOURCE_ISSUE
            | RECORD_SIGNED_SOURCE_INSTALL
            | RECORD_NATIVE_SOURCE_BIRTH
            | RECORD_HISTORICAL_REPLACEMENT922
            | RECORD_SIGNED_HISTORICAL_ACK923
            | RECORD_REMOTE_SOURCE_FLOOR925
            | RECORD_SOURCE_RETIREMENT_PREPARE968
            | RECORD_SOURCE_OWNER_ROSTER969
            | RECORD_READER_ADMISSION970
            | RECORD_READER_RELEASE970 => self.apply_recovery_record(tag, payload),
            RECORD_PUBLISHED_EFFECT..=RECORD_PUBLISHED_BRANCH => {
                self.apply_publication_record(tag, payload)
            }
            _ => Err("unknown replication semantic authority record tag"),
        }
    }

    fn apply_causal_record(&mut self, tag: u8, payload: &[u8]) -> Result<(), &'static str> {
        match tag {
            RECORD_EFFECT => {
                let envelope = decode_ingest(payload)?;
                let id = envelope.effect.id;
                insert_unique(
                    &mut self.snapshot.effects,
                    id,
                    envelope,
                    "duplicate replication effect",
                )
            }
            RECORD_BRANCH => {
                let mut c = Cursor::new(payload);
                let id = ReplicationBranchId::new(c.u128()?);
                let head = ReplicationBranchHead {
                    branch: id,
                    head_revision: RevisionId::new(c.u64()?),
                    head_effect: RevisionEffectId(c.u128()?),
                    retired: decode_bool(&mut c, "invalid branch retired flag")?,
                };
                c.finish()?;
                insert_unique(
                    &mut self.snapshot.branches,
                    id,
                    head,
                    "duplicate replication branch",
                )
            }
            RECORD_REVISION_FRONTIER => {
                let mut c = Cursor::new(payload);
                let revision = RevisionId::new(c.u64()?);
                let mut frontier = BTreeSet::new();
                for _ in 0..c.len()? {
                    if !frontier.insert(RevisionEffectId(c.u128()?)) {
                        return Err("duplicate revision frontier effect");
                    }
                }
                c.finish()?;
                insert_unique(
                    &mut self.snapshot.revision_frontiers,
                    revision,
                    frontier,
                    "duplicate revision frontier",
                )
            }
            _ => Err("invalid causal semantic authority record tag"),
        }
    }

    fn apply_membership_state_record(
        &mut self,
        tag: u8,
        payload: &[u8],
    ) -> Result<(), &'static str> {
        match tag {
            RECORD_ORDERED_SLOT => {
                let mut c = Cursor::new(payload);
                let order = DurableSequencerOrder {
                    sequencer: ReplicaId::new(c.u64()?),
                    epoch: c.u64()?,
                    position: c.u64()?,
                };
                let effect = RevisionEffectId(c.u128()?);
                c.finish()?;
                insert_unique(
                    &mut self.snapshot.ordered_slots,
                    order,
                    effect,
                    "duplicate ordered slot",
                )
            }
            RECORD_SEQUENCER_EPOCH => {
                let mut c = Cursor::new(payload);
                let replica = ReplicaId::new(c.u64()?);
                let epoch = c.u64()?;
                c.finish()?;
                insert_unique(
                    &mut self.snapshot.sequencer_epochs,
                    replica,
                    epoch,
                    "duplicate sequencer epoch",
                )
            }
            RECORD_MEMBERSHIP => {
                let (digest, membership) = decode_membership_successor_owner(payload)?;
                if replication_membership_digest(&membership)
                    .map_err(|_| "membership digest encode")?
                    != digest
                {
                    return Err("membership digest mismatch");
                }
                let epoch = membership.epoch;
                insert_unique(
                    &mut self.snapshot.memberships,
                    epoch,
                    membership,
                    "duplicate membership",
                )
            }
            RECORD_CURRENT_MEMBERSHIP => {
                singleton_once(
                    &mut self.seen_singletons,
                    SINGLETON_CURRENT_MEMBERSHIP,
                    "duplicate current membership record",
                )?;
                let mut c = Cursor::new(payload);
                self.snapshot.current_membership_epoch = match c.u8()? {
                    0 => None,
                    1 => Some(c.u64()?),
                    _ => return Err("invalid current membership tag"),
                };
                c.finish()
            }
            _ => Err("invalid membership-state semantic authority record tag"),
        }
    }

    fn apply_membership_vote_record(
        &mut self,
        tag: u8,
        payload: &[u8],
    ) -> Result<(), &'static str> {
        match tag {
            RECORD_QUORUM_CERTIFICATE => {
                let certificate = decode_quorum_certificate(payload)?;
                insert_unique(
                    &mut self.snapshot.quorum_certificates,
                    certificate.effect,
                    certificate,
                    "duplicate quorum certificate",
                )
            }
            RECORD_EFFECT_VOTE => {
                let mut c = Cursor::new(payload);
                let key = (c.u64()?, c.u64()?, ReplicaId::new(c.u64()?));
                let effect = RevisionEffectId(c.u128()?);
                let effect_digest = take_digest(&mut c)?;
                c.finish()?;
                insert_unique(
                    &mut self.snapshot.effect_votes,
                    key,
                    crate::replication::ReplicationEffectVote {
                        voter: key.2,
                        membership_epoch: key.0,
                        effect,
                        effect_digest,
                    },
                    "duplicate effect vote",
                )
            }
            RECORD_MEMBERSHIP_VOTE => {
                let mut c = Cursor::new(payload);
                let key = (c.u64()?, ReplicaId::new(c.u64()?));
                let index = super::super::MembershipVoteIndex {
                    term: c.u64()?,
                    successor_digest: take_digest(&mut c)?,
                    payload_digest: take_digest(&mut c)?,
                };
                c.finish()?;
                insert_unique(
                    &mut self.snapshot.membership_votes,
                    key,
                    index,
                    "duplicate membership vote",
                )
            }
            RECORD_MEMBERSHIP_SUCCESSOR => {
                let (digest, membership) = decode_membership_successor_owner(payload)?;
                insert_unique(
                    &mut self.snapshot.membership_vote_successors,
                    digest,
                    membership,
                    "duplicate membership successor",
                )
            }
            _ => Err("invalid membership-vote semantic authority record tag"),
        }
    }

    fn apply_election_record(&mut self, tag: u8, payload: &[u8]) -> Result<(), &'static str> {
        match tag {
            RECORD_PROMISED_TERM => {
                let mut c = Cursor::new(payload);
                let key = (c.u64()?, ReplicaId::new(c.u64()?));
                let term = c.u64()?;
                c.finish()?;
                insert_unique(
                    &mut self.snapshot.promised_terms,
                    key,
                    term,
                    "duplicate promised term",
                )
            }
            RECORD_HIGHEST_PROMISED_TERM => {
                let mut c = Cursor::new(payload);
                let epoch = c.u64()?;
                let term = c.u64()?;
                c.finish()?;
                insert_unique(
                    &mut self.snapshot.highest_promised_terms,
                    epoch,
                    term,
                    "duplicate highest promised term",
                )
            }
            RECORD_LEADER_VOTE => {
                let mut c = Cursor::new(payload);
                let key = (c.u64()?, c.u64()?, ReplicaId::new(c.u64()?));
                let candidate = ReplicaId::new(c.u64()?);
                c.finish()?;
                insert_unique(
                    &mut self.snapshot.leader_votes,
                    key,
                    candidate,
                    "duplicate leader vote",
                )
            }
            RECORD_LEADER_CERTIFICATE => {
                let certificate = decode_leader_certificate(payload)?;
                insert_unique(
                    &mut self.snapshot.leader_certificates,
                    (certificate.membership_epoch, certificate.term),
                    certificate,
                    "duplicate leader certificate",
                )
            }
            _ => Err("invalid election semantic authority record tag"),
        }
    }

    fn apply_decision_record(&mut self, tag: u8, payload: &[u8]) -> Result<(), &'static str> {
        match tag {
            RECORD_DECISION_VOTE => {
                let vote = decode_decision_vote(payload)?;
                insert_unique(
                    &mut self.snapshot.decision_votes,
                    (vote.membership_epoch, vote.term, vote.position, vote.voter),
                    vote,
                    "duplicate decision vote",
                )
            }
            RECORD_DECISION_LOCK => {
                let lock = decode_decision_lock(payload)?;
                insert_unique(
                    &mut self.snapshot.decision_locks,
                    lock.position,
                    lock,
                    "duplicate decision lock",
                )
            }
            RECORD_HIGHEST_DECISION_LOCK_TERM => {
                singleton_once(
                    &mut self.seen_singletons,
                    SINGLETON_HIGHEST_DECISION_LOCK_TERM,
                    "duplicate highest decision lock term record",
                )?;
                let mut c = Cursor::new(payload);
                self.snapshot.highest_decision_lock_term = c.u64()?;
                c.finish()
            }
            RECORD_JOINT_MEMBERSHIP_CERTIFICATE => {
                let certificate = decode_joint_membership_certificate(payload)?;
                insert_unique(
                    &mut self.snapshot.joint_membership_certificates,
                    certificate.next.epoch,
                    certificate,
                    "duplicate joint membership certificate",
                )
            }
            _ => Err("invalid decision semantic authority record tag"),
        }
    }

    fn apply_security_record(&mut self, tag: u8, payload: &[u8]) -> Result<(), &'static str> {
        match tag {
            RECORD_TRANSPORT_LANE1015 => {
                let lane =
                    super::super::transport_lane1015::TransportLaneCheckpoint1015::decode_genesis(
                        payload,
                    )
                    .map_err(|_| "invalid semantic transport lane genesis")?;
                insert_unique(
                    &mut self.snapshot.transport_lanes1015,
                    (lane.pins.epoch, ReplicaId::new(lane.pins.sender)),
                    lane,
                    "duplicate semantic transport lane pins",
                )
            }
            RECORD_TRANSPORT_ANCHORED1015 => super::super::transport_lane1015::append_decoded1015(
                &mut self.snapshot.transport_lanes1015,
                payload,
            )
            .map_err(|_| "invalid semantic anchored transport commit"),
            RECORD_TRANSPORT_SLOT1012 => {
                let receipt = super::super::TransportSlotReceipt1012::decode(payload)?;
                insert_unique(
                    &mut self.snapshot.transport_slots1012,
                    receipt.execution,
                    receipt,
                    "duplicate transport execution slot semantic record",
                )
            }
            RECORD_TRANSPORT_COMMIT913 => {
                let mut c = Cursor::new(payload);
                let epoch = c.u64()?;
                let sender = ReplicaId::new(c.u64()?);
                let sequence = c.u64()?;
                let digest = take_digest(&mut c)?;
                c.finish()?;
                if epoch == 0 || sender.raw() == 0 || sequence == 0 {
                    return Err("invalid transport commit semantic record");
                }
                insert_unique(
                    &mut self.snapshot.transport_commits913,
                    (epoch, sender),
                    (sequence, digest),
                    "duplicate transport commit semantic record",
                )
            }
            RECORD_PEER_AUTH_POLICY => {
                singleton_once(
                    &mut self.seen_singletons,
                    SINGLETON_PEER_AUTH_POLICY,
                    "duplicate peer auth policy record",
                )?;
                let (&kind, encoded) = payload
                    .split_first()
                    .ok_or("truncated peer auth policy record")?;
                self.snapshot.peer_auth_policy = match kind {
                    0 if encoded.is_empty() => None,
                    1 => Some(decode_peer_auth_policy(encoded)?),
                    _ => return Err("invalid peer auth policy tag"),
                };
                Ok(())
            }
            RECORD_RECEIVER_WITNESS_ENROLLMENT980 => {
                let value = crate::ReceiverWitnessEnrollment980::decode(payload)?;
                if self.snapshot.receiver_witness_enrollment980.is_some()
                    || self.snapshot.external_receiver_enrollment976.is_some()
                    || self
                        .snapshot
                        .peer_auth_policy
                        .as_ref()
                        .is_none_or(|p| p.cluster != value.cluster)
                {
                    return Err("duplicate or invalid receiver witness set");
                }
                self.snapshot.receiver_witness_enrollment980 = Some(value);
                Ok(())
            }
            RECORD_OBSERVED_EXTERNAL_FLOOR978 => {
                let value = super::super::observed_external_floor978::decode_observed978(payload)?;
                if self
                    .snapshot
                    .external_receiver_enrollment976
                    .is_none_or(|e| e.anchor_identity != value.anchor_identity)
                {
                    return Err("observed external floor without enrolled anchor");
                }
                let key = (value.source.origin, value.source.branch);
                insert_unique(
                    &mut self.snapshot.observed_external_floors978,
                    key,
                    value,
                    "duplicate signed external observation",
                )
            }
            RECORD_RECEIVER_EXTERNAL_ENROLLMENT976 => {
                let value = crate::source_external_fence974::decode_enrollment976(payload)?;
                if self.snapshot.external_receiver_enrollment976.is_some()
                    || self.snapshot.receiver_witness_enrollment980.is_some()
                    || self
                        .snapshot
                        .peer_auth_policy
                        .as_ref()
                        .is_none_or(|p| p.cluster != value.cluster)
                {
                    return Err("duplicate or non-member receiver enrollment");
                }
                self.snapshot.external_receiver_enrollment976 = Some(value);
                Ok(())
            }
            RECORD_HISTORICAL_TRUST_ANCHOR => {
                if self.snapshot.historical_trust_anchor861.is_some()
                    || !self.snapshot.historical_trust_transitions861.is_empty()
                {
                    return Err("duplicate or out of order historical trust anchor");
                }
                self.snapshot.historical_trust_anchor861 = Some(
                    crate::replication::historical_trust_journal::decode_trust_anchor861(payload)?,
                );
                Ok(())
            }
            RECORD_HISTORICAL_TRUST_TRANSITION => {
                if self.snapshot.historical_trust_anchor861.is_none() {
                    return Err("historical trust transition without genesis");
                }
                let next =
                    crate::replication::historical_trust_journal::decode_trust_transition861(
                        payload,
                    )?;
                self.snapshot.historical_trust_transitions861.push(next);
                Ok(())
            }
            RECORD_AUTHENTICATED_EVIDENCE => {
                let mut c = Cursor::new(payload);
                let digest = take_digest(&mut c)?;
                let receipt = ReplicationAuthenticationReceipt {
                    proof_digest: take_digest(&mut c)?,
                    payload_digest: take_digest(&mut c)?,
                    trust_epoch: c.u64()?,
                    voter: ReplicaId::new(c.u64()?),
                    signer: take_key(&mut c)?,
                };
                c.finish()?;
                insert_unique(
                    &mut self.snapshot.authenticated_evidence,
                    digest,
                    receipt,
                    "duplicate authenticated evidence",
                )
            }
            RECORD_AUTHENTICATED_EVIDENCE_INDEX => {
                let mut c = Cursor::new(payload);
                let key = (c.u64()?, ReplicaId::new(c.u64()?), take_digest(&mut c)?);
                let signer = take_key(&mut c)?;
                c.finish()?;
                insert_unique(
                    &mut self.snapshot.authenticated_evidence_index,
                    key,
                    signer,
                    "duplicate authenticated evidence index",
                )
            }
            _ => Err("invalid security semantic authority record tag"),
        }
    }

    fn apply_recovery_record(&mut self, tag: u8, payload: &[u8]) -> Result<(), &'static str> {
        match tag {
            RECORD_READER_ADMISSION970 | RECORD_READER_RELEASE970 => {
                let signed = decode_signed_peer_evidence(payload)?;
                let (key, is_release) = match signed.evidence {
                    crate::replication::ReplicationPeerEvidence::ReaderCapability970(value)
                        if tag == RECORD_READER_ADMISSION970 =>
                    {
                        (
                            super::super::reader_capability970::capability_key970(&value),
                            false,
                        )
                    }
                    crate::replication::ReplicationPeerEvidence::ReaderRelease970(value)
                        if tag == RECORD_READER_RELEASE970 =>
                    {
                        (
                            super::super::reader_capability970::capability_key970(&value.admission),
                            true,
                        )
                    }
                    _ => return Err("reader capability semantic kind mismatch"),
                };
                let receipt = authentication_receipt(&signed)
                    .map_err(|_| "reader evidence receipt invalid")?;
                if self
                    .snapshot
                    .authenticated_evidence
                    .get(&receipt.proof_digest)
                    != Some(&receipt)
                {
                    return Err("reader capability lacks authenticated evidence receipt");
                }
                if is_release {
                    if !self.snapshot.reader_admissions970.contains_key(&key) {
                        return Err("reader release precedes admission");
                    }
                    insert_unique(
                        &mut self.snapshot.reader_releases970,
                        key,
                        signed,
                        "duplicate reader release",
                    )
                } else {
                    if !self
                        .snapshot
                        .owner_rosters969
                        .contains_key(&(key.0, key.1, key.2, key.3))
                    {
                        return Err("reader admission precedes known owner roster");
                    }
                    insert_unique(
                        &mut self.snapshot.reader_admissions970,
                        key,
                        signed,
                        "duplicate reader admission",
                    )
                }
            }
            RECORD_SOURCE_OWNER_ROSTER969 => {
                let roster = super::super::owner_roster969::decode_roster969(payload)?;
                let key = (
                    roster.source.membership_epoch,
                    roster.source.origin,
                    roster.source.branch,
                    roster.source.source_generation,
                );
                if self.snapshot.retirement_preparations968.get(&key)
                    != Some(&roster.birth_commitment)
                {
                    return Err("semantic owner roster has no prepared native source");
                }
                insert_unique(
                    &mut self.snapshot.owner_rosters969,
                    key,
                    roster,
                    "duplicate semantic source owner roster",
                )
            }
            RECORD_SOURCE_RETIREMENT_PREPARE968 => {
                let (issue, birth) =
                    super::super::source_retirement968::decode_preparation968(payload)?;
                let key = (
                    issue.membership_epoch,
                    issue.origin,
                    issue.branch,
                    issue.source_generation,
                );
                let Some(signed) = self.snapshot.source_issues.get(&key) else {
                    return Err("retirement preparation missing source issue");
                };
                if signed.evidence
                    != crate::replication::ReplicationPeerEvidence::SourceIssue(issue)
                    || self.snapshot.native_source_births859.get(&key) != Some(&birth)
                {
                    return Err("retirement preparation mismatched native birth");
                }
                insert_unique(
                    &mut self.snapshot.retirement_preparations968,
                    key,
                    birth,
                    "duplicate source retirement preparation",
                )
            }
            RECORD_REMOTE_SOURCE_FLOOR925 => {
                let floor = super::super::remote_floor925::decode_remote_source_floor925(payload)?;
                let key = (
                    floor.source.origin,
                    floor.source.branch,
                    floor.installer,
                    floor.source.membership_epoch,
                    floor.source.source_generation,
                    floor.effect,
                );
                let source = self
                    .snapshot
                    .source_issues
                    .get(&(
                        floor.source.membership_epoch,
                        floor.source.origin,
                        floor.source.branch,
                        floor.source.source_generation,
                    ))
                    .ok_or("remote floor source issue missing")?;
                let installation = self
                    .snapshot
                    .source_installations
                    .get(&(
                        floor.source.membership_epoch,
                        floor.source.origin,
                        floor.source.branch,
                        floor.source.source_generation,
                        floor.installer,
                    ))
                    .ok_or("remote floor installation missing")?;
                let crate::replication::ReplicationPeerEvidence::InstalledSource(installed) =
                    installation.evidence
                else {
                    return Err("remote floor installation kind");
                };
                if source.evidence
                    != crate::replication::ReplicationPeerEvidence::SourceIssue(floor.source)
                    || installed.source != floor.source
                    || installed.installer != floor.installer
                    || self
                        .snapshot
                        .historical_replacements922
                        .get(&(
                            floor.source.membership_epoch,
                            floor.source.origin,
                            floor.source.branch,
                            floor.source.source_generation,
                            floor.installer,
                            floor.effect,
                        ))
                        .is_none()
                    || floor.carrier_digest.0 == [0; 32]
                {
                    return Err("remote floor semantic witness mismatch");
                }
                insert_unique(
                    &mut self.snapshot.pinned_remote_source_floors925,
                    key,
                    floor,
                    "duplicate remote source floor in semantic base",
                )
            }
            RECORD_SIGNED_HISTORICAL_ACK923 => {
                let signed = decode_signed_peer_evidence(payload)?;
                let crate::replication::ReplicationPeerEvidence::HistoricalOwnerAck923(ack) =
                    signed.evidence
                else {
                    return Err("signed historical source ACK type mismatch");
                };
                let receipt =
                    authentication_receipt(&signed).map_err(|_| "invalid historical ACK proof")?;
                if self
                    .snapshot
                    .authenticated_evidence
                    .get(&receipt.proof_digest)
                    != Some(&receipt)
                    || self.snapshot.authenticated_evidence_index.get(&(
                        receipt.trust_epoch,
                        receipt.voter,
                        receipt.payload_digest,
                    )) != Some(&receipt.signer)
                    || self
                        .snapshot
                        .native_source_births859
                        .get(&(
                            ack.source.membership_epoch,
                            ack.source.origin,
                            ack.source.branch,
                            ack.source.source_generation,
                        ))
                        .is_none()
                {
                    return Err("unbound source historical ACK authentication");
                }
                let source = self
                    .snapshot
                    .source_issues
                    .get(&(
                        ack.source.membership_epoch,
                        ack.source.origin,
                        ack.source.branch,
                        ack.source.source_generation,
                    ))
                    .ok_or("source ACK issue not present")?;
                let install = self
                    .snapshot
                    .source_installations
                    .get(&(
                        ack.source.membership_epoch,
                        ack.source.origin,
                        ack.source.branch,
                        ack.source.source_generation,
                        ack.installer,
                    ))
                    .ok_or("source ACK installation not present")?;
                let crate::replication::ReplicationPeerEvidence::SourceIssue(original) =
                    source.evidence
                else {
                    return Err("source ACK issue has wrong kind");
                };
                let crate::replication::ReplicationPeerEvidence::InstalledSource(installed) =
                    install.evidence
                else {
                    return Err("source ACK installer has wrong kind");
                };
                if original != ack.source
                    || installed.source != ack.source
                    || installed.installer != ack.installer
                    || receipt.voter != ack.installer
                    || ack.source_revision >= ack.target_revision
                    || super::super::historical_replacement922::replacement_digest922(
                        source,
                        install,
                        ack.effect,
                        ack.source_revision,
                        ack.target_revision,
                    )
                    .map_err(|_| "invalid historical ACK transferred proof")?
                        != ack.transfer_digest
                {
                    return Err("source historical ACK semantic proof mismatch");
                }
                insert_unique(
                    &mut self.snapshot.source_historical_acks923,
                    (
                        ack.source.membership_epoch,
                        ack.source.origin,
                        ack.source.branch,
                        ack.source.source_generation,
                        ack.installer,
                        ack.effect,
                    ),
                    signed,
                    "duplicate source historical ACK semantic record",
                )
            }
            RECORD_HISTORICAL_REPLACEMENT922 => {
                let mut c = Cursor::new(payload);
                let epoch = c.u64()?;
                let origin = ReplicaId::new(c.u64()?);
                let branch = crate::replication::ReplicationBranchId::new(c.u128()?);
                let generation = c.u64()?;
                let installer = ReplicaId::new(c.u64()?);
                let effect = RevisionEffectId(c.u128()?);
                let source_revision = RevisionId::new(c.u64()?);
                let target_revision = RevisionId::new(c.u64()?);
                let digest = take_digest(&mut c)?;
                c.finish()?;
                let source = self
                    .snapshot
                    .source_issues
                    .get(&(epoch, origin, branch, generation))
                    .ok_or("historical replacement source issue absent")?;
                let installed = self
                    .snapshot
                    .source_installations
                    .get(&(epoch, origin, branch, generation, installer))
                    .ok_or("historical replacement installed source absent")?;
                let crate::replication::ReplicationPeerEvidence::SourceIssue(issue) =
                    source.evidence
                else {
                    return Err("historical replacement source evidence is not issue");
                };
                let crate::replication::ReplicationPeerEvidence::InstalledSource(receipt) =
                    installed.evidence
                else {
                    return Err("historical replacement receiver evidence is not installation");
                };
                if epoch == 0
                    || origin.raw() == 0
                    || installer.raw() == 0
                    || generation == 0
                    || issue.membership_epoch != epoch
                    || issue.origin != origin
                    || issue.branch != branch
                    || issue.source_generation != generation
                    || receipt.source != issue
                    || receipt.installer != installer
                    || source_revision >= target_revision
                    || digest.0 == [0; 32]
                    || super::super::historical_replacement922::replacement_digest922(
                        source,
                        installed,
                        effect,
                        source_revision,
                        target_revision,
                    )
                    .map_err(|_| "historical replacement proof cannot be decoded")?
                        != digest
                {
                    return Err("historical replacement semantic proof mismatch");
                }
                insert_unique(
                    &mut self.snapshot.historical_replacements922,
                    (epoch, origin, branch, generation, installer, effect),
                    (source_revision, target_revision, digest),
                    "duplicate historical replacement semantic record",
                )
            }

            RECORD_SIGNED_SOURCE_ISSUE => {
                let signed = decode_signed_peer_evidence(payload)?;
                let crate::replication::ReplicationPeerEvidence::SourceIssue(issue) =
                    &signed.evidence
                else {
                    return Err("signed source issue record has wrong evidence kind");
                };
                let receipt = authentication_receipt(&signed)
                    .map_err(|_| "invalid source issue proof digest")?;
                if self
                    .snapshot
                    .authenticated_evidence
                    .get(&receipt.proof_digest)
                    != Some(&receipt)
                    || self.snapshot.authenticated_evidence_index.get(&(
                        receipt.trust_epoch,
                        receipt.voter,
                        receipt.payload_digest,
                    )) != Some(&receipt.signer)
                {
                    return Err("source issue does not match authenticated authority receipts");
                }
                insert_unique(
                    &mut self.snapshot.source_issues,
                    (
                        issue.membership_epoch,
                        issue.origin,
                        issue.branch,
                        issue.source_generation,
                    ),
                    signed,
                    "duplicate signed origin source issue",
                )
            }
            RECORD_NATIVE_SOURCE_BIRTH => {
                let signed = decode_signed_peer_evidence(payload)?;
                let crate::replication::ReplicationPeerEvidence::SourceIssue(issue) =
                    &signed.evidence
                else {
                    return Err("native source birth has wrong evidence kind");
                };
                let key = (
                    issue.membership_epoch,
                    issue.origin,
                    issue.branch,
                    issue.source_generation,
                );
                if self.snapshot.source_issues.get(&key) != Some(&signed) {
                    return Err("native source birth lacks exact signed source record");
                }
                let receipt = authentication_receipt(&signed)
                    .map_err(|_| "native source birth has invalid proof digest")?;
                insert_unique(
                    &mut self.snapshot.native_source_births859,
                    key,
                    receipt.proof_digest,
                    "duplicate native source birth in semantic authority",
                )
            }
            RECORD_SIGNED_SOURCE_INSTALL => {
                let signed = decode_signed_peer_evidence(payload)?;
                let crate::replication::ReplicationPeerEvidence::InstalledSource(value) =
                    &signed.evidence
                else {
                    return Err("signed source install record has wrong evidence kind");
                };
                let receipt = authentication_receipt(&signed)
                    .map_err(|_| "invalid source install proof digest")?;
                if self
                    .snapshot
                    .authenticated_evidence
                    .get(&receipt.proof_digest)
                    != Some(&receipt)
                    || self.snapshot.authenticated_evidence_index.get(&(
                        receipt.trust_epoch,
                        receipt.voter,
                        receipt.payload_digest,
                    )) != Some(&receipt.signer)
                {
                    return Err(
                        "source installation does not match authenticated authority receipts",
                    );
                }
                if !self
                    .snapshot
                    .source_issues
                    .get(&(
                        value.source.membership_epoch,
                        value.source.origin,
                        value.source.branch,
                        value.source.source_generation,
                    ))
                    .is_some_and(|origin| {
                        origin.evidence
                            == crate::replication::ReplicationPeerEvidence::SourceIssue(
                                value.source,
                            )
                    })
                {
                    return Err("source installation missing original origin source issue");
                }
                insert_unique(
                    &mut self.snapshot.source_installations,
                    (
                        value.source.membership_epoch,
                        value.source.origin,
                        value.source.branch,
                        value.source.source_generation,
                        value.installer,
                    ),
                    signed,
                    "duplicate signed source installation",
                )
            }
            RECORD_CHECKPOINT_INSTALL_ACK => {
                let ack = decode_checkpoint_install_ack828(payload)?;
                insert_unique(
                    &mut self.snapshot.checkpoint_install_acks,
                    (ack.membership_epoch, ack.voter, ack.source_generation),
                    CheckpointInstallWitness::Legacy(ack),
                    "duplicate checkpoint install acknowledgement",
                )
            }
            RECORD_SIGNED_CHECKPOINT_INSTALL => {
                let signed = decode_signed_peer_evidence(payload)?;
                let crate::replication::ReplicationPeerEvidence::CheckpointInstallAck(ack) =
                    &signed.evidence
                else {
                    return Err("signed checkpoint record has wrong evidence kind");
                };
                let key = (ack.membership_epoch, ack.voter, ack.source_generation);
                let receipt = authentication_receipt(&signed)
                    .map_err(|_| "invalid signed checkpoint proof digest")?;
                if self
                    .snapshot
                    .authenticated_evidence
                    .get(&receipt.proof_digest)
                    != Some(&receipt)
                    || self.snapshot.authenticated_evidence_index.get(&(
                        receipt.trust_epoch,
                        receipt.voter,
                        receipt.payload_digest,
                    )) != Some(&receipt.signer)
                {
                    return Err(
                        "signed checkpoint record does not match authenticated authority receipts",
                    );
                }
                insert_unique(
                    &mut self.snapshot.checkpoint_install_acks,
                    key,
                    CheckpointInstallWitness::Signed {
                        ack: *ack,
                        trust_epoch: signed.trust_epoch,
                        signer: signed.signer,
                        signature: signed.signature,
                    },
                    "duplicate signed checkpoint install evidence",
                )
            }
            RECORD_JOINT_MEMBERSHIP_ACK => {
                let mut c = Cursor::new(payload);
                let previous = c.u64()?;
                let next = c.u64()?;
                let voter = ReplicaId::new(c.u64()?);
                let ack = ReplicationJointMembershipAck {
                    voter,
                    previous_membership_epoch: previous,
                    next_membership_epoch: next,
                    term: c.u64()?,
                    leader: ReplicaId::new(c.u64()?),
                    next_membership_digest: take_digest(&mut c)?,
                };
                c.finish()?;
                insert_unique(
                    &mut self.snapshot.joint_membership_acks,
                    (previous, next, voter),
                    ack,
                    "duplicate joint membership ack",
                )
            }
            RECORD_RECOVERY_ACK => {
                let mut c = Cursor::new(payload);
                let key = (c.u64()?, c.u64()?, ReplicaId::new(c.u64()?));
                let ack = super::super::AuthenticatedRecoveryAckIndex {
                    leader: ReplicaId::new(c.u64()?),
                    trust_epoch: c.u64()?,
                    payload_digest: take_digest(&mut c)?,
                    lock_frontier_digest: take_digest(&mut c)?,
                };
                c.finish()?;
                insert_unique(
                    &mut self.snapshot.recovery_acks,
                    key,
                    ack,
                    "duplicate recovery ack",
                )
            }
            RECORD_RECOVERY_LOCK_FRONTIER => {
                let (digest, locks) = decode_recovery_lock_frontier_owner(payload)?;
                insert_unique(
                    &mut self.snapshot.recovery_lock_frontiers,
                    digest,
                    locks,
                    "duplicate recovery lock frontier",
                )
            }
            RECORD_QUORUM_AVAILABILITY => {
                singleton_once(
                    &mut self.seen_singletons,
                    SINGLETON_QUORUM_AVAILABILITY,
                    "duplicate quorum availability record",
                )?;
                let mut c = Cursor::new(payload);
                self.snapshot.quorum_availability = match c.u8()? {
                    0 => None,
                    1 => Some(ReplicationQuorumAvailability::Available {
                        membership_epoch: c.u64()?,
                        term: c.u64()?,
                    }),
                    2 => Some(ReplicationQuorumAvailability::Lost(ReplicationQuorumLoss {
                        membership_epoch: c.u64()?,
                        observed_term: c.u64()?,
                    })),
                    _ => return Err("invalid quorum availability tag"),
                };
                c.finish()
            }
            _ => Err("invalid recovery semantic authority record tag"),
        }
    }

    fn apply_publication_record(&mut self, tag: u8, payload: &[u8]) -> Result<(), &'static str> {
        match tag {
            RECORD_PUBLISHED_EFFECT => {
                let mut c = Cursor::new(payload);
                let effect = RevisionEffectId(c.u128()?);
                c.finish()?;
                if self.snapshot.published_effects.insert(effect) {
                    Ok(())
                } else {
                    Err("duplicate published effect")
                }
            }
            RECORD_PUBLISHED_BRANCH => {
                let mut c = Cursor::new(payload);
                let id = ReplicationBranchId::new(c.u128()?);
                let head = ReplicationBranchHead {
                    branch: id,
                    head_revision: RevisionId::new(c.u64()?),
                    head_effect: RevisionEffectId(c.u128()?),
                    retired: decode_bool(&mut c, "invalid published branch retired flag")?,
                };
                c.finish()?;
                insert_unique(
                    &mut self.snapshot.published_branches,
                    id,
                    head,
                    "duplicate published branch",
                )
            }
            _ => Err("invalid publication semantic authority record tag"),
        }
    }

    pub(in crate::replication::authority) fn finish(
        self,
    ) -> Result<ReplicationAuthoritySemanticSnapshot, &'static str> {
        if let Some(anchor) = &self.snapshot.historical_trust_anchor861 {
            let roots = anchor
                .root_set()
                .map_err(|_| "historical trust anchor invalid")?;
            let verified = crate::replication::verify_historical_trust_chain861(
                &roots,
                &anchor.policy,
                &self.snapshot.historical_trust_transitions861,
            )
            .map_err(|_| "historical trust carrier has invalid signatures or epochs")?;
            if self.snapshot.peer_auth_policy.as_ref() != Some(&verified.policy) {
                return Err("historical trust carrier policy disagrees with signed head");
            }
        }
        if self.seen_singletons != REQUIRED_SINGLETONS {
            return Err("replication semantic authority carrier is missing singleton state");
        }
        for lane in self.snapshot.transport_lanes1015.values() {
            if self
                .snapshot
                .transport_commits913
                .keys()
                .any(|(epoch, _)| *epoch >= lane.pins.epoch)
            {
                return Err("unanchored transport history crosses strict cutover");
            }
            if let Some(policy) = self
                .snapshot
                .peer_auth_policy
                .as_ref()
                .filter(|p| p.trust_epoch == lane.pins.epoch)
            {
                if policy.cluster.0 != lane.pins.cluster
                    || policy.peer_keys.get(&ReplicaId::new(lane.pins.sender))
                        != Some(&kernel_auth::key_id(&lane.pins.sender_key))
                {
                    return Err("semantic transport lane disagrees with durable peer policy");
                }
            }
        }
        let exact_effect = |id, digest, position| {
            self.snapshot.effects.get(&id).is_some_and(|e| {
                e.ordered_by.position == position && e.vote_digest1044().ok() == Some(digest)
            })
        };
        for ((epoch, position, voter), vote) in &self.snapshot.effect_votes {
            if vote.membership_epoch != *epoch
                || vote.voter != *voter
                || !exact_effect(vote.effect, vote.effect_digest, *position)
            {
                return Err("semantic carrier vote differs from durable effect envelope");
            }
        }
        for ((epoch, term, position, voter), vote) in &self.snapshot.decision_votes {
            if vote.membership_epoch != *epoch
                || vote.term != *term
                || vote.position != *position
                || vote.voter != *voter
                || !exact_effect(vote.effect, vote.effect_digest, *position)
            {
                return Err("semantic carrier decision vote differs from durable effect envelope");
            }
        }
        for (position, lock) in &self.snapshot.decision_locks {
            if lock.position != *position
                || !exact_effect(lock.effect, lock.effect_digest, *position)
            {
                return Err("semantic carrier decision lock differs from durable effect envelope");
            }
        }
        let mut sequences = BTreeSet::new();
        let mut anchored_historical = BTreeSet::new();
        for lane in self.snapshot.transport_lanes1015.values() {
            for effect in &lane.records {
                if let Some(frame) = &effect.peer_frame1018 {
                    let signed = effect
                        .record
                        .proposal
                        .verify_preimage1017(frame, &lane.pins)
                        .map_err(|_| "joint transport semantic preimage invalid")?;
                    let peer = if let Some(evidence) = effect.historical_evidence1025.as_deref() {
                        let (peer, ack) = crate::historical_ack1025::historical_peer1025(&signed)
                            .map_err(|_| "joint historical semantic kind invalid")?;
                        let birth = crate::historical_ack1025::HistoricalAckProjection1025::verify(
                            evidence, ack, &lane.pins,
                        )
                        .map_err(|_| "joint historical resource projection invalid")?;
                        let key = (
                            ack.source.membership_epoch,
                            ack.source.origin,
                            ack.source.branch,
                            ack.source.source_generation,
                        );
                        if self.snapshot.native_source_births859.get(&key) != Some(&birth) {
                            return Err("joint historical original birth differs");
                        }
                        anchored_historical.insert(
                            authentication_receipt(peer)
                                .map_err(|_| "joint historical receipt invalid")?
                                .proof_digest,
                        );
                        peer
                    } else {
                        if effect.target.is_some() {
                            super::super::joint_transport1018::target_peer1020(&signed)
                        } else {
                            super::super::joint_transport1018::ordinary_peer1018(&signed)
                        }
                        .map_err(|_| "joint transport semantic kind invalid")?
                    };
                    let receipt = authentication_receipt(peer)
                        .map_err(|_| "joint transport receipt invalid")?;
                    if self
                        .snapshot
                        .authenticated_evidence
                        .get(&receipt.proof_digest)
                        != Some(&receipt)
                        || self.snapshot.authenticated_evidence_index.get(&(
                            receipt.trust_epoch,
                            receipt.voter,
                            receipt.payload_digest,
                        )) != Some(&receipt.signer)
                    {
                        return Err("joint transport missing exact authority receipt");
                    }
                    self.snapshot.validate_joint_peer_projection1018(peer)?;
                }
                if let Some(slot) = effect.slot(&lane.pins) {
                    if self
                        .snapshot
                        .transport_slots1012
                        .contains_key(&slot.execution)
                    {
                        return Err("anchored target conflicts with prior local execution slot");
                    }
                }
            }
        }
        for signed in self.snapshot.source_historical_acks923.values() {
            let receipt =
                authentication_receipt(signed).map_err(|_| "historical ACK receipt invalid")?;
            if self
                .snapshot
                .transport_lanes1015
                .contains_key(&(signed.trust_epoch, receipt.voter))
                && !anchored_historical.contains(&receipt.proof_digest)
            {
                return Err("strict historical ACK missing joint resource projection");
            }
        }
        for receipt in self.snapshot.transport_slots1012.values() {
            let (last, proof) = self
                .snapshot
                .transport_commits913
                .get(&(receipt.epoch, receipt.sender))
                .ok_or("transport slot lacks high-water")?;
            if receipt.sequence > *last
                || (receipt.sequence == *last && receipt.signature_digest != *proof)
                || !sequences.insert((receipt.epoch, receipt.sender, receipt.sequence))
            {
                return Err("transport slot conflicts with durable high-water or another slot");
            }
        }
        Ok(self.snapshot)
    }
}

#[cfg(test)]
pub(super) fn roundtrip_records(
    snapshot: &ReplicationAuthoritySemanticSnapshot,
) -> Result<ReplicationAuthoritySemanticSnapshot, DurabilityError> {
    let mut decoder = SemanticAuthorityRecordDecoder::new();
    snapshot.for_each_record(|record| {
        decoder
            .apply_record(record)
            .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })
    })?;
    decoder
        .finish()
        .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })
}

pub(super) fn encode_begin(record_count: usize) -> Result<Vec<u8>, CodecError> {
    let mut begin = Vec::with_capacity(9);
    begin.push(CARRIER_VERSION);
    begin.extend_from_slice(
        &u64::try_from(record_count)
            .map_err(|_| CodecError::LengthOverflow)?
            .to_le_bytes(),
    );
    Ok(begin)
}

pub(in crate::replication::authority) fn decode_begin(
    payload: &[u8],
) -> Result<usize, &'static str> {
    if payload.len() != 9 || payload[0] != CARRIER_VERSION {
        return Err("unsupported replication semantic carrier header");
    }
    usize::try_from(u64::from_le_bytes(
        payload[1..9]
            .try_into()
            .map_err(|_| "semantic carrier record count decode")?,
    ))
    .map_err(|_| "semantic carrier record count overflow")
}

pub(super) fn encode_end(canonical_len: u64, digest: [u8; 32]) -> Vec<u8> {
    let mut end = Vec::with_capacity(40);
    end.extend_from_slice(&canonical_len.to_le_bytes());
    end.extend_from_slice(&digest);
    end
}

pub(in crate::replication::authority) fn decode_end(
    payload: &[u8],
) -> Result<(u64, [u8; 32]), &'static str> {
    if payload.len() != 40 {
        return Err("replication semantic carrier end has invalid length");
    }
    let len = u64::from_le_bytes(
        payload[..8]
            .try_into()
            .map_err(|_| "semantic carrier length decode")?,
    );
    let digest = payload[8..40]
        .try_into()
        .map_err(|_| "semantic carrier digest decode")?;
    Ok((len, digest))
}

#[cfg(test)]
mod checkpoint_install_carrier_tests828 {
    use super::*;
    #[test]
    fn cont1044_semantic_carrier_rejects_previous_vote_format() {
        let mut old = encode_begin(42).unwrap();
        old[0] = 2;
        assert!(decode_begin(&old).is_err());
        old[0] = 3;
        assert!(decode_begin(&old).is_err());
        old[0] = 1;
        assert!(decode_begin(&old).is_err());
        assert_eq!(decode_begin(&encode_begin(42).unwrap()).unwrap(), 42);
    }
}

#[cfg(test)]
mod checkpoint_proof_structure_tests829 {
    use super::*;
    use crate::replication::{
        ReplicationCheckpointInstallAck828, ReplicationPeerEvidence, SignedReplicationPeerEvidence,
    };

    fn sample_ack() -> ReplicationCheckpointInstallAck828 {
        ReplicationCheckpointInstallAck828 {
            voter: ReplicaId::new(2),
            membership_epoch: 1,
            source_generation: 3,
            checkpoint_revision: kernel_types::RevisionId::new(40),
            retention_floor: kernel_types::RevisionId::new(30),
            semantic_digest: Sha256Digest([1; 32]),
            physical_digest: Sha256Digest([2; 32]),
            retained_suffix_digest: Sha256Digest([3; 32]),
        }
    }

    #[test]
    fn cont829_legacy_ack_survives_roundtrip_but_never_upgrades_itself_to_signed() {
        let mut snapshot = ReplicationAuthoritySemanticSnapshot::empty();
        let ack = sample_ack();
        let key = (ack.membership_epoch, ack.voter, ack.source_generation);
        snapshot
            .checkpoint_install_acks
            .insert(key, CheckpointInstallWitness::Legacy(ack));
        let decoded = roundtrip_records(&snapshot).unwrap();
        assert_eq!(decoded, snapshot);
        assert_eq!(
            decoded.checkpoint_install_acks.get(&key).unwrap().ack(),
            ack
        );
        assert!(
            decoded
                .checkpoint_install_acks
                .get(&key)
                .unwrap()
                .signed()
                .is_none()
        );
    }

    #[test]
    fn cont829_signed_carrier_cannot_fabricate_proof_from_an_unbound_signature() {
        let ack = sample_ack();
        let forged = SignedReplicationPeerEvidence {
            trust_epoch: 1,
            signer: KeyId([5; 32]),
            evidence: ReplicationPeerEvidence::CheckpointInstallAck(ack),
            signature: [99; 64],
        };
        let mut record = vec![RECORD_SIGNED_CHECKPOINT_INSTALL];
        record.extend_from_slice(&encode_signed_peer_evidence(&forged).unwrap());
        let mut decoder = SemanticAuthorityRecordDecoder::new();
        assert_eq!(
            decoder.apply_record(&record).unwrap_err(),
            "signed checkpoint record does not match authenticated authority receipts"
        );
        let wrong_kind = SignedReplicationPeerEvidence {
            evidence: ReplicationPeerEvidence::TermPromise(
                crate::replication::ReplicationTermPromise {
                    voter: ReplicaId::new(2),
                    membership_epoch: 1,
                    term: 1,
                },
            ),
            ..forged
        };
        let mut record = vec![RECORD_SIGNED_CHECKPOINT_INSTALL];
        record.extend_from_slice(&encode_signed_peer_evidence(&wrong_kind).unwrap());
        assert_eq!(
            decoder.apply_record(&record).unwrap_err(),
            "signed checkpoint record has wrong evidence kind"
        );
    }
}
