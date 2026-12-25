use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::Arc;

use kernel_revision::{Revision, RowlessRevisionCandidate};
use kernel_semantics::SemanticRegistry;

use crate::replication::authority::ReplicationAuthorityJournal;

use super::DurableRevisionStore;
use super::checkpoint_storage::{
    read_checkpoint_generation_source_native, write_checkpoint_generation,
    write_checkpoint_generation_source457,
};
use super::file_io::sync_directory;
use super::generation_layout::{lock_directory, metadata_path};
use super::manifest::{ManifestRecord, highest_manifest_generation, publish_manifest_with_hook};
use super::metadata_storage::{
    PublishedMetadata1035, read_published_metadata_owned1035, write_metadata_root1035,
};
use super::publication_protocol::{
    NoStoreFault, PublicationAttempt, StoreFaultHook, StoreFaultPoint,
};
use super::recovery::{recover_canonical_state_with_authority382, validate_replicated_authority};
use super::{CheckpointAuthority, SourceIssuedCheckpointLineage457, SourceIssuedCheckpointRows};
use crate::descriptor::{
    DurableArtifactCore, DurableMaterializationSpec, DurablePhysicalArtifactSpec,
    canonical_physical_artifact_specs,
};
use crate::domain::IdempotencyEpoch;
use crate::metadata;
use crate::native_causal_journal::NativeCausalAppendJournal;
use crate::platform_assurance::{
    SupportedDurabilityProfile, VerifiedDestructiveDurabilityCampaignEvidence,
    certify_supported_durability_platform,
};
use crate::runtime::DurabilityError;
use kernel_model::Value;
use kernel_types::SemanticId;
use kernel_validation::{RelationRuleSource, RuleEvaluationError};

/// Borrows exact physical rows for rule validation. No semantic row catalog
/// is materialized, and failing B1 reads cannot become empty relations.
pub(super) struct PinnedNativeRuleRows<'a>(pub(super) &'a dyn SourceIssuedCheckpointRows);

impl RelationRuleSource for PinnedNativeRuleRows<'_> {
    fn visit_rule_rows(
        &self,
        relation: SemanticId,
        visitor: &mut dyn FnMut(&[Value]) -> Result<(), RuleEvaluationError>,
    ) -> Result<(), RuleEvaluationError> {
        let mut rule_failure = None;
        let physical = self.0.visit_occurrences(relation, &mut |_handle, row| {
            if let Err(error) = visitor(row) {
                rule_failure = Some(error);
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "native physical source rule evaluation rejected a row",
                });
            }
            Ok(())
        });
        if let Some(error) = rule_failure {
            return Err(error);
        }
        physical.map_err(|_| RuleEvaluationError::Semantic)
    }
}

pub(super) fn native_genesis_metadata1027(
    head: &RowlessRevisionCandidate,
    source: &dyn SourceIssuedCheckpointLineage457,
    physical: &crate::DurablePhysicalCheckpointImage,
    registry: &SemanticRegistry,
    materializations: &[DurableMaterializationSpec],
    recipes: &[DurablePhysicalArtifactSpec],
    cores: &[DurableArtifactCore],
) -> Result<metadata::DurableStoreMetadata, DurabilityError> {
    if source.source_revision() != head.id()
        || source.semantic_context() != head.semantic_context()
        || physical.revision != head.id()
        || physical.schema_revision != head.semantic_context().schema.revision
    {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "native genesis Physical/B1 epoch mismatch",
        });
    }
    physical
        .validate()
        .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
    source.certify_lineage457()?;
    source.certify_physical_image457(physical)?;
    source.certify_artifact_cut458(recipes, cores)?;
    let _validated = RowlessRevisionCandidate::build_checkpoint_from_admitted_source(
        head.id(),
        head.semantic_context(),
        registry,
        head.clone_non_relation_state(),
        &PinnedNativeRuleRows(source),
    )
    .map_err(|_| DurabilityError::Protocol {
        offset: 0,
        reason: "native genesis relation/nonrelation validation failed",
    })?;
    Ok(metadata::DurableStoreMetadata {
        external_freshness: None,
        current_idempotency_epoch: IdempotencyEpoch::ZERO,
        minimum_retry_epoch: IdempotencyEpoch::ZERO,
        materializations: materializations.to_vec(),
        semantic_compiler_policy: crate::DurableSemanticCompilerPolicy::Legacy,
        physical_artifacts: recipes.to_vec(),
        artifact_cores: cores.to_vec(),
        migration_complements: Default::default(),
        historical_epoch_anchors: Default::default(),
        carrier_history_pins_h0018: Default::default(),
        committed_transactions: Default::default(),
        retired_retry_keys744: Default::default(),
        semantic_modules: registry
            .builtin_modules_for_context(head.semantic_context())
            .map_err(|_| DurabilityError::Protocol {
                offset: 0,
                reason: "native genesis requires unavailable semantic implementation",
            })?,
        next_revision_effect_id: 1,
        causal_coverage_root: Some(head.id()),
        revision_effects: Default::default(),
        revision_effect_frontiers: [(head.id(), BTreeSet::new())].into_iter().collect(),
        checkpoint_realization: None,
        physical_checkpoint: Some(physical.clone()),
        causal_checkpoint416: None,
        checkpoint_adoptions568: BTreeMap::new(),
        historical_generation_capsule660: None,
        early_source687: None,
        retained_portable_checkpoint817: None,
        fork_birth_parent845: None,
        replay_cut_h0001: None,
    })
}

impl DurableRevisionStore {
    /// Publish the first directory generation directly from its single Physical/B1 owner.
    /// No intermediate full checkpoint or subsequent genesis rotation is needed.
    pub fn create_directory_source_native1027(
        path: impl AsRef<Path>,
        head: &RowlessRevisionCandidate,
        source: Arc<dyn SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        registry: &SemanticRegistry,
        materializations: &[DurableMaterializationSpec],
        recipes: &[DurablePhysicalArtifactSpec],
        cores: &[DurableArtifactCore],
    ) -> Result<Self, DurabilityError> {
        Self::create_directory_source_native_with_hook1027(
            path.as_ref(),
            head,
            source,
            physical,
            registry,
            materializations,
            recipes,
            cores,
            &mut NoStoreFault,
        )
    }

    pub(super) fn create_directory_source_native_with_hook1027(
        directory: &Path,
        head: &RowlessRevisionCandidate,
        source: Arc<dyn SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        registry: &SemanticRegistry,
        materializations: &[DurableMaterializationSpec],
        recipes: &[DurablePhysicalArtifactSpec],
        cores: &[DurableArtifactCore],
        hook: &mut impl StoreFaultHook,
    ) -> Result<Self, DurabilityError> {
        let metadata = native_genesis_metadata1027(
            head,
            source.as_ref(),
            physical,
            registry,
            materializations,
            recipes,
            cores,
        )?;
        fs::create_dir_all(directory)?;
        let directory_lock = lock_directory(directory)?;
        Self::require_unmanaged_plan_open1022(directory)?;
        if highest_manifest_generation(directory)?.is_some() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native genesis requires an unpublished directory",
            });
        }
        // An absent manifest is not proof of an empty historical resource.
        // Never bootstrap over orphaned/previous generation material.
        let replication_absent = match fs::symlink_metadata(directory.join("replication.cfre")) {
            Ok(_) => false,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => true,
            Err(error) => return Err(error.into()),
        };
        if super::generation_layout::next_generation(directory)? != 1 || !replication_absent {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native genesis requires fresh generation storage",
            });
        }
        let generation = 1;
        let checkpoint_crc32c =
            write_checkpoint_generation_source457(directory, generation, head, source.as_ref())?;
        hook.hit(StoreFaultPoint::AfterCheckpointSync)?;
        let wal_path = super::generation_layout::native_causal_path(directory, generation);
        let wal = NativeCausalAppendJournal::create(&wal_path, generation, head.id(), 1)?;
        hook.hit(StoreFaultPoint::AfterWalSync)?;
        let metadata_root =
            write_metadata_root1035(&metadata_path(directory, generation), &metadata, None)?;
        let metadata_crc32c = metadata_root.checksum();
        hook.hit(StoreFaultPoint::AfterMetadataSync)?;
        let manifest = ManifestRecord {
            generation,
            base_revision: head.id(),
            published_head: head.id(),
            wal_first_lsn: 1,
            published_tail_lsn: 0,
            checkpoint_crc32c,
            metadata_crc32c,
            prepared_capsule_crc32c: 0,
        };
        let observed =
            read_checkpoint_generation_source_native(directory, manifest, source.as_ref())?;
        if observed.revision != head.id()
            || &observed.semantic_context != head.semantic_context()
            || observed.non_relation_state != head.clone_non_relation_state()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native genesis checkpoint readback differs from head",
            });
        }
        for definition in head.semantic_context().schema.relations() {
            let occurrences = observed
                .provenance
                .get(&definition.id)
                .map(Vec::as_slice)
                .unwrap_or_default();
            let mut observed = occurrences.iter();
            source.visit_carrier_lineage457(definition.id, &mut |handle, birth, coordinates| {
                if !observed.next().is_some_and(|entry| {
                    entry.handle == handle
                        && entry.source_revision == birth
                        && entry.coordinates.as_ref() == coordinates
                }) {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "native genesis checkpoint lineage readback mismatch",
                    });
                }
                Ok(())
            })?;
            if observed.next().is_some() {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "native genesis checkpoint contains extra lineage",
                });
            }
        }
        drop(observed);
        let scan = wal.state().recovery_scan();
        let (metadata, published_metadata) =
            read_published_metadata_owned1035(directory, manifest)?;
        let mut canonical = recover_canonical_state_with_authority382(
            metadata,
            CheckpointAuthority::Rowless {
                semantic: head.clone(),
                physical: source,
            },
            &scan,
            generation,
        )?;
        let replication =
            ReplicationAuthorityJournal::open_or_create(directory.join("replication.cfre"))?;
        validate_replicated_authority(&mut canonical, &replication, &scan)?;
        sync_directory(directory)?;
        hook.hit(StoreFaultPoint::AfterPrerequisiteDirectorySync)?;
        publish_manifest_with_hook(
            directory,
            manifest,
            hook,
            &mut PublicationAttempt::default(),
        )?;
        Ok(canonical.into_store(
            super::backend::DurabilityBackend::directory(
                directory.to_path_buf(),
                directory_lock,
                published_metadata,
            ),
            generation,
            wal.into(),
            replication,
        ))
    }

    pub fn create_volatile_source_native1027(
        head: &RowlessRevisionCandidate,
        source: Arc<dyn SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        registry: &SemanticRegistry,
        materializations: &[DurableMaterializationSpec],
        recipes: &[DurablePhysicalArtifactSpec],
        cores: &[DurableArtifactCore],
    ) -> Result<Self, DurabilityError> {
        let metadata = native_genesis_metadata1027(
            head,
            source.as_ref(),
            physical,
            registry,
            materializations,
            recipes,
            cores,
        )?;
        let generation = 1;
        let wal = crate::wal::RuntimeRevisionWal::volatile_from(
            generation,
            head.id(),
            1,
            &BTreeSet::new(),
        )?;
        let scan = wal
            .volatile_recovery_scan(head.id())?
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "native volatile genesis requires volatile causal journal",
            })?;
        let mut canonical = recover_canonical_state_with_authority382(
            metadata,
            CheckpointAuthority::Rowless {
                semantic: head.clone(),
                physical: source,
            },
            &scan,
            generation,
        )?;
        let replication = ReplicationAuthorityJournal::open_single_file(
            "volatile-replication-authority",
            &[],
            &[],
        )?;
        validate_replicated_authority(&mut canonical, &replication, &scan)?;
        Ok(canonical.into_store(
            super::backend::DurabilityBackend::volatile(
                crate::storage_encryption::StorageProtectionProfile::Unencrypted,
            ),
            generation,
            wal,
            replication,
        ))
    }

    /// Creates a process-local persistence authority with the same canonical
    /// retry/causal/replication reducer as durable stores and no filesystem
    /// realization. The protection floor is still carried by the backend so a
    /// later promotion cannot weaken inherited at-rest policy.
    pub fn create_volatile(
        base_revision: &Revision,
        registry: &SemanticRegistry,
    ) -> Result<Self, DurabilityError> {
        Self::create_volatile_with_materializations_physical_artifacts_and_cores(
            base_revision,
            &[],
            &[],
            &[],
            registry,
        )
    }

    pub fn create_volatile_with_materializations_physical_artifacts_and_cores(
        base_revision: &Revision,
        materialization_specs: &[DurableMaterializationSpec],
        physical_artifact_specs: &[DurablePhysicalArtifactSpec],
        artifact_cores: &[DurableArtifactCore],
        registry: &SemanticRegistry,
    ) -> Result<Self, DurabilityError> {
        let _ = registry
            .builtin_modules_for_context(base_revision.semantic_context())
            .map_err(|_| DurabilityError::Protocol {
                offset: 0,
                reason: "base revision requires unavailable semantic implementation",
            })?;
        let physical_artifact_specs = canonical_physical_artifact_specs(physical_artifact_specs);
        let causal_coverage_root = base_revision.id();
        let revision_effects = crate::store::CausalEffectsH0007::default();
        let revision_effect_frontiers: crate::store::CausalFrontiersH0007 =
            [(causal_coverage_root, BTreeSet::new())]
                .into_iter()
                .collect();
        let replication = ReplicationAuthorityJournal::open_single_file(
            "volatile-replication-authority",
            &[],
            &[],
        )?;
        Ok(Self {
            backend: super::backend::DurabilityBackend::volatile(
                crate::storage_encryption::StorageProtectionProfile::Unencrypted,
            ),
            generation: 1,
            checkpoint: super::CheckpointAuthority::Full(base_revision.clone()),
            durable_head: base_revision.id(),
            wal: crate::wal::RuntimeRevisionWal::volatile_from(
                1,
                base_revision.id(),
                1,
                &BTreeSet::new(),
            )?,
            semantic_registry: registry.clone(),
            materialization_specs: materialization_specs.to_vec(),
            semantic_compiler_policy: crate::DurableSemanticCompilerPolicy::Legacy,
            physical_artifact_specs,
            checkpoint_realization: None,
            physical_checkpoint: None,
            causal_checkpoint416: None,
            artifact_cores: artifact_cores.to_vec(),
            migration_complements: Default::default(),
            historical_epoch_anchors: Default::default(),
            carrier_history_pins_h0018: Default::default(),
            portable_historical_epochs: Default::default(),
            early_source687: None,
            retained_portable_checkpoint817: None,
            fork_birth_parent845: None,
            replay_cut_h0001: None,
            migration_complement_index: Default::default(),
            current_idempotency_epoch: IdempotencyEpoch::ZERO,
            minimum_retry_epoch: IdempotencyEpoch::ZERO,
            committed_transactions: Default::default(),
            retired_retry_keys744: Default::default(),
            next_revision_effect_id: 1,
            causal_coverage_root,
            revision_effects,
            revision_effect_frontiers,
            replication,
            checkpoint_adoptions568: BTreeMap::new(),
            prepared_transactions: super::prepared_lifecycle::PreparedTransactionLedger::default(),
            streaming_checkpoint: None,
            external_freshness: None,
            poisoned: false,
            causal_history_reservations1089: std::sync::Arc::new(()),
        })
    }
    /// Creates a store only after the target directory has passed the named
    /// supported-platform durability profile and live fsync/rename probe.
    pub fn create_on_supported_platform(
        directory: impl AsRef<Path>,
        profile: SupportedDurabilityProfile,
        campaign: &VerifiedDestructiveDurabilityCampaignEvidence,
        base_revision: &Revision,
        registry: &SemanticRegistry,
    ) -> Result<Self, DurabilityError> {
        certify_supported_durability_platform(directory.as_ref(), profile, campaign)?;
        Self::create(directory, base_revision, registry)
    }

    pub fn create(
        directory: impl AsRef<Path>,
        base_revision: &Revision,
        registry: &SemanticRegistry,
    ) -> Result<Self, DurabilityError> {
        Self::create_with_materializations_and_physical_artifacts(
            directory,
            base_revision,
            &[],
            &[],
            registry,
        )
    }

    pub fn create_with_materializations(
        directory: impl AsRef<Path>,
        base_revision: &Revision,
        materialization_specs: &[DurableMaterializationSpec],
        registry: &SemanticRegistry,
    ) -> Result<Self, DurabilityError> {
        Self::create_with_materializations_and_physical_artifacts(
            directory,
            base_revision,
            materialization_specs,
            &[],
            registry,
        )
    }

    pub fn create_with_materializations_and_physical_artifacts(
        directory: impl AsRef<Path>,
        base_revision: &Revision,
        materialization_specs: &[DurableMaterializationSpec],
        physical_artifact_specs: &[DurablePhysicalArtifactSpec],
        registry: &SemanticRegistry,
    ) -> Result<Self, DurabilityError> {
        Self::create_with_materializations_physical_artifacts_and_cores(
            directory,
            base_revision,
            materialization_specs,
            physical_artifact_specs,
            &[],
            registry,
        )
    }

    pub fn create_with_materializations_physical_artifacts_and_cores(
        directory: impl AsRef<Path>,
        base_revision: &Revision,
        materialization_specs: &[DurableMaterializationSpec],
        physical_artifact_specs: &[DurablePhysicalArtifactSpec],
        artifact_cores: &[DurableArtifactCore],
        registry: &SemanticRegistry,
    ) -> Result<Self, DurabilityError> {
        Self::create_with_hook(
            directory.as_ref(),
            base_revision,
            materialization_specs,
            physical_artifact_specs,
            artifact_cores,
            registry,
            &mut NoStoreFault,
        )
    }

    fn create_with_hook(
        directory: &Path,
        base_revision: &Revision,
        materialization_specs: &[DurableMaterializationSpec],
        physical_artifact_specs: &[DurablePhysicalArtifactSpec],
        artifact_cores: &[DurableArtifactCore],
        registry: &SemanticRegistry,
        hook: &mut impl StoreFaultHook,
    ) -> Result<Self, DurabilityError> {
        let directory = directory.to_path_buf();
        fs::create_dir_all(&directory)?;
        let directory_lock = lock_directory(&directory)?;
        if highest_manifest_generation(&directory)?.is_some() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "durable store already contains a published generation",
            });
        }
        let generation = 1;
        let checkpoint_crc32c = write_checkpoint_generation(&directory, generation, base_revision)?;
        hook.hit(StoreFaultPoint::AfterCheckpointSync)?;
        let wal_file = super::generation_layout::native_causal_path(&directory, generation);
        let wal = NativeCausalAppendJournal::create(&wal_file, generation, base_revision.id(), 1)?;
        hook.hit(StoreFaultPoint::AfterWalSync)?;
        let committed_transactions = crate::store::RetryTransactionsH0008::default();
        let semantic_modules = registry
            .builtin_modules_for_context(base_revision.semantic_context())
            .map_err(|_| DurabilityError::Protocol {
                offset: 0,
                reason: "base revision requires unavailable semantic implementation",
            })?;
        let physical_artifact_specs = canonical_physical_artifact_specs(physical_artifact_specs);
        let causal_coverage_root = base_revision.id();
        let revision_effects = crate::store::CausalEffectsH0007::default();
        let revision_effect_frontiers: crate::store::CausalFrontiersH0007 =
            [(causal_coverage_root, BTreeSet::new())]
                .into_iter()
                .collect();
        let metadata_record = metadata::DurableStoreMetadata {
            external_freshness: None,
            current_idempotency_epoch: IdempotencyEpoch::ZERO,
            minimum_retry_epoch: IdempotencyEpoch::ZERO,
            materializations: materialization_specs.to_vec(),
            semantic_compiler_policy: crate::DurableSemanticCompilerPolicy::Legacy,
            physical_artifacts: physical_artifact_specs.clone(),
            artifact_cores: artifact_cores.to_vec(),
            migration_complements: Default::default(),
            historical_epoch_anchors: Default::default(),
            carrier_history_pins_h0018: Default::default(),
            committed_transactions: committed_transactions.clone(),
            retired_retry_keys744: Default::default(),
            semantic_modules,
            next_revision_effect_id: 1,
            causal_coverage_root: Some(causal_coverage_root),
            revision_effects: revision_effects.clone(),
            revision_effect_frontiers: revision_effect_frontiers.clone(),
            checkpoint_realization: None,
            physical_checkpoint: None,
            causal_checkpoint416: None,
            checkpoint_adoptions568: BTreeMap::new(),
            historical_generation_capsule660: None,
            early_source687: None,
            retained_portable_checkpoint817: None,
            fork_birth_parent845: None,
            replay_cut_h0001: None,
        };
        let metadata_file = metadata_path(&directory, generation);
        let metadata_root = write_metadata_root1035(&metadata_file, &metadata_record, None)?;
        let metadata_crc32c = metadata_root.checksum();
        hook.hit(StoreFaultPoint::AfterMetadataSync)?;
        sync_directory(&directory)?;
        hook.hit(StoreFaultPoint::AfterPrerequisiteDirectorySync)?;
        let mut publication = PublicationAttempt::default();
        let manifest = ManifestRecord {
            generation,
            base_revision: base_revision.id(),
            published_head: base_revision.id(),
            wal_first_lsn: 1,
            published_tail_lsn: 0,
            checkpoint_crc32c,
            metadata_crc32c,
            prepared_capsule_crc32c: 0,
        };
        publish_manifest_with_hook(&directory, manifest, hook, &mut publication)?;
        let published_metadata =
            PublishedMetadata1035::from_written(manifest, metadata_root, metadata_record);
        let replication =
            ReplicationAuthorityJournal::open_or_create(directory.join("replication.cfre"))?;
        Ok(Self {
            backend: super::backend::DurabilityBackend::directory(
                directory,
                directory_lock,
                published_metadata,
            ),
            generation,
            checkpoint: super::CheckpointAuthority::Full(base_revision.clone()),
            durable_head: base_revision.id(),
            wal: wal.into(),
            semantic_registry: registry.clone(),
            materialization_specs: materialization_specs.to_vec(),
            semantic_compiler_policy: crate::DurableSemanticCompilerPolicy::Legacy,
            physical_artifact_specs,
            checkpoint_realization: None,
            physical_checkpoint: None,
            causal_checkpoint416: None,
            artifact_cores: artifact_cores.to_vec(),
            migration_complements: Default::default(),
            historical_epoch_anchors: Default::default(),
            carrier_history_pins_h0018: Default::default(),
            portable_historical_epochs: Default::default(),
            early_source687: None,
            retained_portable_checkpoint817: None,
            fork_birth_parent845: None,
            replay_cut_h0001: None,
            migration_complement_index: Default::default(),
            current_idempotency_epoch: IdempotencyEpoch::ZERO,
            minimum_retry_epoch: IdempotencyEpoch::ZERO,
            committed_transactions,
            retired_retry_keys744: Default::default(),
            next_revision_effect_id: 1,
            causal_coverage_root,
            revision_effects,
            revision_effect_frontiers,
            replication,
            checkpoint_adoptions568: BTreeMap::new(),
            prepared_transactions: super::prepared_lifecycle::PreparedTransactionLedger::default(),
            streaming_checkpoint: None,
            external_freshness: None,
            poisoned: false,
            causal_history_reservations1089: std::sync::Arc::new(()),
        })
    }
}
