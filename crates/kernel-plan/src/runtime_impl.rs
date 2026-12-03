use super::{
    Arc, BTreeMap, BTreeSet, ClientTransactionId, DurabilityError, DurableArtifactCore,
    DurableClientIntent, DurableCommitReceipt, DurableEffectKind, DurableGenerationReceipt,
    DurableMaterializationSpec, DurableMigrationComplement, DurableModelDelta,
    DurablePhysicalArtifactSpec, DurableRelationLayoutKind, DurableRelationMutation,
    DurableRelationResolution, DurableRelationRewriteIntent, DurableRevisionChange,
    DurableRevisionDescriptor, DurableRevisionEffectRecord, DurableRevisionStore,
    DurableTransactionIntent, DurableTransactionOutcome, I64IndexAdvisorReport, I64IndexBinding,
    IdempotencyEpoch, Impact, LayoutBinding, MaterializedRelPlanState, Mutex, MutexGuard,
    NativeRelation, OrderedViewError, OrderedViewSnapshot, PersistentOrdMap, PersistentOrdSet,
    PhysicalArtifactAdvisorPolicy, PhysicalExecutionError, PhysicalPressurePolicy,
    PhysicalPressureSample, PhysicalRecoveryPolicy, PhysicalRecoveryReport, PhysicalStore,
    PreparedRelationRewrite, RelExpr, RelObservationGuard, RelationBaseWitness, RelationDelta,
    RelationSupportWitness, RelationValue, RevisionDurability,
    RevisionEffectResidualChainCertificate, RevisionEffectResidualCubeLayerCertificate,
    RevisionEffectResidualMixedChainCertificate, RevisionEffectResidualNormalizedLayerCertificate,
    RevisionEffectResidualSquareChainCertificate, RevisionEffectResidualSquareLayerCertificate,
    RevisionId, RewriteActionLaw, RewriteLawSetId, RewriteResidualCubeCertificate, RewriteSpecId,
    RwLock, SemanticChangeEvent, SemanticId, SemanticIndexBinding, SemanticIndexKeyPart,
    SemanticIndexWorkloadSample, SemanticKeyStatistics, StorageResolvedRelationDelta,
    UnifiedAdvisorPolicy, UnifiedAdvisorTelemetry, UnifiedObservableAdvisorReport, Value, VecDeque,
};
use crate::PhysicalRowId;
use crate::native_relation::materialize_native_row;
use crate::recovery::{RecoveryGammaCompiler, durable_physical_artifact_is_advisor_managed};
use crate::semantic_rows::relation_value_matches_revision_relation;
use crate::storage_impl::{PhysicalRecoveryInputs, UnifiedObservableAdvisorInputs};
use kernel_query::RelCausalCapsule;
use std::sync::RwLockWriteGuard;
include!("runtime_impl/durable/admission1090.rs");
include!("runtime_impl/causal_key_product1127.rs");
include!("runtime_impl/causal_payload_product1130.rs");
include!("runtime_impl/causal_tree_rank1131.rs");
include!("runtime_impl/owner_types.rs");
include!("runtime_impl/types.rs");
include!("runtime_impl/plan_factor_source700.rs");
include!("runtime_impl/ownership_receipt439.rs");
include!("runtime_impl/cascade_producer449.rs");
include!("runtime_impl/cascade_effect450.rs");
include!("runtime_impl/cascade_provenance452.rs");
include!("runtime_impl/lifecycle_receipt441.rs");
include!("runtime_impl/bundle.rs");
include!("runtime_impl/durable.rs");

#[cfg(test)]
include!("runtime_impl/test_support.rs");
