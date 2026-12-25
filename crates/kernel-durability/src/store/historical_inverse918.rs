use std::collections::{BTreeMap, BTreeSet};

use kernel_auth::{Sha256Digest, TrustRootSet};
use kernel_change::RevisionEffectId;
use kernel_semantics::CarrierInverseRequirement640;
use kernel_types::RevisionId;

use super::{DurableRevisionStore, SourceIssuedCheckpointLineage457};
use crate::domain::DurableRevisionChange;
use crate::replication::{
    ReplicaId, ReplicationHistoricalOwnerAck923, ReplicationInstalledSource835,
    ReplicationPeerEvidence, ReplicationSourceIssue834, SignedReplicationPeerEvidence,
};
use crate::runtime::DurabilityError;

/// Exact occurrence-level inverse requirements, retained by both the original
/// signed source and an independently cold-opened, signed native receiver.
/// These are immutable original Carriers; no inverse mutation is synthesized.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoricalCarrierReplacement918 {
    pub effect: RevisionEffectId,
    pub source_revision: RevisionId,
    pub target_revision: RevisionId,
    pub inverse: Vec<CarrierInverseRequirement640>,
}

/// Source-to-receiver history matching. A matching migration complement is
/// still NOT evidence of historical recoverability when its payload was released.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OriginalHistoricalInverseReplacement918 {
    /// Private original-publisher native-birth proof. Prevents peer-created
    /// signed-issue assertions from constructing a historical transfer witness.
    original_birth_proof922: Sha256Digest,
    pub installed: ReplicationInstalledSource835,
    pub historical_generations: BTreeMap<RevisionEffectId, u64>,
    pub original_carrier_inverse: BTreeMap<RevisionEffectId, HistoricalCarrierReplacement918>,
    pub retained_migration_complements: BTreeSet<usize>,
    pub released_or_external_complements: BTreeSet<usize>,
    /// Only exact source and receiver native/readback material was compared.
    /// This never certifies an independent monotone rejoin fence or WAL unlink.
    pub all_material_relocatable: bool,
}

impl OriginalHistoricalInverseReplacement918 {
    #[must_use]
    pub const fn permits_source_wal_retirement(&self) -> bool {
        false
    }
}

impl DurableRevisionStore {
    /// Compare the original signed history with an independently installed and
    /// signed receiver after post-fsync cold-open. Both stores keep their
    /// original locks; the caller must hold the pinned original Plan issuer.
    /// This is a *mapping*, never an independently writable replacement journal.
    pub fn original_historical_inverse_replacement918(
        &mut self,
        issuer: &dyn SourceIssuedCheckpointLineage457,
        trust: &TrustRootSet,
        issue: &ReplicationSourceIssue834,
        receiver: &mut DurableRevisionStore,
        installer: ReplicaId,
        retention_floor: RevisionId,
    ) -> Result<Option<OriginalHistoricalInverseReplacement918>, DurabilityError> {
        let Some(qualified) =
            self.original_source_owner_closure_signed_native917(issuer, trust, issue)?
        else {
            return Ok(None);
        };
        if qualified
            .qualified_identity917
            .is_none_or(|identity| identity.source_issue != *issue)
            || self.generation != issue.source_generation
            || self.poisoned
            || self.requires_recovery()
            || receiver.poisoned
            || receiver.requires_recovery()
        {
            return Ok(None);
        }
        let Some(installed) = receiver.replication_received_installed_source836(
            trust,
            issue,
            installer,
            retention_floor,
        )?
        else {
            return Ok(None);
        };
        if installed.source != *issue
            || !receiver.replication_verified_installed_source835(trust, &installed)
            || self.historical_epoch_anchors != receiver.historical_epoch_anchors
            || self.portable_historical_epochs != receiver.portable_historical_epochs
            || self.migration_complements != receiver.migration_complements
            || self.revision_effects != receiver.revision_effects
        {
            return Ok(None);
        }

        let mut historical_generations = BTreeMap::new();
        let original_anchors = self.historical_epoch_anchors.clone();
        for (&effect, &anchor) in &original_anchors {
            let Some(original_record) = self.revision_effects.get(&effect) else {
                return Ok(None);
            };
            if original_record.source_revision != anchor.source_revision
                || original_record.semantic_change_event().is_none()
                || original_record.validate_identity().is_err()
            {
                return Ok(None);
            }
            let Some(source_material) = self.historical_epoch_material(effect)? else {
                return Ok(None);
            };
            let Some(receiver_material) = receiver.historical_epoch_material(effect)? else {
                return Ok(None);
            };
            if source_material != receiver_material
                || source_material.exact_physical_checkpoint721().is_none()
            {
                return Ok(None);
            }
            historical_generations.insert(effect, anchor.generation);
        }

        let mut original_carrier_inverse = BTreeMap::new();
        for (&effect, record) in &self.revision_effects {
            let DurableRevisionChange::RelationData {
                carrier_effect: Some(carrier),
                ..
            } = &record.change
            else {
                continue;
            };
            let Ok(inverse) = carrier.inverse_requirements640() else {
                return Ok(None);
            };
            if inverse.is_empty()
                || carrier.source_revision() != record.source_revision
                || carrier.target_revision() != record.target_revision
            {
                return Ok(None);
            }
            let relocated = HistoricalCarrierReplacement918 {
                effect,
                source_revision: record.source_revision,
                target_revision: record.target_revision,
                inverse,
            };
            original_carrier_inverse.insert(effect, relocated);
        }
        let mut retained_migration_complements = BTreeSet::new();
        let mut released_or_external_complements = BTreeSet::new();
        for (index, complement) in self.migration_complements.iter().enumerate() {
            if complement.validate().is_err() {
                return Ok(None);
            }
            if complement.local_capsule().is_some() {
                retained_migration_complements.insert(index);
            } else {
                released_or_external_complements.insert(index);
            }
        }
        if self
            .original_source_owner_closure_signed_native917(issuer, trust, issue)?
            .is_none_or(|now| now.qualified_identity917 != qualified.qualified_identity917)
            || receiver.replication_received_installed_source836(
                trust,
                issue,
                installer,
                retention_floor,
            )? != Some(installed)
            || !receiver.replication_verified_installed_source835(trust, &installed)
        {
            return Ok(None);
        }
        let original_birth_proof922 =
            self.replication
                .original_birth_proof922(issue)
                .ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "signed historical source is not born in original publisher journal",
                })?;
        Ok(Some(OriginalHistoricalInverseReplacement918 {
            original_birth_proof922,
            installed,
            historical_generations,
            original_carrier_inverse,
            retained_migration_complements,
            all_material_relocatable: released_or_external_complements.is_empty(),
            released_or_external_complements,
        }))
    }
}

impl DurableRevisionStore {
    /// Persist owner-qualified *material-transfer* edges in this receiver's
    /// original replication journal. Each edge is restricted to a real Carrier
    /// preimage matched between native source and signed receiver. No edge
    /// grants retirement or remotely durable monotonic rejoin authority.
    pub fn durably_record_historical_owner_replacements922(
        &mut self,
        trust: &TrustRootSet,
        matched: &OriginalHistoricalInverseReplacement918,
    ) -> Result<usize, DurabilityError> {
        let issue = &matched.installed.source;
        let installer = matched.installed.installer;
        let floor = matched.installed.retention_floor;
        if self.poisoned
            || self.requires_recovery()
            || !matched.all_material_relocatable
            || self.replication.source_issue_proof922(issue)
                != Some(matched.original_birth_proof922)
            || !matched.released_or_external_complements.is_empty()
            || self.replication_received_installed_source836(trust, issue, installer, floor)?
                != Some(matched.installed)
            || !self.replication_verified_installed_source835(trust, &matched.installed)
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical owner transfer lacks exact retained signed receiver material",
            });
        }
        if self.historical_epoch_anchors.len() != matched.historical_generations.len()
            || self
                .historical_epoch_anchors
                .iter()
                .any(|(effect, anchor)| {
                    matched.historical_generations.get(effect) != Some(&anchor.generation)
                })
            || self.migration_complements.len() != matched.retained_migration_complements.len()
            || self
                .migration_complements
                .iter()
                .enumerate()
                .any(|(idx, complement)| {
                    !matched.retained_migration_complements.contains(&idx)
                        || complement.local_capsule().is_none()
                        || complement.validate().is_err()
                })
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical owner transfer has unresolved generation or migration complement",
            });
        }
        let expected_effects = self
            .revision_effects
            .iter()
            .filter(|(_, record)| {
                matches!(
                    &record.change,
                    DurableRevisionChange::RelationData {
                        carrier_effect: Some(_),
                        ..
                    }
                )
            })
            .count();
        if expected_effects != matched.original_carrier_inverse.len() || expected_effects == 0 {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical Carrier owner map is not complete",
            });
        }
        for (&effect, entry) in &matched.original_carrier_inverse {
            let Some(record) = self.revision_effects.get(&effect) else {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "unknown historic Carrier owner",
                });
            };
            let DurableRevisionChange::RelationData {
                carrier_effect: Some(carrier),
                ..
            } = &record.change
            else {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "non-Carrier inverse owner",
                });
            };
            if entry.effect != effect
                || entry.source_revision != record.source_revision
                || entry.target_revision != record.target_revision
                || carrier.inverse_requirements640().ok().as_deref()
                    != Some(entry.inverse.as_slice())
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "historical Carrier preimage mismatch",
                });
            }
        }
        let edges: Vec<_> = matched.original_carrier_inverse.values().cloned().collect();
        self.with_durable_replication_mutation(|journal| {
            for entry in &edges {
                journal.record_historical_owner_replacement922(
                    issue,
                    installer,
                    entry.effect,
                    entry.source_revision,
                    entry.target_revision,
                )?;
            }
            Ok(edges.len())
        })
    }

    /// Durable evidence of material transfer, NOT proof that source WAL owners
    /// can be retired (including inverse readers, siblings and off-host rejoin).
    #[must_use]
    pub fn historical_owner_replacement922(
        &self,
        issue: &ReplicationSourceIssue834,
        installer: ReplicaId,
        effect: RevisionEffectId,
    ) -> Option<(RevisionId, RevisionId)> {
        self.replication
            .historical_owner_replacement922(issue, installer, effect)
    }
}

impl DurableRevisionStore {
    /// Verify original Carrier preimage before authenticating any source ACK.
    /// A receiver-signed material transfer remains an outstanding owner, not a WAL cut.
    #[cfg(any(test, feature = "legacy-testkit"))]
    pub fn durably_accept_source_historical_ack923(
        &mut self,
        trust: &TrustRootSet,
        signed: SignedReplicationPeerEvidence,
    ) -> Result<(), DurabilityError> {
        let ReplicationPeerEvidence::HistoricalOwnerAck923(ack) = signed.evidence else {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical ACK evidence type required",
            });
        };
        let original = self
            .revision_effects
            .get(&ack.effect)
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "historical ACK names no local Carrier",
            })?;
        crate::historical_ack1025::validate_carrier1025(&ack, original)?;
        self.with_durable_replication_mutation(|journal| {
            journal.record_verified_source_historical_ack923(trust, signed)?;
            Ok(())
        })
    }
    fn native_historical_projection1025(
        &self,
        issuer: &dyn SourceIssuedCheckpointLineage457,
        trust: &TrustRootSet,
        signed: &crate::SignedReplicationTransportFrame,
        pins: &crate::TransportLanePins1014,
    ) -> Result<crate::historical_ack1025::HistoricalAckProjection1025, DurabilityError> {
        let (_, ack) = crate::historical_ack1025::historical_peer1025(signed)?;
        if self
            .original_source_owner_closure_signed_native917(issuer, trust, &ack.source)?
            .is_none()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical ACK lacks exact original native source cut",
            });
        }
        let birth = self
            .replication
            .original_birth_proof922(&ack.source)
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "historical ACK original birth missing",
            })?;
        let pin = crate::TransportHistoricalSourcePin1025::from_native_cut(
            self.directory().ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "historical ACK requires native directory",
            })?,
            &ack.source,
            birth,
        )?;
        let record = self
            .revision_effects
            .get(&ack.effect)
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "historical ACK names no local Carrier",
            })?;
        let installed = self.replication.exact_historical_installer1025(ack).ok_or(
            DurabilityError::Protocol {
                offset: 0,
                reason: "historical ACK exact installer receipt missing",
            },
        )?;
        crate::historical_ack1025::HistoricalAckProjection1025::new(
            pin, ack, installed, record, pins,
        )
    }

    /// Admit ACK and advance the exact independent lane in a single local
    /// joint journal transaction. The original issuer remains pinned by Plan.
    pub fn durably_commit_native_historical_ack1025(
        &mut self,
        issuer: &dyn SourceIssuedCheckpointLineage457,
        trust: &TrustRootSet,
        signed: &crate::SignedReplicationTransportFrame,
        client: &crate::TcpTransportSequenceClient1014,
        receiver: &ed25519_dalek::SigningKey,
    ) -> Result<(), DurabilityError> {
        let proof = self.native_historical_projection1025(issuer, trust, signed, &client.pins)?;
        self.commit_transport_with_historical1025(trust, signed, client, receiver, Some(&proof))
    }

    /// Repair exactly one already independently committed ACK. No remote
    /// mutation; the original resource and Carrier must still validate.
    pub fn recover_native_historical_ack1025(
        &mut self,
        issuer: &dyn SourceIssuedCheckpointLineage457,
        trust: &TrustRootSet,
        signed: &crate::SignedReplicationTransportFrame,
        client: &crate::TcpTransportSequenceClient1014,
        receiver: &ed25519_dalek::SigningKey,
    ) -> Result<(), DurabilityError> {
        let proof = self.native_historical_projection1025(issuer, trust, signed, &client.pins)?;
        self.recover_retained_ordinary1017(
            trust,
            signed.frame.sequence,
            Some(signed),
            client,
            receiver,
            Some(&proof),
        )
    }

    #[must_use]
    pub fn source_historical_ack923(&self, ack: &ReplicationHistoricalOwnerAck923) -> bool {
        self.replication.source_historical_ack923(ack)
    }
    #[must_use]
    pub fn receiver_historical_ack_payload923(
        &self,
        issue: &ReplicationSourceIssue834,
        installer: ReplicaId,
        effect: RevisionEffectId,
    ) -> Option<ReplicationHistoricalOwnerAck923> {
        self.replication
            .receiver_historical_ack_payload923(issue, installer, effect)
    }
}
