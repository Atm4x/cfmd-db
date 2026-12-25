use kernel_auth::{Sha256Digest, TrustRootSet, sha256};

use super::{AuthenticatedRecoveryAckIndex, CheckpointInstallWitness, ReplicationAuthorityJournal};
use crate::replication::codec::{
    KIND_AUTHENTICATED_MEMBERSHIP_VOTE_REF, KIND_AUTHENTICATED_PEER_EVIDENCE,
    KIND_AUTHENTICATED_RECOVERY_ACK_REF, KIND_NATIVE_SOURCE_BIRTH, KIND_PEER_AUTH_POLICY,
    authentication_receipt, encode_peer_auth_policy, encode_peer_evidence,
    encode_signed_membership_vote_ref, encode_signed_peer_evidence, encode_signed_recovery_ack_ref,
    evidence_voter, recovery_lock_frontier_digest,
};
use crate::replication::{
    ReplicaId, ReplicationAuthenticationReceipt, ReplicationJointMembershipAck,
    ReplicationPeerAuthPolicy, ReplicationPeerEvidence, SignedReplicationPeerEvidence, protocol,
    replication_peer_evidence_signing_message,
};
use crate::runtime::DurabilityError;
impl ReplicationAuthorityJournal {
    fn validate_peer_auth_policy(
        &self,
        policy: &ReplicationPeerAuthPolicy,
        trust: &TrustRootSet,
    ) -> Result<(), DurabilityError> {
        if policy.cluster.0 == [0; 32] {
            return Err(protocol("replication peer-auth cluster identity is zero"));
        }
        if policy.trust_epoch == 0 || trust.epoch() != policy.trust_epoch {
            return Err(protocol(
                "replication peer-auth trust epoch does not match trust roots",
            ));
        }
        if policy.peer_keys.is_empty() {
            return Err(protocol("replication peer-auth policy has no peer keys"));
        }
        if policy.peer_keys.keys().any(|replica| replica.raw() == 0) {
            return Err(protocol(
                "replication peer-auth policy contains replica zero",
            ));
        }
        if policy.peer_keys.values().any(|key| !trust.contains(*key)) {
            return Err(protocol(
                "replication peer-auth policy references an untrusted key",
            ));
        }
        if let Some(current) = self.current_membership()
            && current
                .members
                .iter()
                .any(|member| !policy.peer_keys.contains_key(member))
        {
            return Err(protocol(
                "replication peer-auth policy does not cover current membership",
            ));
        }
        if let Some(previous) = &self.peer_auth_policy {
            if previous.cluster != policy.cluster {
                return Err(protocol("replication peer-auth cluster identity changed"));
            }
            if policy.trust_epoch != previous.trust_epoch.saturating_add(1) {
                return Err(protocol(
                    "replication peer-auth trust epoch did not advance by one",
                ));
            }
        }
        Ok(())
    }

    pub(super) fn validate_replayed_peer_auth_policy(
        &self,
        policy: &ReplicationPeerAuthPolicy,
    ) -> Result<(), DurabilityError> {
        if self.historical_trust_anchor861.is_some()
            && self.peer_auth_policy.as_ref() != Some(policy)
        {
            return Err(protocol(
                "replayed trust policy bypasses signed rotation chain",
            ));
        }
        if policy.cluster.0 == [0; 32]
            || policy.trust_epoch == 0
            || policy.peer_keys.is_empty()
            || policy.peer_keys.keys().any(|replica| replica.raw() == 0)
        {
            return Err(protocol(
                "replication peer-auth policy is malformed during replay",
            ));
        }
        if let Some(current) = self.current_membership()
            && current
                .members
                .iter()
                .any(|member| !policy.peer_keys.contains_key(member))
        {
            return Err(protocol(
                "replication peer-auth policy does not cover current membership during replay",
            ));
        }
        if let Some(previous) = &self.peer_auth_policy
            && (previous.cluster != policy.cluster
                || policy.trust_epoch != previous.trust_epoch.saturating_add(1))
        {
            return Err(protocol(
                "replication peer-auth policy replay violates monotone trust epoch",
            ));
        }
        Ok(())
    }

    pub(super) fn validate_replayed_peer_evidence(
        &self,
        signed: &SignedReplicationPeerEvidence,
    ) -> Result<(), DurabilityError> {
        let policy = self
            .peer_auth_policy
            .as_ref()
            .ok_or_else(|| protocol("replication peer evidence replay has no auth policy"))?;
        if signed.trust_epoch != policy.trust_epoch {
            return Err(protocol(
                "replication peer evidence replay uses stale trust epoch",
            ));
        }
        let voter = evidence_voter(&signed.evidence);
        if policy.peer_keys.get(&voter) != Some(&signed.signer) {
            return Err(protocol(
                "replication peer evidence replay signer does not match durable policy",
            ));
        }
        self.validate_peer_evidence_semantics(&signed.evidence)
    }

    fn verify_peer_evidence(
        &self,
        trust: &TrustRootSet,
        signed: &SignedReplicationPeerEvidence,
    ) -> Result<ReplicationAuthenticationReceipt, DurabilityError> {
        let policy = self
            .peer_auth_policy
            .as_ref()
            .ok_or_else(|| protocol("replication peer authentication is not activated"))?;
        if signed.trust_epoch != policy.trust_epoch || trust.epoch() != policy.trust_epoch {
            return Err(protocol(
                "replication peer evidence uses a stale trust epoch",
            ));
        }
        let voter = evidence_voter(&signed.evidence);
        let expected = policy
            .peer_keys
            .get(&voter)
            .ok_or_else(|| protocol("replication peer evidence voter has no authorized key"))?;
        if *expected != signed.signer || !trust.contains(signed.signer) {
            return Err(protocol(
                "replication peer evidence signer is not authorized for voter",
            ));
        }
        self.validate_peer_evidence_semantics(&signed.evidence)?;
        let message = replication_peer_evidence_signing_message(
            policy.cluster,
            signed.trust_epoch,
            signed.signer,
            &signed.evidence,
        )?;
        trust
            .verify_message(signed.signer, &message, &signed.signature)
            .map_err(|_| protocol("replication peer evidence signature verification failed"))?;
        authentication_receipt(signed)
    }

    fn validate_peer_evidence_semantics(
        &self,
        evidence: &ReplicationPeerEvidence,
    ) -> Result<(), DurabilityError> {
        match evidence {
            ReplicationPeerEvidence::TermPromise(value) => {
                self.validate_term_member(value.membership_epoch, value.voter, value.term)
            }
            ReplicationPeerEvidence::LeaderVote(value) => self.validate_leader_vote(value),
            ReplicationPeerEvidence::EffectVote(value) => self.validate_effect_vote(value),
            ReplicationPeerEvidence::MembershipVote(value) => self.validate_membership_vote(value),
            ReplicationPeerEvidence::DecisionVote(value) => self.validate_decision_vote(value),
            ReplicationPeerEvidence::JointMembershipAck(value) => {
                self.validate_joint_membership_ack(value)
            }
            ReplicationPeerEvidence::RecoveryAck(value) => self.validate_recovery_ack(value),
            ReplicationPeerEvidence::CheckpointInstallAck(value) => {
                self.validate_checkpoint_install_ack828(value)
            }
            ReplicationPeerEvidence::SourceIssue(value) => self.validate_source_issue834(value),
            ReplicationPeerEvidence::InstalledSource(value) => {
                self.validate_installed_source835(value)
            }
            ReplicationPeerEvidence::ReaderCapability970(value) => {
                self.validate_reader_admission970(value)
            }
            ReplicationPeerEvidence::ReaderRelease970(value) => {
                self.validate_reader_release970(value)
            }
            ReplicationPeerEvidence::HistoricalOwnerAck923(value) => {
                if self
                    .current_membership()
                    .is_none_or(|m| m.epoch != value.source.membership_epoch)
                {
                    return Err(protocol(
                        "source historical ACK membership epoch is not current",
                    ));
                }
                self.validate_historical_ack923(value)
            }
        }
    }

    pub(super) fn validate_authenticated_evidence_index(
        &self,
        signed: &SignedReplicationPeerEvidence,
    ) -> Result<(), DurabilityError> {
        match &signed.evidence {
            ReplicationPeerEvidence::ReaderCapability970(value) => {
                let key = super::reader_capability970::capability_key970(value);
                if self
                    .reader_admissions970
                    .get(&key)
                    .is_some_and(|old| old != signed)
                {
                    return Err(protocol("conflicting signed reader admission"));
                }
            }
            ReplicationPeerEvidence::ReaderRelease970(value) => {
                let key = super::reader_capability970::capability_key970(&value.admission);
                if self
                    .reader_releases970
                    .get(&key)
                    .is_some_and(|old| old != signed)
                {
                    return Err(protocol("conflicting signed reader release"));
                }
            }
            ReplicationPeerEvidence::JointMembershipAck(value) => {
                let key = (
                    value.previous_membership_epoch,
                    value.next_membership_epoch,
                    value.voter,
                );
                if self
                    .joint_membership_acks
                    .get(&key)
                    .is_some_and(|existing| existing != value)
                {
                    return Err(protocol(
                        "replication voter published conflicting joint-membership acknowledgements",
                    ));
                }
            }
            ReplicationPeerEvidence::InstalledSource(value) => {
                let key = (
                    value.source.membership_epoch,
                    value.source.origin,
                    value.source.branch,
                    value.source.source_generation,
                    value.installer,
                );
                if self
                    .source_installations
                    .get(&key)
                    .is_some_and(|prior| prior != signed)
                {
                    return Err(protocol("conflicting authenticated source installation"));
                }
                for ((epoch, origin, branch, generation, installer), prior) in
                    &self.source_installations
                {
                    if (*epoch, *origin, *branch, *installer)
                        == (
                            value.source.membership_epoch,
                            value.source.origin,
                            value.source.branch,
                            value.installer,
                        )
                        && *generation != value.source.source_generation
                    {
                        let ReplicationPeerEvidence::InstalledSource(old) = &prior.evidence else {
                            unreachable!()
                        };
                        if (*generation < value.source.source_generation
                            && old.retention_floor > value.retention_floor)
                            || (*generation > value.source.source_generation
                                && old.retention_floor < value.retention_floor)
                        {
                            return Err(protocol("source installation retention floor regressed"));
                        }
                    }
                }
            }
            ReplicationPeerEvidence::SourceIssue(value) => {
                let key = (
                    value.membership_epoch,
                    value.origin,
                    value.branch,
                    value.source_generation,
                );
                if self
                    .source_issues
                    .get(&key)
                    .is_some_and(|prior| prior != signed)
                {
                    return Err(protocol("conflicting authenticated origin source issue"));
                }
                for ((epoch, origin, branch, generation), prior) in &self.source_issues {
                    if (*epoch, *origin, *branch)
                        == (value.membership_epoch, value.origin, value.branch)
                        && *generation != value.source_generation
                    {
                        let ReplicationPeerEvidence::SourceIssue(old) = &prior.evidence else {
                            unreachable!()
                        };
                        if (*generation < value.source_generation
                            && old.checkpoint_revision.raw() > value.checkpoint_revision.raw())
                            || (*generation > value.source_generation
                                && old.checkpoint_revision.raw() < value.checkpoint_revision.raw())
                        {
                            return Err(protocol(
                                "origin source issue checkpoint regressed across generations",
                            ));
                        }
                    }
                }
            }
            ReplicationPeerEvidence::HistoricalOwnerAck923(value) => {
                let key = (
                    value.source.membership_epoch,
                    value.source.origin,
                    value.source.branch,
                    value.source.source_generation,
                    value.installer,
                    value.effect,
                );
                if self
                    .source_historical_acks923
                    .get(&key)
                    .is_some_and(|prior| prior != signed)
                {
                    return Err(protocol(
                        "conflicting signed historical source acknowledgement",
                    ));
                }
            }
            ReplicationPeerEvidence::CheckpointInstallAck(value) => {
                let key = (value.membership_epoch, value.voter, value.source_generation);
                if self
                    .checkpoint_install_acks
                    .get(&key)
                    .is_some_and(|prior| prior.ack() != *value)
                {
                    return Err(protocol(
                        "conflicting authenticated checkpoint install acknowledgement",
                    ));
                }
            }
            ReplicationPeerEvidence::RecoveryAck(value) => {
                let key = (value.membership_epoch, value.recovery_term, value.voter);
                let lock_frontier_digest = recovery_lock_frontier_digest(&value.locks)?;
                if let Some(existing) = self.recovery_acks.get(&key)
                    && (existing.leader != value.leader
                        || existing.lock_frontier_digest != lock_frontier_digest)
                {
                    return Err(protocol(
                        "replication voter published conflicting recovery acknowledgements",
                    ));
                }
                if let Some(existing) = self.recovery_lock_frontiers.get(&lock_frontier_digest)
                    && existing.as_slice() != value.locks.as_slice()
                {
                    return Err(protocol(
                        "replication recovery lock frontier digest collision",
                    ));
                }
            }
            _ => {}
        }
        Ok(())
    }

    pub(super) fn apply_authenticated_peer_evidence(
        &mut self,
        signed: &SignedReplicationPeerEvidence,
        receipt: ReplicationAuthenticationReceipt,
    ) -> Result<(), DurabilityError> {
        self.authenticated_evidence
            .insert(receipt.proof_digest, receipt);
        self.authenticated_evidence_index.insert(
            (receipt.trust_epoch, receipt.voter, receipt.payload_digest),
            receipt.signer,
        );
        match &signed.evidence {
            ReplicationPeerEvidence::ReaderCapability970(value) => {
                self.reader_admissions970.insert(
                    super::reader_capability970::capability_key970(value),
                    signed.clone(),
                );
            }
            ReplicationPeerEvidence::ReaderRelease970(value) => {
                self.reader_releases970.insert(
                    super::reader_capability970::capability_key970(&value.admission),
                    signed.clone(),
                );
            }
            ReplicationPeerEvidence::JointMembershipAck(value) => {
                self.joint_membership_acks.insert(
                    (
                        value.previous_membership_epoch,
                        value.next_membership_epoch,
                        value.voter,
                    ),
                    *value,
                );
            }
            ReplicationPeerEvidence::InstalledSource(value) => {
                self.source_installations.insert(
                    (
                        value.source.membership_epoch,
                        value.source.origin,
                        value.source.branch,
                        value.source.source_generation,
                        value.installer,
                    ),
                    signed.clone(),
                );
            }
            ReplicationPeerEvidence::SourceIssue(value) => {
                self.source_issues.insert(
                    (
                        value.membership_epoch,
                        value.origin,
                        value.branch,
                        value.source_generation,
                    ),
                    signed.clone(),
                );
            }
            ReplicationPeerEvidence::HistoricalOwnerAck923(value) => {
                self.source_historical_acks923.insert(
                    (
                        value.source.membership_epoch,
                        value.source.origin,
                        value.source.branch,
                        value.source.source_generation,
                        value.installer,
                        value.effect,
                    ),
                    signed.clone(),
                );
            }
            ReplicationPeerEvidence::CheckpointInstallAck(value) => {
                self.checkpoint_install_acks.insert(
                    (value.membership_epoch, value.voter, value.source_generation),
                    CheckpointInstallWitness::Signed {
                        ack: *value,
                        trust_epoch: signed.trust_epoch,
                        signer: signed.signer,
                        signature: signed.signature,
                    },
                );
            }
            ReplicationPeerEvidence::RecoveryAck(value) => {
                let lock_frontier_digest = recovery_lock_frontier_digest(&value.locks)?;
                self.recovery_lock_frontiers
                    .entry(lock_frontier_digest)
                    .or_insert_with(|| value.locks.clone());
                self.recovery_acks.insert(
                    (value.membership_epoch, value.recovery_term, value.voter),
                    AuthenticatedRecoveryAckIndex {
                        leader: value.leader,
                        trust_epoch: receipt.trust_epoch,
                        payload_digest: receipt.payload_digest,
                        lock_frontier_digest,
                    },
                );
            }
            _ => {}
        }
        Ok(())
    }

    fn commit_authenticated_peer_semantics(
        &mut self,
        evidence: ReplicationPeerEvidence,
    ) -> Result<(), DurabilityError> {
        match evidence {
            ReplicationPeerEvidence::TermPromise(value) => self.record_term_promise(value),
            ReplicationPeerEvidence::LeaderVote(value) => self.record_leader_vote(value),
            ReplicationPeerEvidence::EffectVote(value) => self.record_effect_vote(value),
            ReplicationPeerEvidence::MembershipVote(value) => self.record_membership_vote(value),
            ReplicationPeerEvidence::DecisionVote(value) => self.record_decision_vote(value),
            ReplicationPeerEvidence::JointMembershipAck(_)
            | ReplicationPeerEvidence::RecoveryAck(_)
            | ReplicationPeerEvidence::CheckpointInstallAck(_)
            | ReplicationPeerEvidence::SourceIssue(_)
            | ReplicationPeerEvidence::InstalledSource(_)
            | ReplicationPeerEvidence::HistoricalOwnerAck923(_)
            | ReplicationPeerEvidence::ReaderCapability970(_)
            | ReplicationPeerEvidence::ReaderRelease970(_) => Ok(()),
        }
    }

    pub(super) fn require_authenticated_payload(
        &self,
        voter: ReplicaId,
        trust_epoch: u64,
        payload_digest: Sha256Digest,
    ) -> Result<(), DurabilityError> {
        let Some(policy) = &self.peer_auth_policy else {
            return Ok(());
        };
        if trust_epoch == policy.trust_epoch
            && self
                .authenticated_evidence_index
                .get(&(trust_epoch, voter, payload_digest))
                .is_some_and(|signer| policy.peer_keys.get(&voter) == Some(signer))
        {
            Ok(())
        } else {
            Err(protocol(
                "replication peer evidence is not authenticated in current trust epoch",
            ))
        }
    }

    pub(super) fn require_authenticated_peer_evidence(
        &self,
        evidence: &ReplicationPeerEvidence,
    ) -> Result<(), DurabilityError> {
        let voter = evidence_voter(evidence);
        let (_, payload) = encode_peer_evidence(evidence)?;
        self.require_authenticated_payload(
            voter,
            self.peer_auth_policy
                .as_ref()
                .map_or(0, |policy| policy.trust_epoch),
            sha256(&payload),
        )
    }

    fn validate_joint_membership_ack(
        &self,
        ack: &ReplicationJointMembershipAck,
    ) -> Result<(), DurabilityError> {
        if ack.term == 0 || ack.next_membership_epoch <= ack.previous_membership_epoch {
            return Err(protocol(
                "joint membership acknowledgement has invalid epoch/term",
            ));
        }
        let current = self.current_membership().ok_or_else(|| {
            protocol("joint membership acknowledgement has no current membership")
        })?;
        if current.epoch != ack.previous_membership_epoch {
            return Err(protocol(
                "joint membership acknowledgement uses a stale previous epoch",
            ));
        }
        if !current.members.contains(&ack.leader) {
            return Err(protocol(
                "joint membership acknowledgement names a non-member leader",
            ));
        }
        Ok(())
    }
}

impl ReplicationAuthorityJournal {
    fn validate_source_issue834(
        &self,
        issue: &crate::replication::ReplicationSourceIssue834,
    ) -> Result<(), DurabilityError> {
        let membership = self
            .current_membership()
            .ok_or_else(|| protocol("origin source issue has no membership"))?;
        if issue.origin.raw() == 0
            || issue.branch.raw() == 0
            || issue.membership_epoch != membership.epoch
            || !membership.members.contains(&issue.origin)
            || issue.source_generation == 0
            || issue.checkpoint_revision.raw() == 0
            || [
                issue.manifest_root,
                issue.semantic_digest,
                issue.physical_digest,
                issue.retained_suffix_digest,
            ]
            .iter()
            .any(|h| h.0 == [0; 32])
        {
            return Err(protocol(
                "invalid origin source issue binding or membership",
            ));
        }
        if !self.membership_votes.is_empty()
            || !self.membership_vote_successors.is_empty()
            || !self.joint_membership_certificates.is_empty()
            || !self.joint_membership_acks.is_empty()
        {
            return Err(protocol(
                "origin source issue cannot cross pending reconfiguration",
            ));
        }
        Ok(())
    }

    fn validate_installed_source835(
        &self,
        installed: &crate::replication::ReplicationInstalledSource835,
    ) -> Result<(), DurabilityError> {
        let source = &installed.source;
        self.validate_source_issue834(source)?;
        let membership = self
            .current_membership()
            .ok_or_else(|| protocol("source installer has no membership"))?;
        if installed.installer.raw() == 0
            || !membership.members.contains(&installed.installer)
            || installed.retention_floor.raw() == 0
            || installed.retention_floor > source.checkpoint_revision
        {
            return Err(protocol(
                "invalid source installation issuer or retention floor",
            ));
        }
        let source_key = (
            source.membership_epoch,
            source.origin,
            source.branch,
            source.source_generation,
        );
        let policy = self
            .peer_auth_policy
            .as_ref()
            .ok_or_else(|| protocol("source installation requires active peer authentication"))?;
        if !self.source_issues.get(&source_key).is_some_and(|signed| {
            signed.evidence == ReplicationPeerEvidence::SourceIssue(*source)
                && signed.trust_epoch == policy.trust_epoch
                && policy.peer_keys.get(&source.origin) == Some(&signed.signer)
        }) {
            return Err(protocol(
                "source installation missing exact durable origin first issue",
            ));
        }
        Ok(())
    }

    fn validate_checkpoint_install_ack828(
        &self,
        ack: &crate::replication::ReplicationCheckpointInstallAck828,
    ) -> Result<(), DurabilityError> {
        let current = self
            .current_membership()
            .ok_or_else(|| protocol("checkpoint install has no durable membership"))?;
        if ack.membership_epoch != current.epoch || !current.members.contains(&ack.voter) {
            return Err(protocol(
                "checkpoint install has stale membership or unknown peer",
            ));
        }
        if self.peer_auth_policy.is_none() {
            return Err(protocol(
                "checkpoint install requires authenticated peer policy",
            ));
        }
        if ack.source_generation == 0
            || ack.checkpoint_revision.raw() == 0
            || ack.retention_floor.raw() == 0
            || ack.retention_floor.raw() > ack.checkpoint_revision.raw()
            || ack.semantic_digest.0 == [0; 32]
            || ack.physical_digest.0 == [0; 32]
            || ack.retained_suffix_digest.0 == [0; 32]
        {
            return Err(protocol(
                "checkpoint install has invalid source/checkpoint/floor binding",
            ));
        }
        for ((epoch, voter, generation), prior) in &self.checkpoint_install_acks {
            if *epoch == ack.membership_epoch && *voter == ack.voter {
                if (*generation < ack.source_generation
                    && prior.ack().retention_floor.raw() > ack.retention_floor.raw())
                    || (*generation > ack.source_generation
                        && prior.ack().retention_floor.raw() < ack.retention_floor.raw())
                {
                    return Err(protocol("checkpoint install retention floor regressed"));
                }
            }
        }
        Ok(())
    }

    pub(crate) fn install_peer_auth_policy(
        &mut self,
        policy: ReplicationPeerAuthPolicy,
        trust: &TrustRootSet,
    ) -> Result<(), DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        if self.historical_trust_anchor861.is_some()
            && self.peer_auth_policy.as_ref() != Some(&policy)
        {
            return Err(protocol(
                "historical trust authority requires cross-signed rotation publisher",
            ));
        }
        self.validate_peer_auth_policy(&policy, trust)?;
        if self.peer_auth_policy.as_ref() == Some(&policy) {
            return Ok(());
        }
        let payload = encode_peer_auth_policy(&policy)?;
        self.append_frame(KIND_PEER_AUTH_POLICY, &payload)?;
        self.peer_auth_policy = Some(policy);
        Ok(())
    }

    fn native_source_birth_key859(
        signed: &SignedReplicationPeerEvidence,
    ) -> Result<(u64, ReplicaId, crate::replication::ReplicationBranchId, u64), DurabilityError>
    {
        let ReplicationPeerEvidence::SourceIssue(issue) = &signed.evidence else {
            return Err(protocol(
                "native source birth requires an original signed source issue",
            ));
        };
        Ok((
            issue.membership_epoch,
            issue.origin,
            issue.branch,
            issue.source_generation,
        ))
    }

    fn check_native_source_birth_witness859(
        &self,
        signed: &SignedReplicationPeerEvidence,
    ) -> Result<(u64, ReplicaId, crate::replication::ReplicationBranchId, u64), DurabilityError>
    {
        let key = Self::native_source_birth_key859(signed)?;
        let receipt = authentication_receipt(signed)?;
        if self.source_issues.get(&key) != Some(signed)
            || self.authenticated_evidence.get(&receipt.proof_digest) != Some(&receipt)
            || self.authenticated_evidence_index.get(&(
                receipt.trust_epoch,
                receipt.voter,
                receipt.payload_digest,
            )) != Some(&receipt.signer)
        {
            return Err(protocol(
                "native source birth lacks exact original authenticated source issue",
            ));
        }
        if self
            .native_source_births859
            .get(&key)
            .is_some_and(|prior| *prior != receipt.proof_digest)
        {
            return Err(protocol("conflicting original native source birth proof"));
        }
        Ok(key)
    }

    pub(crate) fn native_source_birth_issue859(
        &self,
        issue: &crate::replication::ReplicationSourceIssue834,
    ) -> bool {
        let key = (
            issue.membership_epoch,
            issue.origin,
            issue.branch,
            issue.source_generation,
        );
        self.source_issues.get(&key).is_some_and(|signed| {
            signed.evidence == ReplicationPeerEvidence::SourceIssue(*issue)
                && self.has_native_source_birth859(signed)
        })
    }

    pub(crate) fn has_native_source_birth859(
        &self,
        signed: &SignedReplicationPeerEvidence,
    ) -> bool {
        let Ok(key) = self.check_native_source_birth_witness859(signed) else {
            return false;
        };
        let Ok(receipt) = authentication_receipt(signed) else {
            return false;
        };
        self.native_source_births859.get(&key) == Some(&receipt.proof_digest)
    }

    pub(super) fn replay_native_source_birth859(
        &mut self,
        signed: &SignedReplicationPeerEvidence,
    ) -> Result<(), DurabilityError> {
        let key = self.check_native_source_birth_witness859(signed)?;
        let receipt = authentication_receipt(signed)?;
        if self
            .native_source_births859
            .insert(key, receipt.proof_digest)
            .is_some()
        {
            return Err(protocol(
                "duplicate original native source birth journal frame",
            ));
        }
        Ok(())
    }

    pub(crate) fn record_native_source_birth859(
        &mut self,
        trust: &TrustRootSet,
        signed: SignedReplicationPeerEvidence,
    ) -> Result<ReplicationAuthenticationReceipt, DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        let key = Self::native_source_birth_key859(&signed)?;
        let receipt = self.verify_peer_evidence(trust, &signed)?;
        if let Some(prior) = self.source_issues.get(&key) {
            if prior != &signed || !self.has_native_source_birth859(&signed) {
                return Err(protocol(
                    "imported or conflicting source cannot be retroactively called native-born",
                ));
            }
            return Ok(receipt);
        }
        self.record_authenticated_peer_evidence(trust, signed.clone())?;
        self.check_native_source_birth_witness859(&signed)?;
        let frame = encode_signed_peer_evidence(&signed)?;
        self.append_frame(KIND_NATIVE_SOURCE_BIRTH, &frame)?;
        self.native_source_births859
            .insert(key, receipt.proof_digest);
        Ok(receipt)
    }

    pub(crate) fn record_authenticated_peer_evidence(
        &mut self,
        trust: &TrustRootSet,
        signed: SignedReplicationPeerEvidence,
    ) -> Result<ReplicationAuthenticationReceipt, DurabilityError> {
        if self
            .transport_lane_pins1015(signed.trust_epoch, evidence_voter(&signed.evidence))
            .is_some()
        {
            return Err(protocol(
                "strict sender evidence requires joint transport commit",
            ));
        }
        self.record_authenticated_peer_evidence_inner923(trust, signed, false)
    }

    /// Only DurableRevisionStore, after exact local Carrier validation, may
    /// admit source-side historical ACKs. Generic peer ingress is fail-closed.
    #[cfg(any(test, feature = "legacy-testkit"))]
    pub(crate) fn record_verified_source_historical_ack923(
        &mut self,
        trust: &TrustRootSet,
        signed: SignedReplicationPeerEvidence,
    ) -> Result<ReplicationAuthenticationReceipt, DurabilityError> {
        if !matches!(
            signed.evidence,
            ReplicationPeerEvidence::HistoricalOwnerAck923(_)
        ) {
            return Err(protocol(
                "source ACK requires exact signed historical evidence",
            ));
        }
        if self
            .transport_lane_pins1015(signed.trust_epoch, evidence_voter(&signed.evidence))
            .is_some()
        {
            return Err(protocol(
                "strict historical ACK requires joint local resource preflight",
            ));
        }
        self.record_authenticated_peer_evidence_inner923(trust, signed, true)
    }

    pub(super) fn record_authenticated_peer_evidence_inner923(
        &mut self,
        trust: &TrustRootSet,
        signed: SignedReplicationPeerEvidence,
        permit_historical_ack923: bool,
    ) -> Result<ReplicationAuthenticationReceipt, DurabilityError> {
        if matches!(
            signed.evidence,
            ReplicationPeerEvidence::HistoricalOwnerAck923(_)
        ) && !permit_historical_ack923
        {
            return Err(protocol(
                "source-side historical ACK requires local Carrier preflight",
            ));
        }
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        let receipt = self.verify_peer_evidence(trust, &signed)?;
        if let Some(existing) = self.authenticated_evidence.get(&receipt.proof_digest) {
            if *existing == receipt {
                if let ReplicationPeerEvidence::CheckpointInstallAck(ack) = &signed.evidence {
                    let key = (ack.membership_epoch, ack.voter, ack.source_generation);
                    if matches!(self.checkpoint_install_acks.get(&key),
                        Some(CheckpointInstallWitness::Legacy(existing)) if existing == ack)
                    {
                        self.validate_authenticated_evidence_index(&signed)?;
                        let payload = encode_signed_peer_evidence(&signed)?;
                        self.append_frame(KIND_AUTHENTICATED_PEER_EVIDENCE, &payload)?;
                        self.apply_authenticated_peer_evidence(&signed, receipt)?;
                    }
                }
                self.commit_authenticated_peer_semantics(signed.evidence)?;
                return Ok(receipt);
            }
            return Err(protocol(
                "replication authentication proof digest collision",
            ));
        }
        self.validate_authenticated_evidence_index(&signed)?;
        match &signed.evidence {
            ReplicationPeerEvidence::MembershipVote(vote) => {
                let successor_digest = self.ensure_membership_vote_successor_durable(&vote.next)?;
                let payload = encode_signed_membership_vote_ref(&signed, successor_digest)?;
                self.append_frame(KIND_AUTHENTICATED_MEMBERSHIP_VOTE_REF, &payload)?;
            }
            ReplicationPeerEvidence::RecoveryAck(ack) => {
                let lock_frontier_digest =
                    self.ensure_recovery_lock_frontier_durable(&ack.locks)?;
                let payload = encode_signed_recovery_ack_ref(&signed, lock_frontier_digest)?;
                self.append_frame(KIND_AUTHENTICATED_RECOVERY_ACK_REF, &payload)?;
            }
            _ => {
                let payload = encode_signed_peer_evidence(&signed)?;
                self.append_frame(KIND_AUTHENTICATED_PEER_EVIDENCE, &payload)?;
            }
        }
        self.apply_authenticated_peer_evidence(&signed, receipt)?;
        self.commit_authenticated_peer_semantics(signed.evidence)?;
        Ok(receipt)
    }
}
