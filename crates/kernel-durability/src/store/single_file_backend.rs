use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use kernel_types::RevisionId;

use kernel_revision::{Revision, RowlessRevisionCandidate};
use kernel_semantics::SemanticRegistry;

use crate::checkpoint;
use crate::descriptor::{
    DurableArtifactCore, DurableMaterializationSpec, DurablePhysicalArtifactSpec,
    canonical_physical_artifact_specs,
};
use crate::domain::{DurableExternalFreshnessBinding, IdempotencyEpoch};
use crate::metadata;
use crate::realization::DurableFactorizedRealization;
use crate::replication::authority::{
    ReplicationAuthorityFrameSlice, ReplicationAuthorityFrameSource, ReplicationAuthorityJournal,
    ReplicationAuthoritySemanticSnapshot,
};
use crate::runtime::{DurabilityError, RecoveryScan};
use crate::single_file::{
    SingleFileContainer, SingleFileSectionInput, SingleFileSectionKind, SingleFileSectionSource,
};
use crate::storage_encryption::{StorageEncryption, StorageProtectionProfile};

use super::bootstrap::{PinnedNativeRuleRows, native_genesis_metadata1027};
use super::freshness::{
    ExternalFreshnessAuthority, ExternalFreshnessConfig, ExternalFreshnessState,
};
use super::prepared_capsule::{
    PreparedCutCapsule, decode_prepared_cut_capsule, encode_prepared_cut_capsule,
};
use super::prepared_lifecycle::PreparedTransactionLedger;
use super::prepared_metadata_h0009::{KnownLengthSectionH0009, PreparedMetadataH0009};
use super::recovery::{
    rebuild_semantic_registry, recover_canonical_state, recover_canonical_state_with_authority382,
    validate_replicated_authority,
};
use super::{
    CheckpointAuthority, DurableGenerationReceipt, DurableRevisionStore,
    SourceIssuedCheckpointLineage457, SourceIssuedCheckpointRows,
};

/// Unadmitted single-file checkpoint epoch. Metadata physical bytes and the
/// canonical checkpoint proposal are obtained from independent authenticated
/// sections of one pinned generation; neither is a self-certifying B1 owner.
#[derive(Debug)]
pub struct PublishedSingleFileCheckpointBootstrap555 {
    view: crate::SingleFileGenerationView,
    proposal: crate::CheckpointBootstrapProposal,
    metadata: metadata::DurableStoreMetadata,
    registry: SemanticRegistry,
}

impl PublishedSingleFileCheckpointBootstrap555 {
    pub fn proposal(&self) -> &crate::CheckpointBootstrapProposal {
        &self.proposal
    }
    pub fn checkpoint_generation558(&self) -> &crate::SingleFileGenerationView {
        &self.view
    }
    pub fn physical(&self) -> &crate::DurablePhysicalCheckpointImage {
        self.metadata
            .physical_checkpoint
            .as_ref()
            .expect("validated native bootstrap physical image")
    }
    pub fn recipes(&self) -> &[DurablePhysicalArtifactSpec] {
        &self.metadata.physical_artifacts
    }
    pub fn artifact_cores(&self) -> &[DurableArtifactCore] {
        &self.metadata.artifact_cores
    }
    pub fn registry(&self) -> &SemanticRegistry {
        &self.registry
    }
    pub fn causal_checkpoint416(&self) -> Option<&crate::DurableCausalCheckpoint416> {
        self.metadata.causal_checkpoint416.as_ref()
    }
    pub fn materializations(&self) -> &[DurableMaterializationSpec] {
        &self.metadata.materializations
    }

    /// Require exact membership in the independently decoded, pinned
    /// single-file generation before considering a historical row candidate.
    /// Persisted membership is not proof of the original issuer's honesty.
    pub fn certify_persisted_rowbearing_union767(
        &self,
        candidate: &crate::DurableCausalCheckpoint416,
    ) -> Result<usize, &'static str> {
        let persisted = self
            .causal_checkpoint416()
            .ok_or("published single-file has no causal checkpoint")?;
        if persisted != candidate || self.materializations().is_empty() {
            return Err("candidate differs from the published single-file causal image");
        }
        persisted.audit_rowbearing_bag_union766(
            self.physical(),
            self.materializations(),
            self.proposal.semantic_context(),
            &self.registry,
        )
    }

    /// A second opening rechecks the identical published generation and
    /// compares every logical cell, handle and Carrier birth against the
    /// independently recovered Physical/B1 candidate. Nothing is admitted
    /// merely because the proposal matches its own checkpoint bytes.
    pub fn verify_births555(
        &self,
        path: impl AsRef<Path>,
        encryption: &StorageEncryption,
        source: &dyn SourceIssuedCheckpointRows,
    ) -> Result<crate::SourceNativeBirthImage390, DurabilityError> {
        let mut container = SingleFileContainer::open_with_encryption(path, encryption)?;
        self.verify_pinned_births1029(&mut container, source)
    }

    fn verify_pinned_births1029(
        &self,
        container: &mut SingleFileContainer,
        source: &dyn SourceIssuedCheckpointRows,
    ) -> Result<crate::SourceNativeBirthImage390, DurabilityError> {
        if container.generation_view()? != self.view
            || source.source_revision() != self.proposal.revision()
            || source.semantic_context() != self.proposal.semantic_context()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "single-file native bootstrap epoch or generation switched",
            });
        }
        let verified = container.verify_source_native_births1074(
            source,
            &self.proposal,
            Some(&self.metadata),
        )?;
        if container.generation_view()? != self.view {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "single-file native bootstrap generation switched during scan",
            });
        }
        Ok(verified)
    }
}

/// Semantic rejection stays distinguishable from storage/lineage failure.
#[derive(Debug, PartialEq, Eq)]
pub enum NativeCheckpointCertificationError1072 {
    Durability(DurabilityError),
    Semantic(kernel_revision::RevisionError),
}

impl From<DurabilityError> for NativeCheckpointCertificationError1072 {
    fn from(error: DurabilityError) -> Self {
        Self::Durability(error)
    }
}

impl From<kernel_revision::RevisionError> for NativeCheckpointCertificationError1072 {
    fn from(error: kernel_revision::RevisionError) -> Self {
        Self::Semantic(error)
    }
}

impl NativeCheckpointCertificationError1072 {
    fn into_durability(self) -> DurabilityError {
        match self {
            Self::Durability(error) => error,
            Self::Semantic(_) => DurabilityError::Protocol {
                offset: 0,
                reason: "single-file source-native semantic checkpoint validation failed",
            },
        }
    }
}

/// Linear admission owner: the authenticated metadata/proposal and exclusive
/// container lock remain together until writable recovery consumes this session.
/// No path or encryption argument can select another container during handoff.
#[derive(Debug)]
pub struct SingleFileNativeAdmission1029 {
    container: SingleFileContainer,
    bootstrap: PublishedSingleFileCheckpointBootstrap555,
}

impl SingleFileNativeAdmission1029 {
    pub fn proposal(&self) -> &crate::CheckpointBootstrapProposal {
        self.bootstrap.proposal()
    }
    pub fn checkpoint_generation558(&self) -> &crate::SingleFileGenerationView {
        self.bootstrap.checkpoint_generation558()
    }
    pub fn physical(&self) -> &crate::DurablePhysicalCheckpointImage {
        self.bootstrap.physical()
    }
    pub fn recipes(&self) -> &[DurablePhysicalArtifactSpec] {
        self.bootstrap.recipes()
    }
    pub fn artifact_cores(&self) -> &[DurableArtifactCore] {
        self.bootstrap.artifact_cores()
    }
    pub fn registry(&self) -> &SemanticRegistry {
        self.bootstrap.registry()
    }
    pub fn causal_checkpoint416(&self) -> Option<&crate::DurableCausalCheckpoint416> {
        self.bootstrap.causal_checkpoint416()
    }
    pub fn materializations(&self) -> &[DurableMaterializationSpec] {
        self.bootstrap.materializations()
    }

    pub fn verify_births(
        &mut self,
        source: &dyn SourceIssuedCheckpointRows,
    ) -> Result<crate::SourceNativeBirthImage390, DurabilityError> {
        self.bootstrap
            .verify_pinned_births1029(&mut self.container, source)
    }

    /// Consume the pinned session and certify its final physical issuer before
    /// any journal recovery or runtime publication. The semantic basis is
    /// issued here, never accepted from a caller.
    pub fn certify1072(
        mut self,
        source: Arc<dyn SourceIssuedCheckpointLineage457>,
    ) -> Result<CertifiedSingleFileNativeAdmission1072, NativeCheckpointCertificationError1072>
    {
        let semantic = DurableRevisionStore::certify_single_file_native_basis1072(
            &mut self.container,
            &self.bootstrap.view,
            &self.bootstrap.metadata,
            &self.bootstrap.registry,
            Some(&self.bootstrap.proposal),
            source.as_ref(),
        )?;
        Ok(CertifiedSingleFileNativeAdmission1072 {
            admission: self,
            source,
            semantic,
        })
    }

    pub fn recover(
        self,
        source: Arc<dyn SourceIssuedCheckpointLineage457>,
        quiescent_backup: bool,
    ) -> Result<(DurableRevisionStore, RecoveryScan), DurabilityError> {
        self.certify1072(source)
            .map_err(NativeCheckpointCertificationError1072::into_durability)?
            .recover(quiescent_backup)
    }

    pub fn recover_serving(
        self,
        source: Arc<dyn SourceIssuedCheckpointLineage457>,
        quiescent_backup: bool,
    ) -> Result<
        (
            DurableRevisionStore,
            RecoveryScan,
            PublishedSingleFileNativeTail557,
        ),
        DurabilityError,
    > {
        self.certify1072(source)
            .map_err(NativeCheckpointCertificationError1072::into_durability)?
            .recover_serving(quiescent_backup)
    }
}

/// Private issuance binds the semantic basis, exact final issuer and original
/// locked generation. Neither the source nor the basis can be replaced.
#[derive(Debug)]
pub struct CertifiedSingleFileNativeAdmission1072 {
    admission: SingleFileNativeAdmission1029,
    source: Arc<dyn SourceIssuedCheckpointLineage457>,
    semantic: RowlessRevisionCandidate,
}

impl CertifiedSingleFileNativeAdmission1072 {
    pub fn semantic(&self) -> &RowlessRevisionCandidate {
        &self.semantic
    }
    /// A read-only identity check on the exact issuer retained by this
    /// consuming admission; it cannot issue or substitute a certificate.
    pub fn certifies_exact_source1084(
        &self,
        source: &Arc<dyn SourceIssuedCheckpointLineage457>,
    ) -> bool {
        Arc::ptr_eq(&self.source, source)
    }
    pub fn causal_checkpoint416(&self) -> Option<&crate::DurableCausalCheckpoint416> {
        self.admission.bootstrap.causal_checkpoint416()
    }

    fn recover_fresh1085(
        self,
        quiescent_backup: bool,
    ) -> Result<FreshSingleFileRecovery1085, DurabilityError> {
        let Self {
            admission:
                SingleFileNativeAdmission1029 {
                    container,
                    bootstrap,
                },
            source,
            semantic,
        } = self;
        DurableRevisionStore::recover_single_file_certified1072(
            container,
            bootstrap.view,
            bootstrap.metadata,
            semantic,
            source,
            quiescent_backup,
        )
    }

    pub fn recover(
        self,
        quiescent_backup: bool,
    ) -> Result<(DurableRevisionStore, RecoveryScan), DurabilityError> {
        self.recover_fresh1085(quiescent_backup)
            .map(FreshSingleFileRecovery1085::into_parts)
    }

    pub fn recover_serving(
        self,
        quiescent_backup: bool,
    ) -> Result<
        (
            DurableRevisionStore,
            RecoveryScan,
            PublishedSingleFileNativeTail557,
        ),
        DurabilityError,
    > {
        let coverage = self.admission.bootstrap.metadata.causal_coverage_root;
        let recipes = self.admission.bootstrap.metadata.physical_artifacts.clone();
        let view = self.admission.bootstrap.view.clone();
        let phase = cfmd_allocator::AllocationPhase::start("cold1059_single_store_recovery");
        let fresh = self.recover_fresh1085(quiescent_backup)?;
        drop(phase);
        let _phase = cfmd_allocator::AllocationPhase::start("cold1059_single_tail_certification");
        fresh.into_serving(&view, coverage, &recipes)
    }
}

/// The one freshly recovered store owns the exact causal maps validated by
/// recover_canonical_state_with_authority382. Neither map is exposed for
/// mutation until this private handoff is consumed. Replication admission
/// and retained-archive checks do not change either map.
struct FreshSingleFileRecovery1085 {
    store: DurableRevisionStore,
    scan: RecoveryScan,
}
impl FreshSingleFileRecovery1085 {
    fn into_parts(self) -> (DurableRevisionStore, RecoveryScan) {
        (self.store, self.scan)
    }
    fn into_serving(
        mut self,
        view: &crate::SingleFileGenerationView,
        coverage: Option<RevisionId>,
        recipes: &[DurablePhysicalArtifactSpec],
    ) -> Result<
        (
            DurableRevisionStore,
            RecoveryScan,
            PublishedSingleFileNativeTail557,
        ),
        DurabilityError,
    > {
        self.store
            .certify_single_file_checkpoint_generation558(view)?;
        let evidence = self
            .store
            .bind_validated_single_file_native_tail1085(&self.scan, coverage, recipes)?;
        Ok((self.store, self.scan, evidence))
    }
}

/// Authenticated receipt evidence for one already-opened single-file WAL
/// generation. A nonempty tail is rejected if the stored metadata omitted
/// its independent causal coverage root.
#[derive(Debug)]
pub struct PublishedSingleFileNativeTail557 {
    physical_artifacts: Vec<DurablePhysicalArtifactSpec>,
    receipts: BTreeMap<kernel_types::RevisionId, Arc<crate::DurableRevisionEffectRecord>>,
}

impl super::PublishedNativeReplayEvidence557 for PublishedSingleFileNativeTail557 {
    fn receipt(
        &self,
        target: kernel_types::RevisionId,
    ) -> Option<&Arc<crate::DurableRevisionEffectRecord>> {
        self.receipts.get(&target)
    }

    fn physical_artifact_specs(&self) -> &[DurablePhysicalArtifactSpec] {
        &self.physical_artifacts
    }
}

pub(super) struct RevisionSectionSource<'a>(pub(super) &'a Revision);

impl SingleFileSectionSource for RevisionSectionSource<'_> {
    fn plaintext_len(&self) -> Result<u64, DurabilityError> {
        checkpoint::encoded_revision_len(self.0).map_err(Into::into)
    }

    fn write_to(
        &self,
        emit: &mut dyn FnMut(&[u8]) -> Result<(), DurabilityError>,
    ) -> Result<(), DurabilityError> {
        checkpoint::stream_revision(self.0, emit)
    }
}

/// A canonical checkpoint section streamed from immutable Physical/B1.
/// No relation payload is ever materialized in a semantic Revision.
pub(super) struct SourceNativeRevisionSection550<'a> {
    pub(super) head: &'a RowlessRevisionCandidate,
    pub(super) source: &'a dyn super::SourceIssuedCheckpointLineage457,
}

impl SingleFileSectionSource for SourceNativeRevisionSection550<'_> {
    fn plaintext_len(&self) -> Result<u64, DurabilityError> {
        let mut len = 0_u64;
        checkpoint::stream_source_native_revision457(
            self.head.id(),
            self.head.semantic_context(),
            self.head.non_relation_view(),
            self.source,
            &mut |bytes| {
                len = len
                    .checked_add(
                        u64::try_from(bytes.len()).map_err(|_| DurabilityError::PayloadTooLarge)?,
                    )
                    .ok_or(DurabilityError::PayloadTooLarge)?;
                Ok(())
            },
        )?;
        Ok(len)
    }

    fn write_to(
        &self,
        emit: &mut dyn FnMut(&[u8]) -> Result<(), DurabilityError>,
    ) -> Result<(), DurabilityError> {
        checkpoint::stream_source_native_revision457(
            self.head.id(),
            self.head.semantic_context(),
            self.head.non_relation_view(),
            self.source,
            emit,
        )
    }
}

pub(super) struct CompactNativeRevisionSection1074<'a> {
    pub(super) head: &'a RowlessRevisionCandidate,
    pub(super) source: &'a dyn super::SourceIssuedCheckpointLineage457,
    pub(super) receipts: checkpoint::ReceiptIndex1074<'a>,
}

impl SingleFileSectionSource for CompactNativeRevisionSection1074<'_> {
    fn plaintext_len(&self) -> Result<u64, DurabilityError> {
        let mut len = 0_u64;
        self.write_to(&mut |bytes| {
            len = len
                .checked_add(
                    u64::try_from(bytes.len()).map_err(|_| DurabilityError::PayloadTooLarge)?,
                )
                .ok_or(DurabilityError::PayloadTooLarge)?;
            Ok(())
        })?;
        Ok(len)
    }
    fn write_to(
        &self,
        emit: &mut dyn FnMut(&[u8]) -> Result<(), DurabilityError>,
    ) -> Result<(), DurabilityError> {
        checkpoint::stream_compact_native1074(
            self.head.id(),
            self.head.semantic_context(),
            self.head.non_relation_view(),
            self.source,
            &self.receipts,
            emit,
        )
    }
}

/// A stage retains the original storage pin for its entire lifetime. The
/// native writer can append, but in-place relocation cannot overlap this image.
pub(super) struct PinnedSingleFileStageH0011 {
    pub(super) stage: crate::single_file::SingleFileStageH0011,
    pub(super) io: Option<super::ReplayCutPublicationIoH0009>,
    pub(super) _pin: super::backend::ReplayGenerationPinH0006,
}

pub(super) fn with_replay_stage_sections_h0011<T>(
    head: &RowlessRevisionCandidate,
    source: &dyn SourceIssuedCheckpointLineage457,
    plan: &PreparedMetadataH0009,
    operation: impl FnOnce(&[SingleFileSectionInput<'_>]) -> Result<T, DurabilityError>,
) -> Result<T, DurabilityError> {
    let checkpoint = CompactNativeRevisionSection1074 {
        head,
        source,
        receipts: checkpoint::ReceiptIndex1074::new(&plan.record().revision_effects)?,
    };
    let known = KnownLengthSectionH0009 {
        source: &checkpoint,
        len: plan.checkpoint_len.ok_or(DurabilityError::Protocol {
            offset: 0,
            reason: "single-file stage requires preflight checkpoint length",
        })?,
    };
    let capsule = encode_prepared_cut_capsule(&PreparedCutCapsule::default())?;
    let sections = [
        SingleFileSectionInput::streaming(SingleFileSectionKind::Checkpoint, 0, &known),
        SingleFileSectionInput::streaming(SingleFileSectionKind::Metadata, 0, plan),
        SingleFileSectionInput::bytes(SingleFileSectionKind::PreparedCapsule, 0, &capsule),
    ];
    operation(&sections)
}

pub(super) struct MetadataSectionSource<'a>(pub(super) &'a metadata::DurableStoreMetadata);

impl SingleFileSectionSource for MetadataSectionSource<'_> {
    fn plaintext_len(&self) -> Result<u64, DurabilityError> {
        metadata::encoded_len(self.0).map_err(Into::into)
    }

    fn write_to(
        &self,
        emit: &mut dyn FnMut(&[u8]) -> Result<(), DurabilityError>,
    ) -> Result<(), DurabilityError> {
        metadata::stream(self.0, emit)
    }
}

pub(super) struct FactorizedRealizationSectionSource<'a>(
    pub(super) &'a DurableFactorizedRealization,
);

impl SingleFileSectionSource for FactorizedRealizationSectionSource<'_> {
    fn plaintext_len(&self) -> Result<u64, DurabilityError> {
        self.0.encoded_len()
    }

    fn write_to(
        &self,
        emit: &mut dyn FnMut(&[u8]) -> Result<(), DurabilityError>,
    ) -> Result<(), DurabilityError> {
        self.0.stream(emit)
    }
}

#[derive(Clone, Copy)]
pub(super) struct SingleFileCheckpointAuthority<'a> {
    pub(super) revision: &'a Revision,
    pub(super) materialization_specs: &'a [DurableMaterializationSpec],
    pub(super) physical_artifact_specs: &'a [DurablePhysicalArtifactSpec],
    pub(super) artifact_cores: &'a [DurableArtifactCore],
    pub(super) physical_realization: Option<&'a DurableFactorizedRealization>,
    pub(super) portable_historical_epochs: &'a BTreeMap<kernel_change::RevisionEffectId, Vec<u8>>,
}

impl DurableRevisionStore {
    pub fn rewrap_single_file_database_master_key(
        &mut self,
        next: &StorageEncryption,
    ) -> Result<u64, DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }

        match (self.backend.protection_profile(), next.protection_profile()) {
            (
                StorageProtectionProfile::ExternalWrapped {
                    algorithm: source, ..
                },
                StorageProtectionProfile::ExternalWrapped {
                    algorithm: target, ..
                },
            ) if source == target => {}
            (
                StorageProtectionProfile::ExternalWrapped { .. },
                StorageProtectionProfile::ExternalWrapped { .. },
            ) => {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "database master key rewrap cannot change storage AEAD algorithm",
                });
            }
            (StorageProtectionProfile::ExternalWrapped { .. }, _) => {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "database master key rewrap requires wrapped provider encryption",
                });
            }
            _ => {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "database master key rewrap requires an existing wrapped-key store",
                });
            }
        }

        self.backend
            .single_file_container()?
            .rewrap_database_master_key(next)
            .inspect_err(|_| self.poisoned = true)
    }

    pub fn retire_previous_single_file_wrapped_key(
        &mut self,
        acknowledged_key_epoch: u64,
    ) -> Result<(), DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        self.backend
            .single_file_container()?
            .retire_previous_wrapped_key_slot(acknowledged_key_epoch)
            .inspect_err(|_| self.poisoned = true)
    }

    pub fn create_single_file(
        path: impl AsRef<Path>,
        base_revision: &Revision,
        registry: &SemanticRegistry,
    ) -> Result<Self, DurabilityError> {
        Self::create_single_file_with_materializations_physical_artifacts_and_cores(
            path,
            base_revision,
            &[],
            &[],
            &[],
            registry,
        )
    }

    pub fn create_single_file_with_encryption(
        path: impl AsRef<Path>,
        encryption: &StorageEncryption,
        base_revision: &Revision,
        registry: &SemanticRegistry,
    ) -> Result<Self, DurabilityError> {
        Self::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
            path,
            encryption,
            base_revision,
            &[],
            &[],
            &[],
            registry,
        )
    }

    pub fn create_single_file_with_materializations_and_physical_artifacts(
        path: impl AsRef<Path>,
        base_revision: &Revision,
        materialization_specs: &[DurableMaterializationSpec],
        physical_artifact_specs: &[DurablePhysicalArtifactSpec],
        registry: &SemanticRegistry,
    ) -> Result<Self, DurabilityError> {
        Self::create_single_file_with_materializations_physical_artifacts_and_cores(
            path,
            base_revision,
            materialization_specs,
            physical_artifact_specs,
            &[],
            registry,
        )
    }

    pub fn create_single_file_with_materializations_physical_artifacts_and_cores(
        path: impl AsRef<Path>,
        base_revision: &Revision,
        materialization_specs: &[DurableMaterializationSpec],
        physical_artifact_specs: &[DurablePhysicalArtifactSpec],
        artifact_cores: &[DurableArtifactCore],
        registry: &SemanticRegistry,
    ) -> Result<Self, DurabilityError> {
        Self::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
            path,
            &StorageEncryption::None,
            base_revision,
            materialization_specs,
            physical_artifact_specs,
            artifact_cores,
            registry,
        )
    }

    pub fn create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
        path: impl AsRef<Path>,
        encryption: &StorageEncryption,
        base_revision: &Revision,
        materialization_specs: &[DurableMaterializationSpec],
        physical_artifact_specs: &[DurablePhysicalArtifactSpec],
        artifact_cores: &[DurableArtifactCore],
        registry: &SemanticRegistry,
    ) -> Result<Self, DurabilityError> {
        Self::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores_and_freshness_binding(
            path,
            encryption,
            base_revision,
            materialization_specs,
            physical_artifact_specs,
            artifact_cores,
            registry,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores_and_freshness_binding(
        path: impl AsRef<Path>,
        encryption: &StorageEncryption,
        base_revision: &Revision,
        materialization_specs: &[DurableMaterializationSpec],
        physical_artifact_specs: &[DurablePhysicalArtifactSpec],
        artifact_cores: &[DurableArtifactCore],
        registry: &SemanticRegistry,
        external_freshness: Option<DurableExternalFreshnessBinding>,
    ) -> Result<Self, DurabilityError> {
        let path = path.as_ref().to_path_buf();
        let physical_artifact_specs = canonical_physical_artifact_specs(physical_artifact_specs);
        let causal_coverage_root = base_revision.id();
        let revision_effects = crate::store::CausalEffectsH0007::default();
        let revision_effect_frontiers: crate::store::CausalFrontiersH0007 =
            [(causal_coverage_root, BTreeSet::new())]
                .into_iter()
                .collect();
        let metadata_record = metadata::DurableStoreMetadata {
            external_freshness,
            current_idempotency_epoch: IdempotencyEpoch::ZERO,
            minimum_retry_epoch: IdempotencyEpoch::ZERO,
            materializations: materialization_specs.to_vec(),
            semantic_compiler_policy: crate::DurableSemanticCompilerPolicy::Legacy,
            physical_artifacts: physical_artifact_specs.clone(),
            artifact_cores: artifact_cores.to_vec(),
            migration_complements: Default::default(),
            historical_epoch_anchors: Default::default(),
            carrier_history_pins_h0018: Default::default(),
            committed_transactions: Default::default(),
            retired_retry_keys744: Default::default(),
            semantic_modules: registry
                .builtin_modules_for_context(base_revision.semantic_context())
                .map_err(|_| DurabilityError::Protocol {
                    offset: 0,
                    reason: "base revision requires unavailable semantic implementation",
                })?,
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
        let checkpoint_source = RevisionSectionSource(base_revision);
        let metadata_source = MetadataSectionSource(&metadata_record);
        let sections = [
            SingleFileSectionInput::streaming(
                SingleFileSectionKind::Checkpoint,
                0,
                &checkpoint_source,
            ),
            SingleFileSectionInput::streaming(SingleFileSectionKind::Metadata, 0, &metadata_source),
        ];
        let mut container =
            SingleFileContainer::create_with_encryption(&path, &sections, encryption)?;
        let (wal, scan) = container.open_native_journal_recovered(
            base_revision.id(),
            1,
            &BTreeSet::new(),
            &[],
        )?;
        debug_assert_eq!(scan.durable_revision(), base_revision.id());
        let replication = ReplicationAuthorityJournal::open_single_file(
            &path,
            &[],
            scan.replication_authority_frames(),
        )?;
        Ok(Self {
            backend: super::backend::DurabilityBackend::single_file(container),
            generation: 1,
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
            checkpoint_adoptions568: BTreeMap::new(),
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
            prepared_transactions: PreparedTransactionLedger::default(),
            streaming_checkpoint: None,
            external_freshness: None,
            poisoned: false,
            causal_history_reservations1089: std::sync::Arc::new(()),
        })
    }

    /// Create the first durable single-file generation from a certified Physical/B1
    /// source. This constructor never constructs or encodes a full Revision;
    /// both metadata and logical checkpoint are issued by the same pinned cut.
    /// Cold reconstruction of B1 itself remains an independent requirement.
    pub fn create_single_file_source_native553(
        path: impl AsRef<Path>,
        encryption: &StorageEncryption,
        head: &RowlessRevisionCandidate,
        source: Arc<dyn SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        registry: &SemanticRegistry,
    ) -> Result<Self, DurabilityError> {
        Self::create_single_file_source_native_with_artifact_cut613(
            path,
            encryption,
            head,
            source,
            physical,
            registry,
            &[],
            &[],
            &[],
        )
    }

    pub fn create_single_file_source_native_with_artifact_cut613(
        path: impl AsRef<Path>,
        encryption: &StorageEncryption,
        head: &RowlessRevisionCandidate,
        source: Arc<dyn SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        registry: &SemanticRegistry,
        materializations: &[DurableMaterializationSpec],
        recipes: &[DurablePhysicalArtifactSpec],
        cores: &[DurableArtifactCore],
    ) -> Result<Self, DurabilityError> {
        let metadata_record = native_genesis_metadata1027(
            head,
            source.as_ref(),
            physical,
            registry,
            materializations,
            recipes,
            cores,
        )?;
        let native_section = SourceNativeRevisionSection550 {
            head,
            source: source.as_ref(),
        };
        let metadata_section = MetadataSectionSource(&metadata_record);
        let sections = [
            SingleFileSectionInput::streaming(
                SingleFileSectionKind::Checkpoint,
                0,
                &native_section,
            ),
            SingleFileSectionInput::streaming(
                SingleFileSectionKind::Metadata,
                0,
                &metadata_section,
            ),
        ];
        let path = path.as_ref();
        let container = SingleFileContainer::create_with_encryption(path, &sections, encryption)?;
        let (store, scan) = Self::recover_single_file_source_native1027(container, source, false)?;
        if store.generation != 1
            || store.durable_head != head.id()
            || scan.durable_revision() != head.id()
            || !scan.committed().is_empty()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native single-file genesis journal failed independent reopen",
            });
        }
        Ok(store)
    }

    /// Derived from the already committed WAL decision; the certificate only
    /// pins causal IDs across WAL compaction, never authorizes another apply.
    pub(super) fn certify_checkpoint_remote_adoptions568(&self) -> Result<(), DurabilityError> {
        for (revision, local_frontier) in &self.revision_effect_frontiers {
            let Some(remote_frontier) = self.replication.revision_frontier(*revision) else {
                continue;
            };
            if local_frontier.len() != 1 || remote_frontier.len() != 1 {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "adoption checkpoint has ambiguous local or remote frontier",
                });
            }
            let remote = *remote_frontier.iter().next().unwrap();
            let local = *local_frontier.iter().next().unwrap();
            let Some(certificate) = self.checkpoint_adoptions568.get(&remote) else {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "remote adoption has no committed checkpoint certificate",
                });
            };
            let Some(effect) = self.revision_effects.get(&local) else {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "checkpoint adoption has no local causal effect",
                });
            };
            let Some(envelope) = self.replication.effect_envelope1044(remote) else {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "checkpoint adoption has no remote authority",
                });
            };
            if certificate.local_effect != local
                || certificate.target_revision != *revision
                || certificate.branch != envelope.branch
                || self.replication.effect_stage(remote)
                    != Some(crate::replication::ReplicationEffectStage::Published)
                || envelope.effect.source_revision != effect.source_revision
                || envelope.effect.target_revision != effect.target_revision
                || envelope.effect.intent != effect.intent
                || envelope.effect.change.canonical_causal_projection()
                    != effect.change.canonical_causal_projection()
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "adoption checkpoint causal and replication certificates differ",
                });
            }
        }
        Ok(())
    }

    #[must_use]
    pub const fn is_single_file(&self) -> bool {
        self.backend.is_single_file()
    }

    /// Publish a single-file generation from one independently pinned B1 head.
    /// Reuses the existing WAL seal, section framing, replication journal, and
    /// atomic root publication. A disk checkpoint cannot issue its own B1 trust.
    pub fn rotate_single_file_source_native554(
        &mut self,
        head: &RowlessRevisionCandidate,
        source: Arc<dyn SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.rotate_single_file_source_native_with_hook554(
            head,
            source,
            physical,
            &mut super::publication_protocol::NoStoreFault,
        )
    }

    /// Publish a rowless single-file generation with an exact B1-issued causal
    /// image, using the ordinary atomic single-file publication and WAL seal.
    pub fn rotate_single_file_source_native_with_causal572(
        &mut self,
        head: &RowlessRevisionCandidate,
        source: Arc<dyn SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        causal: Option<&crate::DurableCausalCheckpoint416>,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.rotate_single_file_source_native_inner572(
            head,
            source,
            physical,
            causal,
            None,
            None,
            &mut super::publication_protocol::NoStoreFault,
        )
    }

    pub(super) fn rotate_single_file_source_native_with_hook554(
        &mut self,
        head: &RowlessRevisionCandidate,
        source: Arc<dyn SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        hook: &mut impl super::publication_protocol::StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.rotate_single_file_source_native_inner572(
            head, source, physical, None, None, None, hook,
        )
    }

    pub(super) fn rotate_single_file_source_native_inner572(
        &mut self,
        head: &RowlessRevisionCandidate,
        source: Arc<dyn SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        issued_causal: Option<&crate::DurableCausalCheckpoint416>,
        staged_relation_archive: Option<super::portable_history::EarlySourceArchive1028>,
        prepared_metadata: Option<&mut PreparedMetadataH0009>,
        hook: &mut impl super::publication_protocol::StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        if self.poisoned
            || self.streaming_checkpoint.is_some()
            || !self.backend.is_single_file()
            || head.id() != self.durable_head
            || source.source_revision() != head.id()
            || source.semantic_context() != head.semantic_context()
            || physical.revision != head.id()
            || physical.schema_revision != head.semantic_context().schema.revision
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native single-file rotation requires exact stable Physical/B1 head",
            });
        }
        if self.checkpoint_realization.is_some()
            || self.external_freshness.is_some()
            || (self.early_source687.is_some()
                && !self.published_relative_root1046()?
                && !self.finite_relation_history1048()
                && !self.portable_relation_archive1049()
                && !self.initial_mixed_archive1225()
                && self.historical_epoch_anchors.is_empty())
            || (self.historical_epoch_anchors.is_empty()
                && (!self.portable_historical_epochs.is_empty()
                    || !self.migration_complements.is_empty()))
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native single-file rotation requires separate history/freshness certification",
            });
        }
        // Mixed history before the first schema cut is not a relation-only
        // archive. Admit only the dedicated mixed transcript predicate, then
        // independently certify its existing source before issuing the successor.
        if self.initial_mixed_archive1225() {
            self.certify_retained_initial_mixed_archive1225()?;
        }
        // Carry the exact persistent registry; physical GC retains its generations.
        let issued_history = self.issue_durable_historical_epoch_closures659()?;
        if let Some(archive) = &staged_relation_archive {
            if self.early_source687.is_some() || !issued_history.is_empty() {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "initial relation cut cannot replace existing historical authority",
                });
            }
            archive.visit_closures1028(|closure| {
                if closure.metadata.revision_effects != self.revision_effects
                    || closure.metadata.revision_effect_frontiers != self.revision_effect_frontiers
                    || closure.metadata.committed_transactions != self.committed_transactions
                {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "staged relation archive differs from projected authority",
                    });
                }
                self.certify_relation_archive1046(closure, self.durable_head)
            })?;
        } else {
            self.certify_retained_historical_source_closure_at1046(
                true,
                Some(&issued_history),
                None,
            )?;
        }
        if issued_history.len() != self.historical_epoch_anchors.len()
            || issued_history
                .keys()
                .any(|effect| !self.historical_epoch_anchors.contains_key(effect))
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native single-file history is not covered by committed source anchors",
            });
        }
        for (effect, bytes) in &issued_history {
            let closure = super::portable_history::PortableHistoricalEpochClosure::decode(bytes)?;
            if closure.effect_id != *effect
                || self
                    .historical_epoch_anchors
                    .get(effect)
                    .is_none_or(|anchor| anchor.generation != closure.generation)
                || closure.encode()? != *bytes
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "native single-file historical closure differs from pinned source",
                });
            }
        }
        if let Some(plan) = prepared_metadata.as_deref() {
            plan.verified_payload1167()?.certify_candidate(
                head,
                &source,
                physical,
                issued_causal,
            )?;
        }
        let requires_causal = self.materialization_specs.iter().any(|spec| {
            crate::DurableCausalCheckpoint416::requires_output_image_for_query416(
                &spec.query,
                head.semantic_context(),
            )
        });
        if requires_causal || self.causal_checkpoint416.is_some() || issued_causal.is_some() {
            let causal = issued_causal.ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "native single-file derived cut lacks source-issued causal checkpoint",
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
        self.certify_checkpoint_remote_adoptions568()?;
        if prepared_metadata.is_none() {
            physical
                .validate()
                .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
            source.certify_lineage457()?;
            source.certify_physical_image457(physical)?;
            source.certify_artifact_cut458(&self.physical_artifact_specs, &self.artifact_cores)?;
            let _validated = RowlessRevisionCandidate::build_checkpoint_from_admitted_source(
                head.id(),
                head.semantic_context(),
                &self.semantic_registry,
                head.clone_non_relation_state(),
                &PinnedNativeRuleRows(source.as_ref()),
            )
            .map_err(|_| DurabilityError::Protocol {
                offset: 0,
                reason: "native single-file rotation semantic checkpoint validation failed",
            })?;
        }
        let replay_cut_h0001 = self.replay_cut_for_publication_with_plan1167(
            head.id(),
            head.semantic_context().revision(),
            issued_causal,
            &self.materialization_specs,
            prepared_metadata.as_deref(),
        )?;
        if self.replay_cut_h0001.is_some()
            && replay_cut_h0001.is_none()
            && staged_relation_archive.is_none()
            && self.early_source687.is_none()
            && !self.finite_relation_history1048()
            && !self.archive_replay_source_h0002()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native successor requires replay-cut renewal or retained archive",
            });
        }
        let early_source687 = if self.replay_cut_releases_source_h0001(head.id()) {
            None
        } else if let Some(archive) = staged_relation_archive {
            Some(archive)
        } else if self.early_source687.is_some()
            || self.finite_relation_history1048()
            || self.archive_replay_source_h0002()
            || self.initial_mixed_archive1225()
        {
            let archive = self.issue_early_source687()?;
            if self.finite_relation_history1048() || self.portable_relation_archive1049() {
                if let Some(archive) = &archive {
                    archive.visit_closures1028(|source| {
                        self.certify_relation_archive1046(source, self.durable_head)
                    })?;
                }
            }
            if issued_history.is_empty() {
                self.certify_retained_publication_sources747(
                    archive
                        .as_ref()
                        .map(super::portable_history::EarlySourceArchive1028::frames),
                    None,
                )?;
            } else if archive
                .as_ref()
                .map(super::portable_history::EarlySourceArchive1028::frames)
                != self
                    .early_source687
                    .as_ref()
                    .map(super::portable_history::EarlySourceArchive1028::frames)
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "migration rotation cannot replace normalized relation history",
                });
            }
            archive
        } else {
            None
        };
        self.certify_canonical_boundary_pins1164(early_source687.as_ref())?;
        self.certify_replay_transfer_h0003(replay_cut_h0001, early_source687.as_ref())?;
        let ordinary_metadata = if prepared_metadata.is_none() {
            Some(metadata::DurableStoreMetadata {
                external_freshness: None,
                current_idempotency_epoch: self.current_idempotency_epoch,
                minimum_retry_epoch: self.minimum_retry_epoch,
                materializations: self.materialization_specs.clone(),
                semantic_compiler_policy: self.semantic_compiler_policy,
                physical_artifacts: self.physical_artifact_specs.clone(),
                artifact_cores: self.artifact_cores.clone(),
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
                checkpoint_realization: None,
                physical_checkpoint: Some(physical.clone()),
                causal_checkpoint416: issued_causal.cloned(),
                checkpoint_adoptions568: self.checkpoint_adoptions568.clone(),
                historical_generation_capsule660: None,
                early_source687: early_source687
                    .as_ref()
                    .map(super::portable_history::EarlySourceArchive1028::shared_bytes),
                retained_portable_checkpoint817: None,
                fork_birth_parent845: self.fork_birth_parent845.clone(),
                replay_cut_h0001,
            })
        } else {
            None
        };
        let metadata_record = prepared_metadata
            .as_deref()
            .map(PreparedMetadataH0009::record)
            .or(ordinary_metadata.as_ref())
            .expect("one metadata source");
        let checkpoint_section = CompactNativeRevisionSection1074 {
            head,
            source: source.as_ref(),
            receipts: checkpoint::ReceiptIndex1074::new(&metadata_record.revision_effects)?,
        };
        let metadata_section = MetadataSectionSource(metadata_record);
        let cached_checkpoint = prepared_metadata
            .as_deref()
            .and_then(|plan| plan.checkpoint_len)
            .map(|len| KnownLengthSectionH0009 {
                source: &checkpoint_section,
                len,
            });
        let checkpoint_stream: &dyn SingleFileSectionSource = cached_checkpoint
            .as_ref()
            .map(|source| source as &dyn SingleFileSectionSource)
            .unwrap_or(&checkpoint_section);
        let metadata_stream: &dyn SingleFileSectionSource = prepared_metadata
            .as_deref()
            .map(|source| source as &dyn SingleFileSectionSource)
            .unwrap_or(&metadata_section);
        let prepared_capsule = PreparedCutCapsule::from_prepared_transactions(
            &self.prepared_transactions,
            self.durable_head,
        );
        let prepared_bytes = encode_prepared_cut_capsule(&prepared_capsule)?;
        let replication_frames = self
            .replication
            .single_file_live_frames_prefix(self.replication.single_file_live_frame_count())?;
        let frame_source = ReplicationAuthorityFrameSlice::new(replication_frames);
        let mut sections = vec![
            SingleFileSectionInput::streaming(
                SingleFileSectionKind::Checkpoint,
                0,
                checkpoint_stream,
            ),
            SingleFileSectionInput::streaming(SingleFileSectionKind::Metadata, 0, metadata_stream),
            SingleFileSectionInput::bytes(
                SingleFileSectionKind::PreparedCapsule,
                0,
                &prepared_bytes,
            ),
        ];
        let history_descriptors = issued_history
            .keys()
            .map(|effect| effect.0.to_le_bytes())
            .collect::<Vec<_>>();
        for (ordinal, ((_, bytes), descriptor)) in
            issued_history.iter().zip(&history_descriptors).enumerate()
        {
            let ordinal = u32::try_from(ordinal).map_err(|_| DurabilityError::PayloadTooLarge)?;
            sections.push(SingleFileSectionInput::bytes(
                SingleFileSectionKind::PortableHistoricalEpochDescriptor,
                ordinal,
                descriptor,
            ));
            sections.push(SingleFileSectionInput::bytes(
                SingleFileSectionKind::PortableHistoricalEpoch,
                ordinal,
                bytes,
            ));
        }
        let retained_carrier_generations = self
            .carrier_history_pins_h0018
            .values()
            .filter_map(|pin| pin.retained_generation1164())
            .collect::<BTreeSet<_>>();
        let archive_outgoing = retained_carrier_generations
            .contains(&self.generation)
            .then_some(crate::single_file::HistoricalGenerationArchive {
                generation: self.generation,
                checkpoint_revision: self.checkpoint.id(),
                durable_head: self.durable_head,
            });
        let container = self.backend.single_file_container()?;
        let wal = self.wal.native_mut().ok_or(DurabilityError::Protocol {
            offset: 0,
            reason: "SingleFile rotation requires its native CFNA issuer",
        })?;
        let mut publication_hook = |point| {
            hook.hit(super::publication_protocol::StoreFaultPoint::SingleFileCheckpoint(point))
        };
        let view = if let Some(plan) = prepared_metadata.as_deref() {
            let stage = plan
                .single_file_stage_h0011
                .as_ref()
                .ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "verified single-file cut requires its synchronized native stage",
                })?;
            if !prepared_capsule.is_empty()
                || !issued_history.is_empty()
                || !replication_frames.is_empty()
                || early_source687.is_some()
                || replay_cut_h0001.is_none()
                || !retained_carrier_generations.is_empty()
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "checkpoint stage cannot omit retained authority",
                });
            }
            container.publish_checkpoint_stage_h0011(wal, &stage.stage, &mut publication_hook)
        } else {
            container.publish_generation_after_active_causal(
                wal,
                &sections,
                &frame_source,
                archive_outgoing,
                &retained_carrier_generations,
                &BTreeSet::new(),
                &mut publication_hook,
            )
        }
        .inspect_err(|_| self.poisoned = true)?;
        let frontier = self
            .revision_effect_frontiers
            .get(&head.id())
            .cloned()
            .unwrap_or_default();
        let (wal, scan) = container
            .open_native_journal_recovered(
                head.id(),
                view.journal_first_lsn,
                &frontier,
                &prepared_capsule.scan_seeds(),
            )
            .inspect_err(|_| self.poisoned = true)?;
        if scan.durable_revision() != head.id() || !scan.committed().is_empty() {
            self.poisoned = true;
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native single-file rotation reopened inconsistent published WAL",
            });
        }
        self.generation = view.generation;
        self.checkpoint = CheckpointAuthority::Rowless {
            semantic: head.clone(),
            physical: source,
        };
        self.physical_checkpoint = Some(physical.clone());
        self.causal_checkpoint416 = issued_causal.cloned();
        self.replay_cut_h0001 = replay_cut_h0001;
        self.portable_historical_epochs = issued_history.into();
        self.early_source687 = early_source687;
        self.wal = wal.into();
        self.replication.reset_single_file_generation();
        self.prepared_transactions
            .retain_published_generation(view.journal_first_lsn, prepared_capsule.prepare_lsns());
        Ok(DurableGenerationReceipt {
            generation: view.generation,
            base_revision: head.id(),
        })
    }

    pub(super) fn publish_partial_single_file_h0017(
        &mut self,
        boundary: &RowlessRevisionCandidate,
        source: Arc<dyn SourceIssuedCheckpointLineage457>,
        suffix: &RecoveryScan,
        hook: &mut impl super::publication_protocol::StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.certify_normalized_generation_causal_closure812(boundary.id(), suffix)?;
        let metadata_record = metadata::DurableStoreMetadata {
            external_freshness: None,
            current_idempotency_epoch: self.current_idempotency_epoch,
            minimum_retry_epoch: self.minimum_retry_epoch,
            materializations: self.materialization_specs.clone(),
            semantic_compiler_policy: self.semantic_compiler_policy,
            physical_artifacts: self.physical_artifact_specs.clone(),
            artifact_cores: self.artifact_cores.clone(),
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
            checkpoint_realization: None,
            physical_checkpoint: self.physical_checkpoint.clone(),
            causal_checkpoint416: self.causal_checkpoint416.clone(),
            checkpoint_adoptions568: self.checkpoint_adoptions568.clone(),
            historical_generation_capsule660: None,
            early_source687: None,
            retained_portable_checkpoint817: None,
            fork_birth_parent845: self.fork_birth_parent845.clone(),
            replay_cut_h0001: self.replay_cut_h0001,
        };
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "partial single-file cut lacks exact verified boundary",
        };
        let proof = metadata_record
            .replay_cut_h0001
            .as_ref()
            .ok_or_else(invalid)?;
        if !proof.is_partial_h0016() || proof.source_generation() != self.generation {
            return Err(invalid());
        }
        proof
            .verify_metadata(&metadata_record)
            .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
        let frontier = self
            .revision_effect_frontiers
            .get(&boundary.id())
            .cloned()
            .ok_or_else(invalid)?;
        let checkpoint = CompactNativeRevisionSection1074 {
            head: boundary,
            source: source.as_ref(),
            receipts: checkpoint::ReceiptIndex1074::new(&metadata_record.revision_effects)?,
        };
        let metadata_source = MetadataSectionSource(&metadata_record);
        let capsule = encode_prepared_cut_capsule(&PreparedCutCapsule::default())?;
        let sections = [
            SingleFileSectionInput::streaming(SingleFileSectionKind::Checkpoint, 0, &checkpoint),
            SingleFileSectionInput::streaming(SingleFileSectionKind::Metadata, 0, &metadata_source),
            SingleFileSectionInput::bytes(SingleFileSectionKind::PreparedCapsule, 0, &capsule),
        ];
        let frames = self
            .replication
            .single_file_live_frames_prefix(self.replication.single_file_live_frame_count())?;
        if !frames.is_empty() {
            return Err(invalid());
        }
        let frame_source = ReplicationAuthorityFrameSlice::new(frames);
        let retained_carrier_generations = self
            .carrier_history_pins_h0018
            .values()
            .filter_map(|pin| pin.retained_generation1164())
            .collect::<BTreeSet<_>>();
        let archive_outgoing = retained_carrier_generations
            .contains(&self.generation)
            .then_some(crate::single_file::HistoricalGenerationArchive {
                generation: self.generation,
                checkpoint_revision: self.checkpoint.id(),
                durable_head: self.durable_head,
            });
        let container = self.backend.single_file_container()?;
        let view = container
            .publish_generation_with_native_suffix_h0017(
                self.wal.native_ref().ok_or_else(invalid)?,
                crate::single_file::NativePublicationSuffixH0017::Reissue {
                    expected: suffix,
                    effects: &self.revision_effects,
                    frontier: &frontier,
                },
                &sections,
                &frame_source,
                archive_outgoing,
                &retained_carrier_generations,
                &BTreeSet::new(),
                &mut |point| {
                    hook.hit(
                        super::publication_protocol::StoreFaultPoint::SingleFileCheckpoint(point),
                    )
                },
            )
            .inspect_err(|_| self.poisoned = true)?;
        let (wal, scan) = container
            .open_native_journal_recovered(boundary.id(), view.journal_first_lsn, &frontier, &[])
            .inspect_err(|_| self.poisoned = true)?;
        if scan.durable_revision() != self.durable_head
            || Some(scan.next_lsn()) != view.sealed_journal_next_lsn
            || scan.committed().len() != suffix.committed().len()
            || scan
                .committed()
                .iter()
                .zip(suffix.committed())
                .any(|(a, b)| a.descriptor != b.descriptor)
            || scan.committed_transactions() != suffix.committed_transactions()
        {
            self.poisoned = true;
            return Err(invalid());
        }
        self.generation = view.generation;
        self.checkpoint = CheckpointAuthority::Rowless {
            semantic: boundary.clone(),
            physical: source,
        };
        self.wal = wal.into();
        self.replication.reset_single_file_generation();
        Ok(DurableGenerationReceipt {
            generation: view.generation,
            base_revision: boundary.id(),
        })
    }

    /// Construct a clean independent single-file backup from the exact current
    /// source-issued head. This bounded path admits only a fully portable cut:
    /// outstanding prepares, replica authority and migration anchors cannot
    /// be silently discarded. Portable relation history is copied with the exact
    /// current cut; unsupported historical owners still reject before staging.
    pub fn stage_quiescent_source_native_backup613(
        &self,
        path: impl AsRef<Path>,
        encryption: &StorageEncryption,
        head: &RowlessRevisionCandidate,
        source: Arc<dyn SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        causal: Option<&crate::DurableCausalCheckpoint416>,
    ) -> Result<RevisionId, DurabilityError> {
        self.require_no_carrier_history_pins_h0018()?;
        let reject = || DurabilityError::Protocol {
            offset: 0,
            reason: "native backup source requires separately certified historical/derived authority",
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
            || (self.retained_portable_checkpoint817.is_some()
                && (!self.portable_relation_archive1049() || !self.published_relation_cut1046()?))
            || (self.early_source687.is_some() && !self.portable_relation_archive1049())
            || self.fork_birth_parent845.is_some()
            || !self.prepared_transactions.is_empty()
            || !self.checkpoint_adoptions568.is_empty()
        {
            return Err(reject());
        }
        if !self
            .backend
            .protection_profile()
            .accepts_target(encryption.protection_profile())
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native backup would weaken source encryption floor",
            });
        }
        let requires_causal = self.materialization_specs.iter().any(|spec| {
            crate::DurableCausalCheckpoint416::requires_output_image_for_query416(
                &spec.query,
                head.semantic_context(),
            )
        });
        if requires_causal || self.causal_checkpoint416.is_some() || causal.is_some() {
            let issued = causal.ok_or_else(reject)?;
            issued
                .certify_required_coverage416(
                    physical,
                    &self.materialization_specs,
                    head.semantic_context(),
                )
                .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
            if self
                .causal_checkpoint416
                .as_ref()
                .is_some_and(|previous| previous.revision == head.id() && previous != issued)
            {
                return Err(reject());
            }
        }
        let mut metadata_record = native_genesis_metadata1027(
            head,
            source.as_ref(),
            physical,
            &self.semantic_registry,
            &self.materialization_specs,
            &self.physical_artifact_specs,
            &self.artifact_cores,
        )?;
        let expected_replication = ReplicationAuthoritySemanticSnapshot::capture(&self.replication);
        let empty_replication = ReplicationAuthorityJournal::open_single_file(
            "native-backup-empty-authority",
            &[],
            &[],
        )?;
        if expected_replication != ReplicationAuthoritySemanticSnapshot::capture(&empty_replication)
        {
            return Err(reject());
        }
        metadata_record.semantic_compiler_policy = self.semantic_compiler_policy;
        metadata_record.semantic_modules = self.semantic_registry.builtin_module_specs();
        metadata_record.current_idempotency_epoch = self.current_idempotency_epoch;
        metadata_record.minimum_retry_epoch = self.minimum_retry_epoch;
        metadata_record
            .committed_transactions
            .clone_from(&self.committed_transactions);
        metadata_record
            .retired_retry_keys744
            .clone_from(&self.retired_retry_keys744);
        metadata_record.next_revision_effect_id = self.next_revision_effect_id;
        metadata_record.causal_coverage_root = Some(self.causal_coverage_root);
        metadata_record
            .revision_effects
            .clone_from(&self.revision_effects);
        metadata_record
            .revision_effect_frontiers
            .clone_from(&self.revision_effect_frontiers);
        metadata_record.causal_checkpoint416 = causal.cloned();
        let proof = self.replay_cut_for_publication_h0001(
            head.id(),
            head.semantic_context().revision(),
            causal,
            &self.materialization_specs,
        )?;
        if let Some(proof) = proof.as_ref() {
            // Transfer an already committed proof, not a rehashed candidate.
            let original = self.current_persisted_material1047()?;
            if original.replay_cut_authority_h0001() != Some(proof) {
                return Err(reject());
            }
            original
                .certify_replay_cut_h0001(causal.ok_or_else(reject)?)
                .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
        }
        metadata_record.replay_cut_h0001 = proof;
        let archive = if self.retained_portable_checkpoint817.is_some()
            || self.early_source687.is_some()
            || self.finite_relation_history1048()
            || self.archive_replay_source_h0002()
        {
            if !self.portable_relation_archive1049() {
                return Err(reject());
            }
            let archive = self.issue_early_source687()?.ok_or_else(reject)?;
            archive.visit_closures1028(|closure| {
                self.certify_relation_archive1046(closure, head.id())
            })?;
            Some(archive)
        } else {
            None
        };
        self.certify_replay_transfer_h0003(proof, archive.as_ref())?;
        let early_source = archive
            .as_ref()
            .map(super::portable_history::EarlySourceArchive1028::shared_bytes);
        metadata_record.early_source687 = early_source.clone();
        // The archive's generation coordinates and proof bytes are immutable.
        // A new operational root may start above the last original source;
        // sequence=1 does not imply generation=1 for a portable copy.
        let mut initial_generation = 1;
        if proof.is_some() {
            initial_generation = self.generation;
        }
        if let Some(archive) = &archive {
            initial_generation = initial_generation.max(
                archive
                    .last_generation_h0003()?
                    .checked_add(1)
                    .ok_or(DurabilityError::LsnExhausted)?,
            );
        }
        let path = path.as_ref();
        if path.exists() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native backup destination already exists",
            });
        }
        let staging = super::persistence_image::PrivateForkBirth844::new(path)?;
        let checkpoint = CompactNativeRevisionSection1074 {
            head,
            source: source.as_ref(),
            receipts: checkpoint::ReceiptIndex1074::new(&metadata_record.revision_effects)?,
        };
        let metadata_section = MetadataSectionSource(&metadata_record);
        let sections = [
            SingleFileSectionInput::streaming(SingleFileSectionKind::Checkpoint, 0, &checkpoint),
            SingleFileSectionInput::streaming(
                SingleFileSectionKind::Metadata,
                0,
                &metadata_section,
            ),
        ];
        let container = SingleFileContainer::create_with_encryption_at_generation_h0003(
            staging.path(),
            &sections,
            encryption,
            initial_generation,
        )?;
        // Construct the only native WAL under the private name before cold verification.
        let (staged, _) =
            Self::recover_single_file_source_native1027(container, source.clone(), false)?;
        drop(staged);
        let (reopened, scan) =
            Self::open_single_file_source_native_backup1027(staging.path(), encryption, source)?;
        if reopened.generation != initial_generation
            || scan.durable_revision() != head.id()
            || reopened.durable_head != head.id()
            || reopened.committed_transactions != self.committed_transactions
            || reopened.retired_retry_keys744 != self.retired_retry_keys744
            || reopened.current_idempotency_epoch != self.current_idempotency_epoch
            || reopened.minimum_retry_epoch != self.minimum_retry_epoch
            || reopened.causal_coverage_root != self.causal_coverage_root
            || reopened.next_revision_effect_id != self.next_revision_effect_id
            || reopened.revision_effects != self.revision_effects
            || reopened.revision_effect_frontiers != self.revision_effect_frontiers
            || reopened.physical_checkpoint.as_ref() != Some(physical)
            || reopened.causal_checkpoint416.as_ref() != causal
            || reopened.replay_cut_h0001 != proof
            || reopened
                .early_source687
                .as_ref()
                .map(super::portable_history::EarlySourceArchive1028::frames)
                != early_source.as_ref()
            || reopened.materialization_specs != self.materialization_specs
            || reopened.semantic_compiler_policy != self.semantic_compiler_policy
            || reopened.physical_artifact_specs != self.physical_artifact_specs
            || reopened.artifact_cores != self.artifact_cores
            || ReplicationAuthoritySemanticSnapshot::capture(&reopened.replication)
                != expected_replication
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native backup failed exact independent reopen verification",
            });
        }
        drop(reopened);
        staging.publish(path)?;
        Ok(head.id())
    }

    #[cfg(feature = "test-crash697")]
    pub fn test_write_replay_import_fixture_h0003(
        &self,
        path: &Path,
        encryption: &StorageEncryption,
        candidate: Option<&crate::DurableCausalCheckpoint416>,
    ) -> Result<(), DurabilityError> {
        self.test_write_replay_import_specs_h0004(path, encryption, candidate, None)
    }

    #[cfg(feature = "test-crash697")]
    pub fn test_write_replay_import_specs_h0004(
        &self,
        path: &Path,
        encryption: &StorageEncryption,
        candidate: Option<&crate::DurableCausalCheckpoint416>,
        specs: Option<&[crate::DurableMaterializationSpec]>,
    ) -> Result<(), DurabilityError> {
        let original = self.current_persisted_material1047()?;
        if original.checkpoint().id() != self.durable_head
            || !original.recovery_scan().committed().is_empty()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "hostile fixture requires a quiescent cut",
            });
        }
        let mut metadata = original.metadata().clone();
        metadata.causal_checkpoint416 = candidate.cloned();
        if let Some(specs) = specs {
            metadata.materializations = specs.to_vec();
        }
        let checkpoint = RevisionSectionSource(original.checkpoint());
        let metadata = metadata::encode_hostile_replay_fixture_h0003(&metadata)?;
        let sections = [
            SingleFileSectionInput::streaming(SingleFileSectionKind::Checkpoint, 0, &checkpoint),
            SingleFileSectionInput::bytes(SingleFileSectionKind::Metadata, 0, &metadata),
        ];
        // Test-only writer intentionally bypasses publication certification. The
        // real importer must reject the candidate with original proof unchanged.
        let mut container = SingleFileContainer::create_with_encryption_at_generation_h0003(
            path,
            &sections,
            encryption,
            original.generation(),
        )?;
        let frontier = original
            .metadata()
            .revision_effect_frontiers
            .get(&original.checkpoint().id())
            .cloned()
            .unwrap_or_default();
        let _ = container.open_native_journal_recovered(
            original.checkpoint().id(),
            1,
            &frontier,
            &[],
        )?;
        Ok(())
    }

    /// Verify a pinned Physical/B1 checkpoint against the active single-file
    /// generation and its independently decoded metadata. This is a read-only
    /// preflight, NOT a writable recovery or a durable acknowledgement.
    pub fn verify_single_file_native_preflight551(
        path: impl AsRef<Path>,
        encryption: &StorageEncryption,
        source: &dyn super::SourceIssuedCheckpointLineage457,
    ) -> Result<crate::SourceNativeCheckpointImage, DurabilityError> {
        let mut container = SingleFileContainer::open_with_encryption(path, encryption)?;
        let before = container.generation_view()?;
        let metadata = container
            .with_section_reader(SingleFileSectionKind::Metadata, 0, |reader, len| {
                metadata::decode_from_reader(reader, len)
                    .map_err(|reason| DurabilityError::Corruption { offset: 0, reason })
            })?
            .ok_or(DurabilityError::Corruption {
                offset: 0,
                reason: "single-file native preflight metadata is missing",
            })?;
        let _registry = rebuild_semantic_registry(&metadata)?;
        source.certify_lineage457()?;
        source.certify_artifact_cut458(&metadata.physical_artifacts, &metadata.artifact_cores)?;
        if let Some(physical) = &metadata.physical_checkpoint {
            source.certify_physical_image457(physical)?;
        }

        let proposal =
            container.parse_source_native_checkpoint_bootstrap1074(false, Some(&metadata))?;
        if proposal.revision() != source.source_revision()
            || proposal.semantic_context() != source.semantic_context()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "single-file native preflight physical source epoch mismatch",
            });
        }
        let image = container.verify_source_native_checkpoint1074(source, Some(&metadata))?;
        if image.revision != proposal.revision()
            || image.semantic_context != *proposal.semantic_context()
            || container.generation_view()? != before
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "single-file native preflight generation or checkpoint switched",
            });
        }
        Ok(image)
    }

    /// First cold checkpoint phase: authenticated metadata and independently
    /// framed logical proposal. No semantic Revision, no physical B1 claim is
    /// issued here; the kernel must reconstruct B1 from physical bytes and
    /// invoke the second source-relative scan before publishing a root.
    pub fn read_single_file_native_bootstrap555(
        path: impl AsRef<Path>,
        encryption: &StorageEncryption,
    ) -> Result<PublishedSingleFileCheckpointBootstrap555, DurabilityError> {
        let mut container = SingleFileContainer::open_with_encryption(path, encryption)?;
        Self::read_single_file_native_bootstrap_pinned1029(&mut container, false)
    }

    pub fn begin_single_file_native_admission1029(
        path: impl AsRef<Path>,
        encryption: &StorageEncryption,
    ) -> Result<SingleFileNativeAdmission1029, DurabilityError> {
        let mut container = SingleFileContainer::open_with_encryption(path, encryption)?;
        let bootstrap = Self::read_single_file_native_bootstrap_pinned1029(&mut container, true)?;
        Ok(SingleFileNativeAdmission1029 {
            container,
            bootstrap,
        })
    }

    fn read_single_file_native_bootstrap_pinned1029(
        container: &mut SingleFileContainer,
        retain_model: bool,
    ) -> Result<PublishedSingleFileCheckpointBootstrap555, DurabilityError> {
        let view = container.generation_view()?;
        let metadata = container
            .with_section_reader(SingleFileSectionKind::Metadata, 0, |reader, len| {
                metadata::decode_from_reader(reader, len)
                    .map_err(|reason| DurabilityError::Corruption { offset: 0, reason })
            })?
            .ok_or(DurabilityError::Corruption {
                offset: 0,
                reason: "single-file native bootstrap metadata section missing",
            })?;
        if metadata.external_freshness.is_some() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "cold single-file checkpoint requires explicit external freshness authority",
            });
        }
        let registry = rebuild_semantic_registry(&metadata)?;
        let physical = metadata
            .physical_checkpoint
            .as_ref()
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "single-file native checkpoint has no persisted physical image",
            })?;
        physical
            .validate()
            .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
        let proposal = container
            .parse_source_native_checkpoint_bootstrap1074(retain_model, Some(&metadata))?;
        if proposal.revision() != physical.revision
            || proposal.semantic_context().schema.revision != physical.schema_revision
            || container.generation_view()? != view
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "single-file checkpoint physical/bootstrap generation mismatch",
            });
        }
        if let Some(proof) = &metadata.replay_cut_h0001 {
            proof
                .verify_checkpoint(
                    proposal.revision(),
                    proposal.semantic_context().revision(),
                    view.generation,
                )
                .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
        }
        Ok(PublishedSingleFileCheckpointBootstrap555 {
            view,
            proposal,
            metadata,
            registry,
        })
    }

    /// Recover one writable single-file WAL and a source-certified rowless
    /// checkpoint. The caller supplies a separately issued, immutable B1
    /// checkpoint source; this is NOT independent cold Physical reconstruction.
    /// No full Revision decode, semantic shadow rows, or second WAL is used.
    /// Certify every replay descriptor against the recovered causal ledger
    /// pinned to the same single-file checkpoint generation and writable WAL.
    /// No new store, second WAL or synthesized receipts are constructed.
    pub fn certify_single_file_checkpoint_generation558(
        &mut self,
        expected: &crate::SingleFileGenerationView,
    ) -> Result<(), DurabilityError> {
        if self.poisoned || self.generation != expected.generation {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "single-file source-native checkpoint generation is not pinned",
            });
        }
        let actual = self.backend.single_file_container()?.generation_view()?;
        if actual.generation != expected.generation
            || actual.generation_offset != expected.generation_offset
            || actual.generation_len != expected.generation_len
            || actual.generation_digest != expected.generation_digest
            || actual.parent_digest != expected.parent_digest
            || actual.journal_first_lsn != expected.journal_first_lsn
            || actual.sections != expected.sections
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "single-file source-native checkpoint descriptor changed during recovery",
            });
        }
        Ok(())
    }

    pub fn certify_single_file_native_tail557(
        &mut self,
        scan: &RecoveryScan,
    ) -> Result<PublishedSingleFileNativeTail557, DurabilityError> {
        if self.poisoned
            || self.durable_head != scan.durable_revision()
            || self.checkpoint.id() != scan.base_revision()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "single-file native causal evidence disagrees with the writable WAL",
            });
        }
        let container = self.backend.single_file_container()?;
        let view = container.generation_view()?;
        if view.generation != self.generation {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "single-file native causal certificate has a different generation",
            });
        }
        let metadata = container
            .with_section_reader(SingleFileSectionKind::Metadata, 0, |reader, len| {
                metadata::decode_from_reader(reader, len)
                    .map_err(|reason| DurabilityError::Corruption { offset: 0, reason })
            })?
            .ok_or(DurabilityError::Corruption {
                offset: 0,
                reason: "single-file native causal metadata is missing",
            })?;
        if container.generation_view()? != view {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "single-file checkpoint changed during causal metadata read",
            });
        }
        self.certify_single_file_native_tail_pinned1029(
            scan,
            metadata.causal_coverage_root,
            &metadata.physical_artifacts,
        )
    }

    fn certify_single_file_native_tail_pinned1029(
        &mut self,
        scan: &RecoveryScan,
        coverage: Option<RevisionId>,
        recipes: &[DurablePhysicalArtifactSpec],
    ) -> Result<PublishedSingleFileNativeTail557, DurabilityError> {
        super::causal_ledger::validate_revision_effect_state(
            self.causal_coverage_root,
            &self.revision_effects,
            &self.revision_effect_frontiers,
        )?;
        self.bind_validated_single_file_native_tail1085(scan, coverage, recipes)
    }

    // Only the full validation entry point or the private consuming fresh
    // recovery handoff may call this. Continue checking generation and every
    // descriptor/receipt binding; no caller-supplied validation flag.
    fn bind_validated_single_file_native_tail1085(
        &mut self,
        scan: &RecoveryScan,
        coverage: Option<RevisionId>,
        recipes: &[DurablePhysicalArtifactSpec],
    ) -> Result<PublishedSingleFileNativeTail557, DurabilityError> {
        if self.poisoned
            || self.durable_head != scan.durable_revision()
            || self.checkpoint.id() != scan.base_revision()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "single-file native causal evidence disagrees with the writable WAL",
            });
        }
        let container = self.backend.single_file_container()?;
        let view = container.generation_view()?;
        if view.generation != self.generation {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "single-file native causal certificate has a different generation",
            });
        }
        if !scan.committed().is_empty() && coverage.is_none() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "single-file native WAL lacks independent causal coverage root",
            });
        }
        if coverage.is_some_and(|root| root != self.causal_coverage_root)
            || recipes != self.physical_artifact_specs
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "single-file causal root or artifact recipes differ from admitted checkpoint",
            });
        }
        let mut receipts = BTreeMap::new();
        for committed in scan.committed() {
            let descriptor = &committed.descriptor;
            let id = descriptor
                .revision_effect_id
                .unwrap_or(kernel_change::RevisionEffectId(
                    descriptor.transaction_id.raw(),
                ));
            let receipt = self
                .revision_effects
                .get(&id)
                .ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "single-file native WAL causal receipt is missing",
                })?;
            if receipt.source_revision != descriptor.source_revision
                || receipt.target_revision != descriptor.target_revision
                || receipt.transaction_id != descriptor.transaction_id
                || receipt.transaction_epoch != descriptor.idempotency_epoch
                || receipt.intent != descriptor.intent
                || !descriptor
                    .change
                    .matches_causal_projection1069(&receipt.change)
                || receipts
                    .insert(descriptor.target_revision, Arc::clone(receipt))
                    .is_some()
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "single-file native WAL causal receipt does not bind descriptor",
                });
            }
        }
        if container.generation_view()? != view {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "single-file checkpoint changed during causal certification",
            });
        }
        Ok(PublishedSingleFileNativeTail557 {
            physical_artifacts: self.physical_artifact_specs.clone(),
            receipts,
        })
    }

    pub fn open_single_file_source_native552(
        path: impl AsRef<Path>,
        encryption: &StorageEncryption,
        source: Arc<dyn SourceIssuedCheckpointLineage457>,
    ) -> Result<(Self, RecoveryScan), DurabilityError> {
        let container = SingleFileContainer::open_with_encryption(path, encryption)?;
        Self::recover_single_file_source_native1027(container, source, false)
    }

    pub fn open_single_file_source_native_backup1027(
        path: impl AsRef<Path>,
        encryption: &StorageEncryption,
        source: Arc<dyn SourceIssuedCheckpointLineage457>,
    ) -> Result<(Self, RecoveryScan), DurabilityError> {
        let container = SingleFileContainer::open_with_encryption(path, encryption)?;
        Self::recover_single_file_source_native1027(container, source, true)
    }

    pub(super) fn recover_single_file_source_native1027(
        mut container: SingleFileContainer,
        source: Arc<dyn SourceIssuedCheckpointLineage457>,
        quiescent_backup: bool,
    ) -> Result<(Self, RecoveryScan), DurabilityError> {
        let view = container.generation_view()?;
        let metadata = container
            .with_section_reader(SingleFileSectionKind::Metadata, 0, |reader, len| {
                metadata::decode_from_reader(reader, len)
                    .map_err(|reason| DurabilityError::Corruption { offset: 0, reason })
            })?
            .ok_or(DurabilityError::Corruption {
                offset: 0,
                reason: "source-native single-file metadata section is missing",
            })?;
        if metadata.external_freshness.is_some() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "source-native external freshness recovery requires explicit authority",
            });
        }
        let registry = rebuild_semantic_registry(&metadata)?;
        let semantic = Self::certify_single_file_native_basis1072(
            &mut container,
            &view,
            &metadata,
            &registry,
            None,
            source.as_ref(),
        )
        .map_err(NativeCheckpointCertificationError1072::into_durability)?;
        Self::recover_single_file_certified1072(
            container,
            view,
            metadata,
            semantic,
            source,
            quiescent_backup,
        )
        .map(FreshSingleFileRecovery1085::into_parts)
    }

    fn certify_single_file_native_basis1072(
        container: &mut SingleFileContainer,
        view: &crate::SingleFileGenerationView,
        metadata: &metadata::DurableStoreMetadata,
        registry: &SemanticRegistry,
        proposal: Option<&crate::CheckpointBootstrapProposal>,
        source: &dyn SourceIssuedCheckpointLineage457,
    ) -> Result<RowlessRevisionCandidate, NativeCheckpointCertificationError1072> {
        let _phase = cfmd_allocator::AllocationPhase::start("cold1072_final_semantic_certificate");
        if &container.generation_view()? != view {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "single-file pinned native admission generation changed",
            }
            .into());
        }
        source.certify_lineage457()?;
        source.certify_artifact_cut458(&metadata.physical_artifacts, &metadata.artifact_cores)?;
        if let Some(physical) = &metadata.physical_checkpoint {
            let _phase =
                cfmd_allocator::AllocationPhase::start("cold1072_physical_image_certification");
            source.certify_physical_image457(physical)?;
        }
        // Cold admission reuses the already authenticated proposal and checks
        // the final issued lineage against it. A caller that explicitly supplies
        // a pre-issued checkpoint (genesis/import) uses the direct source scan.
        // Neither path is a recovery fallback for the other.
        let scan_phase = cfmd_allocator::AllocationPhase::start("cold1072_writable_scan");
        let (revision, context, non_relation_state) = if let Some(proposal) = proposal {
            container.verify_source_native_writable1029(source, proposal, metadata)?
        } else {
            let image = container.verify_source_native_checkpoint1074(source, Some(&metadata))?;
            (
                image.revision,
                image.semantic_context,
                image.non_relation_state,
            )
        };
        drop(scan_phase);
        let _phase = cfmd_allocator::AllocationPhase::start("cold1072_semantic_build");
        let semantic = RowlessRevisionCandidate::build_checkpoint_from_admitted_source(
            revision,
            &context,
            registry,
            non_relation_state,
            &PinnedNativeRuleRows(source),
        )?;
        Ok(semantic)
    }

    fn recover_single_file_certified1072(
        mut container: SingleFileContainer,
        view: crate::SingleFileGenerationView,
        metadata: metadata::DurableStoreMetadata,
        semantic: RowlessRevisionCandidate,
        source: Arc<dyn SourceIssuedCheckpointLineage457>,
        quiescent_backup: bool,
    ) -> Result<FreshSingleFileRecovery1085, DurabilityError> {
        if container.generation_view()? != view {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "single-file pinned native admission generation changed",
            });
        }
        let prepared_capsule = container
            .read_section(SingleFileSectionKind::PreparedCapsule, 0)?
            .map_or_else(
                || Ok(PreparedCutCapsule::default()),
                |bytes| decode_prepared_cut_capsule(&bytes),
            )?;
        let checkpoint_realization = container.with_section_reader(
            SingleFileSectionKind::PhysicalArtifact,
            0,
            |reader, len| DurableFactorizedRealization::decode_from_reader(reader, len),
        )?;
        if checkpoint_realization
            .as_ref()
            .is_some_and(|physical| physical.revision() != semantic.id())
        {
            return Err(DurabilityError::Corruption {
                offset: 0,
                reason: "single-file physical realization epoch differs from native checkpoint",
            });
        }
        let frontier = metadata
            .revision_effect_frontiers
            .get(&semantic.id())
            .cloned()
            .unwrap_or_default();
        if quiescent_backup {
            let scan = container.scan_active_journal_read_only(
                semantic.id(),
                &frontier,
                &prepared_capsule.scan_seeds(),
            )?;
            if view.journal_end.is_some()
                || !matches!(scan.tail_status(), crate::runtime::TailStatus::Clean)
                || scan.durable_revision() != semantic.id()
                || !scan.committed().is_empty()
                || !scan.unresolved_prepares().is_empty()
                || !scan.committed_transactions().is_empty()
                || !scan.replication_authority_frames().is_empty()
                || scan.next_lsn() != view.journal_first_lsn
            {
                return Err(DurabilityError::Protocol {
                    offset: scan.last_good_offset(),
                    reason: "native backup requires a clean quiescent active journal",
                });
            }
        }
        let (wal, scan) = container.open_native_journal_recovered(
            semantic.id(),
            view.journal_first_lsn,
            &frontier,
            &prepared_capsule.scan_seeds(),
        )?;
        let physical: Arc<dyn SourceIssuedCheckpointRows> = source;
        let mut canonical = recover_canonical_state_with_authority382(
            metadata,
            CheckpointAuthority::Rowless { semantic, physical },
            &scan,
            view.generation,
        )?;
        let replication =
            container.recover_replication_authority_journal(scan.replication_authority_frames())?;
        validate_replicated_authority(&mut canonical, &replication, &scan)?;
        // Recovering an interrupted seal can advance the journal-root sequence
        // without changing the published checkpoint generation. Bind the
        // immutable checkpoint descriptor, not the mutable journal envelope.
        let after = container.generation_view()?;
        if after.generation != view.generation
            || after.generation_offset != view.generation_offset
            || after.generation_len != view.generation_len
            || after.generation_digest != view.generation_digest
            || after.parent_digest != view.parent_digest
            || after.sections != view.sections
            || after.journal_first_lsn != view.journal_first_lsn
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "single-file source-native checkpoint generation changed during recovery",
            });
        }
        let prepared_transactions = PreparedTransactionLedger::from_recovery_scan(&scan);
        let mut store = canonical.into_store(
            super::backend::DurabilityBackend::single_file(container),
            view.generation,
            wal.into(),
            replication,
        );
        store.prepared_transactions = prepared_transactions;
        store.checkpoint_realization = checkpoint_realization;
        if store.early_source687.is_some() {
            store.certify_cold_single_file_relative_history1331()?;
            if store.portable_relation_archive1049() {
                store
                    .early_source687
                    .as_ref()
                    .expect("verified early source")
                    .visit_closures1028(|closure| {
                        store.certify_relation_archive1046(closure, store.checkpoint.id())
                    })?;
            }
        }
        store.certify_retained_initial_mixed_archive1225()?;
        store.verify_carrier_history_pins_h0018()?;
        Ok(FreshSingleFileRecovery1085 { store, scan })
    }

    pub fn open_single_file(
        path: impl AsRef<Path>,
    ) -> Result<(Self, RecoveryScan), DurabilityError> {
        Self::open_single_file_inner(path.as_ref(), false, &StorageEncryption::None)
    }

    pub fn open_single_file_with_encryption(
        path: impl AsRef<Path>,
        encryption: &StorageEncryption,
    ) -> Result<(Self, RecoveryScan), DurabilityError> {
        Self::open_single_file_inner(path.as_ref(), false, encryption)
    }

    pub fn open_single_file_with_external_freshness(
        path: impl AsRef<Path>,
        config: ExternalFreshnessConfig,
        authority: Box<dyn ExternalFreshnessAuthority>,
    ) -> Result<(Self, RecoveryScan), DurabilityError> {
        Self::open_single_file_with_external_freshness_and_encryption(
            path,
            config,
            authority,
            &StorageEncryption::None,
        )
    }

    pub fn open_single_file_with_external_freshness_and_encryption(
        path: impl AsRef<Path>,
        config: ExternalFreshnessConfig,
        authority: Box<dyn ExternalFreshnessAuthority>,
        encryption: &StorageEncryption,
    ) -> Result<(Self, RecoveryScan), DurabilityError> {
        let path = path.as_ref();
        let material =
            super::backend::DurabilityBackend::probe_single_file_freshness_with_encryption(
                path, encryption,
            )?;
        let (mut freshness, pending_advance) =
            ExternalFreshnessState::recover_preflight(&material, config, authority)?;
        let (mut store, scan) = Self::open_single_file_inner(path, true, encryption)?;
        freshness.complete_recovery_advance(pending_advance)?;
        store.external_freshness = Some(freshness);
        Ok((store, scan))
    }

    pub(super) fn open_single_file_sealed_external_freshness_staging(
        path: impl AsRef<Path>,
        encryption: &StorageEncryption,
    ) -> Result<(Self, RecoveryScan), DurabilityError> {
        Self::open_single_file_inner(path.as_ref(), true, encryption)
    }

    fn open_single_file_inner(
        path: &Path,
        allow_external_freshness: bool,
        encryption: &StorageEncryption,
    ) -> Result<(Self, RecoveryScan), DurabilityError> {
        let path = path.to_path_buf();
        let mut container = SingleFileContainer::open_with_encryption(&path, encryption)?;
        let metadata = container
            .with_section_reader(SingleFileSectionKind::Metadata, 0, |reader, len| {
                metadata::decode_from_reader(reader, len)
                    .map_err(|reason| DurabilityError::Corruption { offset: 0, reason })
            })?
            .ok_or(DurabilityError::Corruption {
                offset: 0,
                reason: "single-file durable metadata section is missing",
            })?;
        if metadata.external_freshness.is_some() && !allow_external_freshness {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "externally anchored store requires freshness-aware open",
            });
        }
        let registry = rebuild_semantic_registry(&metadata)?;
        let checkpoint = container
            .with_section_reader(SingleFileSectionKind::Checkpoint, 0, |reader, len| {
                checkpoint::decode_revision_from_reader1074(reader, len, &registry, &metadata)
            })?
            .ok_or(DurabilityError::Corruption {
                offset: 0,
                reason: "single-file checkpoint section is missing",
            })?;
        let prepared_capsule = container
            .read_section(SingleFileSectionKind::PreparedCapsule, 0)?
            .map_or_else(
                || Ok(PreparedCutCapsule::default()),
                |bytes| decode_prepared_cut_capsule(&bytes),
            )?;
        let checkpoint_realization = container.with_section_reader(
            SingleFileSectionKind::PhysicalArtifact,
            0,
            |reader, len| DurableFactorizedRealization::decode_from_reader(reader, len),
        )?;
        if checkpoint_realization
            .as_ref()
            .is_some_and(|physical| physical.revision() != checkpoint.id())
        {
            return Err(DurabilityError::Corruption {
                offset: 0,
                reason: "durable physical realization revision does not match checkpoint cut",
            });
        }
        let view = container.generation_view()?;
        let seeds = prepared_capsule.scan_seeds();
        let frontier = metadata
            .revision_effect_frontiers
            .get(&checkpoint.id())
            .cloned()
            .unwrap_or_default();
        let (wal, scan) = container.open_native_journal_recovered(
            checkpoint.id(),
            view.journal_first_lsn,
            &frontier,
            &seeds,
        )?;
        let mut canonical = recover_canonical_state(metadata, checkpoint, &scan, view.generation)?;
        let replication =
            container.recover_replication_authority_journal(scan.replication_authority_frames())?;
        validate_replicated_authority(&mut canonical, &replication, &scan)?;
        let prepared_transactions = PreparedTransactionLedger::from_recovery_scan(&scan);
        let mut store = canonical.into_store(
            super::backend::DurabilityBackend::single_file(container),
            view.generation,
            wal.into(),
            replication,
        );
        store.prepared_transactions = prepared_transactions;
        store.checkpoint_realization = checkpoint_realization;
        if store.early_source687.is_some() {
            store.certify_cold_single_file_relative_history1331()?;
        }
        store.certify_retained_initial_mixed_archive1225()?;
        store.verify_carrier_history_pins_h0018()?;
        Ok((store, scan))
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    pub(super) fn rotate_single_file_checkpoint_with_hook(
        &mut self,
        revision: &Revision,
        materialization_specs: &[DurableMaterializationSpec],
        physical_artifact_specs: &[DurablePhysicalArtifactSpec],
        artifact_cores: &[DurableArtifactCore],
        physical_realization: Option<&DurableFactorizedRealization>,
        hook: &mut impl super::publication_protocol::StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        let portable_historical_epochs = BTreeMap::new();
        let external_freshness = self
            .external_freshness
            .as_ref()
            .map(ExternalFreshnessState::metadata_binding);
        self.rotate_single_file_checkpoint_with_portable_history_inner(
            SingleFileCheckpointAuthority {
                revision,
                materialization_specs,
                physical_artifact_specs,
                artifact_cores,
                physical_realization,
                portable_historical_epochs: &portable_historical_epochs,
            },
            external_freshness,
            true,
            None,
            hook,
        )
    }

    pub(super) fn rotate_single_file_checkpoint(
        &mut self,
        revision: &Revision,
        materialization_specs: &[DurableMaterializationSpec],
        physical_artifact_specs: &[DurablePhysicalArtifactSpec],
        artifact_cores: &[DurableArtifactCore],
        physical_realization: Option<&DurableFactorizedRealization>,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        let portable_historical_epochs = BTreeMap::new();
        self.rotate_single_file_checkpoint_with_portable_history(SingleFileCheckpointAuthority {
            revision,
            materialization_specs,
            physical_artifact_specs,
            artifact_cores,
            physical_realization,
            portable_historical_epochs: &portable_historical_epochs,
        })
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Keep checkpoint authority assembly and publication as one auditable protocol boundary."
    )]
    pub(super) fn rotate_single_file_checkpoint_with_portable_history(
        &mut self,
        authority: SingleFileCheckpointAuthority<'_>,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        let external_freshness = self
            .external_freshness
            .as_ref()
            .map(ExternalFreshnessState::metadata_binding);
        self.rotate_single_file_checkpoint_with_portable_history_inner(
            authority,
            external_freshness,
            true,
            None,
            &mut super::publication_protocol::NoStoreFault,
        )
    }

    pub(super) fn rotate_single_file_checkpoint_with_portable_history_sealed_freshness(
        &mut self,
        authority: SingleFileCheckpointAuthority<'_>,
        external_freshness: DurableExternalFreshnessBinding,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.rotate_single_file_checkpoint_with_portable_history_inner(
            authority,
            Some(external_freshness),
            false,
            None,
            &mut super::publication_protocol::NoStoreFault,
        )
    }

    pub(super) fn rotate_single_file_checkpoint_with_semantic_base(
        &mut self,
        authority: SingleFileCheckpointAuthority<'_>,
        semantic_base: &ReplicationAuthoritySemanticSnapshot,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        let external_freshness = self
            .external_freshness
            .as_ref()
            .map(ExternalFreshnessState::metadata_binding);
        self.rotate_single_file_checkpoint_with_portable_history_inner(
            authority,
            external_freshness,
            true,
            Some(semantic_base),
            &mut super::publication_protocol::NoStoreFault,
        )
    }

    pub(super) fn rotate_single_file_checkpoint_with_semantic_base_sealed_freshness(
        &mut self,
        authority: SingleFileCheckpointAuthority<'_>,
        external_freshness: DurableExternalFreshnessBinding,
        semantic_base: &ReplicationAuthoritySemanticSnapshot,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.rotate_single_file_checkpoint_with_portable_history_inner(
            authority,
            Some(external_freshness),
            false,
            Some(semantic_base),
            &mut super::publication_protocol::NoStoreFault,
        )
    }

    /// Publishes the already source-certified mixed cut with the standard
    /// single-file journal seal, generation root, and historical CPH1 sections.
    /// No outgoing old generation is admitted after its retained anchors have
    /// been replaced by new canonical portable historical sources.
    pub(super) fn rotate_single_file_checkpoint_with_selective_capsule750(
        &mut self,
        revision: &Revision,
        capsule: &[u8],
        hook: &mut impl super::publication_protocol::StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        let sources = super::portable_history::decode_generation_capsule660(capsule)?;
        if !self.backend.is_single_file()
            || sources != self.portable_historical_epochs
            || !self.pinned_historical_generations_for(None).is_empty()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "selective single-file cut has unbound historical generation owners",
            });
        }
        self.certify_retained_publication_sources747(None, Some(capsule))?;
        let materializations = self.materialization_specs.clone();
        let artifacts = self.physical_artifact_specs.clone();
        let cores = self.artifact_cores.clone();
        let freshness = self
            .external_freshness
            .as_ref()
            .map(ExternalFreshnessState::metadata_binding);
        self.rotate_single_file_checkpoint_with_portable_history_inner(
            SingleFileCheckpointAuthority {
                revision,
                materialization_specs: &materializations,
                physical_artifact_specs: &artifacts,
                artifact_cores: &cores,
                physical_realization: None,
                portable_historical_epochs: &sources,
            },
            freshness,
            true,
            None,
            hook,
        )
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Keep checkpoint authority assembly and publication as one auditable protocol boundary."
    )]
    fn rotate_single_file_checkpoint_with_portable_history_inner(
        &mut self,
        authority: SingleFileCheckpointAuthority<'_>,
        external_freshness: Option<DurableExternalFreshnessBinding>,
        advance_external_freshness: bool,
        semantic_base: Option<&ReplicationAuthoritySemanticSnapshot>,
        hook: &mut impl super::publication_protocol::StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        let SingleFileCheckpointAuthority {
            revision,
            materialization_specs,
            physical_artifact_specs,
            artifact_cores,
            physical_realization,
            portable_historical_epochs,
        } = authority;
        self.certify_retained_historical_source_closure745()?;
        self.certify_checkpoint_remote_adoptions568()?;
        let physical_artifact_specs = canonical_physical_artifact_specs(physical_artifact_specs);
        let replay_cut_h0001 = self.replay_cut_for_publication_h0001(
            revision.id(),
            revision.semantic_context().revision(),
            self.causal_checkpoint416.as_ref(),
            materialization_specs,
        )?;
        if self.replay_cut_h0001.is_some() && replay_cut_h0001.is_none() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "generic successor cannot discard replay-cut authority",
            });
        }
        let early_source687 = if self.early_source687.is_some() {
            let archive = self.issue_early_source687()?;
            self.certify_retained_publication_sources747(
                archive
                    .as_ref()
                    .map(super::portable_history::EarlySourceArchive1028::frames),
                None,
            )?;
            archive
        } else {
            None
        };
        self.certify_canonical_boundary_pins1164(early_source687.as_ref())?;
        self.certify_replay_transfer_h0003(replay_cut_h0001, early_source687.as_ref())?;
        let metadata_record = metadata::DurableStoreMetadata {
            external_freshness,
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
            checkpoint_realization: None,
            physical_checkpoint: self.physical_checkpoint.clone(),
            causal_checkpoint416: self.causal_checkpoint416.clone(),
            checkpoint_adoptions568: self.checkpoint_adoptions568.clone(),
            historical_generation_capsule660: None,
            early_source687: early_source687
                .as_ref()
                .map(super::portable_history::EarlySourceArchive1028::shared_bytes),
            retained_portable_checkpoint817: None,
            fork_birth_parent845: self.fork_birth_parent845.clone(),
            replay_cut_h0001,
        };
        let checkpoint_source = RevisionSectionSource(revision);
        let metadata_source = MetadataSectionSource(&metadata_record);
        let prepared_capsule = PreparedCutCapsule::from_prepared_transactions(
            &self.prepared_transactions,
            self.durable_head,
        );
        let prepared_bytes = encode_prepared_cut_capsule(&prepared_capsule)?;
        let replication_live_count = self.replication.single_file_live_frame_count();
        let replication_frames = self
            .replication
            .single_file_live_frames_prefix(replication_live_count)?;
        if semantic_base.is_some() && replication_live_count != 0 {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "semantic-base checkpoint source cannot coexist with captured live replication frames",
            });
        }
        let frame_source = ReplicationAuthorityFrameSlice::new(replication_frames);
        let replication_source: &dyn ReplicationAuthorityFrameSource =
            semantic_base.map_or(&frame_source, |snapshot| snapshot);
        let mut sections = vec![
            SingleFileSectionInput::streaming(
                SingleFileSectionKind::Checkpoint,
                0,
                &checkpoint_source,
            ),
            SingleFileSectionInput::streaming(SingleFileSectionKind::Metadata, 0, &metadata_source),
            SingleFileSectionInput::bytes(
                SingleFileSectionKind::PreparedCapsule,
                0,
                &prepared_bytes,
            ),
        ];
        let physical_source = physical_realization.map(FactorizedRealizationSectionSource);
        if let Some(source) = physical_source.as_ref() {
            sections.push(SingleFileSectionInput::streaming(
                SingleFileSectionKind::PhysicalArtifact,
                0,
                source,
            ));
        }
        let portable_historical_descriptors = portable_historical_epochs
            .keys()
            .map(|effect_id| effect_id.0.to_le_bytes())
            .collect::<Vec<_>>();
        for (ordinal, ((_, bytes), descriptor)) in portable_historical_epochs
            .iter()
            .zip(&portable_historical_descriptors)
            .enumerate()
        {
            let ordinal = u32::try_from(ordinal).map_err(|_| DurabilityError::PayloadTooLarge)?;
            sections.push(SingleFileSectionInput::bytes(
                SingleFileSectionKind::PortableHistoricalEpochDescriptor,
                ordinal,
                descriptor,
            ));
            sections.push(SingleFileSectionInput::bytes(
                SingleFileSectionKind::PortableHistoricalEpoch,
                ordinal,
                bytes,
            ));
        }
        let retained_historical_generations =
            self.pinned_historical_generations_for(physical_realization);
        let retained_historical_effects = self
            .historical_epoch_anchors
            .keys()
            .filter(|id| !portable_historical_epochs.contains_key(id))
            .copied()
            .collect::<std::collections::BTreeSet<_>>();
        let archive_outgoing = retained_historical_generations
            .contains(&self.generation)
            .then_some(crate::single_file::HistoricalGenerationArchive {
                generation: self.generation,
                checkpoint_revision: self.checkpoint.id(),
                durable_head: self.durable_head,
            });
        let container = self.backend.single_file_container()?;
        let view = container
            .publish_generation_after_active_causal(
                self.wal.native_mut().ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "SingleFile checkpoint requires native CFNA issuer",
                })?,
                &sections,
                replication_source,
                archive_outgoing,
                &retained_historical_generations,
                &retained_historical_effects,
                &mut |point| {
                    hook.hit(
                        super::publication_protocol::StoreFaultPoint::SingleFileCheckpoint(point),
                    )
                },
            )
            .inspect_err(|_| self.poisoned = true)?;
        let seeds = prepared_capsule.scan_seeds();
        let frontier = self
            .revision_effect_frontiers
            .get(&revision.id())
            .cloned()
            .unwrap_or_default();
        let (wal, scan) = container
            .open_native_journal_recovered(revision.id(), view.journal_first_lsn, &frontier, &seeds)
            .inspect_err(|_| self.poisoned = true)?;
        if scan.durable_revision() != revision.id() || !scan.committed().is_empty() {
            self.poisoned = true;
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "fresh single-file generation journal did not reopen at checkpoint cut",
            });
        }
        self.generation = view.generation;
        self.checkpoint = super::CheckpointAuthority::Full(revision.clone());
        self.checkpoint_realization = physical_realization.cloned();
        self.early_source687 = early_source687;
        self.replay_cut_h0001 = replay_cut_h0001;
        self.wal = wal.into();
        self.replication.reset_single_file_generation();
        self.materialization_specs = materialization_specs.to_vec();
        self.physical_artifact_specs = physical_artifact_specs;
        self.artifact_cores = artifact_cores.to_vec();
        self.prepared_transactions
            .retain_published_generation(view.journal_first_lsn, prepared_capsule.prepare_lsns());
        if advance_external_freshness {
            let freshness_digest = self.wal.freshness_digest();
            self.advance_external_freshness_generation_with_digest(
                self.generation,
                self.wal.last_lsn(),
                freshness_digest,
            )?;
        }
        Ok(DurableGenerationReceipt {
            generation: self.generation,
            base_revision: revision.id(),
        })
    }
}

pub(super) struct VerifiedColdAnchors1341 {
    generation: u64,
    head: kernel_types::RevisionId,
    effects: super::CausalEffectsH0007,
    verified: BTreeSet<kernel_change::RevisionEffectId>,
}
impl VerifiedColdAnchors1341 {
    pub(super) fn matches(&self, store: &DurableRevisionStore) -> bool {
        self.generation == store.generation
            && self.head == store.durable_head
            && self.effects.shares_root_with(&store.revision_effects)
    }
    pub(super) fn contains(&self, id: &kernel_change::RevisionEffectId) -> bool {
        self.verified.contains(id)
    }
}

impl DurableRevisionStore {
    /// Cold open can encounter an anchor committed after a sanitized
    /// checkpoint but before its next rotation. The exact active WAL owner
    /// already has those source bytes. Independently certify the same closure
    /// that rotation would issue, without writing or admitting older unbound
    /// generations, then pass the original full relative validator.
    fn certify_cold_single_file_relative_history1331(&mut self) -> Result<(), DurabilityError> {
        if self.published_relative_root1046()? {
            let anchors = self.historical_epoch_anchors.clone();
            let mut proof = VerifiedColdAnchors1341 {
                generation: self.generation,
                head: self.durable_head,
                effects: self.revision_effects.clone(),
                verified: BTreeSet::new(),
            };
            for (&id, &anchor) in &anchors {
                if anchor.generation == self.generation
                    && !self.portable_historical_epochs.contains_key(&id)
                {
                    let bytes = self.issue_one_historical_epoch1331(id, anchor)?;
                    self.certify_retained_history_member1341(id, &anchor, &bytes, true)?;
                    drop(bytes);
                    proof.verified.insert(id);
                }
            }
            return self.certify_retained_historical_source_closure1341(
                true,
                None,
                None,
                Some(&proof),
            );
        }
        self.certify_retained_historical_source_closure_at1046(true, None, None)
    }
}
