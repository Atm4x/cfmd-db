use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    sync::{Arc, Mutex, MutexGuard, OnceLock, RwLock},
};

use kernel_change::{
    RevisionEffectResidualChainCertificate, RevisionEffectResidualCubeLayerCertificate,
    RevisionEffectResidualMixedChainCertificate, RevisionEffectResidualNormalizedLayerCertificate,
    RevisionEffectResidualSquareChainCertificate, RevisionEffectResidualSquareLayerCertificate,
    RewriteActionLaw, RewriteLawSetId, RewriteResidualCubeCertificate, RewriteSpecId,
};
use kernel_durability::{
    DurabilityError, DurableArtifactCore, DurableClientIntent, DurableCommitReceipt,
    DurableEffectKind, DurableGenerationReceipt, DurableMaterializationSpec,
    DurableMigrationComplement, DurablePhysicalArtifactSpec, DurableRelationLayoutKind,
    DurableRelationMutation, DurableRelationResolution, DurableRelationRewriteIntent,
    DurableRevisionChange, DurableRevisionDescriptor, DurableRevisionEffectRecord,
    DurableRevisionStore, DurableSemanticKeyPart, DurableTransactionIntent,
    DurableTransactionOutcome, IdempotencyEpoch, RecoveryScan, RevisionDurability,
    SemanticChangeEvent,
};
pub use kernel_durability::{
    DurableModelDelta, StorageAeadAlgorithm, StorageEncryption, StorageEncryptionKey,
    StorageEncryptionKeyInitError,
};
use kernel_identity::{DenseEntityIds, LocalEntityId};
use kernel_model::Value;
use kernel_persistent::{PersistentOrdMap, PersistentOrdSet, PersistentVecWithPage};

type PersistentPhysicalVec<T> = PersistentVecWithPage<T, 32>;
use kernel_query::{
    AggregateSpec, Impact, MaterializedRelPlanState, OrderComparison, OrderDirection,
    PreparedRelationRewrite, RelExpr, RelObservationGuard, RelQueryError, RelType,
    RelationBaseWitness, RelationDelta, RelationSupportWitness, RelationValue,
    StorageResolvedRelationDelta,
};
/// Physical slot identity within an installed relation.
///
/// This domain deliberately differs from a semantic occurrence
/// (`kernel_types::StableRowHandle`): physical slots may be recycled with
/// incremented generations while semantic occurrences are never recycled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PhysicalRowId {
    pub slot: usize,
    pub generation: u64,
}

impl PhysicalRowId {
    /// Compatibility encoding for the query engine's storage-local scan key.
    /// This is not a semantic Carrier occurrence and must never be used to
    /// resolve a `RelationBaseWitness` occurrence.
    #[must_use]
    pub(crate) const fn storage_scan_handle(self) -> kernel_types::StableRowHandle {
        kernel_types::StableRowHandle {
            slot: self.slot,
            generation: self.generation,
        }
    }
}

use kernel_types::{ClientTransactionId, EqClassId, RevisionId, RevisionObservableId, SemanticId};

pub mod advisor;
pub mod algebraic_native;
pub mod fiber_retention_physical;
pub mod fiber_retention_plan;

pub use advisor::{
    AdvisorTelemetry, ArtifactTelemetry, PhysicalCapability, PhysicalPressurePolicy,
    PhysicalPressureSample, PhysicalWorkEstimate, ResourceFootprint, ResourceFootprintError,
    SemanticFiberDemand, SemanticFiberProfile, TelemetryDecayPolicy, UnifiedAdvisorPolicy,
};
pub use fiber_retention_physical::{FiberPhysicalAtom, physical_resource_spec};
pub use fiber_retention_plan::{
    CompiledFiberRetentionPlan, FiberObservationDemand, FiberObservationKey, FiberPlanOrigin,
    FiberReadWorkEnvelope, FiberRealizerRule, FiberResourceCost, FiberResourceSpec,
    FiberRetentionCompileError, FiberRetentionCompiler, ProtectedFiberPlan,
};

// HOSTILE inventory markers remain intentionally terse and grep-able while the mechanical
// source parts are promoted into real modules. Format: HOSTILE[pass][classification][:problem].
// ACTIVE = production authority/path; RECOVERY = deliberate reconstruction boundary;
// RESIDUE = structural cleanup debt; PAYER = open hot-path
// cost. These markers are temporary scaffolding for the module-boundary cleanup after Pass167.

const _: () = assert!(
    kernel_semantic_index::KEY_ENCODING_REVISION
        == kernel_semantics::CANONICAL_EQ_KEY_ENCODING_VERSION as u64
);

fn saturating_usize_sum(values: impl Iterator<Item = usize>) -> usize {
    values.fold(0_usize, usize::saturating_add)
}

// Native storage and runtime data vocabulary remain root-owned so every promoted implementation
// module shares one stable type boundary. Behavior-heavy ownership lives in real submodules below.
include!("native_storage.rs");
mod direct_relation_root;
mod fused_i64_pair;
pub use direct_relation_root::{
    DirectChunkEncoding, DirectGammaPairCandidate, DirectGammaPairCell, DirectGammaPairRoot,
    DirectRelationCandidate, DirectRelationCell, DirectRelationRoot, DirectRelationSetCandidate,
    DirectRelationSetCell, DirectRelationSetRoot, SourceIssuedFiniteRelationEdit657,
};
pub use fused_i64_pair::wal_v1::{FusedImageWalV1, FusedWalError, FusedWalRecovery};
pub use fused_i64_pair::{
    FusedI64PairCandidate, FusedI64PairCell, FusedI64PairRoot, FusedI64StorageStats,
};
mod migration_physical;
mod native_relation;
pub use migration_physical::{
    MixedMigrationCutoverCertificate, MixedMigrationPhysicalAuthority,
    MixedMigrationRelationCoordinate, MixedMigrationRelationCursor, MixedMigrationRevisionView,
    RowLocalMigrationCursor,
};
mod physical_delta;
mod semantic_key;
mod semantic_quotient_physical;
mod semantic_quotient_store;
mod semantic_rows;
include!("physical_recovery_types.rs");
mod storage_impl;
#[doc(inline)]
pub use storage_impl::PhysicalStore;
pub use storage_impl::*;
mod runtime_impl;
// HOSTILE[P171][ACTIVE][CLEAN]: revision/commit/runtime protocol ownership now lives in
// runtime_impl/types.rs; this root re-export preserves the established crate API only.
#[cfg(test)]
pub(crate) use runtime_impl::RevisionTransitionRequest;
#[cfg(test)]
pub(crate) use runtime_impl::benchmark_retained_epoch_first_conflict_for_test;
pub use runtime_impl::{
    CurrentSchemaBridge, DerivedMixedRevisionTransitionRequest537,
    DerivedRelationRewriteTransitionRequest, DerivedRelationTransitionRequest,
    DurableMaterializationConfigOutcome, DurableRuntime, DurableRuntimeCheckpointError,
    DurableRuntimeCommitError, DurableRuntimeCommitOutcome, DurableRuntimeCommitReceipt,
    DurableRuntimeHistoricalError, DurableRuntimeSupervisor, FullRevisionTransitionRequest,
    HistoricalSource1054, HistoryCanonicalKey1064, InProcessRevisionPublicationNotifier,
    MaterializationOutputDeltaMap, MixedRevisionTransitionRequest, NativeSourceWatchCursor934,
    PinnedDirectRelationRead, PreparedCoherentResolutionTransition,
    PreparedRuntimeRevisionTransition, PreparedSchemaAwarePublication, ProductOutputRange1128,
    RepairCandidateProvider, RepairSearchOutcome, RepairSearchPolicy, RepairSearchReport,
    RetainedHistoricalEpoch, RevisionAndMaterializationsTransitionRequest, RevisionCommitChange,
    RevisionCommitDescriptor, RevisionGroupAdmission1215, RevisionGroupMember1214,
    RevisionRelationMutation, RevisionRelationRewrite, RevisionRewriteTransitionRequest,
    RowlessMixedRevisionTransitionRequest465, RowlessRecoveryScope591, RuntimeDurabilityBackend,
    RuntimeGuardObservationFootprint, RuntimeHistoricalHistory1043, RuntimeHistoricalSnapshotError,
    RuntimeHistoryCoordinate, RuntimeHistoryEffect, RuntimeHistoryEffectKind,
    RuntimeHistoryFootprint, RuntimeHistoryRebaseCertificate, RuntimeHistoryRebaseConflict,
    RuntimeHistoryRebaseOutcome, RuntimeHistoryRelationMutation, RuntimeHistoryReversibility,
    RuntimeInvariantClosureCertificate, RuntimeJointCausalObservationGroup,
    RuntimeMaterializationSpec, RuntimeMaterializationState, RuntimeObservationGuard,
    RuntimePublicationEffect, RuntimeReadSource1054, RuntimeRecoveryError,
    RuntimeRelationalCausalObservation, RuntimeRepairCandidate, RuntimeRepairObservationTransport,
    RuntimeRepairRelationMutation, RuntimeRevisionBundle, RuntimeRevisionCell,
    RuntimeRevisionDerivationError, RuntimeRevisionPublicationNotifier,
    RuntimeRevisionPublicationWaitHandle, RuntimeRevisionPublicationWaitOutcome,
    RuntimeRevisionSnapshot, RuntimeRewriteIntent, RuntimeRootVersion,
    RuntimeSourceCausalReceipt639, RuntimeSourceHeadInverse640, RuntimeStorageOptions,
    RuntimeTransitionRebaseCertificate, RuntimeTransitionRebaseConflict,
    RuntimeTransitionRebaseOutcome, RuntimeViolationState, SchemaAwareFieldTransitionRequest,
    SchemaAwareFormationContextWitness, SchemaEpochFormationSeal, SealedRuntimeRevisionTransition,
    SourceEpochBinding, SourceHandleTransport508,
};
#[cfg(target_os = "linux")]
pub use runtime_impl::{
    StrictCustodyWitness1022, StrictNativeCustodyService1022, StrictNativeSourceCustodyService1026,
    StrictSourceLane1026,
};

mod recovery;
pub use recovery::*;
mod plan;
pub use plan::*;
mod execution;
mod filter_shape;
mod join_access;
mod join_shape;
mod multiway;
mod preparation;
pub use preparation::*;

#[cfg(test)]
mod tests;

mod positive_recursive;
pub use positive_recursive::PreparedPositiveRecursivePlan;

#[cfg(all(test, feature = "allocation-probe"))]
#[global_allocator]
static PROCESS_HEAP_PROBE1036: cfmd_allocator::HeapProbe = cfmd_allocator::HeapProbe;

mod allocation_phase1037;
