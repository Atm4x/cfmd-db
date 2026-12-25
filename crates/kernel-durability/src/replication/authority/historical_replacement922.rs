use kernel_auth::Sha256Digest;
use kernel_change::RevisionEffectId;
use kernel_types::RevisionId;
use std::collections::BTreeSet;

use super::ReplicationAuthorityJournal;
use crate::replication::codec::{KIND_HISTORICAL_REPLACEMENT922, authentication_receipt};
use crate::replication::{
    ReplicaId, ReplicatedSourceKey831, ReplicationBranchId, ReplicationHistoricalOwnerAck923,
    ReplicationPeerEvidence, ReplicationSourceIssue834, SignedReplicationPeerEvidence,
};
use crate::runtime::DurabilityError;

type Key = (
    u64,
    ReplicaId,
    ReplicationBranchId,
    u64,
    ReplicaId,
    RevisionEffectId,
);
type Value = (RevisionId, RevisionId, Sha256Digest);

fn invalid() -> DurabilityError {
    DurabilityError::Protocol {
        offset: 0,
        reason: "historical replacement requires exact authenticated source and installer",
    }
}

pub(super) fn replacement_digest922(
    source: &SignedReplicationPeerEvidence,
    installer: &SignedReplicationPeerEvidence,
    effect: RevisionEffectId,
    source_rev: RevisionId,
    target_rev: RevisionId,
) -> Result<Sha256Digest, DurabilityError> {
    let first = authentication_receipt(source)?.proof_digest;
    let second = authentication_receipt(installer)?.proof_digest;
    Ok(crate::historical_ack1025::transfer_digest1025(
        first, second, effect, source_rev, target_rev,
    ))
}

impl ReplicationAuthorityJournal {
    /// A native-born source remains an original physical reader until a
    /// universally fenced retirement transaction exists. A generation match
    /// is ONLY an over-conservative retention pin, never source identity proof.
    pub(crate) fn unresolved_native_birth_generations966(&self) -> BTreeSet<u64> {
        self.native_source_births859
            .keys()
            .map(|key| key.3)
            .collect()
    }

    pub(crate) fn original_birth_proof922(
        &self,
        issue: &ReplicationSourceIssue834,
    ) -> Option<Sha256Digest> {
        let key = (
            issue.membership_epoch,
            issue.origin,
            issue.branch,
            issue.source_generation,
        );
        let signed = self.source_issues.get(&key)?;
        (signed.evidence == ReplicationPeerEvidence::SourceIssue(*issue)).then_some(())?;
        let proof = authentication_receipt(signed).ok()?.proof_digest;
        (self.native_source_births859.get(&key) == Some(&proof)).then_some(proof)
    }

    pub(crate) fn exact_historical_installer1025(
        &self,
        ack: &ReplicationHistoricalOwnerAck923,
    ) -> Option<&SignedReplicationPeerEvidence> {
        let source = &ack.source;
        self.source_installations.get(&(
            source.membership_epoch,
            source.origin,
            source.branch,
            source.source_generation,
            ack.installer,
        ))
    }

    pub(crate) fn source_issue_proof922(
        &self,
        issue: &ReplicationSourceIssue834,
    ) -> Option<Sha256Digest> {
        let key = (
            issue.membership_epoch,
            issue.origin,
            issue.branch,
            issue.source_generation,
        );
        let signed = self.source_issues.get(&key)?;
        (signed.evidence == ReplicationPeerEvidence::SourceIssue(*issue)).then_some(())?;
        Some(authentication_receipt(signed).ok()?.proof_digest)
    }

    /// Recorded transfer edges remain explicit outstanding reader claims; the
    /// existence of a matching edge never silently consumes an inverse owner.
    pub(crate) fn historical_replacement_owners922(
        &self,
        source: ReplicatedSourceKey831,
    ) -> BTreeSet<(ReplicaId, RevisionEffectId)> {
        self.historical_replacements922
            .iter()
            .filter_map(|(&key, &value)| {
                if (key.0, key.1, key.2, key.3)
                    != (
                        source.membership_epoch,
                        source.origin,
                        source.branch,
                        source.source_generation,
                    )
                    || self.validate_historical_replacement922(key, value).is_err()
                {
                    return None;
                }
                Some((key.4, key.5))
            })
            .collect()
    }

    fn validate_historical_replacement922(
        &self,
        key: Key,
        value: Value,
    ) -> Result<(), DurabilityError> {
        let (epoch, origin, branch, generation, installer, _) = key;
        let (source_rev, target_rev, digest) = value;
        if epoch == 0
            || origin.raw() == 0
            || installer.raw() == 0
            || generation == 0
            || source_rev >= target_rev
            || digest.0 == [0; 32]
        {
            return Err(invalid());
        }
        let issue = self
            .source_issues
            .get(&(epoch, origin, branch, generation))
            .ok_or_else(invalid)?;
        let install = self
            .source_installations
            .get(&(epoch, origin, branch, generation, installer))
            .ok_or_else(invalid)?;
        let ReplicationPeerEvidence::SourceIssue(source) = issue.evidence else {
            return Err(invalid());
        };
        let ReplicationPeerEvidence::InstalledSource(receipt) = install.evidence else {
            return Err(invalid());
        };
        if receipt.source != source || receipt.installer != installer {
            return Err(invalid());
        }
        let issue_proof = authentication_receipt(issue)?;
        let install_proof = authentication_receipt(install)?;
        if self.authenticated_evidence.get(&issue_proof.proof_digest) != Some(&issue_proof)
            || self.authenticated_evidence.get(&install_proof.proof_digest) != Some(&install_proof)
            || replacement_digest922(issue, install, key.5, source_rev, target_rev)? != digest
        {
            return Err(invalid());
        }
        Ok(())
    }

    pub(crate) fn historical_owner_replacement922(
        &self,
        issue: &ReplicationSourceIssue834,
        installer: ReplicaId,
        effect: RevisionEffectId,
    ) -> Option<(RevisionId, RevisionId)> {
        let key = (
            issue.membership_epoch,
            issue.origin,
            issue.branch,
            issue.source_generation,
            installer,
            effect,
        );
        let value = self.historical_replacements922.get(&key).copied()?;
        self.validate_historical_replacement922(key, value).ok()?;
        let source = self.source_issues.get(&(key.0, key.1, key.2, key.3))?;
        (source.evidence == ReplicationPeerEvidence::SourceIssue(*issue))
            .then_some((value.0, value.1))
    }

    pub(crate) fn record_historical_owner_replacement922(
        &mut self,
        issue: &ReplicationSourceIssue834,
        installer: ReplicaId,
        effect: RevisionEffectId,
        source_revision: RevisionId,
        target_revision: RevisionId,
    ) -> Result<(), DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        let key = (
            issue.membership_epoch,
            issue.origin,
            issue.branch,
            issue.source_generation,
            installer,
            effect,
        );
        let signed = self
            .source_issues
            .get(&(key.0, key.1, key.2, key.3))
            .ok_or_else(invalid)?;
        if signed.evidence != ReplicationPeerEvidence::SourceIssue(*issue) {
            return Err(invalid());
        }
        let installed = self
            .source_installations
            .get(&(key.0, key.1, key.2, key.3, installer))
            .ok_or_else(invalid)?;
        let value = (
            source_revision,
            target_revision,
            replacement_digest922(signed, installed, effect, source_revision, target_revision)?,
        );
        self.validate_historical_replacement922(key, value)?;
        if let Some(prior) = self.historical_replacements922.get(&key) {
            return if *prior == value {
                Ok(())
            } else {
                Err(invalid())
            };
        }
        let mut payload = Vec::with_capacity(112);
        payload.extend_from_slice(&key.0.to_le_bytes());
        payload.extend_from_slice(&key.1.raw().to_le_bytes());
        payload.extend_from_slice(&key.2.raw().to_le_bytes());
        payload.extend_from_slice(&key.3.to_le_bytes());
        payload.extend_from_slice(&key.4.raw().to_le_bytes());
        payload.extend_from_slice(&key.5.0.to_le_bytes());
        payload.extend_from_slice(&source_revision.raw().to_le_bytes());
        payload.extend_from_slice(&target_revision.raw().to_le_bytes());
        payload.extend_from_slice(&value.2.0);
        self.append_frame(KIND_HISTORICAL_REPLACEMENT922, &payload)?;
        self.historical_replacements922.insert(key, value);
        Ok(())
    }

    pub(super) fn decode_historical_replacement922(
        payload: &[u8],
    ) -> Result<(Key, Value), &'static str> {
        if payload.len() != 112 {
            return Err("historical replacement frame length");
        }
        let u64_at =
            |i: usize| u64::from_le_bytes(payload[i..i + 8].try_into().expect("checked slice"));
        let u128_at =
            |i: usize| u128::from_le_bytes(payload[i..i + 16].try_into().expect("checked slice"));
        let key = (
            u64_at(0),
            ReplicaId::new(u64_at(8)),
            ReplicationBranchId::new(u128_at(16)),
            u64_at(32),
            ReplicaId::new(u64_at(40)),
            RevisionEffectId(u128_at(48)),
        );
        let value = (
            RevisionId::new(u64_at(64)),
            RevisionId::new(u64_at(72)),
            Sha256Digest(payload[80..112].try_into().expect("checked slice")),
        );
        Ok((key, value))
    }

    pub(super) fn apply_historical_replacement922(
        &mut self,
        key: Key,
        value: Value,
    ) -> Result<(), DurabilityError> {
        self.validate_historical_replacement922(key, value)?;
        if self.historical_replacements922.insert(key, value).is_some() {
            return Err(invalid());
        }
        Ok(())
    }
}

impl ReplicationAuthorityJournal {
    /// Exact receiver-signed ACK tied to this source's original first-party birth.
    /// Its presence is not a physical release or rollback-resistant quorum fence.
    pub(super) fn validate_historical_ack923(
        &self,
        ack: &ReplicationHistoricalOwnerAck923,
    ) -> Result<(), DurabilityError> {
        let issue = &ack.source;
        let key = (
            issue.membership_epoch,
            issue.origin,
            issue.branch,
            issue.source_generation,
        );
        if self
            .memberships
            .get(&issue.membership_epoch)
            .is_none_or(|m| {
                !m.members.contains(&ack.installer) || !m.members.contains(&issue.origin)
            })
            || self.original_birth_proof922(issue).is_none()
            || ack.source_revision >= ack.target_revision
        {
            return Err(invalid());
        }
        let signed_source = self.source_issues.get(&key).ok_or_else(invalid)?;
        let signed_install = self
            .source_installations
            .get(&(key.0, key.1, key.2, key.3, ack.installer))
            .ok_or_else(invalid)?;
        let ReplicationPeerEvidence::InstalledSource(receipt) = signed_install.evidence else {
            return Err(invalid());
        };
        if receipt.source != *issue || receipt.installer != ack.installer {
            return Err(invalid());
        }
        if replacement_digest922(
            signed_source,
            signed_install,
            ack.effect,
            ack.source_revision,
            ack.target_revision,
        )? != ack.transfer_digest
        {
            return Err(invalid());
        }
        Ok(())
    }

    pub(crate) fn receiver_historical_ack_payload923(
        &self,
        issue: &ReplicationSourceIssue834,
        installer: ReplicaId,
        effect: RevisionEffectId,
    ) -> Option<ReplicationHistoricalOwnerAck923> {
        let (source_revision, target_revision) =
            self.historical_owner_replacement922(issue, installer, effect)?;
        let key = (
            issue.membership_epoch,
            issue.origin,
            issue.branch,
            issue.source_generation,
        );
        let src = self.source_issues.get(&key)?;
        let inst = self
            .source_installations
            .get(&(key.0, key.1, key.2, key.3, installer))?;
        let transfer_digest =
            replacement_digest922(src, inst, effect, source_revision, target_revision).ok()?;
        Some(ReplicationHistoricalOwnerAck923 {
            source: *issue,
            installer,
            effect,
            source_revision,
            target_revision,
            transfer_digest,
        })
    }
    pub(crate) fn source_historical_ack_owners923(
        &self,
        source: ReplicatedSourceKey831,
    ) -> BTreeSet<(ReplicaId, RevisionEffectId)> {
        self.source_historical_acks923
            .iter()
            .filter_map(|(&key, signed)| {
                if (key.0, key.1, key.2, key.3)
                    != (
                        source.membership_epoch,
                        source.origin,
                        source.branch,
                        source.source_generation,
                    )
                {
                    return None;
                }
                let ReplicationPeerEvidence::HistoricalOwnerAck923(ack) = signed.evidence else {
                    return None;
                };
                self.source_historical_ack923(&ack)
                    .then_some((ack.installer, ack.effect))
            })
            .collect()
    }

    pub(crate) fn source_historical_ack923(&self, ack: &ReplicationHistoricalOwnerAck923) -> bool {
        let key = (
            ack.source.membership_epoch,
            ack.source.origin,
            ack.source.branch,
            ack.source.source_generation,
            ack.installer,
            ack.effect,
        );
        let Some(signed) = self.source_historical_acks923.get(&key) else {
            return false;
        };
        signed.evidence == ReplicationPeerEvidence::HistoricalOwnerAck923(*ack)
            && self.validate_historical_ack923(ack).is_ok()
            && authentication_receipt(signed).ok().is_some_and(|receipt| {
                self.authenticated_evidence.get(&receipt.proof_digest) == Some(&receipt)
            })
    }
}

impl ReplicationAuthorityJournal {
    /// Current original membership is the sole voter universe for a fresh
    /// online rejoin readback; an obsolete policy cannot authorize a voter.
    pub(crate) fn rejoin_voters924(
        &self,
    ) -> Option<(
        crate::replication::ReplicationPeerAuthPolicy,
        std::collections::BTreeSet<ReplicaId>,
    )> {
        let policy = self.peer_auth_policy.as_ref()?;
        let membership = self.current_membership()?;
        if self.poisoned || membership.epoch == 0 || policy.trust_epoch == 0 {
            return None;
        }
        if membership
            .members
            .iter()
            .any(|peer| !policy.peer_keys.contains_key(peer))
        {
            return None;
        }
        Some((policy.clone(), membership.members.clone()))
    }

    /// Receiver-side original signed installer readback; authenticated source
    /// and issuer linkage are verified, never reconstructed from a caller claim.
    pub(crate) fn rejoin_installed_source924(
        &self,
        issue: &ReplicationSourceIssue834,
        installer: ReplicaId,
        trust: &kernel_auth::TrustRootSet,
    ) -> bool {
        let key = (
            issue.membership_epoch,
            issue.origin,
            issue.branch,
            issue.source_generation,
            installer,
        );
        let Some(signed) = self.source_installations.get(&key) else {
            return false;
        };
        let ReplicationPeerEvidence::InstalledSource(installed) = signed.evidence else {
            return false;
        };
        installed.source == *issue
            && installed.installer == installer
            && self.verified_installed_source835(trust, &installed)
    }
}
