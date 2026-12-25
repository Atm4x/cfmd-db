use std::collections::{BTreeMap, BTreeSet};
#[cfg(test)]
use std::fs;
#[cfg(test)]
use std::fs::File;
#[cfg(test)]
use std::fs::OpenOptions;
#[cfg(test)]
use std::io::Write;
#[cfg(test)]
use std::path::Path;
#[cfg(test)]
use std::path::PathBuf;

#[cfg(test)]
use kernel_auth::AuthorityDigest;
use kernel_change::RevisionEffectId;
use kernel_revision::{Revision, RowlessRevisionCandidate};
use kernel_semantics::SemanticRegistry;
use kernel_types::RevisionId;

use crate::descriptor::{
    DurableArtifactCore, DurableMaterializationSpec, DurablePhysicalArtifactSpec,
};
use crate::domain::{
    DurableCommittedTransaction, DurableMigrationComplement, DurableRevisionEffectRecord,
    DurableTransactionIntent, DurableTransactionKey, HistoricalEpochAnchor, IdempotencyEpoch,
};
use crate::metadata;
use crate::replication::authority::ReplicationAuthorityJournal;
use crate::wal::RuntimeRevisionWal;

#[cfg(test)]
use crate::binary_codec::crc32c;
#[cfg(test)]
use crate::{
    DurabilityError, DurableTransactionOutcome, ReplicationAuthenticationReceipt,
    RevisionDurability, checkpoint,
};
use migration_history::MigrationComplementIndex;

pub(crate) type RetryTransactionsH0008 =
    kernel_persistent::PersistentOrdMap<DurableTransactionKey, DurableCommittedTransaction>;
pub(crate) type RetiredRetryKeysH0008 = kernel_persistent::PersistentOrdSet<DurableTransactionKey>;
pub(crate) type HistoricalComplements1318 =
    kernel_persistent::PersistentVecWithPage<DurableMigrationComplement, 16>;
pub(crate) type HistoricalAnchors1317 =
    kernel_persistent::PersistentOrdMap<RevisionEffectId, HistoricalEpochAnchor>;
pub(crate) type CarrierHistoryPinsH0018 =
    kernel_persistent::PersistentOrdMap<[u8; 32], HistoricalCarrierPinH0018>;
pub(crate) type CausalEffectsH0007 = kernel_persistent::PersistentOrdMap<
    RevisionEffectId,
    std::sync::Arc<DurableRevisionEffectRecord>,
>;
pub(crate) type CausalFrontiersH0007 =
    kernel_persistent::PersistentOrdMap<RevisionId, BTreeSet<RevisionEffectId>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DurableGenerationReceipt {
    pub generation: u64,
    pub base_revision: RevisionId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DurableSatisfiedIntentSealOutcome {
    Sealed { revision: RevisionId },
    AlreadySealed { revision: RevisionId },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamingCheckpointProgress {
    pub generation: u64,
    pub chunks_written: u32,
    pub chunks_total: u32,
    pub mirrored_lsn: u64,
    pub durable_shadow_lsn: u64,
    pub ready_to_publish: bool,
}

/// An in-memory checkpoint retains either the canonical full revision or a
/// source-certified semantic head. These variants are exclusive: promoting a
/// checkpoint consumes the full relation payload rather than caching it.
#[derive(Debug, Clone)]
enum CheckpointAuthority {
    Full(Revision),
    Rowless {
        semantic: RowlessRevisionCandidate,
        physical: std::sync::Arc<dyn SourceIssuedCheckpointRows>,
    },
}

/// A pinned, independently issued physical checkpoint reader. Implementations
/// must not capture a full Revision or return rows from a semantic shadow store.
pub trait SourceIssuedCheckpointRows: std::fmt::Debug + Send + Sync {
    fn source_revision(&self) -> RevisionId;
    fn semantic_context(&self) -> &kernel_schema::SemanticContext;
    fn visit_occurrences(
        &self,
        relation: kernel_types::SemanticId,
        visitor: &mut dyn FnMut(
            kernel_types::StableRowHandle,
            &[kernel_model::Value],
        ) -> Result<(), crate::runtime::DurabilityError>,
    ) -> Result<(), crate::runtime::DurabilityError>;
    /// Second, borrowed traversal of the same immutable source B1 identities.
    /// Required rather than silently rebuilding a full handle array.
    fn visit_handles(
        &self,
        relation: kernel_types::SemanticId,
        visitor: &mut dyn FnMut(
            kernel_types::StableRowHandle,
        ) -> Result<(), crate::runtime::DurabilityError>,
    ) -> Result<(), crate::runtime::DurabilityError>;
    /// Bind a borrowed B1 reader to its exact immutable native Physical owner.
    /// The default is denial: an unbound external reader is not a retention issuer.
    fn certify_physical_image762(
        &self,
        _image: &crate::DurablePhysicalCheckpointImage,
    ) -> Result<(), crate::runtime::DurabilityError> {
        Err(crate::runtime::DurabilityError::Protocol {
            offset: 0,
            reason: "B1 reader has no native physical issuance certificate",
        })
    }
}

/// A source-issued, immutable lineage view. This is a metadata projection of
/// the same B1/Physical owner, not an independent retained relation catalog.
/// Implementations must supply exactly one lineage record per physical handle,
/// in identical logical order; missing lineage is an error, never a fallback.
pub trait SourceIssuedCheckpointLineage457: SourceIssuedCheckpointRows {
    /// Verify the exact physical checkpoint image against the same pinned
    /// source. A metadata image is not authority merely because its CRC fits.
    fn certify_physical_image457(
        &self,
        image: &crate::DurablePhysicalCheckpointImage,
    ) -> Result<(), crate::runtime::DurabilityError>;
    /// Verify B1 handle order and Carrier lineage in one borrowed traversal,
    /// without allocating an O(N) shadow handle array.
    fn certify_lineage457(&self) -> Result<(), crate::runtime::DurabilityError>;
    /// The same pinned source must issue *all* physical derivation recipes in
    /// the publication. We cannot erase them merely to rotate the checkpoint.
    fn certify_artifact_cut458(
        &self,
        recipes: &[crate::DurablePhysicalArtifactSpec],
        cores: &[crate::DurableArtifactCore],
    ) -> Result<(), crate::runtime::DurabilityError>;
    fn visit_carrier_lineage457(
        &self,
        relation: kernel_types::SemanticId,
        visitor: &mut dyn FnMut(
            kernel_types::StableRowHandle,
            kernel_types::RevisionId,
            &[kernel_model::CarrierSemanticCoordinate],
        ) -> Result<(), crate::runtime::DurabilityError>,
    ) -> Result<(), crate::runtime::DurabilityError>;
}

impl CheckpointAuthority {
    fn id(&self) -> RevisionId {
        match self {
            Self::Full(value) => value.id(),
            Self::Rowless { semantic, .. } => semantic.id(),
        }
    }

    fn semantic_context(&self) -> &kernel_schema::SemanticContext {
        match self {
            Self::Full(value) => value.semantic_context(),
            Self::Rowless { semantic, .. } => semantic.semantic_context(),
        }
    }

    fn semantic_revision(&self) -> kernel_types::SemanticRevision {
        self.semantic_context().revision()
    }

    fn full(&self) -> Result<&Revision, crate::runtime::DurabilityError> {
        match self {
            Self::Full(value) => Ok(value),
            Self::Rowless { .. } => Err(crate::runtime::DurabilityError::Protocol {
                offset: 0,
                reason: "operation requires a full checkpoint; rowless checkpoint has no relation payload",
            }),
        }
    }
}

#[derive(Debug)]
pub struct DurableRevisionStore {
    backend: backend::DurabilityBackend,
    generation: u64,
    checkpoint: CheckpointAuthority,
    durable_head: RevisionId,
    wal: RuntimeRevisionWal,
    semantic_registry: SemanticRegistry,
    materialization_specs: Vec<DurableMaterializationSpec>,
    semantic_compiler_policy: crate::DurableSemanticCompilerPolicy,
    physical_artifact_specs: Vec<DurablePhysicalArtifactSpec>,
    checkpoint_realization: Option<crate::realization::DurableFactorizedRealization>,
    physical_checkpoint: Option<crate::descriptor::DurablePhysicalCheckpointImage>,
    causal_checkpoint416: Option<crate::descriptor::DurableCausalCheckpoint416>,
    artifact_cores: Vec<DurableArtifactCore>,
    migration_complements: HistoricalComplements1318,
    migration_complement_index: MigrationComplementIndex,
    historical_epoch_anchors: HistoricalAnchors1317,
    carrier_history_pins_h0018: crate::store::CarrierHistoryPinsH0018,
    portable_historical_epochs: portable_history::PortableHistoryOwners1296,
    early_source687: Option<portable_history::EarlySourceArchive1028>,
    retained_portable_checkpoint817: Option<Vec<u8>>,
    fork_birth_parent845: Option<crate::replication::ForkBirthParent845>,
    replay_cut_h0001: Option<ReplayCutAuthorityH0001>,
    current_idempotency_epoch: IdempotencyEpoch,
    minimum_retry_epoch: IdempotencyEpoch,
    committed_transactions: crate::store::RetryTransactionsH0008,
    retired_retry_keys744: crate::store::RetiredRetryKeysH0008,
    next_revision_effect_id: u128,
    causal_coverage_root: RevisionId,
    causal_history_reservations1089: std::sync::Arc<()>,
    revision_effects: crate::store::CausalEffectsH0007,
    revision_effect_frontiers: crate::store::CausalFrontiersH0007,
    replication: ReplicationAuthorityJournal,
    checkpoint_adoptions568:
        BTreeMap<kernel_change::RevisionEffectId, metadata::DurableCheckpointAdoption568>,
    prepared_transactions: prepared_lifecycle::PreparedTransactionLedger,
    streaming_checkpoint: Option<streaming_checkpoint::StreamingCheckpointJob>,
    external_freshness: Option<ExternalFreshnessState>,
    poisoned: bool,
}

/// Process-local lease on the existing causal ledger. Acquired under the
/// store's admission lock and released on every exit, including unwinding.
/// It is neither a persisted history owner nor a durable publication token.
#[derive(Debug)]
pub struct CausalHistoryReservation1089 {
    _authority: std::sync::Arc<()>,
    pub source_revision: RevisionId,
}

impl DurableRevisionStore {
    pub fn reserve_causal_history1089(
        &self,
        source_revision: RevisionId,
    ) -> Result<CausalHistoryReservation1089, crate::runtime::DurabilityError> {
        if self.poisoned
            || self.durable_head != source_revision
            || source_revision < self.causal_coverage_root
        {
            return Err(crate::runtime::DurabilityError::Protocol {
                offset: 0,
                reason: "causal reservation requires the exact healthy durable head",
            });
        }
        Ok(CausalHistoryReservation1089 {
            _authority: std::sync::Arc::clone(&self.causal_history_reservations1089),
            source_revision,
        })
    }

    pub fn require_unreserved_causal_cut1089(&self) -> Result<(), crate::runtime::DurabilityError> {
        self.require_no_carrier_history_pins_h0018()?;
        self.require_no_causal_reservation1156()
    }

    pub(super) fn require_no_causal_reservation1156(
        &self,
    ) -> Result<(), crate::runtime::DurabilityError> {
        if std::sync::Arc::strong_count(&self.causal_history_reservations1089) != 1 {
            return Err(crate::runtime::DurabilityError::Protocol {
                offset: 0,
                reason: "causal history cut is blocked by active migration reservation",
            });
        }
        Ok(())
    }
}

impl DurableRevisionStore {
    /// Reissue the current WAL head's exact derivative cut from the *same*
    /// source-issued Physical root that will publish the next generation.
    /// Checkpoint cores from an older base revision cannot be replayed as
    /// evidence about a newer Carrier head.
    pub fn issue_current_rowless_artifact_cut585(
        &mut self,
        source: &dyn SourceIssuedCheckpointLineage457,
        physical: &crate::DurablePhysicalCheckpointImage,
        recipes: &[DurablePhysicalArtifactSpec],
        cores: &[DurableArtifactCore],
    ) -> Result<(), crate::runtime::DurabilityError> {
        self.issue_rowless_artifact_cut_inner1479(source, physical, recipes, cores, false)
    }

    pub fn issue_staged_current_rowless_artifact_cut1479(
        &mut self,
        source: &std::sync::Arc<dyn SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        recipes: &[DurablePhysicalArtifactSpec],
        cores: &[DurableArtifactCore],
        stage: &HistoricalDirectoryCheckpointStage1466,
    ) -> Result<(), crate::runtime::DurabilityError> {
        stage.certify_source1466(source, physical)?;
        self.issue_rowless_artifact_cut_inner1479(source.as_ref(), physical, recipes, cores, true)
    }

    fn issue_rowless_artifact_cut_inner1479(
        &mut self,
        source: &dyn SourceIssuedCheckpointLineage457,
        physical: &crate::DurablePhysicalCheckpointImage,
        recipes: &[DurablePhysicalArtifactSpec],
        cores: &[DurableArtifactCore],
        already_checked: bool,
    ) -> Result<(), crate::runtime::DurabilityError> {
        if self.poisoned
            || self.streaming_checkpoint.is_some()
            || source.source_revision() != self.durable_head
        {
            return Err(crate::runtime::DurabilityError::Protocol {
                offset: 0,
                reason: "current head artifact issuer is stale or recovery-required",
            });
        }
        if !already_checked {
            source.certify_lineage457()?;
            source.certify_physical_image457(physical)?;
        }
        source.certify_artifact_cut458(recipes, cores)?;
        self.physical_artifact_specs = recipes.to_vec();
        self.artifact_cores = cores.to_vec();
        Ok(())
    }
}

impl DurableRevisionStore {
    /// Atomically rebind a fully validated checkpoint to an exact subset of
    /// optional advisor derivatives, without altering the persisted generation.
    /// All physical rows, manual pins and canonical WAL authority remain fixed.
    pub fn adopt_verified_advisor_projection585(
        &mut self,
        source: std::sync::Arc<dyn SourceIssuedCheckpointLineage457>,
        projected_recipes: Vec<DurablePhysicalArtifactSpec>,
        projected_cores: Vec<DurableArtifactCore>,
    ) -> Result<(), crate::runtime::DurabilityError> {
        let invalid = || crate::runtime::DurabilityError::Protocol {
            offset: 0,
            reason: "advisor projection differs from validated checkpoint authority",
        };
        if self.poisoned
            || self.streaming_checkpoint.is_some()
            || source.source_revision() != self.checkpoint.id()
            || source.semantic_context() != self.checkpoint.semantic_context()
            || projected_cores
                .iter()
                .any(|core| !self.artifact_cores.contains(core))
            || projected_recipes
                .iter()
                .any(|spec| !self.physical_artifact_specs.contains(spec))
        {
            return Err(invalid());
        }
        for original in &self.physical_artifact_specs {
            if projected_recipes.contains(original) {
                continue;
            }
            let optional = match original {
                DurablePhysicalArtifactSpec::RelationLayout { .. } => false,
                DurablePhysicalArtifactSpec::I64Index {
                    advisor_managed, ..
                }
                | DurablePhysicalArtifactSpec::SemanticQuotientFactor {
                    advisor_managed, ..
                }
                | DurablePhysicalArtifactSpec::SemanticStatistics {
                    advisor_managed, ..
                }
                | DurablePhysicalArtifactSpec::ObservableAtom {
                    advisor_managed, ..
                } => *advisor_managed,
            };
            if !optional {
                return Err(invalid());
            }
        }
        source.certify_artifact_cut458(&projected_recipes, &projected_cores)?;
        source.certify_lineage457()?;
        if let Some(image) = &self.physical_checkpoint {
            source.certify_physical_image457(image)?;
        }
        let CheckpointAuthority::Rowless { semantic, .. } = &self.checkpoint else {
            return Err(invalid());
        };
        let projected_rows: std::sync::Arc<dyn SourceIssuedCheckpointRows> = source;
        self.checkpoint = CheckpointAuthority::Rowless {
            semantic: semantic.clone(),
            physical: projected_rows,
        };
        self.physical_artifact_specs = projected_recipes;
        self.artifact_cores = projected_cores;
        Ok(())
    }
}

mod backend;
mod bootstrap;
mod causal_ledger;
mod checkpoint_publication;
mod checkpoint_storage;
mod commit_authority;
mod commit_batcher;
mod file_io;
mod foreign_install836;
pub use foreign_install836::ForeignCheckpointRead972;
pub use retry_history::PinnedGroupRetryAuthority1275;
mod foreign_wire910;
pub use foreign_wire910::StrictTargetCustodian1020;
#[cfg(target_os = "linux")]
pub(crate) use foreign_wire910::verify_original_generation_image1024;
mod carrier_history_h0018;
mod directory_stage_h0010;
mod format_registry;
mod freshness;
mod generation_layout;
mod manifest;
mod metadata_storage;
mod migration_history;
pub(crate) mod owner_resource1011;
mod prepared_metadata_h0009;
pub use carrier_history_h0018::{
    HistoricalCarrierPinH0018, HistoricalCarrierPinRequestH0018, NativeBoundaryPinRequest1156,
    NativeCarrierPinEdit1156,
};
mod fresh_rejoin924;
mod historical_inverse918;
mod local_owner916;
pub use fresh_rejoin924::{
    FreshRejoinProbe924, SignedFreshRejoinReadback924, SignedPinnedRejoinReadback925,
    VerifiedFreshRejoinQuorum924, VerifiedPinnedRejoinQuorum925,
};
pub use historical_inverse918::{
    HistoricalCarrierReplacement918, OriginalHistoricalInverseReplacement918,
};
pub use local_owner916::{
    OriginalSourceOwner916, OriginalSourceOwnerClosure916, OriginalSourceQualifiedIdentity917,
};
mod observe;
mod persistence_image;
mod rowless_checkpoint;
pub use persistence_image::{CanonicalPersistenceImage, ForkPersistenceImage};
mod portable_history;
mod prepare_validation;
mod prepared_capsule;
mod prepared_lifecycle;
pub(crate) mod publication_io_h0009;
mod publication_protocol;
pub use publication_io_h0009::ReplayCutPublicationIoH0009;
/// Scoped counters of native file API calls on the current thread.
/// Used to verify the successful closed migration path, not physical IO.
#[doc(hidden)]
pub struct NativeMigrationIoScope1694(publication_io_h0009::PublicationIoScopeH0009);
impl NativeMigrationIoScope1694 {
    pub fn start() -> Self {
        Self(publication_io_h0009::PublicationIoScopeH0009::start())
    }
    pub fn finish(self) -> ReplayCutPublicationIoH0009 {
        self.0.finish()
    }
}
mod realization_storage;
mod recovery;
pub(crate) mod replay_cut_h0001;
pub use directory_stage_h0010::{
    HistoricalDirectoryCheckpointReservation1466, HistoricalDirectoryCheckpointStage1466,
};
pub use portable_history::PreparedNativeHistoricalCheckpoint1453;
pub use portable_history::{
    HistoricalSegment1034, PortableCheckpointCandidate796, decode_portable_checkpoint_candidate796,
    encode_portable_checkpoint_candidate796,
};
pub use recovery::HistoricalEpochMaterial;
pub use recovery::{
    PublishedCheckpointBootstrap378, PublishedNativeReplayEvidence557, PublishedNativeTail381,
};
pub use replay_cut_h0001::{
    PartialProductReplay1166, PartialReplayBoundaryH0016, ReplayCutAuthorityH0001,
    ReplayCutInputH0005, ReplayCutResultH0001, ReplayCutScratchDebtH0012, ReplayCutWorkH0005,
    VerifiedReplayCutH0005,
};
pub use single_file_backend::{
    CertifiedSingleFileNativeAdmission1072, NativeCheckpointCertificationError1072,
    PublishedSingleFileCheckpointBootstrap555, PublishedSingleFileNativeTail557,
    SingleFileNativeAdmission1029,
};
mod replication_facade;
mod retention_cut734;
mod retention_cut735;
mod retention_cut748;
mod retention_partition736;
mod retry_history;
pub use retention_partition736::{
    OriginalRelationBoundarySource813, OriginalRelationCarrierDependencies806,
    OriginalRelationRawSuffix809, OriginalRelationRetainedScan808, SelectivePredecessorReceipt739,
    SelectiveRetentionBoundary736,
};
mod semantic_deployment;
mod single_file_backend;
mod streaming_checkpoint;
mod transition;
pub use transition::{
    DetachedMigrationExtentSync1583, DetachedMigrationExtentSyncResult1583,
    EncodedMigrationPrepare1092, MigrationPrepareBinding1090, NativeRevisionGroupPin1237,
    PinnedMigrationTargetSemantics1366, PreparedNativeRevisionGroup1237, RecoveredMigrationPin1356,
    ReservedMigrationPrepare1092, StagedMigrationPrepare1090, VerifiedRecoveredMigration1356,
};

pub use commit_batcher::{
    DurableBatchEnqueueOutcome, DurableCommitBatchPolicy, DurableCommitBatcher,
};
use freshness::ExternalFreshnessState;
pub use freshness::{
    ExternalFreshnessAuthority, ExternalFreshnessConfig, ExternalFreshnessHandoff,
};
pub use prepared_capsule::PreparedCutCapsule;
#[cfg(test)]
use publication_protocol::{StoreFaultHook, StoreFaultPoint};

#[cfg(test)]
use checkpoint_storage::{
    CHECKPOINT_HEADER_LEN, CHECKPOINT_MAGIC, MAX_CHECKPOINT_LEN, read_checkpoint_generation,
    read_checkpoint_root_bounded,
};
#[cfg(test)]
use format_registry::{CHECKPOINT_FORMAT_TAG, METADATA_FILE_TAG};
#[cfg(test)]
use generation_layout::{
    checkpoint_chunk_path, checkpoint_path, manifest_path, metadata_path,
    parse_checkpoint_chunk_generation, prepared_capsule_path, wal_path,
};
#[cfg(test)]
use manifest::{ManifestRecord, decode_manifest, encode_manifest_test_frame};
#[cfg(test)]
use metadata_storage::{METADATA_HEADER_LEN, METADATA_MAGIC, read_metadata_bytes_bounded};
#[cfg(test)]
use prepared_capsule::{
    PREPARED_CAPSULE_HEADER_LEN, PREPARED_CAPSULE_MAGIC, PREPARED_CAPSULE_VERSION,
    decode_prepared_cut_capsule, read_prepared_cut_capsule_file,
};

#[cfg(test)]
mod publication_model;

#[cfg(test)]
pub(crate) mod tests;

pub use causal_ledger::CausalHistoryRead1237;
pub use replay_cut_h0001::PinnedCausalLedgerH0007;
