//! A receiver-owned monotone root floor in its ORIGINAL authority journal.
//! It never authorizes origin WAL retirement or proves an independent host.
use super::ReplicationAuthorityJournal;
use crate::replication::codec::{KIND_REMOTE_SOURCE_FLOOR925, authentication_receipt};
use crate::replication::{
    ReplicaId, ReplicationBranchId, ReplicationPeerEvidence, ReplicationSourceIssue834,
};
use crate::runtime::DurabilityError;
use kernel_auth::Sha256Digest;
use kernel_change::RevisionEffectId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PinnedSourceFloor925 {
    pub source: ReplicationSourceIssue834,
    pub installer: ReplicaId,
    pub effect: RevisionEffectId,
    pub carrier_digest: Sha256Digest,
}

fn invalid() -> DurabilityError {
    DurabilityError::Protocol {
        offset: 0,
        reason: "receiver floor needs exact signed original transfer and strictly monotone generation",
    }
}

pub(super) fn encode_remote_source_floor925(value: &PinnedSourceFloor925) -> Vec<u8> {
    let mut b = crate::replication::codec::encode_source_issue834(&value.source);
    b.extend_from_slice(&value.installer.raw().to_le_bytes());
    b.extend_from_slice(&value.effect.0.to_le_bytes());
    b.extend_from_slice(&value.carrier_digest.0);
    b
}

pub(super) fn decode_remote_source_floor925(
    bytes: &[u8],
) -> Result<PinnedSourceFloor925, &'static str> {
    if bytes.len() != 232 {
        return Err("receiver floor payload length");
    }
    let source = crate::replication::codec::decode_source_issue834(&bytes[..176])?;
    let installer = ReplicaId::new(u64::from_le_bytes(
        bytes[176..184].try_into().map_err(|_| "floor installer")?,
    ));
    let effect = RevisionEffectId(u128::from_le_bytes(
        bytes[184..200].try_into().map_err(|_| "floor effect")?,
    ));
    let carrier_digest = Sha256Digest(bytes[200..232].try_into().map_err(|_| "floor carrier")?);
    Ok(PinnedSourceFloor925 {
        source,
        installer,
        effect,
        carrier_digest,
    })
}

impl ReplicationAuthorityJournal {
    /// An already authenticated source issue is itself a canonical admission
    /// high-water witness, even when no receiver has pinned a historical floor.
    /// It never retires historical owner records or supplies a rollback-resistant
    /// external anchor. Distinct branches remain incomparable.
    pub(crate) fn source_issue_fenced_by_authenticated_issuance967(
        &self,
        issue: &ReplicationSourceIssue834,
    ) -> bool {
        let candidate = (issue.membership_epoch, issue.source_generation);
        self.source_issues
            .iter()
            .any(|(&(epoch, origin, branch, generation), signed)| {
                if origin != issue.origin || branch != issue.branch {
                    return false;
                }
                let crate::replication::ReplicationPeerEvidence::SourceIssue(recorded) =
                    signed.evidence
                else {
                    return true;
                };
                let key = (epoch, generation);
                key > candidate || (key == candidate && recorded != *issue)
            })
    }

    /// An authenticated, receiver-persisted newer source floor dominates old
    /// signatures in the SAME origin/branch, even within one membership epoch.
    /// A replayed journal rollback is outside this single-store protection.
    pub(crate) fn source_issue_fenced_by_remote_floor966(
        &self,
        issue: &ReplicationSourceIssue834,
    ) -> bool {
        let candidate = (issue.membership_epoch, issue.source_generation);
        self.pinned_remote_source_floors925.values().any(|floor| {
            floor.source.origin == issue.origin
                && floor.source.branch == issue.branch
                && ((
                    floor.source.membership_epoch,
                    floor.source.source_generation,
                ) > candidate
                    || ((
                        floor.source.membership_epoch,
                        floor.source.source_generation,
                    ) == candidate
                        && floor.source != *issue))
        })
    }
}

impl ReplicationAuthorityJournal {
    pub(crate) fn exact_remote_source_floor925(
        &self,
        issue: ReplicationSourceIssue834,
        installer: ReplicaId,
        effect: RevisionEffectId,
        carrier_digest: Sha256Digest,
    ) -> bool {
        self.pinned_remote_source_floors925.get(&(
            issue.origin,
            issue.branch,
            installer,
            issue.membership_epoch,
            issue.source_generation,
            effect,
        )) == Some(&PinnedSourceFloor925 {
            source: issue,
            installer,
            effect,
            carrier_digest,
        }) && self
            .pinned_remote_source_floor925(issue.origin, issue.branch, installer)
            .is_some_and(|latest| latest.source == issue)
            && !self
                .source_issues
                .iter()
                .any(|(&(epoch, origin, branch, generation), _)| {
                    origin == issue.origin
                        && branch == issue.branch
                        && (epoch, generation) > (issue.membership_epoch, issue.source_generation)
                })
    }

    pub(crate) fn pinned_remote_source_floor925(
        &self,
        origin: ReplicaId,
        branch: ReplicationBranchId,
        installer: ReplicaId,
    ) -> Option<PinnedSourceFloor925> {
        // One authoritative append-only history: the newest floor gates
        // signatures, but older floors remain physical/inverse owners.
        let begin = (origin, branch, installer, 0, 0, RevisionEffectId(0));
        let end = (
            origin,
            branch,
            installer,
            u64::MAX,
            u64::MAX,
            RevisionEffectId(u128::MAX),
        );
        self.pinned_remote_source_floors925
            .range(begin..=end)
            .next_back()
            .map(|(_, floor)| *floor)
    }

    pub(crate) fn remote_floor_owners925(
        &self,
        source: crate::replication::ReplicatedSourceKey831,
    ) -> std::collections::BTreeSet<(ReplicaId, RevisionEffectId)> {
        self.pinned_remote_source_floors925
            .values()
            .filter_map(|floor| {
                let issue = floor.source;
                (issue.membership_epoch == source.membership_epoch
                    && issue.origin == source.origin
                    && issue.branch == source.branch
                    && issue.source_generation == source.source_generation)
                    .then_some((floor.installer, floor.effect))
            })
            .collect()
    }

    fn validate_remote_floor925(&self, floor: PinnedSourceFloor925) -> Result<(), DurabilityError> {
        let issue = floor.source;
        if issue.origin.raw() == 0
            || issue.source_generation == 0
            || floor.installer.raw() == 0
            || issue.origin == floor.installer
            || floor.carrier_digest.0 == [0; 32]
        {
            return Err(invalid());
        }
        let key = (
            issue.membership_epoch,
            issue.origin,
            issue.branch,
            issue.source_generation,
        );
        let signed = self.source_issues.get(&key).ok_or_else(invalid)?;
        let receipt = authentication_receipt(signed)?;
        if signed.evidence != ReplicationPeerEvidence::SourceIssue(issue)
            || self.authenticated_evidence.get(&receipt.proof_digest) != Some(&receipt)
            || self
                .historical_owner_replacement922(&issue, floor.installer, floor.effect)
                .is_none()
            || self
                .source_installations
                .get(&(key.0, key.1, key.2, key.3, floor.installer))
                .is_none_or(|install| {
                    !matches!(install.evidence,ReplicationPeerEvidence::InstalledSource(value)
                     if value.source==issue && value.installer==floor.installer)
                })
        {
            return Err(invalid());
        }
        if let Some(prior) =
            self.pinned_remote_source_floor925(issue.origin, issue.branch, floor.installer)
        {
            let old = (
                prior.source.membership_epoch,
                prior.source.source_generation,
            );
            let next = (issue.membership_epoch, issue.source_generation);
            if next < old
                || (next == old && issue != prior.source)
                || (next > old && issue.checkpoint_revision < prior.source.checkpoint_revision)
            {
                return Err(invalid());
            }
        }
        if self
            .pinned_remote_source_floors925
            .get(&(
                issue.origin,
                issue.branch,
                floor.installer,
                issue.membership_epoch,
                issue.source_generation,
                floor.effect,
            ))
            .is_some_and(|recorded| recorded != &floor)
        {
            return Err(invalid());
        }
        Ok(())
    }
    pub(crate) fn record_remote_source_floor925(
        &mut self,
        source: ReplicationSourceIssue834,
        installer: ReplicaId,
        effect: RevisionEffectId,
        carrier_digest: Sha256Digest,
    ) -> Result<(), DurabilityError> {
        let floor = PinnedSourceFloor925 {
            source,
            installer,
            effect,
            carrier_digest,
        };
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        self.validate_remote_floor925(floor)?;
        let key = (
            floor.source.origin,
            floor.source.branch,
            floor.installer,
            floor.source.membership_epoch,
            floor.source.source_generation,
            floor.effect,
        );
        if self.pinned_remote_source_floors925.get(&key) == Some(&floor) {
            return Ok(());
        }
        self.append_frame(
            KIND_REMOTE_SOURCE_FLOOR925,
            &encode_remote_source_floor925(&floor),
        )?;
        self.pinned_remote_source_floors925.insert(key, floor);
        Ok(())
    }
    pub(super) fn apply_remote_source_floor925(
        &mut self,
        floor: PinnedSourceFloor925,
    ) -> Result<(), DurabilityError> {
        self.validate_remote_floor925(floor)?;
        self.pinned_remote_source_floors925.insert(
            (
                floor.source.origin,
                floor.source.branch,
                floor.installer,
                floor.source.membership_epoch,
                floor.source.source_generation,
                floor.effect,
            ),
            floor,
        );
        Ok(())
    }
}
