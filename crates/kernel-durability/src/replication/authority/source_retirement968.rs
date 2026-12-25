//! Native original-source retirement preparation in the ONE canonical replication journal.
//! A preparation is durable intent, NEVER an owner release or erasure permission.
use super::ReplicationAuthorityJournal;
use crate::replication::codec::{KIND_SOURCE_RETIREMENT_PREPARE968, authentication_receipt};
use crate::replication::{ReplicationPeerEvidence, ReplicationSourceIssue834};
use crate::runtime::DurabilityError;
use kernel_auth::Sha256Digest;

pub(super) fn encode_preparation968(
    issue: &ReplicationSourceIssue834,
    birth: Sha256Digest,
) -> Vec<u8> {
    let mut bytes = crate::replication::codec::encode_source_issue834(issue);
    bytes.extend_from_slice(&birth.0);
    bytes
}

pub(super) fn decode_preparation968(
    bytes: &[u8],
) -> Result<(ReplicationSourceIssue834, Sha256Digest), &'static str> {
    if bytes.len() != 208 {
        return Err("retirement preparation payload length");
    }
    let issue = crate::replication::codec::decode_source_issue834(&bytes[..176])?;
    let birth = Sha256Digest(
        bytes[176..208]
            .try_into()
            .map_err(|_| "retirement original birth digest")?,
    );
    Ok((issue, birth))
}

impl ReplicationAuthorityJournal {
    fn validate_source_retirement_preparation968(
        &self,
        issue: ReplicationSourceIssue834,
        birth: Sha256Digest,
    ) -> Result<(), DurabilityError> {
        let key = (
            issue.membership_epoch,
            issue.origin,
            issue.branch,
            issue.source_generation,
        );
        let signed = self
            .source_issues
            .get(&key)
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "source retirement prepare requires an issued native source",
            })?;
        let receipt = authentication_receipt(signed)?;
        if signed.evidence != ReplicationPeerEvidence::SourceIssue(issue)
            || receipt.proof_digest != birth
            || self.native_source_births859.get(&key) != Some(&birth)
            || self
                .retirement_preparations968
                .get(&key)
                .is_some_and(|old| *old != birth)
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "source retirement prepare disagrees with original native birth",
            });
        }
        Ok(())
    }

    pub(crate) fn source_retirement_prepared968(&self, issue: &ReplicationSourceIssue834) -> bool {
        let key = (
            issue.membership_epoch,
            issue.origin,
            issue.branch,
            issue.source_generation,
        );
        self.source_issues
            .get(&key)
            .is_some_and(|signed| signed.evidence == ReplicationPeerEvidence::SourceIssue(*issue))
            && self.retirement_preparations968.get(&key) == self.native_source_births859.get(&key)
            && self.retirement_preparations968.contains_key(&key)
    }

    pub(crate) fn record_source_retirement_preparation968(
        &mut self,
        issue: ReplicationSourceIssue834,
    ) -> Result<bool, DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        let key = (
            issue.membership_epoch,
            issue.origin,
            issue.branch,
            issue.source_generation,
        );
        let birth = *self
            .native_source_births859
            .get(&key)
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "source retirement prepare requires original native birth",
            })?;
        self.validate_source_retirement_preparation968(issue, birth)?;
        if self.source_retirement_prepared968(&issue) {
            return Ok(false);
        }
        if self.source_issue_fenced_by_authenticated_issuance967(&issue) {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "source retirement prepare is stale against newer signed issue",
            });
        }
        self.append_frame(
            KIND_SOURCE_RETIREMENT_PREPARE968,
            &encode_preparation968(&issue, birth),
        )?;
        self.retirement_preparations968.insert(key, birth);
        Ok(true)
    }

    pub(super) fn apply_source_retirement_preparation968(
        &mut self,
        issue: ReplicationSourceIssue834,
        birth: Sha256Digest,
    ) -> Result<(), DurabilityError> {
        self.validate_source_retirement_preparation968(issue, birth)?;
        let key = (
            issue.membership_epoch,
            issue.origin,
            issue.branch,
            issue.source_generation,
        );
        if self.retirement_preparations968.insert(key, birth).is_some() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "duplicate retirement preparation frame",
            });
        }
        Ok(())
    }
}
