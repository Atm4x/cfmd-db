use std::collections::{BTreeMap, BTreeSet};

use kernel_exact::ExactNatural;
#[cfg(test)]
use kernel_model::FiniteModel;
use kernel_model::Value;
use kernel_schema::{RelationSemantics, SemanticContext};
use kernel_semantics::{CanonicalEqKey, SemanticRegistry};
use kernel_types::SemanticId;

#[cfg(test)]
use crate::RelationDelta;
use crate::{AggregateSpec, OrderDirection, RelExpr, RelQueryError};

mod blocker;
mod persistent_state;
#[cfg(test)]
pub(crate) use blocker::{FactorBlockerKind, FactorBlockerProjectionBuildSpec};
pub(crate) use blocker::{
    FactorBlockerProgram, FactorBlockerProjectionPatch, FactorBlockerTerminalIdentity,
    PersistentFactorBlockerProjection,
};
pub use persistent_state::{
    CarrierFactorBridge, FactorIngressAtom, FactorIngressEffect, FactorProjectionChange,
    FactorProjectionValue, FactorRootEffect,
};
pub(crate) use persistent_state::{PersistentFactorPatch, PersistentFactorState};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FactorVariableId(usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FactorInputId(usize);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactorVariable {
    pub id: FactorVariableId,
    pub equivalence: SemanticId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactorBinding {
    pub variable: FactorVariableId,
    pub column: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactorSpec {
    pub relation: SemanticId,
    pub bindings: Box<[FactorBinding]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FactorMeasure {
    factor: usize,
    column: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FactorObservable {
    Count {
        boundary: Box<[FactorVariableId]>,
        result_equivalence: SemanticId,
    },
    ExactF64Sum {
        boundary: Box<[FactorVariableId]>,
        result_equivalence: SemanticId,
        measure: FactorMeasure,
    },
    Support {
        boundary: Box<[FactorVariableId]>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FactorOrderedProjection {
    pub column: usize,
    pub ordering: SemanticId,
    pub direction: OrderDirection,
    pub k: usize,
}

impl FactorObservable {
    #[must_use]
    pub fn boundary(&self) -> &[FactorVariableId] {
        match self {
            Self::Count { boundary, .. }
            | Self::ExactF64Sum { boundary, .. }
            | Self::Support { boundary } => boundary,
        }
    }

    #[must_use]
    pub const fn result_equivalence(&self) -> Option<SemanticId> {
        match self {
            Self::Count {
                result_equivalence, ..
            }
            | Self::ExactF64Sum {
                result_equivalence, ..
            } => Some(*result_equivalence),
            Self::Support { .. } => None,
        }
    }

    #[must_use]
    pub const fn measure(&self) -> Option<FactorMeasure> {
        match self {
            Self::Count { .. } | Self::Support { .. } => None,
            Self::ExactF64Sum { measure, .. } => Some(*measure),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactorDecompositionMessage {
    pub eliminated: Option<FactorVariableId>,
    pub inputs: Box<[usize]>,
    pub separator: Box<[FactorVariableId]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactorDecompositionWitness {
    pub elimination_order: Box<[FactorVariableId]>,
    pub messages: Box<[FactorDecompositionMessage]>,
    pub width: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FactorDecompositionStats {
    pub width: usize,
    pub message_count: usize,
    pub separator_coordinates: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactorProgram {
    pub variables: Box<[FactorVariable]>,
    pub factors: Box<[FactorSpec]>,
    pub observable: FactorObservable,
    pub ordered_projection: Option<FactorOrderedProjection>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FactorPayloadCapability {
    Support,
    Count,
    ExactF64Sum(FactorMeasure),
    CountAndExactF64Sum(FactorMeasure),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FactorBoundaryCapability {
    CanonicalSection,
    RetainedRepresentative,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FactorOverlayCapability {
    OrderedBoundary(SemanticId),
    OrderedPayload(SemanticId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactorObservationRequirement {
    boundary: Box<[FactorVariableId]>,
    payload: FactorPayloadCapability,
    boundary_capability: FactorBoundaryCapability,
    overlays: Box<[FactorOverlayCapability]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactorStateCapability {
    boundary: Box<[FactorVariableId]>,
    projection_boundaries: Box<[Box<[FactorVariableId]>]>,
    payload: FactorPayloadCapability,
    boundary_capability: FactorBoundaryCapability,
    overlays: Box<[FactorOverlayCapability]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactorStateCandidate {
    capability: FactorStateCapability,
    estimated_cost: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactorWorkloadPlan {
    selected_candidates: Box<[usize]>,
    estimated_cost: u64,
}

impl FactorObservationRequirement {
    #[must_use]
    pub fn new(
        boundary: Vec<FactorVariableId>,
        payload: FactorPayloadCapability,
        boundary_capability: FactorBoundaryCapability,
    ) -> Self {
        Self::with_overlays(boundary, payload, boundary_capability, Vec::new())
    }

    #[must_use]
    pub fn with_overlays(
        mut boundary: Vec<FactorVariableId>,
        payload: FactorPayloadCapability,
        boundary_capability: FactorBoundaryCapability,
        mut overlays: Vec<FactorOverlayCapability>,
    ) -> Self {
        boundary.sort_unstable();
        boundary.dedup();
        overlays.sort_unstable();
        overlays.dedup();
        Self {
            boundary: boundary.into_boxed_slice(),
            payload,
            boundary_capability,
            overlays: overlays.into_boxed_slice(),
        }
    }

    #[must_use]
    pub fn boundary(&self) -> &[FactorVariableId] {
        &self.boundary
    }

    #[must_use]
    pub const fn payload(&self) -> FactorPayloadCapability {
        self.payload
    }

    #[must_use]
    pub const fn boundary_capability(&self) -> FactorBoundaryCapability {
        self.boundary_capability
    }

    #[must_use]
    pub fn overlays(&self) -> &[FactorOverlayCapability] {
        &self.overlays
    }
}

impl FactorStateCapability {
    #[must_use]
    pub fn new(
        boundary: Vec<FactorVariableId>,
        payload: FactorPayloadCapability,
        boundary_capability: FactorBoundaryCapability,
    ) -> Self {
        Self::with_overlays(boundary, payload, boundary_capability, Vec::new())
    }

    #[must_use]
    pub fn with_overlays(
        mut boundary: Vec<FactorVariableId>,
        payload: FactorPayloadCapability,
        boundary_capability: FactorBoundaryCapability,
        mut overlays: Vec<FactorOverlayCapability>,
    ) -> Self {
        boundary.sort_unstable();
        boundary.dedup();
        overlays.sort_unstable();
        overlays.dedup();
        Self {
            boundary: boundary.into_boxed_slice(),
            projection_boundaries: Box::new([]),
            payload,
            boundary_capability,
            overlays: overlays.into_boxed_slice(),
        }
    }

    #[must_use]
    pub fn boundary(&self) -> &[FactorVariableId] {
        &self.boundary
    }

    #[must_use]
    pub fn overlays(&self) -> &[FactorOverlayCapability] {
        &self.overlays
    }

    #[must_use]
    pub fn retaining_projections(mut self, projections: Vec<Vec<FactorVariableId>>) -> Self {
        let mut projections = projections
            .into_iter()
            .map(|mut boundary| {
                boundary.sort_unstable();
                boundary.dedup();
                boundary.into_boxed_slice()
            })
            .filter(|boundary| !boundary.is_empty() && boundary.as_ref() != self.boundary.as_ref())
            .collect::<Vec<_>>();
        projections.sort_unstable();
        projections.dedup();
        self.projection_boundaries = projections.into_boxed_slice();
        self
    }

    #[must_use]
    pub fn covers(&self, requirement: &FactorObservationRequirement) -> bool {
        let boundary_covered = requirement.boundary.is_empty()
            || requirement.boundary.as_ref() == self.boundary.as_ref()
            || self
                .projection_boundaries
                .iter()
                .any(|boundary| boundary.as_ref() == requirement.boundary.as_ref());
        payload_capability_covers(self.payload, requirement.payload)
            && boundary_capability_covers(self.boundary_capability, requirement.boundary_capability)
            && requirement
                .overlays
                .iter()
                .all(|overlay| self.overlays.binary_search(overlay).is_ok())
            && boundary_covered
    }
}

impl FactorStateCandidate {
    #[must_use]
    pub const fn new(capability: FactorStateCapability, estimated_cost: u64) -> Self {
        Self {
            capability,
            estimated_cost,
        }
    }

    #[must_use]
    pub const fn capability(&self) -> &FactorStateCapability {
        &self.capability
    }

    #[must_use]
    pub const fn estimated_cost(&self) -> u64 {
        self.estimated_cost
    }
}

impl FactorWorkloadPlan {
    pub const MAX_EXACT_REQUIREMENTS: usize = 20;

    #[must_use]
    pub fn synthesize(
        requirements: &[FactorObservationRequirement],
        candidates: &[FactorStateCandidate],
    ) -> Option<Self> {
        if requirements.len() > Self::MAX_EXACT_REQUIREMENTS {
            return None;
        }
        if requirements.is_empty() {
            return Some(Self {
                selected_candidates: Box::new([]),
                estimated_cost: 0,
            });
        }
        let state_count = 1usize.checked_shl(u32::try_from(requirements.len()).ok()?)?;
        let full = state_count.checked_sub(1)?;
        let mut dp = vec![None::<(u64, Vec<usize>)>; state_count];
        dp[0] = Some((0, Vec::new()));
        for (candidate_index, candidate) in candidates.iter().enumerate() {
            let mut cover = 0usize;
            for (index, requirement) in requirements.iter().enumerate() {
                if candidate.capability.covers(requirement) {
                    cover |= 1usize.checked_shl(u32::try_from(index).ok()?)?;
                }
            }
            if cover == 0 {
                continue;
            }
            let before = dp.clone();
            for (state, entry) in before.into_iter().enumerate() {
                let Some((cost, selected)) = entry else {
                    continue;
                };
                let next = state | cover;
                let next_cost = cost.checked_add(candidate.estimated_cost)?;
                let replace = dp[next]
                    .as_ref()
                    .is_none_or(|(current, _)| next_cost < *current);
                if replace {
                    let mut next_selected = selected;
                    next_selected.push(candidate_index);
                    dp[next] = Some((next_cost, next_selected));
                }
            }
        }
        let (estimated_cost, selected_candidates) = dp[full].take()?;
        Some(Self {
            selected_candidates: selected_candidates.into_boxed_slice(),
            estimated_cost,
        })
    }

    #[must_use]
    pub fn selected_candidates(&self) -> &[usize] {
        &self.selected_candidates
    }

    #[must_use]
    pub const fn estimated_cost(&self) -> u64 {
        self.estimated_cost
    }
}

const fn payload_capability_covers(
    retained: FactorPayloadCapability,
    required: FactorPayloadCapability,
) -> bool {
    matches!(
        (retained, required),
        (
            FactorPayloadCapability::Support
                | FactorPayloadCapability::Count
                | FactorPayloadCapability::CountAndExactF64Sum(_),
            FactorPayloadCapability::Support
        )
    ) || matches!(
        (retained, required),
        (
            FactorPayloadCapability::Count,
            FactorPayloadCapability::Count
        )
    ) || matches!(
        (retained, required),
        (
            FactorPayloadCapability::ExactF64Sum(left)
                | FactorPayloadCapability::CountAndExactF64Sum(left),
            FactorPayloadCapability::ExactF64Sum(right),
        ) if left.factor == right.factor && left.column == right.column
    ) || matches!(
        (retained, required),
        (
            FactorPayloadCapability::CountAndExactF64Sum(_),
            FactorPayloadCapability::Count
        )
    )
}

const fn boundary_capability_covers(
    retained: FactorBoundaryCapability,
    required: FactorBoundaryCapability,
) -> bool {
    matches!(
        (retained, required),
        (FactorBoundaryCapability::RetainedRepresentative, _)
            | (
                FactorBoundaryCapability::CanonicalSection,
                FactorBoundaryCapability::CanonicalSection
            )
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FactorMassSeedKeyPart {
    pub column: usize,
    pub equivalence: SemanticId,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FactorMassSeedBinding {
    pub relation: SemanticId,
    pub key_parts: Box<[FactorMassSeedKeyPart]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactorMassSeed {
    binding: FactorMassSeedBinding,
    masses: Box<[(Box<[CanonicalEqKey]>, ExactNatural)]>,
}

pub type FactorMassSeedCatalog = BTreeMap<FactorMassSeedBinding, FactorMassSeed>;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct SeparatorTuple(Box<[CanonicalEqKey]>);

#[derive(Debug, Clone, Copy)]
struct Coordinate {
    occurrence: usize,
    column: usize,
}

#[derive(Debug, Clone)]
struct LoweredJoinTree {
    relations: Vec<SemanticId>,
    outputs: Vec<Coordinate>,
    equalities: Vec<(Coordinate, Coordinate, SemanticId)>,
}

#[derive(Debug, Clone, Copy)]
struct CheckerCoordinate {
    occurrence: usize,
    column: usize,
}

#[derive(Debug, Clone)]
struct CheckerJoinTree {
    relations: Vec<SemanticId>,
    outputs: Vec<CheckerCoordinate>,
    equalities: Vec<(CheckerCoordinate, CheckerCoordinate, SemanticId)>,
}

#[derive(Debug)]
struct CheckerLayout {
    offsets: Vec<usize>,
    union: UnionFind,
    variables: Vec<FactorVariable>,
    root_to_variable: BTreeMap<usize, FactorVariableId>,
}

impl CheckerLayout {
    fn build(lowered: &CheckerJoinTree, context: &SemanticContext) -> Option<Self> {
        let mut offsets = Vec::with_capacity(lowered.relations.len());
        let mut total_columns = 0usize;
        for relation in &lowered.relations {
            let definition = context.schema.relation(*relation)?;
            offsets.push(total_columns);
            total_columns = total_columns.checked_add(definition.columns.len())?;
        }
        let mut union = UnionFind::new(total_columns);
        for (left, right, _) in &lowered.equalities {
            union.union(
                checker_coordinate_index(&offsets, *left)?,
                checker_coordinate_index(&offsets, *right)?,
            );
        }
        let mut root_equivalence = BTreeMap::<usize, SemanticId>::new();
        let mut participating = BTreeSet::<usize>::new();
        for (left, right, equivalence) in &lowered.equalities {
            let root = union.find(checker_coordinate_index(&offsets, *left)?);
            if root != union.find(checker_coordinate_index(&offsets, *right)?) {
                return None;
            }
            if let Some(existing) = root_equivalence.insert(root, *equivalence)
                && existing != *equivalence
            {
                return None;
            }
            participating.insert(root);
        }
        let roots = participating.into_iter().collect::<Vec<_>>();
        let root_to_variable = roots
            .iter()
            .enumerate()
            .map(|(index, root)| (*root, FactorVariableId(index)))
            .collect::<BTreeMap<_, _>>();
        let variables = roots
            .iter()
            .enumerate()
            .map(|(index, root)| {
                Some(FactorVariable {
                    id: FactorVariableId(index),
                    equivalence: *root_equivalence.get(root)?,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Self {
            offsets,
            union,
            variables,
            root_to_variable,
        })
    }

    fn factors(
        &mut self,
        lowered: &CheckerJoinTree,
        context: &SemanticContext,
    ) -> Option<Vec<FactorSpec>> {
        let mut factors = Vec::with_capacity(lowered.relations.len());
        for (occurrence, relation) in lowered.relations.iter().copied().enumerate() {
            let definition = context.schema.relation(relation)?;
            if !matches!(definition.semantics, RelationSemantics::Bag { .. }) {
                return None;
            }
            let mut bindings = Vec::new();
            for column in 0..definition.columns.len() {
                let index = self.offsets.get(occurrence)?.checked_add(column)?;
                let root = self.union.find(index);
                if let Some(variable) = self.root_to_variable.get(&root) {
                    bindings.push(FactorBinding {
                        variable: *variable,
                        column,
                    });
                }
            }
            bindings.sort_by_key(|binding| binding.variable);
            factors.push(FactorSpec {
                relation,
                bindings: bindings.into_boxed_slice(),
            });
        }
        Some(factors)
    }

    fn boundary(
        &mut self,
        lowered: &CheckerJoinTree,
        group_columns: &[usize],
        group_equivalences: &[SemanticId],
    ) -> Option<Box<[FactorVariableId]>> {
        let mut boundary = Vec::with_capacity(group_columns.len());
        for (column, equivalence) in group_columns.iter().zip(group_equivalences) {
            let coordinate = *lowered.outputs.get(*column)?;
            let root = self
                .union
                .find(checker_coordinate_index(&self.offsets, coordinate)?);
            let variable = *self.root_to_variable.get(&root)?;
            if self.variables.get(variable.0)?.equivalence != *equivalence
                || boundary.contains(&variable)
            {
                return None;
            }
            boundary.push(variable);
        }
        Some(boundary.into_boxed_slice())
    }
}

#[derive(Debug)]
struct UnionFind {
    parent: Vec<usize>,
}

impl UnionFind {
    fn new(size: usize) -> Self {
        Self {
            parent: (0..size).collect(),
        }
    }

    fn find(&mut self, mut node: usize) -> usize {
        while self.parent[node] != node {
            let parent = self.parent[node];
            let grandparent = self.parent[parent];
            self.parent[node] = grandparent;
            node = grandparent;
        }
        node
    }

    fn union(&mut self, left: usize, right: usize) {
        let left = self.find(left);
        let right = self.find(right);
        if left != right {
            self.parent[right] = left;
        }
    }
}

impl FactorProgram {
    #[must_use]
    pub fn inputs_for_relation(&self, relation: SemanticId) -> Box<[FactorInputId]> {
        self.factors
            .iter()
            .enumerate()
            .filter_map(|(index, factor)| {
                (factor.relation == relation).then_some(FactorInputId(index))
            })
            .collect::<Vec<_>>()
            .into_boxed_slice()
    }

    #[must_use]
    pub(crate) fn same_physical_topology(&self, other: &Self) -> bool {
        self.variables == other.variables && self.factors == other.factors
    }

    #[must_use]
    pub fn observation_requirement(&self) -> FactorObservationRequirement {
        FactorObservationRequirement {
            boundary: self.observable.boundary().into(),
            payload: match self.observable {
                FactorObservable::Support { .. } => FactorPayloadCapability::Support,
                FactorObservable::Count { .. } => FactorPayloadCapability::Count,
                FactorObservable::ExactF64Sum { measure, .. } => {
                    FactorPayloadCapability::ExactF64Sum(measure)
                }
            },
            boundary_capability: FactorBoundaryCapability::CanonicalSection,
            overlays: self
                .ordered_projection
                .map(|ordered| {
                    vec![FactorOverlayCapability::OrderedPayload(ordered.ordering)]
                        .into_boxed_slice()
                })
                .unwrap_or_default(),
        }
    }

    #[must_use]
    #[allow(
        clippy::too_many_lines,
        reason = "Factor compilation keeps independent topology and measure-admission checks adjacent."
    )]
    pub fn compile(
        query: &RelExpr,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Option<Self> {
        query.typecheck(context, registry).ok()?;
        let (query, ordered_projection) = match query {
            RelExpr::TopKWithTies {
                input,
                column,
                ordering,
                direction,
                k,
            } => (
                input.as_ref(),
                Some(FactorOrderedProjection {
                    column: *column,
                    ordering: *ordering,
                    direction: *direction,
                    k: *k,
                }),
            ),
            _ => (query, None),
        };
        let (
            input,
            group_columns,
            group_equivalences,
            result_equivalence,
            value_column,
            support_projection,
        ) = match query {
            RelExpr::Group {
                input,
                group_columns,
                group_equivalences,
                aggregate,
            } => {
                let (result_equivalence, value_column) = match aggregate {
                    AggregateSpec::Count { result_equivalence } => {
                        (Some(*result_equivalence), None)
                    }
                    AggregateSpec::ExactF64Sum {
                        value_column,
                        result_equivalence,
                    } => (Some(*result_equivalence), Some(*value_column)),
                };
                (
                    input.as_ref(),
                    group_columns.as_slice(),
                    group_equivalences.as_slice(),
                    result_equivalence,
                    value_column,
                    false,
                )
            }
            RelExpr::Distinct {
                input: distinct_input,
                column_equivalences,
            } => {
                let RelExpr::Project { input, columns } = distinct_input.as_ref() else {
                    return None;
                };
                (
                    input.as_ref(),
                    columns.as_slice(),
                    column_equivalences.as_slice(),
                    None,
                    None,
                    true,
                )
            }
            _ => return None,
        };

        if let Some(ordered) = ordered_projection
            && (support_projection || ordered.column != group_columns.len())
        {
            return None;
        }

        let lowered = lower_join_tree(input, context)?;
        if lowered.relations.len() < 2 || lowered.equalities.is_empty() {
            return None;
        }

        let mut coordinate_offsets = Vec::with_capacity(lowered.relations.len());
        let mut total_columns = 0usize;
        for relation in &lowered.relations {
            coordinate_offsets.push(total_columns);
            total_columns =
                total_columns.checked_add(context.schema.relation(*relation)?.columns.len())?;
        }

        let coordinate_index = |coordinate: Coordinate| {
            coordinate_offsets
                .get(coordinate.occurrence)
                .and_then(|offset| offset.checked_add(coordinate.column))
        };
        let mut union = UnionFind::new(total_columns);
        for (left, right, _) in &lowered.equalities {
            union.union(coordinate_index(*left)?, coordinate_index(*right)?);
        }

        let mut root_equivalence = BTreeMap::<usize, SemanticId>::new();
        let mut participating_roots = BTreeSet::<usize>::new();
        for (left, right, equivalence) in &lowered.equalities {
            let root = union.find(coordinate_index(*left)?);
            if root != union.find(coordinate_index(*right)?) {
                return None;
            }
            if let Some(existing) = root_equivalence.insert(root, *equivalence)
                && existing != *equivalence
            {
                return None;
            }
            participating_roots.insert(root);
        }

        let measure = if let Some(value_column) = value_column {
            let coordinate = *lowered.outputs.get(value_column)?;
            let root = union.find(coordinate_index(coordinate)?);
            if participating_roots.contains(&root) {
                return None;
            }
            Some(FactorMeasure {
                factor: coordinate.occurrence,
                column: coordinate.column,
            })
        } else {
            None
        };

        let mut roots = participating_roots.into_iter().collect::<Vec<_>>();
        roots.sort_unstable();
        let root_to_variable = roots
            .iter()
            .enumerate()
            .map(|(index, root)| (*root, FactorVariableId(index)))
            .collect::<BTreeMap<_, _>>();
        let variables = roots
            .iter()
            .enumerate()
            .map(|(index, root)| {
                Some(FactorVariable {
                    id: FactorVariableId(index),
                    equivalence: *root_equivalence.get(root)?,
                })
            })
            .collect::<Option<Vec<_>>>()?;

        let mut factors = Vec::with_capacity(lowered.relations.len());
        for (occurrence, relation) in lowered.relations.iter().copied().enumerate() {
            let relation_def = context.schema.relation(relation)?;
            if !matches!(relation_def.semantics, RelationSemantics::Bag { .. }) {
                return None;
            }
            let mut bindings = Vec::new();
            for column in 0..relation_def.columns.len() {
                let root = union.find(coordinate_offsets[occurrence].checked_add(column)?);
                if let Some(&variable) = root_to_variable.get(&root) {
                    bindings.push(FactorBinding { variable, column });
                }
            }
            bindings.sort_by_key(|binding| binding.variable);
            factors.push(FactorSpec {
                relation,
                bindings: bindings.into_boxed_slice(),
            });
        }

        let mut boundary = Vec::with_capacity(group_columns.len());
        for (group_column, group_equivalence) in group_columns.iter().zip(group_equivalences) {
            let coordinate = *lowered.outputs.get(*group_column)?;
            let root = union.find(coordinate_index(coordinate)?);
            let variable = *root_to_variable.get(&root)?;
            let variable_equivalence = variables.get(variable.0)?.equivalence;
            if variable_equivalence != *group_equivalence || boundary.contains(&variable) {
                return None;
            }
            boundary.push(variable);
        }

        let boundary = boundary.into_boxed_slice();
        let observable = if support_projection {
            if measure.is_some() {
                return None;
            }
            FactorObservable::Support { boundary }
        } else {
            let result_equivalence = result_equivalence?;
            match measure {
                None => FactorObservable::Count {
                    boundary,
                    result_equivalence,
                },
                Some(measure) => FactorObservable::ExactF64Sum {
                    boundary,
                    result_equivalence,
                    measure,
                },
            }
        };
        Some(Self {
            variables: variables.into_boxed_slice(),
            factors: factors.into_boxed_slice(),
            observable,
            ordered_projection,
        })
    }

    #[must_use]
    pub fn check_certificate(
        &self,
        query: &RelExpr,
        witness: &FactorDecompositionWitness,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Option<FactorDecompositionStats> {
        if checker_compile_factor_program(query, context, registry).as_ref() != Some(self) {
            return None;
        }
        self.check_decomposition(witness)
    }

    #[must_use]
    pub fn shared_separator(&self) -> Option<Box<[FactorVariableId]>> {
        if self.variables.len() != 1 {
            return None;
        }
        let variable = self.variables[0].id;
        let boundary = self.observable.boundary();
        if !boundary.is_empty() && boundary != [variable] {
            return None;
        }
        if self
            .factors
            .iter()
            .all(|factor| factor.bindings.len() == 1 && factor.bindings[0].variable == variable)
        {
            Some(vec![variable].into_boxed_slice())
        } else {
            None
        }
    }

    #[must_use]
    pub fn plan_decomposition(&self) -> Option<FactorDecompositionWitness> {
        let boundary = self.observable.boundary();
        let boundary_set = boundary.iter().copied().collect::<BTreeSet<_>>();
        if boundary_set.len() != boundary.len() {
            return None;
        }
        let mut scopes = self.factor_scopes()?;
        let mut active = (0..self.factors.len()).collect::<BTreeSet<_>>();
        let elimination_order = self
            .variables
            .iter()
            .map(|variable| variable.id)
            .filter(|variable| !boundary_set.contains(variable))
            .collect::<Vec<_>>();
        let mut messages = Vec::with_capacity(elimination_order.len() + 1);
        let mut width = boundary.len();
        for variable in &elimination_order {
            let inputs = active
                .iter()
                .copied()
                .filter(|node| scopes[*node].contains(variable))
                .collect::<Vec<_>>();
            if inputs.is_empty() {
                return None;
            }
            let bag = union_factor_scopes(&scopes, &inputs);
            width = width.max(bag.len());
            let separator = bag
                .into_iter()
                .filter(|candidate| candidate != variable)
                .collect::<Vec<_>>();
            for input in &inputs {
                active.remove(input);
            }
            let node = scopes.len();
            scopes.push(separator.clone());
            active.insert(node);
            messages.push(FactorDecompositionMessage {
                eliminated: Some(*variable),
                inputs: inputs.into_boxed_slice(),
                separator: separator.into_boxed_slice(),
            });
        }
        let inputs = active.iter().copied().collect::<Vec<_>>();
        if inputs.is_empty() {
            return None;
        }
        let root_scope = union_factor_scopes(&scopes, &inputs);
        width = width.max(root_scope.len());
        let mut expected_boundary = boundary.to_vec();
        expected_boundary.sort_unstable();
        if root_scope != expected_boundary {
            return None;
        }
        messages.push(FactorDecompositionMessage {
            eliminated: None,
            inputs: inputs.into_boxed_slice(),
            separator: root_scope.into_boxed_slice(),
        });
        Some(FactorDecompositionWitness {
            elimination_order: elimination_order.into_boxed_slice(),
            messages: messages.into_boxed_slice(),
            width,
        })
    }

    #[must_use]
    pub fn check_decomposition(
        &self,
        witness: &FactorDecompositionWitness,
    ) -> Option<FactorDecompositionStats> {
        let boundary = self.observable.boundary();
        let boundary_set = boundary.iter().copied().collect::<BTreeSet<_>>();
        if boundary_set.len() != boundary.len() {
            return None;
        }
        let all_variables = self
            .variables
            .iter()
            .map(|variable| variable.id)
            .collect::<BTreeSet<_>>();
        if all_variables.len() != self.variables.len() || !boundary_set.is_subset(&all_variables) {
            return None;
        }
        let expected_order = all_variables
            .difference(&boundary_set)
            .copied()
            .collect::<BTreeSet<_>>();
        let actual_order = witness
            .elimination_order
            .iter()
            .copied()
            .collect::<BTreeSet<_>>();
        if actual_order.len() != witness.elimination_order.len() || actual_order != expected_order {
            return None;
        }
        if witness.messages.len() != witness.elimination_order.len().checked_add(1)? {
            return None;
        }

        let mut scopes = self.factor_scopes()?;
        let mut active = (0..self.factors.len()).collect::<BTreeSet<_>>();
        let mut width = boundary.len();
        let mut separator_coordinates = 0usize;
        for (index, variable) in witness.elimination_order.iter().enumerate() {
            let message = witness.messages.get(index)?;
            if message.eliminated != Some(*variable) {
                return None;
            }
            let expected_inputs = active
                .iter()
                .copied()
                .filter(|node| scopes[*node].contains(variable))
                .collect::<Vec<_>>();
            if expected_inputs.is_empty() || message.inputs.as_ref() != expected_inputs.as_slice() {
                return None;
            }
            let bag = union_factor_scopes(&scopes, &expected_inputs);
            width = width.max(bag.len());
            let expected_separator = bag
                .into_iter()
                .filter(|candidate| candidate != variable)
                .collect::<Vec<_>>();
            if message.separator.as_ref() != expected_separator.as_slice() {
                return None;
            }
            for input in &expected_inputs {
                if !active.remove(input) {
                    return None;
                }
            }
            let node = scopes.len();
            scopes.push(expected_separator.clone());
            active.insert(node);
            separator_coordinates = separator_coordinates.checked_add(expected_separator.len())?;
        }

        let root = witness.messages.last()?;
        if root.eliminated.is_some() {
            return None;
        }
        let expected_inputs = active.iter().copied().collect::<Vec<_>>();
        if root.inputs.as_ref() != expected_inputs.as_slice() {
            return None;
        }
        let root_scope = union_factor_scopes(&scopes, &expected_inputs);
        width = width.max(root_scope.len());
        let mut expected_boundary = boundary.to_vec();
        expected_boundary.sort_unstable();
        if root_scope != expected_boundary
            || root.separator.as_ref() != expected_boundary.as_slice()
        {
            return None;
        }
        separator_coordinates = separator_coordinates.checked_add(root_scope.len())?;
        if width != witness.width {
            return None;
        }
        Some(FactorDecompositionStats {
            width,
            message_count: witness.messages.len(),
            separator_coordinates,
        })
    }

    fn factor_scopes(&self) -> Option<Vec<Vec<FactorVariableId>>> {
        self.factors
            .iter()
            .map(|factor| {
                let mut scope = factor
                    .bindings
                    .iter()
                    .map(|binding| binding.variable)
                    .collect::<Vec<_>>();
                scope.sort_unstable();
                scope.dedup();
                if scope.len() != factor.bindings.len()
                    || scope
                        .iter()
                        .any(|variable| variable.0 >= self.variables.len())
                {
                    return None;
                }
                Some(scope)
            })
            .collect()
    }

    #[must_use]
    pub fn mass_seed_bindings(&self) -> Option<Box<[FactorMassSeedBinding]>> {
        let separator = self.shared_separator()?;
        self.factors
            .iter()
            .map(|factor| factor_mass_seed_binding(self, &separator, factor))
            .collect::<Option<Vec<_>>>()
            .map(Vec::into_boxed_slice)
    }
}

fn union_factor_scopes(
    scopes: &[Vec<FactorVariableId>],
    inputs: &[usize],
) -> Vec<FactorVariableId> {
    let mut union = BTreeSet::new();
    for input in inputs {
        if let Some(scope) = scopes.get(*input) {
            union.extend(scope.iter().copied());
        }
    }
    union.into_iter().collect()
}

impl FactorMassSeed {
    #[must_use]
    pub fn from_joint_masses(
        binding: FactorMassSeedBinding,
        masses: impl IntoIterator<Item = (Vec<CanonicalEqKey>, usize)>,
    ) -> Option<Self> {
        let arity = binding.key_parts.len();
        let mut canonical = BTreeMap::<Box<[CanonicalEqKey]>, ExactNatural>::new();
        for (key, mass) in masses {
            if key.len() != arity || mass == 0 {
                return None;
            }
            let mass = ExactNatural::from_u128(mass as u128);
            if canonical.insert(key.into_boxed_slice(), mass).is_some() {
                return None;
            }
        }
        Some(Self {
            binding,
            masses: canonical.into_iter().collect::<Vec<_>>().into_boxed_slice(),
        })
    }

    #[must_use]
    pub fn binding(&self) -> &FactorMassSeedBinding {
        &self.binding
    }
}

fn factor_mass_seed_binding(
    program: &FactorProgram,
    separator: &[FactorVariableId],
    factor: &FactorSpec,
) -> Option<FactorMassSeedBinding> {
    let key_parts = separator
        .iter()
        .map(|variable| {
            let column = factor
                .bindings
                .iter()
                .find(|binding| binding.variable == *variable)?
                .column;
            let equivalence = program
                .variables
                .iter()
                .find(|candidate| candidate.id == *variable)?
                .equivalence;
            Some(FactorMassSeedKeyPart {
                column,
                equivalence,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some(FactorMassSeedBinding {
        relation: factor.relation,
        key_parts: key_parts.into_boxed_slice(),
    })
}

fn exact_f64_measure(measure: FactorMeasure, row: &[Value]) -> Result<f64, RelQueryError> {
    match row.get(measure.column) {
        Some(Value::F64Bits(bits)) => Ok(f64::from_bits(*bits)),
        Some(_) => Err(RelQueryError::TypeMismatch),
        None => Err(RelQueryError::ColumnOutOfBounds),
    }
}

fn lower_join_tree(expression: &RelExpr, context: &SemanticContext) -> Option<LoweredJoinTree> {
    match expression {
        RelExpr::Scan(relation) => {
            let columns = context.schema.relation(*relation)?.columns.len();
            Some(LoweredJoinTree {
                relations: vec![*relation],
                outputs: (0..columns)
                    .map(|column| Coordinate {
                        occurrence: 0,
                        column,
                    })
                    .collect(),
                equalities: Vec::new(),
            })
        }
        RelExpr::JoinEq {
            left,
            right,
            left_column,
            right_column,
            equivalence,
        } => {
            let mut left = lower_join_tree(left, context)?;
            let mut right = lower_join_tree(right, context)?;
            let left_coordinate = *left.outputs.get(*left_column)?;
            let right_coordinate = *right.outputs.get(*right_column)?;
            let occurrence_offset = left.relations.len();
            for coordinate in &mut right.outputs {
                coordinate.occurrence = coordinate.occurrence.checked_add(occurrence_offset)?;
            }
            for (first, second, _) in &mut right.equalities {
                first.occurrence = first.occurrence.checked_add(occurrence_offset)?;
                second.occurrence = second.occurrence.checked_add(occurrence_offset)?;
            }
            let shifted_right_coordinate = Coordinate {
                occurrence: right_coordinate.occurrence.checked_add(occurrence_offset)?,
                column: right_coordinate.column,
            };
            left.equalities.extend(right.equalities);
            left.equalities
                .push((left_coordinate, shifted_right_coordinate, *equivalence));
            left.relations.extend(right.relations);
            left.outputs.extend(right.outputs);
            Some(left)
        }
        _ => None,
    }
}

fn checker_coordinate_index(offsets: &[usize], coordinate: CheckerCoordinate) -> Option<usize> {
    offsets
        .get(coordinate.occurrence)
        .and_then(|offset| offset.checked_add(coordinate.column))
}

#[allow(
    clippy::too_many_lines,
    reason = "independent checker keeps ordered projection admission adjacent to topology lowering"
)]
fn checker_compile_factor_program(
    query: &RelExpr,
    context: &SemanticContext,
    registry: &SemanticRegistry,
) -> Option<FactorProgram> {
    query.typecheck(context, registry).ok()?;
    let (query, ordered_projection) = match query {
        RelExpr::TopKWithTies {
            input,
            column,
            ordering,
            direction,
            k,
        } => (
            input.as_ref(),
            Some(FactorOrderedProjection {
                column: *column,
                ordering: *ordering,
                direction: *direction,
                k: *k,
            }),
        ),
        _ => (query, None),
    };
    let (
        input,
        group_columns,
        group_equivalences,
        result_equivalence,
        value_column,
        support_projection,
    ) = match query {
        RelExpr::Group {
            input,
            group_columns,
            group_equivalences,
            aggregate,
        } => {
            let (result_equivalence, value_column) = match aggregate {
                AggregateSpec::Count { result_equivalence } => (Some(*result_equivalence), None),
                AggregateSpec::ExactF64Sum {
                    value_column,
                    result_equivalence,
                } => (Some(*result_equivalence), Some(*value_column)),
            };
            (
                input.as_ref(),
                group_columns.as_slice(),
                group_equivalences.as_slice(),
                result_equivalence,
                value_column,
                false,
            )
        }
        RelExpr::Distinct {
            input: distinct_input,
            column_equivalences,
        } => {
            let RelExpr::Project { input, columns } = distinct_input.as_ref() else {
                return None;
            };
            (
                input.as_ref(),
                columns.as_slice(),
                column_equivalences.as_slice(),
                None,
                None,
                true,
            )
        }
        _ => return None,
    };
    if let Some(ordered) = ordered_projection
        && (support_projection || ordered.column != group_columns.len())
    {
        return None;
    }
    let lowered = checker_lower_join_tree(input, context)?;
    if lowered.relations.len() < 2 || lowered.equalities.is_empty() {
        return None;
    }
    let mut layout = CheckerLayout::build(&lowered, context)?;
    let measure = if let Some(value_column) = value_column {
        let coordinate = *lowered.outputs.get(value_column)?;
        let root = layout
            .union
            .find(checker_coordinate_index(&layout.offsets, coordinate)?);
        if layout.root_to_variable.contains_key(&root) {
            return None;
        }
        Some(FactorMeasure {
            factor: coordinate.occurrence,
            column: coordinate.column,
        })
    } else {
        None
    };
    let factors = layout.factors(&lowered, context)?;
    let boundary = layout.boundary(&lowered, group_columns, group_equivalences)?;
    let observable = if support_projection {
        if measure.is_some() {
            return None;
        }
        FactorObservable::Support { boundary }
    } else {
        let result_equivalence = result_equivalence?;
        match measure {
            None => FactorObservable::Count {
                boundary,
                result_equivalence,
            },
            Some(measure) => FactorObservable::ExactF64Sum {
                boundary,
                result_equivalence,
                measure,
            },
        }
    };
    Some(FactorProgram {
        variables: layout.variables.into_boxed_slice(),
        factors: factors.into_boxed_slice(),
        observable,
        ordered_projection,
    })
}

fn checker_lower_join_tree(
    expression: &RelExpr,
    context: &SemanticContext,
) -> Option<CheckerJoinTree> {
    match expression {
        RelExpr::Scan(relation) => {
            let columns = context.schema.relation(*relation)?.columns.len();
            Some(CheckerJoinTree {
                relations: vec![*relation],
                outputs: (0..columns)
                    .map(|column| CheckerCoordinate {
                        occurrence: 0,
                        column,
                    })
                    .collect(),
                equalities: Vec::new(),
            })
        }
        RelExpr::JoinEq {
            left,
            right,
            left_column,
            right_column,
            equivalence,
        } => {
            let mut left = checker_lower_join_tree(left, context)?;
            let mut right = checker_lower_join_tree(right, context)?;
            let left_coordinate = *left.outputs.get(*left_column)?;
            let right_coordinate = *right.outputs.get(*right_column)?;
            let occurrence_offset = left.relations.len();
            for coordinate in &mut right.outputs {
                coordinate.occurrence = coordinate.occurrence.checked_add(occurrence_offset)?;
            }
            for (first, second, _) in &mut right.equalities {
                first.occurrence = first.occurrence.checked_add(occurrence_offset)?;
                second.occurrence = second.occurrence.checked_add(occurrence_offset)?;
            }
            let right_coordinate = CheckerCoordinate {
                occurrence: right_coordinate.occurrence.checked_add(occurrence_offset)?,
                column: right_coordinate.column,
            };
            left.equalities.extend(right.equalities);
            left.equalities
                .push((left_coordinate, right_coordinate, *equivalence));
            left.relations.extend(right.relations);
            left.outputs.extend(right.outputs);
            Some(left)
        }
        _ => None,
    }
}

fn separator_tuple(
    program: &FactorProgram,
    separator: &[FactorVariableId],
    columns: &[usize],
    row: &[kernel_model::Value],
    context: &SemanticContext,
    registry: &SemanticRegistry,
) -> Result<SeparatorTuple, RelQueryError> {
    let keys = separator
        .iter()
        .zip(columns)
        .map(|(variable, column)| {
            let variable = program
                .variables
                .get(variable.0)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            registry
                .canonical_equivalence_key(
                    context,
                    variable.equivalence,
                    row.get(*column).ok_or(RelQueryError::ColumnOutOfBounds)?,
                )
                .map_err(RelQueryError::from)
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(SeparatorTuple(keys.into_boxed_slice()))
}

fn count_i64(value: &ExactNatural) -> Result<i64, RelQueryError> {
    let mut count = kernel_aggregate::ExactCount::default();
    count.add_exact(value);
    count.finish_i64().map_err(RelQueryError::from)
}

#[cfg(test)]
mod tests {
    use kernel_model::Value;
    use kernel_schema::{RelationDef, ScalarType, Schema, SemanticEnvironment, TypeExpr};
    use kernel_semantics::{EquivalenceModule, OrderingModule, SemanticRegistry};
    use kernel_types::{RevisionId, SchemaRevisionId, SemanticEnvId};

    use super::*;
    use crate::{RelObservationForest, RelationValue};

    fn fixture() -> (
        SemanticContext,
        SemanticRegistry,
        SemanticId,
        [SemanticId; 3],
    ) {
        let eq = SemanticId::new(1_398_000);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1_398_000));
        environment.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(1_398_000));
        let relations = [
            SemanticId::new(1_398_100),
            SemanticId::new(1_398_101),
            SemanticId::new(1_398_102),
        ];
        for relation in relations {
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
        (
            SemanticContext {
                schema,
                environment,
            },
            registry,
            eq,
            relations,
        )
    }

    fn count_query(relations: [SemanticId; 3], eq: SemanticId) -> RelExpr {
        RelExpr::Group {
            input: Box::new(RelExpr::JoinEq {
                left: Box::new(RelExpr::JoinEq {
                    left: Box::new(RelExpr::Scan(relations[0])),
                    right: Box::new(RelExpr::Scan(relations[1])),
                    left_column: 0,
                    right_column: 0,
                    equivalence: eq,
                }),
                right: Box::new(RelExpr::Scan(relations[2])),
                left_column: 0,
                right_column: 0,
                equivalence: eq,
            }),
            group_columns: vec![],
            group_equivalences: vec![],
            aggregate: AggregateSpec::Count {
                result_equivalence: eq,
            },
        }
    }

    fn grouped_count_query(relations: [SemanticId; 3], eq: SemanticId) -> RelExpr {
        let mut query = count_query(relations, eq);
        let RelExpr::Group {
            group_columns,
            group_equivalences,
            ..
        } = &mut query
        else {
            unreachable!();
        };
        group_columns.push(0);
        group_equivalences.push(eq);
        query
    }

    fn support_query(relations: [SemanticId; 3], eq: SemanticId) -> RelExpr {
        let RelExpr::Group { input, .. } = grouped_count_query(relations, eq) else {
            unreachable!();
        };
        RelExpr::Distinct {
            input: Box::new(RelExpr::Project {
                input,
                columns: vec![0],
            }),
            column_equivalences: vec![eq],
        }
    }

    fn exists_query(relations: [SemanticId; 3], eq: SemanticId) -> RelExpr {
        let RelExpr::Group { input, .. } = count_query(relations, eq) else {
            unreachable!();
        };
        RelExpr::Distinct {
            input: Box::new(RelExpr::Project {
                input,
                columns: vec![],
            }),
            column_equivalences: vec![],
        }
    }

    #[test]
    fn blocker_program_compiler_and_independent_checker_agree() {
        let (context, registry, eq, relations) = fixture();
        let difference = RelExpr::Difference {
            left: Box::new(RelExpr::Scan(relations[0])),
            right: Box::new(RelExpr::Scan(relations[1])),
        };
        let difference_program = FactorBlockerProgram::compile(&difference, &context, &registry)
            .expect("Difference blocker program");
        assert!(difference_program.check_certificate(&difference, &context, &registry));

        let anti_join = RelExpr::AntiJoin {
            left: Box::new(RelExpr::Scan(relations[0])),
            right: Box::new(RelExpr::Scan(relations[1])),
            left_column: 0,
            right_column: 0,
            equivalence: eq,
        };
        let anti_join_program = FactorBlockerProgram::compile(&anti_join, &context, &registry)
            .expect("AntiJoin blocker program");
        assert!(anti_join_program.check_certificate(&anti_join, &context, &registry));
        assert!(
            FactorBlockerProgram::compile(&count_query(relations, eq), &context, &registry)
                .is_none()
        );
    }

    fn model(relations: [SemanticId; 3]) -> FiniteModel {
        let mut model = FiniteModel::default();
        model.relations.insert(
            relations[0],
            vec![
                vec![Value::I64(0)],
                vec![Value::I64(0)],
                vec![Value::I64(1)],
            ],
        );
        model.relations.insert(
            relations[1],
            vec![
                vec![Value::I64(0)],
                vec![Value::I64(1)],
                vec![Value::I64(1)],
            ],
        );
        model.relations.insert(
            relations[2],
            vec![
                vec![Value::I64(0)],
                vec![Value::I64(0)],
                vec![Value::I64(1)],
            ],
        );
        model
    }

    fn count_sum_fixture() -> (
        SemanticContext,
        SemanticRegistry,
        SemanticId,
        SemanticId,
        [SemanticId; 3],
        FiniteModel,
    ) {
        let key_eq = SemanticId::new(1_398_010);
        let f64_eq = SemanticId::new(1_398_011);
        let mut registry = SemanticRegistry::default();
        let key_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let f64_digest = registry.install_equivalence(EquivalenceModule::F64Bitwise);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1_398_010));
        environment.pin_module(key_eq, key_digest);
        environment.pin_module(f64_eq, f64_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(1_398_010));
        let relations = [
            SemanticId::new(1_398_110),
            SemanticId::new(1_398_111),
            SemanticId::new(1_398_112),
        ];
        schema
            .define_relation(RelationDef {
                id: relations[0],
                columns: vec![
                    TypeExpr::Scalar(ScalarType::I64),
                    TypeExpr::Scalar(ScalarType::F64),
                ],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![key_eq, f64_eq],
                },
            })
            .unwrap();
        for relation in &relations[1..] {
            schema
                .define_relation(RelationDef {
                    id: *relation,
                    columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![key_eq],
                    },
                })
                .unwrap();
        }
        let mut model = FiniteModel::default();
        model.relations.insert(
            relations[0],
            vec![
                vec![Value::I64(0), Value::F64Bits(1.5_f64.to_bits())],
                vec![Value::I64(0), Value::F64Bits(2.25_f64.to_bits())],
                vec![Value::I64(1), Value::F64Bits((-3.0_f64).to_bits())],
            ],
        );
        model.relations.insert(
            relations[1],
            vec![
                vec![Value::I64(0)],
                vec![Value::I64(1)],
                vec![Value::I64(1)],
            ],
        );
        model.relations.insert(
            relations[2],
            vec![
                vec![Value::I64(0)],
                vec![Value::I64(0)],
                vec![Value::I64(1)],
            ],
        );
        (
            SemanticContext {
                schema,
                environment,
            },
            registry,
            key_eq,
            f64_eq,
            relations,
            model,
        )
    }

    fn count_sum_input(relations: [SemanticId; 3], key_eq: SemanticId) -> RelExpr {
        RelExpr::JoinEq {
            left: Box::new(RelExpr::JoinEq {
                left: Box::new(RelExpr::Scan(relations[0])),
                right: Box::new(RelExpr::Scan(relations[1])),
                left_column: 0,
                right_column: 0,
                equivalence: key_eq,
            }),
            right: Box::new(RelExpr::Scan(relations[2])),
            left_column: 0,
            right_column: 0,
            equivalence: key_eq,
        }
    }

    fn count_sum_queries(
        relations: [SemanticId; 3],
        key_eq: SemanticId,
        f64_eq: SemanticId,
    ) -> (RelExpr, RelExpr) {
        let input = count_sum_input(relations, key_eq);
        (
            RelExpr::Group {
                input: Box::new(input.clone()),
                group_columns: vec![],
                group_equivalences: vec![],
                aggregate: AggregateSpec::Count {
                    result_equivalence: key_eq,
                },
            },
            RelExpr::Group {
                input: Box::new(input),
                group_columns: vec![],
                group_equivalences: vec![],
                aggregate: AggregateSpec::ExactF64Sum {
                    value_column: 1,
                    result_equivalence: f64_eq,
                },
            },
        )
    }

    #[test]
    fn factor_blocker_direct_terminal_certificate_requires_gamma_alignment() {
        let (context, registry, key_eq, f64_eq, relations, _) = count_sum_fixture();
        let (count, _) = count_sum_queries(relations, key_eq, f64_eq);
        let owner = FactorProgram::compile(&count, &context, &registry).unwrap();
        let anti = RelExpr::AntiJoin {
            left: Box::new(RelExpr::Scan(relations[0])),
            right: Box::new(RelExpr::Scan(relations[1])),
            left_column: 0,
            right_column: 0,
            equivalence: key_eq,
        };
        let blocker = FactorBlockerProgram::compile(&anti, &context, &registry).unwrap();
        assert!(
            blocker
                .certify_direct_terminals(&anti, &owner, &context, &registry)
                .is_some()
        );

        let nested = RelExpr::AntiJoin {
            left: Box::new(RelExpr::Project {
                input: Box::new(RelExpr::Scan(relations[0])),
                columns: vec![0],
            }),
            right: Box::new(RelExpr::Scan(relations[1])),
            left_column: 0,
            right_column: 0,
            equivalence: key_eq,
        };
        let nested_blocker = FactorBlockerProgram::compile(&nested, &context, &registry).unwrap();
        assert!(
            nested_blocker
                .certify_direct_terminals(&nested, &owner, &context, &registry)
                .is_none()
        );

        let mut wrong_topology = owner.clone();
        let wrong_variable = FactorVariableId(wrong_topology.variables.len());
        let mut variables = wrong_topology.variables.to_vec();
        variables.push(FactorVariable {
            id: wrong_variable,
            equivalence: key_eq,
        });
        wrong_topology.variables = variables.into_boxed_slice();
        let mut factors = wrong_topology.factors.to_vec();
        for factor in &mut factors {
            if factor.relation == relations[1] {
                factor.bindings = factor
                    .bindings
                    .iter()
                    .cloned()
                    .map(|mut binding| {
                        if binding.column == 0 {
                            binding.variable = wrong_variable;
                        }
                        binding
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice();
            }
        }
        wrong_topology.factors = factors.into_boxed_slice();
        assert!(
            blocker
                .certify_direct_terminals(&anti, &wrong_topology, &context, &registry)
                .is_none()
        );
    }

    #[test]
    fn factor_blocker_nested_terminal_certificate_tracks_occurrence_gamma() {
        let (context, registry, key_eq, f64_eq, relations, model) = count_sum_fixture();
        let (count, _) = count_sum_queries(relations, key_eq, f64_eq);
        let owner = FactorProgram::compile(&count, &context, &registry).unwrap();
        let witness = owner.plan_decomposition().unwrap();
        let left = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(relations[0])),
            right: Box::new(RelExpr::Scan(relations[1])),
            left_column: 0,
            right_column: 0,
            equivalence: key_eq,
        };
        let anti = RelExpr::AntiJoin {
            left: Box::new(left),
            right: Box::new(RelExpr::Scan(relations[2])),
            left_column: 0,
            right_column: 0,
            equivalence: key_eq,
        };
        let blocker = FactorBlockerProgram::compile(&anti, &context, &registry).unwrap();
        assert!(
            blocker
                .certify_nested_terminals(&anti, &count, &owner, &witness, &context, &registry,)
                .is_some()
        );
        assert!(
            blocker
                .certify_direct_terminals(&anti, &owner, &context, &registry)
                .is_none()
        );

        let (_, stats) =
            RelObservationForest::build_with_stats(&[count, anti], &model, &context, &registry)
                .unwrap();
        assert_eq!(stats.factor_blocker_terminal_candidates, 0);
        assert_eq!(stats.factor_blocker_nested_terminal_candidates, 1);
        assert_eq!(stats.factor_blocker_projection_authorities, 1);
        assert_eq!(stats.factor_blocker_shared_terminal_routes, 1);
        assert!(stats.factor_blocker_terminal_duplicate_units_avoided > 0);
    }

    fn assert_relation_semantic_parity(
        actual: &RelationValue,
        expected: &RelationValue,
        expression: &RelExpr,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) {
        let delta = RelationDelta::between_values(
            actual,
            expected,
            expression.typecheck(context, registry).unwrap(),
            context,
            registry,
        )
        .unwrap();
        assert!(delta.is_empty(), "semantic parity delta: {delta:?}");
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "shared-terminal regression keeps node-identity reuse, mixed mutation and exact delta replay in one lifecycle"
    )]
    fn forest_routes_nested_blocker_through_shared_join_authority() {
        let (context, registry, key_eq, f64_eq, relations, mut model) = count_sum_fixture();
        let (count, _) = count_sum_queries(relations, key_eq, f64_eq);
        let left = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(relations[0])),
            right: Box::new(RelExpr::Scan(relations[1])),
            left_column: 0,
            right_column: 0,
            equivalence: key_eq,
        };
        let anti = RelExpr::AntiJoin {
            left: Box::new(left.clone()),
            right: Box::new(RelExpr::Scan(relations[2])),
            left_column: 0,
            right_column: 0,
            equivalence: key_eq,
        };
        let roots = [count, anti.clone(), left.clone()];
        let (mut forest, stats) =
            RelObservationForest::build_with_stats(&roots, &model, &context, &registry).unwrap();
        assert_eq!(stats.factor_blocker_nested_terminal_candidates, 1);
        assert_eq!(stats.factor_blocker_shared_terminal_routes, 1);
        assert!(stats.factor_blocker_terminal_duplicate_units_avoided > 0);
        let (anti_left, _) = forest.test_root_binary_inputs(1).unwrap();
        assert_eq!(Some(anti_left), forest.root_node(2));

        forest.bind_revision(RevisionId::new(0)).unwrap();
        for step in 0..96_usize {
            let relation = relations[step % relations.len()];
            let rows = model.relations.get_mut(&relation).unwrap();
            let remove = step % 3 == 0 && !rows.is_empty();
            let delta = if remove {
                let row = rows.remove((step * 5) % rows.len());
                RelationDelta {
                    inserted: Vec::new(),
                    removed: vec![row],
                    result_type: RelExpr::Scan(relation)
                        .typecheck(&context, &registry)
                        .unwrap(),
                }
            } else {
                let key = i64::try_from((step * 7) % 5).unwrap();
                let row = if relation == relations[0] {
                    vec![
                        Value::I64(key),
                        Value::F64Bits(f64::from(u32::try_from(step % 23).unwrap()).to_bits()),
                    ]
                } else {
                    vec![Value::I64(key)]
                };
                rows.push(row.clone());
                RelationDelta {
                    inserted: vec![row],
                    removed: Vec::new(),
                    result_type: RelExpr::Scan(relation)
                        .typecheck(&context, &registry)
                        .unwrap(),
                }
            };
            let old_output = forest.root_output_value(1, &context, &registry).unwrap();
            let revision = RevisionId::new(u64::try_from(step + 1).unwrap());
            let (candidate, effects, _) = forest
                .candidate_from_relation_deltas_for_revision_with_stats(
                    revision,
                    &BTreeMap::from([(relation, delta)]),
                    &context,
                    &registry,
                )
                .unwrap();
            let expected = anti.evaluate(&model, &context, &registry).unwrap();
            let candidate_output = candidate.root_output_value(1, &context, &registry).unwrap();
            assert_relation_semantic_parity(
                &candidate_output,
                &expected,
                &anti,
                &context,
                &registry,
            );
            assert_relation_semantic_parity(
                &effects[1]
                    .apply_to_value(old_output, &context, &registry)
                    .unwrap(),
                &expected,
                &anti,
                &context,
                &registry,
            );
            forest = candidate;
        }
    }

    #[test]
    fn forest_reports_certified_blocker_terminal_candidate_without_forcing_fusion() {
        let (context, registry, key_eq, f64_eq, relations, model) = count_sum_fixture();
        let (count, _) = count_sum_queries(relations, key_eq, f64_eq);
        let anti = RelExpr::AntiJoin {
            left: Box::new(RelExpr::Scan(relations[0])),
            right: Box::new(RelExpr::Scan(relations[1])),
            left_column: 0,
            right_column: 0,
            equivalence: key_eq,
        };
        let roots = [count, anti];
        let (_, stats) =
            RelObservationForest::build_with_stats(&roots, &model, &context, &registry).unwrap();
        assert_eq!(stats.factor_blocker_terminal_candidates, 1);
        assert_eq!(stats.factor_workload_selected_owners, 1);
        assert_eq!(stats.factor_blocker_projection_authorities, 1);
        assert!(stats.factor_blocker_projection_retained_units > 0);
    }

    #[test]
    fn forest_interns_duplicate_nested_terminal_identity_and_costs_it_once() {
        let (context, registry, key_eq, f64_eq, relations, model) = count_sum_fixture();
        let (count, _) = count_sum_queries(relations, key_eq, f64_eq);
        let anti = RelExpr::AntiJoin {
            left: Box::new(RelExpr::JoinEq {
                left: Box::new(RelExpr::Scan(relations[0])),
                right: Box::new(RelExpr::Scan(relations[1])),
                left_column: 0,
                right_column: 0,
                equivalence: key_eq,
            }),
            right: Box::new(RelExpr::Scan(relations[2])),
            left_column: 0,
            right_column: 0,
            equivalence: key_eq,
        };
        let roots = [count, anti.clone(), anti];
        let (_, stats) =
            RelObservationForest::build_with_stats(&roots, &model, &context, &registry).unwrap();
        assert_eq!(stats.factor_blocker_nested_terminal_candidates, 2);
        assert_eq!(stats.factor_blocker_terminal_unique_identities, 1);
        assert_eq!(stats.factor_blocker_terminal_aliases, 1);
        assert_eq!(stats.factor_blocker_shared_terminal_routes, 1);
        assert!(stats.factor_blocker_terminal_duplicate_units_avoided > 0);
    }

    #[test]
    fn persistent_factor_resource_formula_tracks_indexes_across_candidate_updates() {
        let (context, registry, key_eq, f64_eq, relations, mut model) = count_sum_fixture();
        let (count, _) = count_sum_queries(relations, key_eq, f64_eq);
        let program = FactorProgram::compile(&count, &context, &registry).unwrap();
        let mut state = PersistentFactorState::build(program, &model, &context, &registry)
            .unwrap()
            .unwrap();
        assert!(state.verify_retained_unit_invariants());

        for step in 0..64_i64 {
            let row = vec![
                Value::I64(step % 4),
                Value::F64Bits((f64::from(i32::try_from(step).unwrap()) + 0.5).to_bits()),
            ];
            model
                .relations
                .get_mut(&relations[0])
                .unwrap()
                .push(row.clone());
            let delta = RelationDelta {
                inserted: vec![row],
                removed: Vec::new(),
                result_type: RelExpr::Scan(relations[0])
                    .typecheck(&context, &registry)
                    .unwrap(),
            };
            let planned = state
                .plan_update(
                    &BTreeMap::from([(relations[0], delta)]),
                    &context,
                    &registry,
                )
                .unwrap()
                .unwrap();
            state.commit_patch(PersistentFactorState::planned_patch(planned));
            assert!(state.verify_retained_unit_invariants());
        }
    }

    #[test]
    fn observation_forest_shares_certified_count_and_exact_f64_sum_payload() {
        let (context, registry, key_eq, f64_eq, relations, mut model) = count_sum_fixture();
        let (count, sum) = count_sum_queries(relations, key_eq, f64_eq);
        let sum_program =
            FactorProgram::compile(&sum, &context, &registry).expect("SUM factor program");
        assert!(matches!(
            sum_program.observable,
            FactorObservable::ExactF64Sum { .. }
        ));
        let witness = sum_program.plan_decomposition().expect("SUM decomposition");
        assert!(
            sum_program
                .check_certificate(&sum, &witness, &context, &registry)
                .is_some()
        );

        let roots = [count.clone(), sum.clone()];
        let (mut forest, stats) =
            RelObservationForest::build_with_stats(&roots, &model, &context, &registry).unwrap();
        assert_eq!(stats.factor_program_roots, 2);
        assert_eq!(stats.factor_program_shared_state_roots, 1);
        assert_eq!(stats.factor_workload_selected_owners, 1);
        assert_eq!(forest.unique_node_count(), 3);
        let reverse_roots = [sum.clone(), count.clone()];
        let (reverse, reverse_stats) =
            RelObservationForest::build_with_stats(&reverse_roots, &model, &context, &registry)
                .unwrap();
        assert_eq!(reverse_stats.factor_program_shared_state_roots, 1);
        assert_eq!(reverse_stats.factor_workload_selected_owners, 1);
        assert_eq!(reverse.unique_node_count(), 3);
        for (route, query) in reverse_roots.iter().enumerate() {
            assert_eq!(
                reverse
                    .root_output_value(route, &context, &registry)
                    .unwrap(),
                query.evaluate(&model, &context, &registry).unwrap()
            );
        }
        for (route, query) in roots.iter().enumerate() {
            assert_eq!(
                forest
                    .root_output_value(route, &context, &registry)
                    .unwrap(),
                query.evaluate(&model, &context, &registry).unwrap()
            );
        }
        let before_outputs = roots
            .iter()
            .enumerate()
            .map(|(route, _)| {
                forest
                    .root_output_value(route, &context, &registry)
                    .unwrap()
            })
            .collect::<Vec<_>>();

        forest.bind_revision(RevisionId::new(0)).unwrap();
        let inserted = vec![Value::I64(1), Value::F64Bits(4.5_f64.to_bits())];
        let delta = RelationDelta {
            inserted: vec![inserted.clone()],
            removed: vec![],
            result_type: RelExpr::Scan(relations[0])
                .typecheck(&context, &registry)
                .unwrap(),
        };
        let deltas = BTreeMap::from([(relations[0], delta)]);
        let (candidate, effects, visited) = forest
            .candidate_from_relation_deltas_for_revision_with_stats(
                RevisionId::new(1),
                &deltas,
                &context,
                &registry,
            )
            .unwrap();
        assert_eq!(visited, 1);
        assert_eq!(effects.len(), 2);
        assert!(effects.iter().all(|effect| !effect.is_empty()));
        model
            .relations
            .get_mut(&relations[0])
            .unwrap()
            .push(inserted);
        for (route, query) in roots.iter().enumerate() {
            let candidate_output = candidate
                .root_output_value(route, &context, &registry)
                .unwrap();
            assert_eq!(
                candidate_output,
                query.evaluate(&model, &context, &registry).unwrap()
            );
            assert_eq!(
                effects[route]
                    .apply_to_value(before_outputs[route].clone(), &context, &registry)
                    .unwrap(),
                candidate_output
            );
        }
    }

    #[test]
    fn compiles_single_gamma_count_into_factor_ir() {
        let (context, registry, eq, relations) = fixture();
        let program =
            FactorProgram::compile(&count_query(relations, eq), &context, &registry).unwrap();
        assert_eq!(program.variables.len(), 1);
        assert_eq!(program.factors.len(), 3);
        assert_eq!(program.variables[0].equivalence, eq);
        assert!(
            program
                .factors
                .iter()
                .all(|factor| factor.bindings.len() == 1)
        );
    }

    #[test]
    fn factor_program_decomposition_checker_covers_global_and_group_boundary() {
        let (context, registry, eq, relations) = fixture();
        let global = FactorProgram::compile(&count_query(relations, eq), &context, &registry)
            .expect("global count factor program");
        let witness = global.plan_decomposition().expect("global decomposition");
        let stats = global
            .check_decomposition(&witness)
            .expect("checked global decomposition");
        assert_eq!(stats.width, 1);
        assert_eq!(stats.message_count, 2);
        assert!(global.observable.boundary().is_empty());

        let grouped =
            FactorProgram::compile(&grouped_count_query(relations, eq), &context, &registry)
                .expect("grouped count factor program");
        assert_eq!(grouped.observable.boundary().len(), 1);
        let grouped_witness = grouped.plan_decomposition().expect("grouped decomposition");
        let grouped_stats = grouped
            .check_decomposition(&grouped_witness)
            .expect("checked grouped decomposition");
        assert_eq!(grouped_stats.width, 1);
        assert_eq!(grouped_stats.message_count, 1);
        let factor_state =
            PersistentFactorState::build(grouped.clone(), &model(relations), &context, &registry)
                .unwrap()
                .expect("exact primitive boundary has a canonical section");
        let grouped_query = grouped_count_query(relations, eq);
        let grouped_type = grouped_query.typecheck(&context, &registry).unwrap();
        assert_eq!(
            factor_state.output_value(&grouped_type).unwrap(),
            grouped_query
                .evaluate(&model(relations), &context, &registry)
                .unwrap()
        );

        let mut corrupted = grouped_witness;
        corrupted.messages[0].separator = Box::new([]);
        assert!(grouped.check_decomposition(&corrupted).is_none());

        let mut forged = global.clone();
        forged.factors[0].relation = relations[2];
        let forged_witness = forged.plan_decomposition().expect("forged decomposition");
        assert!(
            forged
                .check_certificate(
                    &count_query(relations, eq),
                    &forged_witness,
                    &context,
                    &registry,
                )
                .is_none()
        );
    }

    #[test]
    fn factor_program_count_matches_rel_expr_and_self_join_delta() {
        let (context, registry, eq, relations) = fixture();
        let query = count_query(relations, eq);
        let mut model = model(relations);
        let program = FactorProgram::compile(&query, &context, &registry).unwrap();
        let state = PersistentFactorState::build(program, &model, &context, &registry)
            .unwrap()
            .unwrap();
        let evaluated = query.evaluate(&model, &context, &registry).unwrap();
        assert_eq!(
            state.total().to_u64(),
            Some(match evaluated.rows()[0][0] {
                Value::I64(v) => u64::try_from(v).unwrap(),
                _ => unreachable!(),
            })
        );

        let self_query = count_query([relations[0], relations[0], relations[0]], eq);
        let program = FactorProgram::compile(&self_query, &context, &registry).unwrap();
        let mut self_state = PersistentFactorState::build(program, &model, &context, &registry)
            .unwrap()
            .unwrap();
        let delta = RelationDelta {
            inserted: vec![vec![Value::I64(1)]],
            removed: vec![],
            result_type: RelExpr::Scan(relations[0])
                .typecheck(&context, &registry)
                .unwrap(),
        };
        self_state
            .apply_delta(relations[0], &delta, &context, &registry)
            .unwrap();
        model
            .relations
            .get_mut(&relations[0])
            .unwrap()
            .push(vec![Value::I64(1)]);
        let evaluated = self_query.evaluate(&model, &context, &registry).unwrap();
        let expected = match evaluated.rows()[0][0] {
            Value::I64(v) => u64::try_from(v).unwrap(),
            _ => unreachable!(),
        };
        assert_eq!(self_state.total().to_u64(), Some(expected));
    }

    #[test]
    fn grouped_factor_program_uses_canonical_section_and_matches_delta_rebuild() {
        let (context, registry, eq, relations) = fixture();
        let query = grouped_count_query(relations, eq);
        let mut model = model(relations);
        let program = FactorProgram::compile(&query, &context, &registry).unwrap();
        let mut state = PersistentFactorState::build(program.clone(), &model, &context, &registry)
            .unwrap()
            .expect("I64Exact boundary has a canonical section");
        let result_type = query.typecheck(&context, &registry).unwrap();
        assert_eq!(
            state.output_value(&result_type).unwrap(),
            query.evaluate(&model, &context, &registry).unwrap()
        );

        let delta = RelationDelta {
            inserted: vec![vec![Value::I64(1)]],
            removed: vec![],
            result_type: RelExpr::Scan(relations[0])
                .typecheck(&context, &registry)
                .unwrap(),
        };
        let mut deltas = BTreeMap::new();
        deltas.insert(relations[0], delta.clone());
        let planned = state
            .plan_update(&deltas, &context, &registry)
            .unwrap()
            .unwrap();
        assert_eq!(PersistentFactorState::planned_root_delta_rows(&planned), 1);
        let effect = state
            .project_update(&planned, &program, &result_type, &context, &registry)
            .unwrap();
        let patch = PersistentFactorState::planned_patch(planned);
        state.commit_patch(patch);
        model
            .relations
            .get_mut(&relations[0])
            .unwrap()
            .push(vec![Value::I64(1)]);
        assert_eq!(
            state.output_value(&result_type).unwrap(),
            query.evaluate(&model, &context, &registry).unwrap()
        );
        assert!(!effect.is_empty());
    }

    #[test]
    fn observation_forest_executes_factor_program_as_one_owner_plus_projection() {
        let (context, registry, eq, relations) = fixture();
        let query = count_query(relations, eq);
        let mut model = model(relations);
        let (mut forest, stats) = RelObservationForest::build_with_stats(
            std::slice::from_ref(&query),
            &model,
            &context,
            &registry,
        )
        .unwrap();
        assert_eq!(stats.factor_program_roots, 1);
        assert_eq!(stats.factor_program_certified_roots, 1);
        assert_eq!(forest.unique_node_count(), 2);
        assert_eq!(
            forest.root_output_value(0, &context, &registry).unwrap(),
            query.evaluate(&model, &context, &registry).unwrap()
        );

        forest.bind_revision(RevisionId::new(0)).unwrap();
        let delta = RelationDelta {
            inserted: vec![vec![Value::I64(1)]],
            removed: vec![],
            result_type: RelExpr::Scan(relations[0])
                .typecheck(&context, &registry)
                .unwrap(),
        };
        let deltas = BTreeMap::from([(relations[0], delta)]);
        let (candidate, effects, visited) = forest
            .candidate_from_relation_deltas_for_revision_with_stats(
                RevisionId::new(1),
                &deltas,
                &context,
                &registry,
            )
            .unwrap();
        assert_eq!(visited, 1);
        model
            .relations
            .get_mut(&relations[0])
            .unwrap()
            .push(vec![Value::I64(1)]);
        assert_eq!(
            candidate.root_output_value(0, &context, &registry).unwrap(),
            query.evaluate(&model, &context, &registry).unwrap()
        );
        assert_eq!(effects.len(), 1);
        assert_eq!(effects[0].removed.len(), 1);
        assert_eq!(effects[0].inserted.len(), 1);

        let self_query = count_query([relations[0], relations[0], relations[0]], eq);
        let mut self_forest = RelObservationForest::build(
            std::slice::from_ref(&self_query),
            &model,
            &context,
            &registry,
        )
        .unwrap();
        assert_eq!(self_forest.unique_node_count(), 2);
        self_forest.bind_revision(RevisionId::new(1)).unwrap();
        let delta = RelationDelta {
            inserted: vec![vec![Value::I64(0)]],
            removed: vec![],
            result_type: RelExpr::Scan(relations[0])
                .typecheck(&context, &registry)
                .unwrap(),
        };
        let deltas = BTreeMap::from([(relations[0], delta)]);
        let (candidate, _, visited) = self_forest
            .candidate_from_relation_deltas_for_revision_with_stats(
                RevisionId::new(2),
                &deltas,
                &context,
                &registry,
            )
            .unwrap();
        assert_eq!(visited, 1);
        model
            .relations
            .get_mut(&relations[0])
            .unwrap()
            .push(vec![Value::I64(0)]);
        assert_eq!(
            candidate.root_output_value(0, &context, &registry).unwrap(),
            self_query.evaluate(&model, &context, &registry).unwrap()
        );
    }

    #[test]
    fn factor_support_empty_boundary_is_exact_exists_algebra() {
        let (context, registry, eq, relations) = fixture();
        let query = exists_query(relations, eq);
        let program = FactorProgram::compile(&query, &context, &registry)
            .expect("certified Exists factor program");
        assert!(matches!(
            program.observable,
            FactorObservable::Support { ref boundary } if boundary.is_empty()
        ));
        let result_type = query.typecheck(&context, &registry).unwrap();

        let empty = FiniteModel::default();
        let empty_state =
            PersistentFactorState::build(program.clone(), &empty, &context, &registry)
                .unwrap()
                .expect("empty Factor state");
        assert_eq!(
            empty_state.output_value(&result_type).unwrap(),
            query.evaluate(&empty, &context, &registry).unwrap()
        );

        let populated = model(relations);
        let populated_state =
            PersistentFactorState::build(program, &populated, &context, &registry)
                .unwrap()
                .expect("populated Factor state");
        assert_eq!(
            populated_state.output_value(&result_type).unwrap(),
            query.evaluate(&populated, &context, &registry).unwrap()
        );
    }

    #[test]
    fn observation_forest_factor_owner_stays_admitted_from_empty_world_and_births_support() {
        let (context, registry, eq, relations) = fixture();
        let grouped = grouped_count_query(relations, eq);
        let support = support_query(relations, eq);
        let roots = [grouped.clone(), support.clone()];
        let empty = FiniteModel::default();
        let (mut forest, stats) =
            RelObservationForest::build_with_stats(&roots, &empty, &context, &registry).unwrap();

        assert_eq!(stats.factor_program_certified_roots, 2);
        assert_eq!(stats.factor_workload_selected_owners, 1);
        assert_eq!(forest.unique_node_count(), 3);
        assert!(
            forest
                .root_output_value(1, &context, &registry)
                .unwrap()
                .rows()
                .is_empty()
        );

        forest.bind_revision(RevisionId::new(0)).unwrap();
        let deltas = relations
            .iter()
            .copied()
            .map(|relation| {
                (
                    relation,
                    RelationDelta {
                        inserted: vec![vec![Value::I64(7)]],
                        removed: vec![],
                        result_type: RelExpr::Scan(relation)
                            .typecheck(&context, &registry)
                            .unwrap(),
                    },
                )
            })
            .collect::<BTreeMap<_, _>>();
        let (candidate, effects, visited) = forest
            .candidate_from_relation_deltas_for_revision_with_stats(
                RevisionId::new(1),
                &deltas,
                &context,
                &registry,
            )
            .unwrap();
        assert_eq!(visited, 1);
        assert_eq!(effects[1].inserted.len(), 1);
        assert_eq!(effects[1].removed.len(), 0);

        let mut next = FiniteModel::default();
        for relation in relations {
            next.relations.insert(relation, vec![vec![Value::I64(7)]]);
        }
        assert_eq!(
            candidate.root_output_value(1, &context, &registry).unwrap(),
            support.evaluate(&next, &context, &registry).unwrap()
        );
    }

    #[test]
    fn observation_forest_support_projection_shares_factor_owner_and_emits_only_on_zero_crossing() {
        let (context, registry, eq, relations) = fixture();
        let grouped = grouped_count_query(relations, eq);
        let support = support_query(relations, eq);
        let model = model(relations);
        let roots = [grouped.clone(), support.clone()];
        let (mut forest, stats) =
            RelObservationForest::build_with_stats(&roots, &model, &context, &registry).unwrap();

        assert_eq!(stats.factor_program_roots, 2);
        assert_eq!(stats.factor_workload_selected_owners, 1);
        assert_eq!(forest.unique_node_count(), 3);
        assert_eq!(
            forest.root_output_value(1, &context, &registry).unwrap(),
            support.evaluate(&model, &context, &registry).unwrap()
        );

        forest.bind_revision(RevisionId::new(0)).unwrap();
        let duplicate_delta = RelationDelta {
            inserted: vec![vec![Value::I64(1)]],
            removed: vec![],
            result_type: RelExpr::Scan(relations[0])
                .typecheck(&context, &registry)
                .unwrap(),
        };
        let (_, effects, visited) = forest
            .candidate_from_relation_deltas_for_revision_with_stats(
                RevisionId::new(1),
                &BTreeMap::from([(relations[0], duplicate_delta)]),
                &context,
                &registry,
            )
            .unwrap();
        assert_eq!(visited, 1);
        assert!(!effects[0].is_empty());
        assert!(
            effects[1].is_empty(),
            "support must ignore positive-to-positive mass changes"
        );

        let zero_crossing_delta = RelationDelta {
            inserted: vec![],
            removed: vec![vec![Value::I64(0)]],
            result_type: RelExpr::Scan(relations[1])
                .typecheck(&context, &registry)
                .unwrap(),
        };
        let (candidate, effects, visited) = forest
            .candidate_from_relation_deltas_for_revision_with_stats(
                RevisionId::new(1),
                &BTreeMap::from([(relations[1], zero_crossing_delta)]),
                &context,
                &registry,
            )
            .unwrap();
        assert_eq!(visited, 1);
        assert!(
            !effects[1].is_empty(),
            "support must emit on positive-to-zero crossing"
        );
        let mut next = model.clone();
        next.relations
            .get_mut(&relations[1])
            .unwrap()
            .retain(|row| row != &vec![Value::I64(0)]);
        assert_eq!(
            candidate.root_output_value(1, &context, &registry).unwrap(),
            support.evaluate(&next, &context, &registry).unwrap()
        );
    }

    #[test]
    fn observation_forest_ordered_payload_shares_one_factor_owner_and_keeps_k_projection_only() {
        let (mut context, mut registry, eq, relations) = fixture();
        let ordering = SemanticId::new(1_398_050);
        let ordering_digest = registry.install_ordering(OrderingModule::I64Ascending);
        context.environment.pin_module(ordering, ordering_digest);

        let grouped = grouped_count_query(relations, eq);
        let top_one = RelExpr::TopKWithTies {
            input: Box::new(grouped.clone()),
            column: 1,
            ordering,
            direction: OrderDirection::Descending,
            k: 1,
        };
        let top_two = RelExpr::TopKWithTies {
            input: Box::new(grouped.clone()),
            column: 1,
            ordering,
            direction: OrderDirection::Descending,
            k: 2,
        };
        let model = model(relations);
        let roots = [grouped.clone(), top_one.clone(), top_two.clone()];
        let (mut forest, stats) =
            RelObservationForest::build_with_stats(&roots, &model, &context, &registry).unwrap();

        assert_eq!(stats.factor_program_certified_roots, 3);
        assert_eq!(stats.factor_workload_selected_owners, 1);
        assert_eq!(forest.unique_node_count(), 4);
        for (route, root) in roots.iter().enumerate() {
            assert_eq!(
                forest
                    .root_output_value(route, &context, &registry)
                    .unwrap(),
                root.evaluate(&model, &context, &registry).unwrap()
            );
        }

        forest.bind_revision(RevisionId::new(0)).unwrap();
        let delta = RelationDelta {
            inserted: vec![vec![Value::I64(1)]],
            removed: vec![],
            result_type: RelExpr::Scan(relations[0])
                .typecheck(&context, &registry)
                .unwrap(),
        };
        let old_top_one = forest.root_output_value(1, &context, &registry).unwrap();
        let (candidate, effects, visited) = forest
            .candidate_from_relation_deltas_for_revision_with_stats(
                RevisionId::new(1),
                &BTreeMap::from([(relations[0], delta)]),
                &context,
                &registry,
            )
            .unwrap();
        assert_eq!(visited, 1);

        let mut next = model.clone();
        next.relations
            .get_mut(&relations[0])
            .unwrap()
            .push(vec![Value::I64(1)]);
        assert_eq!(
            candidate.root_output_value(1, &context, &registry).unwrap(),
            top_one.evaluate(&next, &context, &registry).unwrap()
        );
        assert_eq!(
            effects[1]
                .apply_to_value(old_top_one, &context, &registry)
                .unwrap(),
            candidate.root_output_value(1, &context, &registry).unwrap()
        );
        assert_eq!(
            candidate.root_output_value(2, &context, &registry).unwrap(),
            top_two.evaluate(&next, &context, &registry).unwrap()
        );
    }

    #[test]
    fn observation_forest_shares_one_factor_state_across_global_and_grouped_count() {
        let (context, registry, eq, relations) = fixture();
        let global = count_query(relations, eq);
        let grouped = grouped_count_query(relations, eq);
        let mut model = model(relations);
        let roots = [global.clone(), grouped.clone()];
        let (mut forest, stats) =
            RelObservationForest::build_with_stats(&roots, &model, &context, &registry).unwrap();

        assert_eq!(stats.factor_program_roots, 2);
        assert_eq!(stats.factor_program_certified_roots, 2);
        assert_eq!(stats.factor_program_shared_state_roots, 1);
        assert_eq!(stats.factor_workload_candidate_states, 2);
        assert_eq!(stats.factor_workload_selected_owners, 1);
        assert!(stats.factor_workload_estimated_retained_units > 0);
        assert_eq!(forest.unique_node_count(), 3);
        assert_ne!(forest.root_node(0), forest.root_node(1));
        assert_eq!(forest.root_expression(0), Some(&global));
        assert_eq!(forest.root_expression(1), Some(&grouped));
        let before_outputs = [
            forest.root_output_value(0, &context, &registry).unwrap(),
            forest.root_output_value(1, &context, &registry).unwrap(),
        ];
        assert_eq!(
            forest.root_output_value(0, &context, &registry).unwrap(),
            global.evaluate(&model, &context, &registry).unwrap()
        );
        assert_eq!(
            forest.root_output_value(1, &context, &registry).unwrap(),
            grouped.evaluate(&model, &context, &registry).unwrap()
        );
        forest.bind_revision(RevisionId::new(0)).unwrap();
        let delta = RelationDelta {
            inserted: vec![vec![Value::I64(1)]],
            removed: vec![],
            result_type: RelExpr::Scan(relations[0])
                .typecheck(&context, &registry)
                .unwrap(),
        };
        let deltas = BTreeMap::from([(relations[0], delta)]);
        let (candidate, effects, visited) = forest
            .candidate_from_relation_deltas_for_revision_with_stats(
                RevisionId::new(1),
                &deltas,
                &context,
                &registry,
            )
            .unwrap();
        assert_eq!(visited, 1);
        assert_eq!(effects.len(), 2);
        assert!(!effects[0].is_empty());
        assert!(!effects[1].is_empty());

        model
            .relations
            .get_mut(&relations[0])
            .unwrap()
            .push(vec![Value::I64(1)]);
        assert_eq!(
            candidate.root_output_value(0, &context, &registry).unwrap(),
            global.evaluate(&model, &context, &registry).unwrap()
        );
        assert_eq!(
            candidate.root_output_value(1, &context, &registry).unwrap(),
            grouped.evaluate(&model, &context, &registry).unwrap()
        );
        for route in 0..2 {
            assert_eq!(
                effects[route]
                    .apply_to_value(before_outputs[route].clone(), &context, &registry)
                    .unwrap(),
                candidate
                    .root_output_value(route, &context, &registry)
                    .unwrap()
            );
        }
    }

    #[test]
    fn observation_forest_shared_factor_state_is_root_order_independent_with_downstream_fanout() {
        let (context, registry, eq, relations) = fixture();
        let global = count_query(relations, eq);
        let grouped = grouped_count_query(relations, eq);
        let global_type = global.typecheck(&context, &registry).unwrap();
        let kernel_schema::RelationSemantics::Set {
            column_equivalences,
        } = global_type.semantics
        else {
            panic!("global count result must be a Set relation")
        };
        let wrapped_global = RelExpr::Distinct {
            input: Box::new(global.clone()),
            column_equivalences,
        };
        let mut model = model(relations);
        let roots = [grouped, global, wrapped_global];
        let (mut forest, stats) =
            RelObservationForest::build_with_stats(&roots, &model, &context, &registry).unwrap();
        assert_eq!(stats.factor_program_shared_state_roots, 1);
        assert_eq!(forest.unique_node_count(), 4);
        for (route, expression) in roots.iter().enumerate() {
            assert_eq!(
                forest
                    .root_output_value(route, &context, &registry)
                    .unwrap(),
                expression.evaluate(&model, &context, &registry).unwrap()
            );
        }

        forest.bind_revision(RevisionId::new(0)).unwrap();
        let delta = RelationDelta {
            inserted: vec![vec![Value::I64(1)]],
            removed: vec![],
            result_type: RelExpr::Scan(relations[0])
                .typecheck(&context, &registry)
                .unwrap(),
        };
        let deltas = BTreeMap::from([(relations[0], delta)]);
        let (candidate, effects, visited) = forest
            .candidate_from_relation_deltas_for_revision_with_stats(
                RevisionId::new(1),
                &deltas,
                &context,
                &registry,
            )
            .unwrap();
        assert_eq!(visited, 2);
        assert_eq!(effects.len(), 3);
        model
            .relations
            .get_mut(&relations[0])
            .unwrap()
            .push(vec![Value::I64(1)]);
        for (route, expression) in roots.iter().enumerate() {
            assert_eq!(
                candidate
                    .root_output_value(route, &context, &registry)
                    .unwrap(),
                expression.evaluate(&model, &context, &registry).unwrap()
            );
        }
    }

    #[test]
    fn observation_forest_bootstraps_factor_program_from_retained_mass_catalog() {
        let (context, registry, eq, relations) = fixture();
        let query = count_query(relations, eq);
        let model = model(relations);
        let program = FactorProgram::compile(&query, &context, &registry).unwrap();
        let bindings = program.mass_seed_bindings().unwrap();
        let expected = [
            [(0_i64, 2_usize), (1, 1)],
            [(0_i64, 1_usize), (1, 2)],
            [(0_i64, 2_usize), (1, 1)],
        ];
        let mut catalog = FactorMassSeedCatalog::new();
        for (binding, masses) in bindings.into_vec().into_iter().zip(expected) {
            let seed = FactorMassSeed::from_joint_masses(
                binding.clone(),
                masses
                    .into_iter()
                    .map(|(key, mass)| (vec![CanonicalEqKey::I64(key)], mass)),
            )
            .unwrap();
            catalog.insert(binding, seed);
        }

        let (forest, stats) = RelObservationForest::build_with_stats_and_factor_mass_seeds(
            std::slice::from_ref(&query),
            &model,
            &context,
            &registry,
            &catalog,
        )
        .unwrap();
        assert_eq!(stats.factor_program_roots, 1);
        assert_eq!(stats.factor_mass_seed_hits, 3);
        assert_eq!(stats.factor_row_seed_factors, 0);
        assert_eq!(forest.unique_node_count(), 2);
        assert_eq!(
            forest.root_output_value(0, &context, &registry).unwrap(),
            query.evaluate(&model, &context, &registry).unwrap()
        );
    }
    #[test]
    fn factor_workload_cover_selects_fusion_only_when_cost_wins() {
        let x = FactorVariableId(0);
        let y = FactorVariableId(1);
        let requirements = [
            FactorObservationRequirement::new(
                vec![x],
                FactorPayloadCapability::Count,
                FactorBoundaryCapability::CanonicalSection,
            ),
            FactorObservationRequirement::new(
                vec![y],
                FactorPayloadCapability::Count,
                FactorBoundaryCapability::CanonicalSection,
            ),
        ];
        let narrow = [
            FactorStateCandidate::new(
                FactorStateCapability::new(
                    vec![x],
                    FactorPayloadCapability::Count,
                    FactorBoundaryCapability::CanonicalSection,
                ),
                40,
            ),
            FactorStateCandidate::new(
                FactorStateCapability::new(
                    vec![y],
                    FactorPayloadCapability::Count,
                    FactorBoundaryCapability::CanonicalSection,
                ),
                40,
            ),
            FactorStateCandidate::new(
                FactorStateCapability::new(
                    vec![x, y],
                    FactorPayloadCapability::Count,
                    FactorBoundaryCapability::CanonicalSection,
                )
                .retaining_projections(vec![vec![x], vec![y]]),
                60,
            ),
        ];
        let fused = FactorWorkloadPlan::synthesize(&requirements, &narrow).unwrap();
        assert_eq!(fused.selected_candidates(), &[2]);
        assert_eq!(fused.estimated_cost(), 60);

        let over_fused = [
            narrow[0].clone(),
            narrow[1].clone(),
            FactorStateCandidate::new(
                FactorStateCapability::new(
                    vec![x, y],
                    FactorPayloadCapability::Count,
                    FactorBoundaryCapability::CanonicalSection,
                )
                .retaining_projections(vec![vec![x], vec![y]]),
                100,
            ),
        ];
        let split = FactorWorkloadPlan::synthesize(&requirements, &over_fused).unwrap();
        assert_eq!(split.selected_candidates(), &[0, 1]);
        assert_eq!(split.estimated_cost(), 80);
    }

    #[test]
    fn factor_workload_capability_distinguishes_boundary_witness_authority() {
        let x = FactorVariableId(0);
        let requirement = FactorObservationRequirement::new(
            vec![x],
            FactorPayloadCapability::Count,
            FactorBoundaryCapability::RetainedRepresentative,
        );
        let canonical_only = FactorStateCapability::new(
            vec![x],
            FactorPayloadCapability::Count,
            FactorBoundaryCapability::CanonicalSection,
        );
        assert!(!canonical_only.covers(&requirement));
        let witnessed = FactorStateCapability::new(
            vec![x],
            FactorPayloadCapability::Count,
            FactorBoundaryCapability::RetainedRepresentative,
        );
        assert!(witnessed.covers(&requirement));
    }

    #[test]
    fn factor_workload_capability_models_order_as_shareable_overlay() {
        let x = FactorVariableId(0);
        let ordering = SemanticId::new(1_399_900);
        let topk_requirement = FactorObservationRequirement::with_overlays(
            vec![x],
            FactorPayloadCapability::Count,
            FactorBoundaryCapability::CanonicalSection,
            vec![FactorOverlayCapability::OrderedPayload(ordering)],
        );
        let plain = FactorStateCapability::new(
            vec![x],
            FactorPayloadCapability::Count,
            FactorBoundaryCapability::CanonicalSection,
        );
        assert!(!plain.covers(&topk_requirement));

        let ordered = FactorStateCapability::with_overlays(
            vec![x],
            FactorPayloadCapability::Count,
            FactorBoundaryCapability::CanonicalSection,
            vec![FactorOverlayCapability::OrderedPayload(ordering)],
        );
        assert!(ordered.covers(&topk_requirement));

        let ordinary_group = FactorObservationRequirement::new(
            vec![x],
            FactorPayloadCapability::Count,
            FactorBoundaryCapability::CanonicalSection,
        );
        assert!(ordered.covers(&ordinary_group));
    }
    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "one hostile regression builds the complete width-two schema, COUNT/SUM roots and candidate update"
    )]
    fn persistent_factor_owner_executes_width_two_count_and_sum_without_fallback() {
        let key_eq = SemanticId::new(1_398_020);
        let f64_eq = SemanticId::new(1_398_021);
        let mut registry = SemanticRegistry::default();
        let key_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let f64_digest = registry.install_equivalence(EquivalenceModule::F64Bitwise);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1_398_020));
        environment.pin_module(key_eq, key_digest);
        environment.pin_module(f64_eq, f64_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(1_398_020));
        let relations = [
            SemanticId::new(1_398_120),
            SemanticId::new(1_398_121),
            SemanticId::new(1_398_122),
        ];
        schema
            .define_relation(RelationDef {
                id: relations[0],
                columns: vec![
                    TypeExpr::Scalar(ScalarType::I64),
                    TypeExpr::Scalar(ScalarType::I64),
                    TypeExpr::Scalar(ScalarType::F64),
                ],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![key_eq, key_eq, f64_eq],
                },
            })
            .unwrap();
        for relation in &relations[1..] {
            schema
                .define_relation(RelationDef {
                    id: *relation,
                    columns: vec![
                        TypeExpr::Scalar(ScalarType::I64),
                        TypeExpr::Scalar(ScalarType::I64),
                    ],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![key_eq, key_eq],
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
                equivalence: key_eq,
            }),
            right: Box::new(RelExpr::Scan(relations[2])),
            left_column: 4,
            right_column: 0,
            equivalence: key_eq,
        };
        let count = RelExpr::Group {
            input: Box::new(joined.clone()),
            group_columns: vec![1],
            group_equivalences: vec![key_eq],
            aggregate: AggregateSpec::Count {
                result_equivalence: key_eq,
            },
        };
        let sum = RelExpr::Group {
            input: Box::new(joined),
            group_columns: vec![1],
            group_equivalences: vec![key_eq],
            aggregate: AggregateSpec::ExactF64Sum {
                value_column: 2,
                result_equivalence: f64_eq,
            },
        };
        let roots = [count.clone(), sum.clone()];
        let (mut forest, stats) =
            RelObservationForest::build_with_stats(&roots, &model, &context, &registry).unwrap();
        assert_eq!(stats.factor_program_roots, 2);
        assert_eq!(stats.factor_workload_selected_owners, 1);
        let sum_program = FactorProgram::compile(&sum, &context, &registry).unwrap();
        let witness = sum_program.plan_decomposition().unwrap();
        assert_eq!(sum_program.check_decomposition(&witness).unwrap().width, 2);
        for (route, query) in roots.iter().enumerate() {
            assert_eq!(
                forest
                    .root_output_value(route, &context, &registry)
                    .unwrap(),
                query.evaluate(&model, &context, &registry).unwrap()
            );
        }

        forest.bind_revision(RevisionId::new(0)).unwrap();
        let inserted = vec![Value::I64(20), Value::I64(32)];
        let delta = RelationDelta {
            inserted: vec![inserted.clone()],
            removed: vec![],
            result_type: RelExpr::Scan(relations[2])
                .typecheck(&context, &registry)
                .unwrap(),
        };
        let deltas = BTreeMap::from([(relations[2], delta)]);
        let (candidate, _, visited) = forest
            .candidate_from_relation_deltas_for_revision_with_stats(
                RevisionId::new(1),
                &deltas,
                &context,
                &registry,
            )
            .unwrap();
        assert_eq!(visited, 1);
        model
            .relations
            .get_mut(&relations[2])
            .unwrap()
            .push(inserted);
        for (route, query) in roots.iter().enumerate() {
            assert_eq!(
                candidate
                    .root_output_value(route, &context, &registry)
                    .unwrap(),
                query.evaluate(&model, &context, &registry).unwrap()
            );
        }
    }
}
