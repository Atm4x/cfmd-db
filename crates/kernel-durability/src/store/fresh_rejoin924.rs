//! Online, nonce-bound original authority readback. No independent persistent
//! monotone floor is implied, and no WAL retirement capability is created.
use std::collections::BTreeSet;

use crate::replication::ReplicationSourceIssue834;
use kernel_auth::{KeyId, Sha256Digest, TrustRootSet, sha256};
use kernel_change::RevisionEffectId;

use super::DurableRevisionStore;
use crate::domain::DurableRevisionChange;
use crate::replication::{ReplicaId, ReplicationHistoricalOwnerAck923};
use crate::runtime::DurabilityError;

const DOMAIN: &[u8] = b"CFMD/ORIGINAL-REJOIN-READBACK/924/V1\0";

fn invalid() -> DurabilityError {
    DurabilityError::Protocol {
        offset: 0,
        reason: "fresh rejoin needs original source ACK, exact receiver Carrier, authorized distinct quorum and fresh challenge",
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct FreshRejoinProbe924 {
    source: ReplicationSourceIssue834,
    effect: RevisionEffectId,
    nonce: [u8; 32],
}

impl FreshRejoinProbe924 {
    #[must_use]
    pub const fn source(&self) -> ReplicationSourceIssue834 {
        self.source
    }
    #[must_use]
    pub const fn effect(&self) -> RevisionEffectId {
        self.effect
    }
    #[must_use]
    pub fn challenge_digest(&self) -> Sha256Digest {
        sha256(&self.nonce)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedFreshRejoinReadback924 {
    pub ack: ReplicationHistoricalOwnerAck923,
    pub installer: ReplicaId,
    pub carrier_digest: Sha256Digest,
    pub nonce: [u8; 32],
    pub signer: KeyId,
    pub signature: [u8; 64],
}

#[derive(Debug, PartialEq, Eq)]
pub struct VerifiedFreshRejoinQuorum924 {
    source: ReplicationSourceIssue834,
    effect: RevisionEffectId,
    challenge_digest: Sha256Digest,
    voters: BTreeSet<ReplicaId>,
}

impl VerifiedFreshRejoinQuorum924 {
    #[must_use]
    pub fn voters(&self) -> &BTreeSet<ReplicaId> {
        &self.voters
    }
    #[must_use]
    pub const fn source(&self) -> ReplicationSourceIssue834 {
        self.source
    }
    #[must_use]
    pub const fn effect(&self) -> RevisionEffectId {
        self.effect
    }
    #[must_use]
    pub const fn challenge_digest(&self) -> Sha256Digest {
        self.challenge_digest
    }
    /// Fresh readback proves online possession of a signed journal statement,
    /// not independent fsync, anti-rollback, inverse coverage or WAL retirement.
    #[must_use]
    pub const fn permits_source_wal_retirement(&self) -> bool {
        false
    }
}

fn message(
    cluster: &[u8; 32],
    trust_epoch: u64,
    ack: &ReplicationHistoricalOwnerAck923,
    nonce: &[u8; 32],
    installer: ReplicaId,
    signer: KeyId,
    carrier_digest: Sha256Digest,
) -> Vec<u8> {
    let source = &ack.source;
    let mut bytes = Vec::with_capacity(288);
    bytes.extend_from_slice(DOMAIN);
    bytes.extend_from_slice(cluster);
    bytes.extend_from_slice(&trust_epoch.to_le_bytes());
    bytes.extend_from_slice(nonce);
    bytes.extend_from_slice(&source.origin.raw().to_le_bytes());
    bytes.extend_from_slice(&source.branch.raw().to_le_bytes());
    bytes.extend_from_slice(&source.membership_epoch.to_le_bytes());
    bytes.extend_from_slice(&source.source_generation.to_le_bytes());
    bytes.extend_from_slice(&source.checkpoint_revision.raw().to_le_bytes());
    bytes.extend_from_slice(&source.manifest_root.0);
    bytes.extend_from_slice(&source.semantic_digest.0);
    bytes.extend_from_slice(&source.physical_digest.0);
    bytes.extend_from_slice(&source.retained_suffix_digest.0);
    bytes.extend_from_slice(&ack.effect.0.to_le_bytes());
    bytes.extend_from_slice(&ack.source_revision.raw().to_le_bytes());
    bytes.extend_from_slice(&ack.target_revision.raw().to_le_bytes());
    bytes.extend_from_slice(&ack.transfer_digest.0);
    bytes.extend_from_slice(&carrier_digest.0);
    bytes.extend_from_slice(&installer.raw().to_le_bytes());
    bytes.extend_from_slice(&signer.0);
    bytes
}

impl DurableRevisionStore {
    /// Hash the original canonical Carrier mutation serialization, including
    /// stable B1 occurrence identities, old preimages and the exact effect cut.
    /// Neither a remote effect ID nor a signed transfer statement supplies it.
    fn local_carrier_digest924(
        &self,
        effect: RevisionEffectId,
        source: kernel_types::RevisionId,
        target: kernel_types::RevisionId,
    ) -> Result<Sha256Digest, DurabilityError> {
        let record = self.revision_effects.get(&effect).ok_or_else(invalid)?;
        let DurableRevisionChange::RelationData {
            carrier_effect: Some(carrier),
            ..
        } = &record.change
        else {
            return Err(invalid());
        };
        if record.source_revision != source
            || record.target_revision != target
            || carrier
                .inverse_requirements640()
                .map_or(true, |steps| steps.is_empty())
        {
            return Err(invalid());
        }
        let mut serialized = b"CFMD/ORIGINAL-CARRIER-INVERSE/924/V1\0".to_vec();
        serialized.extend_from_slice(&effect.0.to_le_bytes());
        serialized.extend_from_slice(&source.raw().to_le_bytes());
        serialized.extend_from_slice(&target.raw().to_le_bytes());
        crate::metadata::encode_revision_change(&mut serialized, &record.change)
            .map_err(|_| invalid())?;
        Ok(sha256(&serialized))
    }

    /// Issue an unpredictable challenge only against an already authenticated
    /// and locally persisted first-party source ACK. This is a transient probe.
    pub fn fresh_rejoin_probe924(
        &self,
        trust: &TrustRootSet,
        issue: ReplicationSourceIssue834,
        effect: RevisionEffectId,
    ) -> Result<FreshRejoinProbe924, DurabilityError> {
        let (policy, voters) = self.replication.rejoin_voters924().ok_or_else(invalid)?;
        if self.poisoned
            || self.requires_recovery()
            || !self.replication.verified_source_issue834(trust, &issue)
            || self.replication.original_birth_proof922(&issue).is_none()
            || issue.membership_epoch
                != self
                    .replication
                    .current_membership()
                    .ok_or_else(invalid)?
                    .epoch
            || !voters.contains(&issue.origin)
            || self.revision_effects.get(&effect).is_none_or(|record| {
                self.local_carrier_digest924(effect, record.source_revision, record.target_revision)
                    .is_err()
            })
            || policy.trust_epoch == 0
        {
            return Err(invalid());
        }
        let mut nonce = [0u8; 32];
        getrandom::fill(&mut nonce).map_err(|_| invalid())?;
        if nonce == [0; 32] {
            return Err(invalid());
        }
        Ok(FreshRejoinProbe924 {
            source: issue,
            effect,
            nonce,
        })
    }

    /// Read the receiver's OWN original journal and exact local inverse; no
    /// incoming signed ACK or callback can materialize missing Carrier bytes.
    /// The caller signs the returned domain-separated bytes using its peer key.
    /// The caller must cold-open its store before asserting post-crash readback.
    pub fn receiver_fresh_rejoin_message924(
        &self,
        trust: &TrustRootSet,
        probe: &FreshRejoinProbe924,
        installer: ReplicaId,
        signer: KeyId,
    ) -> Result<(Sha256Digest, Vec<u8>), DurabilityError> {
        let (policy, voters) = self.replication.rejoin_voters924().ok_or_else(invalid)?;
        let ack = self
            .replication
            .receiver_historical_ack_payload923(&probe.source, installer, probe.effect)
            .ok_or_else(invalid)?;
        if self.poisoned
            || self.requires_recovery()
            || probe.nonce == [0; 32]
            || trust.epoch() != policy.trust_epoch
            || !self
                .replication
                .verified_source_issue834(trust, &probe.source)
            || probe.source.membership_epoch
                != self
                    .replication
                    .current_membership()
                    .ok_or_else(invalid)?
                    .epoch
            || installer == probe.source.origin
            || installer != ack.installer
            || !voters.contains(&installer)
            || policy.peer_keys.get(&installer) != Some(&signer)
            || !self
                .replication
                .rejoin_installed_source924(&ack.source, installer, trust)
        {
            return Err(invalid());
        }
        let carrier_digest =
            self.local_carrier_digest924(ack.effect, ack.source_revision, ack.target_revision)?;
        Ok((
            carrier_digest,
            message(
                &policy.cluster.0,
                policy.trust_epoch,
                &ack,
                &probe.nonce,
                installer,
                signer,
                carrier_digest,
            ),
        ))
    }

    /// Demand a fresh, signer-distinct quorum from independent peers. The
    /// original source-side ACK must still exist; source-journal rollback to a
    /// state before its acknowledgement is refused instead of resurrected.
    /// This checks *online quorum*, not independently pinned monotone storage.
    pub fn verify_fresh_rejoin_quorum924(
        &self,
        trust: &TrustRootSet,
        probe: &FreshRejoinProbe924,
        readbacks: &[SignedFreshRejoinReadback924],
    ) -> Result<VerifiedFreshRejoinQuorum924, DurabilityError> {
        let (policy, members) = self.replication.rejoin_voters924().ok_or_else(invalid)?;
        if self.poisoned
            || self.requires_recovery()
            || probe.nonce == [0; 32]
            || trust.epoch() != policy.trust_epoch
            || !self
                .replication
                .verified_source_issue834(trust, &probe.source)
            || probe.source.membership_epoch
                != self
                    .replication
                    .current_membership()
                    .ok_or_else(invalid)?
                    .epoch
            || self
                .replication
                .original_birth_proof922(&probe.source)
                .is_none()
            || !members.contains(&probe.source.origin)
        {
            return Err(invalid());
        }
        let expected_carrier = self.local_carrier_digest924(
            probe.effect,
            readbacks.first().ok_or_else(invalid)?.ack.source_revision,
            readbacks.first().ok_or_else(invalid)?.ack.target_revision,
        )?;
        let mut distinct = BTreeSet::new();
        for readback in readbacks {
            let ack = &readback.ack;
            if ack.source != probe.source
                || ack.effect != probe.effect
                || readback.carrier_digest != expected_carrier
                || !self.replication.source_historical_ack923(ack)
                || readback.nonce != probe.nonce
                || readback.installer != ack.installer
                || readback.installer == probe.source.origin
                || !members.contains(&readback.installer)
                || !distinct.insert(readback.installer)
                || policy.peer_keys.get(&readback.installer) != Some(&readback.signer)
            {
                return Err(invalid());
            }
            let signed_message = message(
                &policy.cluster.0,
                policy.trust_epoch,
                ack,
                &readback.nonce,
                readback.installer,
                readback.signer,
                readback.carrier_digest,
            );
            trust
                .verify_message(readback.signer, &signed_message, &readback.signature)
                .map_err(|_| invalid())?;
        }
        // Two independently chosen remote quorums must intersect even if the
        // origin rolls back. The remote universe has n-1 members; requiring
        // ceil(n/2) remote voters gives 2k > n-1 without counting the origin.
        if members.len() < 2 || distinct.len() < (members.len() + 1) / 2 {
            return Err(invalid());
        }
        Ok(VerifiedFreshRejoinQuorum924 {
            source: probe.source,
            effect: probe.effect,
            challenge_digest: probe.challenge_digest(),
            voters: distinct,
        })
    }
}

impl SignedFreshRejoinReadback924 {
    #[must_use]
    pub fn from_signed_message(
        probe: &FreshRejoinProbe924,
        ack: ReplicationHistoricalOwnerAck923,
        carrier_digest: Sha256Digest,
        installer: ReplicaId,
        signer: KeyId,
        signature: [u8; 64],
    ) -> Self {
        Self {
            ack,
            installer,
            carrier_digest,
            nonce: probe.nonce,
            signer,
            signature,
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn cont924_remote_only_quorum_intersection_all_membership_sizes() {
        for n in 2..256usize {
            let k = (n + 1) / 2;
            assert!(k <= n - 1);
            assert!(2 * k > n - 1, "two remote quorums must intersect");
            if k > 1 {
                assert!(2 * (k - 1) <= n - 1);
            }
        }
    }
}

const PINNED_DOMAIN925: &[u8] = b"CFMD/REMOTE-PINNED-FLOOR/925/V1\0";

/// A signed fresh readback PLUS an independent peer-side journal floor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedPinnedRejoinReadback925 {
    pub readback: SignedFreshRejoinReadback924,
    pub floor_signature: [u8; 64],
}

/// A read-only quorum with independent receiver-journal floor attestations.
/// It is NOT a WAL-retirement permit or physical off-host fsync proof.
#[derive(Debug, PartialEq, Eq)]
pub struct VerifiedPinnedRejoinQuorum925 {
    online: VerifiedFreshRejoinQuorum924,
}

impl VerifiedPinnedRejoinQuorum925 {
    pub fn voters(&self) -> &BTreeSet<ReplicaId> {
        self.online.voters()
    }
    pub const fn permits_source_wal_retirement(&self) -> bool {
        false
    }
}

fn pinned_message925(readback_bytes: &[u8]) -> Vec<u8> {
    let mut out = PINNED_DOMAIN925.to_vec();
    out.extend_from_slice(&sha256(readback_bytes).0);
    out
}

impl DurableRevisionStore {
    /// Persist a strictly monotone floor into the receiver's OWN original
    /// replication journal. A peer cannot rewind the generation and get a
    /// new signed pinned attestation from this unchanged durable store.
    pub fn durably_pin_remote_source_floor925(
        &mut self,
        trust: &TrustRootSet,
        issue: ReplicationSourceIssue834,
        installer: ReplicaId,
        effect: RevisionEffectId,
    ) -> Result<(), DurabilityError> {
        let (policy, voters) = self.replication.rejoin_voters924().ok_or_else(invalid)?;
        let (source, target) = self
            .replication
            .historical_owner_replacement922(&issue, installer, effect)
            .ok_or_else(invalid)?;
        if self.poisoned
            || self.requires_recovery()
            || policy.trust_epoch != trust.epoch()
            || !self.replication.verified_source_issue834(trust, &issue)
            || self
                .replication
                .current_membership()
                .is_none_or(|m| m.epoch != issue.membership_epoch)
            || installer == issue.origin
            || !voters.contains(&installer)
            || !voters.contains(&issue.origin)
            || !self
                .replication
                .rejoin_installed_source924(&issue, installer, trust)
        {
            return Err(invalid());
        }
        let carrier_digest = self.local_carrier_digest924(effect, source, target)?;
        self.with_durable_replication_mutation(|journal| {
            journal.record_remote_source_floor925(issue, installer, effect, carrier_digest)
        })
    }

    /// Called on a COLD-OPEN receiver. Signs the returned bytes using the
    /// peer key ONLY after the original journal floor has been durably pinned.
    pub fn receiver_pinned_rejoin_message925(
        &self,
        trust: &TrustRootSet,
        probe: &FreshRejoinProbe924,
        installer: ReplicaId,
        signer: KeyId,
    ) -> Result<(Sha256Digest, Vec<u8>, Vec<u8>), DurabilityError> {
        let (carrier, original) =
            self.receiver_fresh_rejoin_message924(trust, probe, installer, signer)?;
        if !self.replication.exact_remote_source_floor925(
            probe.source,
            installer,
            probe.effect,
            carrier,
        ) {
            return Err(invalid());
        }
        Ok((carrier, original.clone(), pinned_message925(&original)))
    }

    /// Both proofs must be signed with the same source-authorized peer key
    /// and challenge. Remote quorum intersection then applies to floors too.
    pub fn verify_pinned_rejoin_quorum925(
        &self,
        trust: &TrustRootSet,
        probe: &FreshRejoinProbe924,
        signed: &[SignedPinnedRejoinReadback925],
    ) -> Result<VerifiedPinnedRejoinQuorum925, DurabilityError> {
        let readbacks: Vec<_> = signed.iter().map(|x| x.readback.clone()).collect();
        let online = self.verify_fresh_rejoin_quorum924(trust, probe, &readbacks)?;
        let (policy, _) = self.replication.rejoin_voters924().ok_or_else(invalid)?;
        for proof in signed {
            let r = &proof.readback;
            let data = message(
                &policy.cluster.0,
                policy.trust_epoch,
                &r.ack,
                &r.nonce,
                r.installer,
                r.signer,
                r.carrier_digest,
            );
            trust
                .verify_message(r.signer, &pinned_message925(&data), &proof.floor_signature)
                .map_err(|_| invalid())?;
        }
        Ok(VerifiedPinnedRejoinQuorum925 { online })
    }
}
