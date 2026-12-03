mod product_compound1143;
pub use product_compound1143::ClassTransform1144;
use std::collections::{BTreeMap, BTreeSet};
mod access;
mod carrier_observation;
mod structural_product1134;
pub use structural_product1134::{ProductAtom1142,ProductWord1142,structural_consumed_roles1141,StructuralProduct1134,StructuralRole1134,StructuralRoleKind1134,StructuralDifference1136,FirstWitnessCut1170,FirstWitnessGeometry1174,ReductionCut1171,ReductionResult1174,TopKCut1178,ProductOrderPredicate1185};
mod composition;
mod conditioned_projection1218;
mod cq_semantic_identity;
mod delta_abi;
mod delta_kernels;
mod delta_materialization;
mod differential_api;
mod differential_program;
mod exact_measure;
mod execgraph;
pub mod factor_program;
#[cfg(test)]
mod factorized_count_rnd;
mod group;
mod join;
mod linear_island;
mod maintained_delta_kernels;
mod maintained_plan;
mod prepared_rel;
mod projection;
mod quotient;
mod recursive_query;
mod rel_eval;
mod rel_model;
mod relation_oracles;
mod relation_state;
mod relational_operators;
mod scalar_query;
mod support_transition_law709;
mod topk;
mod snapshot_topk;
pub use access::RelReadFootprint;
pub use delta_abi::{
    AdaptiveDelta, BinaryDeltaKernel, CompactDelta, CompiledDeltaEdgeIdentity, DeltaSink,
    DeltaView, ExactDelta, ExactDeltaSink, ExactDeltaView, ExactWeighted, InlineDelta,
    PlannedDeltaEffect, RelationDeltaView, UnaryDeltaKernel, ValidatedTransitionFrame, Weighted,
};

// Crate-internal exact row carrier shared by maintained execution owners.
type MaintainedDelta = ExactDelta<Row>;
use delta_kernels::{
    rel_delta_distinct, rel_delta_filter, rel_delta_filter_columns, rel_delta_filter_order_const,
    rel_delta_project_bag, rel_delta_project_set, rel_delta_scan,
};
#[cfg(test)]
use delta_materialization::{
    exact_delta_from_legacy, exact_delta_to_legacy_checked, materialize_delta_view,
    relation_delta_materialization_count, reset_relation_delta_materialization_count,
};
use delta_materialization::{materialize_exact_delta_view, materialize_exact_quotient_delta_view};
pub use differential_api::{
    rel_delta_by_recompute, rel_delta_optimized, relation_deltas_semantically_equivalent,
};
#[cfg(test)]
use exact_measure::exact_integer_to_i64;
use exact_measure::{apply_exact_to_natural, exact_natural_difference};
pub use execgraph::{
    ExecutionInputSlot, NodeId, NodeInbox, PreparedRelGraph, UnifiedTransitionProgram,
    UnifiedTransitionScratch,
};
pub use linear_island::{
    BarrierKernelClass, CompiledDeltaProgram, LinearIslandNormalForm, LinearIslandPredicate,
};
#[cfg(test)]
use maintained_delta_kernels::project_bag_delta_view;
pub use maintained_plan::{
    MaterializedRelPlanState, RelCausalCapsule, RelObservationForest, RelObservationForestNodeId,
    SourcePlanFactorCountWitness699, SourceMultiRootFactorCountWitness702,
    SourceCountExactSumFactorWitness705, SourceTypedGraphReplay710,
    SourceQuotientMassReplay711, SourceQuotientOperatorReplay712, SourceQuotientOperatorNode712,
    SourceOccurrenceValueWitness713, SourceCarrierLineage714, SourceCarrierOrder715, SourceCarrierEndpoint1053, SourceCarrierOverlay1053, SourceHistoricalOrder1110,
};
use projection::{project_row, project_rows};
use relation_oracles::{
    bidirectional_unmatched_semantic_rows, canonical_row_multiset_counts,
    rows_as_multisets_equivalent, rows_semantically_equal, unmatched_semantic_rows,
};
pub use relation_oracles::{
    check_derivative_law, rel_derivative_by_recompute, rel_impact_by_recompute,
};
#[cfg(test)]
use relation_oracles::{
    relation_values_semantically_equivalent, rows_as_multisets_equivalent_by_matching,
    unmatched_semantic_rows_by_matching,
};
pub use relational_operators::{
    anti_join_relation_values, difference_relation_values, union_relation_values,
};
use relational_operators::{
    distinct_rows, distinct_rows_with_canonical_keys, group_relation_value, query_types_compatible,
    relation_column_equivalence, validate_query_equivalence, value_shape_matches_type,
};
pub use scalar_query::{
    ExactQuery, Expr, Impact, QueryError, QueryResult, QueryTypeError, derivative_by_recompute,
    derivative_seq_splice, impact_by_recompute,
};

pub use carrier_observation::{
    CarrierObservationEffect, PayloadProductProjection1130, ProductBranch1133, ProductBranchPredicate1133, KeyProductPlan1127, ObservationRow, WorkloadSelectedObservationPlan,
};
pub use composition::MaterializedJoinGroupTopKState;

pub use differential_program::{
    OccurrenceAdmissionPlan1107, OccurrenceAdmissionBound1107, OrderedOccurrenceGraph1105, OrderedOccurrence1105, OrderedOccurrenceRow1260, Derivation1105, RetainedDerivation1291, OccurrenceOrder1105, RetainedOrder1295, OccurrenceChange1105, ScanOccurrenceChange1105, OccurrenceWork1105, OrderedOccurrenceForest1232, PreparedOrderedOccurrence1571,
    CoveredPreviewBudget1252, CoveredPreviewReservation1252, ReplayBackingAllocation1257, ReplayHeaderCharge1257, RetirementBackingLoan1257,
    RelDifferentialClass, RelDifferentialProgram, RelDifferentialStateRequirement,
    RelObservationGuard, RelObservationKey,
};
use factor_program::FactorBlockerProgram;
#[cfg(test)]
use factor_program::{
    FactorBlockerKind, FactorBlockerProjectionBuildSpec, PersistentFactorBlockerProjection,
};
pub use group::MaterializedGroupDeltaState;
pub use join::MaterializedJoinDeltaState;
use kernel_change::{
    Change, FineChange, FineChangeKind, PreparedRewrite, PreparedStructuralRewrite,
    RewriteActionLaw, RewriteEffect, RewriteFootprint, RewriteSpec, SemanticWriteCoordinate,
    StructuralRewriteEffect,
};
use kernel_model::Value;
pub use prepared_rel::PreparedRelExpr;
use quotient::CanonicalRowPositionIndex;
pub use quotient::{CanonicalRowKey, canonical_row_key, canonical_row_mass_eq1076};
pub use recursive_query::{
    CompactRecursiveBag, FixpointCall, PositiveRecursiveRowAtom, PositiveRecursiveRowRule,
};
use rel_eval::collect_rel_source_relations;
pub use rel_model::{
    AggregateSpec, OrderComparison, OrderDirection, RelExpr, RelQueryError, RelQueryResult,
    RelType, RelationReadSource, RelationValue, Row,
};
use rel_model::{relation_column_equivalences, relation_value_from_rows};
#[cfg(test)]
use relation_state::apply_relation_delta_to_value;
use relation_state::validate_exact_delta_view_rows;
pub use relation_state::{
    B1ProductAxis1125, B1ProductBirth1125, B1ProductRange1125,
    CertifiedCanonicalRowKey, DeferredOccurrenceAuthority, GammaPagePartitionEvidence, MaterializedRelDeltaState,
    MaterializedSetSupportState, PreparedRelationRewrite, RelationBaseDeltaAdvance, RelationBaseUpdateAdvance644, RelationBaseMixedAdvance652,
    RelationBaseWitness, RelationDelta, RelationOccurrenceCertificate, RelationRowCanonicalizer,
    RelationScanOccurrenceSeed, RelationSupportWitness, SourceGammaSupportImage662, SourceGammaSupportKind662, RelationWitnessStorageProbe,
    RelationWitnessStorageStats, StorageResolvedRelationDelta,
};
pub use topk::MaterializedTopKDeltaState;

// Relational tests remain mechanically included until their owner boundaries are cleaned.
include!("parts/relational_tests.rs");

pub mod gamma_primary_cfmd;
