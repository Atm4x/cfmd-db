use std::collections::{BTreeMap, BTreeSet};

use kernel_auth::TrustRootSet;
use kernel_change::RevisionEffectId;
use kernel_types::RevisionId;

use super::{DurableRevisionStore, SourceIssuedCheckpointLineage457};
use crate::replication::{
    ReplicaId, ReplicatedSourceKey831, ReplicationCausalOwnerFrontier915,
    ReplicationCompositeReader838, ReplicationRetentionPins827, ReplicationSourceIssue834,
};
use crate::runtime::DurabilityError;

/// Distinct authority namespaces cannot alias even if their effect IDs coincide.
/// A causal successor is *not* a physical/historical inverse replacement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum OriginalSourceOwner916 {
    ReplicatedEffect(RevisionEffectId),
    UnattributedReplicationEffect(RevisionEffectId),
    ReplicatedReader(ReplicationCompositeReader838),
    InstallerClaimant(ReplicaId),
    /// Matched receiver-owned historical preimage; read-only and still pinned.
    ReceivedHistoricalOwnerTransfer922(ReplicaId, RevisionEffectId),
    /// Independently signed receiver ACK, still an outstanding source owner.
    SourceHistoricalOwnerAck923(ReplicaId, RevisionEffectId),
    RemotePinnedRejoinFloor925(ReplicaId, RevisionEffectId),
    LocalTransition(RevisionEffectId),
    LocalHistoricalPreimage(RevisionEffectId),
    LocalPortableHistoricalPreimage(RevisionEffectId),
    MissingHistoricalEffect(RevisionEffectId),
    LocalMigrationComplement(usize),
    LocalCheckpoint {
        generation: u64,
        revision: RevisionId,
    },
    LocalNativePhysical {
        generation: u64,
    },
    LocalWal {
        generation: u64,
        last_lsn: u64,
    },
    LocalRetainedPortable {
        generation: u64,
    },
    LocalEarlySource {
        generation: u64,
    },
    LocalForkBirthParent,
    LocalStreamingCheckpoint,
    LocalPreparedTransactions,
    ReplicatedSourceIssue,
}

/// Exact signed first-party birth and the same pinned native Plan/Γ/Physical
/// source must independently agree on all commitments. This identity binds
/// only the active local generation; historical inverse remains a distinct pin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OriginalSourceQualifiedIdentity917 {
    /// The ENTIRE source commitment is the identity, including suffix and
    /// physical digest. Manifest root alone does not bind a mutable WAL tail.
    pub source_issue: ReplicationSourceIssue834,
}

/// One read-only projection across the *original* replication and durability
/// authorities. All local generation comparisons are provisional: no local
/// replica/branch binding is inferred from an equal integer generation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OriginalSourceOwnerClosure916 {
    pub source: ReplicatedSourceKey831,
    /// Present only after proof from original signed native-birth journal,
    /// original live issuer and descriptor-pinned immutable generation.
    pub qualified_identity917: Option<OriginalSourceQualifiedIdentity917>,
    pub replicated: ReplicationCausalOwnerFrontier915,
    /// Typed maximal causal effects plus independently pinned inverse/physical
    /// obligations. No cross-namespace edge can erase a preimage owner.
    pub maximal_owners: BTreeSet<OriginalSourceOwner916>,
    pub local_direct_effects: BTreeSet<RevisionEffectId>,
    pub local_causal_descendants: BTreeSet<RevisionEffectId>,
    pub local_maximal_effects: BTreeSet<RevisionEffectId>,
    pub local_missing_prerequisites: BTreeSet<(RevisionEffectId, RevisionEffectId)>,
    pub missing_historical_effects: BTreeSet<RevisionEffectId>,
    pub local_causal_cycle: bool,
    /// Original journal-wide unresolved membership, consensus, authentication,
    /// recovery and publication ownership; these are not source-specific.
    pub replication_unresolved_pins: ReplicationRetentionPins827,
    /// Original local history has no proof it belongs to this replica+branch;
    /// the comparison by generation cannot authorize its retirement.
    pub local_source_identity_unproven: bool,
    pub physical_replacement_unproven: bool,
    pub historical_inverse_replacement_unproven: bool,
    pub rejoin_fence_unproven: bool,
}

impl OriginalSourceOwnerClosure916 {
    /// No erasure permit is derivable from this graph alone. This predicate
    /// intentionally remains conservative even when the visible antichain is empty.
    #[must_use]
    pub fn has_unreplaced_owners(&self) -> bool {
        !self.maximal_owners.is_empty()
            || !self.local_missing_prerequisites.is_empty()
            || !self.missing_historical_effects.is_empty()
            || self.local_causal_cycle
            || self.replication_unresolved_pins.is_pinned()
            || self.local_source_identity_unproven
            || self.physical_replacement_unproven
            || self.historical_inverse_replacement_unproven
            || self.rejoin_fence_unproven
            || self.replicated.has_unreplaced_owners()
    }
}

impl DurableRevisionStore {
    /// Persist a source-qualified retirement PREPARATION in the original native
    /// replication journal. This never removes source birth, inverse or owner pins.
    /// No physical erasure is authorized until independently fenced releases exist.
    pub fn durably_prepare_original_source_retirement968(
        &mut self,
        issuer: &dyn SourceIssuedCheckpointLineage457,
        trust: &TrustRootSet,
        issue: &ReplicationSourceIssue834,
    ) -> Result<bool, DurabilityError> {
        if self
            .original_source_owner_closure_signed_native917(issuer, trust, issue)?
            .is_none()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "retirement preparation requires exact original native issuer lease",
            });
        }
        self.with_durable_replication_mutation(|journal| {
            journal.record_source_retirement_preparation968(*issue)
        })
    }

    #[must_use]
    pub fn original_source_retirement_prepared968(
        &self,
        issue: &ReplicationSourceIssue834,
    ) -> bool {
        self.replication.source_retirement_prepared968(issue)
    }

    /// Capture durable KNOWN candidates from all retained historical epochs,
    /// source installations and authenticated actor namespaces. This event
    /// never proves offline/fork completeness and cannot authorize erasure.
    pub fn durably_capture_original_source_owner_roster969(
        &mut self,
        issuer: &dyn SourceIssuedCheckpointLineage457,
        trust: &TrustRootSet,
        issue: &ReplicationSourceIssue834,
    ) -> Result<bool, DurabilityError> {
        if self
            .original_source_owner_closure_signed_native917(issuer, trust, issue)?
            .is_none()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "owner roster requires pinned original issuer lease",
            });
        }
        self.with_durable_replication_mutation(|journal| {
            journal.record_source_owner_roster969(*issue)
        })
    }

    #[must_use]
    pub fn original_source_owner_roster969(
        &self,
        issue: &ReplicationSourceIssue834,
    ) -> Option<(crate::replication::OriginalSourceOwnerRoster969, bool)> {
        self.replication.source_owner_roster969(issue)
    }

    /// Read-only status of a signed source-qualified reader lease. A released
    /// lease is not a Physical/inverse release or destructive permission.
    #[must_use]
    pub fn original_source_reader_capability970(
        &self,
        capability: &crate::replication::ReplicationReaderCapability970,
    ) -> Option<bool> {
        self.replication.reader_capability970(capability)
    }

    /// Read-side drain only. Never grants source, inverse or WAL erasure.
    pub fn source_reader_drain1026(&self, issue: &ReplicationSourceIssue834) -> bool {
        !self.poisoned && self.replication.source_reader_drain1026(issue)
    }

    /// Unifies original REIC remote causal owners with original local WAL,
    /// physical checkpoint, portable history and inverse preimages. Only exact
    /// historical anchor generations and the current manifest generation can
    /// make a local candidate; none establish cross-node source identity.
    #[must_use]
    pub fn original_source_owner_closure916(
        &self,
        source: ReplicatedSourceKey831,
    ) -> OriginalSourceOwnerClosure916 {
        use OriginalSourceOwner916 as Owner;

        let replicated = self.replication.causal_owner_frontier915(source);
        let mut owners = BTreeSet::new();
        let unattributed = self.replication.source_frontier831().unattributed;
        let replication_unresolved_pins = self.replication.retention_pins827();
        owners.extend(
            unattributed
                .iter()
                .copied()
                .map(Owner::UnattributedReplicationEffect),
        );
        owners.extend(
            replicated
                .maximal_causal_owners
                .iter()
                .copied()
                .map(Owner::ReplicatedEffect),
        );
        owners.extend(
            replicated
                .composite_readers
                .iter()
                .copied()
                .map(Owner::ReplicatedReader),
        );
        owners.extend(
            replicated
                .installer_claimants
                .iter()
                .copied()
                .map(Owner::InstallerClaimant),
        );
        owners.extend(
            self.replication
                .historical_replacement_owners922(source)
                .into_iter()
                .map(|(installer, effect)| {
                    Owner::ReceivedHistoricalOwnerTransfer922(installer, effect)
                }),
        );
        owners.extend(
            self.replication
                .source_historical_ack_owners923(source)
                .into_iter()
                .map(|(installer, effect)| Owner::SourceHistoricalOwnerAck923(installer, effect)),
        );
        owners.extend(
            self.replication
                .remote_floor_owners925(source)
                .into_iter()
                .map(|(installer, effect)| Owner::RemotePinnedRejoinFloor925(installer, effect)),
        );
        if replicated.original_source_issued {
            owners.insert(Owner::ReplicatedSourceIssue);
        }

        let active = self.generation == source.source_generation;
        let matching_anchors = self
            .historical_epoch_anchors
            .iter()
            .filter_map(|(&effect, anchor)| {
                (anchor.generation == source.source_generation).then_some(effect)
            })
            .collect::<BTreeSet<_>>();
        for effect in &matching_anchors {
            owners.insert(Owner::LocalHistoricalPreimage(*effect));
            if self.portable_historical_epochs.contains_key(effect) {
                owners.insert(Owner::LocalPortableHistoricalPreimage(*effect));
            }
        }
        // Portable epochs lacking an original generation anchor are unresolved
        // global history, not invented generation-specific source identities.
        for &effect in self.portable_historical_epochs.keys() {
            if !self.historical_epoch_anchors.contains_key(&effect) {
                owners.insert(Owner::MissingHistoricalEffect(effect));
            }
        }
        for index in 0..self.migration_complements.len() {
            owners.insert(Owner::LocalMigrationComplement(index));
        }
        if self.fork_birth_parent845.is_some() {
            owners.insert(Owner::LocalForkBirthParent);
        }
        if self.streaming_checkpoint.is_some() {
            owners.insert(Owner::LocalStreamingCheckpoint);
        }
        if !self.prepared_transactions.is_empty() {
            owners.insert(Owner::LocalPreparedTransactions);
        }
        if active {
            owners.insert(Owner::LocalCheckpoint {
                generation: self.generation,
                revision: self.checkpoint.id(),
            });
            if self.physical_checkpoint.is_some() {
                owners.insert(Owner::LocalNativePhysical {
                    generation: self.generation,
                });
            }
            if self.wal.last_lsn() != 0 {
                owners.insert(Owner::LocalWal {
                    generation: self.generation,
                    last_lsn: self.wal.last_lsn(),
                });
            }
            if self.retained_portable_checkpoint817.is_some() {
                owners.insert(Owner::LocalRetainedPortable {
                    generation: self.generation,
                });
            }
            if self.early_source687.is_some() {
                owners.insert(Owner::LocalEarlySource {
                    generation: self.generation,
                });
            }
        }
        let parents = self
            .revision_effects
            .iter()
            .map(|(&id, effect)| (id, effect.prerequisites.clone()))
            .collect::<BTreeMap<_, _>>();
        let mut direct = matching_anchors.clone();
        if active {
            // This is a conservative local generation candidate set, not a
            // claimed signed cross-replica SourceKey.
            direct.extend(self.revision_effects.keys().copied());
        }
        let missing_historical_effects = matching_anchors
            .iter()
            .filter(|id| !parents.contains_key(id))
            .copied()
            .collect::<BTreeSet<_>>();
        let present_roots = direct
            .iter()
            .filter(|id| parents.contains_key(id))
            .copied()
            .collect();
        let (descendants, maxima, missing, cyclic) =
            crate::replication::authority::project_local_effects916(&parents, present_roots);
        owners.extend(maxima.iter().copied().map(Owner::LocalTransition));
        owners.extend(
            missing_historical_effects
                .iter()
                .copied()
                .map(Owner::MissingHistoricalEffect),
        );
        OriginalSourceOwnerClosure916 {
            source,
            qualified_identity917: None,
            replicated,
            maximal_owners: owners,
            local_direct_effects: direct,
            local_causal_descendants: descendants,
            local_maximal_effects: maxima,
            local_missing_prerequisites: missing,
            missing_historical_effects,
            local_causal_cycle: cyclic,
            replication_unresolved_pins,
            local_source_identity_unproven: active || !matching_anchors.is_empty(),
            physical_replacement_unproven: true,
            historical_inverse_replacement_unproven: true,
            rejoin_fence_unproven: true,
        }
    }

    /// Source-qualified original ownership: no inference from the generation
    /// number, an imported signature or a remotely attested installation.
    /// The caller holds the original pinned issuer/Plan lock; no second store
    /// is opened. This bridge never releases physical or historical owners.
    pub fn original_source_owner_closure_signed_native917(
        &self,
        issuer: &dyn SourceIssuedCheckpointLineage457,
        trust: &TrustRootSet,
        issue: &ReplicationSourceIssue834,
    ) -> Result<Option<OriginalSourceOwnerClosure916>, DurabilityError> {
        if self.poisoned
            || self.requires_recovery()
            || self.backend.is_single_file()
            || self.backend.is_volatile()
            || self.generation != issue.source_generation
            || !self.replication_verified_source_issue834(trust, issue)
            || !self.replication_native_source_birth_issue859(issue)
        {
            return Ok(None);
        }
        let Some(native) =
            self.replication_native_source_issue834(issuer, issue.origin, issue.branch)?
        else {
            return Ok(None);
        };
        if native != *issue {
            return Ok(None);
        }
        self.verify_original_source_descriptor_lease917(issue)?;
        if self.replication_native_source_issue834(issuer, issue.origin, issue.branch)?
            != Some(*issue)
        {
            return Ok(None);
        }
        let source = ReplicatedSourceKey831 {
            origin: issue.origin,
            branch: issue.branch,
            membership_epoch: issue.membership_epoch,
            source_generation: issue.source_generation,
        };
        let mut closure = self.original_source_owner_closure916(source);
        closure.qualified_identity917 = Some(OriginalSourceQualifiedIdentity917 {
            source_issue: *issue,
        });
        closure.local_source_identity_unproven = false;
        Ok(Some(closure))
    }
}
