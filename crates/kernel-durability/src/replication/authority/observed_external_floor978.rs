use super::ReplicationAuthorityJournal;
use crate::replication::{ReplicaId, ReplicationBranchId, ReplicationSourceIssue834};
use crate::runtime::DurabilityError;
use kernel_auth::{AuthorityDigest, Sha256Digest};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ObservedExternalFloor978 {
    pub source: ReplicationSourceIssue834,
    pub signed_record_digest: AuthorityDigest,
    pub anchor_identity: Sha256Digest,
}

fn reject() -> DurabilityError {
    DurabilityError::Protocol {
        offset: 0,
        reason: "external source floor rollback or contradictory signed observation",
    }
}

pub(super) fn encode_observed978(value: ObservedExternalFloor978) -> Vec<u8> {
    let mut bytes = crate::replication::codec::encode_source_issue834(&value.source);
    bytes.extend_from_slice(&value.signed_record_digest.0);
    bytes.extend_from_slice(&value.anchor_identity.0);
    bytes
}

pub(super) fn decode_observed978(bytes: &[u8]) -> Result<ObservedExternalFloor978, &'static str> {
    if bytes.len() != 240 {
        return Err("external observed floor payload length");
    }
    Ok(ObservedExternalFloor978 {
        source: crate::replication::codec::decode_source_issue834(&bytes[..176])?,
        signed_record_digest: AuthorityDigest(
            bytes[176..208]
                .try_into()
                .map_err(|_| "external record digest")?,
        ),
        anchor_identity: Sha256Digest(
            bytes[208..240]
                .try_into()
                .map_err(|_| "external anchor identity")?,
        ),
    })
}

impl ReplicationAuthorityJournal {
    pub(crate) fn observed_external_floor978(
        &self,
        origin: ReplicaId,
        branch: ReplicationBranchId,
    ) -> Option<ObservedExternalFloor978> {
        self.observed_external_floors978
            .get(&(origin, branch))
            .copied()
    }

    fn check_observed978(&self, value: ObservedExternalFloor978) -> Result<bool, DurabilityError> {
        if self.poisoned
            || self.current_membership().is_none()
            || self.peer_auth_policy.as_ref().is_none_or(|p| {
                self.external_receiver_enrollment976
                    .is_none_or(|e| p.cluster != e.cluster)
            })
            || self
                .external_receiver_enrollment976
                .is_none_or(|p| p.anchor_identity != value.anchor_identity)
            || value.source.origin.raw() == 0
            || value.source.source_generation == 0
            || value.signed_record_digest.0 == [0; 32]
        {
            return Err(reject());
        }
        let Some(old) = self.observed_external_floor978(value.source.origin, value.source.branch)
        else {
            return Ok(true);
        };
        let previous = (old.source.membership_epoch, old.source.source_generation);
        let next = (
            value.source.membership_epoch,
            value.source.source_generation,
        );
        if next < previous
            || (next == previous && old != value)
            || (next > previous
                && value.source.checkpoint_revision < old.source.checkpoint_revision)
        {
            return Err(reject());
        }
        Ok(next > previous)
    }

    pub(crate) fn apply_observed_external_floor978(
        &mut self,
        value: ObservedExternalFloor978,
    ) -> Result<(), DurabilityError> {
        self.check_observed978(value)?;
        self.observed_external_floors978
            .insert((value.source.origin, value.source.branch), value);
        Ok(())
    }

    pub(crate) fn record_observed_external_floor978(
        &mut self,
        value: ObservedExternalFloor978,
    ) -> Result<bool, DurabilityError> {
        if !self.check_observed978(value)? {
            return Ok(false);
        }
        self.append_frame(
            crate::replication::codec::KIND_OBSERVED_EXTERNAL_FLOOR978,
            &encode_observed978(value),
        )?;
        self.observed_external_floors978
            .insert((value.source.origin, value.source.branch), value);
        Ok(true)
    }
}
