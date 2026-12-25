use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    sync::Arc,
};

use kernel_model::Value;
use kernel_persistent::{PersistentOrdMap, PersistentVec};

use crate::{
    Impact, MaintainedDelta,
    cq_semantic_identity::{CqSemanticIdentity, semantic_cq_identity},
    delta_abi::{
        CompiledDeltaEdgeIdentity, ExactDeltaSink, ExactDeltaView, ValidatedTransitionFrame,
    },
    delta_kernels::{rel_delta_filter, rel_delta_filter_columns, rel_delta_filter_order_const},
    delta_materialization::{maintained_delta_from_relation_delta, materialize_exact_delta_view},
    differential_program::{RelDifferentialProgram, RelDifferentialStateRequirement},
    execgraph::{ExecutionInputSlot, NodeId, NodeInbox, UnifiedTransitionScratch},
    factor_program::{
        FactorBlockerProgram, FactorBlockerProjectionPatch, FactorBlockerTerminalIdentity,
        FactorDecompositionStats, FactorDecompositionWitness, FactorMassSeedCatalog, FactorProgram,
        FactorStateCandidate, FactorWorkloadPlan, PersistentFactorBlockerProjection,
        PersistentFactorPatch, PersistentFactorState,
    },
    group::{GroupCommitPatch, MaterializedGroupDeltaState},
    join::{JoinDeltaPatch, MaterializedJoinDeltaState},
    maintained_delta_kernels::{
        OrderFilterSpec, filter_columns_delta_view, filter_delta_view, filter_order_delta_view,
        project_bag_delta_view, project_delta_view,
    },
    projection::project_rows,
    quotient::{
        CanonicalRowPositionIndex, canonical_row_position_index,
        canonical_row_position_index_from_keys,
    },
    rel_model::{
        RelExpr, RelQueryError, RelType, RelationReadSource, RelationValue, Row,
        relation_column_equivalences, relation_value_from_rows,
    },
    relation_state::{
        MaintainedScanCommitPatch, MaterializedSetSupportState, RelationDelta,
        RelationScanOccurrenceSeed, SetSupportPatch, StorageResolvedRelationDelta,
        StorageResolvedScanPatch, commit_relation_mutation, plan_relation_mutation,
    },
    topk::{MaterializedTopKDeltaState, TopKDeltaPatch},
};
mod continuation_bridge699;
mod continuation_bridge702;
mod continuation_bridge705;
mod source_carrier_endpoint1053;
mod source_carrier_lineage714;
mod source_carrier_order715;
mod source_graph_replay710;
mod source_native_cohort1160;
mod source_native_count1157;
mod source_native_mixed1159;
mod source_occurrence_values713;
mod source_quotient_operator712;
mod source_quotient_replay711;
pub use continuation_bridge699::SourcePlanFactorCountWitness699;
pub use continuation_bridge702::SourceMultiRootFactorCountWitness702;
pub use continuation_bridge705::SourceCountExactSumFactorWitness705;
pub use source_carrier_endpoint1053::{
    SourceCarrierEndpoint1053, SourceCarrierOverlay1053, SourceHistoricalOrder1110,
};
pub use source_carrier_lineage714::SourceCarrierLineage714;
pub use source_carrier_order715::SourceCarrierOrder715;
pub use source_graph_replay710::SourceTypedGraphReplay710;
pub use source_occurrence_values713::SourceOccurrenceValueWitness713;
pub use source_quotient_operator712::{
    SourceQuotientOperatorNode712, SourceQuotientOperatorReplay712,
};
pub use source_quotient_replay711::SourceQuotientMassReplay711;

#[cfg(debug_assertions)]
use crate::{
    delta_materialization::materialize_exact_delta_view_uncounted,
    differential_api::relation_deltas_semantically_equivalent,
    relation_oracles::relation_values_semantically_equivalent,
};

/// Immutable exact Γ-DTC state captured for a relational causal observation.
///
/// Live single-query capture may own one `MaterializedRelPlanState`; reopen may
/// instead reference one root of a shared multi-root `RelObservationForest`.
/// Both are derived runtime authority over the same Γ-DTC semantics. Neither
/// representation introduces a durable capsule/node identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelCausalCapsule {
    payload: RelCausalCapsulePayload,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum RelCausalCapsulePayload {
    Plan(Arc<MaterializedRelPlanState>),
    Forest {
        forest: Arc<RelObservationForest>,
        root: usize,
    },
}

impl RelCausalCapsule {
    pub fn capture(state: &MaterializedRelPlanState) -> Result<Self, RelQueryError> {
        if state.revision().is_none() {
            return Err(RelQueryError::RevisionBindingMismatch);
        }
        Ok(Self {
            payload: RelCausalCapsulePayload::Plan(Arc::new(state.clone())),
        })
    }

    pub fn capture_forest_root(
        forest: Arc<RelObservationForest>,
        root: usize,
    ) -> Result<Self, RelQueryError> {
        if forest.root_revision(root).is_none() || forest.root_node(root).is_none() {
            return Err(RelQueryError::RevisionBindingMismatch);
        }
        Ok(Self {
            payload: RelCausalCapsulePayload::Forest { forest, root },
        })
    }

    #[must_use]
    pub fn revision(&self) -> kernel_types::RevisionId {
        match &self.payload {
            RelCausalCapsulePayload::Plan(state) => state
                .revision()
                .expect("causal capsule is always revision-bound"),
            RelCausalCapsulePayload::Forest { forest, root } => forest
                .root_revision(*root)
                .expect("causal forest capsule root is always revision-bound"),
        }
    }

    #[must_use]
    pub fn query(&self) -> &RelExpr {
        match &self.payload {
            RelCausalCapsulePayload::Plan(state) => state.query(),
            RelCausalCapsulePayload::Forest { forest, root } => forest
                .root_expression(*root)
                .expect("causal forest capsule root must exist"),
        }
    }

    /// The durability layer may distinguish the original Plan from a cold
    /// reconstructed Forest only when an explicit source-issued proof exists.
    #[must_use]
    pub fn is_plan_origin700(&self) -> bool {
        matches!(self.payload, RelCausalCapsulePayload::Plan(_))
    }

    #[must_use]
    pub fn source_transition_epoch692(&self) -> u64 {
        match &self.payload {
            RelCausalCapsulePayload::Plan(plan) => plan.transition_epoch,
            RelCausalCapsulePayload::Forest { forest, .. } => forest.transition_epoch,
        }
    }

    /// Bind the exact epoch from the original WAL-issued observation, rather than
    /// claiming that backward replay has the same formation chronology.
    /// The caller must authenticate the originating durable observation first.
    #[must_use]
    pub fn with_source_issued_transition_epoch692(&self, epoch: u64) -> Self {
        if self.source_transition_epoch692() == epoch {
            return self.clone();
        }
        match &self.payload {
            RelCausalCapsulePayload::Plan(plan) => {
                let mut plan = plan.as_ref().clone();
                plan.transition_epoch = epoch;
                Self {
                    payload: RelCausalCapsulePayload::Plan(Arc::new(plan)),
                }
            }
            RelCausalCapsulePayload::Forest { forest, root } => {
                let mut forest = forest.as_ref().clone();
                forest.transition_epoch = epoch;
                Self {
                    payload: RelCausalCapsulePayload::Forest {
                        forest: Arc::new(forest),
                        root: *root,
                    },
                }
            }
        }
    }

    /// Source-only Forest owner coordinates. Pointer equality is used exclusively
    /// while issuing a cohort, never serialized or interpreted during replay.
    #[must_use]
    pub fn forest_source_route732(&self) -> Option<(usize, usize, usize, usize, usize)> {
        let RelCausalCapsulePayload::Forest { forest, root } = &self.payload else {
            return None;
        };
        Some((
            Arc::as_ptr(forest) as usize,
            *root,
            forest.root_count(),
            forest.root_node(*root)?,
            forest.unique_node_count(),
        ))
    }

    /// Selected factor owner within this immutable Forest (not a durable identity).
    pub fn native_factor_owner_route1161(&self) -> Option<usize> {
        let RelCausalCapsulePayload::Forest { forest, root } = &self.payload else {
            return None;
        };
        forest.factor_owner_route(*root)
    }

    /// Evaluates the retained observation against its own immutable Γ-DTC state.
    /// Equality of this output is necessary, but not sufficient, for equivalence
    /// of future causal impacts across distinct Plan and Forest representations.
    pub fn observed_value683(
        &self,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationValue, RelQueryError> {
        match &self.payload {
            RelCausalCapsulePayload::Plan(state) => state.output_value(context, registry),
            RelCausalCapsulePayload::Forest { forest, root } => {
                forest.root_output_value(*root, context, registry)
            }
        }
    }

    /// Exact cross-representation continuation admission for an unshared,
    /// non-factorized operator graph. This does not infer operator identity
    /// from the output or a sample delta: every typed node, edge, schema
    /// binding, revision and transition epoch must be identical. Shared or
    /// factorized forests remain intentionally outside this certificate.
    #[must_use]
    pub fn certifies_exact_unshared_continuation684(&self, other: &Self) -> bool {
        match (&self.payload, &other.payload) {
            (RelCausalCapsulePayload::Plan(a), RelCausalCapsulePayload::Plan(b)) => a == b,
            (
                RelCausalCapsulePayload::Forest {
                    forest: a,
                    root: ar,
                },
                RelCausalCapsulePayload::Forest {
                    forest: b,
                    root: br,
                },
            ) => ar == br && a == b,
            (
                RelCausalCapsulePayload::Plan(plan),
                RelCausalCapsulePayload::Forest { forest, root },
            )
            | (
                RelCausalCapsulePayload::Forest { forest, root },
                RelCausalCapsulePayload::Plan(plan),
            ) => {
                if *root != 0
                    || forest.roots.len() != 1
                    || forest.factor_root_programs[0].is_some()
                    || forest.factor_owner_routes[0].is_some()
                    || plan.query != forest.root_expressions[0]
                    || plan.semantic_context != forest.semantic_context
                    || plan.result_type != forest.root_result_types[0]
                    || plan.revision != forest.root_revisions[0]
                    || plan.transition_epoch != forest.transition_epoch
                {
                    return false;
                }
                let graph = plan.differential.physical_program().execution_graph();
                let count = graph.node_count();
                if count == 0
                    || count != forest.cells.len()
                    || count != plan.arena.len()
                    || forest.roots[0] != graph.root()
                {
                    return false;
                }
                (0..count).all(|node| {
                    let Some(cell) = forest.cells.get(node) else {
                        return false;
                    };
                    let Some(planned) = plan.arena.get(node) else {
                        return false;
                    };
                    if cell.state.as_ref() != planned.as_ref() {
                        return false;
                    }
                    match cell.inputs {
                        RelObservationForestInputs::Source => {
                            graph.unary_input(node).is_none()
                                && graph.binary_inputs(node).is_none()
                                && matches!(
                                    planned.kind,
                                    FlatMaintainedRelPlanNodeKind::Scan { .. }
                                )
                        }
                        RelObservationForestInputs::Unary(input) => {
                            graph.unary_input(node) == Some(input)
                        }
                        RelObservationForestInputs::Binary { left, right } => {
                            graph.binary_inputs(node) == Some((left, right))
                        }
                        RelObservationForestInputs::Direct => false,
                    }
                })
            }
        }
    }

    /// Certifies source-issued continuation across cold rebuilt relational state.
    /// Plan/Forest admission requires exact non-factorized operator equivalence;
    /// factorized continuation requires two independently issued Forest states
    /// with identical retained factor tables, owner routes and dispatch topology.
    /// A Plan cannot acquire Factor continuation authority from equal outputs.
    #[must_use]
    pub fn certifies_exact_shared_continuation691(
        &self,
        other: &Self,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> bool {
        if let (
            RelCausalCapsulePayload::Forest {
                forest: issued,
                root: issued_root,
            },
            RelCausalCapsulePayload::Forest {
                forest: recovered,
                root: recovered_root,
            },
        ) = (&self.payload, &other.payload)
        {
            if [issued.as_ref(), recovered.as_ref()].iter().all(|forest| {
                forest.factor_nodes.is_empty()
                    && forest.factor_root_programs.iter().all(Option::is_none)
                    && forest.factor_owner_routes.iter().all(Option::is_none)
            }) {
                return self.certifies_exact_unshared_continuation684(other);
            }
            return issued_root == recovered_root
                && issued == recovered
                && issued.certifies_factorized_source_topology698(registry)
                && recovered.certifies_factorized_source_topology698(registry);
        }
        let (plan, forest, root) = match (&self.payload, &other.payload) {
            (
                RelCausalCapsulePayload::Plan(plan),
                RelCausalCapsulePayload::Forest { forest, root },
            )
            | (
                RelCausalCapsulePayload::Forest { forest, root },
                RelCausalCapsulePayload::Plan(plan),
            ) => (plan.as_ref(), forest.as_ref(), *root),
            _ => return self.certifies_exact_unshared_continuation684(other),
        };
        if forest.factor_root_programs.iter().any(Option::is_some)
            || forest.factor_owner_routes.iter().any(Option::is_some)
            || !forest.factor_nodes.is_empty()
            || forest.root_expressions.get(root) != Some(&plan.query)
            || plan.semantic_context != forest.semantic_context
            || forest.root_result_types.get(root) != Some(&plan.result_type)
            || forest.root_revisions.get(root) != Some(&plan.revision)
            || plan.transition_epoch != forest.transition_epoch
            || forest.roots.len() <= root
        {
            return false;
        }
        let cells = forest.cells.iter().cloned().collect::<Vec<_>>();
        if forest.fanout.len() != cells.len()
            || forest.fanout_plans.len() != cells.len()
            || forest
                .fanout
                .iter()
                .zip(forest.fanout_plans.iter())
                .any(|(edges, retained)| {
                    RelObservationForest::compile_fanout_plan(
                        edges,
                        &cells,
                        forest.semantic_context.context(),
                        registry,
                    )
                    .map_or(true, |issued| issued != *retained)
                })
        {
            return false;
        }
        let graph = plan.differential.physical_program().execution_graph();
        let Some(&forest_root) = forest.roots.get(root) else {
            return false;
        };
        if !forest
            .root_routes
            .get(forest_root)
            .is_some_and(|routes| routes.contains(&root))
            || !plan.query.scan_relations().iter().all(|relation| {
                forest
                    .roots_by_relation
                    .get(relation)
                    .is_some_and(|routes| routes.contains(&root))
            })
        {
            return false;
        }
        let mut pending = vec![(graph.root(), forest_root)];
        let mut plan_nodes = BTreeMap::new();
        while let Some((plan_id, forest_id)) = pending.pop() {
            if let Some(&known) = plan_nodes.get(&plan_id) {
                if known != forest_id {
                    return false;
                }
                continue;
            }
            plan_nodes.insert(plan_id, forest_id);
            let Some(expected) = plan.arena.get(plan_id) else {
                return false;
            };
            let Some(actual) = forest.cells.get(forest_id) else {
                return false;
            };
            let mut normalized = actual.state.as_ref().clone();
            let edges = match actual.inputs {
                RelObservationForestInputs::Source => {
                    if graph.unary_input(plan_id).is_some()
                        || graph.binary_inputs(plan_id).is_some()
                        || !matches!(normalized.kind, FlatMaintainedRelPlanNodeKind::Scan { .. })
                    {
                        return false;
                    }
                    if let FlatMaintainedRelPlanNodeKind::Scan { relation, .. } = normalized.kind {
                        if forest.sources.get(&relation) != Some(&forest_id) {
                            return false;
                        }
                    }
                    Vec::new()
                }
                RelObservationForestInputs::Unary(forest_input) => {
                    let Some(plan_input) = graph.unary_input(plan_id) else {
                        return false;
                    };
                    if !normalized.kind.replace_unary_input691(plan_input) {
                        return false;
                    }
                    vec![(plan_input, forest_input, ExecutionInputSlot::Unary)]
                }
                RelObservationForestInputs::Binary { left, right } => {
                    let Some((plan_left, plan_right)) = graph.binary_inputs(plan_id) else {
                        return false;
                    };
                    if !normalized
                        .kind
                        .replace_binary_inputs691(plan_left, plan_right)
                    {
                        return false;
                    }
                    vec![
                        (plan_left, left, ExecutionInputSlot::Left),
                        (plan_right, right, ExecutionInputSlot::Right),
                    ]
                }
                RelObservationForestInputs::Direct => return false,
            };
            if normalized != **expected
                || graph.result_type(plan_id) != Some(&actual.state.result_type)
            {
                return false;
            }
            for (plan_child, forest_child, slot) in edges {
                if !forest.fanout.get(forest_child).is_some_and(|fanout| {
                    fanout
                        .iter()
                        .any(|edge| edge.node == forest_id && edge.slot == slot)
                }) {
                    return false;
                }
                pending.push((plan_child, forest_child));
            }
        }
        plan_nodes.len() == graph.node_count()
    }

    #[must_use]
    pub fn source_relations(&self) -> BTreeSet<kernel_types::SemanticId> {
        self.query().scan_relations()
    }

    #[must_use]
    pub fn source_occurrence_counts(&self) -> BTreeMap<kernel_types::SemanticId, usize> {
        fn collect(expression: &RelExpr, out: &mut BTreeMap<kernel_types::SemanticId, usize>) {
            match expression {
                RelExpr::Scan(relation) => *out.entry(*relation).or_default() += 1,
                RelExpr::FilterEqConst { input, .. }
                | RelExpr::FilterOrderConst { input, .. }
                | RelExpr::FilterEqColumns { input, .. }
                | RelExpr::Project { input, .. }
                | RelExpr::Distinct { input, .. }
                | RelExpr::Group { input, .. }
                | RelExpr::TopKWithTies { input, .. }
                | RelExpr::PromoteToBag(input) => collect(input, out),
                RelExpr::JoinEq { left, right, .. }
                | RelExpr::Difference { left, right }
                | RelExpr::Union { left, right }
                | RelExpr::AntiJoin { left, right, .. } => {
                    collect(left, out);
                    collect(right, out);
                }
            }
        }
        let mut out = BTreeMap::new();
        collect(self.query(), &mut out);
        out
    }

    pub fn impact_relation_deltas(
        &self,
        deltas: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Impact, RelQueryError> {
        match &self.payload {
            RelCausalCapsulePayload::Plan(state) => {
                state.impact_relation_deltas(deltas, context, registry)
            }
            RelCausalCapsulePayload::Forest { forest, root } => {
                forest.impact_root_relation_deltas(*root, deltas, context, registry)
            }
        }
    }

    /// Evaluates a set of causal capsules while planning each shared forest
    /// snapshot at most once. Return order matches `capsules` exactly.
    pub fn impact_many_relation_deltas(
        capsules: &[&Self],
        deltas: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Vec<Impact>, RelQueryError> {
        Self::impact_many_relation_deltas_with_stats(capsules, deltas, context, registry)
            .map(|(impacts, _)| impacts)
    }

    #[doc(hidden)]
    pub fn impact_many_relation_deltas_with_stats(
        capsules: &[&Self],
        deltas: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(Vec<Impact>, usize), RelQueryError> {
        let mut impacts = vec![Impact::Unaffected; capsules.len()];
        let mut forest_groups =
            HashMap::<usize, (&Arc<RelObservationForest>, Vec<(usize, usize)>)>::new();
        let mut plan_count = 0usize;

        for (position, capsule) in capsules.iter().enumerate() {
            match &capsule.payload {
                RelCausalCapsulePayload::Plan(state) => {
                    impacts[position] = state.impact_relation_deltas(deltas, context, registry)?;
                    plan_count = plan_count
                        .checked_add(1)
                        .ok_or(RelQueryError::TransitionEpochExhausted)?;
                }
                RelCausalCapsulePayload::Forest { forest, root } => {
                    let identity = Arc::as_ptr(forest) as usize;
                    forest_groups
                        .entry(identity)
                        .or_insert_with(|| (forest, Vec::new()))
                        .1
                        .push((position, *root));
                }
            }
        }

        for (_, (forest, routes)) in forest_groups {
            let forest_impacts = forest.impact_relation_deltas(deltas, context, registry)?;
            plan_count = plan_count
                .checked_add(1)
                .ok_or(RelQueryError::TransitionEpochExhausted)?;
            for (position, root) in routes {
                impacts[position] = *forest_impacts
                    .get(root)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            }
        }
        Ok((impacts, plan_count))
    }

    /// One factor transition for a complete ordered cohort. Return no successor
    /// when any observed root changes, including an intermediate ABA step.
    pub fn advance_native_cohort_unchanged1162(
        capsules: &[Self],
        target: kernel_types::RevisionId,
        deltas: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Option<Vec<Self>>, RelQueryError> {
        let invalid = || RelQueryError::InvalidRevisionTransition;
        let first = capsules.first().ok_or_else(invalid)?;
        let RelCausalCapsulePayload::Forest { forest, .. } = &first.payload else {
            return Err(invalid());
        };
        if forest.roots.len() != capsules.len()
            || forest.factor_nodes.is_empty()
            || forest.factor_owner_routes.iter().any(Option::is_none)
            || forest.semantic_context.context() != context
            || forest
                .world_revision
                .is_none_or(|revision| revision >= target)
            || capsules.iter().enumerate().any(|(index, capsule)| {
                !matches!(&capsule.payload, RelCausalCapsulePayload::Forest { forest: other, root }
                    if Arc::ptr_eq(forest,other) && *root == index)
            })
        {
            return Err(invalid());
        }
        if deltas.is_empty() {
            return Ok(Some(capsules.to_vec()));
        }
        let (next, effects) = forest
            .candidate_from_relation_deltas_for_revision(target, deltas, context, registry)?;
        if effects.iter().any(|delta| !delta.is_empty()) {
            return Ok(None);
        }
        let next = Arc::new(next);
        (0..capsules.len())
            .map(|root| Self::capture_forest_root(Arc::clone(&next), root))
            .collect::<Result<Vec<_>, _>>()
            .map(Some)
    }

    /// Produces the next persistent capsule state for the same compiled query.
    /// Unrelated deltas retain the exact same payload; relevant deltas path-copy
    /// only the touched maintained nodes/cells.
    pub fn advance(
        &self,
        target_revision: kernel_types::RevisionId,
        deltas: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        let sources = self.source_relations();
        let relevant = deltas
            .iter()
            .filter(|(relation, _)| sources.contains(relation))
            .map(|(relation, delta)| (*relation, delta.clone()))
            .collect::<BTreeMap<_, _>>();
        if relevant.is_empty() {
            return Ok(self.clone());
        }
        match &self.payload {
            RelCausalCapsulePayload::Plan(state) => {
                let (next, _) = state.candidate_from_relation_deltas_for_revision(
                    target_revision,
                    &relevant,
                    context,
                    registry,
                )?;
                Ok(Self {
                    payload: RelCausalCapsulePayload::Plan(Arc::new(next)),
                })
            }
            RelCausalCapsulePayload::Forest { forest, root } => {
                let (next, _) = forest.candidate_from_relation_deltas_for_revision(
                    target_revision,
                    &relevant,
                    context,
                    registry,
                )?;
                Ok(Self {
                    payload: RelCausalCapsulePayload::Forest {
                        forest: Arc::new(next),
                        root: *root,
                    },
                })
            }
        }
    }

    /// Reconstructs the preceding persistent capsule state from one durable
    /// forward semantic effect. Reopen therefore walks exact durable semantic
    /// effects rather than serializing a second maintained-state history.
    pub fn rewind_forward_deltas(
        &self,
        source_revision: kernel_types::RevisionId,
        forward: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        let inverse = forward
            .iter()
            .map(|(relation, delta)| {
                (
                    *relation,
                    RelationDelta {
                        inserted: delta.removed.clone(),
                        removed: delta.inserted.clone(),
                        result_type: delta.result_type.clone(),
                    },
                )
            })
            .collect::<BTreeMap<_, _>>();
        self.advance(source_revision, &inverse, context, registry)
    }

    #[cfg(test)]
    pub(crate) fn shares_payload_with(&self, other: &Self) -> bool {
        match (&self.payload, &other.payload) {
            (RelCausalCapsulePayload::Plan(left), RelCausalCapsulePayload::Plan(right)) => {
                Arc::ptr_eq(left, right)
            }
            (
                RelCausalCapsulePayload::Forest { forest: left, .. },
                RelCausalCapsulePayload::Forest { forest: right, .. },
            ) => Arc::ptr_eq(left, right),
            _ => false,
        }
    }
}

pub type RelObservationForestNodeId = usize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RelObservationForestInputs {
    Source,
    Direct,
    Unary(RelObservationForestNodeId),
    Binary {
        left: RelObservationForestNodeId,
        right: RelObservationForestNodeId,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RelObservationForestCell {
    expression: RelExpr,
    inputs: RelObservationForestInputs,
    state: Arc<FlatMaintainedRelPlanNode>,
}

/// Derived multi-root Γ-DTC execution state with canonical semantic state cells.
///
/// Identical `RelExpr` subtrees are interned once per semantic context/revision
/// world. Observation roots remain separate entries that may point to the same
/// canonical cell. The forest is runtime-only derived authority: node ids and
/// structural hash results are never durable identities.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RelObservationForestEdge {
    node: RelObservationForestNodeId,
    slot: ExecutionInputSlot,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RelObservationEqDispatchFamily {
    column: usize,
    equivalence: kernel_types::SemanticId,
    compiled: kernel_semantics::CompiledEquivalence,
    routes: BTreeMap<kernel_semantics::CanonicalEqKey, Box<[RelObservationForestNodeId]>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RelObservationOrderCut {
    key: kernel_semantics::CanonicalOrderKey,
    routes: Box<[RelObservationForestNodeId]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RelObservationOrderDispatchFamily {
    column: usize,
    compiled: kernel_semantics::CompiledOrdering,
    less: Box<[RelObservationOrderCut]>,
    less_or_equal: Box<[RelObservationOrderCut]>,
    greater: Box<[RelObservationOrderCut]>,
    greater_or_equal: Box<[RelObservationOrderCut]>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct RelObservationForestFanoutPlan {
    ordinary: Box<[RelObservationForestEdge]>,
    equality: Box<[RelObservationEqDispatchFamily]>,
    ordered: Box<[RelObservationOrderDispatchFamily]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelObservationForest {
    semantic_context: kernel_semantics::SchemaBinding,
    cells: PersistentVec<Arc<RelObservationForestCell>>,
    roots: Box<[RelObservationForestNodeId]>,
    root_expressions: Box<[RelExpr]>,
    root_result_types: Box<[RelType]>,
    factor_root_programs: Box<[Option<FactorProgram>]>,
    factor_owner_routes: Box<[Option<usize>]>,
    fanout: Box<[Box<[RelObservationForestEdge]>]>,
    fanout_plans: Box<[RelObservationForestFanoutPlan]>,
    root_routes: Box<[Box<[usize]>]>,
    sources: BTreeMap<kernel_types::SemanticId, RelObservationForestNodeId>,
    factor_nodes: Box<[RelObservationForestNodeId]>,
    roots_by_relation: BTreeMap<kernel_types::SemanticId, Box<[usize]>>,
    world_revision: Option<kernel_types::RevisionId>,
    root_revisions: Box<[Option<kernel_types::RevisionId>]>,
    transition_epoch: u64,
}

#[derive(Debug)]
struct PlannedRelObservationForestTransition {
    patches: Vec<(RelObservationForestNodeId, GraphNodePatch)>,
    effects: Vec<MaintainedDelta>,
    visited_nodes: usize,
    #[cfg_attr(not(test), allow(dead_code))]
    equality_rows_classified: usize,
    #[cfg_attr(not(test), allow(dead_code))]
    ordered_rows_classified: usize,
    #[cfg_attr(not(test), allow(dead_code))]
    fused_filter_effects: usize,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RelObservationForestBuildStats {
    pub root_occurrences: usize,
    pub unique_cells: usize,
    pub reused_subtrees: usize,
    pub semantic_reused_subtrees: usize,
    pub cq_identity_attempts: usize,
    pub cq_identity_successes: usize,
    pub q_hierarchical_cq_identities: usize,
    pub source_materializations: usize,
    pub source_rows_materialized: usize,
    pub local_cell_initializations: usize,
    pub factor_program_roots: usize,
    pub factor_program_certified_roots: usize,
    pub factor_program_shared_state_roots: usize,
    pub factor_workload_candidate_states: usize,
    pub factor_workload_selected_owners: usize,
    pub factor_workload_estimated_retained_units: u64,
    pub factor_mass_seed_hits: usize,
    pub factor_blocker_projection_authorities: usize,
    pub factor_blocker_projection_retained_units: u64,
    pub factor_blocker_terminal_candidates: usize,
    pub factor_blocker_nested_terminal_candidates: usize,
    pub factor_blocker_terminal_unique_identities: usize,
    pub factor_blocker_terminal_aliases: usize,
    pub factor_blocker_shared_terminal_routes: usize,
    pub factor_blocker_terminal_duplicate_units_avoided: u64,
    pub factor_row_seed_factors: usize,
}

#[cfg(debug_assertions)]
#[derive(Debug, Clone, PartialEq, Eq)]
enum MaintainedRelPlanNode {
    Scan {
        relation: kernel_types::SemanticId,
        value: PersistentVec<Row>,
        handles: Option<MaintainedLeafHandles>,
        base_witness: Option<crate::RelationBaseWitness>,
        canonical_lookup: CanonicalRowPositionIndex,
    },
    Filter {
        input: Box<MaterializedRelPlanState>,
        column: usize,
        value: Value,
        equivalence: kernel_types::SemanticId,
    },
    FilterOrder {
        input: Box<MaterializedRelPlanState>,
        column: usize,
        value: Value,
        ordering: kernel_types::SemanticId,
        comparison: crate::OrderComparison,
    },
    FilterColumns {
        input: Box<MaterializedRelPlanState>,
        left_column: usize,
        right_column: usize,
        equivalence: kernel_types::SemanticId,
    },
    ProjectBag {
        input: Box<MaterializedRelPlanState>,
        columns: Vec<usize>,
    },
    ProjectSet {
        input: Box<MaterializedRelPlanState>,
        columns: Vec<usize>,
        supports: MaterializedSetSupportState,
    },
    Distinct {
        input: Box<MaterializedRelPlanState>,
        supports: MaterializedSetSupportState,
    },
    PromoteToBag {
        input: Box<MaterializedRelPlanState>,
    },
    UnionBag {
        left: Box<MaterializedRelPlanState>,
        right: Box<MaterializedRelPlanState>,
    },
    UnionSet {
        left: Box<MaterializedRelPlanState>,
        right: Box<MaterializedRelPlanState>,
        supports: MaterializedSetSupportState,
    },
    BlockerProjection {
        left: Box<MaterializedRelPlanState>,
        right: Box<MaterializedRelPlanState>,
        state: PersistentFactorBlockerProjection,
    },
    Join {
        left: Box<MaterializedRelPlanState>,
        right: Box<MaterializedRelPlanState>,
        state: MaterializedJoinDeltaState,
    },
    Group {
        input: Box<MaterializedRelPlanState>,
        state: MaterializedGroupDeltaState,
    },
    TopK {
        input: Box<MaterializedRelPlanState>,
        state: MaterializedTopKDeltaState,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct FlatMaintainedRelPlanNode {
    result_type: RelType,
    kind: FlatMaintainedRelPlanNodeKind,
}

struct BuiltFlatMaintainedSubtree {
    id: NodeId,
    output: RelationValue,
}

struct CertifiedFactorProgram {
    program: FactorProgram,
    witness: FactorDecompositionWitness,
    stats: FactorDecompositionStats,
}

struct FactorOwnerPlan {
    physical_route: usize,
    state: PersistentFactorState,
    routes: Vec<usize>,
    mass_seed_hits: usize,
    row_seed_factors: usize,
}

struct FactorOwnerFamilyPlan {
    owners: Vec<FactorOwnerPlan>,
    candidate_states: usize,
    estimated_retained_units: u64,
}

struct FactorForestBuildWorkspace<'a> {
    intern: &'a mut HashMap<RelExpr, RelObservationForestNodeId>,
    cells: &'a mut Vec<Arc<RelObservationForestCell>>,
    outputs: &'a mut Vec<RelationValue>,
    root_ids: &'a mut [Option<RelObservationForestNodeId>],
    factor_owner_routes: &'a mut [Option<usize>],
    stats: &'a mut RelObservationForestBuildStats,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum FlatMaintainedRelPlanNodeKind {
    Scan {
        relation: kernel_types::SemanticId,
        value: PersistentVec<Row>,
        handles: Option<MaintainedLeafHandles>,
        base_witness: Option<crate::RelationBaseWitness>,
        canonical_lookup: CanonicalRowPositionIndex,
    },
    PersistentFactor {
        state: PersistentFactorState,
    },
    FactorProjection {
        program: FactorProgram,
    },
    Filter {
        input: NodeId,
        column: usize,
        value: Value,
        equivalence: kernel_types::SemanticId,
    },
    FilterOrder {
        input: NodeId,
        column: usize,
        value: Value,
        ordering: kernel_types::SemanticId,
        comparison: crate::OrderComparison,
    },
    FilterColumns {
        input: NodeId,
        left_column: usize,
        right_column: usize,
        equivalence: kernel_types::SemanticId,
    },
    ProjectBag {
        input: NodeId,
        columns: Vec<usize>,
    },
    ProjectSet {
        input: NodeId,
        columns: Vec<usize>,
        supports: MaterializedSetSupportState,
    },
    Distinct {
        input: NodeId,
        supports: MaterializedSetSupportState,
    },
    PromoteToBag {
        input: NodeId,
    },
    UnionBag {
        left: NodeId,
        right: NodeId,
    },
    UnionSet {
        left: NodeId,
        right: NodeId,
        supports: MaterializedSetSupportState,
    },
    BlockerProjection {
        left: NodeId,
        right: NodeId,
        state: PersistentFactorBlockerProjection,
    },
    Join {
        left: NodeId,
        right: NodeId,
        state: MaterializedJoinDeltaState,
    },
    Group {
        input: NodeId,
        state: MaterializedGroupDeltaState,
    },
    TopK {
        input: NodeId,
        state: MaterializedTopKDeltaState,
    },
}

impl FlatMaintainedRelPlanNodeKind {
    fn replace_unary_input691(&mut self, target: NodeId) -> bool {
        match self {
            Self::Filter { input, .. }
            | Self::FilterOrder { input, .. }
            | Self::FilterColumns { input, .. }
            | Self::ProjectBag { input, .. }
            | Self::ProjectSet { input, .. }
            | Self::Distinct { input, .. }
            | Self::PromoteToBag { input }
            | Self::Group { input, .. }
            | Self::TopK { input, .. } => {
                *input = target;
                true
            }
            _ => false,
        }
    }

    fn replace_binary_inputs691(&mut self, first: NodeId, second: NodeId) -> bool {
        match self {
            Self::UnionBag { left, right }
            | Self::UnionSet { left, right, .. }
            | Self::BlockerProjection { left, right, .. }
            | Self::Join { left, right, .. } => {
                *left = first;
                *right = second;
                true
            }
            _ => false,
        }
    }
}

#[derive(Debug)]
#[cfg(debug_assertions)]
#[allow(
    clippy::large_enum_variant,
    reason = "Preserve inline state ownership without adding allocations."
)]
enum MaintainedRelPlanPatch {
    Scan(Option<MaintainedScanCommitPatch>),
    Unary(Box<MaintainedRelPlanPatch>),
    SetUnary {
        input: Box<MaintainedRelPlanPatch>,
        patch: SetSupportPatch,
    },
    Binary {
        left: Box<MaintainedRelPlanPatch>,
        right: Box<MaintainedRelPlanPatch>,
    },
    SetBinary {
        left: Box<MaintainedRelPlanPatch>,
        right: Box<MaintainedRelPlanPatch>,
        patch: SetSupportPatch,
    },
    BlockerProjection {
        left: Box<MaintainedRelPlanPatch>,
        right: Box<MaintainedRelPlanPatch>,
        patch: FactorBlockerProjectionPatch,
    },
    Join {
        left: Box<MaintainedRelPlanPatch>,
        right: Box<MaintainedRelPlanPatch>,
        patch: JoinDeltaPatch,
    },
    Group {
        input: Box<MaintainedRelPlanPatch>,
        patch: GroupCommitPatch,
    },
    TopK {
        input: Box<MaintainedRelPlanPatch>,
        patch: TopKDeltaPatch,
    },
}

#[derive(Debug)]
#[allow(
    clippy::large_enum_variant,
    reason = "Preserve inline state ownership without adding allocations."
)]
enum GraphNodePatch {
    Scan(MaintainedScanCommitPatch),
    PersistentFactor(PersistentFactorPatch),
    SetSupport(SetSupportPatch),
    BlockerProjection(FactorBlockerProjectionPatch),
    Join(JoinDeltaPatch),
    Group(GroupCommitPatch),
    TopK(TopKDeltaPatch),
}

#[derive(Debug)]
struct GraphPatchSet {
    nodes: Vec<(NodeId, GraphNodePatch)>,
    root_effect: MaintainedDelta,
}

struct PlannedGraphNodeTransition {
    patch: Option<GraphNodePatch>,
    effect: MaintainedDelta,
}

impl RelObservationForest {
    /// Verify that a source-issued factorized forest owns one exact executable
    /// transition graph. Root output equivalence is deliberately not used:
    /// owner assignment, projection program, dispatch, inputs, epoch and the
    /// retained factor tables are all continuation authority.
    fn certifies_factorized_source_topology698(
        &self,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> bool {
        let node_count = self.cells.len();
        let root_count = self.roots.len();
        if node_count == 0
            || self.factor_nodes.is_empty()
            || self.world_revision.is_none()
            || self.fanout.len() != node_count
            || self.fanout_plans.len() != node_count
            || self.root_routes.len() != node_count
            || self.root_expressions.len() != root_count
            || self.root_result_types.len() != root_count
            || self.factor_root_programs.len() != root_count
            || self.factor_owner_routes.len() != root_count
            || self.root_revisions.len() != root_count
            || self.root_revisions.iter().any(Option::is_none)
        {
            return false;
        }
        let context = self.semantic_context.context();
        let cells = self.cells.iter().cloned().collect::<Vec<_>>();
        let mut fanout = vec![Vec::new(); node_count];
        let mut sources = BTreeMap::new();
        let mut factor_nodes = Vec::new();
        for (node, cell) in cells.iter().enumerate() {
            match cell.inputs {
                RelObservationForestInputs::Source => {
                    let RelExpr::Scan(relation) = cell.expression else {
                        return false;
                    };
                    if !matches!(cell.state.kind, FlatMaintainedRelPlanNodeKind::Scan { relation: bound, .. } if bound == relation)
                        || sources.insert(relation, node).is_some()
                    {
                        return false;
                    }
                }
                RelObservationForestInputs::Direct => {
                    let FlatMaintainedRelPlanNodeKind::PersistentFactor { state } =
                        &cell.state.kind
                    else {
                        return false;
                    };
                    #[cfg(test)]
                    if !state.verify_retained_unit_invariants() {
                        return false;
                    }
                    factor_nodes.push(node);
                }
                RelObservationForestInputs::Unary(input) => {
                    let Some(edges) = fanout.get_mut(input) else {
                        return false;
                    };
                    edges.push(RelObservationForestEdge {
                        node,
                        slot: ExecutionInputSlot::Unary,
                    });
                }
                RelObservationForestInputs::Binary { left, right } => {
                    let Some(edges) = fanout.get_mut(left) else {
                        return false;
                    };
                    edges.push(RelObservationForestEdge {
                        node,
                        slot: ExecutionInputSlot::Left,
                    });
                    let Some(edges) = fanout.get_mut(right) else {
                        return false;
                    };
                    edges.push(RelObservationForestEdge {
                        node,
                        slot: ExecutionInputSlot::Right,
                    });
                }
            }
        }
        if factor_nodes.as_slice() != self.factor_nodes.as_ref() || sources != self.sources {
            return false;
        }
        for (node, edges) in fanout.iter().enumerate() {
            if edges.as_slice() != self.fanout[node].as_ref()
                || Self::compile_fanout_plan(edges, &cells, context, registry)
                    .map_or(true, |compiled| compiled != self.fanout_plans[node])
            {
                return false;
            }
        }
        let mut root_routes = vec![Vec::new(); node_count];
        let mut roots_by_relation = BTreeMap::<kernel_types::SemanticId, Vec<usize>>::new();
        let mut referenced_factor_nodes = BTreeSet::new();
        for (route, &root) in self.roots.iter().enumerate() {
            let Some(cell) = cells.get(root) else {
                return false;
            };
            let Ok(result_type) = self.root_expressions[route].typecheck(context, registry) else {
                return false;
            };
            if result_type != self.root_result_types[route]
                || cell.expression != self.root_expressions[route]
                || cell.state.result_type != result_type
            {
                return false;
            }
            root_routes[root].push(route);
            for relation in self.root_expressions[route].scan_relations() {
                roots_by_relation.entry(relation).or_default().push(route);
            }
            if let Some(owner_route) = self.factor_owner_routes[route] {
                let Some(owner_expression) = self.root_expressions.get(owner_route) else {
                    return false;
                };
                let RelObservationForestInputs::Unary(owner_node) = cell.inputs else {
                    return false;
                };
                let Some(owner) = cells.get(owner_node) else {
                    return false;
                };
                let FlatMaintainedRelPlanNodeKind::PersistentFactor { state } = &owner.state.kind
                else {
                    return false;
                };
                let FlatMaintainedRelPlanNodeKind::FactorProjection { program } = &cell.state.kind
                else {
                    return false;
                };
                referenced_factor_nodes.insert(owner_node);
                if owner.expression != *owner_expression
                    || self.factor_root_programs[route].is_some()
                    || FactorProgram::compile(&self.root_expressions[route], context, registry)
                        .as_ref()
                        != Some(program)
                    || !state.can_serve(program)
                {
                    return false;
                }
            } else if let Some(program) = &self.factor_root_programs[route] {
                let FlatMaintainedRelPlanNodeKind::PersistentFactor { state } = &cell.state.kind
                else {
                    return false;
                };
                referenced_factor_nodes.insert(root);
                if !matches!(cell.inputs, RelObservationForestInputs::Direct)
                    || FactorProgram::compile(&self.root_expressions[route], context, registry)
                        .as_ref()
                        != Some(program)
                    || !state.can_serve(program)
                {
                    return false;
                }
            }
        }
        if !factor_nodes
            .iter()
            .all(|node| referenced_factor_nodes.contains(node))
        {
            return false;
        }
        if root_routes
            .iter()
            .zip(self.root_routes.iter())
            .any(|(expected, actual)| expected.as_slice() != actual.as_ref())
            || roots_by_relation.len() != self.roots_by_relation.len()
        {
            return false;
        }
        roots_by_relation.iter().all(|(relation, routes)| {
            self.roots_by_relation
                .get(relation)
                .is_some_and(|actual| routes.as_slice() == actual.as_ref())
        })
    }

    pub fn build(
        roots: &[RelExpr],
        old: &kernel_model::FiniteModel,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        Self::build_with_stats(roots, old, context, registry).map(|(forest, _)| forest)
    }

    fn validate_roots(
        roots: &[RelExpr],
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), RelQueryError> {
        if roots.is_empty() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        for root in roots {
            root.typecheck(context, registry)?;
        }
        Ok(())
    }

    /// Compiles Factor/forest ownership from a caller-admitted relation authority.
    /// The source must be pinned to the supplied schema and revision by its caller.
    pub fn build_with_stats_source(
        roots: &[RelExpr],
        source: &dyn RelationReadSource,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(Self, RelObservationForestBuildStats), RelQueryError> {
        Self::build_with_stats_inner(roots, source, context, registry, None, None, false)
    }

    /// The caller must admit the pinned source epoch and physical layouts.
    /// Reuses the already-issued semantic binding, without building a full row model.
    pub fn build_with_stats_source_bound(
        roots: &[RelExpr],
        source: &dyn RelationReadSource,
        binding: &kernel_semantics::SchemaBinding,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(Self, RelObservationForestBuildStats), RelQueryError> {
        Self::build_with_stats_inner(
            roots,
            source,
            binding.context(),
            registry,
            None,
            Some(binding),
            false,
        )
    }

    pub fn build_with_stats(
        roots: &[RelExpr],
        old: &kernel_model::FiniteModel,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(Self, RelObservationForestBuildStats), RelQueryError> {
        Self::build_with_stats_inner(roots, old, context, registry, None, None, false)
    }

    pub fn build_with_factor_mass_seeds(
        roots: &[RelExpr],
        old: &kernel_model::FiniteModel,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        mass_seeds: &FactorMassSeedCatalog,
    ) -> Result<Self, RelQueryError> {
        Self::build_with_stats_inner(roots, old, context, registry, Some(mass_seeds), None, false)
            .map(|(forest, _)| forest)
    }

    pub fn build_with_stats_and_factor_mass_seeds(
        roots: &[RelExpr],
        old: &kernel_model::FiniteModel,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        mass_seeds: &FactorMassSeedCatalog,
    ) -> Result<(Self, RelObservationForestBuildStats), RelQueryError> {
        Self::build_with_stats_inner(roots, old, context, registry, Some(mass_seeds), None, false)
    }

    pub fn build_with_stats_bound(
        roots: &[RelExpr],
        old: &kernel_model::FiniteModel,
        binding: &kernel_semantics::SchemaBinding,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(Self, RelObservationForestBuildStats), RelQueryError> {
        Self::build_with_stats_inner(
            roots,
            old,
            binding.context(),
            registry,
            None,
            Some(binding),
            false,
        )
    }

    pub fn build_with_factor_mass_seeds_bound(
        roots: &[RelExpr],
        old: &kernel_model::FiniteModel,
        binding: &kernel_semantics::SchemaBinding,
        registry: &kernel_semantics::SemanticRegistry,
        mass_seeds: &FactorMassSeedCatalog,
    ) -> Result<Self, RelQueryError> {
        Self::build_with_stats_inner(
            roots,
            old,
            binding.context(),
            registry,
            Some(mass_seeds),
            Some(binding),
            false,
        )
        .map(|(forest, _)| forest)
    }

    #[must_use]
    pub fn schema_binding(&self) -> &kernel_semantics::SchemaBinding {
        &self.semantic_context
    }

    fn build_with_stats_inner(
        roots: &[RelExpr],
        old: &dyn RelationReadSource,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        mass_seeds: Option<&FactorMassSeedCatalog>,
        source_binding: Option<&kernel_semantics::SchemaBinding>,
        require_factor1157: bool,
    ) -> Result<(Self, RelObservationForestBuildStats), RelQueryError> {
        Self::validate_roots(roots, context, registry)?;
        let semantic_binding = kernel_semantics::SchemaBinding::certify_source_or_new(
            source_binding,
            context,
            registry,
        )?;

        let mut intern = HashMap::<RelExpr, RelObservationForestNodeId>::new();
        let mut semantic_intern = HashMap::<CqSemanticIdentity, RelObservationForestNodeId>::new();
        let mut semantic_identity_cache = HashMap::<RelExpr, Option<CqSemanticIdentity>>::new();
        let semantic_intern_enabled = roots.len() > 1;
        let mut cells = Vec::<Arc<RelObservationForestCell>>::new();
        let mut outputs = Vec::<RelationValue>::new();
        let mut stats = RelObservationForestBuildStats {
            root_occurrences: roots.len(),
            ..RelObservationForestBuildStats::default()
        };
        let mut root_ids = vec![None; roots.len()];
        let mut factor_owner_routes = vec![None; roots.len()];
        let blocker_terminal_catalog = Self::intern_factor_workload_roots(
            roots,
            old,
            context,
            registry,
            mass_seeds,
            &mut intern,
            &mut cells,
            &mut outputs,
            &mut root_ids,
            &mut factor_owner_routes,
            &mut stats,
        )?;
        for (route, root) in roots.iter().enumerate() {
            if root_ids[route].is_some() {
                continue;
            }
            if require_factor1157 {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            root_ids[route] = Some(Self::intern_subtree(
                root,
                old,
                context,
                registry,
                &semantic_binding,
                &mut intern,
                &mut semantic_intern,
                &mut semantic_identity_cache,
                semantic_intern_enabled,
                &mut cells,
                &mut outputs,
                &mut stats,
            )?);
        }
        Self::account_shared_factor_blocker_terminals(
            &blocker_terminal_catalog,
            &root_ids,
            &cells,
            &mut stats,
        )?;
        let root_ids = root_ids
            .into_iter()
            .collect::<Option<Vec<_>>>()
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        stats.unique_cells = cells.len();

        Self::finish_forest_build(
            roots,
            root_ids,
            factor_owner_routes,
            cells,
            context,
            registry,
            stats,
            semantic_binding,
        )
    }

    fn finish_forest_build(
        roots: &[RelExpr],
        root_ids: Vec<RelObservationForestNodeId>,
        factor_owner_routes: Vec<Option<usize>>,
        cells: Vec<Arc<RelObservationForestCell>>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        stats: RelObservationForestBuildStats,
        semantic_binding: kernel_semantics::SchemaBinding,
    ) -> Result<(Self, RelObservationForestBuildStats), RelQueryError> {
        let mut fanout = vec![Vec::<RelObservationForestEdge>::new(); cells.len()];
        let mut sources = BTreeMap::new();
        let mut factor_nodes = Vec::new();
        for (node, cell) in cells.iter().enumerate() {
            match cell.inputs {
                RelObservationForestInputs::Source => {
                    let RelExpr::Scan(relation) = cell.expression else {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    };
                    if sources.insert(relation, node).is_some() {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                }
                RelObservationForestInputs::Direct => {
                    if matches!(
                        cell.state.kind,
                        FlatMaintainedRelPlanNodeKind::PersistentFactor { .. }
                    ) {
                        factor_nodes.push(node);
                    } else {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                }
                RelObservationForestInputs::Unary(input) => {
                    fanout[input].push(RelObservationForestEdge {
                        node,
                        slot: ExecutionInputSlot::Unary,
                    });
                }
                RelObservationForestInputs::Binary { left, right } => {
                    fanout[left].push(RelObservationForestEdge {
                        node,
                        slot: ExecutionInputSlot::Left,
                    });
                    fanout[right].push(RelObservationForestEdge {
                        node,
                        slot: ExecutionInputSlot::Right,
                    });
                }
            }
        }
        let mut root_routes = vec![Vec::<usize>::new(); cells.len()];
        let mut roots_by_relation = BTreeMap::<kernel_types::SemanticId, Vec<usize>>::new();
        let mut root_result_types = Vec::with_capacity(roots.len());
        let mut factor_root_programs = Vec::with_capacity(roots.len());
        for (route, (&node, expression)) in root_ids.iter().zip(roots.iter()).enumerate() {
            root_routes[node].push(route);
            let result_type = expression.typecheck(context, registry)?;
            let factor_program = match &cells[node].state.kind {
                FlatMaintainedRelPlanNodeKind::PersistentFactor { state } => {
                    let program = FactorProgram::compile(expression, context, registry)
                        .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                    if !state.can_serve(&program) {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                    Some(program)
                }
                _ => None,
            };
            root_result_types.push(result_type);
            factor_root_programs.push(factor_program);
            for relation in expression.scan_relations() {
                roots_by_relation.entry(relation).or_default().push(route);
            }
        }

        let fanout_plans = fanout
            .iter()
            .map(|edges| Self::compile_fanout_plan(edges, &cells, context, registry))
            .collect::<Result<Vec<_>, _>>()?;

        let forest = Self {
            semantic_context: semantic_binding,
            cells: cells.into(),
            roots: root_ids.into_boxed_slice(),
            root_expressions: roots.to_vec().into_boxed_slice(),
            root_result_types: root_result_types.into_boxed_slice(),
            factor_root_programs: factor_root_programs.into_boxed_slice(),
            factor_owner_routes: factor_owner_routes.into_boxed_slice(),
            fanout: fanout
                .into_iter()
                .map(Vec::into_boxed_slice)
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            fanout_plans: fanout_plans.into_boxed_slice(),
            root_routes: root_routes
                .into_iter()
                .map(Vec::into_boxed_slice)
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            sources,
            factor_nodes: factor_nodes.into_boxed_slice(),
            roots_by_relation: roots_by_relation
                .into_iter()
                .map(|(relation, routes)| (relation, routes.into_boxed_slice()))
                .collect(),
            world_revision: None,
            root_revisions: vec![None; roots.len()].into_boxed_slice(),
            transition_epoch: 0,
        };
        Ok((forest, stats))
    }

    #[allow(
        clippy::too_many_arguments,
        clippy::too_many_lines,
        reason = "Factor workload owner synthesis shares the forest build workspace."
    )]
    fn intern_factor_workload_roots(
        roots: &[RelExpr],
        old: &dyn RelationReadSource,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        mass_seeds: Option<&FactorMassSeedCatalog>,
        intern: &mut HashMap<RelExpr, RelObservationForestNodeId>,
        cells: &mut Vec<Arc<RelObservationForestCell>>,
        outputs: &mut Vec<RelationValue>,
        root_ids: &mut [Option<RelObservationForestNodeId>],
        factor_owner_routes: &mut [Option<usize>],
        stats: &mut RelObservationForestBuildStats,
    ) -> Result<BTreeMap<FactorBlockerTerminalIdentity, usize>, RelQueryError> {
        let programs = roots
            .iter()
            .map(|root| Self::certified_factor_program(root, context, registry))
            .collect::<Vec<_>>();
        let mut terminal_catalog = BTreeMap::<FactorBlockerTerminalIdentity, usize>::new();
        for (blocker_route, root) in roots.iter().enumerate() {
            let Some(blocker) = FactorBlockerProgram::compile(root, context, registry) else {
                continue;
            };
            for (owner_route, factor) in programs
                .iter()
                .enumerate()
                .filter_map(|(route, factor)| factor.as_ref().map(|factor| (route, factor)))
            {
                if blocker
                    .certify_direct_terminals(root, &factor.program, context, registry)
                    .is_some()
                {
                    stats.factor_blocker_terminal_candidates = stats
                        .factor_blocker_terminal_candidates
                        .checked_add(1)
                        .ok_or(RelQueryError::TransitionEpochExhausted)?;
                } else if let Some(certificate) = blocker.certify_nested_terminals(
                    root,
                    &roots[owner_route],
                    &factor.program,
                    &factor.witness,
                    context,
                    registry,
                ) {
                    stats.factor_blocker_nested_terminal_candidates = stats
                        .factor_blocker_nested_terminal_candidates
                        .checked_add(1)
                        .ok_or(RelQueryError::TransitionEpochExhausted)?;
                    let identity = certificate.identity();
                    match terminal_catalog.entry(identity) {
                        std::collections::btree_map::Entry::Occupied(_) => {
                            stats.factor_blocker_terminal_aliases = stats
                                .factor_blocker_terminal_aliases
                                .checked_add(1)
                                .ok_or(RelQueryError::TransitionEpochExhausted)?;
                        }
                        std::collections::btree_map::Entry::Vacant(entry) => {
                            entry.insert(blocker_route);
                            stats.factor_blocker_terminal_unique_identities = stats
                                .factor_blocker_terminal_unique_identities
                                .checked_add(1)
                                .ok_or(RelQueryError::TransitionEpochExhausted)?;
                        }
                    }
                }
            }
        }
        let mut family_done = vec![false; roots.len()];
        let mut workspace = FactorForestBuildWorkspace {
            intern,
            cells,
            outputs,
            root_ids,
            factor_owner_routes,
            stats,
        };

        for anchor in 0..roots.len() {
            if family_done[anchor] || workspace.root_ids[anchor].is_some() {
                continue;
            }
            let Some(anchor_program) = programs[anchor].as_ref() else {
                continue;
            };
            let family = programs
                .iter()
                .enumerate()
                .filter_map(|(route, program)| {
                    program
                        .as_ref()
                        .is_some_and(|program| {
                            program
                                .program
                                .same_physical_topology(&anchor_program.program)
                        })
                        .then_some(route)
                })
                .collect::<Vec<_>>();
            for &route in &family {
                family_done[route] = true;
            }
            let Some(plan) = Self::plan_factor_owner_family(
                &programs, &family, old, context, registry, mass_seeds,
            )?
            else {
                continue;
            };
            Self::install_factor_owner_family(
                roots,
                &programs,
                plan,
                context,
                registry,
                &mut workspace,
            )?;
        }
        Ok(terminal_catalog)
    }

    fn account_shared_factor_blocker_terminals(
        terminal_catalog: &BTreeMap<FactorBlockerTerminalIdentity, usize>,
        root_ids: &[Option<RelObservationForestNodeId>],
        cells: &[Arc<RelObservationForestCell>],
        stats: &mut RelObservationForestBuildStats,
    ) -> Result<(), RelQueryError> {
        fn terminal_units(
            node: RelObservationForestNodeId,
            cells: &[Arc<RelObservationForestCell>],
        ) -> Result<u64, RelQueryError> {
            let cell = cells
                .get(node)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            match (&cell.inputs, &cell.state.kind) {
                (
                    RelObservationForestInputs::Source,
                    FlatMaintainedRelPlanNodeKind::Scan { .. },
                ) => Ok(0),
                (
                    RelObservationForestInputs::Binary { left, right },
                    FlatMaintainedRelPlanNodeKind::Join { state, .. },
                ) => terminal_units(*left, cells)?
                    .checked_add(terminal_units(*right, cells)?)
                    .and_then(|units| units.checked_add(state.retained_units()))
                    .ok_or(RelQueryError::TransitionEpochExhausted),
                _ => Err(RelQueryError::InconsistentIncrementalDelta),
            }
        }

        for &route in terminal_catalog.values() {
            let node = root_ids
                .get(route)
                .and_then(|node| *node)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let cell = cells
                .get(node)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let (left, right) = match (&cell.inputs, &cell.state.kind) {
                (
                    RelObservationForestInputs::Binary { left, right },
                    FlatMaintainedRelPlanNodeKind::BlockerProjection { .. },
                ) => (*left, *right),
                _ => return Err(RelQueryError::InconsistentIncrementalDelta),
            };
            let avoided = terminal_units(left, cells)?
                .checked_add(terminal_units(right, cells)?)
                .ok_or(RelQueryError::TransitionEpochExhausted)?;
            stats.factor_blocker_shared_terminal_routes = stats
                .factor_blocker_shared_terminal_routes
                .checked_add(1)
                .ok_or(RelQueryError::TransitionEpochExhausted)?;
            stats.factor_blocker_terminal_duplicate_units_avoided = stats
                .factor_blocker_terminal_duplicate_units_avoided
                .checked_add(avoided)
                .ok_or(RelQueryError::TransitionEpochExhausted)?;
        }
        Ok(())
    }

    fn certified_factor_program(
        root: &RelExpr,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Option<CertifiedFactorProgram> {
        let program = FactorProgram::compile(root, context, registry)?;
        let witness = program.plan_decomposition()?;
        let stats = program.check_certificate(root, &witness, context, registry)?;
        Some(CertifiedFactorProgram {
            program,
            witness,
            stats,
        })
    }

    #[allow(
        clippy::too_many_lines,
        reason = "physical candidate synthesis keeps certified build, exact cover and route assignment in one phase"
    )]
    fn plan_factor_owner_family(
        programs: &[Option<CertifiedFactorProgram>],
        family: &[usize],
        old: &dyn RelationReadSource,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        mass_seeds: Option<&FactorMassSeedCatalog>,
    ) -> Result<Option<FactorOwnerFamilyPlan>, RelQueryError> {
        struct BuiltCandidate {
            route: usize,
            state: PersistentFactorState,
            mass_seed_hits: usize,
            row_seed_factors: usize,
        }

        let mut built = Vec::new();
        for &route in family {
            let certified = programs[route]
                .as_ref()
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let Some((state, mass_seed_hits, row_seed_factors)) =
                PersistentFactorState::build_with_mass_seeds(
                    certified.program.clone(),
                    certified.witness.clone(),
                    certified.stats,
                    old,
                    context,
                    registry,
                    mass_seeds,
                )?
            else {
                continue;
            };
            built.push(BuiltCandidate {
                route,
                state,
                mass_seed_hits,
                row_seed_factors,
            });
        }
        if built.is_empty() {
            return Ok(None);
        }

        let base_built = built;
        let mut built = Vec::new();
        for candidate in base_built {
            let projection_programs = family
                .iter()
                .filter_map(|route| programs[*route].as_ref().map(|program| &program.program))
                .filter(|program| {
                    candidate
                        .state
                        .can_serve_without_projection_witness(program)
                })
                .collect::<Vec<_>>();
            let mut witnessed = candidate.state.clone();
            witnessed.ensure_projection_witnesses_for(&projection_programs)?;
            let added_witness =
                witnessed.projection_witness_count() > candidate.state.projection_witness_count();
            let witness_within_limit = witnessed.within_retained_limit();
            built.push(BuiltCandidate {
                route: candidate.route,
                state: candidate.state,
                mass_seed_hits: candidate.mass_seed_hits,
                row_seed_factors: candidate.row_seed_factors,
            });
            if added_witness && witness_within_limit {
                built.push(BuiltCandidate {
                    route: candidate.route,
                    state: witnessed,
                    mass_seed_hits: candidate.mass_seed_hits,
                    row_seed_factors: candidate.row_seed_factors,
                });
            }
        }

        let served = family
            .iter()
            .copied()
            .filter(|route| {
                programs[*route].as_ref().is_some_and(|program| {
                    built
                        .iter()
                        .any(|candidate| candidate.state.can_serve(&program.program))
                })
            })
            .collect::<Vec<_>>();
        if served.is_empty() {
            return Ok(None);
        }
        let requirements = served
            .iter()
            .map(|route| {
                programs[*route]
                    .as_ref()
                    .unwrap()
                    .program
                    .observation_requirement()
            })
            .collect::<Vec<_>>();
        let candidates = built
            .iter()
            .map(|candidate| {
                FactorStateCandidate::new(
                    candidate.state.workload_capability(),
                    candidate.state.retained_units().max(1),
                )
            })
            .collect::<Vec<_>>();
        let workload = FactorWorkloadPlan::synthesize(&requirements, &candidates)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let selected = workload.selected_candidates().to_vec();
        let estimated_retained_units = workload.estimated_cost();
        let candidate_states = built.len();
        let mut built = built.into_iter().map(Some).collect::<Vec<_>>();
        let mut assigned = BTreeSet::new();
        let mut owners = Vec::new();
        for candidate_index in selected {
            let candidate = built
                .get_mut(candidate_index)
                .and_then(Option::take)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let routes = served
                .iter()
                .copied()
                .filter(|route| {
                    programs[*route]
                        .as_ref()
                        .is_some_and(|program| candidate.state.can_serve(&program.program))
                        && assigned.insert(*route)
                })
                .collect::<Vec<_>>();
            if !routes.is_empty() {
                owners.push(FactorOwnerPlan {
                    physical_route: candidate.route,
                    state: candidate.state,
                    routes,
                    mass_seed_hits: candidate.mass_seed_hits,
                    row_seed_factors: candidate.row_seed_factors,
                });
            }
        }
        if owners.is_empty() {
            return Ok(None);
        }
        Ok(Some(FactorOwnerFamilyPlan {
            owners,
            candidate_states,
            estimated_retained_units,
        }))
    }

    fn install_factor_owner_family(
        roots: &[RelExpr],
        programs: &[Option<CertifiedFactorProgram>],
        plan: FactorOwnerFamilyPlan,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        workspace: &mut FactorForestBuildWorkspace<'_>,
    ) -> Result<(), RelQueryError> {
        workspace.stats.factor_workload_candidate_states = workspace
            .stats
            .factor_workload_candidate_states
            .checked_add(plan.candidate_states)
            .ok_or(RelQueryError::TransitionEpochExhausted)?;
        workspace.stats.factor_workload_selected_owners = workspace
            .stats
            .factor_workload_selected_owners
            .checked_add(plan.owners.len())
            .ok_or(RelQueryError::TransitionEpochExhausted)?;
        workspace.stats.factor_workload_estimated_retained_units = workspace
            .stats
            .factor_workload_estimated_retained_units
            .checked_add(plan.estimated_retained_units)
            .ok_or(RelQueryError::TransitionEpochExhausted)?;
        for owner in plan.owners {
            Self::install_factor_owner_routes(
                roots,
                programs,
                owner.physical_route,
                &owner.state,
                &owner.routes,
                owner.mass_seed_hits,
                owner.row_seed_factors,
                context,
                registry,
                workspace,
            )?;
        }
        Ok(())
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "Installing one selected owner needs its certified routes and forest workspace."
    )]
    fn install_factor_owner_routes(
        roots: &[RelExpr],
        programs: &[Option<CertifiedFactorProgram>],
        physical_route: usize,
        state: &PersistentFactorState,
        routes: &[usize],
        mass_seed_hits: usize,
        row_seed_factors: usize,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        workspace: &mut FactorForestBuildWorkspace<'_>,
    ) -> Result<(), RelQueryError> {
        let owner_route = physical_route;
        let owner_program = &programs[owner_route]
            .as_ref()
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?
            .program;
        let owner_type = roots[owner_route].typecheck(context, registry)?;
        let owner_output = state.output_value_for(owner_program, &owner_type)?;
        let owner = workspace.cells.len();
        workspace.cells.push(Arc::new(RelObservationForestCell {
            expression: roots[owner_route].clone(),
            inputs: RelObservationForestInputs::Direct,
            state: Arc::new(FlatMaintainedRelPlanNode {
                result_type: owner_type,
                kind: FlatMaintainedRelPlanNodeKind::PersistentFactor {
                    state: state.clone(),
                },
            }),
        }));
        workspace.outputs.push(owner_output);
        workspace.stats.local_cell_initializations += 1;
        workspace.stats.factor_mass_seed_hits += mass_seed_hits;
        workspace.stats.factor_row_seed_factors += row_seed_factors;

        let mut unique = 0usize;
        for &route in routes {
            *workspace
                .factor_owner_routes
                .get_mut(route)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)? = Some(owner_route);
            if let Some(&node) = workspace.intern.get(&roots[route]) {
                workspace.root_ids[route] = Some(node);
                workspace.stats.reused_subtrees += 1;
                continue;
            }
            let program = &programs[route]
                .as_ref()
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?
                .program;
            let result_type = roots[route].typecheck(context, registry)?;
            let output = state.output_value_for(program, &result_type)?;
            let node = workspace.cells.len();
            workspace.cells.push(Arc::new(RelObservationForestCell {
                expression: roots[route].clone(),
                inputs: RelObservationForestInputs::Unary(owner),
                state: Arc::new(FlatMaintainedRelPlanNode {
                    result_type,
                    kind: FlatMaintainedRelPlanNodeKind::FactorProjection {
                        program: (*program).clone(),
                    },
                }),
            }));
            workspace.outputs.push(output);
            workspace.intern.insert(roots[route].clone(), node);
            workspace.root_ids[route] = Some(node);
            unique += 1;
            workspace.stats.factor_program_roots += 1;
            workspace.stats.factor_program_certified_roots += 1;
        }
        workspace.stats.factor_program_shared_state_roots += unique.saturating_sub(1);
        Ok(())
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    fn compile_fanout_plan(
        edges: &[RelObservationForestEdge],
        cells: &[Arc<RelObservationForestCell>],
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelObservationForestFanoutPlan, RelQueryError> {
        let mut equality_groups = BTreeMap::<
            (usize, kernel_types::SemanticId),
            Vec<(RelObservationForestEdge, Value)>,
        >::new();
        let mut ordered_groups = BTreeMap::<
            (usize, kernel_types::SemanticId),
            Vec<(RelObservationForestEdge, Value, crate::OrderComparison)>,
        >::new();
        let mut ordinary = Vec::new();

        for edge in edges.iter().copied() {
            if edge.slot != ExecutionInputSlot::Unary {
                ordinary.push(edge);
                continue;
            }
            let cell = cells
                .get(edge.node)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            if matches!(
                cell.state.kind,
                FlatMaintainedRelPlanNodeKind::FactorProjection { .. }
            ) {
                continue;
            }
            match &cell.expression {
                RelExpr::FilterEqConst {
                    column,
                    value,
                    equivalence,
                    ..
                } => equality_groups
                    .entry((*column, *equivalence))
                    .or_default()
                    .push((edge, value.clone())),
                RelExpr::FilterOrderConst {
                    column,
                    value,
                    ordering,
                    comparison,
                    ..
                } => ordered_groups
                    .entry((*column, *ordering))
                    .or_default()
                    .push((edge, value.clone(), *comparison)),
                _ => ordinary.push(edge),
            }
        }

        let mut equality = Vec::new();
        for ((column, equivalence), members) in equality_groups {
            if members.len() < 2 {
                ordinary.extend(members.into_iter().map(|(edge, _)| edge));
                continue;
            }
            let compiled = registry.compile_equivalence(context, equivalence)?;
            let mut routes =
                BTreeMap::<kernel_semantics::CanonicalEqKey, Vec<RelObservationForestNodeId>>::new(
                );
            for (edge, value) in members {
                routes
                    .entry(compiled.canonical_key(&value)?)
                    .or_default()
                    .push(edge.node);
            }
            equality.push(RelObservationEqDispatchFamily {
                column,
                equivalence,
                compiled,
                routes: routes
                    .into_iter()
                    .map(|(key, routes)| (key, routes.into_boxed_slice()))
                    .collect(),
            });
        }

        let mut ordered = Vec::new();
        for ((column, ordering), members) in ordered_groups {
            if members.len() < 2 {
                ordinary.extend(members.into_iter().map(|(edge, _, _)| edge));
                continue;
            }
            let compiled = registry.compile_ordering(context, ordering)?;
            let mut less = BTreeMap::<kernel_semantics::CanonicalOrderKey, Vec<_>>::new();
            let mut less_or_equal = BTreeMap::<kernel_semantics::CanonicalOrderKey, Vec<_>>::new();
            let mut greater = BTreeMap::<kernel_semantics::CanonicalOrderKey, Vec<_>>::new();
            let mut greater_or_equal =
                BTreeMap::<kernel_semantics::CanonicalOrderKey, Vec<_>>::new();
            for (edge, value, comparison) in members {
                let target = match comparison {
                    crate::OrderComparison::Less => &mut less,
                    crate::OrderComparison::LessOrEqual => &mut less_or_equal,
                    crate::OrderComparison::Greater => &mut greater,
                    crate::OrderComparison::GreaterOrEqual => &mut greater_or_equal,
                };
                target
                    .entry(compiled.canonical_key(&value)?)
                    .or_default()
                    .push(edge.node);
            }
            let into_cuts = |cuts: BTreeMap<kernel_semantics::CanonicalOrderKey, Vec<_>>| {
                cuts.into_iter()
                    .map(|(key, routes)| RelObservationOrderCut {
                        key,
                        routes: routes.into_boxed_slice(),
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice()
            };
            ordered.push(RelObservationOrderDispatchFamily {
                column,
                compiled,
                less: into_cuts(less),
                less_or_equal: into_cuts(less_or_equal),
                greater: into_cuts(greater),
                greater_or_equal: into_cuts(greater_or_equal),
            });
        }

        Ok(RelObservationForestFanoutPlan {
            ordinary: ordinary.into_boxed_slice(),
            equality: equality.into_boxed_slice(),
            ordered: ordered.into_boxed_slice(),
        })
    }

    #[allow(
        clippy::similar_names,
        clippy::too_many_arguments,
        clippy::too_many_lines
    )]
    fn intern_subtree(
        expression: &RelExpr,
        old: &dyn RelationReadSource,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        schema_binding: &kernel_semantics::SchemaBinding,
        intern: &mut HashMap<RelExpr, RelObservationForestNodeId>,
        semantic_intern: &mut HashMap<CqSemanticIdentity, RelObservationForestNodeId>,
        semantic_identity_cache: &mut HashMap<RelExpr, Option<CqSemanticIdentity>>,
        semantic_intern_enabled: bool,
        cells: &mut Vec<Arc<RelObservationForestCell>>,
        outputs: &mut Vec<RelationValue>,
        stats: &mut RelObservationForestBuildStats,
    ) -> Result<RelObservationForestNodeId, RelQueryError> {
        if let Some(&node) = intern.get(expression) {
            stats.reused_subtrees = stats
                .reused_subtrees
                .checked_add(1)
                .ok_or(RelQueryError::TransitionEpochExhausted)?;
            return Ok(node);
        }

        let semantic_identity = if semantic_intern_enabled {
            stats.cq_identity_attempts = stats
                .cq_identity_attempts
                .checked_add(1)
                .ok_or(RelQueryError::TransitionEpochExhausted)?;
            let identity = semantic_identity_cache
                .entry(expression.clone())
                .or_insert_with(|| semantic_cq_identity(expression, context, registry))
                .clone();
            if let Some(identity) = identity.as_ref() {
                stats.cq_identity_successes = stats
                    .cq_identity_successes
                    .checked_add(1)
                    .ok_or(RelQueryError::TransitionEpochExhausted)?;
                if identity.is_q_hierarchical() {
                    stats.q_hierarchical_cq_identities = stats
                        .q_hierarchical_cq_identities
                        .checked_add(1)
                        .ok_or(RelQueryError::TransitionEpochExhausted)?;
                }
                if let Some(&node) = semantic_intern.get(identity) {
                    stats.semantic_reused_subtrees = stats
                        .semantic_reused_subtrees
                        .checked_add(1)
                        .ok_or(RelQueryError::TransitionEpochExhausted)?;
                    if intern.insert(expression.clone(), node).is_some() {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                    return Ok(node);
                }
            }
            identity
        } else {
            None
        };

        let inputs = match expression {
            RelExpr::Scan(_) => RelObservationForestInputs::Source,
            RelExpr::FilterEqConst { input, .. }
            | RelExpr::FilterOrderConst { input, .. }
            | RelExpr::FilterEqColumns { input, .. }
            | RelExpr::Project { input, .. }
            | RelExpr::Distinct { input, .. }
            | RelExpr::Group { input, .. }
            | RelExpr::TopKWithTies { input, .. }
            | RelExpr::PromoteToBag(input) => {
                RelObservationForestInputs::Unary(Self::intern_subtree(
                    input,
                    old,
                    context,
                    registry,
                    schema_binding,
                    intern,
                    semantic_intern,
                    semantic_identity_cache,
                    semantic_intern_enabled,
                    cells,
                    outputs,
                    stats,
                )?)
            }
            RelExpr::JoinEq { left, right, .. }
            | RelExpr::Difference { left, right }
            | RelExpr::Union { left, right }
            | RelExpr::AntiJoin { left, right, .. } => RelObservationForestInputs::Binary {
                left: Self::intern_subtree(
                    left,
                    old,
                    context,
                    registry,
                    schema_binding,
                    intern,
                    semantic_intern,
                    semantic_identity_cache,
                    semantic_intern_enabled,
                    cells,
                    outputs,
                    stats,
                )?,
                right: Self::intern_subtree(
                    right,
                    old,
                    context,
                    registry,
                    schema_binding,
                    intern,
                    semantic_intern,
                    semantic_identity_cache,
                    semantic_intern_enabled,
                    cells,
                    outputs,
                    stats,
                )?,
            },
        };

        let result_type = expression.typecheck(context, registry)?;
        let child_output = |node: RelObservationForestNodeId| {
            outputs
                .get(node)
                .cloned()
                .ok_or(RelQueryError::InconsistentIncrementalDelta)
        };
        let child_type = |node: RelObservationForestNodeId| {
            cells
                .get(node)
                .map(|cell| cell.state.result_type.clone())
                .ok_or(RelQueryError::InconsistentIncrementalDelta)
        };

        let (kind, output) = match expression {
            RelExpr::Scan(relation) => {
                let mut rows = Vec::new();
                old.visit_rows(*relation, &mut |row| {
                    rows.push(row.to_vec());
                    Ok(())
                })?;
                stats.source_materializations = stats
                    .source_materializations
                    .checked_add(1)
                    .ok_or(RelQueryError::TransitionEpochExhausted)?;
                stats.source_rows_materialized = stats
                    .source_rows_materialized
                    .checked_add(rows.len())
                    .ok_or(RelQueryError::TransitionEpochExhausted)?;
                let value = relation_value_from_rows(rows, &result_type);
                let canonical_lookup = canonical_row_position_index(
                    value.rows(),
                    relation_column_equivalences(&result_type),
                    schema_binding,
                    registry,
                )?;
                (
                    FlatMaintainedRelPlanNodeKind::Scan {
                        relation: *relation,
                        value: value.rows().to_vec().into(),
                        handles: None,
                        base_witness: None,
                        canonical_lookup,
                    },
                    value,
                )
            }
            RelExpr::FilterEqConst {
                column,
                value,
                equivalence,
                ..
            } => {
                let RelObservationForestInputs::Unary(input) = inputs else {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                };
                let filtered = rel_delta_filter(
                    RelationDelta {
                        inserted: child_output(input)?.into_rows(),
                        removed: Vec::new(),
                        result_type: child_type(input)?,
                    },
                    *column,
                    value,
                    *equivalence,
                    schema_binding,
                    registry,
                )?;
                (
                    FlatMaintainedRelPlanNodeKind::Filter {
                        input,
                        column: *column,
                        value: value.clone(),
                        equivalence: *equivalence,
                    },
                    relation_value_from_rows(filtered.inserted, &result_type),
                )
            }
            RelExpr::FilterOrderConst {
                column,
                value,
                ordering,
                comparison,
                ..
            } => {
                let RelObservationForestInputs::Unary(input) = inputs else {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                };
                let filtered = rel_delta_filter_order_const(
                    RelationDelta {
                        inserted: child_output(input)?.into_rows(),
                        removed: Vec::new(),
                        result_type: child_type(input)?,
                    },
                    *column,
                    value,
                    *ordering,
                    *comparison,
                    schema_binding,
                    registry,
                )?;
                (
                    FlatMaintainedRelPlanNodeKind::FilterOrder {
                        input,
                        column: *column,
                        value: value.clone(),
                        ordering: *ordering,
                        comparison: *comparison,
                    },
                    relation_value_from_rows(filtered.inserted, &result_type),
                )
            }
            RelExpr::FilterEqColumns {
                left_column,
                right_column,
                equivalence,
                ..
            } => {
                let RelObservationForestInputs::Unary(input) = inputs else {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                };
                let filtered = rel_delta_filter_columns(
                    RelationDelta {
                        inserted: child_output(input)?.into_rows(),
                        removed: Vec::new(),
                        result_type: child_type(input)?,
                    },
                    *left_column,
                    *right_column,
                    *equivalence,
                    schema_binding,
                    registry,
                )?;
                (
                    FlatMaintainedRelPlanNodeKind::FilterColumns {
                        input,
                        left_column: *left_column,
                        right_column: *right_column,
                        equivalence: *equivalence,
                    },
                    relation_value_from_rows(filtered.inserted, &result_type),
                )
            }
            RelExpr::Project { columns, .. } => {
                let RelObservationForestInputs::Unary(input) = inputs else {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                };
                let rows = project_rows(child_output(input)?.into_rows(), columns)?;
                if matches!(
                    child_type(input)?.semantics,
                    kernel_schema::RelationSemantics::Set { .. }
                ) {
                    let supports = MaterializedSetSupportState::build_bound(
                        &rows,
                        result_type.clone(),
                        schema_binding,
                        registry,
                    )?;
                    let output = supports.output_value();
                    (
                        FlatMaintainedRelPlanNodeKind::ProjectSet {
                            input,
                            columns: columns.clone(),
                            supports,
                        },
                        output,
                    )
                } else {
                    (
                        FlatMaintainedRelPlanNodeKind::ProjectBag {
                            input,
                            columns: columns.clone(),
                        },
                        relation_value_from_rows(rows, &result_type),
                    )
                }
            }
            RelExpr::Union { .. } => {
                let RelObservationForestInputs::Binary { left, right } = inputs else {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                };
                let mut rows = child_output(left)?.into_rows();
                rows.extend(child_output(right)?.into_rows());
                if matches!(
                    result_type.semantics,
                    kernel_schema::RelationSemantics::Set { .. }
                ) {
                    let supports = MaterializedSetSupportState::build_bound(
                        &rows,
                        result_type.clone(),
                        schema_binding,
                        registry,
                    )?;
                    let output = supports.output_value();
                    (
                        FlatMaintainedRelPlanNodeKind::UnionSet {
                            left,
                            right,
                            supports,
                        },
                        output,
                    )
                } else {
                    (
                        FlatMaintainedRelPlanNodeKind::UnionBag { left, right },
                        relation_value_from_rows(rows, &result_type),
                    )
                }
            }
            RelExpr::Difference { .. } => {
                let RelObservationForestInputs::Binary { left, right } = inputs else {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                };
                let left_output = child_output(left)?;
                let right_output = child_output(right)?;
                let program = FactorBlockerProgram::compile(expression, context, registry)
                    .filter(|program| program.check_certificate(expression, context, registry))
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                let state = program.build_projection_bound(
                    &left_output,
                    &right_output,
                    context,
                    registry,
                    Some(schema_binding),
                )?;
                stats.factor_blocker_projection_authorities = stats
                    .factor_blocker_projection_authorities
                    .checked_add(1)
                    .ok_or(RelQueryError::TransitionEpochExhausted)?;
                stats.factor_blocker_projection_retained_units = stats
                    .factor_blocker_projection_retained_units
                    .checked_add(state.retained_units())
                    .ok_or(RelQueryError::TransitionEpochExhausted)?;
                let output = state.output_value()?;
                (
                    FlatMaintainedRelPlanNodeKind::BlockerProjection { left, right, state },
                    output,
                )
            }
            RelExpr::AntiJoin { .. } => {
                let RelObservationForestInputs::Binary { left, right } = inputs else {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                };
                let left_output = child_output(left)?;
                let right_output = child_output(right)?;
                let program = FactorBlockerProgram::compile(expression, context, registry)
                    .filter(|program| program.check_certificate(expression, context, registry))
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                let state = program.build_projection_bound(
                    &left_output,
                    &right_output,
                    context,
                    registry,
                    Some(schema_binding),
                )?;
                stats.factor_blocker_projection_authorities = stats
                    .factor_blocker_projection_authorities
                    .checked_add(1)
                    .ok_or(RelQueryError::TransitionEpochExhausted)?;
                stats.factor_blocker_projection_retained_units = stats
                    .factor_blocker_projection_retained_units
                    .checked_add(state.retained_units())
                    .ok_or(RelQueryError::TransitionEpochExhausted)?;
                let output = state.output_value()?;
                (
                    FlatMaintainedRelPlanNodeKind::BlockerProjection { left, right, state },
                    output,
                )
            }
            RelExpr::Distinct { .. } => {
                let RelObservationForestInputs::Unary(input) = inputs else {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                };
                let input_output = child_output(input)?;
                let supports = MaterializedSetSupportState::build_bound(
                    input_output.rows(),
                    result_type.clone(),
                    schema_binding,
                    registry,
                )?;
                let output = supports.output_value();
                (
                    FlatMaintainedRelPlanNodeKind::Distinct { input, supports },
                    output,
                )
            }
            RelExpr::PromoteToBag(_) => {
                let RelObservationForestInputs::Unary(input) = inputs else {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                };
                let output = RelationValue::Bag(child_output(input)?.into_rows());
                (
                    FlatMaintainedRelPlanNodeKind::PromoteToBag { input },
                    output,
                )
            }
            RelExpr::JoinEq { .. } => {
                let RelObservationForestInputs::Binary { left, right } = inputs else {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                };
                let left_output = child_output(left)?;
                let right_output = child_output(right)?;
                let state = MaterializedJoinDeltaState::build_from_input_values_bound(
                    expression,
                    &left_output,
                    &right_output,
                    context,
                    registry,
                    Some(schema_binding),
                )?
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                let output = state.output_value(context, registry)?;
                (
                    FlatMaintainedRelPlanNodeKind::Join { left, right, state },
                    output,
                )
            }
            RelExpr::Group { .. } => {
                let RelObservationForestInputs::Unary(input) = inputs else {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                };
                let state = MaterializedGroupDeltaState::build_from_input_value_bound(
                    expression,
                    child_output(input)?,
                    context,
                    registry,
                    Some(schema_binding),
                )?
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                let output = state.output_value()?;
                (
                    FlatMaintainedRelPlanNodeKind::Group { input, state },
                    output,
                )
            }
            RelExpr::TopKWithTies { .. } => {
                let RelObservationForestInputs::Unary(input) = inputs else {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                };
                let state = MaterializedTopKDeltaState::build_from_input_value_bound(
                    expression,
                    child_output(input)?,
                    context,
                    registry,
                    Some(schema_binding),
                )?
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                let output = state.output_value()?;
                (FlatMaintainedRelPlanNodeKind::TopK { input, state }, output)
            }
        };

        stats.local_cell_initializations = stats
            .local_cell_initializations
            .checked_add(1)
            .ok_or(RelQueryError::TransitionEpochExhausted)?;
        let node = cells.len();
        cells.push(Arc::new(RelObservationForestCell {
            expression: expression.clone(),
            inputs,
            state: Arc::new(FlatMaintainedRelPlanNode { result_type, kind }),
        }));
        outputs.push(output);
        if intern.insert(expression.clone(), node).is_some() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        if let Some(identity) = semantic_identity
            && let Some(existing) = semantic_intern.insert(identity, node)
            && existing != node
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        Ok(node)
    }

    pub fn bind_revision(
        &mut self,
        revision: kernel_types::RevisionId,
    ) -> Result<(), RelQueryError> {
        match self.world_revision {
            Some(current) if current == revision => return Ok(()),
            Some(_) => return Err(RelQueryError::RevisionBindingMismatch),
            None => {}
        }
        let next_epoch = self
            .transition_epoch
            .checked_add(1)
            .ok_or(RelQueryError::TransitionEpochExhausted)?;
        self.world_revision = Some(revision);
        self.root_revisions.fill(Some(revision));
        self.transition_epoch = next_epoch;
        Ok(())
    }

    #[must_use]
    pub const fn revision(&self) -> Option<kernel_types::RevisionId> {
        self.world_revision
    }

    #[must_use]
    pub fn root_revision(&self, root: usize) -> Option<kernel_types::RevisionId> {
        self.root_revisions.get(root).copied().flatten()
    }

    #[must_use]
    pub fn root_count(&self) -> usize {
        self.roots.len()
    }

    #[must_use]
    pub fn unique_node_count(&self) -> usize {
        self.cells.len()
    }

    #[must_use]
    pub fn fanout_edge_count(&self) -> usize {
        self.fanout.iter().map(|edges| edges.len()).sum()
    }

    #[must_use]
    pub fn root_node(&self, root: usize) -> Option<RelObservationForestNodeId> {
        self.roots.get(root).copied()
    }

    #[cfg(test)]
    pub(crate) fn test_root_binary_inputs(
        &self,
        root: usize,
    ) -> Option<(RelObservationForestNodeId, RelObservationForestNodeId)> {
        let node = *self.roots.get(root)?;
        let cell = self.cells.get(node)?;
        match cell.inputs {
            RelObservationForestInputs::Binary { left, right } => Some((left, right)),
            _ => None,
        }
    }

    #[must_use]
    pub fn root_expression(&self, root: usize) -> Option<&RelExpr> {
        self.root_expressions.get(root)
    }

    /// Returns the workload-selected Factor owner route serving `root`, if any.
    ///
    /// This records the authority selected during forest synthesis; callers must not
    /// re-run owner selection from consumer syntax.
    #[must_use]
    pub fn factor_owner_route(&self, root: usize) -> Option<usize> {
        self.factor_owner_routes.get(root).copied().flatten()
    }

    /// The single-root observation compiler adopts the already selected
    /// persistent owner. It never repeats row seeding or ownership selection.
    pub(crate) fn selected_single_factor1120(
        &self,
    ) -> Option<crate::factor_program::CarrierFactorBridge> {
        if self.roots.len() != 1 || self.factor_owner_route(0) != Some(0) {
            return None;
        }
        let root = self.cells.get(self.roots[0])?;
        let RelObservationForestInputs::Unary(owner) = root.inputs else {
            return None;
        };
        let FlatMaintainedRelPlanNodeKind::FactorProjection { program } = &root.state.kind else {
            return None;
        };
        let cell = self.cells.get(owner)?;
        let FlatMaintainedRelPlanNodeKind::PersistentFactor { state } = &cell.state.kind else {
            return None;
        };
        if cell.expression != self.root_expressions[0] {
            return None;
        }
        crate::factor_program::CarrierFactorBridge::from_selected_state1120(
            state,
            program,
            self.root_result_types[0].clone(),
        )
    }

    pub(crate) fn selected_blocker1120(
        &self,
        root: usize,
    ) -> Option<&PersistentFactorBlockerProjection> {
        let cell = self.cells.get(*self.roots.get(root)?)?;
        match &cell.state.kind {
            FlatMaintainedRelPlanNodeKind::BlockerProjection { state, .. } => Some(state),
            _ => None,
        }
    }

    pub fn root_output_value(
        &self,
        root: usize,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationValue, RelQueryError> {
        if context != self.semantic_context.context() {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        let node = *self
            .roots
            .get(root)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        if let Some(program) = self
            .factor_root_programs
            .get(root)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?
        {
            let cell = self
                .cells
                .get(node)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let FlatMaintainedRelPlanNodeKind::PersistentFactor { state } = &cell.state.kind else {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            };
            let result_type = self
                .root_result_types
                .get(root)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            return state.output_value_for(program, result_type);
        }
        self.output_value_from_cell(node, context, registry)
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    fn output_value_from_cell(
        &self,
        node_id: RelObservationForestNodeId,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationValue, RelQueryError> {
        let cell = self
            .cells
            .get(node_id)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let node = cell.state.as_ref();
        match &node.kind {
            FlatMaintainedRelPlanNodeKind::PersistentFactor { state } => {
                state.output_value(&node.result_type)
            }
            FlatMaintainedRelPlanNodeKind::FactorProjection { program } => {
                let RelObservationForestInputs::Unary(owner) = cell.inputs else {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                };
                let owner = self
                    .cells
                    .get(owner)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                let FlatMaintainedRelPlanNodeKind::PersistentFactor { state } = &owner.state.kind
                else {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                };
                state.output_value_for(program, &node.result_type)
            }
            FlatMaintainedRelPlanNodeKind::Scan { value, handles, .. } => {
                let rows = if let Some(handles) = handles {
                    handles.ordered_rows(value)?
                } else {
                    value.iter().cloned().collect()
                };
                Ok(relation_value_from_rows(rows, &node.result_type))
            }
            FlatMaintainedRelPlanNodeKind::Filter {
                column,
                value,
                equivalence,
                ..
            } => {
                let RelObservationForestInputs::Unary(input) = cell.inputs else {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                };
                let input_value = self.output_value_from_cell(input, context, registry)?;
                let input_type = self.cells[input].state.result_type.clone();
                let filtered = rel_delta_filter(
                    RelationDelta {
                        inserted: input_value.into_rows(),
                        removed: Vec::new(),
                        result_type: input_type,
                    },
                    *column,
                    value,
                    *equivalence,
                    context,
                    registry,
                )?;
                Ok(relation_value_from_rows(
                    filtered.inserted,
                    &node.result_type,
                ))
            }
            FlatMaintainedRelPlanNodeKind::FilterOrder {
                column,
                value,
                ordering,
                comparison,
                ..
            } => {
                let RelObservationForestInputs::Unary(input) = cell.inputs else {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                };
                let input_value = self.output_value_from_cell(input, context, registry)?;
                let input_type = self.cells[input].state.result_type.clone();
                let filtered = rel_delta_filter_order_const(
                    RelationDelta {
                        inserted: input_value.into_rows(),
                        removed: Vec::new(),
                        result_type: input_type,
                    },
                    *column,
                    value,
                    *ordering,
                    *comparison,
                    context,
                    registry,
                )?;
                Ok(relation_value_from_rows(
                    filtered.inserted,
                    &node.result_type,
                ))
            }
            FlatMaintainedRelPlanNodeKind::FilterColumns {
                left_column,
                right_column,
                equivalence,
                ..
            } => {
                let RelObservationForestInputs::Unary(input) = cell.inputs else {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                };
                let input_value = self.output_value_from_cell(input, context, registry)?;
                let input_type = self.cells[input].state.result_type.clone();
                let filtered = rel_delta_filter_columns(
                    RelationDelta {
                        inserted: input_value.into_rows(),
                        removed: Vec::new(),
                        result_type: input_type,
                    },
                    *left_column,
                    *right_column,
                    *equivalence,
                    context,
                    registry,
                )?;
                Ok(relation_value_from_rows(
                    filtered.inserted,
                    &node.result_type,
                ))
            }
            FlatMaintainedRelPlanNodeKind::ProjectBag { columns, .. } => {
                let RelObservationForestInputs::Unary(input) = cell.inputs else {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                };
                let rows = project_rows(
                    self.output_value_from_cell(input, context, registry)?
                        .into_rows(),
                    columns,
                )?;
                Ok(relation_value_from_rows(rows, &node.result_type))
            }
            FlatMaintainedRelPlanNodeKind::ProjectSet { supports, .. }
            | FlatMaintainedRelPlanNodeKind::Distinct { supports, .. } => {
                Ok(supports.output_value())
            }
            FlatMaintainedRelPlanNodeKind::PromoteToBag { .. } => {
                let RelObservationForestInputs::Unary(input) = cell.inputs else {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                };
                Ok(RelationValue::Bag(
                    self.output_value_from_cell(input, context, registry)?
                        .into_rows(),
                ))
            }
            FlatMaintainedRelPlanNodeKind::UnionBag { .. } => {
                let RelObservationForestInputs::Binary { left, right } = cell.inputs else {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                };
                let mut rows = self
                    .output_value_from_cell(left, context, registry)?
                    .into_rows();
                rows.extend(
                    self.output_value_from_cell(right, context, registry)?
                        .into_rows(),
                );
                Ok(RelationValue::Bag(rows))
            }
            FlatMaintainedRelPlanNodeKind::UnionSet { supports, .. } => Ok(supports.output_value()),
            FlatMaintainedRelPlanNodeKind::BlockerProjection { state, .. } => state.output_value(),
            FlatMaintainedRelPlanNodeKind::Join { state, .. } => {
                state.output_value(context, registry)
            }
            FlatMaintainedRelPlanNodeKind::Group { state, .. } => state.output_value(),
            FlatMaintainedRelPlanNodeKind::TopK { state, .. } => state.output_value(),
        }
    }

    pub fn candidate_from_relation_deltas_for_revision(
        &self,
        target_revision: kernel_types::RevisionId,
        deltas: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(Self, Vec<RelationDelta>), RelQueryError> {
        self.candidate_from_relation_deltas_for_revision_with_stats(
            target_revision,
            deltas,
            context,
            registry,
        )
        .map(|(candidate, effects, _)| (candidate, effects))
    }

    #[doc(hidden)]
    pub fn candidate_from_relation_deltas_for_revision_with_stats(
        &self,
        target_revision: kernel_types::RevisionId,
        deltas: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(Self, Vec<RelationDelta>, usize), RelQueryError> {
        let source_revision = self
            .world_revision
            .ok_or(RelQueryError::RevisionBindingMismatch)?;
        if source_revision == target_revision {
            return Err(RelQueryError::InvalidRevisionTransition);
        }
        if context != self.semantic_context.context() {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        let next_epoch = self
            .transition_epoch
            .checked_add(1)
            .ok_or(RelQueryError::TransitionEpochExhausted)?;
        let planned = self.plan_relation_deltas(deltas, context, registry)?;
        let visited_nodes = planned.visited_nodes;
        let mut outputs = Vec::with_capacity(self.roots.len());
        for route in 0..self.roots.len() {
            let result_type = self
                .root_result_types
                .get(route)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?
                .clone();
            outputs.push(materialize_exact_delta_view(
                &planned.effects[route],
                result_type,
            )?);
        }
        let mut candidate = self.clone();
        candidate.commit_planned_transition(planned);
        candidate.world_revision = Some(target_revision);
        for relation in deltas.keys() {
            if let Some(routes) = candidate.roots_by_relation.get(relation) {
                for &route in &**routes {
                    candidate.root_revisions[route] = Some(target_revision);
                }
            }
        }
        candidate.transition_epoch = next_epoch;
        Ok((candidate, outputs, visited_nodes))
    }

    /// Structural one-step certificate over the entire typed owner/dispatch DAG.
    /// This is a *derived* continuation check: the caller must first authenticate
    /// the predecessor and source-issued input delta against the durable B1 source.
    /// A matching output alone does not certify any retained operator state.
    #[must_use]
    pub fn certifies_typed_source_step709(
        &self,
        candidate: &Self,
        deltas: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> bool {
        let Some(target_revision) = candidate.world_revision else {
            return false;
        };
        if self.world_revision.is_none_or(|old| old >= target_revision)
            || self.semantic_context != candidate.semantic_context
            || deltas.is_empty()
            || self.factor_nodes.is_empty() != candidate.factor_nodes.is_empty()
            || (!self.factor_nodes.is_empty()
                && (!self.certifies_factorized_source_topology698(registry)
                    || !candidate.certifies_factorized_source_topology698(registry)))
        {
            return false;
        }
        self.candidate_from_relation_deltas_for_revision(target_revision, deltas, context, registry)
            .is_ok_and(|(derived, _)| derived == *candidate)
    }

    pub fn rewind_forward_deltas_for_revision_with_stats(
        &self,
        source_revision: kernel_types::RevisionId,
        forward: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(Self, Vec<RelationDelta>, usize), RelQueryError> {
        let inverse = forward
            .iter()
            .map(|(relation, delta)| {
                (
                    *relation,
                    RelationDelta {
                        inserted: delta.removed.clone(),
                        removed: delta.inserted.clone(),
                        result_type: delta.result_type.clone(),
                    },
                )
            })
            .collect::<BTreeMap<_, _>>();
        self.candidate_from_relation_deltas_for_revision_with_stats(
            source_revision,
            &inverse,
            context,
            registry,
        )
    }

    /// Advance a certified staged world whose relation mutations are all
    /// outside the forest's dependencies. Preserve the existing root anchors,
    /// matching an empty planned forward delta without recomputing nodes.
    pub fn advance_certified_unaffected_epoch596(
        &self,
        target_revision: kernel_types::RevisionId,
        context: &kernel_schema::SemanticContext,
    ) -> Result<Self, RelQueryError> {
        let current = self
            .world_revision
            .ok_or(RelQueryError::RevisionBindingMismatch)?;
        if target_revision <= current {
            return Err(RelQueryError::InvalidRevisionTransition);
        }
        if context != self.semantic_context.context() {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        let next_epoch = self
            .transition_epoch
            .checked_add(1)
            .ok_or(RelQueryError::TransitionEpochExhausted)?;
        let mut candidate = self.clone();
        candidate.world_revision = Some(target_revision);
        candidate.transition_epoch = next_epoch;
        Ok(candidate)
    }

    /// An exact inverse of a certified relation-only transition reconstructs
    /// the entire preceding world, including unchanged query roots. Its epoch
    /// is the source epoch, not the last dependency-frontier publication.
    /// A certified epoch with no changes to observed relations changes only
    /// the causal anchor. No query nodes or relation values are recomputed.
    pub fn rewind_certified_unaffected_epoch594(
        &self,
        source_revision: kernel_types::RevisionId,
        context: &kernel_schema::SemanticContext,
    ) -> Result<Self, RelQueryError> {
        let current = self
            .world_revision
            .ok_or(RelQueryError::RevisionBindingMismatch)?;
        if source_revision >= current {
            return Err(RelQueryError::InvalidRevisionTransition);
        }
        if context != self.semantic_context.context() {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        let next_epoch = self
            .transition_epoch
            .checked_add(1)
            .ok_or(RelQueryError::TransitionEpochExhausted)?;
        let mut candidate = self.clone();
        candidate.world_revision = Some(source_revision);
        candidate.root_revisions.fill(Some(source_revision));
        candidate.transition_epoch = next_epoch;
        Ok(candidate)
    }

    pub fn rewind_certified_source_epoch(
        &self,
        source_revision: kernel_types::RevisionId,
        forward: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        self.rewind_certified_source_epoch_with_stats1149(
            source_revision,
            forward,
            context,
            registry,
        )
        .map(|(source, _)| source)
    }

    /// Rewind the receipt-certified world and every root's formation anchor.
    pub fn rewind_certified_source_epoch_with_stats1149(
        &self,
        source_revision: kernel_types::RevisionId,
        forward: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(Self, usize), RelQueryError> {
        let (mut source, _, visited) = self.rewind_forward_deltas_for_revision_with_stats(
            source_revision,
            forward,
            context,
            registry,
        )?;
        source.root_revisions.fill(Some(source_revision));
        Ok((source, visited))
    }

    pub fn impact_root_relation_deltas(
        &self,
        root: usize,
        deltas: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Impact, RelQueryError> {
        if context != self.semantic_context.context() {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        self.roots
            .get(root)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let planned = self.plan_relation_deltas(deltas, context, registry)?;
        let result_type = self
            .root_result_types
            .get(root)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?
            .clone();
        let output = materialize_exact_delta_view(&planned.effects[root], result_type)?;
        Ok(if output.is_empty() {
            Impact::Unaffected
        } else {
            Impact::Changed
        })
    }

    pub fn impact_relation_deltas(
        &self,
        deltas: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Vec<Impact>, RelQueryError> {
        if context != self.semantic_context.context() {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        let planned = self.plan_relation_deltas(deltas, context, registry)?;
        planned
            .effects
            .iter()
            .enumerate()
            .map(|(route, effect)| {
                let result_type = self.root_result_types[route].clone();
                let output = materialize_exact_delta_view(effect, result_type)?;
                Ok(if output.is_empty() {
                    Impact::Unaffected
                } else {
                    Impact::Changed
                })
            })
            .collect()
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    fn plan_relation_deltas(
        &self,
        deltas: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PlannedRelObservationForestTransition, RelQueryError> {
        let mut scratch = UnifiedTransitionScratch::default();
        scratch.ensure_nodes(self.cells.len());
        let mut patches = Vec::new();
        let mut root_effects = vec![MaintainedDelta::default(); self.roots.len()];
        let mut visited_nodes = 0usize;
        let mut equality_rows_classified = 0usize;
        let mut ordered_rows_classified = 0usize;
        let mut fused_filter_effects = 0usize;

        for &node_id in &*self.factor_nodes {
            let cell = self
                .cells
                .get(node_id)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let FlatMaintainedRelPlanNodeKind::PersistentFactor { state } = &cell.state.kind else {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            };
            let Some(planned) = state.plan_update(deltas, context, registry)? else {
                continue;
            };
            visited_nodes = visited_nodes
                .checked_add(1)
                .ok_or(RelQueryError::TransitionEpochExhausted)?;
            for &route in &*self.root_routes[node_id] {
                let program = self
                    .factor_root_programs
                    .get(route)
                    .and_then(Option::as_ref)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                let result_type = self
                    .root_result_types
                    .get(route)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                let effect =
                    state.project_update(&planned, program, result_type, context, registry)?;
                root_effects[route] = maintained_delta_from_relation_delta(effect);
            }
            for edge in &*self.fanout[node_id] {
                let projection = self
                    .cells
                    .get(edge.node)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                let FlatMaintainedRelPlanNodeKind::FactorProjection { program } =
                    &projection.state.kind
                else {
                    continue;
                };
                if edge.slot != ExecutionInputSlot::Unary {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
                let effect = state.project_update(
                    &planned,
                    program,
                    &projection.state.result_type,
                    context,
                    registry,
                )?;
                let effect = maintained_delta_from_relation_delta(effect);
                self.record_root_effect(edge.node, &effect, &mut root_effects);
                self.deliver_fanout(
                    edge.node,
                    &effect,
                    &mut scratch,
                    &mut root_effects,
                    context,
                    registry,
                    &mut visited_nodes,
                    &mut equality_rows_classified,
                    &mut ordered_rows_classified,
                    &mut fused_filter_effects,
                )?;
            }
            let fanout_plan = self
                .fanout_plans
                .get(node_id)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            if !fanout_plan.ordinary.is_empty()
                || !fanout_plan.equality.is_empty()
                || !fanout_plan.ordered.is_empty()
            {
                let owner_effect = state.project_owner_update(
                    &planned,
                    &cell.state.result_type,
                    context,
                    registry,
                )?;
                let owner_effect = maintained_delta_from_relation_delta(owner_effect);
                self.deliver_fanout(
                    node_id,
                    &owner_effect,
                    &mut scratch,
                    &mut root_effects,
                    context,
                    registry,
                    &mut visited_nodes,
                    &mut equality_rows_classified,
                    &mut ordered_rows_classified,
                    &mut fused_filter_effects,
                )?;
            }
            patches.push((
                node_id,
                GraphNodePatch::PersistentFactor(PersistentFactorState::planned_patch(planned)),
            ));
        }

        for (relation, delta) in deltas {
            let Some(&node_id) = self.sources.get(relation) else {
                if self.roots_by_relation.contains_key(relation) {
                    continue;
                }
                return Err(RelQueryError::UnknownRelation(*relation));
            };
            visited_nodes = visited_nodes
                .checked_add(1)
                .ok_or(RelQueryError::TransitionEpochExhausted)?;
            let cell = self
                .cells
                .get(node_id)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let node = cell.state.as_ref();
            let FlatMaintainedRelPlanNodeKind::Scan {
                relation: node_relation,
                value,
                canonical_lookup,
                ..
            } = &node.kind
            else {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            };
            if node_relation != relation {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            if delta.result_type != node.result_type {
                return Err(RelQueryError::TypeMismatch);
            }
            MaterializedSetSupportState::validate_rows(
                &delta.removed,
                &node.result_type,
                context,
                registry,
            )?;
            MaterializedSetSupportState::validate_rows(
                &delta.inserted,
                &node.result_type,
                context,
                registry,
            )?;
            let plan = plan_relation_mutation(
                value,
                delta,
                &node.result_type,
                canonical_lookup,
                context,
                registry,
            )?;
            patches.push((
                node_id,
                GraphNodePatch::Scan(MaintainedScanCommitPatch::Semantic(plan)),
            ));
            let effect = maintained_delta_from_relation_delta(delta.clone());
            self.record_root_effect(node_id, &effect, &mut root_effects);
            self.deliver_fanout(
                node_id,
                &effect,
                &mut scratch,
                &mut root_effects,
                context,
                registry,
                &mut visited_nodes,
                &mut equality_rows_classified,
                &mut ordered_rows_classified,
                &mut fused_filter_effects,
            )?;
        }

        while let Some((node_id, inbox)) = scratch.pop_next() {
            visited_nodes = visited_nodes
                .checked_add(1)
                .ok_or(RelQueryError::TransitionEpochExhausted)?;
            let cell = self
                .cells
                .get(node_id)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let planned = MaterializedRelPlanState::plan_execgraph_node(
                cell.state.as_ref(),
                inbox,
                context,
                registry,
            )?;
            if let Some(patch) = planned.patch {
                patches.push((node_id, patch));
            }
            self.record_root_effect(node_id, &planned.effect, &mut root_effects);
            self.deliver_fanout(
                node_id,
                &planned.effect,
                &mut scratch,
                &mut root_effects,
                context,
                registry,
                &mut visited_nodes,
                &mut equality_rows_classified,
                &mut ordered_rows_classified,
                &mut fused_filter_effects,
            )?;
        }
        scratch.finish_success();
        patches.sort_unstable_by_key(|(node, _)| *node);
        if patches.windows(2).any(|pair| pair[0].0 == pair[1].0) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        Ok(PlannedRelObservationForestTransition {
            patches,
            effects: root_effects,
            visited_nodes,
            equality_rows_classified,
            ordered_rows_classified,
            fused_filter_effects,
        })
    }

    fn record_root_effect(
        &self,
        node: RelObservationForestNodeId,
        effect: &MaintainedDelta,
        roots: &mut [MaintainedDelta],
    ) {
        for &route in &*self.root_routes[node] {
            roots[route] = effect.clone();
        }
    }

    #[allow(
        clippy::only_used_in_recursion,
        clippy::too_many_arguments,
        clippy::too_many_lines,
        reason = "Keep recursive fanout semantics and explicit semantic context together."
    )]
    fn deliver_fanout(
        &self,
        node: RelObservationForestNodeId,
        effect: &MaintainedDelta,
        scratch: &mut UnifiedTransitionScratch<MaintainedDelta>,
        root_effects: &mut [MaintainedDelta],
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        visited_nodes: &mut usize,
        equality_rows_classified: &mut usize,
        ordered_rows_classified: &mut usize,
        fused_filter_effects: &mut usize,
    ) -> Result<(), RelQueryError> {
        if effect.support_len() == 0 {
            return Ok(());
        }
        let plan = self
            .fanout_plans
            .get(node)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        for edge in &*plan.ordinary {
            scratch.deliver(edge.node, edge.slot, effect.clone())?;
        }

        for family in &*plan.equality {
            let mut routed = BTreeMap::<RelObservationForestNodeId, MaintainedDelta>::new();
            let mut error = None;
            effect.visit_exact(|weight, row| {
                if error.is_some() {
                    return;
                }
                let Some(value) = row.get(family.column) else {
                    error = Some(RelQueryError::ColumnOutOfBounds);
                    return;
                };
                let key = match family.compiled.canonical_key(value) {
                    Ok(key) => key,
                    Err(next) => {
                        error = Some(next.into());
                        return;
                    }
                };
                *equality_rows_classified = equality_rows_classified.saturating_add(1);
                if let Some(routes) = family.routes.get(&key) {
                    for &route in &**routes {
                        routed
                            .entry(route)
                            .or_default()
                            .push_exact(weight.clone(), row.clone());
                    }
                }
            });
            if let Some(error) = error {
                return Err(error);
            }
            for (route, filtered) in routed {
                *visited_nodes = visited_nodes
                    .checked_add(1)
                    .ok_or(RelQueryError::TransitionEpochExhausted)?;
                *fused_filter_effects = fused_filter_effects
                    .checked_add(1)
                    .ok_or(RelQueryError::TransitionEpochExhausted)?;
                self.record_root_effect(route, &filtered, root_effects);
                self.deliver_fanout(
                    route,
                    &filtered,
                    scratch,
                    root_effects,
                    context,
                    registry,
                    visited_nodes,
                    equality_rows_classified,
                    ordered_rows_classified,
                    fused_filter_effects,
                )?;
            }
        }

        for family in &*plan.ordered {
            let mut routed = BTreeMap::<RelObservationForestNodeId, MaintainedDelta>::new();
            let mut error = None;
            effect.visit_exact(|weight, row| {
                if error.is_some() {
                    return;
                }
                let Some(value) = row.get(family.column) else {
                    error = Some(RelQueryError::ColumnOutOfBounds);
                    return;
                };
                let key = match family.compiled.canonical_key(value) {
                    Ok(key) => key,
                    Err(next) => {
                        error = Some(next.into());
                        return;
                    }
                };
                *ordered_rows_classified = ordered_rows_classified.saturating_add(1);
                let families = [
                    (crate::OrderComparison::Less, family.less.as_ref()),
                    (
                        crate::OrderComparison::LessOrEqual,
                        family.less_or_equal.as_ref(),
                    ),
                    (crate::OrderComparison::Greater, family.greater.as_ref()),
                    (
                        crate::OrderComparison::GreaterOrEqual,
                        family.greater_or_equal.as_ref(),
                    ),
                ];
                for (comparison, cuts) in families {
                    let boundary = match comparison {
                        crate::OrderComparison::Less => cuts.partition_point(|cut| cut.key <= key),
                        crate::OrderComparison::LessOrEqual => {
                            cuts.partition_point(|cut| cut.key < key)
                        }
                        crate::OrderComparison::Greater => {
                            cuts.partition_point(|cut| cut.key < key)
                        }
                        crate::OrderComparison::GreaterOrEqual => {
                            cuts.partition_point(|cut| cut.key <= key)
                        }
                    };
                    let matching: &[RelObservationOrderCut] = match comparison {
                        crate::OrderComparison::Less | crate::OrderComparison::LessOrEqual => {
                            &cuts[boundary..]
                        }
                        crate::OrderComparison::Greater
                        | crate::OrderComparison::GreaterOrEqual => &cuts[..boundary],
                    };
                    for cut in matching {
                        for &route in &*cut.routes {
                            routed
                                .entry(route)
                                .or_default()
                                .push_exact(weight.clone(), row.clone());
                        }
                    }
                }
            });
            if let Some(error) = error {
                return Err(error);
            }
            for (route, filtered) in routed {
                *visited_nodes = visited_nodes
                    .checked_add(1)
                    .ok_or(RelQueryError::TransitionEpochExhausted)?;
                *fused_filter_effects = fused_filter_effects
                    .checked_add(1)
                    .ok_or(RelQueryError::TransitionEpochExhausted)?;
                self.record_root_effect(route, &filtered, root_effects);
                self.deliver_fanout(
                    route,
                    &filtered,
                    scratch,
                    root_effects,
                    context,
                    registry,
                    visited_nodes,
                    equality_rows_classified,
                    ordered_rows_classified,
                    fused_filter_effects,
                )?;
            }
        }
        Ok(())
    }

    fn commit_planned_transition(&mut self, planned: PlannedRelObservationForestTransition) {
        for (node, patch) in planned.patches {
            let cell = Arc::make_mut(
                self.cells
                    .get_mut(node)
                    .expect("forest patch node must exist"),
            );
            let state = Arc::make_mut(&mut cell.state);
            MaterializedRelPlanState::commit_flat_node_patch(state, patch);
        }
    }

    #[cfg(test)]
    fn test_transition_work(
        &self,
        deltas: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(usize, usize), RelQueryError> {
        let planned = self.plan_relation_deltas(deltas, context, registry)?;
        Ok((planned.visited_nodes, self.cells.len()))
    }

    #[cfg(test)]
    fn test_parameter_family_work(
        &self,
        deltas: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(usize, usize, usize), RelQueryError> {
        let planned = self.plan_relation_deltas(deltas, context, registry)?;
        Ok((
            planned.equality_rows_classified,
            planned.ordered_rows_classified,
            planned.fused_filter_effects,
        ))
    }
}

#[derive(Debug)]
#[cfg(debug_assertions)]
struct PlannedMaintainedRelPlanTransition {
    patch: MaintainedRelPlanPatch,
    effect: MaintainedDelta,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct MaintainedLeafLink {
    previous: Option<kernel_types::StableRowHandle>,
    next: Option<kernel_types::StableRowHandle>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct MaintainedLeafHandles {
    dense_ids: PersistentVec<kernel_types::StableRowHandle>,
    positions: PersistentOrdMap<kernel_types::StableRowHandle, usize>,
    links: PersistentOrdMap<kernel_types::StableRowHandle, MaintainedLeafLink>,
    logical_head: Option<kernel_types::StableRowHandle>,
    logical_tail: Option<kernel_types::StableRowHandle>,
}

impl MaintainedLeafHandles {
    fn new(ids: Vec<kernel_types::StableRowHandle>) -> Result<Self, RelQueryError> {
        let mut positions = PersistentOrdMap::default();
        let mut links = PersistentOrdMap::default();
        for (position, id) in ids.iter().copied().enumerate() {
            if positions.insert(id, position).is_some() {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            let link = MaintainedLeafLink {
                previous: position.checked_sub(1).map(|index| ids[index]),
                next: ids.get(position + 1).copied(),
            };
            links.insert(id, link);
        }
        Ok(Self {
            logical_head: ids.first().copied(),
            logical_tail: ids.last().copied(),
            dense_ids: ids.into(),
            positions,
            links,
        })
    }

    fn row_for_handle<'a>(
        &self,
        value: &'a PersistentVec<Row>,
        id: kernel_types::StableRowHandle,
    ) -> Result<&'a Row, RelQueryError> {
        let position = self
            .positions
            .get(&id)
            .copied()
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        value
            .get(position)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)
    }

    fn ordered_rows(&self, value: &PersistentVec<Row>) -> Result<Vec<Row>, RelQueryError> {
        if value.len() != self.dense_ids.len()
            || self.positions.len() != self.dense_ids.len()
            || self.links.len() != self.dense_ids.len()
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }

        let mut rows = Vec::with_capacity(self.dense_ids.len());
        let mut current = self.logical_head;
        while let Some(id) = current {
            if rows.len() >= self.dense_ids.len() {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            rows.push(self.row_for_handle(value, id)?.clone());
            current = self
                .links
                .get(&id)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?
                .next;
        }
        if rows.len() != self.dense_ids.len() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        Ok(rows)
    }

    fn remove(
        &mut self,
        value: &mut PersistentVec<Row>,
        id: kernel_types::StableRowHandle,
    ) -> Result<(), RelQueryError> {
        let position = self
            .positions
            .remove(&id)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let link = self
            .links
            .remove(&id)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;

        match link.previous {
            Some(previous) => {
                let mut previous_link = *self
                    .links
                    .get(&previous)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                previous_link.next = link.next;
                self.links.insert(previous, previous_link);
            }
            None => self.logical_head = link.next,
        }
        match link.next {
            Some(next) => {
                let mut next_link = *self
                    .links
                    .get(&next)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                next_link.previous = link.previous;
                self.links.insert(next, next_link);
            }
            None => self.logical_tail = link.previous,
        }

        value.swap_remove(position);
        let removed_id = self.dense_ids.swap_remove(position);
        if removed_id != id {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        if position < self.dense_ids.len() {
            self.positions.insert(self.dense_ids[position], position);
        }
        Ok(())
    }

    fn insert(
        &mut self,
        value: &mut PersistentVec<Row>,
        id: kernel_types::StableRowHandle,
        row: Row,
    ) -> Result<(), RelQueryError> {
        if self.positions.contains_key(&id) || self.links.contains_key(&id) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let position = value.len();
        value.push(row);
        self.dense_ids.push(id);
        self.positions.insert(id, position);
        self.links.insert(
            id,
            MaintainedLeafLink {
                previous: self.logical_tail,
                next: None,
            },
        );
        if let Some(previous) = self.logical_tail {
            let mut previous_link = *self
                .links
                .get(&previous)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            previous_link.next = Some(id);
            self.links.insert(previous, previous_link);
        } else {
            self.logical_head = Some(id);
        }
        self.logical_tail = Some(id);
        Ok(())
    }
}

fn combine_maintained_deltas(left: &MaintainedDelta, right: &MaintainedDelta) -> MaintainedDelta {
    let mut combined = MaintainedDelta::with_capacity(left.support_len() + right.support_len());
    left.visit_exact(|weight, row| combined.push_exact(weight.clone(), row.clone()));
    right.visit_exact(|weight, row| combined.push_exact(weight.clone(), row.clone()));
    combined
}

fn collect_flat_maintained_state_requirements(
    arena: &[Arc<FlatMaintainedRelPlanNode>],
    out: &mut BTreeSet<RelDifferentialStateRequirement>,
) {
    for node in arena {
        match node.kind {
            FlatMaintainedRelPlanNodeKind::Scan { .. }
            | FlatMaintainedRelPlanNodeKind::PersistentFactor { .. }
            | FlatMaintainedRelPlanNodeKind::FactorProjection { .. }
            | FlatMaintainedRelPlanNodeKind::Filter { .. }
            | FlatMaintainedRelPlanNodeKind::FilterOrder { .. }
            | FlatMaintainedRelPlanNodeKind::FilterColumns { .. }
            | FlatMaintainedRelPlanNodeKind::ProjectBag { .. }
            | FlatMaintainedRelPlanNodeKind::PromoteToBag { .. }
            | FlatMaintainedRelPlanNodeKind::UnionBag { .. } => {}
            FlatMaintainedRelPlanNodeKind::ProjectSet { .. }
            | FlatMaintainedRelPlanNodeKind::Distinct { .. }
            | FlatMaintainedRelPlanNodeKind::UnionSet { .. } => {
                out.insert(RelDifferentialStateRequirement::SetSupport);
            }
            FlatMaintainedRelPlanNodeKind::BlockerProjection { .. } => {
                out.insert(RelDifferentialStateRequirement::BlockerWitnessProjection);
            }
            FlatMaintainedRelPlanNodeKind::Join { .. } => {
                out.insert(RelDifferentialStateRequirement::JoinFibers);
            }
            FlatMaintainedRelPlanNodeKind::Group { .. } => {
                out.insert(RelDifferentialStateRequirement::GroupAnnotations);
            }
            FlatMaintainedRelPlanNodeKind::TopK { .. } => {
                out.insert(RelDifferentialStateRequirement::OrderedCut);
            }
        }
    }
}

/// Flat `NodeId` owner for maintained relational execution state.
///
/// Construction may use a temporary bottom-up tree to reuse the operator builders, but
/// release states discard that tree after flattening. Runtime planning, validation,
/// output reconstruction, and commit address authoritative state only through the
/// compiled graph's stable postorder `NodeId` coordinates.
#[derive(Debug)]
pub struct MaterializedRelPlanState {
    query: RelExpr,
    semantic_context: kernel_semantics::SchemaBinding,
    differential: Arc<RelDifferentialProgram>,
    result_type: RelType,
    #[cfg(debug_assertions)]
    node: Option<Arc<MaintainedRelPlanNode>>,
    arena: PersistentVec<Arc<FlatMaintainedRelPlanNode>>,
    execgraph_scratch: UnifiedTransitionScratch<MaintainedDelta>,
    transition_epoch: u64,
    revision: Option<kernel_types::RevisionId>,
}

impl Clone for MaterializedRelPlanState {
    fn clone(&self) -> Self {
        Self {
            query: self.query.clone(),
            semantic_context: self.semantic_context.clone(),
            differential: Arc::clone(&self.differential),
            result_type: self.result_type.clone(),
            #[cfg(debug_assertions)]
            node: self.node.as_ref().map(Arc::clone),
            arena: self.arena.clone(),
            execgraph_scratch: UnifiedTransitionScratch::default(),
            transition_epoch: self.transition_epoch,
            revision: self.revision,
        }
    }
}

impl PartialEq for MaterializedRelPlanState {
    fn eq(&self, other: &Self) -> bool {
        self.query == other.query
            && self.semantic_context == other.semantic_context
            && self.differential == other.differential
            && self.result_type == other.result_type
            && self.arena == other.arena
            && self.transition_epoch == other.transition_epoch
            && self.revision == other.revision
    }
}

impl Eq for MaterializedRelPlanState {}

impl MaterializedRelPlanState {
    pub fn build(
        query: &RelExpr,
        old: &kernel_model::FiniteModel,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        Self::build_inner(query, old, context, registry, None, None)
    }

    pub fn build_with_schema_binding(
        query: &RelExpr,
        old: &kernel_model::FiniteModel,
        binding: &kernel_semantics::SchemaBinding,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        Self::build_inner(query, old, binding.context(), registry, None, Some(binding))
    }

    pub fn build_with_scan_seeds(
        query: &RelExpr,
        old: &kernel_model::FiniteModel,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        scan_seeds: &BTreeMap<kernel_types::SemanticId, RelationScanOccurrenceSeed>,
    ) -> Result<Self, RelQueryError> {
        Self::build_inner(query, old, context, registry, Some(scan_seeds), None)
    }

    pub fn build_with_scan_seeds_and_schema_binding(
        query: &RelExpr,
        old: &kernel_model::FiniteModel,
        binding: &kernel_semantics::SchemaBinding,
        registry: &kernel_semantics::SemanticRegistry,
        scan_seeds: &BTreeMap<kernel_types::SemanticId, RelationScanOccurrenceSeed>,
    ) -> Result<Self, RelQueryError> {
        Self::build_inner(
            query,
            old,
            binding.context(),
            registry,
            Some(scan_seeds),
            Some(binding),
        )
    }

    /// Builds maintained state from an already-admitted borrowed relation source.
    /// The caller is responsible for source-root, epoch and layout admission.
    pub fn build_with_source_and_scan_seeds_and_schema_binding(
        query: &RelExpr,
        source: &impl RelationReadSource,
        binding: &kernel_semantics::SchemaBinding,
        registry: &kernel_semantics::SemanticRegistry,
        scan_seeds: &BTreeMap<kernel_types::SemanticId, RelationScanOccurrenceSeed>,
    ) -> Result<Self, RelQueryError> {
        Self::build_inner(
            query,
            source,
            binding.context(),
            registry,
            Some(scan_seeds),
            Some(binding),
        )
    }

    #[must_use]
    pub fn schema_binding(&self) -> &kernel_semantics::SchemaBinding {
        &self.semantic_context
    }

    fn build_inner(
        query: &RelExpr,
        old: &impl RelationReadSource,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        scan_seeds: Option<&BTreeMap<kernel_types::SemanticId, RelationScanOccurrenceSeed>>,
        binding: Option<&kernel_semantics::SchemaBinding>,
    ) -> Result<Self, RelQueryError> {
        let differential = Arc::new(RelDifferentialProgram::compile_bound(
            query, context, registry, binding,
        )?);
        let graph = differential.physical_program().execution_graph();
        if !graph.has_typed_metadata() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let schema_binding = differential.schema_binding().clone();
        let mut arena = Vec::with_capacity(graph.node_count());
        let built = Self::build_flat_subtree(
            query,
            old,
            context,
            registry,
            &differential,
            scan_seeds,
            &mut arena,
            &schema_binding,
        )?;
        if built.id != graph.root() || arena.len() != graph.node_count() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let result_type = graph
            .result_type(built.id)
            .cloned()
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let mut bound_requirements = BTreeSet::new();
        collect_flat_maintained_state_requirements(&arena, &mut bound_requirements);
        if bound_requirements != differential.state_requirements() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        #[cfg(debug_assertions)]
        let node = Some(Arc::new(Self::rehydrate_debug_tree(
            query,
            built.id,
            &arena,
            &schema_binding,
            &differential,
        )?));
        Ok(Self {
            query: query.clone(),
            semantic_context: schema_binding,
            differential,
            result_type,
            #[cfg(debug_assertions)]
            node,
            arena: arena.into(),
            execgraph_scratch: UnifiedTransitionScratch::default(),
            transition_epoch: 0,
            revision: None,
        })
    }

    #[allow(clippy::too_many_lines)]
    fn build_flat_subtree(
        query: &RelExpr,
        old: &impl RelationReadSource,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        differential: &Arc<RelDifferentialProgram>,
        scan_seeds: Option<&BTreeMap<kernel_types::SemanticId, RelationScanOccurrenceSeed>>,
        out: &mut Vec<Arc<FlatMaintainedRelPlanNode>>,
        schema_binding: &kernel_semantics::SchemaBinding,
    ) -> Result<BuiltFlatMaintainedSubtree, RelQueryError> {
        let graph = differential.physical_program().execution_graph();
        let (kind, output) = match query {
            RelExpr::Scan(relation) => {
                let id = out.len();
                let result_type = graph
                    .result_type(id)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                let mut scan_rows = Vec::new();
                old.visit_rows(*relation, &mut |row| {
                    scan_rows.push(row.to_vec());
                    Ok(())
                })?;
                let value = relation_value_from_rows(scan_rows, result_type);
                let canonical_lookup =
                    if let Some(seed) = scan_seeds.and_then(|seeds| seeds.get(relation)) {
                        if seed.relation() != *relation
                            || seed.result_type() != result_type
                            || seed.semantic_context() != context
                            || seed.row_count() != value.rows().len()
                        {
                            return Err(RelQueryError::StructuralRewriteBaseMismatch);
                        }
                        let evidence = seed.canonical_keys_by_row();
                        canonical_row_position_index_from_keys(evidence.iter())
                    } else {
                        canonical_row_position_index(
                            value.rows(),
                            relation_column_equivalences(result_type),
                            context,
                            registry,
                        )?
                    };
                (
                    FlatMaintainedRelPlanNodeKind::Scan {
                        relation: *relation,
                        value: value.rows().to_vec().into(),
                        handles: None,
                        base_witness: None,
                        canonical_lookup,
                    },
                    value,
                )
            }
            RelExpr::FilterEqConst {
                input,
                column,
                value,
                equivalence,
            } => {
                let input = Self::build_flat_subtree(
                    input,
                    old,
                    context,
                    registry,
                    differential,
                    scan_seeds,
                    out,
                    schema_binding,
                )?;
                let input_type = graph
                    .result_type(input.id)
                    .cloned()
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                let filtered = rel_delta_filter(
                    RelationDelta {
                        inserted: input.output.into_rows(),
                        removed: Vec::new(),
                        result_type: input_type,
                    },
                    *column,
                    value,
                    *equivalence,
                    context,
                    registry,
                )?;
                let id = out.len();
                let result_type = graph
                    .result_type(id)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                (
                    FlatMaintainedRelPlanNodeKind::Filter {
                        input: input.id,
                        column: *column,
                        value: value.clone(),
                        equivalence: *equivalence,
                    },
                    relation_value_from_rows(filtered.inserted, result_type),
                )
            }
            RelExpr::FilterOrderConst {
                input,
                column,
                value,
                ordering,
                comparison,
            } => {
                let input = Self::build_flat_subtree(
                    input,
                    old,
                    context,
                    registry,
                    differential,
                    scan_seeds,
                    out,
                    schema_binding,
                )?;
                let input_type = graph
                    .result_type(input.id)
                    .cloned()
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                let filtered = rel_delta_filter_order_const(
                    RelationDelta {
                        inserted: input.output.into_rows(),
                        removed: Vec::new(),
                        result_type: input_type,
                    },
                    *column,
                    value,
                    *ordering,
                    *comparison,
                    context,
                    registry,
                )?;
                let id = out.len();
                let result_type = graph
                    .result_type(id)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                (
                    FlatMaintainedRelPlanNodeKind::FilterOrder {
                        input: input.id,
                        column: *column,
                        value: value.clone(),
                        ordering: *ordering,
                        comparison: *comparison,
                    },
                    relation_value_from_rows(filtered.inserted, result_type),
                )
            }
            RelExpr::FilterEqColumns {
                input,
                left_column,
                right_column,
                equivalence,
            } => {
                let input = Self::build_flat_subtree(
                    input,
                    old,
                    context,
                    registry,
                    differential,
                    scan_seeds,
                    out,
                    schema_binding,
                )?;
                let input_type = graph
                    .result_type(input.id)
                    .cloned()
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                let filtered = rel_delta_filter_columns(
                    RelationDelta {
                        inserted: input.output.into_rows(),
                        removed: Vec::new(),
                        result_type: input_type,
                    },
                    *left_column,
                    *right_column,
                    *equivalence,
                    context,
                    registry,
                )?;
                let id = out.len();
                let result_type = graph
                    .result_type(id)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                (
                    FlatMaintainedRelPlanNodeKind::FilterColumns {
                        input: input.id,
                        left_column: *left_column,
                        right_column: *right_column,
                        equivalence: *equivalence,
                    },
                    relation_value_from_rows(filtered.inserted, result_type),
                )
            }
            RelExpr::Project { input, columns } => {
                let input = Self::build_flat_subtree(
                    input,
                    old,
                    context,
                    registry,
                    differential,
                    scan_seeds,
                    out,
                    schema_binding,
                )?;
                let rows = project_rows(input.output.into_rows(), columns)?;
                let id = out.len();
                let result_type = graph
                    .result_type(id)
                    .cloned()
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                if matches!(
                    graph
                        .result_type(input.id)
                        .ok_or(RelQueryError::InconsistentIncrementalDelta)?
                        .semantics,
                    kernel_schema::RelationSemantics::Set { .. }
                ) {
                    let supports =
                        MaterializedSetSupportState::build(&rows, result_type, context, registry)?;
                    let output = supports.output_value();
                    (
                        FlatMaintainedRelPlanNodeKind::ProjectSet {
                            input: input.id,
                            columns: columns.clone(),
                            supports,
                        },
                        output,
                    )
                } else {
                    let output = relation_value_from_rows(rows, &result_type);
                    (
                        FlatMaintainedRelPlanNodeKind::ProjectBag {
                            input: input.id,
                            columns: columns.clone(),
                        },
                        output,
                    )
                }
            }
            RelExpr::Union { left, right } => {
                let left = Self::build_flat_subtree(
                    left,
                    old,
                    context,
                    registry,
                    differential,
                    scan_seeds,
                    out,
                    schema_binding,
                )?;
                let right = Self::build_flat_subtree(
                    right,
                    old,
                    context,
                    registry,
                    differential,
                    scan_seeds,
                    out,
                    schema_binding,
                )?;
                let id = out.len();
                let result_type = graph
                    .result_type(id)
                    .cloned()
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                if matches!(
                    result_type.semantics,
                    kernel_schema::RelationSemantics::Set { .. }
                ) {
                    let mut rows = left.output.into_rows();
                    rows.extend(right.output.into_rows());
                    let supports =
                        MaterializedSetSupportState::build(&rows, result_type, context, registry)?;
                    let output = supports.output_value();
                    (
                        FlatMaintainedRelPlanNodeKind::UnionSet {
                            left: left.id,
                            right: right.id,
                            supports,
                        },
                        output,
                    )
                } else {
                    let mut rows = left.output.into_rows();
                    rows.extend(right.output.into_rows());
                    let output = relation_value_from_rows(rows, &result_type);
                    (
                        FlatMaintainedRelPlanNodeKind::UnionBag {
                            left: left.id,
                            right: right.id,
                        },
                        output,
                    )
                }
            }
            RelExpr::Difference { left, right } => {
                let left = Self::build_flat_subtree(
                    left,
                    old,
                    context,
                    registry,
                    differential,
                    scan_seeds,
                    out,
                    schema_binding,
                )?;
                let right = Self::build_flat_subtree(
                    right,
                    old,
                    context,
                    registry,
                    differential,
                    scan_seeds,
                    out,
                    schema_binding,
                )?;
                let program = FactorBlockerProgram::compile(query, context, registry)
                    .filter(|program| program.check_certificate(query, context, registry))
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                let state = program.build_projection_bound(
                    &left.output,
                    &right.output,
                    context,
                    registry,
                    Some(schema_binding),
                )?;
                let output = state.output_value()?;
                (
                    FlatMaintainedRelPlanNodeKind::BlockerProjection {
                        left: left.id,
                        right: right.id,
                        state,
                    },
                    output,
                )
            }
            RelExpr::AntiJoin { left, right, .. } => {
                let left = Self::build_flat_subtree(
                    left,
                    old,
                    context,
                    registry,
                    differential,
                    scan_seeds,
                    out,
                    schema_binding,
                )?;
                let right = Self::build_flat_subtree(
                    right,
                    old,
                    context,
                    registry,
                    differential,
                    scan_seeds,
                    out,
                    schema_binding,
                )?;
                let program = FactorBlockerProgram::compile(query, context, registry)
                    .filter(|program| program.check_certificate(query, context, registry))
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                let state = program.build_projection_bound(
                    &left.output,
                    &right.output,
                    context,
                    registry,
                    Some(schema_binding),
                )?;
                let output = state.output_value()?;
                (
                    FlatMaintainedRelPlanNodeKind::BlockerProjection {
                        left: left.id,
                        right: right.id,
                        state,
                    },
                    output,
                )
            }
            RelExpr::Distinct { input, .. } => {
                let input = Self::build_flat_subtree(
                    input,
                    old,
                    context,
                    registry,
                    differential,
                    scan_seeds,
                    out,
                    schema_binding,
                )?;
                let id = out.len();
                let result_type = graph
                    .result_type(id)
                    .cloned()
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                let supports = MaterializedSetSupportState::build(
                    input.output.rows(),
                    result_type,
                    context,
                    registry,
                )?;
                let output = supports.output_value();
                (
                    FlatMaintainedRelPlanNodeKind::Distinct {
                        input: input.id,
                        supports,
                    },
                    output,
                )
            }
            RelExpr::PromoteToBag(input) => {
                let input = Self::build_flat_subtree(
                    input,
                    old,
                    context,
                    registry,
                    differential,
                    scan_seeds,
                    out,
                    schema_binding,
                )?;
                let output = RelationValue::Bag(input.output.into_rows());
                (
                    FlatMaintainedRelPlanNodeKind::PromoteToBag { input: input.id },
                    output,
                )
            }
            RelExpr::JoinEq { left, right, .. } => {
                let left = Self::build_flat_subtree(
                    left,
                    old,
                    context,
                    registry,
                    differential,
                    scan_seeds,
                    out,
                    schema_binding,
                )?;
                let right = Self::build_flat_subtree(
                    right,
                    old,
                    context,
                    registry,
                    differential,
                    scan_seeds,
                    out,
                    schema_binding,
                )?;
                let state = MaterializedJoinDeltaState::build_from_input_values_bound(
                    query,
                    &left.output,
                    &right.output,
                    context,
                    registry,
                    Some(schema_binding),
                )?
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                let output = state.output_value(context, registry)?;
                (
                    FlatMaintainedRelPlanNodeKind::Join {
                        left: left.id,
                        right: right.id,
                        state,
                    },
                    output,
                )
            }
            RelExpr::Group { input, .. } => {
                let input = Self::build_flat_subtree(
                    input,
                    old,
                    context,
                    registry,
                    differential,
                    scan_seeds,
                    out,
                    schema_binding,
                )?;
                let state = MaterializedGroupDeltaState::build_from_input_value_bound(
                    query,
                    input.output,
                    context,
                    registry,
                    Some(schema_binding),
                )?
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                let output = state.output_value()?;
                (
                    FlatMaintainedRelPlanNodeKind::Group {
                        input: input.id,
                        state,
                    },
                    output,
                )
            }
            RelExpr::TopKWithTies { input, .. } => {
                let input = Self::build_flat_subtree(
                    input,
                    old,
                    context,
                    registry,
                    differential,
                    scan_seeds,
                    out,
                    schema_binding,
                )?;
                let state = MaterializedTopKDeltaState::build_from_input_value_bound(
                    query,
                    input.output,
                    context,
                    registry,
                    Some(schema_binding),
                )?
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                let output = state.output_value()?;
                (
                    FlatMaintainedRelPlanNodeKind::TopK {
                        input: input.id,
                        state,
                    },
                    output,
                )
            }
        };
        let id = out.len();
        let result_type = graph
            .result_type(id)
            .cloned()
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        out.push(Arc::new(FlatMaintainedRelPlanNode { result_type, kind }));
        Ok(BuiltFlatMaintainedSubtree { id, output })
    }

    #[cfg(debug_assertions)]
    #[allow(clippy::too_many_lines)]
    fn rehydrate_debug_tree(
        query: &RelExpr,
        node_id: NodeId,
        arena: &[Arc<FlatMaintainedRelPlanNode>],
        binding: &kernel_semantics::SchemaBinding,
        differential: &Arc<RelDifferentialProgram>,
    ) -> Result<MaintainedRelPlanNode, RelQueryError> {
        let flat = arena
            .get(node_id)
            .map(Arc::as_ref)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let child_state =
            |child_query: &RelExpr, child_id: NodeId| -> Result<Box<Self>, RelQueryError> {
                let child = arena
                    .get(child_id)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                Ok(Box::new(Self {
                    query: child_query.clone(),
                    semantic_context: binding.clone(),
                    differential: Arc::clone(differential),
                    result_type: child.result_type.clone(),
                    node: Some(Arc::new(Self::rehydrate_debug_tree(
                        child_query,
                        child_id,
                        arena,
                        binding,
                        differential,
                    )?)),
                    arena: PersistentVec::default(),
                    execgraph_scratch: UnifiedTransitionScratch::default(),
                    transition_epoch: 0,
                    revision: None,
                }))
            };
        Ok(match (query, &flat.kind) {
            (
                RelExpr::Scan(relation),
                FlatMaintainedRelPlanNodeKind::Scan {
                    relation: flat_relation,
                    value,
                    handles,
                    base_witness,
                    canonical_lookup,
                },
            ) if relation == flat_relation => MaintainedRelPlanNode::Scan {
                relation: *relation,
                value: value.clone(),
                handles: handles.clone(),
                base_witness: base_witness.clone(),
                canonical_lookup: canonical_lookup.clone(),
            },
            (
                RelExpr::FilterEqConst {
                    input,
                    column,
                    value,
                    equivalence,
                },
                FlatMaintainedRelPlanNodeKind::Filter { input: id, .. },
            ) => MaintainedRelPlanNode::Filter {
                input: child_state(input, *id)?,
                column: *column,
                value: value.clone(),
                equivalence: *equivalence,
            },
            (
                RelExpr::FilterOrderConst {
                    input,
                    column,
                    value,
                    ordering,
                    comparison,
                },
                FlatMaintainedRelPlanNodeKind::FilterOrder { input: id, .. },
            ) => MaintainedRelPlanNode::FilterOrder {
                input: child_state(input, *id)?,
                column: *column,
                value: value.clone(),
                ordering: *ordering,
                comparison: *comparison,
            },
            (
                RelExpr::FilterEqColumns {
                    input,
                    left_column,
                    right_column,
                    equivalence,
                },
                FlatMaintainedRelPlanNodeKind::FilterColumns { input: id, .. },
            ) => MaintainedRelPlanNode::FilterColumns {
                input: child_state(input, *id)?,
                left_column: *left_column,
                right_column: *right_column,
                equivalence: *equivalence,
            },
            (
                RelExpr::Project { input, columns },
                FlatMaintainedRelPlanNodeKind::ProjectBag { input: id, .. },
            ) => MaintainedRelPlanNode::ProjectBag {
                input: child_state(input, *id)?,
                columns: columns.clone(),
            },
            (
                RelExpr::Project { input, columns },
                FlatMaintainedRelPlanNodeKind::ProjectSet {
                    input: id,
                    supports,
                    ..
                },
            ) => MaintainedRelPlanNode::ProjectSet {
                input: child_state(input, *id)?,
                columns: columns.clone(),
                supports: supports.clone(),
            },
            (
                RelExpr::Distinct { input, .. },
                FlatMaintainedRelPlanNodeKind::Distinct {
                    input: id,
                    supports,
                },
            ) => MaintainedRelPlanNode::Distinct {
                input: child_state(input, *id)?,
                supports: supports.clone(),
            },
            (
                RelExpr::PromoteToBag(input),
                FlatMaintainedRelPlanNodeKind::PromoteToBag { input: id },
            ) => MaintainedRelPlanNode::PromoteToBag {
                input: child_state(input, *id)?,
            },
            (
                RelExpr::Union { left, right },
                FlatMaintainedRelPlanNodeKind::UnionBag {
                    left: left_id,
                    right: right_id,
                },
            ) => MaintainedRelPlanNode::UnionBag {
                left: child_state(left, *left_id)?,
                right: child_state(right, *right_id)?,
            },
            (
                RelExpr::Union { left, right },
                FlatMaintainedRelPlanNodeKind::UnionSet {
                    left: left_id,
                    right: right_id,
                    supports,
                },
            ) => MaintainedRelPlanNode::UnionSet {
                left: child_state(left, *left_id)?,
                right: child_state(right, *right_id)?,
                supports: supports.clone(),
            },
            (
                RelExpr::Difference { left, right } | RelExpr::AntiJoin { left, right, .. },
                FlatMaintainedRelPlanNodeKind::BlockerProjection {
                    left: left_id,
                    right: right_id,
                    state,
                },
            ) => MaintainedRelPlanNode::BlockerProjection {
                left: child_state(left, *left_id)?,
                right: child_state(right, *right_id)?,
                state: state.clone(),
            },
            (
                RelExpr::JoinEq { left, right, .. },
                FlatMaintainedRelPlanNodeKind::Join {
                    left: left_id,
                    right: right_id,
                    state,
                },
            ) => MaintainedRelPlanNode::Join {
                left: child_state(left, *left_id)?,
                right: child_state(right, *right_id)?,
                state: state.clone(),
            },
            (
                RelExpr::Group { input, .. },
                FlatMaintainedRelPlanNodeKind::Group { input: id, state },
            ) => MaintainedRelPlanNode::Group {
                input: child_state(input, *id)?,
                state: state.clone(),
            },
            (
                RelExpr::TopKWithTies { input, .. },
                FlatMaintainedRelPlanNodeKind::TopK { input: id, state },
            ) => MaintainedRelPlanNode::TopK {
                input: child_state(input, *id)?,
                state: state.clone(),
            },
            _ => return Err(RelQueryError::InconsistentIncrementalDelta),
        })
    }

    /// Exact Γ-DTC program whose state requirements are bound by this maintained tree.
    ///
    /// This is reconstructible execution metadata, not semantic authority. Construction
    /// rejects any drift between the compiled differential requirements and the concrete
    /// maintained-state capabilities owned by the tree.
    #[must_use]
    pub fn differential(&self) -> &RelDifferentialProgram {
        self.differential.as_ref()
    }

    /// Rebinds one already-materialized exact plan to a definitionally equal
    /// semantic context without rebuilding its maintained relation state.
    ///
    /// This is deliberately narrower than migration/query rewriting. The
    /// source and target contexts must have identical schema/environment
    /// definitions (revision identifiers may differ), so every canonical key,
    /// ordering/equivalence contract, operator result type and maintained-state
    /// requirement remains exactly the same. Structural migrations must use a
    /// stronger transport theorem rather than this boundary.
    pub fn rebind_definitionally_equivalent_context(
        &mut self,
        target: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), RelQueryError> {
        if !self.semantic_context.definitionally_equivalent(target) {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        if self.revision.is_some() {
            return Err(RelQueryError::RevisionBindingMismatch);
        }

        let differential = Arc::new(RelDifferentialProgram::compile(
            &self.query,
            target,
            registry,
        )?);
        let graph = differential.physical_program().execution_graph();
        let root = graph.root();
        let node_count = graph.node_count();
        let has_typed_metadata = graph.has_typed_metadata();
        let result_type_matches = graph.result_type(root) == Some(&self.result_type);
        if !has_typed_metadata
            || node_count != self.arena.len()
            || root.checked_add(1) != Some(self.arena.len())
            || !result_type_matches
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let mut bound_requirements = BTreeSet::new();
        collect_flat_maintained_state_requirements(&self.arena, &mut bound_requirements);
        if bound_requirements != differential.state_requirements() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }

        let target_binding = differential.schema_binding().clone();
        let next_epoch = self
            .transition_epoch
            .checked_add(1)
            .ok_or(RelQueryError::TransitionEpochExhausted)?;
        self.semantic_context = target_binding;
        self.differential = differential;
        self.transition_epoch = next_epoch;
        #[cfg(debug_assertions)]
        {
            self.node = Some(Arc::new(Self::rehydrate_debug_tree(
                &self.query,
                root,
                &self.arena,
                &self.semantic_context,
                &self.differential,
            )?));
        }
        Ok(())
    }

    /// Retargets one already-materialized plan across a certified structural
    /// migration that preserves every scanned relation's exact row
    /// representation while allowing its semantic relation coordinate to move.
    ///
    /// The relation map is an exact transport certificate supplied by the
    /// migration kernel. Query scan coordinates, flat scan nodes and persistent
    /// base witnesses are rebound together; maintained rows are never scanned,
    /// replayed or re-canonicalized.
    pub fn retarget_row_identity_migration_context(
        &mut self,
        relation_map: &BTreeMap<kernel_types::SemanticId, kernel_types::SemanticId>,
        target: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), RelQueryError> {
        if self.revision.is_some() {
            return Err(RelQueryError::RevisionBindingMismatch);
        }
        let query = self.query.retarget_scan_relations_exact(relation_map)?;
        let differential = Arc::new(RelDifferentialProgram::compile(&query, target, registry)?);
        let graph = differential.physical_program().execution_graph();
        let root = graph.root();
        if !graph.has_typed_metadata()
            || graph.node_count() != self.arena.len()
            || root.checked_add(1) != Some(self.arena.len())
            || graph.result_type(root) != Some(&self.result_type)
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let mut bound_requirements = BTreeSet::new();
        collect_flat_maintained_state_requirements(&self.arena, &mut bound_requirements);
        if bound_requirements != differential.state_requirements() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }

        let rebound = self
            .arena
            .iter()
            .map(|node| {
                let mut node = node.as_ref().clone();
                if let FlatMaintainedRelPlanNodeKind::Scan {
                    relation,
                    base_witness,
                    ..
                } = &mut node.kind
                {
                    let target_relation = *relation_map
                        .get(relation)
                        .ok_or(RelQueryError::UnknownRelation(*relation))?;
                    if let Some(witness) = base_witness {
                        *witness = witness.rebind_observation_identity_context(
                            target_relation,
                            target,
                            registry,
                        )?;
                    }
                    *relation = target_relation;
                }
                Ok(Arc::new(node))
            })
            .collect::<Result<Vec<_>, RelQueryError>>()?;

        let target_binding = differential.schema_binding().clone();
        let next_epoch = self
            .transition_epoch
            .checked_add(1)
            .ok_or(RelQueryError::TransitionEpochExhausted)?;
        self.query = query;
        self.semantic_context = target_binding;
        self.differential = differential;
        self.arena = rebound.into();
        self.transition_epoch = next_epoch;
        #[cfg(debug_assertions)]
        {
            self.node = Some(Arc::new(Self::rehydrate_debug_tree(
                &self.query,
                root,
                &self.arena,
                &self.semantic_context,
                &self.differential,
            )?));
        }
        Ok(())
    }

    #[must_use]
    pub fn query(&self) -> &RelExpr {
        &self.query
    }

    #[must_use]
    pub fn result_type(&self) -> &RelType {
        &self.result_type
    }

    #[must_use]
    pub fn scan_relations(&self) -> BTreeSet<kernel_types::SemanticId> {
        self.arena
            .iter()
            .filter_map(|node| match &node.kind {
                FlatMaintainedRelPlanNodeKind::Scan { relation, .. } => Some(*relation),
                _ => None,
            })
            .collect()
    }

    /// Exact non-mutating Γ-DTC impact of semantic source deltas against this
    /// maintained state. This is the causal-proof boundary: it consumes the
    /// hidden maintained state directly and never replays the query/model.
    pub fn impact_relation_deltas(
        &self,
        deltas: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Impact, RelQueryError> {
        if context != self.semantic_context.context() {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        if deltas.is_empty() {
            return Ok(Impact::Unaffected);
        }
        let mut frames = self.validate_leaf_deltas(deltas, context, registry)?;
        let mut scratch = UnifiedTransitionScratch::default();
        let planned = self.plan_relation_deltas_execgraph_with_scratch(
            &mut frames,
            context,
            registry,
            &mut scratch,
        )?;
        let output = materialize_exact_delta_view(&planned.root_effect, self.result_type.clone())?;
        Ok(if output.is_empty() {
            Impact::Unaffected
        } else {
            Impact::Changed
        })
    }

    /// Advances or rewinds a revision-bound maintained state using exact
    /// semantic relation deltas. This path deliberately has no physical-handle
    /// dependency: causal reconstruction is derived authority and is rebuilt
    /// from durable semantic effects, not from a second physical history store.
    pub fn candidate_from_relation_deltas_for_revision(
        &self,
        target_revision: kernel_types::RevisionId,
        deltas: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(Self, RelationDelta), RelQueryError> {
        let source_revision = self
            .revision
            .ok_or(RelQueryError::RevisionBindingMismatch)?;
        if source_revision == target_revision {
            return Err(RelQueryError::InvalidRevisionTransition);
        }
        if context != self.semantic_context.context() {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        let mut candidate = self.clone();
        let mut frames = candidate.validate_leaf_deltas(deltas, context, registry)?;
        let next_epoch = candidate
            .transition_epoch
            .checked_add(1)
            .ok_or(RelQueryError::TransitionEpochExhausted)?;
        let planned = candidate.plan_relation_deltas_execgraph(&mut frames, context, registry)?;
        let output =
            materialize_exact_delta_view(&planned.root_effect, candidate.result_type.clone())?;
        candidate.commit_graph_patch_set(planned);
        candidate.revision = Some(target_revision);
        candidate.transition_epoch = next_epoch;
        Ok((candidate, output))
    }

    /// One-step full Plan state certification from a pinned predecessor and
    /// authenticated semantic source delta. No result-row comparison suffices.
    #[must_use]
    pub fn certifies_typed_source_step709(
        &self,
        candidate: &Self,
        deltas: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> bool {
        if self.semantic_context != candidate.semantic_context || deltas.is_empty() {
            return false;
        }
        let dependencies = self.query.scan_relations();
        let relevant = deltas
            .iter()
            .filter(|(relation, _)| dependencies.contains(relation))
            .map(|(relation, delta)| (*relation, delta.clone()))
            .collect::<BTreeMap<_, _>>();
        if relevant.is_empty() {
            return self == candidate;
        }
        let Some(target_revision) = candidate.revision else {
            return false;
        };
        if self.revision.is_none_or(|old| old >= target_revision) {
            return false;
        }
        self.candidate_from_relation_deltas_for_revision(
            target_revision,
            &relevant,
            context,
            registry,
        )
        .is_ok_and(|(derived, _)| derived == *candidate)
    }

    pub fn output_value(
        &self,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationValue, RelQueryError> {
        if context != self.semantic_context.context() {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        if self.arena.is_empty() {
            #[cfg(debug_assertions)]
            {
                return self.output_value_recursive(context, registry);
            }
            #[cfg(not(debug_assertions))]
            {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
        }
        let root = self
            .differential
            .physical_program()
            .execution_graph()
            .root();
        self.output_value_from_arena(root, context, registry)
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    fn output_value_from_arena(
        &self,
        node_id: NodeId,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationValue, RelQueryError> {
        let node = self
            .arena
            .get(node_id)
            .map(Arc::as_ref)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        match &node.kind {
            FlatMaintainedRelPlanNodeKind::PersistentFactor { state } => {
                state.output_value(&node.result_type)
            }
            FlatMaintainedRelPlanNodeKind::FactorProjection { .. } => {
                Err(RelQueryError::InconsistentIncrementalDelta)
            }
            FlatMaintainedRelPlanNodeKind::Scan { value, handles, .. } => {
                let rows = if let Some(handles) = handles {
                    handles.ordered_rows(value)?
                } else {
                    value.iter().cloned().collect()
                };
                Ok(relation_value_from_rows(rows, &node.result_type))
            }
            FlatMaintainedRelPlanNodeKind::Filter {
                input,
                column,
                value,
                equivalence,
            } => self.output_unary_filter_from_arena(
                *input,
                &node.result_type,
                context,
                registry,
                |input_delta| {
                    rel_delta_filter(input_delta, *column, value, *equivalence, context, registry)
                },
            ),
            FlatMaintainedRelPlanNodeKind::FilterOrder {
                input,
                column,
                value,
                ordering,
                comparison,
            } => self.output_unary_filter_from_arena(
                *input,
                &node.result_type,
                context,
                registry,
                |input_delta| {
                    rel_delta_filter_order_const(
                        input_delta,
                        *column,
                        value,
                        *ordering,
                        *comparison,
                        context,
                        registry,
                    )
                },
            ),
            FlatMaintainedRelPlanNodeKind::FilterColumns {
                input,
                left_column,
                right_column,
                equivalence,
            } => self.output_unary_filter_from_arena(
                *input,
                &node.result_type,
                context,
                registry,
                |input_delta| {
                    rel_delta_filter_columns(
                        input_delta,
                        *left_column,
                        *right_column,
                        *equivalence,
                        context,
                        registry,
                    )
                },
            ),
            FlatMaintainedRelPlanNodeKind::ProjectBag { input, columns } => {
                let rows = project_rows(
                    self.output_value_from_arena(*input, context, registry)?
                        .into_rows(),
                    columns,
                )?;
                Ok(relation_value_from_rows(rows, &node.result_type))
            }
            FlatMaintainedRelPlanNodeKind::ProjectSet { supports, .. }
            | FlatMaintainedRelPlanNodeKind::Distinct { supports, .. } => {
                Ok(supports.output_value())
            }
            FlatMaintainedRelPlanNodeKind::PromoteToBag { input } => Ok(RelationValue::Bag(
                self.output_value_from_arena(*input, context, registry)?
                    .into_rows(),
            )),
            FlatMaintainedRelPlanNodeKind::UnionBag { left, right } => {
                let mut rows = self
                    .output_value_from_arena(*left, context, registry)?
                    .into_rows();
                rows.extend(
                    self.output_value_from_arena(*right, context, registry)?
                        .into_rows(),
                );
                Ok(RelationValue::Bag(rows))
            }
            FlatMaintainedRelPlanNodeKind::UnionSet { supports, .. } => Ok(supports.output_value()),
            FlatMaintainedRelPlanNodeKind::BlockerProjection { state, .. } => state.output_value(),
            FlatMaintainedRelPlanNodeKind::Join { state, .. } => {
                state.output_value(context, registry)
            }
            FlatMaintainedRelPlanNodeKind::Group { state, .. } => state.output_value(),
            FlatMaintainedRelPlanNodeKind::TopK { state, .. } => state.output_value(),
        }
    }

    fn arena_unary_input_delta(
        &self,
        input: NodeId,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationDelta, RelQueryError> {
        let input_node = self
            .arena
            .get(input)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let input_value = self.output_value_from_arena(input, context, registry)?;
        Ok(RelationDelta {
            inserted: input_value.into_rows(),
            removed: Vec::new(),
            result_type: input_node.result_type.clone(),
        })
    }

    fn output_unary_filter_from_arena<F>(
        &self,
        input: NodeId,
        result_type: &RelType,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        filter: F,
    ) -> Result<RelationValue, RelQueryError>
    where
        F: FnOnce(RelationDelta) -> Result<RelationDelta, RelQueryError>,
    {
        let filtered = filter(self.arena_unary_input_delta(input, context, registry)?)?;
        Ok(relation_value_from_rows(filtered.inserted, result_type))
    }

    #[cfg(debug_assertions)]
    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    fn output_value_recursive(
        &self,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationValue, RelQueryError> {
        let node = self
            .node
            .as_deref()
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        match node {
            MaintainedRelPlanNode::Scan { value, handles, .. } => {
                let rows = if let Some(handles) = handles {
                    handles.ordered_rows(value)?
                } else {
                    value.iter().cloned().collect()
                };
                Ok(relation_value_from_rows(rows, &self.result_type))
            }
            MaintainedRelPlanNode::Filter {
                input,
                column,
                value,
                equivalence,
            } => {
                let input_value = input.output_value_recursive(context, registry)?;
                let input_delta = RelationDelta {
                    inserted: input_value.into_rows(),
                    removed: Vec::new(),
                    result_type: input.result_type.clone(),
                };
                let filtered =
                    rel_delta_filter(input_delta, *column, value, *equivalence, context, registry)?;
                Ok(relation_value_from_rows(
                    filtered.inserted,
                    &self.result_type,
                ))
            }
            MaintainedRelPlanNode::FilterOrder {
                input,
                column,
                value,
                ordering,
                comparison,
            } => {
                let input_value = input.output_value_recursive(context, registry)?;
                let filtered = rel_delta_filter_order_const(
                    RelationDelta {
                        inserted: input_value.into_rows(),
                        removed: Vec::new(),
                        result_type: input.result_type.clone(),
                    },
                    *column,
                    value,
                    *ordering,
                    *comparison,
                    context,
                    registry,
                )?;
                Ok(relation_value_from_rows(
                    filtered.inserted,
                    &self.result_type,
                ))
            }
            MaintainedRelPlanNode::FilterColumns {
                input,
                left_column,
                right_column,
                equivalence,
            } => {
                let input_value = input.output_value_recursive(context, registry)?;
                let input_delta = RelationDelta {
                    inserted: input_value.into_rows(),
                    removed: Vec::new(),
                    result_type: input.result_type.clone(),
                };
                let filtered = rel_delta_filter_columns(
                    input_delta,
                    *left_column,
                    *right_column,
                    *equivalence,
                    context,
                    registry,
                )?;
                Ok(relation_value_from_rows(
                    filtered.inserted,
                    &self.result_type,
                ))
            }
            MaintainedRelPlanNode::ProjectBag { input, columns } => {
                let rows = project_rows(
                    input.output_value_recursive(context, registry)?.into_rows(),
                    columns,
                )?;
                Ok(relation_value_from_rows(rows, &self.result_type))
            }
            MaintainedRelPlanNode::ProjectSet { supports, .. }
            | MaintainedRelPlanNode::Distinct { supports, .. }
            | MaintainedRelPlanNode::UnionSet { supports, .. } => Ok(supports.output_value()),
            MaintainedRelPlanNode::PromoteToBag { input } => Ok(RelationValue::Bag(
                input.output_value_recursive(context, registry)?.into_rows(),
            )),
            MaintainedRelPlanNode::UnionBag { left, right } => {
                let mut rows = left.output_value_recursive(context, registry)?.into_rows();
                rows.extend(right.output_value_recursive(context, registry)?.into_rows());
                Ok(RelationValue::Bag(rows))
            }
            MaintainedRelPlanNode::BlockerProjection { state, .. } => state.output_value(),
            MaintainedRelPlanNode::Join { state, .. } => state.output_value(context, registry),
            MaintainedRelPlanNode::Group { state, .. } => state.output_value(),
            MaintainedRelPlanNode::TopK { state, .. } => state.output_value(),
        }
    }

    pub fn apply_relation_deltas(
        &mut self,
        deltas: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationDelta, RelQueryError> {
        if self.revision.is_some() {
            return Err(RelQueryError::RevisionBoundMutationRequiresPreparedTransition);
        }
        if context != self.semantic_context.context() {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        let transition_program = self
            .differential
            .physical_program()
            .execution_graph()
            .transition_program();
        for relation in deltas.keys() {
            if !transition_program.contains_source(*relation) {
                return Err(RelQueryError::UnknownRelation(*relation));
            }
        }
        #[cfg(debug_assertions)]
        let recursive_oracle = self.recursive_oracle_from_frames(
            self.validate_leaf_deltas(deltas, context, registry)?,
            context,
            registry,
        )?;
        let mut validated_frames = self.validate_leaf_deltas(deltas, context, registry)?;
        let next_epoch = self
            .transition_epoch
            .checked_add(1)
            .ok_or(RelQueryError::TransitionEpochExhausted)?;
        let planned =
            self.plan_relation_deltas_execgraph(&mut validated_frames, context, registry)?;
        let output = materialize_exact_delta_view(&planned.root_effect, self.result_type.clone())?;
        #[cfg(debug_assertions)]
        if !relation_deltas_semantically_equivalent(
            &output,
            &recursive_oracle.1,
            context,
            registry,
        )? {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        self.commit_graph_patch_set(planned);
        #[cfg(debug_assertions)]
        if !relation_values_semantically_equivalent(
            &self.output_value(context, registry)?,
            &recursive_oracle
                .0
                .output_value_recursive(context, registry)?,
            &self.result_type,
            context,
            registry,
        )? {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        #[cfg(debug_assertions)]
        {
            self.node = recursive_oracle.0.node.as_ref().map(Arc::clone);
        }
        self.transition_epoch = next_epoch;
        Ok(output)
    }

    /// Attaches authoritative storage row identities to every `Scan` of one
    /// relation. Each handle is paired with the exact row payload in logical
    /// scan order. The binding is rejected unless it exactly matches the
    /// maintained Scan snapshot; semantic bag equality alone is insufficient.
    pub fn attach_storage_rows(
        &mut self,
        relation: kernel_types::SemanticId,
        rows: &[(kernel_types::StableRowHandle, Row)],
    ) -> Result<(), RelQueryError> {
        self.attach_storage_rows_inner(relation, rows, None)
    }

    /// Attaches storage identities and the already-built exact Γ occurrence
    /// witness owned by the current physical relation. The witness is cloned
    /// by persistent-root sharing; no position -> handle Γ index translation
    /// or row re-canonicalization is performed.
    pub fn attach_storage_rows_with_base_witness(
        &mut self,
        relation: kernel_types::SemanticId,
        rows: &[(kernel_types::StableRowHandle, Row)],
        witness: &crate::RelationBaseWitness,
    ) -> Result<(), RelQueryError> {
        self.attach_storage_rows_inner(relation, rows, Some(witness))
    }

    fn attach_storage_rows_inner(
        &mut self,
        relation: kernel_types::SemanticId,
        rows: &[(kernel_types::StableRowHandle, Row)],
        witness: Option<&crate::RelationBaseWitness>,
    ) -> Result<(), RelQueryError> {
        let next_epoch = self
            .transition_epoch
            .checked_add(1)
            .ok_or(RelQueryError::TransitionEpochExhausted)?;
        let handles = self.validate_storage_rows_binding(relation, rows)?;
        if let Some(witness) = witness {
            if witness.relation() != relation
                || witness.semantic_context() != self.semantic_context.context()
                || !witness.certifies_identity_storage_handles(
                    &rows.iter().map(|(handle, _)| *handle).collect::<Vec<_>>(),
                )
            {
                return Err(RelQueryError::StructuralRewriteBaseMismatch);
            }
            let source_nodes = self
                .differential
                .physical_program()
                .execution_graph()
                .transition_program()
                .source_occurrence_directory(relation)
                .ok_or(RelQueryError::UnknownRelation(relation))?;
            if source_nodes.iter().any(|occurrence| {
                self.arena
                    .get(occurrence.node())
                    .is_none_or(|node| node.result_type != *witness.result_type())
            }) {
                return Err(RelQueryError::TypeMismatch);
            }
        }
        #[cfg(debug_assertions)]
        self.attach_storage_rows_recursive(relation, rows, witness)?;
        self.commit_storage_rows_binding(relation, &handles, witness);
        self.transition_epoch = next_epoch;
        Ok(())
    }

    /// Returns an O(1) clone of the shared current-relation Γ occurrence
    /// witness when every Scan occurrence is bound to the same authority.
    pub fn storage_relation_base_witness(
        &self,
        relation: kernel_types::SemanticId,
    ) -> Result<Option<crate::RelationBaseWitness>, RelQueryError> {
        let occurrences = self
            .differential
            .physical_program()
            .execution_graph()
            .transition_program()
            .source_occurrence_directory(relation)
            .ok_or(RelQueryError::UnknownRelation(relation))?;
        let mut shared: Option<crate::RelationBaseWitness> = None;
        for occurrence in occurrences {
            let node = self
                .arena
                .get(occurrence.node())
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let FlatMaintainedRelPlanNodeKind::Scan { base_witness, .. } = &node.kind else {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            };
            let Some(witness) = base_witness else {
                return Ok(None);
            };
            if let Some(current) = &shared {
                if !current.certifies_same_base(witness) {
                    return Err(RelQueryError::StructuralRewriteBaseMismatch);
                }
            } else {
                shared = Some(witness.clone());
            }
        }
        Ok(shared)
    }

    fn validate_storage_rows_binding(
        &self,
        relation: kernel_types::SemanticId,
        rows: &[(kernel_types::StableRowHandle, Row)],
    ) -> Result<MaintainedLeafHandles, RelQueryError> {
        let program = self
            .differential
            .physical_program()
            .execution_graph()
            .transition_program();
        let occurrences = program
            .source_occurrence_directory(relation)
            .ok_or(RelQueryError::UnknownRelation(relation))?;
        for occurrence in occurrences {
            let node = self
                .arena
                .get(occurrence.node())
                .map(Arc::as_ref)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let FlatMaintainedRelPlanNodeKind::Scan {
                relation: current,
                value,
                ..
            } = &node.kind
            else {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            };
            if *current != relation
                || value.len() != rows.len()
                || value
                    .iter()
                    .zip(rows.iter().map(|(_, row)| row))
                    .any(|(logical, physical)| logical != physical)
            {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
        }
        MaintainedLeafHandles::new(rows.iter().map(|(id, _)| *id).collect())
    }

    fn commit_storage_rows_binding(
        &mut self,
        relation: kernel_types::SemanticId,
        handles: &MaintainedLeafHandles,
        base_witness: Option<&crate::RelationBaseWitness>,
    ) {
        let source_nodes = self
            .differential
            .physical_program()
            .execution_graph()
            .transition_program()
            .source_occurrence_directory(relation)
            .expect("validated storage binding relation must remain compiled")
            .iter()
            .map(|occurrence| occurrence.node())
            .collect::<Vec<_>>();
        for node_id in source_nodes {
            let node = Arc::make_mut(
                self.arena
                    .get_mut(node_id)
                    .expect("compiled storage binding NodeId must remain valid"),
            );
            let FlatMaintainedRelPlanNodeKind::Scan {
                relation: current,
                handles: target,
                base_witness: target_witness,
                ..
            } = &mut node.kind
            else {
                unreachable!("compiled storage binding source must remain a Scan");
            };
            debug_assert_eq!(*current, relation);
            *target = Some(handles.clone());
            *target_witness = base_witness.cloned();
        }
    }

    #[cfg(debug_assertions)]
    fn attach_storage_rows_recursive(
        &mut self,
        relation: kernel_types::SemanticId,
        rows: &[(kernel_types::StableRowHandle, Row)],
        base_witness: Option<&crate::RelationBaseWitness>,
    ) -> Result<(), RelQueryError> {
        match Arc::make_mut(
            self.node
                .as_mut()
                .expect("debug construction tree must exist while binding storage rows"),
        ) {
            MaintainedRelPlanNode::Scan {
                relation: current,
                value,
                handles,
                base_witness: target_witness,
                ..
            } => {
                if *current != relation {
                    return Ok(());
                }
                if value.len() != rows.len()
                    || value
                        .iter()
                        .zip(rows.iter().map(|(_, row)| row))
                        .any(|(logical, physical)| logical != physical)
                {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
                *handles = Some(MaintainedLeafHandles::new(
                    rows.iter().map(|(id, _)| *id).collect(),
                )?);
                *target_witness = base_witness.cloned();
                Ok(())
            }
            MaintainedRelPlanNode::Filter { input, .. }
            | MaintainedRelPlanNode::FilterOrder { input, .. }
            | MaintainedRelPlanNode::FilterColumns { input, .. }
            | MaintainedRelPlanNode::ProjectBag { input, .. }
            | MaintainedRelPlanNode::ProjectSet { input, .. }
            | MaintainedRelPlanNode::Distinct { input, .. }
            | MaintainedRelPlanNode::PromoteToBag { input }
            | MaintainedRelPlanNode::Group { input, .. }
            | MaintainedRelPlanNode::TopK { input, .. } => {
                input.attach_storage_rows_recursive(relation, rows, base_witness)
            }
            MaintainedRelPlanNode::UnionBag { left, right }
            | MaintainedRelPlanNode::UnionSet { left, right, .. }
            | MaintainedRelPlanNode::BlockerProjection { left, right, .. }
            | MaintainedRelPlanNode::Join { left, right, .. } => {
                left.attach_storage_rows_recursive(relation, rows, base_witness)?;
                right.attach_storage_rows_recursive(relation, rows, base_witness)
            }
        }
    }

    /// Binds this maintained snapshot to its dependency-frontier revision anchor.
    ///
    /// The anchor advances only when a dependency of this materialization changes;
    /// a runtime may therefore publish unrelated global revisions without cloning
    /// this state solely to rewrite a revision tag. A bound state can advance only
    /// through a revision-aware candidate transition.
    pub fn bind_revision(
        &mut self,
        revision: kernel_types::RevisionId,
    ) -> Result<(), RelQueryError> {
        match self.revision {
            Some(current) if current == revision => return Ok(()),
            Some(_) => return Err(RelQueryError::RevisionBindingMismatch),
            None => {}
        }
        let next_epoch = self
            .transition_epoch
            .checked_add(1)
            .ok_or(RelQueryError::TransitionEpochExhausted)?;
        self.revision = Some(revision);
        self.transition_epoch = next_epoch;
        Ok(())
    }

    #[must_use]
    pub const fn revision(&self) -> Option<kernel_types::RevisionId> {
        self.revision
    }

    #[must_use]
    pub const fn transition_epoch(&self) -> u64 {
        self.transition_epoch
    }

    #[cfg(test)]
    fn test_arena_shares_storage_with(&self, other: &Self) -> bool {
        self.arena.shares_storage_with(&other.arena)
    }

    #[cfg(test)]
    fn test_arena_len(&self) -> usize {
        self.arena.len()
    }

    #[cfg(test)]
    fn test_node_arc_shared_with(&self, other: &Self, node: NodeId) -> Option<bool> {
        Some(Arc::ptr_eq(self.arena.get(node)?, other.arena.get(node)?))
    }

    #[cfg(test)]
    fn test_scan_value_sharing_with(&self, other: &Self, node: NodeId) -> Option<bool> {
        let left = self.arena.get(node)?;
        let right = other.arena.get(node)?;
        match (&left.kind, &right.kind) {
            (
                FlatMaintainedRelPlanNodeKind::Scan { value: left, .. },
                FlatMaintainedRelPlanNodeKind::Scan { value: right, .. },
            ) => Some(left.shares_storage_with(right)),
            _ => None,
        }
    }

    #[cfg(test)]
    fn test_scan_value_page_sharing_with(
        &self,
        other: &Self,
        node: NodeId,
        index: usize,
    ) -> Option<bool> {
        let left = self.arena.get(node)?;
        let right = other.arena.get(node)?;
        match (&left.kind, &right.kind) {
            (
                FlatMaintainedRelPlanNodeKind::Scan { value: left, .. },
                FlatMaintainedRelPlanNodeKind::Scan { value: right, .. },
            ) => Some(left.shares_page_with(right, index)),
            _ => None,
        }
    }

    #[cfg(test)]
    fn test_scan_value_len(&self, node: NodeId) -> Option<usize> {
        match &self.arena.get(node)?.kind {
            FlatMaintainedRelPlanNodeKind::Scan { value, .. } => Some(value.len()),
            _ => None,
        }
    }

    #[cfg(test)]
    fn test_distinct_support_sharing_with(&self, other: &Self) -> Option<(bool, bool)> {
        let left = self.arena.iter().find_map(|node| match &node.kind {
            FlatMaintainedRelPlanNodeKind::Distinct { supports, .. } => Some(supports),
            _ => None,
        })?;
        let right = other.arena.iter().find_map(|node| match &node.kind {
            FlatMaintainedRelPlanNodeKind::Distinct { supports, .. } => Some(supports),
            _ => None,
        })?;
        Some(left.test_shares_storage_with(right))
    }

    #[cfg(test)]
    fn test_blocker_storage_sharing_with(&self, other: &Self) -> Option<bool> {
        let left = self.arena.iter().find_map(|node| match &node.kind {
            FlatMaintainedRelPlanNodeKind::BlockerProjection { state, .. } => Some(state),
            _ => None,
        })?;
        let right = other.arena.iter().find_map(|node| match &node.kind {
            FlatMaintainedRelPlanNodeKind::BlockerProjection { state, .. } => Some(state),
            _ => None,
        })?;
        left.test_shares_difference_storage_with(right)
    }

    #[cfg(test)]
    fn test_group_storage_sharing_with(&self, other: &Self) -> Option<(bool, bool)> {
        let left = self.arena.iter().find_map(|node| match &node.kind {
            FlatMaintainedRelPlanNodeKind::Group { state, .. } => Some(state),
            _ => None,
        })?;
        let right = other.arena.iter().find_map(|node| match &node.kind {
            FlatMaintainedRelPlanNodeKind::Group { state, .. } => Some(state),
            _ => None,
        })?;
        Some(left.test_storage_sharing_with(right))
    }

    #[cfg(test)]
    fn test_execgraph_sparse_patch_shape(
        &self,
        deltas: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(usize, Vec<NodeId>, usize), RelQueryError> {
        let mut frames = self.validate_leaf_deltas(deltas, context, registry)?;
        let mut scratch = UnifiedTransitionScratch::default();
        let patch = self.plan_relation_deltas_execgraph_with_scratch(
            &mut frames,
            context,
            registry,
            &mut scratch,
        )?;
        Ok((
            patch.nodes.len(),
            patch.nodes.iter().map(|(node_id, _)| *node_id).collect(),
            self.differential
                .physical_program()
                .execution_graph()
                .node_count(),
        ))
    }

    #[cfg(all(test, not(debug_assertions)))]
    fn test_compiled_graph_shape(&self) -> (usize, bool) {
        let graph = self.differential.physical_program().execution_graph();
        (graph.node_count(), graph.has_typed_metadata())
    }

    /// Builds a detached candidate for a revision-bound maintained plan from
    /// storage-resolved row identities. The current dependency-frontier anchor
    /// is authoritative and is advanced to `target_revision` only in the detached
    /// candidate. Publication remains owned by `kernel-plan`.
    pub fn candidate_from_storage_resolved_deltas_for_revision(
        &self,
        target_revision: kernel_types::RevisionId,
        deltas: &BTreeMap<kernel_types::SemanticId, StorageResolvedRelationDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(Self, RelationDelta), RelQueryError> {
        let source_revision = self
            .revision
            .ok_or(RelQueryError::RevisionBindingMismatch)?;
        if source_revision == target_revision {
            return Err(RelQueryError::InvalidRevisionTransition);
        }
        let mut candidate = self.clone();
        let output_delta = candidate.apply_storage_resolved_deltas_in_place(
            target_revision,
            deltas,
            context,
            registry,
        )?;
        candidate.revision = Some(target_revision);
        Ok((candidate, output_delta))
    }

    /// Builds the exact same compiled-edge frame map as the semantic-delta
    /// planner, but seals Scan publication to already-resolved stable handles.
    /// All operator state above Scan therefore goes through one immutable
    /// plan/commit semantics regardless of the source delta representation.
    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    fn validate_resolved_leaf_frames(
        &self,
        target_revision: kernel_types::RevisionId,
        deltas: &BTreeMap<kernel_types::SemanticId, StorageResolvedRelationDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<ValidatedLeafTransitionFrames, RelQueryError> {
        let mut frames = BTreeMap::new();
        let program = self
            .differential
            .physical_program()
            .execution_graph()
            .transition_program();
        for (relation, resolved) in deltas {
            let occurrences = program
                .source_occurrence_directory(*relation)
                .ok_or(RelQueryError::UnknownRelation(*relation))?;
            for occurrence in occurrences {
                let node = self
                    .arena
                    .get(occurrence.node())
                    .map(Arc::as_ref)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                let FlatMaintainedRelPlanNodeKind::Scan {
                    relation: node_relation,
                    value,
                    handles,
                    base_witness,
                    ..
                } = &node.kind
                else {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                };
                if node_relation != relation || resolved.relation() != *relation {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
                let edge = CompiledDeltaEdgeIdentity::new(occurrence.ordinal(), *relation);
                if resolved.delta().result_type != node.result_type
                    || resolved.removed_handles().len() != resolved.delta().removed.len()
                    || resolved.inserted_handles().len() != resolved.delta().inserted.len()
                {
                    return Err(RelQueryError::TypeMismatch);
                }
                MaterializedSetSupportState::validate_rows(
                    &resolved.delta().removed,
                    &node.result_type,
                    context,
                    registry,
                )?;
                MaterializedSetSupportState::validate_rows(
                    &resolved.delta().inserted,
                    &node.result_type,
                    context,
                    registry,
                )?;
                let handles = handles
                    .as_ref()
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                let mut seen_removed = BTreeSet::new();
                for (id, row) in resolved
                    .removed_handles()
                    .iter()
                    .copied()
                    .zip(&resolved.delta().removed)
                {
                    if !seen_removed.insert(id) || handles.row_for_handle(value, id)? != row {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                }
                let mut seen_inserted = BTreeSet::new();
                for id in resolved.inserted_handles() {
                    if !seen_inserted.insert(*id) {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                }
                if seen_inserted
                    .iter()
                    .any(|id| !seen_removed.contains(id) && handles.positions.contains_key(id))
                {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
                let updated_handles = seen_removed
                    .intersection(&seen_inserted)
                    .copied()
                    .collect::<BTreeSet<_>>();
                let old_rows = resolved
                    .removed_handles()
                    .iter()
                    .copied()
                    .zip(&resolved.delta().removed)
                    .collect::<BTreeMap<_, _>>();
                let new_rows = resolved
                    .inserted_handles()
                    .iter()
                    .copied()
                    .zip(&resolved.delta().inserted)
                    .collect::<BTreeMap<_, _>>();
                let updates = updated_handles
                    .iter()
                    .map(|id| {
                        Ok((
                            *id,
                            (*old_rows
                                .get(id)
                                .ok_or(RelQueryError::InconsistentIncrementalDelta)?)
                            .clone(),
                            (*new_rows
                                .get(id)
                                .ok_or(RelQueryError::InconsistentIncrementalDelta)?)
                            .clone(),
                        ))
                    })
                    .collect::<Result<Vec<_>, RelQueryError>>()?;
                let retired = resolved
                    .removed_handles()
                    .iter()
                    .copied()
                    .zip(&resolved.delta().removed)
                    .filter(|(id, _)| !updated_handles.contains(id))
                    .map(|(id, old)| (id, old.clone()))
                    .collect::<Vec<_>>();
                let born = resolved
                    .inserted_handles()
                    .iter()
                    .copied()
                    .zip(&resolved.delta().inserted)
                    .filter(|(id, _)| !updated_handles.contains(id))
                    .map(|(id, new)| (id, new.clone()))
                    .collect::<Vec<_>>();
                let mut updated = Vec::new();
                let mut removed_handles = Vec::new();
                let mut inserted = Vec::new();
                for ((id, key), row) in resolved
                    .inserted_handles()
                    .iter()
                    .copied()
                    .zip(resolved.inserted_keys())
                    .zip(&resolved.delta().inserted)
                {
                    if updated_handles.contains(&id) {
                        updated.push((id, key.clone(), row.clone()));
                    } else {
                        inserted.push((id, key.clone(), row.clone()));
                    }
                }
                removed_handles.extend(retired.iter().map(|(id, _)| *id));
                let next_base_witness = match base_witness {
                    Some(witness) if !updates.is_empty() => {
                        let created = born.iter().map(|(_, row)| row.clone()).collect::<Vec<_>>();
                        let issued = witness.advance_exact_source_mixed652(
                            target_revision,
                            &retired,
                            &updates,
                            &created,
                            registry,
                        )?;
                        if issued.created_handles()
                            != born.iter().map(|(id, _)| *id).collect::<Vec<_>>()
                        {
                            return Err(RelQueryError::InconsistentIncrementalDelta);
                        }
                        Some(issued.successor().clone())
                    }
                    Some(witness) => witness.advance_with_expected_handles(
                        kernel_types::RevisionId::new(0),
                        resolved.delta(),
                        resolved.removed_handles(),
                        resolved.inserted_handles(),
                        registry,
                    )?,
                    None => None,
                };
                let patch = StorageResolvedScanPatch {
                    removed_handles,
                    inserted,
                    updated,
                    next_base_witness,
                };
                if frames
                    .insert(
                        edge,
                        ValidatedTransitionFrame::new(
                            edge,
                            MaintainedScanCommitPatch::StorageResolved(patch),
                            resolved.delta().clone(),
                        ),
                    )
                    .is_some()
                {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
            }
        }
        Ok(frames)
    }

    fn commit_storage_resolved_scan_patch(
        value: &mut PersistentVec<Row>,
        handles: &mut Option<MaintainedLeafHandles>,
        base_witness: &mut Option<crate::RelationBaseWitness>,
        canonical_lookup: &mut CanonicalRowPositionIndex,
        patch: StorageResolvedScanPatch,
    ) {
        let handles = handles
            .as_mut()
            .expect("sealed storage-resolved Scan patch requires bound handles");
        let StorageResolvedScanPatch {
            removed_handles,
            inserted,
            updated,
            next_base_witness,
        } = patch;
        for id in removed_handles {
            let position = *handles
                .positions
                .get(&id)
                .expect("validated storage-resolved Scan removal must have a position");
            canonical_lookup.remove_position(position);
            handles
                .remove(value, id)
                .expect("validated storage-resolved Scan removal must commit");
        }
        for (id, key, row) in inserted {
            handles
                .insert(value, id, row)
                .expect("validated storage-resolved Scan insertion must commit");
            canonical_lookup.push_key(key);
        }
        for (id, key, row) in updated {
            let position = *handles
                .positions
                .get(&id)
                .expect("validated same-handle Scan update must preserve its position");
            canonical_lookup.replace_position(position, key);
            value.set(position, row);
        }
        *base_witness = next_base_witness;
    }

    fn apply_storage_resolved_deltas_in_place(
        &mut self,
        target_revision: kernel_types::RevisionId,
        deltas: &BTreeMap<kernel_types::SemanticId, StorageResolvedRelationDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationDelta, RelQueryError> {
        if context != self.semantic_context.context() {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        let transition_program = self
            .differential
            .physical_program()
            .execution_graph()
            .transition_program();
        for (relation, resolved) in deltas {
            if *relation != resolved.relation() || !transition_program.contains_source(*relation) {
                return Err(RelQueryError::UnknownRelation(*relation));
            }
        }
        #[cfg(debug_assertions)]
        let recursive_oracle = self.recursive_oracle_from_frames(
            self.validate_resolved_leaf_frames(target_revision, deltas, context, registry)?,
            context,
            registry,
        )?;
        let mut validated_frames =
            self.validate_resolved_leaf_frames(target_revision, deltas, context, registry)?;
        let next_epoch = self
            .transition_epoch
            .checked_add(1)
            .ok_or(RelQueryError::TransitionEpochExhausted)?;
        let planned =
            self.plan_relation_deltas_execgraph(&mut validated_frames, context, registry)?;
        let output = materialize_exact_delta_view(&planned.root_effect, self.result_type.clone())?;
        #[cfg(debug_assertions)]
        if !relation_deltas_semantically_equivalent(
            &output,
            &recursive_oracle.1,
            context,
            registry,
        )? {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        self.commit_graph_patch_set(planned);
        #[cfg(debug_assertions)]
        if !relation_values_semantically_equivalent(
            &self.output_value(context, registry)?,
            &recursive_oracle
                .0
                .output_value_recursive(context, registry)?,
            &self.result_type,
            context,
            registry,
        )? {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        #[cfg(debug_assertions)]
        {
            self.node = recursive_oracle.0.node.as_ref().map(Arc::clone);
        }
        self.transition_epoch = next_epoch;
        Ok(output)
    }

    fn validate_leaf_deltas(
        &self,
        deltas: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<ValidatedLeafTransitionFrames, RelQueryError> {
        let mut frames = BTreeMap::new();
        let program = self
            .differential
            .physical_program()
            .execution_graph()
            .transition_program();
        for (relation, delta) in deltas {
            let occurrences = program
                .source_occurrence_directory(*relation)
                .ok_or(RelQueryError::UnknownRelation(*relation))?;
            for occurrence in occurrences {
                let node = self
                    .arena
                    .get(occurrence.node())
                    .map(Arc::as_ref)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                let FlatMaintainedRelPlanNodeKind::Scan {
                    relation: node_relation,
                    value,
                    canonical_lookup,
                    ..
                } = &node.kind
                else {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                };
                if node_relation != relation {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
                let edge = CompiledDeltaEdgeIdentity::new(occurrence.ordinal(), *relation);
                if delta.result_type != node.result_type {
                    return Err(RelQueryError::TypeMismatch);
                }
                MaterializedSetSupportState::validate_rows(
                    &delta.removed,
                    &node.result_type,
                    context,
                    registry,
                )?;
                MaterializedSetSupportState::validate_rows(
                    &delta.inserted,
                    &node.result_type,
                    context,
                    registry,
                )?;
                let plan = plan_relation_mutation(
                    value,
                    delta,
                    &node.result_type,
                    canonical_lookup,
                    context,
                    registry,
                )?;
                if frames
                    .insert(
                        edge,
                        ValidatedTransitionFrame::new(
                            edge,
                            MaintainedScanCommitPatch::Semantic(plan),
                            delta.clone(),
                        ),
                    )
                    .is_some()
                {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
            }
        }
        Ok(frames)
    }

    fn plan_relation_deltas_execgraph(
        &mut self,
        validated_frames: &mut ValidatedLeafTransitionFrames,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<GraphPatchSet, RelQueryError> {
        let mut scratch = std::mem::take(&mut self.execgraph_scratch);
        let result = self.plan_relation_deltas_execgraph_with_scratch(
            validated_frames,
            context,
            registry,
            &mut scratch,
        );
        if result.is_err() {
            scratch.reset();
        }
        self.execgraph_scratch = scratch;
        result
    }

    fn plan_relation_deltas_execgraph_with_scratch(
        &self,
        validated_frames: &mut ValidatedLeafTransitionFrames,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        scratch: &mut UnifiedTransitionScratch<MaintainedDelta>,
    ) -> Result<GraphPatchSet, RelQueryError> {
        let graph = self.differential.physical_program().execution_graph();
        let program = graph.transition_program();
        if self.arena.len() != graph.node_count() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }

        let mut patches = Vec::new();
        scratch.ensure_nodes(graph.node_count());
        scratch.reset();
        let mut root_effect = MaintainedDelta::default();

        for (edge, frame) in std::mem::take(validated_frames) {
            if frame.edge() != edge {
                scratch.reset();
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            let node_id = program
                .source_node_for_occurrence(edge.relation(), edge.ordinal())
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let state = self
                .arena
                .get(node_id)
                .map(Arc::as_ref)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let FlatMaintainedRelPlanNodeKind::Scan { relation, .. } = &state.kind else {
                scratch.reset();
                return Err(RelQueryError::InconsistentIncrementalDelta);
            };
            if *relation != edge.relation() {
                scratch.reset();
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            let (patch, delta) = frame.into_parts();
            if delta.result_type != state.result_type {
                scratch.reset();
                return Err(RelQueryError::TypeMismatch);
            }
            patches.push((node_id, GraphNodePatch::Scan(patch)));
            let effect = maintained_delta_from_relation_delta(delta);
            if node_id == program.root() {
                root_effect = effect;
            } else if effect.support_len() != 0
                && let Err(error) = program.deliver_output(node_id, effect, scratch)
            {
                scratch.reset();
                return Err(error);
            }
        }

        while let Some((node_id, inbox)) = scratch.pop_next() {
            let state = self
                .arena
                .get(node_id)
                .map(Arc::as_ref)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let planned = match Self::plan_execgraph_node(state, inbox, context, registry) {
                Ok(planned) => planned,
                Err(error) => {
                    scratch.reset();
                    return Err(error);
                }
            };
            if let Some(patch) = planned.patch {
                patches.push((node_id, patch));
            }
            if node_id == program.root() {
                root_effect = planned.effect;
            } else if planned.effect.support_len() != 0
                && let Err(error) = program.deliver_output(node_id, planned.effect, scratch)
            {
                scratch.reset();
                return Err(error);
            }
        }
        scratch.finish_success();
        patches.sort_unstable_by_key(|(node_id, _)| *node_id);
        if patches.windows(2).any(|pair| pair[0].0 == pair[1].0) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        Ok(GraphPatchSet {
            nodes: patches,
            root_effect,
        })
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    fn plan_execgraph_node(
        state: &FlatMaintainedRelPlanNode,
        mut inbox: NodeInbox<MaintainedDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PlannedGraphNodeTransition, RelQueryError> {
        let empty = MaintainedDelta::default;
        match &state.kind {
            FlatMaintainedRelPlanNodeKind::Scan { .. }
            | FlatMaintainedRelPlanNodeKind::PersistentFactor { .. }
            | FlatMaintainedRelPlanNodeKind::FactorProjection { .. } => {
                Err(RelQueryError::InconsistentIncrementalDelta)
            }
            FlatMaintainedRelPlanNodeKind::Filter {
                input: _,
                column,
                value,
                equivalence,
            } => Ok(PlannedGraphNodeTransition {
                patch: None,
                effect: filter_delta_view(
                    &inbox.take_unary().unwrap_or_else(empty),
                    &state.result_type,
                    *column,
                    value,
                    *equivalence,
                    context,
                    registry,
                )?,
            }),
            FlatMaintainedRelPlanNodeKind::FilterOrder {
                input: _,
                column,
                value,
                ordering,
                comparison,
            } => {
                let input = inbox.take_unary().unwrap_or_else(empty);
                Self::plan_execgraph_filter_order(
                    state,
                    &input,
                    OrderFilterSpec {
                        column: *column,
                        value,
                        ordering: *ordering,
                        comparison: *comparison,
                    },
                    context,
                    registry,
                )
            }
            FlatMaintainedRelPlanNodeKind::FilterColumns {
                input: _,
                left_column,
                right_column,
                equivalence,
            } => Ok(PlannedGraphNodeTransition {
                patch: None,
                effect: filter_columns_delta_view(
                    &inbox.take_unary().unwrap_or_else(empty),
                    &state.result_type,
                    *left_column,
                    *right_column,
                    *equivalence,
                    context,
                    registry,
                )?,
            }),
            FlatMaintainedRelPlanNodeKind::ProjectBag { columns, .. } => {
                Ok(PlannedGraphNodeTransition {
                    patch: None,
                    effect: project_bag_delta_view(
                        &inbox.take_unary().unwrap_or_else(empty),
                        columns,
                        &state.result_type,
                        context,
                        registry,
                    )?,
                })
            }
            FlatMaintainedRelPlanNodeKind::ProjectSet {
                columns, supports, ..
            } => Self::plan_execgraph_project_set(
                supports,
                columns,
                &inbox.take_unary().unwrap_or_else(empty),
                context,
                registry,
            ),
            FlatMaintainedRelPlanNodeKind::Distinct { supports, .. } => {
                let input = inbox.take_unary().unwrap_or_else(empty);
                let planned = supports.plan_delta_view(&input, context, registry)?;
                Ok(PlannedGraphNodeTransition {
                    patch: Some(GraphNodePatch::SetSupport(planned.patch)),
                    effect: planned.effect,
                })
            }
            FlatMaintainedRelPlanNodeKind::PromoteToBag { .. } => Ok(PlannedGraphNodeTransition {
                patch: None,
                effect: inbox.take_unary().unwrap_or_else(empty),
            }),
            FlatMaintainedRelPlanNodeKind::UnionBag { .. } => {
                let left = inbox.take_left().unwrap_or_else(empty);
                let right = inbox.take_right().unwrap_or_else(empty);
                Ok(PlannedGraphNodeTransition {
                    patch: None,
                    effect: combine_maintained_deltas(&left, &right),
                })
            }
            FlatMaintainedRelPlanNodeKind::UnionSet { supports, .. } => {
                let left = inbox.take_left().unwrap_or_else(empty);
                let right = inbox.take_right().unwrap_or_else(empty);
                let combined = combine_maintained_deltas(&left, &right);
                let planned = supports.plan_delta_view(&combined, context, registry)?;
                Ok(PlannedGraphNodeTransition {
                    patch: Some(GraphNodePatch::SetSupport(planned.patch)),
                    effect: planned.effect,
                })
            }
            FlatMaintainedRelPlanNodeKind::BlockerProjection { .. }
            | FlatMaintainedRelPlanNodeKind::Join { .. }
            | FlatMaintainedRelPlanNodeKind::Group { .. }
            | FlatMaintainedRelPlanNodeKind::TopK { .. } => {
                Self::plan_execgraph_stateful_node(state, inbox, context, registry)
            }
        }
    }

    fn plan_execgraph_filter_order(
        state: &FlatMaintainedRelPlanNode,
        input: &MaintainedDelta,
        spec: OrderFilterSpec<'_>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PlannedGraphNodeTransition, RelQueryError> {
        Ok(PlannedGraphNodeTransition {
            patch: None,
            effect: filter_order_delta_view(input, &state.result_type, spec, context, registry)?,
        })
    }

    fn plan_execgraph_project_set(
        supports: &MaterializedSetSupportState,
        columns: &[usize],
        input: &MaintainedDelta,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PlannedGraphNodeTransition, RelQueryError> {
        let projected = project_delta_view(input, columns)?;
        let planned = supports.plan_delta_view(&projected, context, registry)?;
        Ok(PlannedGraphNodeTransition {
            patch: Some(GraphNodePatch::SetSupport(planned.patch)),
            effect: planned.effect,
        })
    }

    fn plan_execgraph_stateful_node(
        state: &FlatMaintainedRelPlanNode,
        mut inbox: NodeInbox<MaintainedDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PlannedGraphNodeTransition, RelQueryError> {
        let empty = MaintainedDelta::default;
        match &state.kind {
            FlatMaintainedRelPlanNodeKind::BlockerProjection { state, .. } => {
                let left = inbox.take_left().unwrap_or_else(empty);
                let right = inbox.take_right().unwrap_or_else(empty);
                let planned = state.plan_exact_delta_views(&left, &right, context, registry)?;
                Ok(PlannedGraphNodeTransition {
                    patch: Some(GraphNodePatch::BlockerProjection(planned.patch)),
                    effect: planned.effect,
                })
            }
            FlatMaintainedRelPlanNodeKind::Join { state, .. } => {
                let left = inbox.take_left().unwrap_or_else(empty);
                let right = inbox.take_right().unwrap_or_else(empty);
                let planned = state.plan_exact_delta_views(&left, &right, context, registry)?;
                Ok(PlannedGraphNodeTransition {
                    patch: Some(GraphNodePatch::Join(planned.patch)),
                    effect: planned.effect,
                })
            }
            FlatMaintainedRelPlanNodeKind::Group { state, .. } => {
                let input = inbox.take_unary().unwrap_or_else(empty);
                let planned = state.plan_sealed_exact_delta_view(&input, context, registry)?;
                Ok(PlannedGraphNodeTransition {
                    patch: Some(GraphNodePatch::Group(planned.patch)),
                    effect: planned.effect,
                })
            }
            FlatMaintainedRelPlanNodeKind::TopK { state, .. } => {
                let input = inbox.take_unary().unwrap_or_else(empty);
                let planned = state.plan_exact_delta_view(&input, context, registry)?;
                Ok(PlannedGraphNodeTransition {
                    patch: Some(GraphNodePatch::TopK(planned.patch)),
                    effect: planned.effect,
                })
            }
            _ => Err(RelQueryError::InconsistentIncrementalDelta),
        }
    }

    fn commit_graph_patch_set(&mut self, patch_set: GraphPatchSet) {
        debug_assert!(patch_set.nodes.len() <= self.arena.len());
        for (node_id, patch) in patch_set.nodes {
            let node = Arc::make_mut(
                self.arena
                    .get_mut(node_id)
                    .expect("execgraph patch NodeId must exist in flat arena"),
            );
            Self::commit_flat_node_patch(node, patch);
        }
    }

    fn commit_flat_node_patch(node: &mut FlatMaintainedRelPlanNode, patch: GraphNodePatch) {
        match (&mut node.kind, patch) {
            (
                FlatMaintainedRelPlanNodeKind::PersistentFactor { state },
                GraphNodePatch::PersistentFactor(patch),
            ) => state.commit_patch(patch),
            (
                FlatMaintainedRelPlanNodeKind::Scan {
                    value,
                    handles,
                    base_witness,
                    canonical_lookup,
                    ..
                },
                GraphNodePatch::Scan(patch),
            ) => match patch {
                MaintainedScanCommitPatch::Semantic(plan) => {
                    commit_relation_mutation(value, canonical_lookup, plan);
                    *base_witness = None;
                }
                MaintainedScanCommitPatch::StorageResolved(plan) => {
                    Self::commit_storage_resolved_scan_patch(
                        value,
                        handles,
                        base_witness,
                        canonical_lookup,
                        plan,
                    );
                }
            },
            (
                FlatMaintainedRelPlanNodeKind::ProjectSet { supports, .. }
                | FlatMaintainedRelPlanNodeKind::Distinct { supports, .. }
                | FlatMaintainedRelPlanNodeKind::UnionSet { supports, .. },
                GraphNodePatch::SetSupport(patch),
            ) => supports.commit_support_patch(patch),
            (
                FlatMaintainedRelPlanNodeKind::BlockerProjection { state, .. },
                GraphNodePatch::BlockerProjection(patch),
            ) => state.commit_patch(patch),
            (FlatMaintainedRelPlanNodeKind::Join { state, .. }, GraphNodePatch::Join(patch)) => {
                state.commit_join_patch(patch);
            }
            (FlatMaintainedRelPlanNodeKind::Group { state, .. }, GraphNodePatch::Group(patch)) => {
                state.commit_sealed_patch(patch);
            }
            (FlatMaintainedRelPlanNodeKind::TopK { state, .. }, GraphNodePatch::TopK(patch)) => {
                state.commit_topk_patch(patch);
            }
            _ => unreachable!("execgraph patch/flat-arena node mismatch"),
        }
    }

    #[cfg(debug_assertions)]
    fn recursive_oracle_from_frames(
        &self,
        mut validated_frames: ValidatedLeafTransitionFrames,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(Self, RelationDelta), RelQueryError> {
        let mut candidate = self.clone();
        let mut plan = RelationDeltaPlanContext {
            validated_frames: &mut validated_frames,
            next_edge_ordinal: 0,
            context,
            registry,
        };
        let planned = candidate.plan_relation_deltas_inner(&mut plan)?;
        if !validated_frames.is_empty() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let output =
            materialize_exact_delta_view_uncounted(&planned.effect, candidate.result_type.clone())?;
        candidate.commit_relation_plan(planned.patch);
        Ok((candidate, output))
    }

    #[cfg(debug_assertions)]
    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    fn plan_relation_deltas_inner(
        &self,
        plan: &mut RelationDeltaPlanContext<'_>,
    ) -> Result<PlannedMaintainedRelPlanTransition, RelQueryError> {
        match self
            .node
            .as_deref()
            .expect("debug recursive oracle tree must exist")
        {
            MaintainedRelPlanNode::Scan { relation, .. } => {
                plan.plan_scan(*relation, &self.result_type)
            }
            MaintainedRelPlanNode::Filter {
                input,
                column,
                value,
                equivalence,
            } => Self::plan_filter_transition(input, *column, value, *equivalence, plan),
            MaintainedRelPlanNode::FilterOrder {
                input,
                column,
                value,
                ordering,
                comparison,
            } => Self::plan_filter_order_transition(
                input,
                *column,
                value,
                *ordering,
                *comparison,
                plan,
            ),
            MaintainedRelPlanNode::FilterColumns {
                input,
                left_column,
                right_column,
                equivalence,
            } => Self::plan_filter_columns_transition(
                input,
                *left_column,
                *right_column,
                *equivalence,
                plan,
            ),
            MaintainedRelPlanNode::ProjectBag { input, columns } => {
                let child = input.plan_relation_deltas_inner(plan)?;
                let effect = project_bag_delta_view(
                    &child.effect,
                    columns,
                    &self.result_type,
                    plan.context,
                    plan.registry,
                )?;
                Ok(PlannedMaintainedRelPlanTransition {
                    patch: MaintainedRelPlanPatch::Unary(Box::new(child.patch)),
                    effect,
                })
            }
            MaintainedRelPlanNode::ProjectSet {
                input,
                columns,
                supports,
            } => Self::plan_project_set_transition(input, columns, supports, plan),
            MaintainedRelPlanNode::Distinct { input, supports } => {
                Self::plan_distinct_transition(input, supports, plan)
            }
            MaintainedRelPlanNode::PromoteToBag { input } => {
                let child = input.plan_relation_deltas_inner(plan)?;
                Ok(PlannedMaintainedRelPlanTransition {
                    patch: MaintainedRelPlanPatch::Unary(Box::new(child.patch)),
                    effect: child.effect,
                })
            }
            MaintainedRelPlanNode::UnionBag { left, right } => {
                let left = left.plan_relation_deltas_inner(plan)?;
                let right = right.plan_relation_deltas_inner(plan)?;
                Ok(PlannedMaintainedRelPlanTransition {
                    patch: MaintainedRelPlanPatch::Binary {
                        left: Box::new(left.patch),
                        right: Box::new(right.patch),
                    },
                    effect: combine_maintained_deltas(&left.effect, &right.effect),
                })
            }
            MaintainedRelPlanNode::UnionSet {
                left,
                right,
                supports,
            } => {
                let left = left.plan_relation_deltas_inner(plan)?;
                let right = right.plan_relation_deltas_inner(plan)?;
                let combined = combine_maintained_deltas(&left.effect, &right.effect);
                let planned = supports.plan_delta_view(&combined, plan.context, plan.registry)?;
                Ok(PlannedMaintainedRelPlanTransition {
                    patch: MaintainedRelPlanPatch::SetBinary {
                        left: Box::new(left.patch),
                        right: Box::new(right.patch),
                        patch: planned.patch,
                    },
                    effect: planned.effect,
                })
            }
            MaintainedRelPlanNode::BlockerProjection { left, right, state } => {
                Self::plan_blocker_transition(left, right, state, plan)
            }
            MaintainedRelPlanNode::Join { left, right, state } => {
                Self::plan_join_transition(left, right, state, plan)
            }
            MaintainedRelPlanNode::Group { input, state } => {
                Self::plan_group_transition(input, state, plan)
            }
            MaintainedRelPlanNode::TopK { input, state } => {
                Self::plan_top_k_transition(input, state, plan)
            }
        }
    }

    #[cfg(debug_assertions)]
    fn plan_filter_transition(
        input: &MaterializedRelPlanState,
        column: usize,
        value: &Value,
        equivalence: kernel_types::SemanticId,
        plan: &mut RelationDeltaPlanContext<'_>,
    ) -> Result<PlannedMaintainedRelPlanTransition, RelQueryError> {
        let child = input.plan_relation_deltas_inner(plan)?;
        let effect = filter_delta_view(
            &child.effect,
            &input.result_type,
            column,
            value,
            equivalence,
            plan.context,
            plan.registry,
        )?;
        Ok(PlannedMaintainedRelPlanTransition {
            patch: MaintainedRelPlanPatch::Unary(Box::new(child.patch)),
            effect,
        })
    }

    #[cfg(debug_assertions)]
    fn plan_filter_order_transition(
        input: &MaterializedRelPlanState,
        column: usize,
        value: &Value,
        ordering: kernel_types::SemanticId,
        comparison: crate::OrderComparison,
        plan: &mut RelationDeltaPlanContext<'_>,
    ) -> Result<PlannedMaintainedRelPlanTransition, RelQueryError> {
        let child = input.plan_relation_deltas_inner(plan)?;
        let effect = filter_order_delta_view(
            &child.effect,
            &input.result_type,
            OrderFilterSpec {
                column,
                value,
                ordering,
                comparison,
            },
            plan.context,
            plan.registry,
        )?;
        Ok(PlannedMaintainedRelPlanTransition {
            patch: MaintainedRelPlanPatch::Unary(Box::new(child.patch)),
            effect,
        })
    }

    #[cfg(debug_assertions)]
    fn plan_filter_columns_transition(
        input: &MaterializedRelPlanState,
        left_column: usize,
        right_column: usize,
        equivalence: kernel_types::SemanticId,
        plan: &mut RelationDeltaPlanContext<'_>,
    ) -> Result<PlannedMaintainedRelPlanTransition, RelQueryError> {
        let child = input.plan_relation_deltas_inner(plan)?;
        let effect = filter_columns_delta_view(
            &child.effect,
            &input.result_type,
            left_column,
            right_column,
            equivalence,
            plan.context,
            plan.registry,
        )?;
        Ok(PlannedMaintainedRelPlanTransition {
            patch: MaintainedRelPlanPatch::Unary(Box::new(child.patch)),
            effect,
        })
    }

    #[cfg(debug_assertions)]
    fn plan_project_set_transition(
        input: &MaterializedRelPlanState,
        columns: &[usize],
        supports: &MaterializedSetSupportState,
        plan: &mut RelationDeltaPlanContext<'_>,
    ) -> Result<PlannedMaintainedRelPlanTransition, RelQueryError> {
        let child = input.plan_relation_deltas_inner(plan)?;
        let projected = project_delta_view(&child.effect, columns)?;
        let planned = supports.plan_delta_view(&projected, plan.context, plan.registry)?;
        Ok(PlannedMaintainedRelPlanTransition {
            patch: MaintainedRelPlanPatch::SetUnary {
                input: Box::new(child.patch),
                patch: planned.patch,
            },
            effect: planned.effect,
        })
    }

    #[cfg(debug_assertions)]
    fn plan_distinct_transition(
        input: &MaterializedRelPlanState,
        supports: &MaterializedSetSupportState,
        plan: &mut RelationDeltaPlanContext<'_>,
    ) -> Result<PlannedMaintainedRelPlanTransition, RelQueryError> {
        let child = input.plan_relation_deltas_inner(plan)?;
        let planned = supports.plan_delta_view(&child.effect, plan.context, plan.registry)?;
        Ok(PlannedMaintainedRelPlanTransition {
            patch: MaintainedRelPlanPatch::SetUnary {
                input: Box::new(child.patch),
                patch: planned.patch,
            },
            effect: planned.effect,
        })
    }

    #[cfg(debug_assertions)]
    fn plan_blocker_transition(
        left: &MaterializedRelPlanState,
        right: &MaterializedRelPlanState,
        state: &PersistentFactorBlockerProjection,
        plan: &mut RelationDeltaPlanContext<'_>,
    ) -> Result<PlannedMaintainedRelPlanTransition, RelQueryError> {
        let left = left.plan_relation_deltas_inner(plan)?;
        let right = right.plan_relation_deltas_inner(plan)?;
        let planned = state.plan_exact_delta_views(
            &left.effect,
            &right.effect,
            plan.context,
            plan.registry,
        )?;
        Ok(PlannedMaintainedRelPlanTransition {
            patch: MaintainedRelPlanPatch::BlockerProjection {
                left: Box::new(left.patch),
                right: Box::new(right.patch),
                patch: planned.patch,
            },
            effect: planned.effect,
        })
    }

    #[cfg(debug_assertions)]
    fn plan_join_transition(
        left: &MaterializedRelPlanState,
        right: &MaterializedRelPlanState,
        state: &MaterializedJoinDeltaState,
        plan: &mut RelationDeltaPlanContext<'_>,
    ) -> Result<PlannedMaintainedRelPlanTransition, RelQueryError> {
        let left = left.plan_relation_deltas_inner(plan)?;
        let right = right.plan_relation_deltas_inner(plan)?;
        let planned = state.plan_exact_delta_views(
            &left.effect,
            &right.effect,
            plan.context,
            plan.registry,
        )?;
        Ok(PlannedMaintainedRelPlanTransition {
            patch: MaintainedRelPlanPatch::Join {
                left: Box::new(left.patch),
                right: Box::new(right.patch),
                patch: planned.patch,
            },
            effect: planned.effect,
        })
    }

    #[cfg(debug_assertions)]
    fn plan_group_transition(
        input: &MaterializedRelPlanState,
        state: &MaterializedGroupDeltaState,
        plan: &mut RelationDeltaPlanContext<'_>,
    ) -> Result<PlannedMaintainedRelPlanTransition, RelQueryError> {
        let child = input.plan_relation_deltas_inner(plan)?;
        let planned =
            state.plan_sealed_exact_delta_view(&child.effect, plan.context, plan.registry)?;
        Ok(PlannedMaintainedRelPlanTransition {
            patch: MaintainedRelPlanPatch::Group {
                input: Box::new(child.patch),
                patch: planned.patch,
            },
            effect: planned.effect,
        })
    }

    #[cfg(debug_assertions)]
    fn plan_top_k_transition(
        input: &MaterializedRelPlanState,
        state: &MaterializedTopKDeltaState,
        plan: &mut RelationDeltaPlanContext<'_>,
    ) -> Result<PlannedMaintainedRelPlanTransition, RelQueryError> {
        let child = input.plan_relation_deltas_inner(plan)?;
        let planned = state.plan_exact_delta_view(&child.effect, plan.context, plan.registry)?;
        Ok(PlannedMaintainedRelPlanTransition {
            patch: MaintainedRelPlanPatch::TopK {
                input: Box::new(child.patch),
                patch: planned.patch,
            },
            effect: planned.effect,
        })
    }

    #[cfg(debug_assertions)]
    fn commit_debug_scan_patch(
        value: &mut PersistentVec<Row>,
        handles: &mut Option<MaintainedLeafHandles>,
        base_witness: &mut Option<crate::RelationBaseWitness>,
        canonical_lookup: &mut CanonicalRowPositionIndex,
        patch: MaintainedScanCommitPatch,
    ) {
        match patch {
            MaintainedScanCommitPatch::Semantic(plan) => {
                commit_relation_mutation(value, canonical_lookup, plan);
                *base_witness = None;
            }
            MaintainedScanCommitPatch::StorageResolved(plan) => {
                Self::commit_storage_resolved_scan_patch(
                    value,
                    handles,
                    base_witness,
                    canonical_lookup,
                    plan,
                );
            }
        }
    }

    #[cfg(debug_assertions)]
    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    fn commit_relation_plan(&mut self, patch: MaintainedRelPlanPatch) {
        match (
            Arc::make_mut(
                self.node
                    .as_mut()
                    .expect("debug recursive oracle tree must exist"),
            ),
            patch,
        ) {
            (
                MaintainedRelPlanNode::Scan {
                    value,
                    handles,
                    base_witness,
                    canonical_lookup,
                    ..
                },
                MaintainedRelPlanPatch::Scan(Some(plan)),
            ) => {
                Self::commit_debug_scan_patch(value, handles, base_witness, canonical_lookup, plan);
            }
            (MaintainedRelPlanNode::Scan { .. }, MaintainedRelPlanPatch::Scan(None)) => {}
            (
                MaintainedRelPlanNode::Filter { input, .. }
                | MaintainedRelPlanNode::FilterOrder { input, .. }
                | MaintainedRelPlanNode::FilterColumns { input, .. }
                | MaintainedRelPlanNode::ProjectBag { input, .. }
                | MaintainedRelPlanNode::PromoteToBag { input },
                MaintainedRelPlanPatch::Unary(child),
            ) => input.commit_relation_plan(*child),
            (
                MaintainedRelPlanNode::ProjectSet {
                    input, supports, ..
                }
                | MaintainedRelPlanNode::Distinct { input, supports },
                MaintainedRelPlanPatch::SetUnary {
                    input: child,
                    patch,
                },
            ) => {
                supports.commit_support_patch(patch);
                input.commit_relation_plan(*child);
            }
            (
                MaintainedRelPlanNode::UnionBag { left, right },
                MaintainedRelPlanPatch::Binary {
                    left: left_patch,
                    right: right_patch,
                },
            ) => {
                left.commit_relation_plan(*left_patch);
                right.commit_relation_plan(*right_patch);
            }
            (
                MaintainedRelPlanNode::UnionSet {
                    left,
                    right,
                    supports,
                },
                MaintainedRelPlanPatch::SetBinary {
                    left: left_patch,
                    right: right_patch,
                    patch,
                },
            ) => {
                supports.commit_support_patch(patch);
                left.commit_relation_plan(*left_patch);
                right.commit_relation_plan(*right_patch);
            }
            (
                MaintainedRelPlanNode::BlockerProjection { left, right, state },
                MaintainedRelPlanPatch::BlockerProjection {
                    left: left_patch,
                    right: right_patch,
                    patch,
                },
            ) => {
                state.commit_patch(patch);
                left.commit_relation_plan(*left_patch);
                right.commit_relation_plan(*right_patch);
            }
            (
                MaintainedRelPlanNode::Join { left, right, state },
                MaintainedRelPlanPatch::Join {
                    left: left_patch,
                    right: right_patch,
                    patch,
                },
            ) => {
                state.commit_join_patch(patch);
                left.commit_relation_plan(*left_patch);
                right.commit_relation_plan(*right_patch);
            }
            (
                MaintainedRelPlanNode::Group { input, state },
                MaintainedRelPlanPatch::Group {
                    input: child,
                    patch,
                },
            ) => {
                state.commit_sealed_patch(patch);
                input.commit_relation_plan(*child);
            }
            (
                MaintainedRelPlanNode::TopK { input, state },
                MaintainedRelPlanPatch::TopK {
                    input: child,
                    patch,
                },
            ) => {
                state.commit_topk_patch(patch);
                input.commit_relation_plan(*child);
            }
            _ => unreachable!("maintained plan patch/node mismatch"),
        }
    }
}

type ValidatedLeafTransitionFrames = BTreeMap<
    CompiledDeltaEdgeIdentity,
    ValidatedTransitionFrame<MaintainedScanCommitPatch, RelationDelta>,
>;

#[cfg(debug_assertions)]
struct RelationDeltaPlanContext<'a> {
    validated_frames: &'a mut ValidatedLeafTransitionFrames,
    next_edge_ordinal: u32,
    context: &'a kernel_schema::SemanticContext,
    registry: &'a kernel_semantics::SemanticRegistry,
}

#[cfg(debug_assertions)]
impl RelationDeltaPlanContext<'_> {
    fn next_edge(
        &mut self,
        relation: kernel_types::SemanticId,
    ) -> Result<CompiledDeltaEdgeIdentity, RelQueryError> {
        let edge = CompiledDeltaEdgeIdentity::new(self.next_edge_ordinal, relation);
        self.next_edge_ordinal = self
            .next_edge_ordinal
            .checked_add(1)
            .ok_or(RelQueryError::TransitionEpochExhausted)?;
        Ok(edge)
    }

    fn plan_scan(
        &mut self,
        relation: kernel_types::SemanticId,
        result_type: &RelType,
    ) -> Result<PlannedMaintainedRelPlanTransition, RelQueryError> {
        let edge = self.next_edge(relation)?;
        let Some(frame) = self.validated_frames.remove(&edge) else {
            return Ok(PlannedMaintainedRelPlanTransition {
                patch: MaintainedRelPlanPatch::Scan(None),
                effect: MaintainedDelta::default(),
            });
        };
        if frame.edge() != edge {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let (patch, delta) = frame.into_parts();
        if delta.result_type != *result_type {
            return Err(RelQueryError::TypeMismatch);
        }
        Ok(PlannedMaintainedRelPlanTransition {
            patch: MaintainedRelPlanPatch::Scan(Some(patch)),
            effect: maintained_delta_from_relation_delta(delta),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rel_model::AggregateSpec;
    use crate::{relation_deltas_semantically_equivalent, relation_values_semantically_equivalent};
    use kernel_model::FiniteModel;
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
        TypeExpr,
    };
    use kernel_semantics::{EquivalenceModule, OrderingModule, SemanticRegistry};
    use kernel_types::{RevisionId, SchemaRevisionId, SemanticEnvId, SemanticId};

    fn setup() -> (
        SemanticContext,
        SemanticRegistry,
        SemanticId,
        SemanticId,
        SemanticId,
    ) {
        let text_eq = SemanticId::new(100);
        let i64_eq = SemanticId::new(101);
        let left = SemanticId::new(200);
        let right = SemanticId::new(201);
        let mut registry = SemanticRegistry::default();
        let text_digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let i64_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
        environment.pin_module(text_eq, text_digest);
        environment.pin_module(i64_eq, i64_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(1));
        for relation in [left, right] {
            schema
                .define_relation(RelationDef {
                    id: relation,
                    columns: vec![
                        TypeExpr::Scalar(ScalarType::Text),
                        TypeExpr::Scalar(ScalarType::I64),
                    ],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![text_eq, i64_eq],
                    },
                })
                .unwrap();
        }
        let context = SemanticContext {
            schema,
            environment,
        };
        (context, registry, text_eq, left, right)
    }

    fn forest_setup() -> (
        SemanticContext,
        SemanticRegistry,
        SemanticId,
        SemanticId,
        SemanticId,
        SemanticId,
        FiniteModel,
    ) {
        let eq = SemanticId::new(500);
        let order = SemanticId::new(501);
        let left = SemanticId::new(502);
        let right = SemanticId::new(503);
        let mut registry = SemanticRegistry::default();
        let eq_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let order_digest = registry.install_ordering(OrderingModule::I64Ascending);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(500));
        environment.pin_module(eq, eq_digest);
        environment.pin_module(order, order_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(500));
        for relation in [left, right] {
            schema
                .define_relation(RelationDef {
                    id: relation,
                    columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![eq],
                    },
                })
                .unwrap();
        }
        let context = SemanticContext {
            schema,
            environment,
        };
        let mut model = FiniteModel::default();
        model.relations.insert(
            left,
            vec![
                vec![Value::I64(1)],
                vec![Value::I64(2)],
                vec![Value::I64(3)],
            ],
        );
        model
            .relations
            .insert(right, vec![vec![Value::I64(2)], vec![Value::I64(4)]]);
        (context, registry, eq, order, left, right, model)
    }

    #[test]
    fn cont595_bag_value_neutrality_does_not_certify_historical_fifo_identity() {
        let (context, registry, _, _, left, right, model) = forest_setup();
        let roots = vec![RelExpr::Scan(left), RelExpr::Scan(right)];
        let mut forest = RelObservationForest::build(&roots, &model, &context, &registry).unwrap();
        forest.bind_revision(RevisionId::new(59_502)).unwrap();
        let neutral_as_multiset = BTreeMap::from([(
            left,
            RelationDelta {
                inserted: vec![vec![Value::I64(1)], vec![Value::I64(2)]],
                removed: vec![vec![Value::I64(2)], vec![Value::I64(1)]],
                result_type: RelExpr::Scan(left).typecheck(&context, &registry).unwrap(),
            },
        )]);
        let invalid_shortcut = forest
            .rewind_certified_unaffected_epoch594(RevisionId::new(59_501), &context)
            .unwrap();
        let exact = forest
            .rewind_certified_source_epoch(
                RevisionId::new(59_501),
                &neutral_as_multiset,
                &context,
                &registry,
            )
            .unwrap();
        assert_eq!(invalid_shortcut.revision(), exact.revision());
        assert_eq!(invalid_shortcut.transition_epoch, exact.transition_epoch);
        assert_ne!(
            invalid_shortcut
                .root_output_value(0, &context, &registry)
                .unwrap(),
            exact.root_output_value(0, &context, &registry).unwrap(),
            "Bag rows can have identical multiplicities but different FIFO observations",
        );
        assert_eq!(
            invalid_shortcut
                .root_output_value(1, &context, &registry)
                .unwrap(),
            exact.root_output_value(1, &context, &registry).unwrap(),
        );
    }

    #[test]
    fn cont596_forward_unaffected_epoch_matches_empty_delta_and_keeps_root_anchor() {
        let (context, registry, _, _, left, right, model) = forest_setup();
        let mut forest =
            RelObservationForest::build(&[RelExpr::Scan(left)], &model, &context, &registry)
                .unwrap();
        let first = RevisionId::new(59_600);
        let second = RevisionId::new(59_601);
        forest.bind_revision(first).unwrap();
        let fast = forest
            .advance_certified_unaffected_epoch596(second, &context)
            .unwrap();
        let exact = forest
            .candidate_from_relation_deltas_for_revision(
                second,
                &BTreeMap::new(),
                &context,
                &registry,
            )
            .unwrap()
            .0;
        assert_eq!(fast.revision(), exact.revision());
        assert_eq!(fast.transition_epoch, exact.transition_epoch);
        assert_eq!(fast.root_revision(0), exact.root_revision(0));
        assert_eq!(fast.root_revision(0), Some(first));
        assert_eq!(
            fast.root_output_value(0, &context, &registry).unwrap(),
            exact.root_output_value(0, &context, &registry).unwrap()
        );
        assert!(
            forest
                .advance_certified_unaffected_epoch596(first, &context)
                .is_err()
        );
        assert!(
            forest
                .advance_certified_unaffected_epoch596(RevisionId::new(59_599), &context,)
                .is_err()
        );
        let mut foreign = context.clone();
        foreign
            .schema
            .define_relation(RelationDef {
                id: SemanticId::new(59_605),
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![SemanticId::new(101)],
                },
            })
            .unwrap();
        assert!(
            forest
                .advance_certified_unaffected_epoch596(second, &foreign)
                .is_err()
        );
        let unrelated = BTreeMap::from([(
            right,
            RelationDelta {
                inserted: vec![vec![Value::I64(8)]],
                removed: Vec::new(),
                result_type: RelExpr::Scan(right).typecheck(&context, &registry).unwrap(),
            },
        )]);
        assert!(matches!(forest.candidate_from_relation_deltas_for_revision(
            second, &unrelated, &context, &registry,
        ), Err(RelQueryError::UnknownRelation(id)) if id == right));
    }

    #[test]
    fn cont594_unaffected_causal_epoch_matches_generic_rewind_without_planning() {
        let (context, registry, eq, _, left, right, model) = forest_setup();
        let roots = vec![
            RelExpr::Scan(left),
            RelExpr::Distinct {
                input: Box::new(RelExpr::Scan(right)),
                column_equivalences: vec![eq],
            },
        ];
        let mut original =
            RelObservationForest::build(&roots, &model, &context, &registry).unwrap();
        original.bind_revision(RevisionId::new(59_402)).unwrap();
        let previous = RevisionId::new(59_401);
        let fast = original
            .rewind_certified_unaffected_epoch594(previous, &context)
            .unwrap();
        let generic = original
            .rewind_certified_source_epoch(previous, &BTreeMap::new(), &context, &registry)
            .unwrap();
        assert_eq!(fast.revision(), generic.revision());
        assert_eq!(fast.transition_epoch, generic.transition_epoch);
        for root in 0..roots.len() {
            assert_eq!(fast.root_revision(root), generic.root_revision(root));
            assert_eq!(
                fast.root_output_value(root, &context, &registry).unwrap(),
                generic
                    .root_output_value(root, &context, &registry)
                    .unwrap()
            );
        }
        assert!(
            original
                .rewind_certified_unaffected_epoch594(RevisionId::new(59_402), &context)
                .is_err()
        );
        assert!(
            original
                .rewind_certified_unaffected_epoch594(RevisionId::new(59_403), &context)
                .is_err()
        );
        let mut foreign = context.clone();
        foreign
            .schema
            .define_relation(RelationDef {
                id: SemanticId::new(59_404),
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![eq],
                },
            })
            .unwrap();
        assert!(
            original
                .rewind_certified_unaffected_epoch594(previous, &foreign)
                .is_err()
        );
        let older = fast
            .rewind_certified_unaffected_epoch594(RevisionId::new(59_400), &context)
            .unwrap();
        assert_eq!(older.revision(), Some(RevisionId::new(59_400)));

        let mut left_only =
            RelObservationForest::build(&[RelExpr::Scan(left)], &model, &context, &registry)
                .unwrap();
        left_only.bind_revision(RevisionId::new(59_402)).unwrap();
        let unrelated = BTreeMap::from([(
            right,
            RelationDelta {
                inserted: vec![vec![Value::I64(4)]],
                removed: vec![vec![Value::I64(9)]],
                result_type: RelExpr::Scan(right).typecheck(&context, &registry).unwrap(),
            },
        )]);
        assert!(matches!(
            left_only.rewind_certified_source_epoch(previous, &unrelated, &context, &registry),
            Err(RelQueryError::UnknownRelation(id)) if id == right
        ));
        let sparse = left_only
            .rewind_certified_unaffected_epoch594(previous, &context)
            .unwrap();
        assert_eq!(
            left_only.root_output_value(0, &context, &registry).unwrap(),
            sparse.root_output_value(0, &context, &registry).unwrap(),
        );
        assert_eq!(sparse.root_revision(0), Some(previous));
    }

    #[test]
    fn cont353_forest_owner_selection_observes_only_borrowed_root_rows() {
        struct Source {
            values: BTreeMap<SemanticId, Vec<Row>>,
            denied: Option<SemanticId>,
        }
        impl RelationReadSource for Source {
            fn visit_rows(
                &self,
                relation: SemanticId,
                visitor: &mut dyn FnMut(&[Value]) -> Result<(), RelQueryError>,
            ) -> Result<(), RelQueryError> {
                if self.denied == Some(relation) {
                    return Err(RelQueryError::InvalidRevisionTransition);
                }
                for row in self.values.get(&relation).into_iter().flatten() {
                    visitor(row)?;
                }
                Ok(())
            }
            fn row_count(&self, relation: SemanticId) -> Result<usize, RelQueryError> {
                if self.denied == Some(relation) {
                    return Err(RelQueryError::InvalidRevisionTransition);
                }
                Ok(self.values.get(&relation).map_or(0, Vec::len))
            }
        }
        let (context, registry, eq, _, left, right, old) = forest_setup();
        let query = RelExpr::Group {
            input: Box::new(RelExpr::JoinEq {
                left: Box::new(RelExpr::Scan(left)),
                right: Box::new(RelExpr::Scan(right)),
                left_column: 0,
                right_column: 0,
                equivalence: eq,
            }),
            group_columns: vec![],
            group_equivalences: vec![],
            aggregate: AggregateSpec::Count {
                result_equivalence: eq,
            },
        };
        let source = Source {
            values: BTreeMap::from([
                (left, vec![vec![Value::I64(2)]; 3]),
                (right, vec![vec![Value::I64(2)]]),
            ]),
            denied: None,
        };
        let (forest, _) = RelObservationForest::build_with_stats_source(
            &[query.clone()],
            &source,
            &context,
            &registry,
        )
        .unwrap();
        let actual = forest.root_output_value(0, &context, &registry).unwrap();
        let expected = query.evaluate(&source, &context, &registry).unwrap();
        assert_eq!(actual, expected);
        let from_stale_model = query.evaluate(&old, &context, &registry).unwrap();
        assert_ne!(actual, from_stale_model);
        let rejected = Source {
            denied: Some(left),
            ..source
        };
        assert!(matches!(
            RelObservationForest::build_with_stats_source(&[query], &rejected, &context, &registry),
            Err(RelQueryError::InvalidRevisionTransition)
        ));
    }

    #[test]
    fn cont351_maintained_bootstrap_uses_only_admitted_borrowed_rows() {
        struct BorrowedRows {
            relations: BTreeMap<SemanticId, Vec<Row>>,
            fail_relation: Option<SemanticId>,
        }

        impl RelationReadSource for BorrowedRows {
            fn visit_rows(
                &self,
                relation: SemanticId,
                visitor: &mut dyn FnMut(&[Value]) -> Result<(), RelQueryError>,
            ) -> Result<(), RelQueryError> {
                if self.fail_relation == Some(relation) {
                    return Err(RelQueryError::InvalidRevisionTransition);
                }
                for row in self.relations.get(&relation).into_iter().flatten() {
                    visitor(row)?;
                }
                Ok(())
            }

            fn row_count(&self, relation: SemanticId) -> Result<usize, RelQueryError> {
                Ok(self.relations.get(&relation).map_or(0, Vec::len))
            }
        }

        let (context, registry, eq, _, left, right, mut model) = forest_setup();
        model.relations.insert(
            left,
            vec![
                vec![Value::I64(2)],
                vec![Value::I64(2)],
                vec![Value::I64(3)],
            ],
        );
        let binding = kernel_semantics::SchemaAuthority::certify(&context, &registry).unwrap();
        let query = RelExpr::Group {
            input: Box::new(RelExpr::JoinEq {
                left: Box::new(RelExpr::Scan(left)),
                right: Box::new(RelExpr::Scan(right)),
                left_column: 0,
                right_column: 0,
                equivalence: eq,
            }),
            group_columns: vec![0],
            group_equivalences: vec![eq],
            aggregate: AggregateSpec::Count {
                result_equivalence: eq,
            },
        };
        let oracle = MaterializedRelPlanState::build_with_schema_binding(
            &query, &model, &binding, &registry,
        )
        .unwrap();
        let source = BorrowedRows {
            relations: [left, right]
                .into_iter()
                .map(|id| (id, model.relations.materialize_owned(&id).unwrap()))
                .collect(),
            fail_relation: None,
        };
        let admitted =
            MaterializedRelPlanState::build_with_source_and_scan_seeds_and_schema_binding(
                &query,
                &source,
                &binding,
                &registry,
                &BTreeMap::new(),
            )
            .unwrap();
        assert_eq!(
            admitted.output_value(&context, &registry).unwrap(),
            oracle.output_value(&context, &registry).unwrap()
        );
        let forbidden = BorrowedRows {
            fail_relation: Some(right),
            ..source
        };
        assert!(matches!(
            MaterializedRelPlanState::build_with_source_and_scan_seeds_and_schema_binding(
                &query,
                &forbidden,
                &binding,
                &registry,
                &BTreeMap::new(),
            ),
            Err(RelQueryError::InvalidRevisionTransition)
        ));
    }

    #[test]
    fn nested_join_group_topk_share_single_source_schema_authority() {
        let (context, registry, eq, order, left, right, model) = forest_setup();
        let binding = kernel_semantics::SchemaAuthority::certify(&context, &registry).unwrap();
        let query = RelExpr::TopKWithTies {
            input: Box::new(RelExpr::Group {
                input: Box::new(RelExpr::JoinEq {
                    left: Box::new(RelExpr::Scan(left)),
                    right: Box::new(RelExpr::Scan(right)),
                    left_column: 0,
                    right_column: 0,
                    equivalence: eq,
                }),
                group_columns: vec![0],
                group_equivalences: vec![eq],
                aggregate: AggregateSpec::Count {
                    result_equivalence: eq,
                },
            }),
            column: 1,
            ordering: order,
            direction: crate::OrderDirection::Ascending,
            k: 2,
        };
        let state = MaterializedRelPlanState::build_with_schema_binding(
            &query, &model, &binding, &registry,
        )
        .unwrap();
        assert!(state.schema_binding().same_authority(&binding));
        let mut nested = 0;
        for node in state.arena.iter() {
            let child = match &node.kind {
                FlatMaintainedRelPlanNodeKind::Join { state, .. } => Some(state.schema_binding()),
                FlatMaintainedRelPlanNodeKind::Group { state, .. } => Some(state.schema_binding()),
                FlatMaintainedRelPlanNodeKind::TopK { state, .. } => Some(state.schema_binding()),
                _ => None,
            };
            if let Some(child) = child {
                assert!(child.same_authority(&binding));
                nested += 1;
            }
        }
        assert_eq!(nested, 3);
        let retained = state.clone();
        assert!(retained.schema_binding().same_authority(&binding));
        let mut foreign = context.clone();
        foreign
            .schema
            .define_relation(RelationDef {
                id: SemanticId::new(94567),
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![eq],
                },
            })
            .unwrap();
        assert_eq!(foreign.revision(), context.revision());
        assert_eq!(
            retained.output_value(&foreign, &registry).unwrap_err(),
            RelQueryError::SemanticRevisionMismatch,
        );
    }

    #[test]
    fn forest_nested_operators_share_revision_schema_binding() {
        let (context, registry, eq, order, left, right, model) = forest_setup();
        let binding = kernel_semantics::SchemaAuthority::certify(&context, &registry).unwrap();
        let query = RelExpr::TopKWithTies {
            input: Box::new(RelExpr::Group {
                input: Box::new(RelExpr::JoinEq {
                    left: Box::new(RelExpr::Scan(left)),
                    right: Box::new(RelExpr::Scan(right)),
                    left_column: 0,
                    right_column: 0,
                    equivalence: eq,
                }),
                group_columns: vec![0],
                group_equivalences: vec![eq],
                aggregate: AggregateSpec::Count {
                    result_equivalence: eq,
                },
            }),
            column: 1,
            ordering: order,
            direction: crate::OrderDirection::Ascending,
            k: 2,
        };
        let mut intern = HashMap::new();
        let mut semantic_intern = HashMap::new();
        let mut semantic_identity_cache = HashMap::new();
        let mut cells = Vec::new();
        let mut outputs = Vec::new();
        let mut stats = RelObservationForestBuildStats::default();
        RelObservationForest::intern_subtree(
            &query,
            &model,
            &context,
            &registry,
            &binding,
            &mut intern,
            &mut semantic_intern,
            &mut semantic_identity_cache,
            false,
            &mut cells,
            &mut outputs,
            &mut stats,
        )
        .unwrap();
        let mut checked = 0;
        for cell in &cells {
            let child = match &cell.state.kind {
                FlatMaintainedRelPlanNodeKind::Join { state, .. } => Some(state.schema_binding()),
                FlatMaintainedRelPlanNodeKind::Group { state, .. } => Some(state.schema_binding()),
                FlatMaintainedRelPlanNodeKind::TopK { state, .. } => Some(state.schema_binding()),
                _ => None,
            };
            if let Some(child) = child {
                assert!(child.same_authority(&binding));
                checked += 1;
            }
        }
        assert_eq!(checked, 3);
        let retained = cells.clone();
        assert_eq!(retained.len(), cells.len());
        for cell in &retained {
            match &cell.state.kind {
                FlatMaintainedRelPlanNodeKind::Join { state, .. } => {
                    assert!(state.schema_binding().same_authority(&binding))
                }
                FlatMaintainedRelPlanNodeKind::Group { state, .. } => {
                    assert!(state.schema_binding().same_authority(&binding))
                }
                FlatMaintainedRelPlanNodeKind::TopK { state, .. } => {
                    assert!(state.schema_binding().same_authority(&binding))
                }
                _ => {}
            }
        }
    }

    #[test]
    fn cont710_source_authenticated_general_nonmonotone_graph_chronology() {
        let (context, registry, eq, order, left, right, mut source) = forest_setup();
        let roots = vec![
            RelExpr::Difference {
                left: Box::new(RelExpr::Scan(left)),
                right: Box::new(RelExpr::Scan(right)),
            },
            RelExpr::AntiJoin {
                left: Box::new(RelExpr::Scan(left)),
                right: Box::new(RelExpr::Scan(right)),
                left_column: 0,
                right_column: 0,
                equivalence: eq,
            },
            RelExpr::Distinct {
                input: Box::new(RelExpr::Scan(left)),
                column_equivalences: vec![eq],
            },
            RelExpr::TopKWithTies {
                input: Box::new(RelExpr::Scan(left)),
                column: 0,
                ordering: order,
                direction: crate::OrderDirection::Descending,
                k: 2,
            },
            RelExpr::Group {
                input: Box::new(RelExpr::JoinEq {
                    left: Box::new(RelExpr::Scan(left)),
                    right: Box::new(RelExpr::Scan(right)),
                    left_column: 0,
                    right_column: 0,
                    equivalence: eq,
                }),
                group_columns: vec![0],
                group_equivalences: vec![eq],
                aggregate: AggregateSpec::Count {
                    result_equivalence: eq,
                },
            },
        ];
        let image = |model: &FiniteModel, revision: RevisionId| {
            [left, right]
                .into_iter()
                .map(|relation| {
                    let ty = RelExpr::Scan(relation)
                        .typecheck(&context, &registry)
                        .unwrap();
                    let mut masses = BTreeMap::<crate::CanonicalRowKey, u64>::new();
                    for row in &model.relations[&relation] {
                        let key = crate::canonical_row_key(
                            row,
                            relation_column_equivalences(&ty),
                            &context,
                            &registry,
                        )
                        .unwrap();
                        *masses.entry(key).or_default() += 1;
                    }
                    crate::SourceGammaSupportImage662 {
                        revision,
                        relation,
                        schema_revision: context.revision().schema,
                        environment_revision: context.revision().environment,
                        support: crate::SourceGammaSupportKind662::Historical {
                            classes: {
                                let mut encoded = masses
                                    .into_iter()
                                    .map(|(key, mass)| {
                                        (
                                            kernel_semantics::encode_canonical_eq_key_tuple(
                                                key.as_ref(),
                                            ),
                                            mass,
                                        )
                                    })
                                    .collect::<Vec<_>>();
                                encoded.sort_by(|a, b| a.0.cmp(&b.0));
                                encoded
                            },
                        },
                    }
                })
                .collect::<Vec<_>>()
        };
        let initial = RevisionId::new(710_000);
        let first = image(&source, initial);
        let mut expected =
            RelObservationForest::build(&roots, &source, &context, &registry).unwrap();
        expected.bind_revision(initial).unwrap();
        let mut steps = Vec::new();
        for (i, changes) in [
            vec![(left, -100_i64, true), (right, 1, true)],
            vec![(left, 1, false), (right, 2, false)],
            vec![(left, 4, true), (right, 4, true)],
            vec![(left, 4, false), (right, 1, false)],
        ]
        .into_iter()
        .enumerate()
        {
            let mut deltas = BTreeMap::new();
            for (relation, value, inserted) in changes {
                let row = vec![Value::I64(value)];
                let rows = source.relations.get_mut(&relation).unwrap();
                if inserted {
                    rows.push(row.clone());
                } else {
                    rows.remove(rows.iter().position(|old| *old == row).unwrap());
                }
                deltas.insert(
                    relation,
                    RelationDelta {
                        inserted: if inserted { vec![row.clone()] } else { vec![] },
                        removed: if inserted { vec![] } else { vec![row] },
                        result_type: RelExpr::Scan(relation)
                            .typecheck(&context, &registry)
                            .unwrap(),
                    },
                );
            }
            let at = RevisionId::new(initial.raw() + i as u64 + 1);
            expected = expected
                .candidate_from_relation_deltas_for_revision(at, &deltas, &context, &registry)
                .unwrap()
                .0;
            steps.push((at, deltas, image(&source, at)));
        }
        let proof =
            SourceTypedGraphReplay710::replay(&roots, initial, &first, &steps, &context, &registry)
                .unwrap();
        assert_eq!(proof.verified_steps(), 4);
        assert_eq!(proof.forest(), &expected);
        assert_eq!(proof.plans().len(), roots.len());
        let mut tampered = steps.clone();
        if let crate::SourceGammaSupportKind662::Historical { classes } =
            &mut tampered[1].2[0].support
        {
            classes[0].1 += 1;
        }
        assert!(
            SourceTypedGraphReplay710::replay(
                &roots, initial, &first, &tampered, &context, &registry,
            )
            .is_err(),
            "an intermediate source rewrite must be rejected"
        );
        let mut missing = steps.clone();
        missing.remove(1);
        assert!(
            SourceTypedGraphReplay710::replay(
                &roots, initial, &first, &missing, &context, &registry,
            )
            .is_err(),
            "missing historical transition must not pass final support"
        );
        let mut invalid_epoch = steps.clone();
        invalid_epoch[2].0 = invalid_epoch[1].0;
        assert!(
            SourceTypedGraphReplay710::replay(
                &roots,
                initial,
                &first,
                &invalid_epoch,
                &context,
                &registry,
            )
            .is_err()
        );
        let mut invalid_row = first.clone();
        if let crate::SourceGammaSupportKind662::Historical { classes } =
            &mut invalid_row[0].support
        {
            classes.push((
                kernel_semantics::encode_canonical_eq_key_tuple(&[
                    kernel_semantics::CanonicalEqKey::TextAsciiCaseInsensitive("x".into()),
                ]),
                1,
            ));
            classes.sort_by(|a, b| a.0.cmp(&b.0));
        }
        assert!(
            SourceTypedGraphReplay710::replay(
                &roots,
                initial,
                &invalid_row,
                &steps,
                &context,
                &registry,
            )
            .is_err(),
            "a noninjective class cannot be reified"
        );
    }

    #[test]
    fn cont709_nonmonotone_shared_forest_exact_chronological_operator_actions() {
        let (context, registry, eq, order, left, right, mut source) = forest_setup();
        let roots = vec![
            RelExpr::Difference {
                left: Box::new(RelExpr::Scan(left)),
                right: Box::new(RelExpr::Scan(right)),
            },
            RelExpr::AntiJoin {
                left: Box::new(RelExpr::Scan(left)),
                right: Box::new(RelExpr::Scan(right)),
                left_column: 0,
                right_column: 0,
                equivalence: eq,
            },
            RelExpr::Distinct {
                input: Box::new(RelExpr::Scan(left)),
                column_equivalences: vec![eq],
            },
            RelExpr::TopKWithTies {
                input: Box::new(RelExpr::Scan(left)),
                column: 0,
                ordering: order,
                direction: crate::OrderDirection::Descending,
                k: 2,
            },
            RelExpr::Group {
                input: Box::new(RelExpr::JoinEq {
                    left: Box::new(RelExpr::Scan(left)),
                    right: Box::new(RelExpr::Scan(right)),
                    left_column: 0,
                    right_column: 0,
                    equivalence: eq,
                }),
                group_columns: vec![0],
                group_equivalences: vec![eq],
                aggregate: AggregateSpec::Count {
                    result_equivalence: eq,
                },
            },
        ];
        let mut forest = RelObservationForest::build(&roots, &source, &context, &registry).unwrap();
        let mut independently_replayed =
            RelObservationForest::build(&roots, &source, &context, &registry).unwrap();
        let mut plans = roots
            .iter()
            .map(|root| {
                MaterializedRelPlanState::build(root, &source, &context, &registry).unwrap()
            })
            .collect::<Vec<_>>();
        forest.bind_revision(RevisionId::new(70_900)).unwrap();
        independently_replayed
            .bind_revision(RevisionId::new(70_900))
            .unwrap();
        for plan in &mut plans {
            plan.bind_revision(RevisionId::new(70_900)).unwrap();
        }

        let steps: [Vec<(SemanticId, Vec<i64>, Vec<i64>)>; 6] = [
            vec![(right, vec![], vec![2])],
            vec![(left, vec![1, 1], vec![]), (right, vec![1], vec![])],
            vec![(left, vec![2], vec![]), (right, vec![2, 2], vec![])],
            vec![(left, vec![], vec![1, 1]), (right, vec![], vec![1])],
            vec![(left, vec![], vec![3]), (right, vec![3], vec![])],
            vec![(left, vec![3], vec![]), (right, vec![], vec![3, 2])],
        ];
        for (step, changes) in steps.into_iter().enumerate() {
            let mut deltas = BTreeMap::new();
            for (relation, inserted, removed) in changes {
                let mut rows = source.relations.materialize_owned(&relation).unwrap();
                let inserted = inserted
                    .into_iter()
                    .map(|v| vec![Value::I64(v)])
                    .collect::<Vec<_>>();
                let removed = removed
                    .into_iter()
                    .map(|v| vec![Value::I64(v)])
                    .collect::<Vec<_>>();
                for row in &removed {
                    let at = rows.iter().position(|old| old == row).unwrap();
                    rows.remove(at);
                }
                rows.extend(inserted.iter().cloned());
                source.relations.insert(relation, rows);
                deltas.insert(
                    relation,
                    RelationDelta {
                        inserted,
                        removed,
                        result_type: RelExpr::Scan(relation)
                            .typecheck(&context, &registry)
                            .unwrap(),
                    },
                );
            }
            let revision = RevisionId::new(70_901 + step as u64);
            let (next_forest, forest_effects) = forest
                .candidate_from_relation_deltas_for_revision(revision, &deltas, &context, &registry)
                .unwrap();
            assert_eq!(forest_effects.len(), roots.len());
            let (independent_next, independent_effects) = independently_replayed
                .candidate_from_relation_deltas_for_revision(revision, &deltas, &context, &registry)
                .unwrap();
            assert_eq!(
                next_forest, independent_next,
                "exact retained graph/owner/dispatch parity at step {step}"
            );
            assert!(
                forest.certifies_typed_source_step709(&next_forest, &deltas, &context, &registry,),
                "forest step certification must preserve exact owner/dispatch state"
            );
            assert_eq!(forest_effects, independent_effects);
            for root in 0..roots.len() {
                let issued =
                    RelCausalCapsule::capture_forest_root(Arc::new(next_forest.clone()), root)
                        .unwrap();
                let recovered =
                    RelCausalCapsule::capture_forest_root(Arc::new(independent_next.clone()), root)
                        .unwrap();
                assert!(
                    issued.certifies_exact_shared_continuation691(&recovered, &registry),
                    "typed continuation differs at step {step}, root {root}"
                );
            }
            let mut next_plans = Vec::new();
            for (route, plan) in plans.iter().enumerate() {
                let dependencies = plan.query.scan_relations();
                let relevant = deltas
                    .iter()
                    .filter(|(relation, _)| dependencies.contains(relation))
                    .map(|(relation, delta)| (*relation, delta.clone()))
                    .collect::<BTreeMap<_, _>>();
                let (next, plan_effect) = if relevant.is_empty() {
                    (
                        plan.clone(),
                        RelationDelta {
                            inserted: vec![],
                            removed: vec![],
                            result_type: plan.result_type.clone(),
                        },
                    )
                } else {
                    plan.candidate_from_relation_deltas_for_revision(
                        revision, &relevant, &context, &registry,
                    )
                    .unwrap()
                };
                assert!(
                    plan.certifies_typed_source_step709(&next, &deltas, &context, &registry,),
                    "flat-plan typed local state step certification at route {route}"
                );
                let expected = roots[route].evaluate(&source, &context, &registry).unwrap();
                let from_forest = next_forest
                    .root_output_value(route, &context, &registry)
                    .unwrap();
                let from_plan = next.output_value(&context, &registry).unwrap();
                let ty = roots[route].typecheck(&context, &registry).unwrap();
                for actual in [&from_forest, &from_plan] {
                    assert!(
                        relation_values_semantically_equivalent(
                            &expected, actual, &ty, &context, &registry,
                        )
                        .unwrap(),
                        "step {step}, root {route}"
                    );
                }
                let effect_ty = &plan_effect.result_type;
                assert!(
                    relation_values_semantically_equivalent(
                        &relation_value_from_rows(
                            forest_effects[route].inserted.clone(),
                            effect_ty
                        ),
                        &relation_value_from_rows(plan_effect.inserted.clone(), effect_ty),
                        effect_ty,
                        &context,
                        &registry,
                    )
                    .unwrap(),
                    "insert effects step {step}, root {route}"
                );
                assert!(
                    relation_values_semantically_equivalent(
                        &relation_value_from_rows(forest_effects[route].removed.clone(), effect_ty),
                        &relation_value_from_rows(plan_effect.removed.clone(), effect_ty),
                        effect_ty,
                        &context,
                        &registry,
                    )
                    .unwrap(),
                    "remove effects step {step}, root {route}"
                );
                next_plans.push(next);
            }
            assert_eq!(next_forest.transition_epoch, forest.transition_epoch + 1);
            forest = next_forest;
            independently_replayed = independent_next;
            plans = next_plans;
        }

        let before = forest.clone();
        let masked = BTreeMap::from([(
            right,
            RelationDelta {
                inserted: vec![vec![Value::I64(4)]],
                removed: vec![],
                result_type: RelExpr::Scan(right).typecheck(&context, &registry).unwrap(),
            },
        )]);
        let (after, _) = before
            .candidate_from_relation_deltas_for_revision(
                RevisionId::new(70_907),
                &masked,
                &context,
                &registry,
            )
            .unwrap();
        for route in 0..roots.len() {
            assert_eq!(
                before
                    .root_output_value(route, &context, &registry)
                    .unwrap(),
                after.root_output_value(route, &context, &registry).unwrap()
            );
        }
        assert_ne!(
            before, after,
            "equal result rows must not certify retained blocker state"
        );
        let forged_equal_output = BTreeMap::from([(
            right,
            RelationDelta {
                inserted: vec![vec![Value::I64(999)]],
                removed: vec![],
                result_type: RelExpr::Scan(right).typecheck(&context, &registry).unwrap(),
            },
        )]);
        assert!(
            !before.certifies_typed_source_step709(
                &after,
                &forged_equal_output,
                &context,
                &registry,
            ),
            "same result rows with a different source delta must fail"
        );
        let mut exhausted = before.clone();
        exhausted.transition_epoch = u64::MAX;
        assert!(
            !exhausted.certifies_typed_source_step709(&after, &masked, &context, &registry,),
            "transition epoch overflow must fail closed"
        );
        assert!(
            !before.certifies_typed_source_step709(&before, &masked, &context, &registry,),
            "one-step source certification must reject zero revision progress"
        );
        let original_capsule =
            RelCausalCapsule::capture_forest_root(Arc::new(before.clone()), 1).unwrap();
        let changed_capsule =
            RelCausalCapsule::capture_forest_root(Arc::new(after.clone()), 1).unwrap();
        assert!(
            !original_capsule.certifies_exact_shared_continuation691(&changed_capsule, &registry,),
            "equal observed rows must not authorize Γ continuation"
        );
        assert_ne!(before.transition_epoch, after.transition_epoch);

        let rank_tail_delta = BTreeMap::from([(
            left,
            RelationDelta {
                inserted: vec![vec![Value::I64(-100)]],
                removed: vec![],
                result_type: RelExpr::Scan(left).typecheck(&context, &registry).unwrap(),
            },
        )]);
        let (rank_tail, _) = before
            .candidate_from_relation_deltas_for_revision(
                RevisionId::new(70_907),
                &rank_tail_delta,
                &context,
                &registry,
            )
            .unwrap();
        assert_eq!(
            before.root_output_value(3, &context, &registry).unwrap(),
            rank_tail.root_output_value(3, &context, &registry).unwrap(),
            "TopK output hides retained rank-tail changes"
        );
        let topk_before =
            RelCausalCapsule::capture_forest_root(Arc::new(before.clone()), 3).unwrap();
        let topk_tail = RelCausalCapsule::capture_forest_root(Arc::new(rank_tail), 3).unwrap();
        assert!(
            !topk_before.certifies_exact_shared_continuation691(&topk_tail, &registry,),
            "equal top-k rows cannot certify retained rank state"
        );

        let impossible = BTreeMap::from([(
            left,
            RelationDelta {
                inserted: vec![],
                removed: vec![vec![Value::I64(999)]],
                result_type: RelExpr::Scan(left).typecheck(&context, &registry).unwrap(),
            },
        )]);
        assert!(
            before
                .candidate_from_relation_deltas_for_revision(
                    RevisionId::new(70_908),
                    &impossible,
                    &context,
                    &registry,
                )
                .is_err()
        );
        assert_eq!(
            forest, before,
            "rejected transition must not mutate authority"
        );
    }

    #[test]
    fn forest_blocker_projections_share_revision_schema_binding() {
        let (context, registry, eq, _, left, right, model) = forest_setup();
        let binding = kernel_semantics::SchemaAuthority::certify(&context, &registry).unwrap();
        let roots = [
            RelExpr::Difference {
                left: Box::new(RelExpr::Scan(left)),
                right: Box::new(RelExpr::Scan(right)),
            },
            RelExpr::AntiJoin {
                left: Box::new(RelExpr::Scan(left)),
                right: Box::new(RelExpr::Scan(right)),
                left_column: 0,
                right_column: 0,
                equivalence: eq,
            },
        ];
        let (forest, _) =
            RelObservationForest::build_with_stats_bound(&roots, &model, &binding, &registry)
                .unwrap();
        let mut checked = 0;
        for cell in &forest.cells {
            if let FlatMaintainedRelPlanNodeKind::BlockerProjection { state, .. } = &cell.state.kind
            {
                assert!(state.schema_binding().same_authority(&binding));
                checked += 1;
            }
        }
        assert_eq!(checked, 2);
    }

    #[test]
    fn forest_distinct_set_support_reuses_pinned_source_schema_authority() {
        let (context, registry, eq, _, left, _, model) = forest_setup();
        let binding = kernel_semantics::SchemaAuthority::certify(&context, &registry).unwrap();
        let query = RelExpr::Distinct {
            input: Box::new(RelExpr::Scan(left)),
            column_equivalences: vec![eq],
        };
        let mut intern = HashMap::new();
        let mut semantic_intern = HashMap::new();
        let mut semantic_identity_cache = HashMap::new();
        let mut cells = Vec::new();
        let mut outputs = Vec::new();
        let mut stats = RelObservationForestBuildStats::default();
        RelObservationForest::intern_subtree(
            &query,
            &model,
            &context,
            &registry,
            &binding,
            &mut intern,
            &mut semantic_intern,
            &mut semantic_identity_cache,
            false,
            &mut cells,
            &mut outputs,
            &mut stats,
        )
        .unwrap();
        let support = cells
            .iter()
            .find_map(|cell| match &cell.state.kind {
                FlatMaintainedRelPlanNodeKind::Distinct { supports, .. } => Some(supports),
                _ => None,
            })
            .unwrap();
        assert!(support.schema_binding().same_authority(&binding));
        assert!(support.clone().schema_binding().same_authority(&binding));
        assert_eq!(
            support.support_count(&vec![Value::I64(2)], &context, &registry),
            Ok(1),
        );
        let mut foreign = context.clone();
        foreign
            .schema
            .define_relation(RelationDef {
                id: SemanticId::new(96710),
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![eq],
                },
            })
            .unwrap();
        assert_eq!(foreign.revision(), context.revision());
        assert_eq!(
            support.support_count(&vec![Value::I64(2)], &foreign, &registry),
            Err(RelQueryError::SemanticRevisionMismatch),
        );
    }

    #[test]
    fn blocker_build_stats_charge_each_certified_authority_once() {
        let (context, registry, eq, _, left, right, model) = forest_setup();
        let roots = vec![
            RelExpr::Difference {
                left: Box::new(RelExpr::Scan(left)),
                right: Box::new(RelExpr::Scan(right)),
            },
            RelExpr::AntiJoin {
                left: Box::new(RelExpr::Scan(left)),
                right: Box::new(RelExpr::Scan(right)),
                left_column: 0,
                right_column: 0,
                equivalence: eq,
            },
        ];
        let (_, stats) =
            RelObservationForest::build_with_stats(&roots, &model, &context, &registry).unwrap();
        assert_eq!(stats.factor_blocker_projection_authorities, 2);
        assert!(stats.factor_blocker_projection_retained_units > 0);
    }

    #[test]
    fn observation_forest_reuses_pinned_revision_epoch_across_retained_roots() {
        let (context, registry, _, _, left, _, model) = forest_setup();
        let binding = kernel_semantics::SchemaAuthority::certify(&context, &registry).unwrap();
        let roots = [RelExpr::Scan(left), RelExpr::Scan(left)];
        let (mut forest, _) =
            RelObservationForest::build_with_stats_bound(&roots, &model, &binding, &registry)
                .unwrap();
        assert!(forest.schema_binding().same_authority(&binding));
        forest.bind_revision(RevisionId::new(10)).unwrap();
        let retained = forest.clone();
        assert!(retained.schema_binding().same_authority(&binding));
        assert_eq!(retained.root_revision(0), Some(RevisionId::new(10)));
        assert_eq!(
            retained.root_output_value(0, &context, &registry).unwrap(),
            forest.root_output_value(1, &context, &registry).unwrap(),
        );
        let mut incompatible = context.clone();
        incompatible
            .schema
            .define_relation(RelationDef {
                id: SemanticId::new(95001),
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![SemanticId::new(500)],
                },
            })
            .unwrap();
        assert_eq!(incompatible.revision(), context.revision());
        assert_eq!(
            retained
                .root_output_value(0, &incompatible, &registry)
                .unwrap_err(),
            RelQueryError::SemanticRevisionMismatch,
        );
    }

    #[test]
    fn p492_bottom_up_forest_initializes_each_unique_cell_once() {
        let (context, registry, eq, _, left, _, model) = forest_setup();
        let roots = (0..64)
            .map(|value| RelExpr::FilterEqConst {
                input: Box::new(RelExpr::Scan(left)),
                column: 0,
                value: Value::I64(value),
                equivalence: eq,
            })
            .collect::<Vec<_>>();

        let (forest, stats) =
            RelObservationForest::build_with_stats(&roots, &model, &context, &registry).unwrap();

        assert_eq!(stats.root_occurrences, 64);
        assert_eq!(stats.unique_cells, 65);
        assert_eq!(stats.local_cell_initializations, 65);
        assert_eq!(stats.source_materializations, 1);
        assert_eq!(stats.source_rows_materialized, 3);
        assert_eq!(stats.reused_subtrees, 63);
        assert_eq!(forest.unique_node_count(), 65);
        assert_eq!(forest.root_count(), 64);

        for (route, query) in roots.iter().enumerate() {
            let independent =
                MaterializedRelPlanState::build(query, &model, &context, &registry).unwrap();
            let ty = query.typecheck(&context, &registry).unwrap();
            assert!(
                relation_values_semantically_equivalent(
                    &forest
                        .root_output_value(route, &context, &registry)
                        .unwrap(),
                    &independent.output_value(&context, &registry).unwrap(),
                    &ty,
                    &context,
                    &registry,
                )
                .unwrap(),
                "bottom-up forest output diverged at root {route}"
            );
        }
    }

    #[test]
    fn p492_bottom_up_self_join_materializes_shared_source_once() {
        let (context, registry, eq, _, left, _, model) = forest_setup();
        let query = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(left)),
            left_column: 0,
            right_column: 0,
            equivalence: eq,
        };
        let (forest, stats) = RelObservationForest::build_with_stats(
            std::slice::from_ref(&query),
            &model,
            &context,
            &registry,
        )
        .unwrap();
        let independent =
            MaterializedRelPlanState::build(&query, &model, &context, &registry).unwrap();
        let ty = query.typecheck(&context, &registry).unwrap();

        assert_eq!(stats.unique_cells, 2);
        assert_eq!(stats.local_cell_initializations, 2);
        assert_eq!(stats.source_materializations, 1);
        assert_eq!(stats.source_rows_materialized, 3);
        assert_eq!(stats.reused_subtrees, 1);
        assert!(
            relation_values_semantically_equivalent(
                &forest.root_output_value(0, &context, &registry).unwrap(),
                &independent.output_value(&context, &registry).unwrap(),
                &ty,
                &context,
                &registry,
            )
            .unwrap()
        );
    }

    #[test]
    fn p493_equality_family_dispatches_by_canonical_gamma_class_once_per_row() {
        let (context, registry, text_eq, left, _) = setup();
        let roots = ["alpha", "ALPHA", "beta", "gamma"]
            .into_iter()
            .map(|value| RelExpr::FilterEqConst {
                input: Box::new(RelExpr::Scan(left)),
                column: 0,
                value: Value::Text(value.into()),
                equivalence: text_eq,
            })
            .collect::<Vec<_>>();
        let mut model = FiniteModel::default();
        model
            .relations
            .insert(left, vec![vec![Value::Text("seed".into()), Value::I64(0)]]);
        let mut forest = RelObservationForest::build(&roots, &model, &context, &registry).unwrap();
        forest.bind_revision(RevisionId::new(0)).unwrap();
        let delta = RelationDelta {
            inserted: vec![vec![Value::Text("AlPhA".into()), Value::I64(7)]],
            removed: Vec::new(),
            result_type: RelExpr::Scan(left).typecheck(&context, &registry).unwrap(),
        };
        let deltas = BTreeMap::from([(left, delta)]);
        let (eq_rows, ordered_rows, fused_effects) = forest
            .test_parameter_family_work(&deltas, &context, &registry)
            .unwrap();
        assert_eq!(
            eq_rows, 1,
            "one changed row must be canonicalized once for the family"
        );
        assert_eq!(ordered_rows, 0);
        assert_eq!(fused_effects, 2, "both spelling variants share one Γ class");

        let (_, forest_effects) = forest
            .candidate_from_relation_deltas_for_revision(
                RevisionId::new(1),
                &deltas,
                &context,
                &registry,
            )
            .unwrap();
        for (route, query) in roots.iter().enumerate() {
            let mut independent =
                MaterializedRelPlanState::build(query, &model, &context, &registry).unwrap();
            independent.bind_revision(RevisionId::new(0)).unwrap();
            let (_, effect) = independent
                .candidate_from_relation_deltas_for_revision(
                    RevisionId::new(1),
                    &deltas,
                    &context,
                    &registry,
                )
                .unwrap();
            assert!(
                relation_deltas_semantically_equivalent(
                    &forest_effects[route],
                    &effect,
                    &context,
                    &registry,
                )
                .unwrap(),
                "equality-family root {route} diverged"
            );
        }
    }

    #[test]
    fn p493_ordered_cut_families_use_one_order_key_and_binary_boundary_per_family() {
        let (context, registry, _, order, left, _, model) = forest_setup();
        let comparisons = [
            crate::OrderComparison::Less,
            crate::OrderComparison::LessOrEqual,
            crate::OrderComparison::Greater,
            crate::OrderComparison::GreaterOrEqual,
        ];
        let roots = comparisons
            .into_iter()
            .flat_map(|comparison| {
                [2_i64, 4, 6]
                    .into_iter()
                    .map(move |threshold| RelExpr::FilterOrderConst {
                        input: Box::new(RelExpr::Scan(left)),
                        column: 0,
                        value: Value::I64(threshold),
                        ordering: order,
                        comparison,
                    })
            })
            .collect::<Vec<_>>();
        let mut forest = RelObservationForest::build(&roots, &model, &context, &registry).unwrap();
        forest.bind_revision(RevisionId::new(0)).unwrap();
        let delta = RelationDelta {
            inserted: vec![vec![Value::I64(4)]],
            removed: Vec::new(),
            result_type: RelExpr::Scan(left).typecheck(&context, &registry).unwrap(),
        };
        let deltas = BTreeMap::from([(left, delta)]);
        let (eq_rows, ordered_rows, fused_effects) = forest
            .test_parameter_family_work(&deltas, &context, &registry)
            .unwrap();
        assert_eq!(eq_rows, 0);
        assert_eq!(
            ordered_rows, 1,
            "the row must be canonicalized once for the whole ordering family, not once per comparator/cut"
        );
        assert_eq!(fused_effects, 6);

        let (_, forest_effects) = forest
            .candidate_from_relation_deltas_for_revision(
                RevisionId::new(1),
                &deltas,
                &context,
                &registry,
            )
            .unwrap();
        for (route, query) in roots.iter().enumerate() {
            let mut independent =
                MaterializedRelPlanState::build(query, &model, &context, &registry).unwrap();
            independent.bind_revision(RevisionId::new(0)).unwrap();
            let (_, effect) = independent
                .candidate_from_relation_deltas_for_revision(
                    RevisionId::new(1),
                    &deltas,
                    &context,
                    &registry,
                )
                .unwrap();
            assert!(
                relation_deltas_semantically_equivalent(
                    &forest_effects[route],
                    &effect,
                    &context,
                    &registry,
                )
                .unwrap(),
                "ordered-cut root {route} diverged"
            );
        }
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    fn p494_one_axis_order_conjunction_has_exact_interval_normal_form() {
        #[derive(Debug, Clone, PartialEq, Eq)]
        struct Bound {
            key: kernel_semantics::CanonicalOrderKey,
            inclusive: bool,
        }

        #[derive(Debug, Clone, PartialEq, Eq, Default)]
        struct Interval {
            lower: Option<Bound>,
            upper: Option<Bound>,
        }

        impl Interval {
            fn intersect_lower(&mut self, next: Bound) {
                match &mut self.lower {
                    None => self.lower = Some(next),
                    Some(current) if next.key > current.key => *current = next,
                    Some(current) if next.key == current.key => {
                        current.inclusive &= next.inclusive;
                    }
                    Some(_) => {}
                }
            }

            fn intersect_upper(&mut self, next: Bound) {
                match &mut self.upper {
                    None => self.upper = Some(next),
                    Some(current) if next.key < current.key => *current = next,
                    Some(current) if next.key == current.key => {
                        current.inclusive &= next.inclusive;
                    }
                    Some(_) => {}
                }
            }

            fn contains(&self, key: &kernel_semantics::CanonicalOrderKey) -> bool {
                let lower_ok = self
                    .lower
                    .as_ref()
                    .is_none_or(|lower| key > &lower.key || (lower.inclusive && key == &lower.key));
                let upper_ok = self
                    .upper
                    .as_ref()
                    .is_none_or(|upper| key < &upper.key || (upper.inclusive && key == &upper.key));
                lower_ok && upper_ok
            }
        }

        let (context, registry, _, ordering, left, _, _) = forest_setup();
        let compiled = registry.compile_ordering(&context, ordering).unwrap();
        let mut interval = Interval::default();
        for (comparison, threshold) in [
            (crate::OrderComparison::GreaterOrEqual, 2_i64),
            (crate::OrderComparison::Greater, 1_i64),
            (crate::OrderComparison::LessOrEqual, 5_i64),
            (crate::OrderComparison::Less, 6_i64),
        ] {
            let bound = Bound {
                key: compiled.canonical_key(&Value::I64(threshold)).unwrap(),
                inclusive: matches!(
                    comparison,
                    crate::OrderComparison::GreaterOrEqual | crate::OrderComparison::LessOrEqual
                ),
            };
            match comparison {
                crate::OrderComparison::Greater | crate::OrderComparison::GreaterOrEqual => {
                    interval.intersect_lower(bound);
                }
                crate::OrderComparison::Less | crate::OrderComparison::LessOrEqual => {
                    interval.intersect_upper(bound);
                }
            }
        }

        let query = RelExpr::FilterOrderConst {
            input: Box::new(RelExpr::FilterOrderConst {
                input: Box::new(RelExpr::FilterOrderConst {
                    input: Box::new(RelExpr::FilterOrderConst {
                        input: Box::new(RelExpr::Scan(left)),
                        column: 0,
                        value: Value::I64(2),
                        ordering,
                        comparison: crate::OrderComparison::GreaterOrEqual,
                    }),
                    column: 0,
                    value: Value::I64(1),
                    ordering,
                    comparison: crate::OrderComparison::Greater,
                }),
                column: 0,
                value: Value::I64(5),
                ordering,
                comparison: crate::OrderComparison::LessOrEqual,
            }),
            column: 0,
            value: Value::I64(6),
            ordering,
            comparison: crate::OrderComparison::Less,
        };

        let mut model = FiniteModel::default();
        model.relations.insert(
            left,
            (-1_i64..=8).map(|value| vec![Value::I64(value)]).collect(),
        );
        let actual = query.evaluate(&model, &context, &registry).unwrap();
        let expected = model.relations[&left]
            .iter()
            .filter(|row| interval.contains(&compiled.canonical_key(&row[0]).unwrap()))
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(actual.into_rows(), expected);
        assert_eq!(
            interval.lower.as_ref().unwrap().key,
            compiled.canonical_key(&Value::I64(2)).unwrap()
        );
        assert!(interval.lower.as_ref().unwrap().inclusive);
        assert_eq!(
            interval.upper.as_ref().unwrap().key,
            compiled.canonical_key(&Value::I64(5)).unwrap()
        );
        assert!(interval.upper.as_ref().unwrap().inclusive);
    }

    #[test]
    fn p494_multiaxis_conjunction_has_no_single_scalar_family_key() {
        let eq = SemanticId::new(610);
        let ordering = SemanticId::new(611);
        let relation = SemanticId::new(612);
        let mut registry = SemanticRegistry::default();
        let eq_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let order_digest = registry.install_ordering(OrderingModule::I64Ascending);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(610));
        environment.pin_module(eq, eq_digest);
        environment.pin_module(ordering, order_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(610));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::I64),
                    TypeExpr::Scalar(ScalarType::I64),
                ],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![eq, eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };

        let quadrant = |x_positive: bool, y_positive: bool| {
            let x = RelExpr::FilterOrderConst {
                input: Box::new(RelExpr::Scan(relation)),
                column: 0,
                value: Value::I64(0),
                ordering,
                comparison: if x_positive {
                    crate::OrderComparison::GreaterOrEqual
                } else {
                    crate::OrderComparison::Less
                },
            };
            RelExpr::FilterOrderConst {
                input: Box::new(x),
                column: 1,
                value: Value::I64(0),
                ordering,
                comparison: if y_positive {
                    crate::OrderComparison::GreaterOrEqual
                } else {
                    crate::OrderComparison::Less
                },
            }
        };
        let roots = [
            quadrant(true, true),
            quadrant(true, false),
            quadrant(false, true),
            quadrant(false, false),
        ];

        let membership = |row: Row| {
            roots
                .iter()
                .map(|query| {
                    let mut model = FiniteModel::default();
                    model.relations.insert(relation, vec![row.clone()]);
                    !query
                        .evaluate(&model, &context, &registry)
                        .unwrap()
                        .rows()
                        .is_empty()
                })
                .collect::<Vec<_>>()
        };

        let pp = vec![Value::I64(1), Value::I64(1)];
        let pn = vec![Value::I64(1), Value::I64(-1)];
        let np = vec![Value::I64(-1), Value::I64(1)];
        let compiled = registry.compile_ordering(&context, ordering).unwrap();

        assert_eq!(
            compiled.canonical_key(&pp[0]).unwrap(),
            compiled.canonical_key(&pn[0]).unwrap(),
            "fixture must keep the x scalar family key identical"
        );
        assert_ne!(
            membership(pp.clone()),
            membership(pn),
            "the same x key has different conjunction routing because y matters"
        );
        assert_eq!(
            compiled.canonical_key(&pp[1]).unwrap(),
            compiled.canonical_key(&np[1]).unwrap(),
            "fixture must keep the y scalar family key identical"
        );
        assert_ne!(
            membership(pp),
            membership(np),
            "the same y key has different conjunction routing because x matters"
        );
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    fn p490_multi_root_forest_shares_state_cells_and_matches_independent_gamma_dtc() {
        let (context, registry, eq, order, left, right, model) = forest_setup();
        let shared = RelExpr::FilterOrderConst {
            input: Box::new(RelExpr::Scan(left)),
            column: 0,
            value: Value::I64(2),
            ordering: order,
            comparison: crate::OrderComparison::GreaterOrEqual,
        };
        let roots = vec![
            RelExpr::Project {
                input: Box::new(shared.clone()),
                columns: vec![0],
            },
            RelExpr::Distinct {
                input: Box::new(shared.clone()),
                column_equivalences: vec![eq],
            },
            RelExpr::Difference {
                left: Box::new(shared.clone()),
                right: Box::new(RelExpr::Scan(right)),
            },
            RelExpr::JoinEq {
                left: Box::new(shared.clone()),
                right: Box::new(RelExpr::Scan(right)),
                left_column: 0,
                right_column: 0,
                equivalence: eq,
            },
            RelExpr::AntiJoin {
                left: Box::new(shared.clone()),
                right: Box::new(RelExpr::Scan(right)),
                left_column: 0,
                right_column: 0,
                equivalence: eq,
            },
            RelExpr::Group {
                input: Box::new(shared.clone()),
                group_columns: vec![0],
                group_equivalences: vec![eq],
                aggregate: AggregateSpec::Count {
                    result_equivalence: eq,
                },
            },
            RelExpr::TopKWithTies {
                input: Box::new(shared.clone()),
                column: 0,
                ordering: order,
                direction: crate::OrderDirection::Ascending,
                k: 2,
            },
            RelExpr::Union {
                left: Box::new(shared.clone()),
                right: Box::new(RelExpr::Scan(right)),
            },
        ];

        let mut forest = RelObservationForest::build(&roots, &model, &context, &registry).unwrap();
        forest.bind_revision(RevisionId::new(0)).unwrap();
        let mut independent = roots
            .iter()
            .map(|query| {
                let mut state =
                    MaterializedRelPlanState::build(query, &model, &context, &registry).unwrap();
                state.bind_revision(RevisionId::new(0)).unwrap();
                state
            })
            .collect::<Vec<_>>();

        let independent_occurrences = independent
            .iter()
            .map(MaterializedRelPlanState::test_arena_len)
            .sum::<usize>();
        assert!(
            forest.unique_node_count() < independent_occurrences,
            "forest did not structurally share canonical subtrees"
        );
        assert_eq!(forest.root_count(), roots.len());
        assert_eq!(forest.root_node(0), forest.root_node(0));
        for (route, state) in independent.iter().enumerate() {
            let ty = roots[route].typecheck(&context, &registry).unwrap();
            assert!(
                relation_values_semantically_equivalent(
                    &forest
                        .root_output_value(route, &context, &registry)
                        .unwrap(),
                    &state.output_value(&context, &registry).unwrap(),
                    &ty,
                    &context,
                    &registry,
                )
                .unwrap(),
                "initial forest output diverged at root {route}"
            );
        }

        let left_delta = RelationDelta {
            inserted: vec![vec![Value::I64(4)]],
            removed: vec![vec![Value::I64(1)]],
            result_type: RelExpr::Scan(left).typecheck(&context, &registry).unwrap(),
        };
        let right_delta = RelationDelta {
            inserted: vec![vec![Value::I64(3)]],
            removed: Vec::new(),
            result_type: RelExpr::Scan(right).typecheck(&context, &registry).unwrap(),
        };
        let all_deltas = BTreeMap::from([(left, left_delta), (right, right_delta)]);
        let (forest_next, forest_effects) = forest
            .candidate_from_relation_deltas_for_revision(
                RevisionId::new(1),
                &all_deltas,
                &context,
                &registry,
            )
            .unwrap();

        for (route, state) in independent.iter_mut().enumerate() {
            let sources = state.scan_relations();
            let local = all_deltas
                .iter()
                .filter(|(relation, _)| sources.contains(relation))
                .map(|(relation, delta)| (*relation, delta.clone()))
                .collect::<BTreeMap<_, _>>();
            let (next, effect) = state
                .candidate_from_relation_deltas_for_revision(
                    RevisionId::new(1),
                    &local,
                    &context,
                    &registry,
                )
                .unwrap();
            assert!(
                relation_deltas_semantically_equivalent(
                    &forest_effects[route],
                    &effect,
                    &context,
                    &registry,
                )
                .unwrap(),
                "forest root delta diverged at root {route}: forest={:?} independent={effect:?}",
                forest_effects[route]
            );
            let ty = roots[route].typecheck(&context, &registry).unwrap();
            assert!(
                relation_values_semantically_equivalent(
                    &forest_next
                        .root_output_value(route, &context, &registry)
                        .unwrap(),
                    &next.output_value(&context, &registry).unwrap(),
                    &ty,
                    &context,
                    &registry,
                )
                .unwrap(),
                "forest successor output diverged at root {route}"
            );
            *state = next;
        }
    }

    #[test]
    fn p490_self_join_shares_one_scan_cell_but_preserves_two_occurrence_edges() {
        let (context, registry, eq, _, left, _, model) = forest_setup();
        let query = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(left)),
            left_column: 0,
            right_column: 0,
            equivalence: eq,
        };
        let mut forest =
            RelObservationForest::build(std::slice::from_ref(&query), &model, &context, &registry)
                .unwrap();
        forest.bind_revision(RevisionId::new(0)).unwrap();
        assert_eq!(
            forest.unique_node_count(),
            2,
            "scan + join must be the only cells"
        );

        let delta = RelationDelta {
            inserted: vec![vec![Value::I64(4)]],
            removed: Vec::new(),
            result_type: RelExpr::Scan(left).typecheck(&context, &registry).unwrap(),
        };
        let deltas = BTreeMap::from([(left, delta)]);
        let (visited, nodes) = forest
            .test_transition_work(&deltas, &context, &registry)
            .unwrap();
        assert_eq!(nodes, 2);
        assert_eq!(
            visited, 2,
            "shared scan and join must each transition exactly once"
        );

        let (forest_next, effects) = forest
            .candidate_from_relation_deltas_for_revision(
                RevisionId::new(1),
                &deltas,
                &context,
                &registry,
            )
            .unwrap();
        let mut independent =
            MaterializedRelPlanState::build(&query, &model, &context, &registry).unwrap();
        independent.bind_revision(RevisionId::new(0)).unwrap();
        let (independent_next, independent_effect) = independent
            .candidate_from_relation_deltas_for_revision(
                RevisionId::new(1),
                &deltas,
                &context,
                &registry,
            )
            .unwrap();
        assert!(
            relation_deltas_semantically_equivalent(
                &effects[0],
                &independent_effect,
                &context,
                &registry,
            )
            .unwrap()
        );
        let ty = query.typecheck(&context, &registry).unwrap();
        assert!(
            relation_values_semantically_equivalent(
                &forest_next
                    .root_output_value(0, &context, &registry)
                    .unwrap(),
                &independent_next.output_value(&context, &registry).unwrap(),
                &ty,
                &context,
                &registry,
            )
            .unwrap()
        );
    }

    #[test]
    fn maintained_plan_borrows_revision_schema_epoch_without_copying_definitions() {
        let (context, registry, _, relation, _) = setup();
        let binding = kernel_semantics::SchemaAuthority::certify(&context, &registry).unwrap();
        let mut model = FiniteModel::default();
        let row = vec![Value::Text("Alpha".into()), Value::I64(1)];
        model.relations.insert(relation, vec![row.clone()]);
        let query = RelExpr::Scan(relation);
        let state = MaterializedRelPlanState::build_with_schema_binding(
            &query, &model, &binding, &registry,
        )
        .unwrap();
        assert!(state.schema_binding().same_authority(&binding));
        assert!(state.clone().schema_binding().same_authority(&binding));
        assert_eq!(
            state
                .output_value(binding.context(), &registry)
                .unwrap()
                .rows(),
            &[row]
        );
        let mut other = context.clone();
        other
            .schema
            .define_relation(RelationDef {
                id: SemanticId::new(8888),
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![SemanticId::new(101)],
                },
            })
            .unwrap();
        assert_eq!(other.revision(), context.revision());
        assert_eq!(
            state.output_value(&other, &registry).unwrap_err(),
            RelQueryError::SemanticRevisionMismatch,
        );
    }

    #[test]
    fn maintained_plan_clone_uses_cow_and_isolates_mutation() {
        let (context, registry, _, relation, _) = setup();
        let query = RelExpr::Scan(relation);
        let mut model = FiniteModel::default();
        model.relations.insert(
            relation,
            vec![
                vec![Value::Text("Alpha".into()), Value::I64(1)],
                vec![Value::Text("Beta".into()), Value::I64(2)],
            ],
        );
        let state = MaterializedRelPlanState::build(&query, &model, &context, &registry).unwrap();
        let mut candidate = state.clone();
        assert!(state.test_arena_shares_storage_with(&candidate));

        let delta = RelationDelta {
            inserted: vec![vec![Value::Text("Gamma".into()), Value::I64(3)]],
            removed: vec![vec![Value::Text("Alpha".into()), Value::I64(1)]],
            result_type: query.typecheck(&context, &registry).unwrap(),
        };
        candidate
            .apply_relation_deltas(&BTreeMap::from([(relation, delta)]), &context, &registry)
            .unwrap();

        assert!(!state.test_arena_shares_storage_with(&candidate));
        assert_eq!(
            state.output_value(&context, &registry).unwrap().rows(),
            &[
                vec![Value::Text("Alpha".into()), Value::I64(1)],
                vec![Value::Text("Beta".into()), Value::I64(2)],
            ]
        );
        assert_eq!(
            candidate.output_value(&context, &registry).unwrap().rows(),
            &[
                vec![Value::Text("Beta".into()), Value::I64(2)],
                vec![Value::Text("Gamma".into()), Value::I64(3)],
            ]
        );
    }

    #[test]
    fn cont667_certified_unaffected_history_is_not_execution_epoch_injective() {
        let (context, registry, equivalence, _, left, right, model) = forest_setup();
        let query = RelExpr::FilterEqConst {
            input: Box::new(RelExpr::Scan(left)),
            column: 0,
            value: Value::I64(2),
            equivalence,
        };
        let mut original =
            RelObservationForest::build(&[query], &model, &context, &registry).unwrap();
        let beginning = RevisionId::new(67_000);
        let middle = RevisionId::new(67_001);
        let end = RevisionId::new(67_002);
        original.bind_revision(beginning).unwrap();
        assert!(
            !original
                .root_expression(0)
                .unwrap()
                .scan_relations()
                .contains(&right)
        );

        let compact = original
            .advance_certified_unaffected_epoch596(end, &context)
            .unwrap();
        let sequential = original
            .advance_certified_unaffected_epoch596(middle, &context)
            .unwrap()
            .advance_certified_unaffected_epoch596(end, &context)
            .unwrap();
        assert_eq!(compact.revision(), sequential.revision());
        assert_eq!(compact.root_revision(0), sequential.root_revision(0));
        assert_eq!(compact.root_expression(0), sequential.root_expression(0));
        assert_eq!(
            compact.root_output_value(0, &context, &registry).unwrap(),
            sequential
                .root_output_value(0, &context, &registry)
                .unwrap()
        );
        assert_eq!(sequential.transition_epoch, compact.transition_epoch + 1);
        assert_ne!(compact, sequential);
        let mut normalized_sequential = sequential.clone();
        normalized_sequential.transition_epoch = compact.transition_epoch;
        assert_eq!(compact, normalized_sequential);

        let delta = BTreeMap::from([(
            left,
            RelationDelta {
                inserted: vec![vec![Value::I64(2)]],
                removed: Vec::new(),
                result_type: RelExpr::Scan(left).typecheck(&context, &registry).unwrap(),
            },
        )]);
        let compact_capsule =
            RelCausalCapsule::capture_forest_root(Arc::new(compact.clone()), 0).unwrap();
        let sequential_capsule =
            RelCausalCapsule::capture_forest_root(Arc::new(sequential.clone()), 0).unwrap();
        assert_eq!(
            compact_capsule.impact_relation_deltas(&delta, &context, &registry),
            sequential_capsule.impact_relation_deltas(&delta, &context, &registry)
        );
        let next = RevisionId::new(67_003);
        let compact_next = compact
            .candidate_from_relation_deltas_for_revision(next, &delta, &context, &registry)
            .unwrap()
            .0;
        let sequential_next = sequential
            .candidate_from_relation_deltas_for_revision(next, &delta, &context, &registry)
            .unwrap()
            .0;
        assert_eq!(
            compact_next
                .root_output_value(0, &context, &registry)
                .unwrap(),
            sequential_next
                .root_output_value(0, &context, &registry)
                .unwrap()
        );
        assert_eq!(
            compact_next.root_revision(0),
            sequential_next.root_revision(0)
        );
        assert_eq!(
            sequential_next.transition_epoch,
            compact_next.transition_epoch + 1
        );
        let mut normalized_next = sequential_next.clone();
        normalized_next.transition_epoch = compact_next.transition_epoch;
        assert_eq!(compact_next, normalized_next);
        let compact_rewound = compact_next
            .rewind_certified_source_epoch(end, &delta, &context, &registry)
            .unwrap();
        let sequential_rewound = sequential_next
            .rewind_certified_source_epoch(end, &delta, &context, &registry)
            .unwrap();
        assert_eq!(
            compact_rewound
                .root_output_value(0, &context, &registry)
                .unwrap(),
            sequential_rewound
                .root_output_value(0, &context, &registry)
                .unwrap()
        );
        assert_eq!(
            sequential_rewound.transition_epoch,
            compact_rewound.transition_epoch + 1
        );
        let mut normalized_rewound = sequential_rewound.clone();
        normalized_rewound.transition_epoch = compact_rewound.transition_epoch;
        assert_eq!(compact_rewound, normalized_rewound);
    }

    #[test]
    fn cont667_unaffected_rewind_rebinds_dependency_frontier_instead_of_restoring_it() {
        let (context, registry, _, _, left, _, model) = forest_setup();
        let mut initial =
            RelObservationForest::build(&[RelExpr::Scan(left)], &model, &context, &registry)
                .unwrap();
        let before = RevisionId::new(67_100);
        let intermediate = RevisionId::new(67_101);
        let after = RevisionId::new(67_102);
        initial.bind_revision(before).unwrap();
        let at_intermediate = initial
            .advance_certified_unaffected_epoch596(intermediate, &context)
            .unwrap();
        let at_after = at_intermediate
            .advance_certified_unaffected_epoch596(after, &context)
            .unwrap();
        let rewound = at_after
            .rewind_certified_unaffected_epoch594(intermediate, &context)
            .unwrap();
        assert_eq!(rewound.revision(), at_intermediate.revision());
        assert_eq!(
            rewound.root_output_value(0, &context, &registry).unwrap(),
            at_intermediate
                .root_output_value(0, &context, &registry)
                .unwrap()
        );
        assert_eq!(at_intermediate.root_revision(0), Some(before));
        assert_eq!(rewound.root_revision(0), Some(intermediate));
        assert_ne!(rewound.root_revision(0), at_intermediate.root_revision(0));
        assert_ne!(rewound.transition_epoch, at_intermediate.transition_epoch);
        let exact_empty_inverse = at_after
            .rewind_forward_deltas_for_revision_with_stats(
                intermediate,
                &BTreeMap::new(),
                &context,
                &registry,
            )
            .unwrap()
            .0;
        assert_eq!(exact_empty_inverse.root_revision(0), Some(before));
        assert_eq!(
            exact_empty_inverse
                .root_output_value(0, &context, &registry)
                .unwrap(),
            rewound.root_output_value(0, &context, &registry).unwrap()
        );
        let shortcut_capsule = RelCausalCapsule::capture_forest_root(Arc::new(rewound), 0).unwrap();
        let exact_capsule =
            RelCausalCapsule::capture_forest_root(Arc::new(exact_empty_inverse), 0).unwrap();
        assert_eq!(shortcut_capsule.query(), exact_capsule.query());
        assert_eq!(shortcut_capsule.revision(), intermediate);
        assert_eq!(exact_capsule.revision(), before);
    }

    #[test]
    fn cont667_bounded_epoch_quotient_preserves_shared_bag_operator_states() {
        let (context, registry, equivalence, _, left, _, model) = forest_setup();
        let roots = [
            RelExpr::Scan(left),
            RelExpr::FilterEqConst {
                input: Box::new(RelExpr::Scan(left)),
                column: 0,
                value: Value::I64(2),
                equivalence,
            },
            RelExpr::Distinct {
                input: Box::new(RelExpr::Scan(left)),
                column_equivalences: vec![equivalence],
            },
        ];
        let mut initial = RelObservationForest::build(&roots, &model, &context, &registry).unwrap();
        initial.bind_revision(RevisionId::new(67_200)).unwrap();
        let mut compact = initial
            .advance_certified_unaffected_epoch596(RevisionId::new(67_202), &context)
            .unwrap();
        let mut expanded = initial
            .advance_certified_unaffected_epoch596(RevisionId::new(67_201), &context)
            .unwrap()
            .advance_certified_unaffected_epoch596(RevisionId::new(67_202), &context)
            .unwrap();
        let scan_type = RelExpr::Scan(left).typecheck(&context, &registry).unwrap();
        for step in 0..32_u64 {
            let (before, after) = if step % 2 == 0 { (2, 9) } else { (9, 2) };
            let delta = BTreeMap::from([(
                left,
                RelationDelta {
                    inserted: vec![vec![Value::I64(after)]],
                    removed: vec![vec![Value::I64(before)]],
                    result_type: scan_type.clone(),
                },
            )]);
            assert_eq!(
                compact.impact_relation_deltas(&delta, &context, &registry),
                expanded.impact_relation_deltas(&delta, &context, &registry)
            );
            let target = RevisionId::new(67_203 + step);
            compact = compact
                .candidate_from_relation_deltas_for_revision(target, &delta, &context, &registry)
                .unwrap()
                .0;
            expanded = expanded
                .candidate_from_relation_deltas_for_revision(target, &delta, &context, &registry)
                .unwrap()
                .0;
            assert_eq!(expanded.transition_epoch, compact.transition_epoch + 1);
            let mut normalized = expanded.clone();
            normalized.transition_epoch = compact.transition_epoch;
            assert_eq!(normalized, compact, "execution-state parity at step {step}");
            for root in 0..roots.len() {
                assert_eq!(compact.root_revision(root), expanded.root_revision(root));
                assert_eq!(
                    compact
                        .root_output_value(root, &context, &registry)
                        .unwrap(),
                    expanded
                        .root_output_value(root, &context, &registry)
                        .unwrap()
                );
            }
        }
    }

    #[test]
    fn cont666_equal_causal_source_does_not_imply_transition_epoch_congruence() {
        let (context, registry, equivalence, _, relation, _, model) = forest_setup();
        let query = RelExpr::FilterEqConst {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            value: Value::I64(2),
            equivalence,
        };
        let mut ready = RelObservationForest::build(&[query], &model, &context, &registry).unwrap();
        ready.bind_revision(RevisionId::new(1)).unwrap();
        let mut exhausted = ready.clone();
        exhausted.transition_epoch = u64::MAX;
        let valid = RelCausalCapsule::capture_forest_root(Arc::new(ready), 0).unwrap();
        let blocked = RelCausalCapsule::capture_forest_root(Arc::new(exhausted), 0).unwrap();
        assert_eq!(valid.revision(), blocked.revision());
        assert_eq!(valid.query(), blocked.query());
        assert_eq!(valid.source_relations(), blocked.source_relations());
        assert_eq!(
            valid.observed_value683(&context, &registry).unwrap(),
            blocked.observed_value683(&context, &registry).unwrap(),
        );
        let delta = BTreeMap::from([(
            relation,
            RelationDelta {
                inserted: vec![vec![Value::I64(2)]],
                removed: vec![],
                result_type: RelExpr::Scan(relation)
                    .typecheck(&context, &registry)
                    .unwrap(),
            },
        )]);
        assert_eq!(
            valid.impact_relation_deltas(&delta, &context, &registry),
            blocked.impact_relation_deltas(&delta, &context, &registry),
        );
        assert!(
            valid
                .advance(RevisionId::new(2), &delta, &context, &registry)
                .is_ok()
        );
        assert!(matches!(
            blocked.advance(RevisionId::new(2), &delta, &context, &registry),
            Err(RelQueryError::TransitionEpochExhausted),
        ));
    }

    #[test]
    fn cont683_plan_and_forest_observe_one_source_value_and_impact() {
        let (context, registry, equivalence, _, relation, _, model) = forest_setup();
        let query = RelExpr::FilterEqConst {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            value: Value::I64(2),
            equivalence,
        };
        let mut state =
            MaterializedRelPlanState::build(&query, &model, &context, &registry).unwrap();
        state.bind_revision(RevisionId::new(683)).unwrap();
        let mut forest =
            RelObservationForest::build(&[query], &model, &context, &registry).unwrap();
        forest.bind_revision(RevisionId::new(683)).unwrap();
        let plan = RelCausalCapsule::capture(&state).unwrap();
        let shared = RelCausalCapsule::capture_forest_root(Arc::new(forest), 0).unwrap();
        assert_ne!(plan, shared);
        assert_eq!(plan.revision(), shared.revision());
        assert_eq!(plan.query(), shared.query());
        assert_eq!(
            plan.observed_value683(&context, &registry).unwrap(),
            shared.observed_value683(&context, &registry).unwrap(),
        );
        let deltas = BTreeMap::from([(
            relation,
            RelationDelta {
                inserted: vec![vec![Value::I64(2)]],
                removed: vec![],
                result_type: RelExpr::Scan(relation)
                    .typecheck(&context, &registry)
                    .unwrap(),
            },
        )]);
        assert_eq!(
            plan.impact_relation_deltas(&deltas, &context, &registry)
                .unwrap(),
            shared
                .impact_relation_deltas(&deltas, &context, &registry)
                .unwrap(),
        );
    }

    #[test]
    fn cont684_exact_unshared_continuation_requires_operator_and_epoch_identity() {
        let (context, registry, equivalence, _, relation, _, model) = forest_setup();
        let query = RelExpr::FilterEqConst {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            value: Value::I64(2),
            equivalence,
        };
        let mut state =
            MaterializedRelPlanState::build(&query, &model, &context, &registry).unwrap();
        state.bind_revision(RevisionId::new(684)).unwrap();
        let mut forest =
            RelObservationForest::build(&[query], &model, &context, &registry).unwrap();
        forest.bind_revision(RevisionId::new(684)).unwrap();
        let plan = RelCausalCapsule::capture(&state).unwrap();
        let forest_capsule =
            RelCausalCapsule::capture_forest_root(Arc::new(forest.clone()), 0).unwrap();
        assert!(plan.certifies_exact_unshared_continuation684(&forest_capsule));
        assert!(forest_capsule.certifies_exact_unshared_continuation684(&plan));
        assert!(plan.certifies_exact_unshared_continuation684(&plan));
        let delta = RelationDelta {
            inserted: vec![vec![Value::I64(2)]],
            removed: vec![],
            result_type: RelExpr::Scan(relation)
                .typecheck(&context, &registry)
                .unwrap(),
        };
        let transition = BTreeMap::from([(relation, delta)]);
        let (next_plan, _) = state
            .candidate_from_relation_deltas_for_revision(
                RevisionId::new(685),
                &transition,
                &context,
                &registry,
            )
            .unwrap();
        let (next_forest, _) = forest
            .candidate_from_relation_deltas_for_revision(
                RevisionId::new(685),
                &transition,
                &context,
                &registry,
            )
            .unwrap();
        assert!(
            RelCausalCapsule::capture(&next_plan)
                .unwrap()
                .certifies_exact_unshared_continuation684(
                    &RelCausalCapsule::capture_forest_root(Arc::new(next_forest), 0,).unwrap(),
                )
        );
        forest.transition_epoch += 1;
        let divergent = RelCausalCapsule::capture_forest_root(Arc::new(forest), 0).unwrap();
        assert_eq!(
            plan.observed_value683(&context, &registry).unwrap(),
            divergent.observed_value683(&context, &registry).unwrap()
        );
        assert!(!plan.certifies_exact_unshared_continuation684(&divergent));
    }

    #[test]
    fn cont691_exact_shared_observation_continuation_preserves_operator_state() {
        let (context, registry, equivalence, _, relation, _, model) = forest_setup();
        let make_filter = |value: i64| RelExpr::FilterEqConst {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            value: Value::I64(value),
            equivalence,
        };
        let queries = vec![make_filter(2), make_filter(3)];
        let mut forest =
            RelObservationForest::build(&queries, &model, &context, &registry).unwrap();
        forest.bind_revision(RevisionId::new(691)).unwrap();
        let mut plan =
            MaterializedRelPlanState::build(&queries[1], &model, &context, &registry).unwrap();
        plan.bind_revision(RevisionId::new(691)).unwrap();
        let original = RelCausalCapsule::capture(&plan).unwrap();
        let shared = RelCausalCapsule::capture_forest_root(Arc::new(forest.clone()), 1).unwrap();
        assert!(original.certifies_exact_shared_continuation691(&shared, &registry));
        assert!(shared.certifies_exact_shared_continuation691(&original, &registry));
        assert!(!original.certifies_exact_unshared_continuation684(&shared));

        let mut corrupt_route = forest.clone();
        corrupt_route.fanout[0] = Box::new([]);
        let broken = RelCausalCapsule::capture_forest_root(Arc::new(corrupt_route), 1).unwrap();
        assert!(!original.certifies_exact_shared_continuation691(&broken, &registry));
        let mut corrupt_dispatch = forest.clone();
        corrupt_dispatch.fanout_plans[0] = RelObservationForestFanoutPlan::default();
        let broken = RelCausalCapsule::capture_forest_root(Arc::new(corrupt_dispatch), 1).unwrap();
        assert!(!original.certifies_exact_shared_continuation691(&broken, &registry));

        let delta = BTreeMap::from([(
            relation,
            RelationDelta {
                inserted: vec![vec![Value::I64(3)]],
                removed: vec![],
                result_type: RelExpr::Scan(relation)
                    .typecheck(&context, &registry)
                    .unwrap(),
            },
        )]);
        let (next_plan, _) = plan
            .candidate_from_relation_deltas_for_revision(
                RevisionId::new(692),
                &delta,
                &context,
                &registry,
            )
            .unwrap();
        let (next_forest, _) = forest
            .candidate_from_relation_deltas_for_revision(
                RevisionId::new(692),
                &delta,
                &context,
                &registry,
            )
            .unwrap();
        assert!(
            RelCausalCapsule::capture(&next_plan)
                .unwrap()
                .certifies_exact_shared_continuation691(
                    &RelCausalCapsule::capture_forest_root(Arc::new(next_forest), 1).unwrap(),
                    &registry,
                )
        );

        forest.transition_epoch += 1;
        let wrong_epoch =
            RelCausalCapsule::capture_forest_root(Arc::new(forest.clone()), 1).unwrap();
        assert!(!original.certifies_exact_shared_continuation691(&wrong_epoch, &registry));
        let source_issued = wrong_epoch
            .with_source_issued_transition_epoch692(original.source_transition_epoch692());
        assert!(original.certifies_exact_shared_continuation691(&source_issued, &registry));
        assert_ne!(
            wrong_epoch.source_transition_epoch692(),
            source_issued.source_transition_epoch692()
        );
        forest.transition_epoch -= 1;
        forest.root_revisions[1] = Some(RevisionId::new(690));
        let wrong_binding = RelCausalCapsule::capture_forest_root(Arc::new(forest), 1).unwrap();
        assert!(!original.certifies_exact_shared_continuation691(&wrong_binding, &registry));
    }

    #[test]
    fn cont699_source_plan_to_factor_count_witness_requires_exact_issued_dual_state() {
        let (context, registry, eq, _, left, right, model) = forest_setup();
        let join = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(right)),
            left_column: 0,
            right_column: 0,
            equivalence: eq,
        };
        let query = RelExpr::Group {
            input: Box::new(join),
            group_columns: vec![0],
            group_equivalences: vec![eq],
            aggregate: AggregateSpec::Count {
                result_equivalence: eq,
            },
        };
        let revision = RevisionId::new(69_901);
        let mut plan =
            MaterializedRelPlanState::build(&query, &model, &context, &registry).unwrap();
        plan.bind_revision(revision).unwrap();
        let (mut factor, stats) = RelObservationForest::build_with_stats(
            std::slice::from_ref(&query),
            &model,
            &context,
            &registry,
        )
        .unwrap();
        assert_eq!(stats.factor_workload_selected_owners, 1);
        factor.bind_revision(revision).unwrap();
        let witness = SourcePlanFactorCountWitness699::issue_from_pinned_source699(
            &plan, &factor, &model, &registry,
        )
        .unwrap();
        let independently_issued =
            RelCausalCapsule::capture_forest_root(Arc::new(factor.clone()), 0).unwrap();
        assert!(witness.certifies_recovered_factor699(&independently_issued, &registry));
        let normal_plan = RelCausalCapsule::capture(&plan).unwrap();
        assert!(
            !normal_plan.certifies_exact_shared_continuation691(&independently_issued, &registry,)
        );
        assert!(!witness.certifies_recovered_factor699(&normal_plan, &registry));
        assert!(witness.certifies_issued_plan_source700(&normal_plan, &model, &registry));
        assert!(
            !witness.certifies_issued_plan_source700(&independently_issued, &model, &registry,)
        );

        let mut foreign_input = model.clone();
        foreign_input
            .relations
            .get_mut(&right)
            .unwrap()
            .push(vec![Value::I64(90)]);
        assert_eq!(
            plan.output_value(&context, &registry).unwrap(),
            MaterializedRelPlanState::build(&query, &foreign_input, &context, &registry)
                .unwrap()
                .output_value(&context, &registry)
                .unwrap(),
            "unjoined foreign row leaves output identical",
        );
        assert!(
            SourcePlanFactorCountWitness699::issue_from_pinned_source699(
                &plan,
                &factor,
                &foreign_input,
                &registry,
            )
            .is_err()
        );
        assert!(!witness.certifies_issued_plan_source700(&normal_plan, &foreign_input, &registry,));
        let mut bad_owner = factor.clone();
        bad_owner.factor_owner_routes[0] = None;
        assert!(
            SourcePlanFactorCountWitness699::issue_from_pinned_source699(
                &plan, &bad_owner, &model, &registry,
            )
            .is_err()
        );
        let altered_owner = RelCausalCapsule::capture_forest_root(Arc::new(bad_owner), 0).unwrap();
        assert!(!witness.certifies_recovered_factor699(&altered_owner, &registry));
        let bad_epoch = independently_issued.with_source_issued_transition_epoch692(2);
        assert!(!witness.certifies_recovered_factor699(&bad_epoch, &registry));
        let mut bad_plan = plan.clone();
        bad_plan.transition_epoch += 1;
        assert!(
            SourcePlanFactorCountWitness699::issue_from_pinned_source699(
                &bad_plan, &factor, &model, &registry,
            )
            .is_err()
        );
        let mut other_context = context.clone();
        other_context.schema.revision = SchemaRevisionId::new(509);
        let mut other_factor = RelObservationForest::build(
            std::slice::from_ref(&query),
            &model,
            &other_context,
            &registry,
        )
        .unwrap();
        other_factor.bind_revision(revision).unwrap();
        assert!(
            SourcePlanFactorCountWitness699::issue_from_pinned_source699(
                &plan,
                &other_factor,
                &model,
                &registry,
            )
            .is_err()
        );
        let other_capsule =
            RelCausalCapsule::capture_forest_root(Arc::new(other_factor), 0).unwrap();
        assert!(!witness.certifies_recovered_factor699(&other_capsule, &registry));

        let forward = BTreeMap::from([(
            left,
            RelationDelta {
                inserted: vec![vec![Value::I64(2)]],
                removed: vec![],
                result_type: RelExpr::Scan(left).typecheck(&context, &registry).unwrap(),
            },
        )]);
        let (next_plan, plan_effect) = plan
            .candidate_from_relation_deltas_for_revision(
                RevisionId::new(69_902),
                &forward,
                &context,
                &registry,
            )
            .unwrap();
        let (next_factor, factor_effect) = factor
            .candidate_from_relation_deltas_for_revision(
                RevisionId::new(69_902),
                &forward,
                &context,
                &registry,
            )
            .unwrap();
        assert_eq!(factor_effect.len(), 1);
        assert_eq!(plan_effect, factor_effect[0]);
        assert_eq!(
            next_plan.output_value(&context, &registry).unwrap(),
            next_factor
                .root_output_value(0, &context, &registry)
                .unwrap()
        );
        let rewound = next_factor
            .rewind_certified_source_epoch(revision, &forward, &context, &registry)
            .unwrap();
        let rewound = RelCausalCapsule::capture_forest_root(Arc::new(rewound), 0)
            .unwrap()
            .with_source_issued_transition_epoch692(1);
        assert!(witness.certifies_recovered_factor699(&rewound, &registry));
    }

    #[test]
    fn cont699_plan_factor_count_signed_streams_commute_for_admitted_bag_histories() {
        let (context, registry, eq, _, left, right, mut model) = forest_setup();
        let query = RelExpr::Group {
            input: Box::new(RelExpr::JoinEq {
                left: Box::new(RelExpr::Scan(left)),
                right: Box::new(RelExpr::Scan(right)),
                left_column: 0,
                right_column: 0,
                equivalence: eq,
            }),
            group_columns: vec![0],
            group_equivalences: vec![eq],
            aggregate: AggregateSpec::Count {
                result_equivalence: eq,
            },
        };
        let revision = RevisionId::new(69_910);
        let mut plan =
            MaterializedRelPlanState::build(&query, &model, &context, &registry).unwrap();
        plan.bind_revision(revision).unwrap();
        let mut factor =
            RelObservationForest::build(std::slice::from_ref(&query), &model, &context, &registry)
                .unwrap();
        factor.bind_revision(revision).unwrap();
        let witness = SourcePlanFactorCountWitness699::issue_from_pinned_source699(
            &plan, &factor, &model, &registry,
        )
        .unwrap();
        let stream = [
            (left, vec![Value::I64(2)], true),
            (right, vec![Value::I64(2)], true),
            (left, vec![Value::I64(2)], false),
            (right, vec![Value::I64(2)], false),
            (right, vec![Value::I64(90)], true),
            (right, vec![Value::I64(90)], false),
        ];
        for (index, (relation, row, insert)) in stream.into_iter().enumerate() {
            let rows = model.relations.get_mut(&relation).unwrap();
            if insert {
                rows.push(row.clone());
            } else {
                let position = rows.iter().position(|candidate| *candidate == row).unwrap();
                rows.remove(position);
            }
            let next_revision = RevisionId::new(69_911 + index as u64);
            let delta = RelationDelta {
                inserted: if insert { vec![row.clone()] } else { vec![] },
                removed: if insert { vec![] } else { vec![row] },
                result_type: RelExpr::Scan(relation)
                    .typecheck(&context, &registry)
                    .unwrap(),
            };
            let changes = BTreeMap::from([(relation, delta)]);
            let (new_plan, plan_delta) = plan
                .candidate_from_relation_deltas_for_revision(
                    next_revision,
                    &changes,
                    &context,
                    &registry,
                )
                .unwrap();
            let (new_factor, factor_deltas) = factor
                .candidate_from_relation_deltas_for_revision(
                    next_revision,
                    &changes,
                    &context,
                    &registry,
                )
                .unwrap();
            assert_eq!(factor_deltas.len(), 1);
            assert_eq!(plan_delta, factor_deltas[0], "impact step {index}");
            assert_eq!(
                new_plan.output_value(&context, &registry).unwrap(),
                new_factor
                    .root_output_value(0, &context, &registry)
                    .unwrap(),
                "output step {index}"
            );
            let fresh =
                MaterializedRelPlanState::build(&query, &model, &context, &registry).unwrap();
            assert_eq!(
                new_plan.output_value(&context, &registry).unwrap(),
                fresh.output_value(&context, &registry).unwrap(),
                "source step {index}"
            );
            plan = new_plan;
            factor = new_factor;
        }
        let current = RelCausalCapsule::capture_forest_root(Arc::new(factor), 0).unwrap();
        assert!(!witness.certifies_recovered_factor699(&current, &registry));
    }

    #[test]
    fn cont698_independent_factorized_forest_source_continuation_is_exact_and_fail_closed() {
        let (context, registry, eq, _, left, right, model) = forest_setup();
        let join = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(right)),
            left_column: 0,
            right_column: 0,
            equivalence: eq,
        };
        let roots = [
            RelExpr::Group {
                input: Box::new(join.clone()),
                group_columns: vec![],
                group_equivalences: vec![],
                aggregate: AggregateSpec::Count {
                    result_equivalence: eq,
                },
            },
            RelExpr::Group {
                input: Box::new(join),
                group_columns: vec![0],
                group_equivalences: vec![eq],
                aggregate: AggregateSpec::Count {
                    result_equivalence: eq,
                },
            },
        ];
        let build = || {
            let (mut forest, stats) =
                RelObservationForest::build_with_stats(&roots, &model, &context, &registry)
                    .unwrap();
            assert!(stats.factor_workload_selected_owners > 0);
            assert!(forest.factor_nodes.len() > 0);
            forest.bind_revision(RevisionId::new(69_800)).unwrap();
            forest
        };
        let issued = build();
        let restored = build();
        assert!(!std::ptr::eq(&issued, &restored));
        for root in 0..roots.len() {
            let original =
                RelCausalCapsule::capture_forest_root(Arc::new(issued.clone()), root).unwrap();
            let independent =
                RelCausalCapsule::capture_forest_root(Arc::new(restored.clone()), root).unwrap();
            assert!(original.certifies_exact_shared_continuation691(&independent, &registry));
            assert!(independent.certifies_exact_shared_continuation691(&original, &registry));
            let mut ordinary =
                MaterializedRelPlanState::build(&roots[root], &model, &context, &registry).unwrap();
            ordinary.bind_revision(RevisionId::new(69_800)).unwrap();
            let ordinary = RelCausalCapsule::capture(&ordinary).unwrap();
            assert!(!ordinary.certifies_exact_shared_continuation691(&independent, &registry));
        }
        let issued = RelCausalCapsule::capture_forest_root(Arc::new(issued), 0).unwrap();
        let rejects = |broken: RelObservationForest| {
            let altered = RelCausalCapsule::capture_forest_root(Arc::new(broken), 0).unwrap();
            assert!(!issued.certifies_exact_shared_continuation691(&altered, &registry));
            assert!(!altered.certifies_exact_shared_continuation691(&issued, &registry));
        };
        let mut bad_epoch = restored.clone();
        bad_epoch.transition_epoch += 1;
        rejects(bad_epoch);
        let mut bad_owner = restored.clone();
        bad_owner.factor_owner_routes[0] = None;
        rejects(bad_owner);
        let mut bad_route = restored.clone();
        let owner = bad_route.factor_nodes[0];
        bad_route.fanout[owner] = Box::new([]);
        rejects(bad_route);
        let mut bad_dispatch = restored.clone();
        bad_dispatch.fanout_plans[owner].ordinary = Box::from([RelObservationForestEdge {
            node: owner,
            slot: ExecutionInputSlot::Unary,
        }]);
        rejects(bad_dispatch);
        let mut bad_input = restored.clone();
        let root = bad_input.roots[0];
        Arc::make_mut(&mut bad_input.cells.get_mut(root).unwrap()).inputs =
            RelObservationForestInputs::Source;
        rejects(bad_input);
        let mut bad_revision = restored.clone();
        bad_revision.root_revisions[0] = Some(RevisionId::new(69_799));
        rejects(bad_revision);
        let mut other_context = context.clone();
        other_context.schema.revision = SchemaRevisionId::new(501);
        let mut foreign_binding =
            RelObservationForest::build(&roots, &model, &other_context, &registry).unwrap();
        foreign_binding
            .bind_revision(RevisionId::new(69_800))
            .unwrap();
        assert_eq!(
            issued.observed_value683(&context, &registry).unwrap(),
            foreign_binding
                .root_output_value(0, &other_context, &registry)
                .unwrap(),
        );
        rejects(foreign_binding);
        let mut bad_program = restored.clone();
        let root = bad_program.roots[0];
        let cell = Arc::make_mut(bad_program.cells.get_mut(root).unwrap());
        if let FlatMaintainedRelPlanNodeKind::FactorProjection { program } =
            &mut Arc::make_mut(&mut cell.state).kind
        {
            *program = FactorProgram::compile(&roots[1], &context, &registry).unwrap();
        } else {
            panic!("expected factorized projection");
        }
        rejects(bad_program);

        let mut head_model = model.clone();
        head_model
            .relations
            .get_mut(&left)
            .unwrap()
            .push(vec![Value::I64(2)]);
        let mut head =
            RelObservationForest::build(&roots, &head_model, &context, &registry).unwrap();
        head.bind_revision(RevisionId::new(69_801)).unwrap();
        let forward = BTreeMap::from([(
            left,
            RelationDelta {
                inserted: vec![vec![Value::I64(2)]],
                removed: vec![],
                result_type: RelExpr::Scan(left).typecheck(&context, &registry).unwrap(),
            },
        )]);
        let restored_history = head
            .rewind_certified_source_epoch(RevisionId::new(69_800), &forward, &context, &registry)
            .unwrap();
        let recovered = RelCausalCapsule::capture_forest_root(Arc::new(restored_history), 0)
            .unwrap()
            .with_source_issued_transition_epoch692(issued.source_transition_epoch692());
        assert!(
            issued.certifies_exact_shared_continuation691(&recovered, &registry),
            "independent factor rebuild after authenticated inverse must match issued Γ"
        );
    }

    #[test]
    fn cont702_multiroot_count_source_issued_owner_and_noninitial_epoch() {
        let (context, registry, eq, _, left, right, model) = forest_setup();
        let join = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(right)),
            left_column: 0,
            right_column: 0,
            equivalence: eq,
        };
        let roots = [
            RelExpr::Group {
                input: Box::new(join.clone()),
                group_columns: vec![],
                group_equivalences: vec![],
                aggregate: AggregateSpec::Count {
                    result_equivalence: eq,
                },
            },
            RelExpr::Group {
                input: Box::new(join),
                group_columns: vec![0],
                group_equivalences: vec![eq],
                aggregate: AggregateSpec::Count {
                    result_equivalence: eq,
                },
            },
        ];
        let revision = RevisionId::new(70_201);
        let mut plans = roots
            .iter()
            .map(|root| {
                let mut plan =
                    MaterializedRelPlanState::build(root, &model, &context, &registry).unwrap();
                plan.bind_revision(revision).unwrap();
                plan
            })
            .collect::<Vec<_>>();
        let (mut forest, stats) =
            RelObservationForest::build_with_stats(&roots, &model, &context, &registry).unwrap();
        assert_eq!(stats.factor_workload_selected_owners, 1);
        forest.bind_revision(revision).unwrap();
        let mut witness = SourceMultiRootFactorCountWitness702::issue_from_pinned_source702(
            &plans, &forest, &model, &registry,
        )
        .unwrap();
        assert_eq!(witness.transition_epoch702(), 1);
        let initial_chain = witness.transition_chain703();
        assert_eq!(witness.initial_revision703(), revision);
        let image_at = |source: &kernel_model::FiniteModel, at: RevisionId| {
            [left, right]
                .into_iter()
                .map(|relation| {
                    let ty = RelExpr::Scan(relation)
                        .typecheck(&context, &registry)
                        .unwrap();
                    let mut masses = BTreeMap::<crate::CanonicalRowKey, u64>::new();
                    for row in &source.relations[&relation] {
                        let key = crate::canonical_row_key(
                            row,
                            relation_column_equivalences(&ty),
                            &context,
                            &registry,
                        )
                        .unwrap();
                        *masses.entry(key).or_default() += 1;
                    }
                    crate::SourceGammaSupportImage662 {
                        revision: at,
                        relation,
                        schema_revision: context.revision().schema,
                        environment_revision: context.revision().environment,
                        support: crate::SourceGammaSupportKind662::Historical {
                            classes: masses
                                .into_iter()
                                .map(|(key, mass)| {
                                    (
                                        kernel_semantics::encode_canonical_eq_key_tuple(
                                            key.as_ref(),
                                        ),
                                        mass,
                                    )
                                })
                                .collect(),
                        },
                    }
                })
                .collect::<Vec<_>>()
        };
        let initial_images = image_at(&model, revision);
        let mut chronological_steps = Vec::new();
        for root in 0..roots.len() {
            let original_plan = witness.capture_original_plan_root703(root).unwrap();
            assert!(witness.certifies_original_root_at_source703(
                &original_plan,
                root,
                &model,
                &registry,
            ));
            assert!(!witness.certifies_original_root_at_source703(
                &original_plan,
                1 - root,
                &model,
                &registry,
            ));
            let original =
                RelCausalCapsule::capture_forest_root(Arc::new(forest.clone()), root).unwrap();
            assert!(witness.certifies_recovered_root702(&original, root, &registry));
            assert!(!witness.certifies_recovered_root702(&original, 1 - root, &registry));
            let bad_epoch = original.with_source_issued_transition_epoch692(2);
            assert!(!witness.certifies_recovered_root702(&bad_epoch, root, &registry));
        }
        let mut corrupt = forest.clone();
        corrupt.factor_owner_routes[0] = None;
        assert!(
            SourceMultiRootFactorCountWitness702::issue_from_pinned_source702(
                &plans, &corrupt, &model, &registry,
            )
            .is_err()
        );
        let corrupt_root = RelCausalCapsule::capture_forest_root(Arc::new(corrupt), 0).unwrap();
        assert!(!witness.certifies_recovered_root702(&corrupt_root, 0, &registry));
        let mut changed_input = model.clone();
        changed_input
            .relations
            .get_mut(&right)
            .unwrap()
            .push(vec![Value::I64(999)]);
        assert_eq!(
            plans[0].output_value(&context, &registry).unwrap(),
            MaterializedRelPlanState::build(&roots[0], &changed_input, &context, &registry)
                .unwrap()
                .output_value(&context, &registry)
                .unwrap(),
        );
        assert!(
            SourceMultiRootFactorCountWitness702::issue_from_pinned_source702(
                &plans,
                &forest,
                &changed_input,
                &registry,
            )
            .is_err()
        );
        let mut altered_dispatch = forest.clone();
        let owner = altered_dispatch.factor_nodes[0];
        altered_dispatch.fanout[owner] = Box::new([]);
        assert!(
            SourceMultiRootFactorCountWitness702::issue_from_pinned_source702(
                &plans,
                &altered_dispatch,
                &model,
                &registry,
            )
            .is_err()
        );
        let altered_root =
            RelCausalCapsule::capture_forest_root(Arc::new(altered_dispatch), 0).unwrap();
        assert!(!witness.certifies_recovered_root702(&altered_root, 0, &registry));
        let mut independent_replay =
            RelObservationForest::build(&roots, &model, &context, &registry).unwrap();
        independent_replay.bind_revision(revision).unwrap();
        let mut next_model = model.clone();
        for (step, (relation, value, insert)) in [
            (left, 2, true),
            (right, 2, true),
            (left, 2, false),
            (right, 2, false),
        ]
        .into_iter()
        .enumerate()
        {
            let rows = next_model.relations.get_mut(&relation).unwrap();
            if insert {
                rows.push(vec![Value::I64(value)]);
            } else {
                let index = rows
                    .iter()
                    .position(|row| *row == vec![Value::I64(value)])
                    .unwrap();
                rows.remove(index);
            }
            let deltas = BTreeMap::from([(
                relation,
                RelationDelta {
                    inserted: if insert {
                        vec![vec![Value::I64(value)]]
                    } else {
                        vec![]
                    },
                    removed: if insert {
                        vec![]
                    } else {
                        vec![vec![Value::I64(value)]]
                    },
                    result_type: RelExpr::Scan(relation)
                        .typecheck(&context, &registry)
                        .unwrap(),
                },
            )]);
            let target_revision = RevisionId::new(revision.raw() + (step as u64) + 1);
            let advanced = witness
                .advance_from_pinned_transition702(target_revision, &deltas, &next_model, &registry)
                .unwrap();
            assert_eq!(advanced.transition_epoch702(), step as u64 + 2);
            chronological_steps.push((
                target_revision,
                deltas.clone(),
                image_at(&next_model, target_revision),
            ));
            let (independent, _) = independent_replay
                .candidate_from_relation_deltas_for_revision(
                    target_revision,
                    &deltas,
                    &context,
                    &registry,
                )
                .unwrap();
            for root in 0..roots.len() {
                let recovered =
                    RelCausalCapsule::capture_forest_root(Arc::new(independent.clone()), root)
                        .unwrap();
                assert!(advanced.certifies_recovered_root702(&recovered, root, &registry));
            }
            let mut corrupted_model = next_model.clone();
            corrupted_model
                .relations
                .get_mut(&right)
                .unwrap()
                .push(vec![Value::I64(999)]);
            assert!(
                witness
                    .advance_from_pinned_transition702(
                        target_revision,
                        &deltas,
                        &corrupted_model,
                        &registry,
                    )
                    .is_err()
            );
            witness = advanced;
            independent_replay = independent;
        }
        assert_eq!(witness.transition_epoch702(), 5);
        let chain_at_five = witness.transition_chain703();
        let mut alternative_model = model.clone();
        let mut alternative_steps = Vec::new();
        for (step, (relation, value, insert)) in [
            (left, 999, true),
            (right, 2, true),
            (left, 999, false),
            (right, 2, false),
        ]
        .into_iter()
        .enumerate()
        {
            let rows = alternative_model.relations.get_mut(&relation).unwrap();
            if insert {
                rows.push(vec![Value::I64(value)]);
            } else {
                let pos = rows
                    .iter()
                    .position(|row| *row == vec![Value::I64(value)])
                    .unwrap();
                rows.remove(pos);
            }
            let delta = RelationDelta {
                inserted: if insert {
                    vec![vec![Value::I64(value)]]
                } else {
                    vec![]
                },
                removed: if insert {
                    vec![]
                } else {
                    vec![vec![Value::I64(value)]]
                },
                result_type: RelExpr::Scan(relation)
                    .typecheck(&context, &registry)
                    .unwrap(),
            };
            let target = RevisionId::new(revision.raw() + step as u64 + 1);
            alternative_steps.push((
                target,
                BTreeMap::from([(relation, delta)]),
                image_at(&alternative_model, target),
            ));
        }
        assert_eq!(image_at(&alternative_model, revision), initial_images);
        let (alternate_chain, alternate_epoch) =
            SourceMultiRootFactorCountWitness702::replay_source_chain704(
                revision,
                &initial_images,
                &alternative_steps,
                &context,
                &registry,
            )
            .unwrap();
        assert_eq!(alternate_epoch, 5);
        assert_ne!(
            alternate_chain, chain_at_five,
            "distinct intermediate source history must not authenticate the same final masses"
        );
        let fresh_key = 90_702;
        for relation in [left, right] {
            next_model
                .relations
                .get_mut(&relation)
                .unwrap()
                .push(vec![Value::I64(fresh_key)]);
        }
        let simultaneous = [left, right]
            .into_iter()
            .map(|relation| {
                (
                    relation,
                    RelationDelta {
                        inserted: vec![vec![Value::I64(fresh_key)]],
                        removed: vec![],
                        result_type: RelExpr::Scan(relation)
                            .typecheck(&context, &registry)
                            .unwrap(),
                    },
                )
            })
            .collect::<BTreeMap<_, _>>();
        let final_revision = RevisionId::new(revision.raw() + 5);
        let simultaneous_witness = witness
            .advance_from_pinned_transition702(
                final_revision,
                &simultaneous,
                &next_model,
                &registry,
            )
            .unwrap();
        assert_eq!(simultaneous_witness.transition_epoch702(), 6);
        chronological_steps.push((
            final_revision,
            simultaneous.clone(),
            image_at(&next_model, final_revision),
        ));
        let (replayed, epoch) = SourceMultiRootFactorCountWitness702::replay_source_chain704(
            revision,
            &initial_images,
            &chronological_steps,
            &context,
            &registry,
        )
        .unwrap();
        assert_eq!(epoch, 6);
        assert_eq!(replayed, simultaneous_witness.transition_chain703());
        let mut altered_intermediate = chronological_steps.clone();
        altered_intermediate[0].2[0].revision = RevisionId::new(revision.raw() + 2);
        assert!(
            SourceMultiRootFactorCountWitness702::replay_source_chain704(
                revision,
                &initial_images,
                &altered_intermediate,
                &context,
                &registry,
            )
            .is_err()
        );
        let mut altered_history = chronological_steps.clone();
        altered_history[0].1.get_mut(&left).unwrap().inserted = vec![vec![Value::I64(999)]];
        assert!(
            SourceMultiRootFactorCountWitness702::replay_source_chain704(
                revision,
                &initial_images,
                &altered_history,
                &context,
                &registry,
            )
            .is_err()
        );
        let mut skipped = chronological_steps.clone();
        skipped.remove(0);
        assert!(
            SourceMultiRootFactorCountWitness702::replay_source_chain704(
                revision,
                &initial_images,
                &skipped,
                &context,
                &registry,
            )
            .is_err()
        );
        assert_ne!(simultaneous_witness.transition_chain703(), initial_chain);
        assert_eq!(simultaneous_witness.initial_revision703(), revision);
        assert_eq!(
            simultaneous_witness.source_revision703(),
            Some(final_revision)
        );
        for root in 0..roots.len() {
            let original = simultaneous_witness
                .capture_original_plan_root703(root)
                .unwrap();
            assert!(simultaneous_witness.certifies_original_root_at_source703(
                &original,
                root,
                &next_model,
                &registry,
            ));
            let mut altered_source = next_model.clone();
            altered_source
                .relations
                .get_mut(&right)
                .unwrap()
                .push(vec![Value::I64(999)]);
            assert!(!simultaneous_witness.certifies_original_root_at_source703(
                &original,
                root,
                &altered_source,
                &registry,
            ));
        }
        let (independent, effects) = independent_replay
            .candidate_from_relation_deltas_for_revision(
                final_revision,
                &simultaneous,
                &context,
                &registry,
            )
            .unwrap();
        assert_eq!(effects.len(), 2);
        for root in 0..roots.len() {
            let capsule =
                RelCausalCapsule::capture_forest_root(Arc::new(independent.clone()), root).unwrap();
            assert!(simultaneous_witness.certifies_recovered_root702(&capsule, root, &registry));
        }
        plans[0].transition_epoch = 2;
        assert!(
            SourceMultiRootFactorCountWitness702::issue_from_pinned_source702(
                &plans, &forest, &model, &registry,
            )
            .is_err()
        );
    }

    #[test]
    #[ignore = "explicit diagnostic replay cost; not a SQLite benchmark"]
    fn cont705_pfc2_replay_source_support_scaling_probe() {
        let (context, registry, _, _, left, right, _) = forest_setup();
        let base = RevisionId::new(1_705_500);
        let row_type = RelExpr::Scan(left).typecheck(&context, &registry).unwrap();
        let make_images = |model: &FiniteModel, revision| {
            [left, right]
                .into_iter()
                .map(|relation| {
                    let mut classes = BTreeMap::<Vec<u8>, u64>::new();
                    for row in &model.relations[&relation] {
                        let key = crate::canonical_row_key(
                            row,
                            relation_column_equivalences(&row_type),
                            &context,
                            &registry,
                        )
                        .unwrap();
                        *classes
                            .entry(kernel_semantics::encode_canonical_eq_key_tuple(
                                key.as_ref(),
                            ))
                            .or_default() += 1;
                    }
                    crate::SourceGammaSupportImage662 {
                        revision,
                        relation,
                        schema_revision: context.revision().schema,
                        environment_revision: context.revision().environment,
                        support: crate::SourceGammaSupportKind662::Historical {
                            classes: classes.into_iter().collect(),
                        },
                    }
                })
                .collect::<Vec<_>>()
        };
        for support in [64, 256, 1024] {
            let mut model = FiniteModel::default();
            for relation in [left, right] {
                model.relations.insert(
                    relation,
                    (0..support)
                        .map(|x| vec![Value::I64(x)])
                        .collect::<Vec<_>>(),
                );
            }
            let initial = make_images(&model, base);
            let mut steps = Vec::new();
            for i in 0..24 {
                let relation = if i % 2 == 0 { left } else { right };
                let row = vec![Value::I64(20_000 + i)];
                model
                    .relations
                    .get_mut(&relation)
                    .unwrap()
                    .push(row.clone());
                let revision = RevisionId::new(base.raw() + 1 + i as u64);
                let delta = RelationDelta {
                    inserted: vec![row],
                    removed: vec![],
                    result_type: row_type.clone(),
                };
                steps.push((
                    revision,
                    BTreeMap::from([(relation, delta)]),
                    make_images(&model, revision),
                ));
            }
            let mut samples = Vec::new();
            for _ in 0..5 {
                let started = std::time::Instant::now();
                let (hash, epoch) = SourceMultiRootFactorCountWitness702::replay_source_chain704(
                    base, &initial, &steps, &context, &registry,
                )
                .unwrap();
                std::hint::black_box(hash);
                assert_eq!(epoch, 25);
                samples.push(started.elapsed().as_micros());
            }
            samples.sort();
            eprintln!(
                "CONT705 PFC2 replay support={support} transitions=24 median_us={}",
                samples[2]
            );
        }
    }

    #[test]
    fn cont705_shared_three_way_count_exact_sum_chronological_witness() {
        let key = SemanticId::new(1_705_010);
        let float_eq = SemanticId::new(1_705_011);
        let relations = [
            SemanticId::new(1_705_020),
            SemanticId::new(1_705_021),
            SemanticId::new(1_705_022),
        ];
        let mut registry = SemanticRegistry::default();
        let key_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let float_digest = registry.install_equivalence(EquivalenceModule::F64Bitwise);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1_705));
        environment.pin_module(key, key_digest);
        environment.pin_module(float_eq, float_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(1_705));
        for (i, relation) in relations.iter().enumerate() {
            schema
                .define_relation(RelationDef {
                    id: *relation,
                    columns: if i == 0 {
                        vec![
                            TypeExpr::Scalar(ScalarType::I64),
                            TypeExpr::Scalar(ScalarType::I64),
                            TypeExpr::Scalar(ScalarType::F64),
                        ]
                    } else {
                        vec![
                            TypeExpr::Scalar(ScalarType::I64),
                            TypeExpr::Scalar(ScalarType::I64),
                        ]
                    },
                    semantics: RelationSemantics::Bag {
                        column_equivalences: if i == 0 {
                            vec![key, key, float_eq]
                        } else {
                            vec![key, key]
                        },
                    },
                })
                .unwrap();
        }
        let context = SemanticContext {
            schema,
            environment,
        };
        let mut model = FiniteModel::default();
        model.relations.insert(
            relations[0],
            vec![
                vec![
                    Value::I64(0),
                    Value::I64(10),
                    Value::F64Bits(1.5_f64.to_bits()),
                ],
                vec![
                    Value::I64(1),
                    Value::I64(10),
                    Value::F64Bits(2.0_f64.to_bits()),
                ],
                vec![
                    Value::I64(2),
                    Value::I64(11),
                    Value::F64Bits((-0.5_f64).to_bits()),
                ],
            ],
        );
        model.relations.insert(
            relations[1],
            vec![
                vec![Value::I64(10), Value::I64(20)],
                vec![Value::I64(10), Value::I64(21)],
                vec![Value::I64(11), Value::I64(20)],
            ],
        );
        model.relations.insert(
            relations[2],
            vec![
                vec![Value::I64(20), Value::I64(30)],
                vec![Value::I64(21), Value::I64(31)],
            ],
        );
        let joined = RelExpr::JoinEq {
            left: Box::new(RelExpr::JoinEq {
                left: Box::new(RelExpr::Scan(relations[0])),
                right: Box::new(RelExpr::Scan(relations[1])),
                left_column: 1,
                right_column: 0,
                equivalence: key,
            }),
            right: Box::new(RelExpr::Scan(relations[2])),
            left_column: 4,
            right_column: 0,
            equivalence: key,
        };
        let roots = [
            RelExpr::Group {
                input: Box::new(joined.clone()),
                group_columns: vec![1],
                group_equivalences: vec![key],
                aggregate: AggregateSpec::Count {
                    result_equivalence: key,
                },
            },
            RelExpr::Group {
                input: Box::new(joined),
                group_columns: vec![1],
                group_equivalences: vec![key],
                aggregate: AggregateSpec::ExactF64Sum {
                    value_column: 2,
                    result_equivalence: float_eq,
                },
            },
        ];
        let revision = RevisionId::new(1_705_100);
        let plans = roots
            .iter()
            .map(|query| {
                let mut plan =
                    MaterializedRelPlanState::build(query, &model, &context, &registry).unwrap();
                plan.bind_revision(revision).unwrap();
                plan
            })
            .collect::<Vec<_>>();
        let (mut forest, stats) =
            RelObservationForest::build_with_stats(&roots, &model, &context, &registry).unwrap();
        assert_eq!(stats.factor_workload_selected_owners, 1);
        forest.bind_revision(revision).unwrap();
        let original = model.clone();
        let images = |source: &FiniteModel, at: RevisionId| {
            relations
                .iter()
                .map(|relation| {
                    let ty = RelExpr::Scan(*relation)
                        .typecheck(&context, &registry)
                        .unwrap();
                    let equivalences = relation_column_equivalences(&ty);
                    let mut classes = BTreeMap::<Vec<u8>, u64>::new();
                    for row in &source.relations[relation] {
                        let key = crate::canonical_row_key(row, equivalences, &context, &registry)
                            .unwrap();
                        let encoded = kernel_semantics::encode_canonical_eq_key_tuple(&key);
                        *classes.entry(encoded).or_default() += 1;
                    }
                    crate::SourceGammaSupportImage662 {
                        revision: at,
                        relation: *relation,
                        schema_revision: context.revision().schema,
                        environment_revision: context.revision().environment,
                        support: crate::SourceGammaSupportKind662::Historical {
                            classes: classes.into_iter().collect(),
                        },
                    }
                })
                .collect::<Vec<_>>()
        };
        let initial_images = images(&model, revision);
        let mut history706 = Vec::new();
        let mut witness = SourceCountExactSumFactorWitness705::issue_from_pinned_source705(
            &plans, &forest, &model, &registry,
        )
        .unwrap();
        let mut damaged = forest.clone();
        damaged.fanout[damaged.factor_nodes[0]] = Box::new([]);
        assert!(
            SourceCountExactSumFactorWitness705::issue_from_pinned_source705(
                &plans, &damaged, &model, &registry,
            )
            .is_err()
        );
        let root = RelCausalCapsule::capture_forest_root(Arc::new(damaged), 0).unwrap();
        assert!(!witness.certifies_recovered_root705(&root, 0, &registry));
        let mut unrelated = model.clone();
        unrelated
            .relations
            .get_mut(&relations[2])
            .unwrap()
            .push(vec![Value::I64(999), Value::I64(2)]);
        assert!(
            SourceCountExactSumFactorWitness705::issue_from_pinned_source705(
                &plans, &forest, &unrelated, &registry,
            )
            .is_err()
        );
        let mut independent = forest;
        let changes = [
            (
                relations[0],
                vec![
                    Value::I64(5),
                    Value::I64(10),
                    Value::F64Bits(3.0_f64.to_bits()),
                ],
                true,
            ),
            (relations[2], vec![Value::I64(20), Value::I64(30)], true),
            (
                relations[0],
                vec![
                    Value::I64(5),
                    Value::I64(10),
                    Value::F64Bits(3.0_f64.to_bits()),
                ],
                false,
            ),
            (relations[2], vec![Value::I64(20), Value::I64(30)], false),
        ];
        for (step, (relation, row, inserted)) in changes.into_iter().enumerate() {
            let rows = model.relations.get_mut(&relation).unwrap();
            if inserted {
                rows.push(row.clone());
            } else {
                let i = rows.iter().position(|existing| *existing == row).unwrap();
                rows.remove(i);
            }
            let revision = RevisionId::new(revision.raw() + step as u64 + 1);
            let delta = BTreeMap::from([(
                relation,
                RelationDelta {
                    inserted: if inserted { vec![row.clone()] } else { vec![] },
                    removed: if inserted { vec![] } else { vec![row] },
                    result_type: RelExpr::Scan(relation)
                        .typecheck(&context, &registry)
                        .unwrap(),
                },
            )]);
            history706.push((revision, delta.clone(), images(&model, revision)));
            let next = witness
                .advance_pinned705(revision, &delta, &model, &registry)
                .unwrap();
            let (replayed, _) = independent
                .candidate_from_relation_deltas_for_revision(revision, &delta, &context, &registry)
                .unwrap();
            for root in 0..2 {
                let capsule =
                    RelCausalCapsule::capture_forest_root(Arc::new(replayed.clone()), root)
                        .unwrap();
                assert!(next.certifies_recovered_root705(&capsule, root, &registry));
            }
            independent = replayed;
            witness = next;
        }
        for relation in relations {
            let mut actual = model.relations[&relation]
                .iter()
                .map(|row| format!("{row:?}"))
                .collect::<Vec<_>>();
            let mut expected = original.relations[&relation]
                .iter()
                .map(|row| format!("{row:?}"))
                .collect::<Vec<_>>();
            actual.sort();
            expected.sort();
            assert_eq!(actual, expected);
        }
        let triple_rows = [
            vec![
                Value::I64(6),
                Value::I64(12),
                Value::F64Bits(4.5_f64.to_bits()),
            ],
            vec![Value::I64(12), Value::I64(25)],
            vec![Value::I64(25), Value::I64(35)],
        ];
        let triple = relations
            .into_iter()
            .zip(triple_rows)
            .map(|(relation, row)| {
                model
                    .relations
                    .get_mut(&relation)
                    .unwrap()
                    .push(row.clone());
                (
                    relation,
                    RelationDelta {
                        inserted: vec![row],
                        removed: vec![],
                        result_type: RelExpr::Scan(relation)
                            .typecheck(&context, &registry)
                            .unwrap(),
                    },
                )
            })
            .collect::<BTreeMap<_, _>>();
        let next_revision = RevisionId::new(revision.raw() + 5);
        history706.push((next_revision, triple.clone(), images(&model, next_revision)));
        let advanced = witness
            .advance_pinned705(next_revision, &triple, &model, &registry)
            .unwrap();
        let (replayed, _) = independent
            .candidate_from_relation_deltas_for_revision(
                next_revision,
                &triple,
                &context,
                &registry,
            )
            .unwrap();
        for root in 0..2 {
            let recovered =
                RelCausalCapsule::capture_forest_root(Arc::new(replayed.clone()), root).unwrap();
            assert!(advanced.certifies_recovered_root705(&recovered, root, &registry));
        }
        let wrong_revision = advanced.advance_pinned705(next_revision, &triple, &model, &registry);
        assert!(wrong_revision.is_err());
        let replayed =
            SourceCountExactSumFactorWitness705::replay_authenticated_operator_history706(
                &roots,
                revision,
                &initial_images,
                &history706,
                &context,
                &registry,
            )
            .unwrap();
        assert_eq!(replayed.source_epoch706(), (Some(next_revision), 6));
        assert_eq!(replayed.chain_identity706(), advanced.chain_identity706());
        let mut alternative = history706.clone();
        let first_insert = alternative[0].1.clone();
        let second_insert = alternative[1].1.clone();
        let mut swapped_source = original.clone();
        for (index, delta) in [second_insert, first_insert].into_iter().enumerate() {
            for (relation, change) in &delta {
                for inserted in &change.inserted {
                    swapped_source
                        .relations
                        .get_mut(relation)
                        .unwrap()
                        .push(inserted.clone());
                }
            }
            alternative[index].1 = delta;
            alternative[index].2 = images(&swapped_source, alternative[index].0);
        }
        let swapped =
            SourceCountExactSumFactorWitness705::replay_authenticated_operator_history706(
                &roots,
                revision,
                &initial_images,
                &alternative,
                &context,
                &registry,
            )
            .unwrap();
        assert_eq!(swapped.source_epoch706(), replayed.source_epoch706());
        assert_ne!(swapped.chain_identity706(), replayed.chain_identity706());
        let mut damaged_history = history706.clone();
        if let crate::SourceGammaSupportKind662::Historical { classes } =
            &mut damaged_history[1].2[0].support
        {
            classes[0].1 += 1;
        }
        assert!(
            SourceCountExactSumFactorWitness705::replay_authenticated_operator_history706(
                &roots,
                revision,
                &initial_images,
                &damaged_history,
                &context,
                &registry,
            )
            .is_err()
        );
        let mut damaged_measure = history706.clone();
        let first = damaged_measure[0].1.get_mut(&relations[0]).unwrap();
        first.inserted[0][2] = Value::F64Bits(99.0_f64.to_bits());
        assert!(
            SourceCountExactSumFactorWitness705::replay_authenticated_operator_history706(
                &roots,
                revision,
                &initial_images,
                &damaged_measure,
                &context,
                &registry,
            )
            .is_err()
        );
        let mut wrong_epoch = history706.clone();
        wrong_epoch[2].0 = wrong_epoch[1].0;
        assert!(
            SourceCountExactSumFactorWitness705::replay_authenticated_operator_history706(
                &roots,
                revision,
                &initial_images,
                &wrong_epoch,
                &context,
                &registry,
            )
            .is_err()
        );
    }

    #[test]
    fn p491_shared_forest_capsules_plan_causal_impact_once_per_snapshot() {
        let (context, registry, eq, _, left, _, model) = forest_setup();
        let shared = RelExpr::Scan(left);
        let roots = vec![
            RelExpr::FilterEqConst {
                input: Box::new(shared.clone()),
                column: 0,
                value: Value::I64(2),
                equivalence: eq,
            },
            RelExpr::FilterEqConst {
                input: Box::new(shared),
                column: 0,
                value: Value::I64(3),
                equivalence: eq,
            },
        ];
        let mut forest = RelObservationForest::build(&roots, &model, &context, &registry).unwrap();
        forest.bind_revision(RevisionId::new(0)).unwrap();
        let forest = Arc::new(forest);
        let first = RelCausalCapsule::capture_forest_root(Arc::clone(&forest), 0).unwrap();
        let second = RelCausalCapsule::capture_forest_root(Arc::clone(&forest), 1).unwrap();
        let delta = RelationDelta {
            inserted: vec![vec![Value::I64(2)]],
            removed: Vec::new(),
            result_type: RelExpr::Scan(left).typecheck(&context, &registry).unwrap(),
        };
        let deltas = BTreeMap::from([(left, delta)]);
        let individual = vec![
            first
                .impact_relation_deltas(&deltas, &context, &registry)
                .unwrap(),
            second
                .impact_relation_deltas(&deltas, &context, &registry)
                .unwrap(),
        ];
        let (batched, plans) = RelCausalCapsule::impact_many_relation_deltas_with_stats(
            &[&first, &second],
            &deltas,
            &context,
            &registry,
        )
        .unwrap();
        assert_eq!(batched, individual);
        assert_eq!(
            plans, 1,
            "shared forest must be planned once for both roots"
        );
        let independent = roots
            .iter()
            .map(|query| {
                let mut state =
                    MaterializedRelPlanState::build(query, &model, &context, &registry).unwrap();
                state.bind_revision(RevisionId::new(0)).unwrap();
                RelCausalCapsule::capture(&state).unwrap()
            })
            .collect::<Vec<_>>();
        let (separate_impacts, separate_plans) =
            RelCausalCapsule::impact_many_relation_deltas_with_stats(
                &[&independent[0], &independent[1]],
                &deltas,
                &context,
                &registry,
            )
            .unwrap();
        assert_eq!(separate_impacts, batched);
        assert_eq!(separate_plans, 2);
    }

    #[test]
    fn maintained_plan_arena_path_copy_preserves_untouched_node_arcs() {
        let (context, registry, text_eq, relation, _) = setup();
        let query = RelExpr::FilterEqConst {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            value: Value::Text("ALPHA".into()),
            equivalence: text_eq,
        };
        let mut model = FiniteModel::default();
        model.relations.insert(
            relation,
            vec![
                vec![Value::Text("Alpha".into()), Value::I64(1)],
                vec![Value::Text("Beta".into()), Value::I64(2)],
            ],
        );
        let state = MaterializedRelPlanState::build(&query, &model, &context, &registry).unwrap();
        assert_eq!(state.test_arena_len(), 2);
        let mut candidate = state.clone();
        let delta = RelationDelta {
            inserted: vec![vec![Value::Text("Gamma".into()), Value::I64(3)]],
            removed: Vec::new(),
            result_type: RelExpr::Scan(relation)
                .typecheck(&context, &registry)
                .unwrap(),
        };
        candidate
            .apply_relation_deltas(&BTreeMap::from([(relation, delta)]), &context, &registry)
            .unwrap();

        assert!(!state.test_arena_shares_storage_with(&candidate));
        assert_eq!(state.test_node_arc_shared_with(&candidate, 0), Some(false));
        assert_eq!(
            state.test_node_arc_shared_with(&candidate, 1),
            Some(true),
            "immutable filter node must stay physically shared after scan-only commit"
        );
    }

    #[test]
    fn execgraph_patch_transport_is_sparse_across_large_unaffected_branch() {
        fn balanced_difference(relation: SemanticId, depth: usize) -> RelExpr {
            if depth == 0 {
                return RelExpr::Scan(relation);
            }
            RelExpr::Difference {
                left: Box::new(balanced_difference(relation, depth - 1)),
                right: Box::new(balanced_difference(relation, depth - 1)),
            }
        }

        let (context, registry, _, left, right) = setup();
        let query = RelExpr::Difference {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(balanced_difference(right, 5)),
        };
        let mut model = FiniteModel::default();
        model
            .relations
            .insert(left, vec![vec![Value::Text("Alpha".into()), Value::I64(1)]]);
        model.relations.insert(right, Vec::new());
        let state = MaterializedRelPlanState::build(&query, &model, &context, &registry).unwrap();
        let deltas = BTreeMap::from([(
            left,
            RelationDelta {
                inserted: vec![vec![Value::Text("Beta".into()), Value::I64(2)]],
                removed: Vec::new(),
                result_type: RelExpr::Scan(left).typecheck(&context, &registry).unwrap(),
            },
        )]);

        let (patch_count, patch_nodes, graph_nodes) = state
            .test_execgraph_sparse_patch_shape(&deltas, &context, &registry)
            .unwrap();
        assert_eq!(graph_nodes, 65);
        assert_eq!(patch_count, 2);
        assert_eq!(patch_nodes.first().copied(), Some(0));
        assert_eq!(patch_nodes.last().copied(), Some(64));
    }

    #[test]
    fn scan_payload_path_copies_rows_under_reader_snapshot() {
        let (context, registry, _, relation, _) = setup();
        let rows = (0_i64..1_024)
            .map(|value| vec![Value::Text(format!("k{value}").into()), Value::I64(value)])
            .collect::<Vec<_>>();
        let mut model = FiniteModel::default();
        model.relations.insert(relation, rows);
        let query = RelExpr::Scan(relation);
        let state = MaterializedRelPlanState::build(&query, &model, &context, &registry).unwrap();
        let mut next = state.clone();

        assert_eq!(state.test_scan_value_sharing_with(&next, 0), Some(true));

        next.apply_relation_deltas(
            &BTreeMap::from([(
                relation,
                RelationDelta {
                    inserted: vec![vec![Value::Text("replacement".into()), Value::I64(2_000)]],
                    removed: vec![vec![Value::Text("k0".into()), Value::I64(0)]],
                    result_type: query.typecheck(&context, &registry).unwrap(),
                },
            )]),
            &context,
            &registry,
        )
        .unwrap();

        assert_eq!(state.test_scan_value_sharing_with(&next, 0), Some(false));
        assert_eq!(
            state.test_scan_value_page_sharing_with(&next, 0, 512),
            Some(true),
            "untouched middle scan page must remain physically shared"
        );
        assert_eq!(state.test_scan_value_len(0), Some(1_024));
        assert_eq!(next.test_scan_value_len(0), Some(1_024));
        assert_eq!(
            state.output_value(&context, &registry).unwrap().rows()[0][1],
            Value::I64(0)
        );
        assert!(
            next.output_value(&context, &registry)
                .unwrap()
                .rows()
                .iter()
                .any(|row| row[1] == Value::I64(2_000))
        );
    }

    #[test]
    fn set_support_payload_path_copies_under_reader_snapshot() {
        let (context, registry, text_eq, left, _) = setup();
        let i64_eq = SemanticId::new(101);
        let rows = (0_i64..1_024)
            .map(|value| vec![Value::Text(format!("k{value}").into()), Value::I64(value)])
            .collect::<Vec<_>>();
        let mut model = FiniteModel::default();
        model.relations.insert(left, rows);
        let query = RelExpr::Distinct {
            input: Box::new(RelExpr::Scan(left)),
            column_equivalences: vec![text_eq, i64_eq],
        };
        let state = MaterializedRelPlanState::build(&query, &model, &context, &registry).unwrap();
        let mut next = state.clone();
        assert_eq!(
            state.test_distinct_support_sharing_with(&next),
            Some((true, true))
        );
        next.apply_relation_deltas(
            &BTreeMap::from([(
                left,
                RelationDelta {
                    inserted: vec![vec![Value::Text("new".into()), Value::I64(9_999)]],
                    removed: Vec::new(),
                    result_type: RelExpr::Scan(left).typecheck(&context, &registry).unwrap(),
                },
            )]),
            &context,
            &registry,
        )
        .unwrap();
        assert_eq!(
            state.test_distinct_support_sharing_with(&next),
            Some((false, false))
        );
    }

    #[test]
    fn blocker_payload_path_copies_under_reader_snapshot() {
        let (context, registry, _, left, right) = setup();
        let rows = (0_i64..1_024)
            .map(|value| vec![Value::Text(format!("k{value}").into()), Value::I64(value)])
            .collect::<Vec<_>>();
        let mut model = FiniteModel::default();
        model.relations.insert(left, rows);
        model.relations.insert(right, Vec::new());
        let query = RelExpr::Difference {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(right)),
        };
        let state = MaterializedRelPlanState::build(&query, &model, &context, &registry).unwrap();
        let mut next = state.clone();
        assert_eq!(state.test_blocker_storage_sharing_with(&next), Some(true));
        next.apply_relation_deltas(
            &BTreeMap::from([(
                left,
                RelationDelta {
                    inserted: vec![vec![Value::Text("blocker-new".into()), Value::I64(10_000)]],
                    removed: Vec::new(),
                    result_type: RelExpr::Scan(left).typecheck(&context, &registry).unwrap(),
                },
            )]),
            &context,
            &registry,
        )
        .unwrap();
        assert_eq!(state.test_blocker_storage_sharing_with(&next), Some(false));
    }

    #[test]
    fn generic_group_payload_path_copies_under_reader_snapshot() {
        let (context, registry, text_eq, left, _) = setup();
        let i64_eq = SemanticId::new(101);
        let rows = (0_i64..1_024)
            .map(|value| vec![Value::Text(format!("k{value}").into()), Value::I64(value)])
            .collect::<Vec<_>>();
        let mut model = FiniteModel::default();
        model.relations.insert(left, rows);
        let query = RelExpr::Group {
            input: Box::new(RelExpr::Scan(left)),
            group_columns: vec![0],
            group_equivalences: vec![text_eq],
            aggregate: AggregateSpec::Count {
                result_equivalence: i64_eq,
            },
        };
        let state = MaterializedRelPlanState::build(&query, &model, &context, &registry).unwrap();
        let mut next = state.clone();
        assert_eq!(
            state.test_group_storage_sharing_with(&next),
            Some((true, true))
        );
        next.apply_relation_deltas(
            &BTreeMap::from([(
                left,
                RelationDelta {
                    inserted: vec![vec![Value::Text("group-new".into()), Value::I64(10_001)]],
                    removed: Vec::new(),
                    result_type: RelExpr::Scan(left).typecheck(&context, &registry).unwrap(),
                },
            )]),
            &context,
            &registry,
        )
        .unwrap();
        assert_eq!(
            state.test_group_storage_sharing_with(&next),
            Some((false, false))
        );
    }

    #[cfg(not(debug_assertions))]
    #[test]
    fn release_maintained_plan_is_direct_flat_arena() {
        let (context, registry, _, relation, _) = setup();
        let query = RelExpr::Project {
            input: Box::new(RelExpr::Scan(relation)),
            columns: vec![0],
        };
        let mut model = FiniteModel::default();
        model.relations.insert(
            relation,
            vec![vec![Value::Text("Alpha".into()), Value::I64(1)]],
        );
        let state = MaterializedRelPlanState::build(&query, &model, &context, &registry).unwrap();
        let (arena_len, has_typed_metadata) = state.test_compiled_graph_shape();
        assert_eq!(state.test_arena_len(), arena_len);
        assert!(has_typed_metadata);
    }

    #[test]
    fn attach_storage_rows_validates_before_cow_commit_and_is_failure_atomic() {
        let (context, registry, text_eq, relation, _) = setup();
        let i64_eq = SemanticId::new(101);
        let alpha = vec![Value::Text("Alpha".into()), Value::I64(1)];
        let beta = vec![Value::Text("Beta".into()), Value::I64(2)];
        let mut model = FiniteModel::default();
        model
            .relations
            .insert(relation, vec![alpha.clone(), beta.clone()]);
        let query = RelExpr::Distinct {
            input: Box::new(RelExpr::Scan(relation)),
            column_equivalences: vec![text_eq, i64_eq],
        };
        let mut state =
            MaterializedRelPlanState::build(&query, &model, &context, &registry).unwrap();
        let before = state.clone();
        let epoch = state.transition_epoch();
        let handles = [
            kernel_types::StableRowHandle {
                slot: 0,
                generation: 0,
            },
            kernel_types::StableRowHandle {
                slot: 1,
                generation: 0,
            },
        ];

        assert_eq!(
            state.attach_storage_rows(
                relation,
                &[(handles[0], beta.clone()), (handles[1], alpha.clone())],
            ),
            Err(RelQueryError::InconsistentIncrementalDelta)
        );
        assert_eq!(state, before);
        assert_eq!(state.transition_epoch(), epoch);
        assert!(state.test_arena_shares_storage_with(&before));
        assert_eq!(
            state.attach_storage_rows(SemanticId::new(999_999), &[]),
            Err(RelQueryError::UnknownRelation(SemanticId::new(999_999)))
        );
        assert_eq!(state.transition_epoch(), epoch);

        state
            .attach_storage_rows(relation, &[(handles[0], alpha), (handles[1], beta)])
            .unwrap();
        assert_eq!(state.transition_epoch(), epoch + 1);
        assert!(!state.test_arena_shares_storage_with(&before));
        assert_eq!(
            before.output_value(&context, &registry).unwrap(),
            state.output_value(&context, &registry).unwrap()
        );
    }

    #[test]
    fn cont711_noninjective_source_quotient_masses_chronology_and_fail_closed_graph() {
        let (context, registry, _, left, right) = setup();
        let relations = [left, right].into_iter().collect::<BTreeSet<_>>();
        let initial_revision = RevisionId::new(711_000);
        let row = |text: &str| vec![Value::Text(text.into()), Value::I64(7)];
        let make_images = |revision: RevisionId, left_rows: &[Vec<Value>]| {
            [left, right]
                .into_iter()
                .map(|relation| {
                    let ty = RelExpr::Scan(relation)
                        .typecheck(&context, &registry)
                        .unwrap();
                    let mut counts = BTreeMap::<crate::CanonicalRowKey, u64>::new();
                    let rows = if relation == left { left_rows } else { &[] };
                    for row in rows {
                        let key = crate::canonical_row_key(
                            row,
                            relation_column_equivalences(&ty),
                            &context,
                            &registry,
                        )
                        .unwrap();
                        *counts.entry(key).or_default() += 1;
                    }
                    let mut classes = counts
                        .into_iter()
                        .map(|(key, mass)| {
                            (
                                kernel_semantics::encode_canonical_eq_key_tuple(key.as_ref()),
                                mass,
                            )
                        })
                        .collect::<Vec<_>>();
                    classes.sort_by(|a, b| a.0.cmp(&b.0));
                    crate::SourceGammaSupportImage662 {
                        revision,
                        relation,
                        schema_revision: context.revision().schema,
                        environment_revision: context.revision().environment,
                        support: crate::SourceGammaSupportKind662::Historical { classes },
                    }
                })
                .collect::<Vec<_>>()
        };
        let first = make_images(initial_revision, &[row("AlPhA")]);
        let change = |removed: &[&str], inserted: &[&str]| {
            let mut deltas = BTreeMap::new();
            deltas.insert(
                left,
                RelationDelta {
                    removed: removed.iter().map(|s| row(s)).collect(),
                    inserted: inserted.iter().map(|s| row(s)).collect(),
                    result_type: RelExpr::Scan(left).typecheck(&context, &registry).unwrap(),
                },
            );
            deltas
        };
        let r1 = RevisionId::new(initial_revision.raw() + 1);
        let r2 = RevisionId::new(initial_revision.raw() + 2);
        let r3 = RevisionId::new(initial_revision.raw() + 3);
        let steps = vec![
            (
                r1,
                change(&[], &["alpha"]),
                make_images(r1, &[row("AlPhA"), row("alpha")]),
            ),
            (
                r2,
                change(&["ALPHA"], &[]),
                make_images(r2, &[row("alpha")]),
            ),
            (
                r3,
                change(&["alpha"], &["aLpHa"]),
                make_images(r3, &[row("aLpHa")]),
            ),
        ];
        let certificate = SourceQuotientMassReplay711::replay(
            &relations,
            initial_revision,
            &first,
            &steps,
            &context,
            &registry,
        )
        .unwrap();
        assert_eq!(certificate.revision(), r3);
        assert_eq!(certificate.verified_steps(), 3);
        assert_eq!(certificate.masses()[&left].values().sum::<u64>(), 1);
        let mut current_first = first.clone();
        if let crate::SourceGammaSupportKind662::Historical { classes } = &current_first[0].support
        {
            let keys = classes
                .iter()
                .map(|(key, _)| {
                    (
                        key.clone(),
                        vec![kernel_types::StableRowHandle {
                            slot: 0,
                            generation: 0,
                        }],
                    )
                })
                .collect();
            current_first[0].support = crate::SourceGammaSupportKind662::Current {
                next_occurrence_slot: 1,
                classes: keys,
            };
        }
        assert_eq!(
            SourceQuotientMassReplay711::replay(
                &relations,
                initial_revision,
                &current_first,
                &steps,
                &context,
                &registry,
            )
            .unwrap(),
            certificate,
            "current and compact historical supports must share a quotient chronology"
        );
        let alternative = vec![
            (
                r1,
                change(&["AlPhA"], &["alpha"]),
                make_images(r1, &[row("alpha")]),
            ),
            (
                r2,
                change(&["alpha"], &["AlPhA"]),
                make_images(r2, &[row("AlPhA")]),
            ),
            (
                r3,
                change(&["AlPhA"], &["alpha"]),
                make_images(r3, &[row("alpha")]),
            ),
        ];
        let other = SourceQuotientMassReplay711::replay(
            &relations,
            initial_revision,
            &first,
            &alternative,
            &context,
            &registry,
        )
        .unwrap();
        assert_eq!(certificate.masses(), other.masses());
        assert_ne!(certificate.chronology_digest(), other.chronology_digest());
        let mut forged = steps.clone();
        if let crate::SourceGammaSupportKind662::Historical { classes } =
            &mut forged[1].2[0].support
        {
            classes[0].1 += 1;
        }
        assert!(
            SourceQuotientMassReplay711::replay(
                &relations,
                initial_revision,
                &first,
                &forged,
                &context,
                &registry,
            )
            .is_err()
        );
        let mut insufficient = steps.clone();
        insufficient[0].1 = change(&["AlPhA", "alpha"], &[]);
        assert!(
            SourceQuotientMassReplay711::replay(
                &relations,
                initial_revision,
                &first,
                &insufficient,
                &context,
                &registry,
            )
            .is_err()
        );
        let mut malformed = first.clone();
        if let crate::SourceGammaSupportKind662::Historical { classes } = &mut malformed[0].support
        {
            classes[0].0 = kernel_semantics::encode_canonical_eq_key_tuple(&[
                kernel_semantics::CanonicalEqKey::TextExact("alpha".into()),
                kernel_semantics::CanonicalEqKey::I64(7),
            ]);
        }
        assert!(
            SourceQuotientMassReplay711::replay(
                &relations,
                initial_revision,
                &malformed,
                &steps,
                &context,
                &registry,
            )
            .is_err()
        );
        assert!(
            SourceTypedGraphReplay710::replay(
                &[RelExpr::Scan(left)],
                initial_revision,
                &first,
                &steps,
                &context,
                &registry,
            )
            .is_err(),
            "mass-only proof is never an exact operator or occurrence recovery certificate"
        );
    }

    #[test]
    fn cont712_noninjective_quotient_operator_graph_and_negative_laws() {
        let (context, registry, text_eq, left, right) = setup();
        let initial = RevisionId::new(712_000);
        let row = |name: &str| vec![Value::Text(name.into()), Value::I64(7)];
        let images = |revision: RevisionId, a: &[Vec<Value>], b: &[Vec<Value>]| {
            [left, right]
                .into_iter()
                .map(|relation| {
                    let ty = RelExpr::Scan(relation)
                        .typecheck(&context, &registry)
                        .unwrap();
                    let mut masses = BTreeMap::<crate::CanonicalRowKey, u64>::new();
                    for r in if relation == left { a } else { b } {
                        *masses
                            .entry(
                                crate::canonical_row_key(
                                    r,
                                    relation_column_equivalences(&ty),
                                    &context,
                                    &registry,
                                )
                                .unwrap(),
                            )
                            .or_default() += 1;
                    }
                    let mut classes = masses
                        .into_iter()
                        .map(|(k, mass)| {
                            (
                                kernel_semantics::encode_canonical_eq_key_tuple(k.as_ref()),
                                mass,
                            )
                        })
                        .collect::<Vec<_>>();
                    classes.sort_by(|a, b| a.0.cmp(&b.0));
                    crate::SourceGammaSupportImage662 {
                        revision,
                        relation,
                        schema_revision: context.revision().schema,
                        environment_revision: context.revision().environment,
                        support: crate::SourceGammaSupportKind662::Historical { classes },
                    }
                })
                .collect::<Vec<_>>()
        };
        let scan_l = RelExpr::Scan(left);
        let scan_r = RelExpr::Scan(right);
        let roots = vec![
            RelExpr::Distinct {
                input: Box::new(scan_l.clone()),
                column_equivalences: vec![text_eq, SemanticId::new(101)],
            },
            RelExpr::Difference {
                left: Box::new(scan_l.clone()),
                right: Box::new(scan_r.clone()),
            },
            RelExpr::AntiJoin {
                left: Box::new(scan_l.clone()),
                right: Box::new(scan_r.clone()),
                left_column: 0,
                right_column: 0,
                equivalence: text_eq,
            },
            RelExpr::Union {
                left: Box::new(scan_l.clone()),
                right: Box::new(scan_r.clone()),
            },
            RelExpr::FilterEqConst {
                input: Box::new(scan_l.clone()),
                column: 0,
                value: Value::Text("ALPHA".into()),
                equivalence: text_eq,
            },
            RelExpr::Project {
                input: Box::new(scan_l.clone()),
                columns: vec![0],
            },
            RelExpr::JoinEq {
                left: Box::new(scan_l.clone()),
                right: Box::new(scan_r.clone()),
                left_column: 0,
                right_column: 0,
                equivalence: text_eq,
            },
        ];
        let r1 = RevisionId::new(initial.raw() + 1);
        let r2 = RevisionId::new(initial.raw() + 2);
        let r3 = RevisionId::new(initial.raw() + 3);
        let first = images(initial, &[row("Alpha")], &[row("bEtA")]);
        let change = |relation, inserted: Vec<Vec<Value>>, removed: Vec<Vec<Value>>| {
            BTreeMap::from([(
                relation,
                RelationDelta {
                    inserted,
                    removed,
                    result_type: RelExpr::Scan(relation)
                        .typecheck(&context, &registry)
                        .unwrap(),
                },
            )])
        };
        let transitions = vec![
            (
                r1,
                change(left, vec![row("aLpHa")], vec![]),
                images(r1, &[row("Alpha"), row("aLpHa")], &[row("bEtA")]),
            ),
            (
                r2,
                change(right, vec![row("ALPHA")], vec![]),
                images(
                    r2,
                    &[row("Alpha"), row("aLpHa")],
                    &[row("bEtA"), row("ALPHA")],
                ),
            ),
            (
                r3,
                change(left, vec![], vec![row("ALpha")]),
                images(r3, &[row("Alpha")], &[row("bEtA"), row("ALPHA")]),
            ),
        ];
        let actual = SourceQuotientOperatorReplay712::replay(
            &roots,
            initial,
            &first,
            &transitions,
            &context,
            &registry,
        )
        .unwrap();
        assert_eq!(actual.revisions(), &[initial, r1, r2, r3]);
        assert_eq!(actual.states()[0][0].classes().values().sum::<u64>(), 1);
        assert_eq!(
            actual.states()[1][0].classes().values().sum::<u64>(),
            1,
            "distinct retains input multiplicity in child"
        );
        assert_eq!(
            actual.states()[1][0].inputs()[0]
                .classes()
                .values()
                .sum::<u64>(),
            2
        );
        assert_eq!(actual.states()[1][1].classes().values().sum::<u64>(), 2);
        assert_eq!(
            actual.states()[2][1].classes().values().sum::<u64>(),
            1,
            "bag difference is truncated by right blockers"
        );
        assert_eq!(
            actual.states()[2][2].classes().values().sum::<u64>(),
            0,
            "anti-join removes whole matching fiber"
        );
        assert_eq!(actual.states()[1][6].classes().values().sum::<u64>(), 0);
        assert_eq!(
            actual.states()[2][6].classes().values().sum::<u64>(),
            2,
            "join counts multiply input class masses even for noninjective text"
        );
        assert_eq!(actual.states()[3][6].classes().values().sum::<u64>(), 1);
        assert_eq!(actual.states()[3][1].classes().values().sum::<u64>(), 0);
        let same_classes = vec![
            (
                r1,
                change(left, vec![row("ALPHA")], vec![]),
                images(r1, &[row("Alpha"), row("ALPHA")], &[row("bEtA")]),
            ),
            (
                r2,
                change(right, vec![row("alpha")], vec![]),
                images(
                    r2,
                    &[row("Alpha"), row("ALPHA")],
                    &[row("bEtA"), row("alpha")],
                ),
            ),
            (
                r3,
                change(left, vec![], vec![row("alpha")]),
                images(r3, &[row("Alpha")], &[row("bEtA"), row("alpha")]),
            ),
        ];
        assert_eq!(
            actual,
            SourceQuotientOperatorReplay712::replay(
                &roots,
                initial,
                &first,
                &same_classes,
                &context,
                &registry
            )
            .unwrap(),
            "quotient-congruent operator support states must not depend on selected case variants"
        );
        let mut forged = transitions.clone();
        if let crate::SourceGammaSupportKind662::Historical { classes } =
            &mut forged[1].2[0].support
        {
            classes[0].1 += 1;
        }
        assert!(
            SourceQuotientOperatorReplay712::replay(
                &roots, initial, &first, &forged, &context, &registry
            )
            .is_err()
        );
        let unsupported = RelExpr::Group {
            input: Box::new(scan_l.clone()),
            group_columns: vec![0],
            group_equivalences: vec![text_eq],
            aggregate: crate::AggregateSpec::Count {
                result_equivalence: SemanticId::new(101),
            },
        };
        assert!(
            unsupported.typecheck(&context, &registry).is_ok(),
            "unsupported must be a valid typed operator"
        );
        assert!(
            SourceQuotientOperatorReplay712::replay(
                &[unsupported],
                initial,
                &first,
                &transitions,
                &context,
                &registry
            )
            .is_err()
        );
        assert!(
            SourceTypedGraphReplay710::replay(
                &roots,
                initial,
                &first,
                &transitions,
                &context,
                &registry
            )
            .is_err(),
            "quotient-state congruence cannot certify raw retained Plan/Forest state"
        );
    }
}
