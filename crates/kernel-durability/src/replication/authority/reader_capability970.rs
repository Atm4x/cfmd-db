//! Signed source-qualified reader capabilities tracked by the original authority.
//! Closing one registered reader does not close historical Physical/inverse pins.
use super::ReplicationAuthorityJournal;
use crate::replication::{
    ReplicaId, ReplicationBranchId, ReplicationPeerEvidence, ReplicationReaderCapability970,
    ReplicationReaderRelease970, ReplicationSourceIssue834,
};
use crate::runtime::DurabilityError;
use kernel_auth::Sha256Digest;

pub(super) fn capability_key970(
    value: &ReplicationReaderCapability970,
) -> (
    u64,
    ReplicaId,
    ReplicationBranchId,
    u64,
    ReplicaId,
    Sha256Digest,
) {
    (
        value.source.membership_epoch,
        value.source.origin,
        value.source.branch,
        value.source.source_generation,
        value.reader,
        value.capability_id,
    )
}

impl ReplicationAuthorityJournal {
    pub(super) fn validate_reader_admission970(
        &self,
        value: &ReplicationReaderCapability970,
    ) -> Result<(), DurabilityError> {
        let key = capability_key970(value);
        let source_key = (key.0, key.1, key.2, key.3);
        if value.reader.raw() == 0
            || value.capability_id.0 == [0; 32]
            || self.native_source_births859.get(&source_key) != Some(&value.birth_commitment)
            || self.source_issues.get(&source_key).is_none_or(|signed| {
                signed.evidence != ReplicationPeerEvidence::SourceIssue(value.source)
            })
            || !self.source_retirement_prepared968(&value.source)
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "reader capability has no prepared original native source",
            });
        }
        let Some((roster, current)) = self.source_owner_roster969(&value.source) else {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "reader capability has no owner roster",
            });
        };
        if !current || !roster.observed_actors.contains(&value.reader) {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "reader capability actor unregistered or roster stale",
            });
        }
        Ok(())
    }

    pub(super) fn validate_reader_release970(
        &self,
        value: &ReplicationReaderRelease970,
    ) -> Result<(), DurabilityError> {
        let key = capability_key970(&value.admission);
        let Some(signed) = self.reader_admissions970.get(&key) else {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "reader release missing signed admission",
            });
        };
        if signed.evidence != ReplicationPeerEvidence::ReaderCapability970(value.admission)
            || value.handoff_digest.0 == [0; 32]
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "reader release mismatched admission or missing handoff",
            });
        }
        Ok(())
    }

    /// Admission at the physical source read boundary. The exact signed grant
    /// must already exist in the single durable authority, not merely be
    /// presented by an untrusted caller. A relinquished or stale grant cannot
    /// authorize a new byte stream.
    pub(crate) fn authenticate_source_read971(
        &self,
        issue: &ReplicationSourceIssue834,
        signed: &crate::replication::SignedReplicationPeerEvidence,
    ) -> Result<(), DurabilityError> {
        let ReplicationPeerEvidence::ReaderCapability970(grant) = signed.evidence else {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "source export requires signed reader capability",
            });
        };
        if grant.source != *issue
            || self.reader_capability970(&grant) != Some(false)
            || self.reader_admissions970.get(&capability_key970(&grant)) != Some(signed)
            || self.peer_auth_policy.as_ref().is_none_or(|policy| {
                policy.trust_epoch != signed.trust_epoch
                    || policy.peer_keys.get(&grant.reader) != Some(&signed.signer)
            })
            || self
                .source_owner_roster969(issue)
                .is_none_or(|(roster, fresh)| {
                    !fresh
                        || roster.birth_commitment != grant.birth_commitment
                        || !roster.observed_actors.contains(&grant.reader)
                })
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "source export reader capability not current, recorded or unreleased",
            });
        }
        Ok(())
    }

    pub(crate) fn source_reader_drain1026(&self, issue: &ReplicationSourceIssue834) -> bool {
        let Some((roster, true)) = self.source_owner_roster969(issue) else {
            return false;
        };
        let Some(membership) = self.current_membership() else {
            return false;
        };
        if !self.source_retirement_prepared968(issue)
            || membership.epoch != issue.membership_epoch
            || !roster.observed_actors.is_subset(&membership.members)
            || roster
                .historical_epoch_members
                .values()
                .any(|members| !members.is_subset(&membership.members))
        {
            return false;
        }
        self.reader_admissions970.iter().all(|(key, signed)| {
            let ReplicationPeerEvidence::ReaderCapability970(value) = &signed.evidence else {
                return false;
            };
            if value.source != *issue {
                return true;
            }
            self.reader_releases970.get(key).is_some_and(|release| {
                matches!(&release.evidence, ReplicationPeerEvidence::ReaderRelease970(r)
                    if r.admission == *value && r.handoff_digest.0 != [0;32])
            })
        })
    }

    pub(crate) fn reader_capability970(
        &self,
        value: &ReplicationReaderCapability970,
    ) -> Option<bool> {
        let key = capability_key970(value);
        let signed = self.reader_admissions970.get(&key)?;
        if signed.evidence != ReplicationPeerEvidence::ReaderCapability970(*value) {
            return None;
        }
        Some(self.reader_releases970.contains_key(&key))
    }
}
