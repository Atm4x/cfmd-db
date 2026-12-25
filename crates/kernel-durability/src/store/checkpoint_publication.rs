use super::checkpoint_storage::{
    write_checkpoint_generation, write_checkpoint_generation_source457,
};
use super::directory_stage_h0010::HistoricalDirectoryCheckpointStage1466;
use super::file_io::sync_directory;
use super::freshness::ExternalFreshnessState;
use super::generation_layout::{
    metadata_path, native_causal_path, next_generation, realization_path,
};
use super::manifest::{ManifestRecord, publish_manifest_with_hook};
use super::metadata_storage::{PublishedMetadata1035, write_metadata_root_with_plan_h0009};
use super::portable_history::PreparedNativeHistoricalCheckpoint1453;
use super::prepared_metadata_h0009::PreparedMetadataH0009;
pub(super) enum NativeHistoricalCertificate1454<'a> {
    Bytes(&'a [u8]),
    Verified(
        &'a mut PreparedNativeHistoricalCheckpoint1453,
        Option<&'a HistoricalDirectoryCheckpointStage1466>,
    ),
}
pub(super) enum HistoricalCheckpointPayload1455 {
    Unchecked(Vec<u8>),
    Checked {
        bytes: Vec<u8>,
        sources: std::collections::BTreeMap<kernel_change::RevisionEffectId, Vec<u8>>,
    },
}

use super::publication_protocol::{
    NoStoreFault, PublicationAttempt, StoreFaultHook, StoreFaultPoint,
};
use super::realization_storage::write_factorized_realization_file;
use super::{
    CheckpointAuthority, DurableGenerationReceipt, DurableRevisionStore,
    SourceIssuedCheckpointLineage457, SourceIssuedCheckpointRows,
};
use crate::descriptor::{
    DurableArtifactCore, DurableMaterializationSpec, DurablePhysicalArtifactSpec,
    canonical_physical_artifact_specs,
};
use crate::domain::DurableTransactionKey;
use crate::metadata;
use crate::native_causal_journal::NativeCausalAppendJournal;
use crate::realization::DurableFactorizedRealization;
use crate::runtime::{DurabilityError, RecoveryScan};
use crate::single_file::compaction_io::{OsSingleFileCompactionIo, SingleFileCompactionIo};
use kernel_realization::{FactorizedRealizationRoot, PhysicalAtomStore};
use kernel_revision::{Revision, RowlessRevisionCandidate};
use std::collections::BTreeSet;

impl DurableRevisionStore {
    /// Checkpoint a versioned semantic compiler choice without creating a new
    /// database revision. The new recipe takes effect when recovery rebuilds
    /// materializations; the current immutable runtime root is unchanged.
    pub fn rotate_checkpoint_with_semantic_compiler_policy(
        &mut self,
        revision: &Revision,
        policy: crate::DurableSemanticCompilerPolicy,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.rotate_checkpoint_with_semantic_compiler_policy_and_hook(
            revision,
            policy,
            &mut NoStoreFault,
        )
    }

    fn rotate_checkpoint_with_semantic_compiler_policy_and_hook(
        &mut self,
        revision: &Revision,
        policy: crate::DurableSemanticCompilerPolicy,
        hook: &mut impl StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        let previous = self.semantic_compiler_policy;
        self.semantic_compiler_policy = policy;
        let result = self.rotate_checkpoint_current_specs_with_hook(revision, hook);
        if result.is_err() {
            self.semantic_compiler_policy = previous;
        }
        result
    }

    pub fn rotate_checkpoint(
        &mut self,
        revision: &Revision,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.rotate_checkpoint_current_specs_with_hook(revision, &mut NoStoreFault)
    }

    pub(super) fn rotate_checkpoint_current_specs_with_hook(
        &mut self,
        revision: &Revision,
        hook: &mut impl StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        let materialization_specs = self.materialization_specs.clone();
        let physical_artifact_specs = self.physical_artifact_specs.clone();
        let artifact_cores = self.artifact_cores.clone();
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        if self.streaming_checkpoint.is_some() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "synchronous checkpoint rotation is blocked by streaming checkpoint job",
            });
        }
        if revision.id() != self.durable_head {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "checkpoint revision does not match durable WAL head",
            });
        }
        self.rotate_checkpoint_with_fault_policy(
            revision,
            &materialization_specs,
            &physical_artifact_specs,
            &artifact_cores,
            hook,
        )
    }
}

impl DurableRevisionStore {
    pub fn rotate_checkpoint_with_materializations(
        &mut self,
        revision: &Revision,
        materialization_specs: &[DurableMaterializationSpec],
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        let physical_artifact_specs = self.physical_artifact_specs.clone();
        self.rotate_checkpoint_with_materializations_and_physical_artifacts(
            revision,
            materialization_specs,
            &physical_artifact_specs,
        )
    }

    pub fn rotate_checkpoint_with_materializations_and_physical_artifacts(
        &mut self,
        revision: &Revision,
        materialization_specs: &[DurableMaterializationSpec],
        physical_artifact_specs: &[DurablePhysicalArtifactSpec],
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.rotate_checkpoint_with_materializations_physical_artifacts_and_cores(
            revision,
            materialization_specs,
            physical_artifact_specs,
            &[],
        )
    }

    pub fn rotate_checkpoint_with_materializations_physical_artifacts_and_cores(
        &mut self,
        revision: &Revision,
        materialization_specs: &[DurableMaterializationSpec],
        physical_artifact_specs: &[DurablePhysicalArtifactSpec],
        artifact_cores: &[DurableArtifactCore],
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        if self.streaming_checkpoint.is_some() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "synchronous checkpoint rotation is blocked by streaming checkpoint job",
            });
        }
        if revision.id() != self.durable_head {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "checkpoint revision does not match durable WAL head",
            });
        }
        self.rotate_checkpoint_with_fault_policy(
            revision,
            materialization_specs,
            physical_artifact_specs,
            artifact_cores,
            &mut NoStoreFault,
        )
    }

    pub fn rotate_checkpoint_with_semantic_policy_and_exact_physical188(
        &mut self,
        revision: &Revision,
        policy: crate::DurableSemanticCompilerPolicy,
        materialization_specs: &[DurableMaterializationSpec],
        physical_artifact_specs: &[DurablePhysicalArtifactSpec],
        artifact_cores: &[DurableArtifactCore],
        image: &crate::descriptor::DurablePhysicalCheckpointImage,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        let previous = self.semantic_compiler_policy;
        self.semantic_compiler_policy = policy;
        let result = self.rotate_checkpoint_with_exact_physical188(
            revision,
            materialization_specs,
            physical_artifact_specs,
            artifact_cores,
            image,
        );
        if result.is_err() {
            self.semantic_compiler_policy = previous;
        }
        result
    }

    pub fn rotate_checkpoint_with_exact_physical188(
        &mut self,
        revision: &Revision,
        materialization_specs: &[DurableMaterializationSpec],
        physical_artifact_specs: &[DurablePhysicalArtifactSpec],
        artifact_cores: &[DurableArtifactCore],
        image: &crate::descriptor::DurablePhysicalCheckpointImage,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        image
            .validate()
            .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
        if image.revision != revision.id()
            || image.schema_revision != revision.semantic_context().schema.revision
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "checkpoint physical image is not bound to checkpoint revision and schema",
            });
        }
        let previous = self.physical_checkpoint.replace(image.clone());
        let result = self.rotate_checkpoint_with_materializations_physical_artifacts_and_cores(
            revision,
            materialization_specs,
            physical_artifact_specs,
            artifact_cores,
        );
        if result.is_err() {
            self.physical_checkpoint = previous;
        }
        result
    }

    pub fn rotate_checkpoint_with_causal_output416(
        &mut self,
        revision: &Revision,
        materialization_specs: &[DurableMaterializationSpec],
        physical_artifact_specs: &[DurablePhysicalArtifactSpec],
        artifact_cores: &[DurableArtifactCore],
        physical: &crate::DurablePhysicalCheckpointImage,
        causal: &crate::DurableCausalCheckpoint416,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.rotate_checkpoint_with_causal_output_and_hook416(
            revision,
            materialization_specs,
            physical_artifact_specs,
            artifact_cores,
            physical,
            causal,
            &mut NoStoreFault,
        )
    }

    pub(super) fn rotate_checkpoint_with_causal_output_and_hook416(
        &mut self,
        revision: &Revision,
        materialization_specs: &[DurableMaterializationSpec],
        physical_artifact_specs: &[DurablePhysicalArtifactSpec],
        artifact_cores: &[DurableArtifactCore],
        physical: &crate::DurablePhysicalCheckpointImage,
        causal: &crate::DurableCausalCheckpoint416,
        hook: &mut impl StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        causal
            .validate_typed1177(physical, materialization_specs, revision.semantic_context())
            .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
        if causal.revision != revision.id()
            || causal.schema_revision != revision.semantic_context().schema.revision
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "causal publication does not match the committed semantic revision",
            });
        }
        if let Ok(base) = self.checkpoint.full() {
            if self.causal_checkpoint416.is_none() {
                causal
                    .certify_first_base_rows775(
                        physical,
                        materialization_specs,
                        base,
                        revision,
                        &self.semantic_registry,
                    )
                    .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
            } else {
                causal
                    .certify_initial_base_rows774(
                        physical,
                        materialization_specs,
                        base,
                        revision,
                        &self.semantic_registry,
                    )
                    .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
            }
        }
        if self.causal_checkpoint416.is_none() && self.has_rowless_checkpoint_authority() {
            causal
                .certify_first_rowless_bag_unions777(
                    physical,
                    materialization_specs,
                    revision.semantic_context(),
                    &self.semantic_registry,
                )
                .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
        }
        if self.causal_checkpoint416.is_some() && !self.backend.is_volatile() {
            self.certify_persisted_causal_source767()?;
        }
        if let Some(previous) = self.causal_checkpoint416.as_ref() {
            if self.checkpoint.id() == revision.id()
                && self.physical_checkpoint.as_ref() == Some(physical)
                && self.materialization_specs == materialization_specs
                && previous != causal
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "same-revision causal history differs from published checkpoint",
                });
            }
            if let Some(source_physical) = self.physical_checkpoint.as_ref()
                && self.materialization_specs == materialization_specs
                && self.checkpoint.semantic_context().environment
                    == revision.semantic_context().environment
                && previous
                    .audit_rowbearing_bag_union766(
                        source_physical,
                        materialization_specs,
                        self.checkpoint.semantic_context(),
                        &self.semantic_registry,
                    )
                    .is_ok()
                && causal
                    .audit_rowbearing_bag_union766(
                        physical,
                        materialization_specs,
                        revision.semantic_context(),
                        &self.semantic_registry,
                    )
                    .is_ok()
            {
                previous
                    .certify_shared_historical_union_capsules768(
                        causal,
                        source_physical,
                        physical,
                        materialization_specs,
                        self.checkpoint.semantic_context(),
                        revision.semantic_context(),
                        &self.semantic_registry,
                    )
                    .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
            }
            if let Some(source_physical) = self.physical_checkpoint.as_ref()
                && self.materialization_specs == materialization_specs
                && self.checkpoint.semantic_context() == revision.semantic_context()
                && previous
                    .audit_rowbearing_bag_union766(
                        source_physical,
                        materialization_specs,
                        self.checkpoint.semantic_context(),
                        &self.semantic_registry,
                    )
                    .is_ok()
            {
                // The full invariant applies even if the candidate tries to
                // erase *all* historical events and cease being row-bearing.
                // Native source equality, not candidate classification, gates it.
                let unchanged_sources = materialization_specs.iter().all(|spec| {
                    crate::DurableCausalCheckpoint416::rowfree_bag_union_sources765(
                        &spec.query,
                        self.checkpoint.semantic_context(),
                    )
                    .is_some_and(|sources| {
                        sources.iter().all(|relation| {
                            let old = source_physical
                                .relations
                                .iter()
                                .find(|image| image.relation == *relation);
                            old.is_some()
                                && old
                                    == physical
                                        .relations
                                        .iter()
                                        .find(|image| image.relation == *relation)
                        })
                    })
                });
                if unchanged_sources {
                    previous
                        .certify_unchanged_union_history769(
                            causal,
                            source_physical,
                            physical,
                            materialization_specs,
                            self.checkpoint.semantic_context(),
                            revision.semantic_context(),
                            &self.semantic_registry,
                        )
                        .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
                }
            }
        }
        if let (Some(previous), Some(source_physical)) = (
            self.causal_checkpoint416.as_ref(),
            self.physical_checkpoint.as_ref(),
        ) {
            previous
                .certify_retained_union_history771(
                    causal,
                    source_physical,
                    physical,
                    &self.materialization_specs,
                    materialization_specs,
                    self.checkpoint.semantic_context(),
                    revision.semantic_context(),
                    &self.semantic_registry,
                )
                .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
        }
        let previous_causal = self.causal_checkpoint416.replace(causal.clone());
        let previous_physical = self.physical_checkpoint.replace(physical.clone());
        let result = self.rotate_checkpoint_with_fault_policy(
            revision,
            materialization_specs,
            physical_artifact_specs,
            artifact_cores,
            hook,
        );
        if result.is_err() {
            self.causal_checkpoint416 = previous_causal;
            self.physical_checkpoint = previous_physical;
        }
        result
    }

    pub fn rotate_checkpoint_with_factorized_realization(
        &mut self,
        revision: &Revision,
        atoms: &PhysicalAtomStore,
        root: &FactorizedRealizationRoot,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        if self.streaming_checkpoint.is_some() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "synchronous checkpoint rotation is blocked by streaming checkpoint job",
            });
        }
        if revision.id() != self.durable_head {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "physical checkpoint revision does not match durable WAL head",
            });
        }
        let mut physical =
            DurableFactorizedRealization::new(revision.id(), atoms.clone(), root.clone())?;
        if let Some(previous) = self.checkpoint_realization.as_ref() {
            physical.inherit_retained_historical_roots(
                previous,
                self.checkpoint.semantic_context(),
                self.historical_epoch_anchors
                    .values()
                    .map(|anchor| (anchor.effect_id, anchor.source_revision)),
            )?;
        }
        let materializations = self.materialization_specs.clone();
        let physical_artifacts = self.physical_artifact_specs.clone();
        let artifact_cores = self.artifact_cores.clone();
        if self.backend.is_single_file() {
            self.rotate_single_file_checkpoint(
                revision,
                &materializations,
                &physical_artifacts,
                &artifact_cores,
                Some(&physical),
            )
        } else {
            let mut publication = PublicationAttempt::default();
            let result = self.rotate_checkpoint_with_hook(
                revision,
                &materializations,
                &physical_artifacts,
                &artifact_cores,
                Some(&physical),
                &mut NoStoreFault,
                &mut publication,
            );
            if result.is_err() && publication.requires_recovery_after_error() {
                self.poisoned = true;
            }
            result
        }
    }

    fn rotate_checkpoint_with_fault_policy(
        &mut self,
        revision: &Revision,
        materialization_specs: &[DurableMaterializationSpec],
        physical_artifact_specs: &[DurablePhysicalArtifactSpec],
        artifact_cores: &[DurableArtifactCore],
        hook: &mut impl StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        if self.physical_checkpoint.as_ref().is_some_and(|image| {
            image.revision != revision.id()
                || image.schema_revision != revision.semantic_context().schema.revision
        }) {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "refusing checkpoint generation with stale direct physical baseline",
            });
        }
        if self.backend.is_single_file() {
            let physical = self
                .checkpoint_realization
                .as_ref()
                .filter(|physical| physical.revision() == revision.id())
                .cloned();
            return self.rotate_single_file_checkpoint_with_hook(
                revision,
                materialization_specs,
                physical_artifact_specs,
                artifact_cores,
                physical.as_ref(),
                hook,
            );
        }
        let physical = self
            .checkpoint_realization
            .as_ref()
            .filter(|physical| physical.revision() == revision.id())
            .cloned();
        let mut publication = PublicationAttempt::default();
        let result = self.rotate_checkpoint_with_hook(
            revision,
            materialization_specs,
            physical_artifact_specs,
            artifact_cores,
            physical.as_ref(),
            hook,
            &mut publication,
        );
        if result.is_err() && publication.requires_recovery_after_error() {
            self.poisoned = true;
        }
        result
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "Keep explicit semantic and durability inputs at this boundary."
    )]
    fn rotate_checkpoint_with_hook(
        &mut self,
        revision: &Revision,
        materialization_specs: &[DurableMaterializationSpec],
        physical_artifact_specs: &[DurablePhysicalArtifactSpec],
        artifact_cores: &[DurableArtifactCore],
        physical_realization: Option<&DurableFactorizedRealization>,
        hook: &mut impl StoreFaultHook,
        publication: &mut PublicationAttempt,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.publish_checkpoint_generation457(
            revision.id(),
            materialization_specs,
            physical_artifact_specs,
            artifact_cores,
            physical_realization,
            hook,
            publication,
            CheckpointAuthority::Full(revision.clone()),
            None,
            None,
            false,
            None,
            None,
            |directory, generation| write_checkpoint_generation(directory, generation, revision),
        )
    }

    /// Uses the existing manifest writer for a fully source-audited mixed cut;
    /// no second WAL generation, metadata catalog, or publication protocol.
    pub(super) fn rotate_checkpoint_with_selective_capsule748(
        &mut self,
        head: &Revision,
        capsule: Vec<u8>,
        hook: &mut impl StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        let materializations = self.materialization_specs.clone();
        let artifacts = self.physical_artifact_specs.clone();
        let cores = self.artifact_cores.clone();
        if self.backend.is_single_file() {
            return self
                .rotate_single_file_checkpoint_with_selective_capsule750(head, &capsule, hook);
        }
        let mut publication = PublicationAttempt::default();
        let result = self.publish_checkpoint_generation457(
            head.id(),
            &materializations,
            &artifacts,
            &cores,
            None,
            hook,
            &mut publication,
            CheckpointAuthority::Full(head.clone()),
            Some(HistoricalCheckpointPayload1455::Unchecked(capsule)),
            None,
            false,
            None,
            None,
            |directory, generation| write_checkpoint_generation(directory, generation, head),
        );
        if result.is_err() && publication.requires_recovery_after_error() {
            self.poisoned = true;
        }
        result
    }

    /// Re-publishes the complete original committed WAL as canonical dense
    /// PREPARE/COMMIT pairs through the one manifest publisher. This is an
    /// intentionally lossless generation rewrite, not selective retention:
    /// source expiry/owner certificates must be added before dropping intents.
    /// The old checkpoint remains the immutable boundary authority.
    pub fn republish_complete_wal_generation811(
        &mut self,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "complete WAL rewrite lacks an unchanged original published authority",
        };
        if self.poisoned
            || self.streaming_checkpoint.is_some()
            || self.backend.is_single_file()
            || !self.prepared_transactions.is_empty()
            || self.replication.has_retention_dependents734()
        {
            return Err(invalid());
        }
        let root = self.backend.directory_root()?;
        let before = super::manifest::read_current_manifest(root)?;
        if before.generation != self.generation {
            return Err(invalid());
        }
        let (checkpoint, source) = super::recovery::scan_published_generation_read_only(
            root,
            before,
            &self.semantic_registry,
        )?;
        if checkpoint != *self.checkpoint_revision()?
            || source.base_revision() != self.checkpoint.id()
            || source.durable_revision() != self.durable_head
            || source.tail_status() != &crate::runtime::TailStatus::Clean
            || source.committed().is_empty()
            || source.next_lsn()
                != (source.committed().len() as u64)
                    .checked_mul(2)
                    .and_then(|n| n.checked_add(1))
                    .ok_or_else(invalid)?
            || super::manifest::read_current_manifest(root)? != before
        {
            return Err(invalid());
        }
        let materializations = self.materialization_specs.clone();
        let artifacts = self.physical_artifact_specs.clone();
        let cores = self.artifact_cores.clone();
        let authority = CheckpointAuthority::Full(checkpoint.clone());
        let mut publication = PublicationAttempt::default();
        let result = self.publish_checkpoint_generation457(
            checkpoint.id(),
            &materializations,
            &artifacts,
            &cores,
            None,
            &mut NoStoreFault,
            &mut publication,
            authority,
            None,
            Some(&source),
            false,
            None,
            None,
            |directory, generation| write_checkpoint_generation(directory, generation, &checkpoint),
        );
        if result.is_err() && publication.requires_recovery_after_error() {
            self.poisoned = true;
        }
        result
    }

    pub(super) fn certify_normalized_generation_causal_closure812(
        &self,
        boundary: kernel_types::RevisionId,
        source: &RecoveryScan,
    ) -> Result<(), DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "normalized publication WAL and causal/retry metadata disagree at the boundary",
        };
        if self.causal_coverage_root != boundary
            || source.base_revision() != boundary
            || source.durable_revision() != self.durable_head
            || source.tail_status() != &crate::runtime::TailStatus::Clean
            || !source.unresolved_prepares().is_empty()
            || !source.replication_authority_frames().is_empty()
            || source.committed().is_empty()
            || !source
                .committed_transactions()
                .iter()
                .eq(self.committed_transactions.iter())
            || self.revision_effects.len() != source.committed().len()
            || self.revision_effect_frontiers.len() != source.committed().len() + 1
            || self
                .retired_retry_keys744
                .iter()
                .any(|key| self.committed_transactions.contains_key(key))
            || self
                .historical_epoch_anchors
                .values()
                .any(|anchor| anchor.source_revision < boundary)
            || self
                .portable_historical_epochs
                .keys()
                .any(|id| !self.revision_effects.contains_key(id))
        {
            return Err(invalid());
        }
        super::causal_ledger::validate_revision_effect_state(
            boundary,
            &self.revision_effects,
            &self.revision_effect_frontiers,
        )
        .map_err(|_| invalid())?;
        let mut cursor = boundary;
        let mut previous = self
            .revision_effect_frontiers
            .get(&boundary)
            .cloned()
            .ok_or_else(invalid)?;
        let mut seen = BTreeSet::new();
        for committed in source.committed() {
            let descriptor = &committed.descriptor;
            let id = descriptor.revision_effect_id.ok_or_else(invalid)?;
            let key =
                DurableTransactionKey::new(descriptor.idempotency_epoch, descriptor.transaction_id);
            let effect = self.revision_effects.get(&id).ok_or_else(invalid)?;
            if !seen.insert(id)
                || descriptor.source_revision != cursor
                || descriptor.target_revision <= cursor
                || effect.id != id
                || effect.source_revision != descriptor.source_revision
                || effect.target_revision != descriptor.target_revision
                || effect.transaction_id != descriptor.transaction_id
                || effect.transaction_epoch != descriptor.idempotency_epoch
                || effect.intent != descriptor.intent
                || effect.change != descriptor.change.canonical_causal_projection()
                || effect.prerequisites != previous
                || self
                    .revision_effect_frontiers
                    .get(&descriptor.target_revision)
                    != Some(&BTreeSet::from([id]))
                || source
                    .committed_transactions()
                    .get(&key)
                    .is_none_or(|transaction| {
                        transaction.target_revision() != descriptor.target_revision
                            || !transaction.same_client_intent(&descriptor.intent)
                    })
            {
                return Err(invalid());
            }
            cursor = descriptor.target_revision;
            previous = BTreeSet::from([id]);
        }
        if cursor != self.durable_head || seen.len() != self.revision_effects.len() {
            return Err(invalid());
        }
        Ok(())
    }

    /// A single generation publication mechanism for both semantic and
    /// source-issued Physical streams. The manifest, metadata, WAL cut,
    /// freshness and poison-on-uncertainty protocol are identical.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn publish_checkpoint_generation457(
        &mut self,
        revision_id: kernel_types::RevisionId,
        materialization_specs: &[DurableMaterializationSpec],
        physical_artifact_specs: &[DurablePhysicalArtifactSpec],
        artifact_cores: &[DurableArtifactCore],
        physical_realization: Option<&DurableFactorizedRealization>,
        hook: &mut impl StoreFaultHook,
        publication: &mut PublicationAttempt,
        authority: CheckpointAuthority,
        historical_capsule661: Option<HistoricalCheckpointPayload1455>,
        retained_wal811: Option<&RecoveryScan>,
        retire_source_history816: bool,
        mut prepared_metadata: Option<&mut PreparedMetadataH0009>,
        staged_historical_physical1466: Option<&HistoricalDirectoryCheckpointStage1466>,
        writer: impl FnOnce(&std::path::Path, u64) -> Result<u32, DurabilityError>,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        let archive_retained_source =
            self.retained_portable_checkpoint817.is_some() && !retire_source_history816;
        if archive_retained_source && !self.published_relation_cut1046()? {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "checkpoint rotation cannot silently drop a retained portable source",
            });
        }
        if let Some(source) = retained_wal811 {
            self.certify_normalized_generation_causal_closure812(revision_id, source)?;
        }
        if retire_source_history816
            && (retained_wal811.is_none()
                || self.causal_coverage_root != revision_id
                || self.early_source687.is_some()
                || historical_capsule661.is_some()
                || !self.historical_epoch_anchors.is_empty()
                || !self.portable_historical_epochs.is_empty())
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "selective publication cannot retain an expired historical source",
            });
        }
        let (historical_capsule661, historical_sources661) = match historical_capsule661 {
            Some(HistoricalCheckpointPayload1455::Checked { bytes, sources }) => {
                (Some(bytes), Some(sources))
            }
            Some(HistoricalCheckpointPayload1455::Unchecked(bytes)) => {
                let sources = super::portable_history::decode_generation_capsule660(&bytes)?;
                (Some(bytes), Some(sources))
            }
            None => (None, None),
        };
        self.certify_retained_historical_source_closure_at1046(
            false,
            historical_sources661.as_ref(),
            Some((authority.semantic_context(), materialization_specs)),
        )?;
        self.certify_checkpoint_remote_adoptions568()?;
        let replay_cut_h0001 = self.replay_cut_for_publication_with_plan1167(
            revision_id,
            authority.semantic_revision(),
            self.causal_checkpoint416.as_ref(),
            materialization_specs,
            prepared_metadata.as_deref(),
        )?;
        let early_source687 =
            if retire_source_history816 || self.replay_cut_releases_source_h0001(revision_id) {
                None
            } else {
                self.issue_early_source687()?
            };
        if retire_source_history816
            && self
                .carrier_history_pins_h0018
                .values()
                .any(|pin| pin.is_boundary_replacement1164())
        {
            let proof = replay_cut_h0001.as_ref().ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "carried pin publication lacks successor replay proof",
            })?;
            proof
                .verify_pin_roster1166(&self.carrier_history_pins_h0018)
                .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
        } else {
            self.certify_canonical_boundary_pins1164(early_source687.as_ref())?;
        }
        self.certify_replay_transfer_h0003(replay_cut_h0001, early_source687.as_ref())?;
        if archive_retained_source && early_source687.is_none() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "checkpoint rotation lacks normalized retained source archive",
            });
        }
        self.certify_retained_publication_sources_with_decoded1455(
            early_source687
                .as_ref()
                .map(super::portable_history::EarlySourceArchive1028::frames),
            historical_capsule661.as_deref(),
            historical_sources661.as_ref(),
        )?;
        let directory = self.backend.directory_root()?.to_path_buf();
        let stage = prepared_metadata
            .as_deref_mut()
            .and_then(|p| p.directory_stage_h0010.as_mut());
        let staged = stage.is_some();
        let frontier = self
            .revision_effect_frontiers
            .get(&revision_id)
            .cloned()
            .unwrap_or_default();
        let (generation, checkpoint_crc32c, mut wal) = if let Some(stage) = stage {
            if retained_wal811.is_some()
                || physical_realization.is_some()
                || historical_capsule661.is_some()
                || early_source687.is_some()
                || !frontier.is_empty()
                || stage.manifest.record.base_revision != revision_id
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "staged generation is not an exact full-prefix cut",
                });
            }
            stage.validate(&directory, self.generation)?;
            let manifest = stage.manifest.record;
            (
                manifest.generation,
                manifest.checkpoint_crc32c,
                stage.wal.take().expect("validated staged WAL"),
            )
        } else {
            let (generation, checksum) = if let Some(stage) = staged_historical_physical1466 {
                stage.bind1466(&directory, self.generation)?
            } else {
                let generation = next_generation(&directory)?;
                (generation, writer(&directory, generation)?)
            };
            hook.hit(StoreFaultPoint::AfterCheckpointSync)?;
            let wal = NativeCausalAppendJournal::create_with_frontier(
                &native_causal_path(&directory, generation),
                generation,
                revision_id,
                1,
                &frontier,
            )?;
            (generation, checksum, wal)
        };
        let (published_head811, published_tail811) = if let Some(expected) = retained_wal811 {
            let scan = wal.reissue_normalized_suffix_h0017(expected, &self.revision_effects)?;
            (scan.durable_revision(), scan.next_lsn() - 1)
        } else {
            (revision_id, 0)
        };
        if !staged {
            hook.hit(StoreFaultPoint::AfterWalSync)?;
        }
        let physical_artifact_specs = canonical_physical_artifact_specs(physical_artifact_specs);
        let checkpoint_realization = physical_realization
            .map(|physical| {
                if physical.revision() != revision_id {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "directory physical realization revision does not match checkpoint cut",
                    });
                }
                write_factorized_realization_file(
                    &realization_path(&directory, generation),
                    physical,
                )
            })
            .transpose()?;
        let metadata_record = if prepared_metadata.is_none() {
            Some(metadata::DurableStoreMetadata {
                external_freshness: self
                    .external_freshness
                    .as_ref()
                    .map(ExternalFreshnessState::metadata_binding),
                current_idempotency_epoch: self.current_idempotency_epoch,
                minimum_retry_epoch: self.minimum_retry_epoch,
                materializations: materialization_specs.to_vec(),
                semantic_compiler_policy: self.semantic_compiler_policy,
                physical_artifacts: physical_artifact_specs.clone(),
                artifact_cores: artifact_cores.to_vec(),
                migration_complements: self.migration_complements.iter().cloned().collect(),
                historical_epoch_anchors: self
                    .historical_epoch_anchors
                    .iter()
                    .map(|(id, anchor)| (*id, *anchor))
                    .collect(),
                carrier_history_pins_h0018: self.carrier_history_pins_h0018.clone(),
                committed_transactions: self.committed_transactions.clone(),
                retired_retry_keys744: self.retired_retry_keys744.clone(),
                semantic_modules: self.semantic_registry.builtin_module_specs(),
                next_revision_effect_id: self.next_revision_effect_id,
                causal_coverage_root: Some(self.causal_coverage_root),
                revision_effects: self.revision_effects.clone(),
                revision_effect_frontiers: self.revision_effect_frontiers.clone(),
                checkpoint_realization,
                physical_checkpoint: self.physical_checkpoint.clone(),
                causal_checkpoint416: self.causal_checkpoint416.clone(),
                checkpoint_adoptions568: self.checkpoint_adoptions568.clone(),
                historical_generation_capsule660: historical_capsule661,
                early_source687: early_source687
                    .as_ref()
                    .map(super::portable_history::EarlySourceArchive1028::shared_bytes),
                retained_portable_checkpoint817: if archive_retained_source {
                    None
                } else {
                    self.retained_portable_checkpoint817.clone()
                },
                fork_birth_parent845: self.fork_birth_parent845.clone(),
                replay_cut_h0001,
            })
        } else {
            None
        };
        let metadata_file = metadata_path(&directory, generation);
        let (metadata_root, manifest) = if let Some(stage) = prepared_metadata
            .as_deref_mut()
            .and_then(|p| p.directory_stage_h0010.as_mut())
        {
            let manifest = stage.manifest.record;
            super::manifest::commit_pending_manifest_h0010(
                &directory,
                manifest.generation,
                hook,
                publication,
            )?;
            (
                stage.root.take().expect("validated staged metadata"),
                manifest,
            )
        } else {
            let metadata_root = write_metadata_root_with_plan_h0009(
                &metadata_file,
                metadata_record.as_ref(),
                prepared_metadata.as_deref(),
                Some(
                    self.backend
                        .published_metadata1035()?
                        .prior_root(&directory)?,
                ),
            )?;
            let metadata_crc32c = metadata_root.checksum();
            hook.hit(StoreFaultPoint::AfterMetadataSync)?;
            sync_directory(&directory)?;
            hook.hit(StoreFaultPoint::AfterPrerequisiteDirectorySync)?;
            let manifest = ManifestRecord {
                generation,
                base_revision: revision_id,
                published_head: published_head811,
                wal_first_lsn: 1,
                published_tail_lsn: published_tail811,
                checkpoint_crc32c,
                metadata_crc32c,
                prepared_capsule_crc32c: 0,
            };
            publish_manifest_with_hook(&directory, manifest, hook, publication)?;
            (metadata_root, manifest)
        };
        let metadata_record = match prepared_metadata.as_mut() {
            Some(prepared) => prepared.take_record(),
            None => metadata_record.expect("unprepared metadata"),
        };
        self.backend
            .replace_published_metadata1035(PublishedMetadata1035::from_written(
                manifest,
                metadata_root,
                metadata_record,
            ))?;
        let freshness_digest = kernel_auth::AuthorityDigest(wal.state().root);
        if let Some(sources) = historical_sources661 {
            self.portable_historical_epochs = sources.into();
        }
        self.early_source687 = early_source687;
        self.replay_cut_h0001 = replay_cut_h0001;
        if archive_retained_source {
            self.retained_portable_checkpoint817 = None;
        }
        self.generation = generation;
        self.checkpoint = authority;
        self.checkpoint_realization = physical_realization.cloned();
        self.wal = wal.into();
        self.materialization_specs = materialization_specs.to_vec();
        self.physical_artifact_specs = physical_artifact_specs;
        self.artifact_cores = artifact_cores.to_vec();
        self.prepared_transactions.clear();
        self.advance_external_freshness_generation_with_digest(
            generation,
            published_tail811,
            freshness_digest,
        )?;
        Ok(DurableGenerationReceipt {
            generation,
            base_revision: revision_id,
        })
    }

    /// Source-native checkpoint rotation. No full Revision is created,
    /// published, retained or decoded in this writer. The source lineage
    /// capability is issued by the pinned immutable Physical/B1 owner.
    pub fn rotate_checkpoint_source_native457(
        &mut self,
        head: &RowlessRevisionCandidate,
        source: std::sync::Arc<dyn SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.rotate_checkpoint_source_native_with_hook459(head, source, physical, &mut NoStoreFault)
    }

    /// An independently issued causal witness for this exact pinned source.
    /// No Bag ordering is reconstructed from the current base rows.
    pub fn rotate_checkpoint_source_native_with_causal460(
        &mut self,
        head: &RowlessRevisionCandidate,
        source: std::sync::Arc<dyn SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        causal: Option<&crate::DurableCausalCheckpoint416>,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.rotate_checkpoint_source_native_inner460(
            head,
            source,
            physical,
            causal,
            true,
            None,
            None,
            &mut NoStoreFault,
        )
    }

    /// One publisher and manifest, with a source-pinned historical certificate.
    /// This variant is admitted only with complete exact Gamma coverage.
    pub fn rotate_checkpoint_source_native_with_historical661(
        &mut self,
        head: &RowlessRevisionCandidate,
        source: std::sync::Arc<dyn SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        causal: Option<&crate::DurableCausalCheckpoint416>,
        certificate: &[u8],
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.rotate_checkpoint_source_native_inner460(
            head,
            source,
            physical,
            causal,
            true,
            Some(NativeHistoricalCertificate1454::Bytes(certificate)),
            None,
            &mut NoStoreFault,
        )
    }

    pub fn rotate_checkpoint_prepared_native_historical1454(
        &mut self,
        head: &RowlessRevisionCandidate,
        source: std::sync::Arc<dyn SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        causal: Option<&crate::DurableCausalCheckpoint416>,
        proof: &mut PreparedNativeHistoricalCheckpoint1453,
        stage: Option<&HistoricalDirectoryCheckpointStage1466>,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.rotate_checkpoint_source_native_inner460(
            head,
            source,
            physical,
            causal,
            true,
            Some(NativeHistoricalCertificate1454::Verified(proof, stage)),
            None,
            &mut NoStoreFault,
        )
    }

    #[cfg(feature = "test-crash697")]
    pub fn test_rotate_checkpoint_prepared_native_historical_crash1454(
        &mut self,
        head: &RowlessRevisionCandidate,
        source: std::sync::Arc<dyn SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        causal: Option<&crate::DurableCausalCheckpoint416>,
        proof: &mut PreparedNativeHistoricalCheckpoint1453,
        stage: Option<&HistoricalDirectoryCheckpointStage1466>,
        point: u8,
        marker: &std::path::Path,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        if point > 6 {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "test-only checkpoint crash point is out of range",
            });
        }
        self.rotate_checkpoint_source_native_inner460(
            head,
            source,
            physical,
            causal,
            true,
            Some(NativeHistoricalCertificate1454::Verified(proof, stage)),
            None,
            &mut super::publication_protocol::TestCrashBarrier697 {
                target: point,
                marker,
            },
        )
    }

    #[cfg(test)]
    pub(super) fn test_rotate_checkpoint_source_native_historical_with_hook661(
        &mut self,
        head: &RowlessRevisionCandidate,
        source: std::sync::Arc<dyn SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        certificate: &[u8],
        hook: &mut impl StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.rotate_checkpoint_source_native_inner460(
            head,
            source,
            physical,
            None,
            false,
            Some(NativeHistoricalCertificate1454::Bytes(certificate)),
            None,
            hook,
        )
    }

    #[cfg(feature = "test-crash697")]
    pub fn test_rotate_checkpoint_source_native_historical_crash697(
        &mut self,
        head: &RowlessRevisionCandidate,
        source: std::sync::Arc<dyn SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        causal: Option<&crate::DurableCausalCheckpoint416>,
        certificate: &[u8],
        point: u8,
        marker: &std::path::Path,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        if point > 6 {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "test-only checkpoint crash point is out of range",
            });
        }
        self.rotate_checkpoint_source_native_inner460(
            head,
            source,
            physical,
            causal,
            true,
            Some(NativeHistoricalCertificate1454::Bytes(certificate)),
            None,
            &mut super::publication_protocol::TestCrashBarrier697 {
                target: point,
                marker,
            },
        )
    }

    /// The same exact publication path with failure injection at the real
    /// seven durability barriers. Used by hostile crash/ACK certification.
    pub(super) fn rotate_checkpoint_source_native_with_hook459(
        &mut self,
        head: &RowlessRevisionCandidate,
        source: std::sync::Arc<dyn SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        hook: &mut impl StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.rotate_checkpoint_source_native_inner460(
            head, source, physical, None, false, None, None, hook,
        )
    }

    pub(super) fn rotate_checkpoint_source_native_inner460(
        &mut self,
        head: &RowlessRevisionCandidate,
        source: std::sync::Arc<dyn SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        issued_causal: Option<&crate::DurableCausalCheckpoint416>,
        require_source_issued: bool,
        historical_certificate661: Option<NativeHistoricalCertificate1454<'_>>,
        prepared_metadata: Option<&mut PreparedMetadataH0009>,
        hook: &mut impl StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        if self.poisoned
            || self.streaming_checkpoint.is_some()
            || head.id() != self.durable_head
            || source.source_revision() != head.id()
            || source.semantic_context() != head.semantic_context()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "rowless checkpoint head/source is not a current stable cut",
            });
        }
        let mut historical_certificate661 = historical_certificate661;
        let staged_source_verified1473 = matches!(
            &historical_certificate661,
            Some(NativeHistoricalCertificate1454::Verified(_, Some(_)))
        );
        let historical_capsule661 = if let Some(certificate) = historical_certificate661.as_mut() {
            if self.historical_epoch_anchors.is_empty() {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "historical checkpoint certificate has no retained epochs",
                });
            }
            Some(match certificate {
                NativeHistoricalCertificate1454::Bytes(bytes) => {
                    self.certify_native_historical_checkpoint721(bytes)?;
                    bytes.to_vec()
                }
                NativeHistoricalCertificate1454::Verified(proof, stage) => {
                    if let Some(stage) = stage {
                        stage.certify_source1466(&source, physical)?;
                    }
                    proof.take_for_publication1453(self)?
                }
            })
        } else {
            self.certify_native_historical_checkpoint_cut624()?;
            None
        };
        self.certify_checkpoint_remote_adoptions568()?;
        if let Some(plan) = prepared_metadata.as_deref() {
            plan.verified_payload1167()?.certify_candidate(
                head,
                &source,
                physical,
                issued_causal,
            )?;
        } else if !staged_source_verified1473 {
            physical
                .validate()
                .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
        }
        if physical.revision != head.id()
            || physical.schema_revision != head.semantic_context().schema.revision
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "rowless physical image does not bind the checkpoint cut",
            });
        }
        if self.backend.is_single_file() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "rowless checkpoint requires a directory backend",
            });
        }
        // A derived causal cut can be carried forward only if it is already
        // independently bound to this exact Physical head. Reusing a previous
        // generation's causal image after a WAL successor is forbidden.
        // The materialization set must be fully represented by the same cut;
        // there is no reconstruction from current relation rows (which would
        // lose chronological Bag observations).
        let requires_causal = self.materialization_specs.iter().any(|spec| {
            crate::DurableCausalCheckpoint416::requires_output_image_for_query416(
                &spec.query,
                head.semantic_context(),
            )
        });
        // An unchanged, source-owned generation may retain its exact causal
        // chronology without reissuing events. This is identity transport of
        // the already persisted publication, not reconstruction from row data.
        // Any changed head, Physical image or query set requires a new issuer.
        let retain_exact_head_causal = issued_causal.is_none()
            && !require_source_issued
            && self.checkpoint.id() == head.id()
            && self.checkpoint.semantic_context() == head.semantic_context()
            && self.physical_checkpoint.as_ref() == Some(physical)
            && self.causal_checkpoint416.is_some();
        if retain_exact_head_causal {
            if !self.backend.is_volatile() {
                self.certify_persisted_causal_source767()?;
            }
            self.causal_checkpoint416
                .as_ref()
                .expect("checked owner")
                .certify_required_coverage416(
                    physical,
                    &self.materialization_specs,
                    head.semantic_context(),
                )
                .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
        }
        let retained_causal = if retain_exact_head_causal {
            self.causal_checkpoint416.clone()
        } else {
            None
        };
        let effective_causal = issued_causal.or(retained_causal.as_ref());
        let retire_obsolete_causal872 = self.causal_checkpoint416.is_some()
            && effective_causal.is_none()
            && !requires_causal
            && historical_certificate661.is_some()
            && self.checkpoint.semantic_context().schema.revision
                != head.semantic_context().schema.revision
            && self.materialization_specs.iter().all(|spec| {
                crate::DurableCausalCheckpoint416::head_owned_set_source416(
                    &spec.query,
                    head.semantic_context(),
                )
                .is_some()
            })
            && self.historical_epoch_anchors.values().any(|anchor| {
                anchor.generation == self.generation
                    && anchor.source_revision >= self.checkpoint.id()
                    && anchor.source_revision < head.id()
            });
        if retire_obsolete_causal872 {
            let old = self
                .causal_checkpoint416
                .clone()
                .expect("checked causal source");
            let old_physical =
                self.physical_checkpoint
                    .clone()
                    .ok_or(DurabilityError::Protocol {
                        offset: 0,
                        reason: "retiring Bag chronology lacks original physical checkpoint",
                    })?;
            if old.revision != self.checkpoint.id()
                || old.schema_revision != self.checkpoint.semantic_context().schema.revision
                || old.physical_digest
                    != crate::DurableCausalCheckpoint416::physical_digest416(&old_physical)
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "retiring Bag chronology is not anchored to original generation",
                });
            }
            old.certify_required_coverage416(
                &old_physical,
                &self.materialization_specs,
                self.checkpoint.semantic_context(),
            )
            .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
            if !self.backend.is_volatile() {
                self.certify_persisted_causal_source767()?;
                let prior_causal = old.clone();
                let prior_physical = old_physical.clone();
                let anchor = self
                    .historical_epoch_anchors
                    .values()
                    .find(|anchor| {
                        anchor.generation == self.generation
                            && anchor.source_revision >= self.checkpoint.id()
                            && anchor.source_revision < head.id()
                    })
                    .map(|anchor| anchor.effect_id)
                    .ok_or(DurabilityError::Protocol {
                        offset: 0,
                        reason: "retired causal chronology has no original historical owner",
                    })?;
                let archived = match historical_certificate661
                    .as_ref()
                    .expect("checked historical source")
                {
                    NativeHistoricalCertificate1454::Bytes(bytes) => {
                        self.certified_archived_epoch_material721(bytes, anchor)
                    }
                    NativeHistoricalCertificate1454::Verified(proof, _) => {
                        self.certified_checked_epoch_material1438(&proof.checked, anchor)
                    }
                }?;
                let archived_causal = archived.causal_output_checkpoint416();
                let archived_physical = archived.exact_physical_checkpoint721();
                if archived.generation() != self.generation
                    || archived.checkpoint().id() > self.checkpoint.id()
                    || archived
                        .recovery_scan()
                        .committed_prefix_through721(self.checkpoint.id())
                        .is_none()
                    || archived_causal.is_none()
                    || archived_physical.is_none()
                    || archived_causal.is_some_and(|causal| {
                        causal
                            .certify_required_coverage416(
                                archived_physical.expect("checked archived Physical"),
                                archived.materializations721(),
                                archived.checkpoint().semantic_context(),
                            )
                            .is_err()
                    })
                    || prior_causal.revision != self.checkpoint.id()
                    || prior_physical.revision != self.checkpoint.id()
                {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "retiring causal chronology lacks an exact archived Bag prefix",
                    });
                }
            }
        }
        if requires_causal
            || effective_causal.is_some()
            || (self.causal_checkpoint416.is_some() && !retire_obsolete_causal872)
        {
            let causal = effective_causal
                .or_else(|| {
                    if require_source_issued {
                        None
                    } else {
                        self.causal_checkpoint416.as_ref()
                    }
                })
                .ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "rowless derived cut lacks a source-certified causal checkpoint",
                })?;
            if prepared_metadata.is_none() {
                causal
                    .certify_required_coverage416(
                        physical,
                        &self.materialization_specs,
                        head.semantic_context(),
                    )
                    .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
            }
        }
        if prepared_metadata.is_none() {
            if !staged_source_verified1473 {
                source.certify_physical_image457(physical)?;
                source.certify_lineage457()?;
            }
            source.certify_artifact_cut458(&self.physical_artifact_specs, &self.artifact_cores)?;
        }
        if self.backend.is_volatile() {
            if !self.prepared_transactions.is_empty() {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "volatile rowless checkpoint has unresolved prepared transactions",
                });
            }
            let generation = self
                .generation
                .checked_add(1)
                .ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "volatile rowless checkpoint generation overflow",
                })?;
            self.checkpoint = CheckpointAuthority::Rowless {
                semantic: head.clone(),
                physical: source.clone(),
            };
            self.physical_checkpoint = Some(physical.clone());
            self.causal_checkpoint416 = effective_causal.cloned();
            let established = self
                .revision_effect_frontiers
                .get(&head.id())
                .cloned()
                .ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "volatile checkpoint lacks established causal frontier",
                })?;
            self.wal = crate::wal::RuntimeRevisionWal::volatile_from(
                generation,
                head.id(),
                1,
                &established,
            )?;
            self.generation = generation;
            return Ok(DurableGenerationReceipt {
                generation,
                base_revision: head.id(),
            });
        }
        let recipes = self.physical_artifact_specs.clone();
        let cores = self.artifact_cores.clone();
        let specs = self.materialization_specs.clone();
        let previous = self.physical_checkpoint.replace(physical.clone());
        // One publication authority: the source-issued image enters the same
        // generation metadata as the Physical checkpoint, never a second WAL.
        let previous_causal = self.causal_checkpoint416.clone();
        self.causal_checkpoint416 = effective_causal.cloned();
        let mut publication = PublicationAttempt::default();
        let stored_source: std::sync::Arc<dyn SourceIssuedCheckpointRows> = source.clone();
        let historical_stage1466 = match historical_certificate661.as_ref() {
            Some(NativeHistoricalCertificate1454::Verified(_, stage)) => *stage,
            _ => None,
        };
        let historical_capsule661 =
            historical_capsule661.map(|bytes| match historical_certificate661 {
                Some(NativeHistoricalCertificate1454::Verified(proof, _)) => {
                    HistoricalCheckpointPayload1455::Checked {
                        bytes,
                        sources: proof.take_source_map1455(),
                    }
                }
                _ => HistoricalCheckpointPayload1455::Unchecked(bytes),
            });
        let result = self.publish_checkpoint_generation457(
            head.id(),
            &specs,
            &recipes,
            &cores,
            None,
            hook,
            &mut publication,
            CheckpointAuthority::Rowless {
                semantic: head.clone(),
                physical: stored_source,
            },
            historical_capsule661,
            None,
            false,
            prepared_metadata,
            historical_stage1466,
            |directory, generation| {
                write_checkpoint_generation_source457(directory, generation, head, source.as_ref())
            },
        );
        if result.is_err() {
            if publication.requires_recovery_after_error() {
                self.poisoned = true;
            }
            self.physical_checkpoint = previous;
            self.causal_checkpoint416 = previous_causal;
        }
        result
    }

    pub fn compact_obsolete_generations(&mut self) -> Result<(), DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        if self.streaming_checkpoint.is_some() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "generation compaction is blocked by streaming checkpoint job",
            });
        }
        self.compact_obsolete_generations_with_hook(&mut NoStoreFault)
    }

    #[cfg(feature = "test-crash697")]
    pub fn test_compact_replay_cut_crash_h0004(
        &mut self,
        point: u8,
        marker: &std::path::Path,
    ) -> Result<(), DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        if self.streaming_checkpoint.is_some()
            || !(if self.backend.is_single_file() {
                (10..=20).contains(&point)
            } else {
                (7..=9).contains(&point)
            })
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "invalid replay-cut compaction crash fixture",
            });
        }
        self.compact_obsolete_generations_with_hook(
            &mut super::publication_protocol::TestCrashBarrier697 {
                target: point,
                marker,
            },
        )
    }

    fn compact_obsolete_generations_with_hook(
        &mut self,
        hook: &mut impl StoreFaultHook,
    ) -> Result<(), DurabilityError> {
        let mut compaction_io = OsSingleFileCompactionIo;
        self.compact_obsolete_generations_with_hook_and_io(hook, &mut compaction_io)
    }

    fn compact_obsolete_generations_with_hook_and_io(
        &mut self,
        hook: &mut impl StoreFaultHook,
        compaction_io: &mut impl SingleFileCompactionIo,
    ) -> Result<(), DurabilityError> {
        if !self.backend.capabilities().physical_compaction {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "durability backend does not support physical compaction",
            });
        }
        if self.backend.is_single_file()
            && !self
                .replication
                .unresolved_native_birth_generations966()
                .is_empty()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "single-file compaction cannot erase an unresolved native-born original source",
            });
        }
        let replay_pins = self.backend.replay_generation_pins_h0006()?;
        if self.backend.is_single_file() && !replay_pins.is_empty() {
            // A successful no-op, like a compaction with no reclaimable ranges.
            // The reader is not a writer reservation; rotation and appends are
            // still permitted. A later compaction after pin drop reclaims them.
            return Ok(());
        }
        let poison_on_error = self.backend.is_single_file();
        let mut pinned_historical_generations = self.pinned_historical_generations();
        pinned_historical_generations.extend(replay_pins);
        if !self.backend.is_single_file() {
            // The old checkpoint/CFNA bytes may still be read by an original
            // signed source, even after its remote inverse has been copied.
            // No source-owner release transaction exists yet. Until one does,
            // physical compaction must fail closed for these generations.
            pinned_historical_generations
                .extend(self.replication.unresolved_native_birth_generations966());
        }
        if self.backend.is_single_file() && !pinned_historical_generations.is_empty() {
            // Cold-open single-file stores serve canonical portable CPH1 directly
            // from section descriptors instead of duplicating full payload in RAM.
            // Such a section supersedes the anchor's original generation pin.
            let unresolved = self
                .historical_epoch_anchors
                .values()
                .filter(|anchor| pinned_historical_generations.contains(&anchor.generation))
                .map(|anchor| (anchor.effect_id, anchor.generation))
                .collect::<Vec<_>>();
            pinned_historical_generations.clear();
            pinned_historical_generations.extend(
                self.carrier_history_pins_h0018
                    .values()
                    .filter_map(|reference| reference.retained_generation1164()),
            );
            for (effect_id, generation) in unresolved {
                let source = self
                    .backend
                    .single_file_container()?
                    .read_portable_historical_epoch(effect_id)?;
                if let Some(bytes) = source {
                    let closure =
                        super::portable_history::PortableHistoricalEpochClosure::decode(&bytes)?;
                    if closure.effect_id != effect_id || closure.generation != generation {
                        return Err(DurabilityError::Protocol {
                            offset: 0,
                            reason: "portable single-file historical anchor does not match source",
                        });
                    }
                    if self
                        .revision_effect_frontiers
                        .get(&self.causal_coverage_root)
                        .is_some_and(|frontier| !frontier.is_empty())
                    {
                        if self.published_relative_root1046()? {
                            self.certify_boundary_normalized_closure_prefix1046(
                                &closure,
                                self.causal_coverage_root,
                            )?;
                        } else {
                            self.certify_boundary_normalized_closure746(
                                &closure,
                                self.causal_coverage_root,
                            )?;
                        }
                    }
                } else {
                    pinned_historical_generations.insert(generation);
                }
            }
        }
        let frontier = self
            .revision_effect_frontiers
            .get(&self.checkpoint.id())
            .cloned()
            .unwrap_or_default();
        let result = self.backend.compact_obsolete_generations(
            &mut self.wal,
            self.generation,
            self.checkpoint.id(),
            self.durable_head,
            &frontier,
            &pinned_historical_generations,
            hook,
            compaction_io,
        );
        if poison_on_error && result.is_err() {
            self.poisoned = true;
        }
        result
    }
}

#[cfg(test)]
impl DurableRevisionStore {
    pub(super) fn test_rotate_checkpoint_with_semantic_compiler_policy_and_hook(
        &mut self,
        revision: &Revision,
        policy: crate::DurableSemanticCompilerPolicy,
        hook: &mut impl StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.rotate_checkpoint_with_semantic_compiler_policy_and_hook(revision, policy, hook)
    }

    pub(super) fn test_rotate_checkpoint_with_fault_policy(
        &mut self,
        revision: &Revision,
        materialization_specs: &[DurableMaterializationSpec],
        physical_artifact_specs: &[DurablePhysicalArtifactSpec],
        artifact_cores: &[DurableArtifactCore],
        hook: &mut impl StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.rotate_checkpoint_with_fault_policy(
            revision,
            materialization_specs,
            physical_artifact_specs,
            artifact_cores,
            hook,
        )
    }

    pub(super) fn test_compact_obsolete_generations_with_hook(
        &mut self,
        hook: &mut impl StoreFaultHook,
    ) -> Result<(), DurabilityError> {
        self.compact_obsolete_generations_with_hook(hook)
    }

    pub(super) fn test_compact_obsolete_generations_with_io(
        &mut self,
        compaction_io: &mut impl SingleFileCompactionIo,
    ) -> Result<(), DurabilityError> {
        self.compact_obsolete_generations_with_hook_and_io(&mut NoStoreFault, compaction_io)
    }
}
