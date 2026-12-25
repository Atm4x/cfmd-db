use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use kernel_change::RevisionEffectId;
use kernel_revision::Revision;
use kernel_semantics::SemanticRegistry;
use kernel_types::RevisionId;

use crate::descriptor::{
    DurableArtifactCore, DurableMaterializationSpec, DurablePhysicalArtifactSpec,
};
use crate::domain::{
    DurableCommittedTransaction, DurableExternalFreshnessBinding, DurableMigrationComplement,
    DurableRevisionEffectRecord, DurableTransactionKey, HistoricalEpochAnchor, IdempotencyEpoch,
};
use crate::runtime::{DurabilityError, RecoveryScan};
use crate::storage_encryption::{StorageEncryption, StorageProtectionProfile};

use super::prepared_capsule::PreparedCutCapsule;
use super::prepared_lifecycle::PreparedTransactionLedger;
use super::{DurableRevisionStore, ExternalFreshnessState};

#[derive(Debug, Clone, PartialEq, Eq)]
struct ReplayTransferH0003 {
    generation: u64,
    proof: Option<crate::ReplayCutAuthorityH0001>,
    archive: Option<crate::history_frames1034::HistoryFrames1034>,
}

/// Canonical source-independent persistence bootstrap image.
///
/// This is deliberately a durability-domain object rather than a logical export.
/// Building or publishing the image does not create a new semantic revision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanonicalPersistenceImage {
    current_revision: Revision,
    semantic_registry: SemanticRegistry,
    materialization_specs: Vec<DurableMaterializationSpec>,
    semantic_compiler_policy: crate::DurableSemanticCompilerPolicy,
    physical_artifact_specs: Vec<DurablePhysicalArtifactSpec>,
    artifact_cores: Vec<DurableArtifactCore>,
    physical_realization: Option<crate::DurableFactorizedRealization>,
    physical_checkpoint: Option<crate::descriptor::DurablePhysicalCheckpointImage>,
    causal_checkpoint416: Option<crate::descriptor::DurableCausalCheckpoint416>,
    replay_transfer_h0003: Option<ReplayTransferH0003>,
    migration_complements: Vec<DurableMigrationComplement>,
    current_idempotency_epoch: IdempotencyEpoch,
    minimum_retry_epoch: IdempotencyEpoch,
    committed_transactions: crate::store::RetryTransactionsH0008,
    retired_retry_keys744: crate::store::RetiredRetryKeysH0008,
    prepared_capsule: PreparedCutCapsule,
    replication_snapshot: crate::replication::authority::ReplicationAuthoritySemanticSnapshot,
    historical_epoch_anchors: BTreeMap<RevisionEffectId, HistoricalEpochAnchor>,
    portable_historical_epochs: BTreeMap<RevisionEffectId, Vec<u8>>,
    next_revision_effect_id: u128,
    causal_coverage_root: RevisionId,
    revision_effects: crate::store::CausalEffectsH0007,
    revision_effect_frontiers: crate::store::CausalFrontiersH0007,
    external_freshness_handoff: Option<super::ExternalFreshnessHandoff>,
    persistence_protection_floor: StorageProtectionProfile,
}

/// Canonical live-fork image.
///
/// Unlike `CanonicalPersistenceImage`, this object deliberately excludes retry, prepared,
/// replication and external-freshness authority. It carries only the semantic/history closure
/// required for a second independently live database lineage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForkPersistenceImage {
    current_revision: Revision,
    semantic_registry: SemanticRegistry,
    materialization_specs: Vec<DurableMaterializationSpec>,
    semantic_compiler_policy: crate::DurableSemanticCompilerPolicy,
    physical_artifact_specs: Vec<DurablePhysicalArtifactSpec>,
    artifact_cores: Vec<DurableArtifactCore>,
    physical_realization: Option<crate::DurableFactorizedRealization>,
    exact_fork_birth_physical843: Option<crate::descriptor::DurablePhysicalCheckpointImage>,
    migration_complements: Vec<DurableMigrationComplement>,
    historical_epoch_anchors: BTreeMap<RevisionEffectId, HistoricalEpochAnchor>,
    portable_historical_epochs: BTreeMap<RevisionEffectId, Vec<u8>>,
    next_revision_effect_id: u128,
    causal_coverage_root: RevisionId,
    revision_effects: crate::store::CausalEffectsH0007,
    revision_effect_frontiers: crate::store::CausalFrontiersH0007,
    source_external_freshness_store_id: Option<[u8; 32]>,
    fork_birth_parent845: Option<crate::replication::ForkBirthParent845>,
    persistence_protection_floor: StorageProtectionProfile,
}

impl ForkPersistenceImage {
    #[must_use]
    pub const fn current_revision(&self) -> &Revision {
        &self.current_revision
    }

    /// Binds the fork-birth image to the source runtime's native Physical/B1 cut.
    /// The exact B1 bytes are handed to the original single-file publisher;
    /// they are not an independent persistence authority.
    pub fn with_exact_fork_birth_physical843(
        mut self,
        physical: &crate::descriptor::DurablePhysicalCheckpointImage,
    ) -> Result<Self, DurabilityError> {
        physical
            .validate()
            .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
        if physical.revision != self.current_revision.id()
            || physical.schema_revision != self.current_revision.semantic_context().schema.revision
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "fork birth physical source does not match source semantic revision/schema",
            });
        }
        self.exact_fork_birth_physical843 = Some(physical.clone());
        Ok(self)
    }

    #[must_use]
    pub fn authenticated_parent845(&self) -> Option<&crate::replication::ForkBirthParent845> {
        self.fork_birth_parent845.as_ref()
    }

    pub fn exact_fork_birth_physical843(
        &self,
    ) -> Option<&crate::descriptor::DurablePhysicalCheckpointImage> {
        self.exact_fork_birth_physical843.as_ref()
    }
}

impl CanonicalPersistenceImage {
    /// Carries a source-bound mandatory physical image into a new durable generation.
    pub fn with_exact_physical_checkpoint189(
        mut self,
        physical: &crate::descriptor::DurablePhysicalCheckpointImage,
    ) -> Result<Self, DurabilityError> {
        physical
            .validate()
            .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
        if physical.revision != self.current_revision.id()
            || physical.schema_revision != self.current_revision.semantic_context().schema.revision
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "portable physical checkpoint is not bound to target revision/schema",
            });
        }
        self.physical_checkpoint = Some(physical.clone());
        Ok(self)
    }

    #[must_use]
    pub const fn current_revision(&self) -> &Revision {
        &self.current_revision
    }

    #[must_use]
    pub const fn causal_coverage_root(&self) -> RevisionId {
        self.causal_coverage_root
    }

    #[must_use]
    pub fn retained_effect_count(&self) -> usize {
        self.revision_effects.len()
    }

    #[must_use]
    pub fn committed_retry_count(&self) -> usize {
        self.committed_transactions.len()
    }
}

/// An unpublished same-filesystem fork is never recoverable at its final filename.
/// The private directory is claimed with create_dir before original single-file creation.
pub(super) struct PrivateForkBirth844 {
    private_dir: PathBuf,
    private_path: PathBuf,
}

impl PrivateForkBirth844 {
    pub(super) fn new(target: &Path) -> Result<Self, DurabilityError> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let filename = target.file_name().ok_or(DurabilityError::Protocol {
            offset: 0,
            reason: "fork birth target has no filename",
        })?;
        let parent = target
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| DurabilityError::Protocol {
                offset: 0,
                reason: "fork birth staging clock is invalid",
            })?
            .as_nanos();
        for _ in 0..64 {
            let name = format!(
                ".{}.cfmd-fork-birth-{}-{nonce}-{}",
                filename.to_string_lossy(),
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed),
            );
            let private_dir = parent.join(name);
            match std::fs::create_dir(&private_dir) {
                Ok(()) => {
                    return Ok(Self {
                        private_path: private_dir.join(filename),
                        private_dir,
                    });
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(DurabilityError::Io(error)),
            }
        }
        Err(DurabilityError::Protocol {
            offset: 0,
            reason: "fork birth could not claim a unique private directory",
        })
    }

    pub(super) fn path(&self) -> &Path {
        &self.private_path
    }

    /// The source original publisher has already fsynced and been cold-verified.
    /// No-clobber hard_link is the first visibility point. A filesystem without
    /// same-filesystem hard links fails closed instead of falling back to rename.
    pub(super) fn publish(&self, target: &Path) -> Result<(), DurabilityError> {
        let parent = target
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        std::fs::File::open(&self.private_path)?.sync_all()?;
        std::fs::File::open(&self.private_dir)?.sync_all()?;
        std::fs::hard_link(&self.private_path, target)?;
        std::fs::File::open(parent)?.sync_all()?;
        std::fs::remove_file(&self.private_path)?;
        std::fs::remove_dir(&self.private_dir)?;
        std::fs::File::open(parent)?.sync_all()?;
        Ok(())
    }
}

impl Drop for PrivateForkBirth844 {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.private_dir);
    }
}

fn verify_persistence_protection_floor(
    floor: StorageProtectionProfile,
    encryption: &StorageEncryption,
) -> Result<(), DurabilityError> {
    if floor.accepts_target(encryption.protection_profile()) {
        Ok(())
    } else {
        Err(DurabilityError::Protocol {
            offset: 0,
            reason: "persistence target weakens source at-rest protection authority",
        })
    }
}

fn verify_persistence_protection(
    image: &CanonicalPersistenceImage,
    encryption: &StorageEncryption,
) -> Result<(), DurabilityError> {
    verify_persistence_protection_floor(image.persistence_protection_floor, encryption)
}

fn install_persistence_image_authority(
    staged: &mut DurableRevisionStore,
    image: &CanonicalPersistenceImage,
) -> Result<(), DurabilityError> {
    staged.semantic_compiler_policy = image.semantic_compiler_policy;
    staged
        .physical_checkpoint
        .clone_from(&image.physical_checkpoint);
    staged
        .causal_checkpoint416
        .clone_from(&image.causal_checkpoint416);
    staged.migration_complements = image.migration_complements.iter().cloned().collect();
    staged.historical_epoch_anchors = image
        .historical_epoch_anchors
        .iter()
        .map(|(id, anchor)| (*id, *anchor))
        .collect();
    let migration_base_schema = staged
        .migration_complements
        .first()
        .map_or(image.current_revision.semantic_revision().schema, |first| {
            first.source_schema
        });
    staged.migration_complement_index = super::migration_history::migration_complement_index(
        &staged.migration_complements,
        migration_base_schema,
    )?;
    staged.current_idempotency_epoch = image.current_idempotency_epoch;
    staged.minimum_retry_epoch = image.minimum_retry_epoch;
    staged
        .committed_transactions
        .clone_from(&image.committed_transactions);
    staged
        .retired_retry_keys744
        .clone_from(&image.retired_retry_keys744);
    staged.prepared_transactions =
        PreparedTransactionLedger::from_portable_seeds(&image.prepared_capsule.scan_seeds());
    image
        .replication_snapshot
        .install_without_physical_carrier(&mut staged.replication)?;
    staged.next_revision_effect_id = image.next_revision_effect_id;
    staged.causal_coverage_root = image.causal_coverage_root;
    staged.revision_effects.clone_from(&image.revision_effects);
    staged
        .revision_effect_frontiers
        .clone_from(&image.revision_effect_frontiers);
    Ok(())
}

fn verify_staged_persistence_image(
    reopened: &mut DurableRevisionStore,
    scan: &RecoveryScan,
    image: &CanonicalPersistenceImage,
) -> Result<(), DurabilityError> {
    if reopened.durable_head != image.current_revision.id()
        || reopened.checkpoint.id() != image.current_revision.id()
        || reopened.causal_coverage_root != image.causal_coverage_root
        || reopened.current_idempotency_epoch != image.current_idempotency_epoch
        || reopened.minimum_retry_epoch != image.minimum_retry_epoch
        || reopened.committed_transactions != image.committed_transactions
        || reopened.retired_retry_keys744 != image.retired_retry_keys744
        || !image.prepared_capsule.matches_recovery_scan(scan)
        || crate::replication::authority::ReplicationAuthoritySemanticSnapshot::capture(
            &reopened.replication,
        ) != image.replication_snapshot
        || !reopened
            .historical_epoch_anchors
            .iter()
            .eq(image.historical_epoch_anchors.iter())
        || reopened.revision_effects != image.revision_effects
        || reopened.revision_effect_frontiers != image.revision_effect_frontiers
        || reopened.checkpoint_factorized_realization() != image.physical_realization.as_ref()
        || reopened.physical_checkpoint != image.physical_checkpoint
        || reopened.causal_checkpoint416 != image.causal_checkpoint416
        || reopened.replay_cut_h0001
            != image
                .replay_transfer_h0003
                .as_ref()
                .and_then(|transfer| transfer.proof)
        || reopened
            .early_source687
            .as_ref()
            .map(super::portable_history::EarlySourceArchive1028::frames)
            != image
                .replay_transfer_h0003
                .as_ref()
                .and_then(|transfer| transfer.archive.as_ref())
        || scan.durable_revision() != image.current_revision.id()
    {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "staged persistence image failed exact reopen verification",
        });
    }
    for (effect_id, encoded) in &image.portable_historical_epochs {
        let expected =
            super::portable_history::PortableHistoricalEpochClosure::decode(encoded)?.material()?;
        let actual =
            reopened
                .historical_epoch_material(*effect_id)?
                .ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "staged persistence image lost retained historical authority",
                })?;
        if actual != expected {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "staged persistence image changed retained historical authority",
            });
        }
    }
    reopened.prepared_transactions =
        PreparedTransactionLedger::from_portable_seeds(&image.prepared_capsule.scan_seeds());
    Ok(())
}

fn install_fork_image_semantic_history(
    staged: &mut DurableRevisionStore,
    image: &ForkPersistenceImage,
) -> Result<(), DurabilityError> {
    staged.semantic_compiler_policy = image.semantic_compiler_policy;
    staged
        .fork_birth_parent845
        .clone_from(&image.fork_birth_parent845);
    staged.migration_complements = image.migration_complements.iter().cloned().collect();
    staged.historical_epoch_anchors = image
        .historical_epoch_anchors
        .iter()
        .map(|(id, anchor)| (*id, *anchor))
        .collect();
    let migration_base_schema = staged
        .migration_complements
        .first()
        .map_or(image.current_revision.semantic_revision().schema, |first| {
            first.source_schema
        });
    staged.migration_complement_index = super::migration_history::migration_complement_index(
        &staged.migration_complements,
        migration_base_schema,
    )?;
    staged.next_revision_effect_id = image.next_revision_effect_id;
    staged.causal_coverage_root = image.causal_coverage_root;
    staged.revision_effects.clone_from(&image.revision_effects);
    staged
        .revision_effect_frontiers
        .clone_from(&image.revision_effect_frontiers);
    Ok(())
}

fn verify_staged_fork_image(
    reopened: &mut DurableRevisionStore,
    scan: &RecoveryScan,
    image: &ForkPersistenceImage,
) -> Result<(), DurabilityError> {
    if reopened.durable_head != image.current_revision.id()
        || reopened.checkpoint.id() != image.current_revision.id()
        || reopened.causal_coverage_root != image.causal_coverage_root
        || reopened.fork_birth_parent845 != image.fork_birth_parent845
        || !reopened
            .migration_complements
            .iter()
            .eq(image.migration_complements.iter())
        || !reopened
            .historical_epoch_anchors
            .iter()
            .eq(image.historical_epoch_anchors.iter())
        || reopened.revision_effects != image.revision_effects
        || reopened.revision_effect_frontiers != image.revision_effect_frontiers
        || image
            .exact_fork_birth_physical843
            .as_ref()
            .is_some_and(|physical| reopened.physical_checkpoint.as_ref() != Some(physical))
        || reopened.current_idempotency_epoch != IdempotencyEpoch::ZERO
        || reopened.minimum_retry_epoch != IdempotencyEpoch::ZERO
        || !reopened.committed_transactions.is_empty()
        || !reopened.retired_retry_keys744.is_empty()
        || !reopened.prepared_transactions.is_empty()
        || reopened.current_replication_membership().is_some()
        || scan.durable_revision() != image.current_revision.id()
    {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "staged live fork failed semantic/history preservation or operational re-foundation verification",
        });
    }
    for (effect_id, encoded) in &image.portable_historical_epochs {
        let expected =
            super::portable_history::PortableHistoricalEpochClosure::decode(encoded)?.material()?;
        let actual =
            reopened
                .historical_epoch_material(*effect_id)?
                .ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "staged live fork lost retained historical authority",
                })?;
        if actual != expected {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "staged live fork changed retained historical authority",
            });
        }
    }
    Ok(())
}

impl DurableRevisionStore {
    /// Captures the canonical authority required to bootstrap another durable
    /// store at the *same* semantic revision.
    ///
    /// Portable durability authority is captured exactly. Retained historical
    /// epoch archives and external freshness remain explicit non-portable
    /// blockers; active streaming checkpoint work is not authority and is not
    /// carried.
    pub fn canonical_persistence_image(
        &mut self,
        current_revision: &Revision,
    ) -> Result<CanonicalPersistenceImage, DurabilityError> {
        self.require_no_carrier_history_pins_h0018()?;
        let replay_transfer_h0003 = self
            .pinned_replay_transfer_h0003(current_revision)?
            .map(|material| {
                let metadata = material.metadata();
                if !metadata.checkpoint_adoptions568.is_empty()
                    || metadata.retained_portable_checkpoint817.is_some()
                    || metadata.fork_birth_parent845.is_some()
                    || metadata.historical_generation_capsule660.is_some()
                {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "replay transfer cannot discard additional durable authority",
                    });
                }
                Ok(ReplayTransferH0003 {
                    generation: material.generation(),
                    proof: metadata.replay_cut_h0001,
                    archive: metadata.early_source687.clone(),
                })
            })
            .transpose()?;
        if replay_transfer_h0003.is_none()
            && self.backend.is_single_file()
            && self.early_source687.is_some()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "persistence transfer cannot discard retained Single-file historical archive",
            });
        }
        if current_revision.id() != self.durable_head {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "persistence image revision does not match durable head",
            });
        }
        let prepared_capsule = PreparedCutCapsule::from_prepared_transactions(
            &self.prepared_transactions,
            self.durable_head,
        );
        let replication_snapshot =
            crate::replication::authority::ReplicationAuthoritySemanticSnapshot::capture(
                &self.replication,
            );
        let external_freshness_handoff = self
            .external_freshness
            .as_ref()
            .map(ExternalFreshnessState::handoff)
            .transpose()?;
        let historical_epoch_anchors = self
            .historical_epoch_anchors
            .iter()
            .map(|(id, anchor)| (*id, *anchor))
            .collect::<BTreeMap<_, _>>();
        let mut portable_historical_epochs = BTreeMap::new();
        for effect_id in historical_epoch_anchors.keys().copied() {
            let material =
                self.historical_epoch_material(effect_id)?
                    .ok_or(DurabilityError::Protocol {
                        offset: 0,
                        reason: "retained historical epoch anchor has no materialization authority",
                    })?;
            let closure = super::portable_history::PortableHistoricalEpochClosure::from_material(
                effect_id, &material,
            );
            portable_historical_epochs.insert(effect_id, closure.encode()?);
        }

        Ok(CanonicalPersistenceImage {
            current_revision: current_revision.clone(),
            semantic_registry: self.semantic_registry.clone(),
            materialization_specs: self.materialization_specs.clone(),
            semantic_compiler_policy: self.semantic_compiler_policy,
            physical_artifact_specs: self.physical_artifact_specs.clone(),
            artifact_cores: self.artifact_cores.clone(),
            physical_realization: self
                .checkpoint_realization
                .as_ref()
                .filter(|realization| realization.revision() == current_revision.id())
                .cloned(),
            physical_checkpoint: self
                .physical_checkpoint
                .as_ref()
                .filter(|physical| {
                    physical.revision == current_revision.id()
                        && physical.schema_revision
                            == current_revision.semantic_context().schema.revision
                })
                .cloned(),
            causal_checkpoint416: self
                .causal_checkpoint416
                .clone()
                .filter(|bundle| bundle.revision == current_revision.id()),
            replay_transfer_h0003,
            migration_complements: self.migration_complements.iter().cloned().collect(),
            current_idempotency_epoch: self.current_idempotency_epoch,
            minimum_retry_epoch: self.minimum_retry_epoch,
            committed_transactions: self.committed_transactions.clone(),
            retired_retry_keys744: self.retired_retry_keys744.clone(),
            prepared_capsule,
            replication_snapshot,
            historical_epoch_anchors,
            portable_historical_epochs,
            next_revision_effect_id: self.next_revision_effect_id,
            causal_coverage_root: self.causal_coverage_root,
            revision_effects: self.revision_effects.clone(),
            revision_effect_frontiers: self.revision_effect_frontiers.clone(),
            external_freshness_handoff,
            persistence_protection_floor: self.backend.protection_profile(),
        })
    }

    /// Captures the exact semantic/history closure for a concurrently live fork.
    /// Operational authority is intentionally not captured: retry/idempotency, unresolved
    /// prepares, replication authority and external freshness belong to one live database root.
    pub fn fork_persistence_image(
        &mut self,
        current_revision: &Revision,
    ) -> Result<ForkPersistenceImage, DurabilityError> {
        self.require_no_carrier_history_pins_h0018()?;
        if self.retained_replay_origin_h0003()?.is_some() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "fork requires independent replay-proof branch transfer",
            });
        }
        if self.backend.is_single_file() && self.early_source687.is_some() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "persistence transfer cannot discard retained Single-file historical archive",
            });
        }
        if current_revision.id() != self.durable_head {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "fork image revision does not match durable head",
            });
        }
        let historical_epoch_anchors = self
            .historical_epoch_anchors
            .iter()
            .map(|(id, anchor)| (*id, *anchor))
            .collect::<BTreeMap<_, _>>();
        let mut portable_historical_epochs = BTreeMap::new();
        for effect_id in historical_epoch_anchors.keys().copied() {
            let material =
                self.historical_epoch_material(effect_id)?
                    .ok_or(DurabilityError::Protocol {
                        offset: 0,
                        reason: "retained historical epoch anchor has no materialization authority",
                    })?;
            let closure = super::portable_history::PortableHistoricalEpochClosure::from_material(
                effect_id, &material,
            );
            portable_historical_epochs.insert(effect_id, closure.encode()?);
        }
        Ok(ForkPersistenceImage {
            current_revision: current_revision.clone(),
            semantic_registry: self.semantic_registry.clone(),
            materialization_specs: self.materialization_specs.clone(),
            semantic_compiler_policy: self.semantic_compiler_policy,
            physical_artifact_specs: self.physical_artifact_specs.clone(),
            artifact_cores: self.artifact_cores.clone(),
            physical_realization: self
                .checkpoint_realization
                .as_ref()
                .filter(|realization| realization.revision() == current_revision.id())
                .cloned(),
            exact_fork_birth_physical843: None,
            migration_complements: self.migration_complements.iter().cloned().collect(),
            historical_epoch_anchors,
            portable_historical_epochs,
            next_revision_effect_id: self.next_revision_effect_id,
            causal_coverage_root: self.causal_coverage_root,
            revision_effects: self.revision_effects.clone(),
            revision_effect_frontiers: self.revision_effect_frontiers.clone(),
            source_external_freshness_store_id: self
                .external_freshness
                .as_ref()
                .map(|freshness| freshness.metadata_binding().store_id),
            persistence_protection_floor: self.backend.protection_profile(),
            fork_birth_parent845: None,
        })
    }

    /// Only an original native publisher with an admitted Ed25519 first-issue
    /// may issue authenticated fork parentage. Unauthenticated and single-file
    /// sources return None; they are never retroactively assigned an origin.
    pub fn fork_persistence_image_with_parent845(
        &mut self,
        current_revision: &Revision,
        issuer: &dyn super::SourceIssuedCheckpointLineage457,
        trust: &kernel_auth::TrustRootSet,
        origin: crate::replication::ReplicaId,
        branch: crate::replication::ReplicationBranchId,
    ) -> Result<Option<ForkPersistenceImage>, DurabilityError> {
        let Some(issue) = self.replication_native_source_issue834(issuer, origin, branch)? else {
            return Ok(None);
        };
        if issue.checkpoint_revision != current_revision.id()
            || issue.checkpoint_revision != self.durable_head
        {
            return Ok(None);
        }
        let Some((cluster, signed_source)) = self
            .replication
            .verified_signed_source_issue845(trust, &issue)
        else {
            return Ok(None);
        };
        let image = self.fork_persistence_image(current_revision)?;
        let parent = crate::replication::ForkBirthParent845 {
            cluster,
            signed_source,
            fork_revision: current_revision.id(),
            causal_coverage_root: image.causal_coverage_root,
        };
        if !parent.verify_origin(trust) {
            return Ok(None);
        }
        Ok(Some(ForkPersistenceImage {
            fork_birth_parent845: Some(parent),
            ..image
        }))
    }

    /// Verifies the child's original durable parent record against the currently
    /// opened, independently authenticated source. Never unlocks remote release.
    pub fn verify_fork_child_parent845(
        &self,
        child: &DurableRevisionStore,
        issuer: &dyn super::SourceIssuedCheckpointLineage457,
        trust: &kernel_auth::TrustRootSet,
    ) -> Result<bool, DurabilityError> {
        let Some(parent) = child.fork_birth_parent845.as_ref() else {
            return Ok(false);
        };
        let Some(issue) = parent.source() else {
            return Ok(false);
        };
        if !parent.verify_origin(trust)
            || parent.fork_revision != child.durable_head
            || parent.causal_coverage_root != child.causal_coverage_root
        {
            return Ok(false);
        }
        let source = self.replication_native_source_issue834(issuer, issue.origin, issue.branch)?;
        Ok(source == Some(issue)
            && self
                .replication
                .verified_signed_source_issue845(trust, &issue)
                .is_some_and(|(cluster, signed)| {
                    cluster == parent.cluster && signed == parent.signed_source
                }))
    }

    pub fn published_fork_parent845(&self) -> Option<&crate::replication::ForkBirthParent845> {
        self.fork_birth_parent845.as_ref()
    }

    /// Stages one independently live single-file fork. Semantic/history state is preserved,
    /// while retry, prepared and replication authority are re-founded by ordinary store bootstrap.
    /// Externally anchored sources remain fail-closed until independent target-freshness bootstrap
    /// has its own theorem; duplicating or silently dropping that trust floor is forbidden.
    pub fn stage_single_file_from_fork_image(
        path: impl AsRef<Path>,
        encryption: &StorageEncryption,
        image: &ForkPersistenceImage,
    ) -> Result<Self, DurabilityError> {
        if image.source_external_freshness_store_id.is_some() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "live fork from externally anchored source requires independent target freshness bootstrap",
            });
        }
        verify_persistence_protection_floor(image.persistence_protection_floor, encryption)?;
        let path = path.as_ref();
        let private = PrivateForkBirth844::new(path)?;
        let mut staged = Self::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
            private.path(),
            encryption,
            &image.current_revision,
            &image.materialization_specs,
            &image.physical_artifact_specs,
            &image.artifact_cores,
            &image.semantic_registry,
        )?;
        install_fork_image_semantic_history(&mut staged, image)?;
        staged
            .physical_checkpoint
            .clone_from(&image.exact_fork_birth_physical843);
        staged.rotate_single_file_checkpoint_with_portable_history(
            super::single_file_backend::SingleFileCheckpointAuthority {
                revision: &image.current_revision,
                materialization_specs: &image.materialization_specs,
                physical_artifact_specs: &image.physical_artifact_specs,
                artifact_cores: &image.artifact_cores,
                physical_realization: image.physical_realization.as_ref(),
                portable_historical_epochs: &image.portable_historical_epochs,
            },
        )?;
        drop(staged);

        let (mut verified, scan) =
            Self::open_single_file_with_encryption(private.path(), encryption)?;
        verify_staged_fork_image(&mut verified, &scan, image)?;
        drop(verified);
        private.publish(path)?;

        let (mut published, published_scan) =
            Self::open_single_file_with_encryption(path, encryption)?;
        verify_staged_fork_image(&mut published, &published_scan, image)?;
        Ok(published)
    }

    /// Creates an independently live authenticated child from the original rowless cut.
    /// The original native publisher encodes B1 and sparse/Γ; no full Revision is made.
    pub fn stage_authenticated_rowless_fork849(
        &self,
        path: impl AsRef<Path>,
        encryption: &StorageEncryption,
        head: &kernel_revision::RowlessRevisionCandidate,
        source: std::sync::Arc<dyn super::SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        causal: Option<&crate::DurableCausalCheckpoint416>,
        trust: &kernel_auth::TrustRootSet,
        origin: crate::ReplicaId,
        branch: crate::ReplicationBranchId,
    ) -> Result<Self, DurabilityError> {
        self.require_no_carrier_history_pins_h0018()?;
        let reject = || DurabilityError::Protocol {
            offset: 0,
            reason: "authenticated rowless fork requires portable first-party source authority",
        };
        if self.poisoned
            || self.streaming_checkpoint.is_some()
            || self.durable_head != head.id()
            || source.source_revision() != head.id()
            || source.semantic_context() != head.semantic_context()
            || self.external_freshness.is_some()
            || self.checkpoint_realization.is_some()
            || !self.migration_complements.is_empty()
            || !self.historical_epoch_anchors.is_empty()
            || !self.portable_historical_epochs.is_empty()
            || self.retained_portable_checkpoint817.is_some()
            || !self.prepared_transactions.is_empty()
            || !self.checkpoint_adoptions568.is_empty()
            || (self.early_source687.is_some() && self.retained_replay_origin_h0003()?.is_some())
        {
            return Err(reject());
        }
        verify_persistence_protection_floor(self.backend.protection_profile(), encryption)?;
        let issue = self
            .replication_native_source_issue834(source.as_ref(), origin, branch)?
            .ok_or_else(reject)?;
        if issue.checkpoint_revision != self.durable_head {
            return Err(reject());
        }
        let (cluster, signed_source) = self
            .replication
            .verified_signed_source_issue845(trust, &issue)
            .ok_or_else(reject)?;
        let parent = crate::ForkBirthParent845 {
            cluster,
            signed_source,
            fork_revision: head.id(),
            causal_coverage_root: self.causal_coverage_root,
        };
        if !parent.verify_origin(trust) {
            return Err(reject());
        }
        source.certify_lineage457()?;
        source.certify_physical_image457(physical)?;
        source.certify_artifact_cut458(&self.physical_artifact_specs, &self.artifact_cores)?;
        let proof = self.replay_cut_for_publication_h0001(
            head.id(),
            head.semantic_context().revision(),
            causal,
            &self.materialization_specs,
        )?;
        if let Some(proof) = &proof {
            let original = self.current_persisted_material1047()?;
            if original.replay_cut_authority_h0001() != Some(proof)
                || original.exact_physical_checkpoint721() != Some(physical)
            {
                return Err(reject());
            }
            original
                .certify_replay_cut_h0001(causal.ok_or_else(reject)?)
                .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
        }
        self.certify_replay_transfer_h0003(proof, None)?;
        if self.materialization_specs.iter().any(|spec| {
            crate::DurableCausalCheckpoint416::requires_output_image_for_query416(
                &spec.query,
                head.semantic_context(),
            )
        }) || causal.is_some()
            || self.causal_checkpoint416.is_some()
        {
            causal
                .ok_or_else(reject)?
                .certify_required_coverage416(
                    physical,
                    &self.materialization_specs,
                    head.semantic_context(),
                )
                .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
        }
        // Publish the semantic/history closure directly in a new operational root.
        // The original signed parent and replay proof are immutable; no source retry,
        // prepare, membership, or source operational WAL is installed in the child.
        use super::single_file_backend::{CompactNativeRevisionSection1074, MetadataSectionSource};
        use crate::single_file::{
            SingleFileContainer, SingleFileSectionInput, SingleFileSectionKind,
        };
        let mut metadata = super::bootstrap::native_genesis_metadata1027(
            head,
            source.as_ref(),
            physical,
            &self.semantic_registry,
            &self.materialization_specs,
            &self.physical_artifact_specs,
            &self.artifact_cores,
        )?;
        metadata.semantic_compiler_policy = self.semantic_compiler_policy;
        metadata.semantic_modules = self.semantic_registry.builtin_module_specs();
        metadata.next_revision_effect_id = self.next_revision_effect_id;
        metadata.causal_coverage_root = Some(self.causal_coverage_root);
        metadata.revision_effects.clone_from(&self.revision_effects);
        metadata
            .revision_effect_frontiers
            .clone_from(&self.revision_effect_frontiers);
        metadata.causal_checkpoint416 = causal.cloned();
        metadata.fork_birth_parent845 = Some(parent.clone());
        metadata.replay_cut_h0001 = proof;
        let generation = if let Some(proof) = &proof {
            let generation = self.generation;
            proof
                .verify_metadata(&metadata)
                .and_then(|_| {
                    proof.verify_checkpoint(
                        head.id(),
                        head.semantic_context().revision(),
                        generation,
                    )
                })
                .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
            generation
        } else {
            2
        };
        let path = path.as_ref();
        if path.exists() {
            return Err(reject());
        }
        let private = PrivateForkBirth844::new(path)?;
        let checkpoint = CompactNativeRevisionSection1074 {
            head,
            source: source.as_ref(),
            receipts: crate::checkpoint::ReceiptIndex1074::new(&metadata.revision_effects)?,
        };
        let metadata_section = MetadataSectionSource(&metadata);
        let sections = [
            SingleFileSectionInput::streaming(SingleFileSectionKind::Checkpoint, 0, &checkpoint),
            SingleFileSectionInput::streaming(
                SingleFileSectionKind::Metadata,
                0,
                &metadata_section,
            ),
        ];
        let container = SingleFileContainer::create_with_encryption_at_generation_h0003(
            private.path(),
            &sections,
            encryption,
            generation,
        )?;
        let (staged, _) = Self::recover_single_file_source_native1027(
            container,
            std::sync::Arc::clone(&source),
            false,
        )?;
        drop(staged);
        let verify = |child: &Self, scan: &RecoveryScan| {
            scan.durable_revision() == head.id()
                && scan.committed().is_empty()
                && child.durable_head == head.id()
                && child.fork_birth_parent845.as_ref() == Some(&parent)
                && child.replay_cut_h0001 == proof
                && child.early_source687.is_none()
                && child.physical_checkpoint.as_ref() == Some(physical)
                && child.causal_checkpoint416.as_ref() == causal
                && child.causal_coverage_root == self.causal_coverage_root
                && child.next_revision_effect_id == self.next_revision_effect_id
                && child.revision_effects == self.revision_effects
                && child.revision_effect_frontiers == self.revision_effect_frontiers
                && child.current_idempotency_epoch == IdempotencyEpoch::ZERO
                && child.minimum_retry_epoch == IdempotencyEpoch::ZERO
                && child.committed_transactions.is_empty()
                && child.retired_retry_keys744.is_empty()
                && child.prepared_transactions.is_empty()
                && child.current_replication_membership().is_none()
                && self
                    .verify_fork_child_parent845(child, source.as_ref(), trust)
                    .unwrap_or(false)
        };
        let (cold_staged, scan) = Self::open_single_file_source_native552(
            private.path(),
            encryption,
            std::sync::Arc::clone(&source),
        )?;
        if !verify(&cold_staged, &scan) {
            return Err(reject());
        }
        drop(cold_staged);
        private.publish(path)?;
        let (published, scan) = Self::open_single_file_source_native552(
            path,
            encryption,
            std::sync::Arc::clone(&source),
        )?;
        if !verify(&published, &scan) {
            return Err(reject());
        }
        Ok(published)
    }

    /// Stages a live fork whose target has a newly bootstrapped external-freshness root.
    /// The source anchor is never rebound or copied. The first recoverable target generation is
    /// already freshness-bound, so a crash before the first external cut is published leaves a
    /// fail-closed target rather than an ordinary downgraded database.
    pub fn stage_single_file_from_fork_image_with_external_freshness_bootstrap(
        path: impl AsRef<Path>,
        encryption: &StorageEncryption,
        image: &ForkPersistenceImage,
        target_config: super::ExternalFreshnessConfig,
        authority: Box<dyn super::ExternalFreshnessAuthority>,
    ) -> Result<(Self, RecoveryScan), DurabilityError> {
        if image
            .source_external_freshness_store_id
            .is_some_and(|source_store_id| source_store_id == target_config.store_id)
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "live fork freshness bootstrap requires a distinct target store id",
            });
        }
        verify_persistence_protection_floor(image.persistence_protection_floor, encryption)?;
        let path = path.as_ref();
        if path.exists() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "live fork freshness bootstrap target already exists",
            });
        }

        let freshness = ExternalFreshnessState::prepare_bootstrap_target(target_config, authority)?;
        let binding = freshness.metadata_binding();
        let private = PrivateForkBirth844::new(path)?;
        let mut staged = Self::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores_and_freshness_binding(
            private.path(),
            encryption,
            &image.current_revision,
            &image.materialization_specs,
            &image.physical_artifact_specs,
            &image.artifact_cores,
            &image.semantic_registry,
            Some(binding),
        )?;
        install_fork_image_semantic_history(&mut staged, image)?;
        staged
            .physical_checkpoint
            .clone_from(&image.exact_fork_birth_physical843);
        staged.rotate_single_file_checkpoint_with_portable_history_sealed_freshness(
            super::single_file_backend::SingleFileCheckpointAuthority {
                revision: &image.current_revision,
                materialization_specs: &image.materialization_specs,
                physical_artifact_specs: &image.physical_artifact_specs,
                artifact_cores: &image.artifact_cores,
                physical_realization: image.physical_realization.as_ref(),
                portable_historical_epochs: &image.portable_historical_epochs,
            },
            binding,
        )?;
        drop(staged);

        let (mut verified, scan) =
            Self::open_single_file_sealed_external_freshness_staging(private.path(), encryption)?;
        verify_staged_fork_image(&mut verified, &scan, image)?;
        drop(verified);
        private.publish(path)?;

        let (mut reopened, scan) =
            Self::open_single_file_sealed_external_freshness_staging(path, encryption)?;
        verify_staged_fork_image(&mut reopened, &scan, image)?;
        reopened.external_freshness = Some(freshness);
        let generation = reopened.generation;
        let wal_lsn = reopened.wal.last_lsn();
        let wal_digest = reopened.wal.freshness_digest();
        reopened
            .advance_external_freshness_generation_with_digest(generation, wal_lsn, wal_digest)?;
        Ok((reopened, scan))
    }

    /// Stages one ordinary single-file store from a canonical persistence
    /// image, reopens it, and verifies the authority cut before returning it.
    /// The semantic revision is unchanged; this is durability realization.
    pub fn stage_single_file_from_persistence_image(
        path: impl AsRef<Path>,
        encryption: &StorageEncryption,
        image: &CanonicalPersistenceImage,
    ) -> Result<Self, DurabilityError> {
        if image.external_freshness_handoff.is_some() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "persistence image with external freshness requires explicit trust-authority rebind",
            });
        }
        verify_persistence_protection(image, encryption)?;
        if let Some(transfer) = &image.replay_transfer_h0003 {
            return Self::stage_replay_persistence_h0003(
                path.as_ref(),
                encryption,
                image,
                transfer,
                None,
            );
        }
        if let Some(physical) = &image.physical_checkpoint {
            physical
                .validate()
                .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
            if physical.revision != image.current_revision.id()
                || physical.schema_revision
                    != image.current_revision.semantic_context().schema.revision
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "staged physical checkpoint revision/schema mismatch",
                });
            }
        }
        let path = path.as_ref();
        let mut staged = Self::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
            path,
            encryption,
            &image.current_revision,
            &image.materialization_specs,
            &image.physical_artifact_specs,
            &image.artifact_cores,
            &image.semantic_registry,
        )?;
        let max_prepared_lsn = image
            .prepared_capsule
            .scan_seeds()
            .iter()
            .map(|(lsn, _, _)| *lsn)
            .max()
            .unwrap_or(0);
        if max_prepared_lsn != 0 {
            let first_lsn = max_prepared_lsn
                .checked_add(1)
                .ok_or(DurabilityError::LsnExhausted)?;
            staged
                .wal
                .native_mut()
                .ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "portable persistence staging requires CFNA",
                })?
                .rebase_empty_region_first_lsn(first_lsn)?;
            staged
                .backend
                .single_file_container()?
                .rebase_empty_native_first_lsn(first_lsn)?;
        }
        install_persistence_image_authority(&mut staged, image)?;
        staged.rotate_single_file_checkpoint_with_semantic_base(
            super::single_file_backend::SingleFileCheckpointAuthority {
                revision: &image.current_revision,
                materialization_specs: &image.materialization_specs,
                physical_artifact_specs: &image.physical_artifact_specs,
                artifact_cores: &image.artifact_cores,
                physical_realization: image.physical_realization.as_ref(),
                portable_historical_epochs: &image.portable_historical_epochs,
            },
            &image.replication_snapshot,
        )?;
        drop(staged);

        let (mut reopened, scan) = Self::open_single_file_with_encryption(path, encryption)?;
        verify_staged_persistence_image(&mut reopened, &scan, image)?;
        Ok(reopened)
    }

    /// Exact proof-bearing restore uses one privately published generation,
    /// rather than a proof-free genesis followed by a relabelled certificate.
    fn stage_replay_persistence_h0003(
        path: &Path,
        encryption: &StorageEncryption,
        image: &CanonicalPersistenceImage,
        transfer: &ReplayTransferH0003,
        freshness: Option<ExternalFreshnessState>,
    ) -> Result<Self, DurabilityError> {
        use super::single_file_backend::{MetadataSectionSource, RevisionSectionSource};
        use crate::single_file::{
            SingleFileContainer, SingleFileSectionInput, SingleFileSectionKind,
        };
        let reject = || DurabilityError::Protocol {
            offset: 0,
            reason: "replay persistence requires an unencumbered exact checkpoint transfer",
        };
        if path.exists()
            || image.external_freshness_handoff.is_some() != freshness.is_some()
            || !image.prepared_capsule.scan_seeds().is_empty()
            || !image.historical_epoch_anchors.is_empty()
            || !image.portable_historical_epochs.is_empty()
            || !image.migration_complements.is_empty()
            || image.physical_realization.is_some()
            || image.physical_checkpoint.is_none()
            || image.causal_checkpoint416.is_none()
        {
            return Err(reject());
        }
        let empty = crate::replication::authority::ReplicationAuthorityJournal::open_single_file(
            "replay-transfer-empty",
            &[],
            &[],
        )?;
        if image.replication_snapshot
            != crate::replication::authority::ReplicationAuthoritySemanticSnapshot::capture(&empty)
        {
            return Err(reject());
        }
        let revision = image.current_revision.id();
        let mut generation = transfer.generation;
        if let Some(archive) = &transfer.archive {
            let archive =
                super::portable_history::EarlySourceArchive1028::from_persisted(archive.clone());
            generation = generation.max(
                archive
                    .last_generation_h0003()?
                    .checked_add(1)
                    .ok_or(DurabilityError::LsnExhausted)?,
            );
        }
        let binding = freshness
            .as_ref()
            .map(ExternalFreshnessState::metadata_binding);
        let metadata = crate::metadata::DurableStoreMetadata {
            external_freshness: binding,
            current_idempotency_epoch: image.current_idempotency_epoch,
            minimum_retry_epoch: image.minimum_retry_epoch,
            materializations: image.materialization_specs.clone(),
            semantic_compiler_policy: image.semantic_compiler_policy,
            physical_artifacts: image.physical_artifact_specs.clone(),
            artifact_cores: image.artifact_cores.clone(),
            migration_complements: Vec::new(),
            historical_epoch_anchors: BTreeMap::new(),
            carrier_history_pins_h0018: Default::default(),
            committed_transactions: image.committed_transactions.clone(),
            retired_retry_keys744: image.retired_retry_keys744.clone(),
            semantic_modules: image.semantic_registry.builtin_module_specs(),
            next_revision_effect_id: image.next_revision_effect_id,
            causal_coverage_root: Some(image.causal_coverage_root),
            revision_effects: image.revision_effects.clone(),
            revision_effect_frontiers: image.revision_effect_frontiers.clone(),
            checkpoint_realization: None,
            physical_checkpoint: image.physical_checkpoint.clone(),
            causal_checkpoint416: image.causal_checkpoint416.clone(),
            checkpoint_adoptions568: BTreeMap::new(),
            historical_generation_capsule660: None,
            early_source687: transfer.archive.clone(),
            retained_portable_checkpoint817: None,
            fork_birth_parent845: None,
            replay_cut_h0001: transfer.proof,
        };
        if let Some(proof) = &transfer.proof {
            proof
                .verify_metadata(&metadata)
                .and_then(|_| {
                    proof.verify_checkpoint(
                        revision,
                        image.current_revision.semantic_revision(),
                        generation,
                    )
                })
                .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
        }
        let physical = metadata.physical_checkpoint.as_ref().ok_or_else(reject)?;
        metadata
            .causal_checkpoint416
            .as_ref()
            .ok_or_else(reject)?
            .certify_required_coverage416(
                physical,
                &metadata.materializations,
                image.current_revision.semantic_context(),
            )
            .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
        let private = PrivateForkBirth844::new(path)?;
        let checkpoint_source = RevisionSectionSource(&image.current_revision);
        let metadata_source = MetadataSectionSource(&metadata);
        let sections = [
            SingleFileSectionInput::streaming(
                SingleFileSectionKind::Checkpoint,
                0,
                &checkpoint_source,
            ),
            SingleFileSectionInput::streaming(SingleFileSectionKind::Metadata, 0, &metadata_source),
        ];
        let mut container = SingleFileContainer::create_with_encryption_at_generation_h0003(
            private.path(),
            &sections,
            encryption,
            generation,
        )?;
        let frontier = metadata
            .revision_effect_frontiers
            .get(&revision)
            .ok_or_else(reject)?;
        let (wal, _) = container.open_native_journal_recovered(revision, 1, frontier, &[])?;
        drop(wal);
        drop(container);
        let open = |path: &Path| {
            if binding.is_some() {
                Self::open_single_file_sealed_external_freshness_staging(path, encryption)
            } else {
                Self::open_single_file_with_encryption(path, encryption)
            }
        };
        let verify = |reopened: &mut Self, scan: &RecoveryScan| {
            verify_staged_persistence_image(reopened, scan, image)?;
            if let Some(archive) = &reopened.early_source687 {
                archive.visit_closures1028(|closure| {
                    reopened.certify_relation_archive1046(closure, revision)
                })?;
            }
            Ok::<(), DurabilityError>(())
        };
        let (mut reopened, scan) = open(private.path())?;
        verify(&mut reopened, &scan)?;
        drop(reopened);
        private.publish(path)?;
        let (mut reopened, scan) = open(path)?;
        verify(&mut reopened, &scan)?;
        if let Some(freshness) = freshness {
            reopened.external_freshness = Some(freshness);
            let generation = reopened.generation;
            let wal_lsn = reopened.wal.last_lsn();
            let wal_digest = reopened.wal.freshness_digest();
            reopened.advance_external_freshness_generation_with_digest(
                generation, wal_lsn, wal_digest,
            )?;
        }
        Ok(reopened)
    }

    /// Re-realizes the current volatile authority as one verified single-file
    /// durable owner. An external `VolatileFence`, when present, is consumed
    /// only after the staged bytes have been reopened and verified.
    pub fn repersist_volatile_to_single_file(
        &mut self,
        current_revision: &Revision,
        path: impl AsRef<Path>,
        encryption: &StorageEncryption,
    ) -> Result<Self, DurabilityError> {
        if !self.backend.is_volatile() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "repersistence requires a volatile source authority",
            });
        }
        let image = self.canonical_persistence_image(current_revision)?;
        let Some(handoff) = image.external_freshness_handoff else {
            let target = Self::stage_single_file_from_persistence_image(path, encryption, &image)?;
            self.poisoned = true;
            return Ok(target);
        };
        if handoff.kind != super::freshness::ExternalFreshnessHandoffKind::VolatileFence {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "volatile source carries a non-fenced external freshness authority",
            });
        }

        verify_persistence_protection(&image, encryption)?;
        let path = path.as_ref();
        if path.exists() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "repersistence target already exists",
            });
        }
        let binding = self
            .external_freshness
            .as_ref()
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "volatile freshness handoff has no live authority owner",
            })?
            .metadata_binding();
        if binding.store_id != handoff.source_store_id
            || binding.previous_generation_digest != Some(handoff.source_generation_digest)
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "volatile freshness handoff does not match live lineage authority",
            });
        }

        let mut staged = Self::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores_and_freshness_binding(
            path,
            encryption,
            &image.current_revision,
            &image.materialization_specs,
            &image.physical_artifact_specs,
            &image.artifact_cores,
            &image.semantic_registry,
            Some(binding),
        )?;
        install_persistence_image_authority(&mut staged, &image)?;
        staged.rotate_single_file_checkpoint_with_semantic_base_sealed_freshness(
            super::single_file_backend::SingleFileCheckpointAuthority {
                revision: &image.current_revision,
                materialization_specs: &image.materialization_specs,
                physical_artifact_specs: &image.physical_artifact_specs,
                artifact_cores: &image.artifact_cores,
                physical_realization: image.physical_realization.as_ref(),
                portable_historical_epochs: &image.portable_historical_epochs,
            },
            binding,
            &image.replication_snapshot,
        )?;
        drop(staged);

        let (mut reopened, scan) =
            Self::open_single_file_sealed_external_freshness_staging(path, encryption)?;
        verify_staged_persistence_image(&mut reopened, &scan, &image)?;
        let freshness = self
            .external_freshness
            .take()
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "volatile freshness authority disappeared during repersistence",
            })?;
        reopened.external_freshness = Some(freshness);
        let generation = reopened.generation;
        let wal_lsn = reopened.wal.last_lsn();
        let wal_digest = reopened.wal.freshness_digest();
        if let Err(error) = reopened
            .advance_external_freshness_generation_with_digest(generation, wal_lsn, wal_digest)
        {
            let mut freshness = reopened
                .external_freshness
                .take()
                .expect("repersistence keeps freshness owner until durable-cut publication");
            let source_still_authoritative = freshness.remote_matches_current().unwrap_or(false);
            self.external_freshness = Some(freshness);
            if source_still_authoritative {
                drop(reopened);
                let _ = std::fs::remove_file(path);
            } else {
                self.poisoned = true;
            }
            return Err(error);
        }
        self.poisoned = true;
        Ok(reopened)
    }

    /// Strictly verifies a backup artifact produced from a canonical persistence image.
    ///
    /// Backups are quiescent single-file authorities: their checkpoint is the
    /// current durable head and their WAL tail must be clean. Recoverable live
    ///-database tail truncation is deliberately not accepted as a valid backup.
    pub fn verify_single_file_backup(
        path: impl AsRef<Path>,
        encryption: &StorageEncryption,
    ) -> Result<RevisionId, DurabilityError> {
        let (store, scan) = Self::open_single_file_with_encryption(path, encryption)?;
        if !matches!(scan.tail_status(), crate::runtime::TailStatus::Clean) {
            return Err(DurabilityError::Protocol {
                offset: scan.last_good_offset(),
                reason: "backup artifact has a truncated or garbage WAL tail",
            });
        }
        if store.checkpoint_revision()?.id() != store.durable_head()
            || scan.durable_revision() != store.durable_head()
            || !scan.committed().is_empty()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "backup artifact is not a quiescent canonical authority cut",
            });
        }
        Ok(store.durable_head())
    }

    /// Rejects physical-image-free backup cuts before exposing them to a direct-only runtime.
    pub fn verify_exact_physical_backup189(
        path: impl AsRef<Path>,
        encryption: &StorageEncryption,
    ) -> Result<RevisionId, DurabilityError> {
        let revision = Self::verify_single_file_backup(path.as_ref(), encryption)?;
        let (store, _) = Self::open_single_file_with_encryption(path, encryption)?;
        let physical = store
            .exact_physical_checkpoint188()
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "direct runtime backup lacks mandatory exact physical baseline",
            })?;
        physical
            .validate()
            .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
        if physical.revision != revision
            || physical.schema_revision
                != store
                    .checkpoint_revision()?
                    .semantic_context()
                    .schema
                    .revision
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "direct runtime backup physical baseline revision/schema mismatch",
            });
        }
        Ok(revision)
    }

    /// Restores a verified backup into a fresh single-file target.
    ///
    /// Restore re-materializes the same canonical authority cut instead of
    /// copying bytes. This preserves the protection floor and rejects a weaker
    /// target through the same persistence law used by Volatile -> Durable.
    pub fn restore_single_file_backup(
        backup_path: impl AsRef<Path>,
        backup_encryption: &StorageEncryption,
        target_path: impl AsRef<Path>,
        target_encryption: &StorageEncryption,
    ) -> Result<Self, DurabilityError> {
        let backup_path = backup_path.as_ref();
        let target_path = target_path.as_ref();
        if target_path.exists() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "fresh restore target already exists",
            });
        }
        let (mut backup, scan) =
            Self::open_single_file_with_encryption(backup_path, backup_encryption)?;
        if !matches!(scan.tail_status(), crate::runtime::TailStatus::Clean)
            || backup.checkpoint_revision()?.id() != backup.durable_head()
            || scan.durable_revision() != backup.durable_head()
            || !scan.committed().is_empty()
        {
            return Err(DurabilityError::Protocol {
                offset: scan.last_good_offset(),
                reason: "backup artifact is not a verified quiescent authority cut",
            });
        }
        let revision = backup.checkpoint_revision()?.clone();
        let mut image = backup.canonical_persistence_image(&revision)?;
        if let Some(physical) = backup.exact_physical_checkpoint188() {
            image = image.with_exact_physical_checkpoint189(physical)?;
        }
        Self::stage_single_file_from_persistence_image(target_path, target_encryption, &image)
    }

    pub fn stage_single_file_from_persistence_image_with_external_freshness_rebind(
        path: impl AsRef<Path>,
        encryption: &StorageEncryption,
        image: &CanonicalPersistenceImage,
        target_config: super::ExternalFreshnessConfig,
        authority: Box<dyn super::ExternalFreshnessAuthority>,
    ) -> Result<Self, DurabilityError> {
        let source = image
            .external_freshness_handoff
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "persistence image has no external freshness authority to rebind",
            })?;
        verify_persistence_protection(image, encryption)?;
        let path = path.as_ref();
        if path.exists() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "external freshness transfer target already exists",
            });
        }

        let freshness =
            ExternalFreshnessState::prepare_rebind_target(target_config, source, authority)?;
        if let Some(transfer) = &image.replay_transfer_h0003 {
            return Self::stage_replay_persistence_h0003(
                path,
                encryption,
                image,
                transfer,
                Some(freshness),
            );
        }
        let binding: DurableExternalFreshnessBinding = freshness.metadata_binding();
        let mut staged = Self::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores_and_freshness_binding(
            path,
            encryption,
            &image.current_revision,
            &image.materialization_specs,
            &image.physical_artifact_specs,
            &image.artifact_cores,
            &image.semantic_registry,
            Some(binding),
        )?;
        install_persistence_image_authority(&mut staged, image)?;
        staged.rotate_single_file_checkpoint_with_semantic_base_sealed_freshness(
            super::single_file_backend::SingleFileCheckpointAuthority {
                revision: &image.current_revision,
                materialization_specs: &image.materialization_specs,
                physical_artifact_specs: &image.physical_artifact_specs,
                artifact_cores: &image.artifact_cores,
                physical_realization: image.physical_realization.as_ref(),
                portable_historical_epochs: &image.portable_historical_epochs,
            },
            binding,
            &image.replication_snapshot,
        )?;
        drop(staged);

        let (mut reopened, scan) =
            Self::open_single_file_sealed_external_freshness_staging(path, encryption)?;
        verify_staged_persistence_image(&mut reopened, &scan, image)?;
        reopened.external_freshness = Some(freshness);
        let generation = reopened.generation;
        let wal_lsn = reopened.wal.last_lsn();
        let wal_digest = reopened.wal.freshness_digest();
        reopened
            .advance_external_freshness_generation_with_digest(generation, wal_lsn, wal_digest)?;
        Ok(reopened)
    }

    pub fn transfer_external_freshness_to_single_file(
        &mut self,
        current_revision: &Revision,
        path: impl AsRef<Path>,
        encryption: &StorageEncryption,
        target_config: super::ExternalFreshnessConfig,
        authority: Box<dyn super::ExternalFreshnessAuthority>,
    ) -> Result<Self, DurabilityError> {
        let image = self.canonical_persistence_image(current_revision)?;
        let target = Self::stage_single_file_from_persistence_image_with_external_freshness_rebind(
            path,
            encryption,
            &image,
            target_config,
            authority,
        )?;
        self.poisoned = true;
        Ok(target)
    }
}

#[cfg(test)]
mod atomic_fork_birth844_tests {
    use super::PrivateForkBirth844;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    #[test]
    fn cont844_private_staging_not_visible_and_original_target_never_clobbered() {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "cfmd-cont844-stage-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).unwrap();
        let target = dir.join("born.cfmd");

        let incomplete = PrivateForkBirth844::new(&target).unwrap();
        fs::write(incomplete.path(), b"unverified bootstrap").unwrap();
        assert!(!target.exists());
        drop(incomplete);
        assert!(!target.exists());

        let first = PrivateForkBirth844::new(&target).unwrap();
        fs::write(
            first.path(),
            b"complete checkpoint, metadata, history and B1",
        )
        .unwrap();
        assert!(!target.exists());
        fs::write(&target, b"other writer's original source").unwrap();
        let err = first.publish(&target).unwrap_err();
        assert!(matches!(err, crate::DurabilityError::Io(ref e)
            if e.kind() == std::io::ErrorKind::AlreadyExists));
        assert_eq!(
            fs::read(&target).unwrap(),
            b"other writer's original source"
        );
        fs::remove_file(&target).unwrap();
        first.publish(&target).unwrap();
        assert_eq!(
            fs::read(&target).unwrap(),
            b"complete checkpoint, metadata, history and B1"
        );
        drop(first);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        fs::remove_dir_all(dir).unwrap();
    }
}
