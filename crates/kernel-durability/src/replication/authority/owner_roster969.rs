//! Durable known-owner census in the original replication authority.
//! This is explicitly NOT a closed-world certificate or an erasure permit.
use std::collections::{BTreeMap, BTreeSet};

use super::ReplicationAuthorityJournal;
use crate::binary_codec::{Cursor, push_len, push_u64, push_u128};
use crate::replication::{
    OriginalSourceOwnerRoster969, ReplicaId, ReplicatedSourceKey831, ReplicationPeerEvidence,
    ReplicationSourceIssue834,
};
use crate::runtime::DurabilityError;
use kernel_auth::Sha256Digest;

fn key(
    issue: &ReplicationSourceIssue834,
) -> (u64, ReplicaId, crate::replication::ReplicationBranchId, u64) {
    (
        issue.membership_epoch,
        issue.origin,
        issue.branch,
        issue.source_generation,
    )
}

pub(super) fn encode_roster969(
    roster: &OriginalSourceOwnerRoster969,
) -> Result<Vec<u8>, DurabilityError> {
    let mut bytes = crate::replication::codec::encode_source_issue834(&roster.source);
    bytes.extend_from_slice(&roster.birth_commitment.0);
    push_len(&mut bytes, roster.historical_epoch_members.len())?;
    for (epoch, members) in &roster.historical_epoch_members {
        push_u64(&mut bytes, *epoch);
        push_len(&mut bytes, members.len())?;
        for member in members {
            push_u64(&mut bytes, member.raw());
        }
    }
    push_len(&mut bytes, roster.observed_actors.len())?;
    for actor in &roster.observed_actors {
        push_u64(&mut bytes, actor.raw());
    }
    push_len(&mut bytes, roster.observed_source_namespaces.len())?;
    for source in &roster.observed_source_namespaces {
        push_u64(&mut bytes, source.membership_epoch);
        push_u64(&mut bytes, source.origin.raw());
        push_u128(&mut bytes, source.branch.raw());
        push_u64(&mut bytes, source.source_generation);
    }
    Ok(bytes)
}

pub(super) fn decode_roster969(bytes: &[u8]) -> Result<OriginalSourceOwnerRoster969, &'static str> {
    let mut c = Cursor::new(bytes);
    let source = crate::replication::codec::decode_source_issue834(c.take(176)?)?;
    let birth_commitment = Sha256Digest(c.take(32)?.try_into().map_err(|_| "roster birth digest")?);
    let mut historical_epoch_members = BTreeMap::new();
    for _ in 0..c.len()? {
        let epoch = c.u64()?;
        if epoch == 0 {
            return Err("roster zero membership epoch");
        }
        let mut members = BTreeSet::new();
        for _ in 0..c.len()? {
            let actor = ReplicaId::new(c.u64()?);
            if actor.raw() == 0 || !members.insert(actor) {
                return Err("roster zero or duplicate member");
            }
        }
        if members.is_empty() || historical_epoch_members.insert(epoch, members).is_some() {
            return Err("roster empty or duplicate epoch");
        }
    }
    let mut observed_actors = BTreeSet::new();
    for _ in 0..c.len()? {
        let actor = ReplicaId::new(c.u64()?);
        if actor.raw() == 0 || !observed_actors.insert(actor) {
            return Err("roster zero or duplicate actor");
        }
    }
    let mut observed_source_namespaces = BTreeSet::new();
    for _ in 0..c.len()? {
        let candidate = ReplicatedSourceKey831 {
            membership_epoch: c.u64()?,
            origin: ReplicaId::new(c.u64()?),
            branch: crate::replication::ReplicationBranchId::new(c.u128()?),
            source_generation: c.u64()?,
        };
        if candidate.membership_epoch == 0
            || candidate.origin.raw() == 0
            || candidate.branch.raw() == 0
            || candidate.source_generation == 0
            || !observed_actors.contains(&candidate.origin)
            || !observed_source_namespaces.insert(candidate)
        {
            return Err("roster malformed or duplicate source namespace");
        }
    }
    c.finish()?;
    if !observed_source_namespaces.contains(&ReplicatedSourceKey831 {
        origin: source.origin,
        branch: source.branch,
        membership_epoch: source.membership_epoch,
        source_generation: source.source_generation,
    }) || !observed_actors.contains(&source.origin)
        || historical_epoch_members
            .get(&source.membership_epoch)
            .is_none_or(|members| !members.contains(&source.origin))
        || historical_epoch_members
            .values()
            .any(|members| !members.is_subset(&observed_actors))
    {
        return Err("roster omits original or historical member");
    }
    Ok(OriginalSourceOwnerRoster969 {
        source,
        birth_commitment,
        historical_epoch_members,
        observed_actors,
        observed_source_namespaces,
    })
}

impl ReplicationAuthorityJournal {
    fn projected_source_roster969(
        &self,
        issue: ReplicationSourceIssue834,
    ) -> Result<OriginalSourceOwnerRoster969, DurabilityError> {
        if !self.source_retirement_prepared968(&issue) {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "owner roster requires source-qualified durable preparation",
            });
        }
        let original = key(&issue);
        let birth =
            *self
                .native_source_births859
                .get(&original)
                .ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "owner roster missing native source birth",
                })?;
        let mut historical_epoch_members: BTreeMap<u64, BTreeSet<ReplicaId>> = self
            .memberships
            .iter()
            .map(|(&epoch, group)| (epoch, group.members.clone()))
            .collect();
        for next in self.membership_vote_successors.values() {
            historical_epoch_members
                .entry(next.epoch)
                .or_default()
                .extend(next.members.iter().copied());
        }
        let mut observed_actors: BTreeSet<ReplicaId> = historical_epoch_members
            .values()
            .flat_map(|members| members.iter().copied())
            .collect();
        observed_actors.insert(issue.origin);
        if let Some(policy) = &self.peer_auth_policy {
            observed_actors.extend(policy.peer_keys.keys().copied());
        }
        observed_actors.extend(
            self.authenticated_evidence_index
                .keys()
                .map(|(_, voter, _)| *voter),
        );
        observed_actors.extend(self.membership_votes.keys().map(|(_, voter)| *voter));
        observed_actors.extend(
            self.joint_membership_acks
                .keys()
                .map(|(_, _, voter)| *voter),
        );
        observed_actors.extend(self.recovery_acks.keys().map(|(_, _, voter)| *voter));
        observed_actors.extend(
            self.checkpoint_install_acks
                .keys()
                .map(|(_, voter, _)| *voter),
        );
        observed_actors.extend(
            self.source_installations
                .keys()
                .map(|(_, _, _, _, installer)| *installer),
        );
        observed_actors.extend(
            self.historical_replacements922
                .keys()
                .map(|(_, _, _, _, installer, _)| *installer),
        );
        observed_actors.extend(
            self.source_historical_acks923
                .keys()
                .map(|(_, _, _, _, installer, _)| *installer),
        );
        observed_actors.extend(
            self.pinned_remote_source_floors925
                .keys()
                .map(|(_, _, installer, _, _, _)| *installer),
        );
        observed_actors.extend(self.effects.values().map(|effect| effect.origin));
        observed_actors.extend(self.source_issues.keys().map(|(_, origin, _, _)| *origin));
        if historical_epoch_members
            .get(&issue.membership_epoch)
            .is_none_or(|members| !members.contains(&issue.origin))
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "roster lacks source membership origin",
            });
        }
        let mut observed_source_namespaces = BTreeSet::new();
        for &(epoch, origin, branch, generation) in self.source_issues.keys() {
            observed_source_namespaces.insert(ReplicatedSourceKey831 {
                origin,
                branch,
                membership_epoch: epoch,
                source_generation: generation,
            });
        }
        for effect in self.effects.values() {
            if let Some(binding) = effect.source_binding {
                observed_source_namespaces.insert(ReplicatedSourceKey831 {
                    origin: effect.origin,
                    branch: effect.branch,
                    membership_epoch: binding.membership_epoch,
                    source_generation: binding.material.source_generation,
                });
            }
        }
        Ok(OriginalSourceOwnerRoster969 {
            source: issue,
            birth_commitment: birth,
            historical_epoch_members,
            observed_actors,
            observed_source_namespaces,
        })
    }

    fn validate_roster_progress969(
        &self,
        roster: &OriginalSourceOwnerRoster969,
    ) -> Result<(), DurabilityError> {
        if !self.source_retirement_prepared968(&roster.source)
            || self.native_source_births859.get(&key(&roster.source))
                != Some(&roster.birth_commitment)
            || self
                .source_issues
                .get(&key(&roster.source))
                .is_none_or(|signed| {
                    signed.evidence != ReplicationPeerEvidence::SourceIssue(roster.source)
                })
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "source roster contradicts original native birth",
            });
        }
        if let Some(old) = self.owner_rosters969.get(&key(&roster.source)) {
            if !old.observed_actors.is_subset(&roster.observed_actors)
                || !old
                    .observed_source_namespaces
                    .is_subset(&roster.observed_source_namespaces)
                || old.historical_epoch_members.iter().any(|(epoch, prior)| {
                    roster
                        .historical_epoch_members
                        .get(epoch)
                        .is_none_or(|next| !prior.is_subset(next))
                })
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "source roster cannot discard historical owner",
                });
            }
        }
        Ok(())
    }

    pub(crate) fn record_source_owner_roster969(
        &mut self,
        issue: ReplicationSourceIssue834,
    ) -> Result<bool, DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        let roster = self.projected_source_roster969(issue)?;
        self.validate_roster_progress969(&roster)?;
        if self.owner_rosters969.get(&key(&issue)) == Some(&roster) {
            return Ok(false);
        }
        let payload = encode_roster969(&roster)?;
        self.append_frame(
            crate::replication::codec::KIND_SOURCE_OWNER_ROSTER969,
            &payload,
        )?;
        self.owner_rosters969.insert(key(&issue), roster);
        Ok(true)
    }

    pub(super) fn apply_source_owner_roster969(
        &mut self,
        roster: OriginalSourceOwnerRoster969,
    ) -> Result<(), DurabilityError> {
        self.validate_roster_progress969(&roster)?;
        self.owner_rosters969.insert(key(&roster.source), roster);
        Ok(())
    }

    pub(crate) fn source_owner_roster969(
        &self,
        issue: &ReplicationSourceIssue834,
    ) -> Option<(OriginalSourceOwnerRoster969, bool)> {
        let saved = self.owner_rosters969.get(&key(issue))?.clone();
        if saved.source != *issue {
            return None;
        }
        let fresh = self
            .projected_source_roster969(*issue)
            .is_ok_and(|now| now == saved);
        Some((saved, fresh))
    }
}
