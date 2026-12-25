use crate::support_transition_law709::SupportLaw709;
#[cfg(test)]
use crate::{AdaptiveDelta, DeltaView, exact_delta_from_legacy, exact_delta_to_legacy_checked};
use crate::{
    CanonicalRowKey, ExactDelta, ExactDeltaSink, ExactDeltaView, MaterializedSetSupportState,
    PlannedDeltaEffect, RelQueryError, RelType, RelationValue, Row, apply_exact_to_natural,
    canonical_row_key, exact_natural_difference, relation_column_equivalences,
    relation_value_from_rows, validate_exact_delta_view_rows,
};
use kernel_persistent::PersistentOrdMap;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use super::{
    FactorDecompositionWitness, FactorProgram, FactorVariableId, checker_lower_join_tree,
    lower_join_tree,
};

const MAX_FACTOR_BLOCKER_RETAINED_UNITS: u64 = 1 << 24;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FactorBlockerKind {
    Difference,
    AntiJoin {
        left_column: usize,
        right_column: usize,
        equivalence: kernel_types::SemanticId,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FactorBlockerProgram {
    kind: FactorBlockerKind,
    left_type: RelType,
    right_type: RelType,
    result_type: RelType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct FactorBlockerTerminalCertificate {
    left_relation: kernel_types::SemanticId,
    right_relation: kernel_types::SemanticId,
    blocker_variable: Option<FactorVariableId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FactorNestedBlockerTerminalCertificate {
    left_occurrences: Box<[usize]>,
    right_occurrences: Box<[usize]>,
    left_key_source: (usize, usize),
    right_key_source: (usize, usize),
    blocker_variable: FactorVariableId,
    equivalence: kernel_types::SemanticId,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct FactorBlockerTerminalIdentity {
    left_occurrences: Box<[usize]>,
    right_occurrences: Box<[usize]>,
    left_key_source: (usize, usize),
    right_key_source: (usize, usize),
    blocker_variable: FactorVariableId,
    equivalence: kernel_types::SemanticId,
}

impl FactorNestedBlockerTerminalCertificate {
    #[must_use]
    pub(crate) fn identity(&self) -> FactorBlockerTerminalIdentity {
        FactorBlockerTerminalIdentity {
            left_occurrences: self.left_occurrences.clone(),
            right_occurrences: self.right_occurrences.clone(),
            left_key_source: self.left_key_source,
            right_key_source: self.right_key_source,
            blocker_variable: self.blocker_variable,
            equivalence: self.equivalence,
        }
    }
}

impl FactorBlockerProgram {
    #[must_use]
    pub(crate) fn compile(
        query: &crate::RelExpr,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Option<Self> {
        let result_type = query.typecheck(context, registry).ok()?;
        let (left, right, kind) = match query {
            crate::RelExpr::Difference { left, right } => {
                (left.as_ref(), right.as_ref(), FactorBlockerKind::Difference)
            }
            crate::RelExpr::AntiJoin {
                left,
                right,
                left_column,
                right_column,
                equivalence,
            } => (
                left.as_ref(),
                right.as_ref(),
                FactorBlockerKind::AntiJoin {
                    left_column: *left_column,
                    right_column: *right_column,
                    equivalence: *equivalence,
                },
            ),
            _ => return None,
        };
        Some(Self {
            kind,
            left_type: left.typecheck(context, registry).ok()?,
            right_type: right.typecheck(context, registry).ok()?,
            result_type,
        })
    }

    #[must_use]
    pub(crate) fn check_certificate(
        &self,
        query: &crate::RelExpr,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> bool {
        checker_compile_factor_blocker_program(query, context, registry).as_ref() == Some(self)
    }

    #[must_use]
    pub(crate) fn certify_direct_terminals(
        &self,
        query: &crate::RelExpr,
        owner: &FactorProgram,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Option<FactorBlockerTerminalCertificate> {
        if !self.check_certificate(query, context, registry) {
            return None;
        }
        let compiled = compile_direct_terminal_certificate(self, query, owner)?;
        let checked = checker_compile_direct_terminal_certificate(query, owner, context, registry)?;
        (compiled == checked).then_some(compiled)
    }

    #[must_use]
    pub(crate) fn certify_nested_terminals(
        &self,
        query: &crate::RelExpr,
        owner_expression: &crate::RelExpr,
        owner: &FactorProgram,
        witness: &FactorDecompositionWitness,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Option<FactorNestedBlockerTerminalCertificate> {
        if !self.check_certificate(query, context, registry)
            || owner
                .check_certificate(owner_expression, witness, context, registry)
                .is_none()
        {
            return None;
        }
        let compiled =
            compile_nested_terminal_certificate(query, owner_expression, owner, context)?;
        let checked = checker_compile_nested_terminal_certificate(
            query,
            owner_expression,
            owner,
            witness,
            context,
            registry,
        )?;
        (compiled == checked).then_some(compiled)
    }

    pub(crate) fn build_projection(
        &self,
        left: &RelationValue,
        right: &RelationValue,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PersistentFactorBlockerProjection, RelQueryError> {
        self.build_projection_bound(left, right, context, registry, None)
    }

    pub(crate) fn build_projection_bound(
        &self,
        left: &RelationValue,
        right: &RelationValue,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        source_binding: Option<&kernel_semantics::SchemaBinding>,
    ) -> Result<PersistentFactorBlockerProjection, RelQueryError> {
        PersistentFactorBlockerProjection::build(
            left,
            right,
            FactorBlockerProjectionBuildSpec {
                kind: &self.kind,
                left_type: self.left_type.clone(),
                right_type: self.right_type.clone(),
                result_type: self.result_type.clone(),
                context,
                registry,
                source_binding,
            },
        )
    }
}

fn owner_binding_at(
    owner: &FactorProgram,
    occurrence: usize,
    column: usize,
) -> Option<FactorVariableId> {
    owner
        .factors
        .get(occurrence)?
        .bindings
        .iter()
        .find(|binding| binding.column == column)
        .map(|binding| binding.variable)
}

fn owner_edge_matches(
    owner: &FactorProgram,
    first: (usize, usize),
    second: (usize, usize),
    equivalence: kernel_types::SemanticId,
) -> bool {
    owner_binding_at(owner, first.0, first.1)
        .zip(owner_binding_at(owner, second.0, second.1))
        .is_some_and(|(first, second)| {
            first == second
                && owner
                    .variables
                    .iter()
                    .any(|variable| variable.id == first && variable.equivalence == equivalence)
        })
}

type FactorTerminalEdge = ((usize, usize), (usize, usize), kernel_types::SemanticId);

fn compile_terminal_occurrence_embedding(
    relations: &[kernel_types::SemanticId],
    edges: &[FactorTerminalEdge],
    owner: &FactorProgram,
) -> Option<Box<[usize]>> {
    fn search(
        occurrence: usize,
        relations: &[kernel_types::SemanticId],
        edges: &[FactorTerminalEdge],
        owner: &FactorProgram,
        mapping: &mut [Option<usize>],
        used: &mut [bool],
    ) -> bool {
        if occurrence == relations.len() {
            return true;
        }
        for owner_occurrence in 0..owner.factors.len() {
            if used[owner_occurrence]
                || owner.factors[owner_occurrence].relation != relations[occurrence]
            {
                continue;
            }
            mapping[occurrence] = Some(owner_occurrence);
            let consistent = edges.iter().all(|(first, second, equivalence)| {
                let first_owner = mapping[first.0];
                let second_owner = mapping[second.0];
                match (first_owner, second_owner) {
                    (Some(first_owner), Some(second_owner)) => owner_edge_matches(
                        owner,
                        (first_owner, first.1),
                        (second_owner, second.1),
                        *equivalence,
                    ),
                    _ => true,
                }
            });
            if consistent {
                used[owner_occurrence] = true;
                if search(occurrence + 1, relations, edges, owner, mapping, used) {
                    return true;
                }
                used[owner_occurrence] = false;
            }
            mapping[occurrence] = None;
        }
        false
    }

    if relations.is_empty() || relations.len() > owner.factors.len() {
        return None;
    }
    let mut mapping = vec![None; relations.len()];
    let mut used = vec![false; owner.factors.len()];
    search(0, relations, edges, owner, &mut mapping, &mut used).then(|| {
        mapping
            .into_iter()
            .collect::<Option<Vec<_>>>()
            .expect("successful embedding must bind every occurrence")
            .into_boxed_slice()
    })
}

fn checker_terminal_occurrence_embedding(
    relations: &[kernel_types::SemanticId],
    edges: &[FactorTerminalEdge],
    owner: &FactorProgram,
) -> Option<Box<[usize]>> {
    fn enumerate(
        occurrence: usize,
        relations: &[kernel_types::SemanticId],
        edges: &[FactorTerminalEdge],
        owner: &FactorProgram,
        mapping: &mut Vec<usize>,
        used: &mut BTreeSet<usize>,
        answer: &mut Option<Vec<usize>>,
    ) {
        if answer.is_some() {
            return;
        }
        if occurrence == relations.len() {
            let valid = edges.iter().all(|(first, second, equivalence)| {
                owner_edge_matches(
                    owner,
                    (mapping[first.0], first.1),
                    (mapping[second.0], second.1),
                    *equivalence,
                )
            });
            if valid {
                *answer = Some(mapping.clone());
            }
            return;
        }
        for (owner_occurrence, factor) in owner.factors.iter().enumerate() {
            if factor.relation != relations[occurrence] || used.contains(&owner_occurrence) {
                continue;
            }
            used.insert(owner_occurrence);
            mapping.push(owner_occurrence);
            enumerate(
                occurrence + 1,
                relations,
                edges,
                owner,
                mapping,
                used,
                answer,
            );
            mapping.pop();
            used.remove(&owner_occurrence);
            if answer.is_some() {
                return;
            }
        }
    }

    if relations.is_empty() || relations.len() > owner.factors.len() {
        return None;
    }
    let mut answer = None;
    enumerate(
        0,
        relations,
        edges,
        owner,
        &mut Vec::with_capacity(relations.len()),
        &mut BTreeSet::new(),
        &mut answer,
    );
    answer.map(Vec::into_boxed_slice)
}

fn compile_nested_terminal_certificate(
    query: &crate::RelExpr,
    _owner_expression: &crate::RelExpr,
    owner: &FactorProgram,
    context: &kernel_schema::SemanticContext,
) -> Option<FactorNestedBlockerTerminalCertificate> {
    let crate::RelExpr::AntiJoin {
        left,
        right,
        left_column,
        right_column,
        equivalence,
    } = query
    else {
        return None;
    };
    let left_tree = lower_join_tree(left, context)?;
    let right_tree = lower_join_tree(right, context)?;
    let offset = left_tree.relations.len();
    if offset == 0 || right_tree.relations.is_empty() {
        return None;
    }

    let mut relations = left_tree.relations.clone();
    relations.extend(right_tree.relations.iter().copied());
    let mut edges = left_tree
        .equalities
        .iter()
        .map(|(first, second, edge_equivalence)| {
            (
                (first.occurrence, first.column),
                (second.occurrence, second.column),
                *edge_equivalence,
            )
        })
        .collect::<Vec<_>>();
    edges.extend(
        right_tree
            .equalities
            .iter()
            .filter_map(|(first, second, edge_equivalence)| {
                Some((
                    (first.occurrence.checked_add(offset)?, first.column),
                    (second.occurrence.checked_add(offset)?, second.column),
                    *edge_equivalence,
                ))
            }),
    );
    let left_key = *left_tree.outputs.get(*left_column)?;
    let right_key = *right_tree.outputs.get(*right_column)?;
    let terminal_left_key = (left_key.occurrence, left_key.column);
    let terminal_right_key = (right_key.occurrence.checked_add(offset)?, right_key.column);
    edges.push((terminal_left_key, terminal_right_key, *equivalence));

    let mapping = compile_terminal_occurrence_embedding(&relations, &edges, owner)?;
    let left_key_source = (mapping[terminal_left_key.0], terminal_left_key.1);
    let right_key_source = (mapping[terminal_right_key.0], terminal_right_key.1);
    let blocker_variable = owner_binding_at(owner, left_key_source.0, left_key_source.1)?;
    if owner_binding_at(owner, right_key_source.0, right_key_source.1)? != blocker_variable {
        return None;
    }
    Some(FactorNestedBlockerTerminalCertificate {
        left_occurrences: mapping[..offset].into(),
        right_occurrences: mapping[offset..].into(),
        left_key_source,
        right_key_source,
        blocker_variable,
        equivalence: *equivalence,
    })
}

#[allow(
    clippy::too_many_lines,
    reason = "independent nested-terminal checker re-lowers terminal topology and independently enumerates occurrence embeddings"
)]
fn checker_compile_nested_terminal_certificate(
    query: &crate::RelExpr,
    owner_expression: &crate::RelExpr,
    owner: &FactorProgram,
    witness: &FactorDecompositionWitness,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Option<FactorNestedBlockerTerminalCertificate> {
    let crate::RelExpr::AntiJoin {
        left,
        right,
        left_column,
        right_column,
        equivalence,
    } = query
    else {
        return None;
    };
    owner.check_certificate(owner_expression, witness, context, registry)?;
    let left_tree = checker_lower_join_tree(left, context)?;
    let right_tree = checker_lower_join_tree(right, context)?;
    let offset = left_tree.relations.len();
    if offset == 0 || right_tree.relations.is_empty() {
        return None;
    }
    let mut relations = left_tree.relations.clone();
    relations.extend(right_tree.relations.iter().copied());
    let mut edges = left_tree
        .equalities
        .iter()
        .map(|(first, second, edge_equivalence)| {
            (
                (first.occurrence, first.column),
                (second.occurrence, second.column),
                *edge_equivalence,
            )
        })
        .collect::<Vec<_>>();
    edges.extend(
        right_tree
            .equalities
            .iter()
            .filter_map(|(first, second, edge_equivalence)| {
                Some((
                    (first.occurrence.checked_add(offset)?, first.column),
                    (second.occurrence.checked_add(offset)?, second.column),
                    *edge_equivalence,
                ))
            }),
    );
    let left_key = left_tree.outputs.get(*left_column)?;
    let right_key = right_tree.outputs.get(*right_column)?;
    let terminal_left_key = (left_key.occurrence, left_key.column);
    let terminal_right_key = (right_key.occurrence.checked_add(offset)?, right_key.column);
    edges.push((terminal_left_key, terminal_right_key, *equivalence));

    let mapping = checker_terminal_occurrence_embedding(&relations, &edges, owner)?;
    let left_key_source = (mapping[terminal_left_key.0], terminal_left_key.1);
    let right_key_source = (mapping[terminal_right_key.0], terminal_right_key.1);
    let left_variable = owner_binding_at(owner, left_key_source.0, left_key_source.1)?;
    let right_variable = owner_binding_at(owner, right_key_source.0, right_key_source.1)?;
    if left_variable != right_variable
        || !owner
            .variables
            .iter()
            .any(|variable| variable.id == left_variable && variable.equivalence == *equivalence)
    {
        return None;
    }
    Some(FactorNestedBlockerTerminalCertificate {
        left_occurrences: mapping[..offset].into(),
        right_occurrences: mapping[offset..].into(),
        left_key_source,
        right_key_source,
        blocker_variable: left_variable,
        equivalence: *equivalence,
    })
}

fn direct_scan_pair(
    query: &crate::RelExpr,
) -> Option<(kernel_types::SemanticId, kernel_types::SemanticId)> {
    let (left, right) = match query {
        crate::RelExpr::Difference { left, right }
        | crate::RelExpr::AntiJoin { left, right, .. } => (left.as_ref(), right.as_ref()),
        _ => return None,
    };
    match (left, right) {
        (crate::RelExpr::Scan(left), crate::RelExpr::Scan(right)) => Some((*left, *right)),
        _ => None,
    }
}

fn owner_has_relation(owner: &FactorProgram, relation: kernel_types::SemanticId) -> bool {
    owner
        .factors
        .iter()
        .any(|factor| factor.relation == relation)
}

fn matching_owner_variables(
    owner: &FactorProgram,
    relation: kernel_types::SemanticId,
    column: usize,
    equivalence: kernel_types::SemanticId,
) -> std::collections::BTreeSet<FactorVariableId> {
    owner
        .factors
        .iter()
        .filter(|factor| factor.relation == relation)
        .flat_map(|factor| factor.bindings.iter())
        .filter(|binding| binding.column == column)
        .filter_map(|binding| {
            owner
                .variables
                .iter()
                .find(|variable| variable.id == binding.variable)
        })
        .filter(|variable| variable.equivalence == equivalence)
        .map(|variable| variable.id)
        .collect()
}

fn compile_direct_terminal_certificate(
    program: &FactorBlockerProgram,
    query: &crate::RelExpr,
    owner: &FactorProgram,
) -> Option<FactorBlockerTerminalCertificate> {
    let (left_relation, right_relation) = direct_scan_pair(query)?;
    if !owner_has_relation(owner, left_relation) || !owner_has_relation(owner, right_relation) {
        return None;
    }
    let blocker_variable = match program.kind {
        FactorBlockerKind::Difference => None,
        FactorBlockerKind::AntiJoin {
            left_column,
            right_column,
            equivalence,
        } => {
            let left = matching_owner_variables(owner, left_relation, left_column, equivalence);
            let right = matching_owner_variables(owner, right_relation, right_column, equivalence);
            let common = left.intersection(&right).copied().collect::<Vec<_>>();
            match common.as_slice() {
                [variable] => Some(*variable),
                _ => return None,
            }
        }
    };
    Some(FactorBlockerTerminalCertificate {
        left_relation,
        right_relation,
        blocker_variable,
    })
}

fn checker_compile_direct_terminal_certificate(
    query: &crate::RelExpr,
    owner: &FactorProgram,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Option<FactorBlockerTerminalCertificate> {
    let blocker = checker_compile_factor_blocker_program(query, context, registry)?;
    let (left_relation, right_relation) = match query {
        crate::RelExpr::Difference { left, right }
        | crate::RelExpr::AntiJoin { left, right, .. } => match (left.as_ref(), right.as_ref()) {
            (crate::RelExpr::Scan(left), crate::RelExpr::Scan(right)) => (*left, *right),
            _ => return None,
        },
        _ => return None,
    };
    if !owner
        .factors
        .iter()
        .any(|factor| factor.relation == left_relation)
        || !owner
            .factors
            .iter()
            .any(|factor| factor.relation == right_relation)
    {
        return None;
    }
    let blocker_variable = match blocker.kind {
        FactorBlockerKind::Difference => None,
        FactorBlockerKind::AntiJoin {
            left_column,
            right_column,
            equivalence,
        } => {
            let candidates = owner
                .variables
                .iter()
                .filter(|variable| variable.equivalence == equivalence)
                .filter(|variable| {
                    let bound = |relation, column| {
                        owner.factors.iter().any(|factor| {
                            factor.relation == relation
                                && factor.bindings.iter().any(|binding| {
                                    binding.variable == variable.id && binding.column == column
                                })
                        })
                    };
                    bound(left_relation, left_column) && bound(right_relation, right_column)
                })
                .map(|variable| variable.id)
                .collect::<Vec<_>>();
            match candidates.as_slice() {
                [variable] => Some(*variable),
                _ => return None,
            }
        }
    };
    Some(FactorBlockerTerminalCertificate {
        left_relation,
        right_relation,
        blocker_variable,
    })
}

fn checker_compile_factor_blocker_program(
    query: &crate::RelExpr,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Option<FactorBlockerProgram> {
    let result_type = query.typecheck(context, registry).ok()?;
    match query {
        crate::RelExpr::Difference { left, right } => Some(FactorBlockerProgram {
            kind: FactorBlockerKind::Difference,
            left_type: left.typecheck(context, registry).ok()?,
            right_type: right.typecheck(context, registry).ok()?,
            result_type,
        }),
        crate::RelExpr::AntiJoin {
            left,
            right,
            left_column,
            right_column,
            equivalence,
        } => {
            let left_type = left.typecheck(context, registry).ok()?;
            let right_type = right.typecheck(context, registry).ok()?;
            let left_value = left_type.columns.get(*left_column)?;
            let right_value = right_type.columns.get(*right_column)?;
            registry.compile_equivalence(context, *equivalence).ok()?;
            if left_value != right_value {
                return None;
            }
            Some(FactorBlockerProgram {
                kind: FactorBlockerKind::AntiJoin {
                    left_column: *left_column,
                    right_column: *right_column,
                    equivalence: *equivalence,
                },
                left_type,
                right_type,
                result_type,
            })
        }
        _ => None,
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct DifferenceBlockerClass {
    representative: Option<Row>,
    left_count: kernel_exact::ExactNatural,
    right_count: kernel_exact::ExactNatural,
}

impl DifferenceBlockerClass {
    fn output_count(&self) -> kernel_exact::ExactNatural {
        SupportLaw709::BagDifference.output_mass(&self.left_count, &self.right_count)
    }

    fn representative(&self) -> Option<&Row> {
        self.representative.as_ref()
    }

    fn is_empty(&self) -> bool {
        self.left_count.is_zero() && self.right_count.is_zero()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CountedBlockerRowClass {
    representative: Row,
    multiplicity: kernel_exact::ExactNatural,
}

type CountedBlockerRows = PersistentOrdMap<CanonicalRowKey, CountedBlockerRowClass>;

#[derive(Debug, Clone, PartialEq, Eq)]
struct AntiJoinBlockerClass {
    left: CountedBlockerRows,
    right_count: kernel_exact::ExactNatural,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum FactorBlockerProjectionStorage {
    Difference {
        equivalences: Vec<kernel_types::SemanticId>,
        classes: PersistentOrdMap<CanonicalRowKey, Arc<DifferenceBlockerClass>>,
    },
    AntiJoin {
        left_column: usize,
        right_column: usize,
        equivalence: kernel_types::SemanticId,
        left_equivalences: Vec<kernel_types::SemanticId>,
        classes: PersistentOrdMap<kernel_semantics::CanonicalEqKey, Arc<AntiJoinBlockerClass>>,
    },
}

/// Minimal retained projection authority for Difference/AntiJoin.
///
/// Join/filter computation remains owned by shared observation-forest children.
/// This state retains only information that cannot be reconstructed from the
/// current transition delta: exact `Difference` masses or `AntiJoin` left-row
/// witnesses grouped by blocker key plus right blocker mass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PersistentFactorBlockerProjection {
    left_type: RelType,
    right_type: RelType,
    result_type: RelType,
    semantic_context: kernel_semantics::SchemaBinding,
    storage: FactorBlockerProjectionStorage,
    retained_units: u64,
}

#[derive(Debug)]
pub(crate) struct FactorBlockerProjectionPatch(FactorBlockerProjectionPatchInner);

#[derive(Debug)]
enum FactorBlockerProjectionPatchInner {
    Difference(Vec<(CanonicalRowKey, DifferenceBlockerClass)>),
    AntiJoin(Vec<(kernel_semantics::CanonicalEqKey, AntiJoinBlockerClass)>),
}

#[cfg(test)]
impl FactorBlockerProjectionPatch {
    pub(crate) fn test_first_difference_counts(
        &self,
    ) -> Option<(kernel_exact::ExactNatural, kernel_exact::ExactNatural)> {
        match &self.0 {
            FactorBlockerProjectionPatchInner::Difference(writes) => writes
                .first()
                .map(|(_, class)| (class.left_count.clone(), class.right_count.clone())),
            FactorBlockerProjectionPatchInner::AntiJoin(_) => None,
        }
    }
}

pub(crate) struct FactorBlockerProjectionBuildSpec<'a> {
    pub(crate) kind: &'a FactorBlockerKind,
    pub(crate) left_type: RelType,
    pub(crate) right_type: RelType,
    pub(crate) result_type: RelType,
    pub(crate) context: &'a kernel_schema::SemanticContext,
    pub(crate) registry: &'a kernel_semantics::SemanticRegistry,
    pub(crate) source_binding: Option<&'a kernel_semantics::SchemaBinding>,
}

#[derive(Clone, Copy)]
enum FactorDifferenceSide {
    Left,
    Right,
}

type FactorDifferenceWrites = Vec<(CanonicalRowKey, DifferenceBlockerClass)>;
type FactorDifferenceEffect = (ExactDelta<Row>, FactorDifferenceWrites);
type FactorAntiJoinWrites = Vec<(kernel_semantics::CanonicalEqKey, AntiJoinBlockerClass)>;
type FactorAntiJoinEffect = (ExactDelta<Row>, FactorAntiJoinWrites);
type FactorAntiJoinChangeMap = BTreeMap<
    kernel_semantics::CanonicalEqKey,
    BTreeMap<CanonicalRowKey, (Row, kernel_exact::ExactInteger)>,
>;

struct FactorAntiJoinLeftChanges {
    inserted: FactorAntiJoinChangeMap,
}

impl PersistentFactorBlockerProjection {
    #[must_use]
    pub(crate) fn retained_units(&self) -> u64 {
        self.retained_units
    }

    fn recount_retained_units(storage: &FactorBlockerProjectionStorage) -> u64 {
        match storage {
            FactorBlockerProjectionStorage::Difference { classes, .. } => {
                u64::try_from(classes.len())
                    .unwrap_or(u64::MAX)
                    .saturating_mul(3)
            }
            FactorBlockerProjectionStorage::AntiJoin { classes, .. } => {
                classes.values().fold(0_u64, |total, class| {
                    total.saturating_add(2).saturating_add(
                        u64::try_from(class.left.len())
                            .unwrap_or(u64::MAX)
                            .saturating_mul(2),
                    )
                })
            }
        }
    }

    #[cfg(test)]
    pub(crate) fn retained_left_row_witnesses(&self) -> Option<usize> {
        match &self.storage {
            FactorBlockerProjectionStorage::AntiJoin { classes, .. } => {
                Some(classes.values().map(|class| class.left.len()).sum())
            }
            FactorBlockerProjectionStorage::Difference { .. } => None,
        }
    }

    #[must_use]
    pub(crate) fn schema_binding(&self) -> &kernel_semantics::SchemaBinding {
        &self.semantic_context
    }

    pub(crate) fn result_type(&self) -> &RelType {
        &self.result_type
    }

    /// Rebind the retained exact class state after the direct producer has
    /// certified identical scan definitions and canonicalizers in both epochs.
    pub(crate) fn rebind_exact_passthrough1124(
        &mut self,
        source: &kernel_schema::SemanticContext,
        target: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), RelQueryError> {
        if self.semantic_context.context() != source
            || !source.schema.migration_base_equivalent(&target.schema)
            || !source
                .environment
                .definitionally_equivalent(&target.environment)
        {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        self.semantic_context = kernel_semantics::SchemaBinding::certify_source_or_new(
            Some(&self.semantic_context),
            target,
            registry,
        )?;
        Ok(())
    }

    pub(crate) fn build(
        left: &RelationValue,
        right: &RelationValue,
        spec: FactorBlockerProjectionBuildSpec<'_>,
    ) -> Result<Self, RelQueryError> {
        let FactorBlockerProjectionBuildSpec {
            kind,
            left_type,
            right_type,
            result_type,
            context,
            registry,
            source_binding,
        } = spec;
        MaterializedSetSupportState::validate_rows(left.rows(), &left_type, context, registry)?;
        MaterializedSetSupportState::validate_rows(right.rows(), &right_type, context, registry)?;
        let storage = match kind {
            FactorBlockerKind::Difference => {
                let equivalences = relation_column_equivalences(&result_type).to_vec();
                let mut classes = BTreeMap::<CanonicalRowKey, DifferenceBlockerClass>::new();
                for row in left.rows() {
                    let key = canonical_row_key(row, &equivalences, context, registry)?;
                    let class = classes.entry(key).or_default();
                    class
                        .left_count
                        .add_assign(&kernel_exact::ExactNatural::one());
                    class.representative.get_or_insert_with(|| row.clone());
                }
                for row in right.rows() {
                    let key = canonical_row_key(row, &equivalences, context, registry)?;
                    let class = classes.entry(key).or_default();
                    class
                        .right_count
                        .add_assign(&kernel_exact::ExactNatural::one());
                }
                FactorBlockerProjectionStorage::Difference {
                    equivalences,
                    classes: classes
                        .into_iter()
                        .map(|(key, class)| (key, Arc::new(class)))
                        .collect(),
                }
            }
            FactorBlockerKind::AntiJoin {
                left_column,
                right_column,
                equivalence,
            } => {
                let left_equivalences = relation_column_equivalences(&left_type).to_vec();
                let mut classes =
                    BTreeMap::<kernel_semantics::CanonicalEqKey, AntiJoinBlockerClass>::new();
                for row in left.rows() {
                    let key =
                        Self::anti_join_key(row, *left_column, *equivalence, context, registry)?;
                    let row_key = canonical_row_key(row, &left_equivalences, context, registry)?;
                    let class = classes.entry(key).or_insert_with(|| AntiJoinBlockerClass {
                        left: PersistentOrdMap::default(),
                        right_count: kernel_exact::ExactNatural::zero(),
                    });
                    let mut row_class = class.left.get(&row_key).cloned().unwrap_or_else(|| {
                        CountedBlockerRowClass {
                            representative: row.clone(),
                            multiplicity: kernel_exact::ExactNatural::zero(),
                        }
                    });
                    row_class
                        .multiplicity
                        .add_assign(&kernel_exact::ExactNatural::one());
                    class.left.insert(row_key, row_class);
                }
                for row in right.rows() {
                    let key =
                        Self::anti_join_key(row, *right_column, *equivalence, context, registry)?;
                    classes
                        .entry(key)
                        .or_insert_with(|| AntiJoinBlockerClass {
                            left: PersistentOrdMap::default(),
                            right_count: kernel_exact::ExactNatural::zero(),
                        })
                        .right_count
                        .add_assign(&kernel_exact::ExactNatural::one());
                }
                FactorBlockerProjectionStorage::AntiJoin {
                    left_column: *left_column,
                    right_column: *right_column,
                    equivalence: *equivalence,
                    left_equivalences,
                    classes: classes
                        .into_iter()
                        .map(|(key, class)| (key, Arc::new(class)))
                        .collect(),
                }
            }
        };
        Self::finish_build(
            left_type,
            right_type,
            result_type,
            context,
            registry,
            source_binding,
            storage,
        )
    }

    fn finish_build(
        left_type: RelType,
        right_type: RelType,
        result_type: RelType,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        source_binding: Option<&kernel_semantics::SchemaBinding>,
        storage: FactorBlockerProjectionStorage,
    ) -> Result<Self, RelQueryError> {
        let retained_units = Self::recount_retained_units(&storage);
        if retained_units > MAX_FACTOR_BLOCKER_RETAINED_UNITS {
            return Err(RelQueryError::TransitionEpochExhausted);
        }
        let state = Self {
            left_type,
            right_type,
            result_type,
            semantic_context: kernel_semantics::SchemaBinding::certify_source_or_new(
                source_binding,
                context,
                registry,
            )?,
            storage,
            retained_units,
        };
        #[cfg(test)]
        assert_eq!(
            state.retained_units,
            Self::recount_retained_units(&state.storage)
        );
        Ok(state)
    }

    fn anti_join_key(
        row: &Row,
        column: usize,
        equivalence: kernel_types::SemanticId,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<kernel_semantics::CanonicalEqKey, RelQueryError> {
        let value = row.get(column).ok_or(RelQueryError::ColumnOutOfBounds)?;
        registry
            .canonical_equivalence_key(context, equivalence, value)
            .map_err(RelQueryError::from)
    }

    fn retained_units_after_patch(
        &self,
        patch: &FactorBlockerProjectionPatch,
    ) -> Result<u64, RelQueryError> {
        fn replace_units(total: u64, before: u64, after: u64) -> Result<u64, RelQueryError> {
            total
                .checked_sub(before)
                .and_then(|value| value.checked_add(after))
                .ok_or(RelQueryError::TransitionEpochExhausted)
        }

        match (&self.storage, &patch.0) {
            (
                FactorBlockerProjectionStorage::Difference { classes, .. },
                FactorBlockerProjectionPatchInner::Difference(writes),
            ) => {
                let mut units = self.retained_units;
                for (key, after) in writes {
                    let before_units = if classes.contains_key(key) { 3 } else { 0 };
                    let after_units = if after.is_empty() { 0 } else { 3 };
                    units = replace_units(units, before_units, after_units)?;
                }
                Ok(units)
            }
            (
                FactorBlockerProjectionStorage::AntiJoin { classes, .. },
                FactorBlockerProjectionPatchInner::AntiJoin(writes),
            ) => {
                let class_units = |class: &AntiJoinBlockerClass| {
                    if class.left.is_empty() && class.right_count.is_zero() {
                        0
                    } else {
                        2_u64.saturating_add(
                            u64::try_from(class.left.len())
                                .unwrap_or(u64::MAX)
                                .saturating_mul(2),
                        )
                    }
                };
                let mut units = self.retained_units;
                for (key, after) in writes {
                    let before_units = classes.get(key).map_or(0, |class| class_units(class));
                    units = replace_units(units, before_units, class_units(after))?;
                }
                Ok(units)
            }
            _ => Err(RelQueryError::InconsistentIncrementalDelta),
        }
    }

    pub(crate) fn output_value(&self) -> Result<RelationValue, RelQueryError> {
        let mut rows = Vec::new();
        match &self.storage {
            FactorBlockerProjectionStorage::Difference { classes, .. } => {
                for class in classes.values() {
                    let count = class.output_count();
                    if count.is_zero() {
                        continue;
                    }
                    if let Some(row) = class.representative() {
                        let count = count
                            .to_u64()
                            .and_then(|count| usize::try_from(count).ok())
                            .ok_or(RelQueryError::DerivedIdentityExhausted)?;
                        rows.extend(std::iter::repeat_n(row.clone(), count));
                    }
                }
            }
            FactorBlockerProjectionStorage::AntiJoin { classes, .. } => {
                for class in classes.values() {
                    if class.right_count.is_zero() {
                        for row_class in class.left.values() {
                            let count = row_class
                                .multiplicity
                                .to_u64()
                                .and_then(|count| usize::try_from(count).ok())
                                .ok_or(RelQueryError::DerivedIdentityExhausted)?;
                            rows.extend(std::iter::repeat_n(
                                row_class.representative.clone(),
                                count,
                            ));
                        }
                    }
                }
            }
        }
        Ok(relation_value_from_rows(rows, &self.result_type))
    }

    #[cfg(test)]
    pub(crate) fn plan_delta_views<LD: DeltaView<Row>, RD: DeltaView<Row>>(
        &self,
        left_delta: &LD,
        right_delta: &RD,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<
        PlannedDeltaEffect<FactorBlockerProjectionPatch, AdaptiveDelta<Row, 4>>,
        RelQueryError,
    > {
        let left = exact_delta_from_legacy(left_delta);
        let right = exact_delta_from_legacy(right_delta);
        let planned = self.plan_exact_delta_views(&left, &right, context, registry)?;
        Ok(PlannedDeltaEffect {
            patch: planned.patch,
            effect: exact_delta_to_legacy_checked(&planned.effect)?,
        })
    }

    pub(crate) fn plan_exact_delta_views<LD: ExactDeltaView<Row>, RD: ExactDeltaView<Row>>(
        &self,
        left_delta: &LD,
        right_delta: &RD,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PlannedDeltaEffect<FactorBlockerProjectionPatch, ExactDelta<Row>>, RelQueryError>
    {
        self.plan_exact_delta_views1122(left_delta, right_delta, context, registry, true)
    }

    pub(crate) fn plan_exact_delta_views1122<LD: ExactDeltaView<Row>, RD: ExactDeltaView<Row>>(
        &self,
        left_delta: &LD,
        right_delta: &RD,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        emit_effect: bool,
    ) -> Result<PlannedDeltaEffect<FactorBlockerProjectionPatch, ExactDelta<Row>>, RelQueryError>
    {
        if context != self.semantic_context.context() {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        validate_exact_delta_view_rows(left_delta, &self.left_type, context, registry)?;
        validate_exact_delta_view_rows(right_delta, &self.right_type, context, registry)?;
        let planned = match &self.storage {
            FactorBlockerProjectionStorage::Difference {
                equivalences,
                classes,
            } => Self::plan_exact_difference(
                equivalences,
                classes,
                left_delta,
                right_delta,
                context,
                registry,
            )?,
            FactorBlockerProjectionStorage::AntiJoin {
                left_column,
                right_column,
                equivalence,
                left_equivalences,
                classes,
            } => Self::plan_exact_anti_join(
                *left_column,
                *right_column,
                *equivalence,
                left_equivalences,
                classes,
                left_delta,
                right_delta,
                context,
                registry,
                emit_effect,
            )?,
        };
        if self.retained_units_after_patch(&planned.patch)? > MAX_FACTOR_BLOCKER_RETAINED_UNITS {
            return Err(RelQueryError::TransitionEpochExhausted);
        }
        Ok(planned)
    }

    fn plan_exact_difference<LD: ExactDeltaView<Row>, RD: ExactDeltaView<Row>>(
        equivalences: &[kernel_types::SemanticId],
        classes: &PersistentOrdMap<CanonicalRowKey, Arc<DifferenceBlockerClass>>,
        left_delta: &LD,
        right_delta: &RD,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PlannedDeltaEffect<FactorBlockerProjectionPatch, ExactDelta<Row>>, RelQueryError>
    {
        let mut local = BTreeMap::<CanonicalRowKey, DifferenceBlockerClass>::new();
        Self::apply_exact_difference_delta(
            &mut local,
            classes,
            equivalences,
            left_delta,
            FactorDifferenceSide::Left,
            context,
            registry,
        )?;
        Self::apply_exact_difference_delta(
            &mut local,
            classes,
            equivalences,
            right_delta,
            FactorDifferenceSide::Right,
            context,
            registry,
        )?;
        let (effect, writes) = Self::difference_effect(classes, local)?;
        Ok(PlannedDeltaEffect {
            patch: FactorBlockerProjectionPatch(FactorBlockerProjectionPatchInner::Difference(
                writes,
            )),
            effect,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn apply_exact_difference_delta<D: ExactDeltaView<Row>>(
        local: &mut BTreeMap<CanonicalRowKey, DifferenceBlockerClass>,
        classes: &PersistentOrdMap<CanonicalRowKey, Arc<DifferenceBlockerClass>>,
        equivalences: &[kernel_types::SemanticId],
        delta: &D,
        side: FactorDifferenceSide,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), RelQueryError> {
        let mut error = None;
        delta.visit_exact(|weight, row| {
            if error.is_some() || weight.is_zero() {
                return;
            }
            let result = (|| {
                let key = canonical_row_key(row, equivalences, context, registry)?;
                let class = local.entry(key.clone()).or_insert_with(|| {
                    classes
                        .get(&key)
                        .map_or_else(DifferenceBlockerClass::default, |class| {
                            class.as_ref().clone()
                        })
                });
                let count = match side {
                    FactorDifferenceSide::Left => &mut class.left_count,
                    FactorDifferenceSide::Right => &mut class.right_count,
                };
                apply_exact_to_natural(count, weight)?;
                if matches!(side, FactorDifferenceSide::Left) {
                    if class.left_count.is_zero() {
                        class.representative = None;
                    } else {
                        class.representative.get_or_insert_with(|| row.clone());
                    }
                }
                Ok::<(), RelQueryError>(())
            })();
            if let Err(err) = result {
                error = Some(err);
            }
        });
        error.map_or(Ok(()), Err)
    }

    fn difference_effect(
        classes: &PersistentOrdMap<CanonicalRowKey, Arc<DifferenceBlockerClass>>,
        local: BTreeMap<CanonicalRowKey, DifferenceBlockerClass>,
    ) -> Result<FactorDifferenceEffect, RelQueryError> {
        let mut effect = ExactDelta::<Row>::default();
        let mut writes = Vec::with_capacity(local.len());
        for (key, after) in local {
            let before = classes
                .get(&key)
                .map_or(DifferenceBlockerClass::default(), |class| {
                    class.as_ref().clone()
                });
            let before_count = before.output_count();
            let after_count = after.output_count();
            let weight = exact_natural_difference(&after_count, &before_count);
            if !weight.is_zero() {
                let row = if weight.is_negative() {
                    before.representative()
                } else {
                    after.representative()
                }
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                effect.push_exact(weight, row.clone());
            }
            writes.push((key, after));
        }
        Ok((effect, writes))
    }

    fn empty_anti_join_class() -> AntiJoinBlockerClass {
        AntiJoinBlockerClass {
            left: PersistentOrdMap::default(),
            right_count: kernel_exact::ExactNatural::zero(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn plan_exact_anti_join<LD: ExactDeltaView<Row>, RD: ExactDeltaView<Row>>(
        left_column: usize,
        right_column: usize,
        equivalence: kernel_types::SemanticId,
        left_equivalences: &[kernel_types::SemanticId],
        classes: &PersistentOrdMap<kernel_semantics::CanonicalEqKey, Arc<AntiJoinBlockerClass>>,
        left_delta: &LD,
        right_delta: &RD,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        emit_effect: bool,
    ) -> Result<PlannedDeltaEffect<FactorBlockerProjectionPatch, ExactDelta<Row>>, RelQueryError>
    {
        let mut local = BTreeMap::<kernel_semantics::CanonicalEqKey, AntiJoinBlockerClass>::new();
        let changes = Self::apply_exact_anti_join_left_delta(
            &mut local,
            classes,
            left_delta,
            left_column,
            equivalence,
            left_equivalences,
            context,
            registry,
        )?;
        Self::apply_exact_anti_join_right_delta(
            &mut local,
            classes,
            right_delta,
            right_column,
            equivalence,
            context,
            registry,
        )?;
        let (effect, writes) = if emit_effect {
            Self::anti_join_effect(classes, local, &changes)
        } else {
            (ExactDelta::default(), local.into_iter().collect())
        };
        Ok(PlannedDeltaEffect {
            patch: FactorBlockerProjectionPatch(FactorBlockerProjectionPatchInner::AntiJoin(
                writes,
            )),
            effect,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn apply_exact_anti_join_left_delta<D: ExactDeltaView<Row>>(
        local: &mut BTreeMap<kernel_semantics::CanonicalEqKey, AntiJoinBlockerClass>,
        classes: &PersistentOrdMap<kernel_semantics::CanonicalEqKey, Arc<AntiJoinBlockerClass>>,
        delta: &D,
        left_column: usize,
        equivalence: kernel_types::SemanticId,
        left_equivalences: &[kernel_types::SemanticId],
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<FactorAntiJoinLeftChanges, RelQueryError> {
        let mut changes = FactorAntiJoinChangeMap::new();
        let mut error = None;
        delta.visit_exact(|weight, row| {
            if error.is_some() || weight.is_zero() {
                return;
            }
            let result = (|| {
                let join_key =
                    Self::anti_join_key(row, left_column, equivalence, context, registry)?;
                let row_key = canonical_row_key(row, left_equivalences, context, registry)?;
                let class = local.entry(join_key.clone()).or_insert_with(|| {
                    classes
                        .get(&join_key)
                        .map_or_else(Self::empty_anti_join_class, |class| class.as_ref().clone())
                });
                let existing = class.left.get(&row_key).cloned();
                let mut multiplicity = existing
                    .as_ref()
                    .map_or_else(kernel_exact::ExactNatural::zero, |class| {
                        class.multiplicity.clone()
                    });
                apply_exact_to_natural(&mut multiplicity, weight)?;
                if multiplicity.is_zero() {
                    class.left.remove(&row_key);
                } else {
                    class.left.insert(
                        row_key.clone(),
                        CountedBlockerRowClass {
                            representative: existing
                                .map_or_else(|| row.clone(), |class| class.representative),
                            multiplicity,
                        },
                    );
                }
                let row_changes = changes.entry(join_key).or_default();
                let entry = row_changes
                    .entry(row_key)
                    .or_insert_with(|| (row.clone(), kernel_exact::ExactInteger::default()));
                entry.1.add_assign(weight);
                Ok::<(), RelQueryError>(())
            })();
            if let Err(err) = result {
                error = Some(err);
            }
        });
        if let Some(error) = error {
            return Err(error);
        }
        for changes in changes.values_mut() {
            changes.retain(|_, (_, weight)| !weight.is_zero());
        }
        Ok(FactorAntiJoinLeftChanges { inserted: changes })
    }

    #[allow(clippy::too_many_arguments)]
    fn apply_exact_anti_join_right_delta<D: ExactDeltaView<Row>>(
        local: &mut BTreeMap<kernel_semantics::CanonicalEqKey, AntiJoinBlockerClass>,
        classes: &PersistentOrdMap<kernel_semantics::CanonicalEqKey, Arc<AntiJoinBlockerClass>>,
        delta: &D,
        right_column: usize,
        equivalence: kernel_types::SemanticId,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), RelQueryError> {
        let mut error = None;
        delta.visit_exact(|weight, row| {
            if error.is_some() || weight.is_zero() {
                return;
            }
            let result = (|| {
                let key = Self::anti_join_key(row, right_column, equivalence, context, registry)?;
                let class = local.entry(key.clone()).or_insert_with(|| {
                    classes
                        .get(&key)
                        .map_or_else(Self::empty_anti_join_class, |class| class.as_ref().clone())
                });
                apply_exact_to_natural(&mut class.right_count, weight)
            })();
            if let Err(err) = result {
                error = Some(err);
            }
        });
        error.map_or(Ok(()), Err)
    }

    fn anti_join_effect(
        classes: &PersistentOrdMap<kernel_semantics::CanonicalEqKey, Arc<AntiJoinBlockerClass>>,
        local: BTreeMap<kernel_semantics::CanonicalEqKey, AntiJoinBlockerClass>,
        changes: &FactorAntiJoinLeftChanges,
    ) -> FactorAntiJoinEffect {
        let mut effect = ExactDelta::<Row>::default();
        let mut writes = Vec::with_capacity(local.len());
        for (key, after) in local {
            let before = classes
                .get(&key)
                .map_or_else(Self::empty_anti_join_class, |class| class.as_ref().clone());
            match (
                SupportLaw709::AntiJoin.is_unblocked(&before.right_count),
                SupportLaw709::AntiJoin.is_unblocked(&after.right_count),
            ) {
                (true, true) => {
                    Self::append_anti_join_changes(&mut effect, changes.inserted.get(&key));
                }
                (true, false) => {
                    for class in before.left.values() {
                        effect.push_exact(
                            kernel_exact::ExactInteger::from_parts(
                                true,
                                class.multiplicity.clone(),
                            ),
                            class.representative.clone(),
                        );
                    }
                }
                (false, true) => {
                    for class in after.left.values() {
                        effect.push_exact(
                            kernel_exact::ExactInteger::from_parts(
                                false,
                                class.multiplicity.clone(),
                            ),
                            class.representative.clone(),
                        );
                    }
                }
                (false, false) => {}
            }
            writes.push((key, after));
        }
        (effect, writes)
    }

    fn append_anti_join_changes(
        effect: &mut ExactDelta<Row>,
        changes: Option<&BTreeMap<CanonicalRowKey, (Row, kernel_exact::ExactInteger)>>,
    ) {
        let Some(changes) = changes else {
            return;
        };
        for (row, weight) in changes.values() {
            effect.push_exact(weight.clone(), row.clone());
        }
    }

    #[cfg(test)]
    pub(crate) fn test_shares_difference_storage_with(&self, other: &Self) -> Option<bool> {
        match (&self.storage, &other.storage) {
            (
                FactorBlockerProjectionStorage::Difference { classes: left, .. },
                FactorBlockerProjectionStorage::Difference { classes: right, .. },
            ) => Some(left.shares_root_with(right)),
            _ => None,
        }
    }

    pub(crate) fn commit_patch(&mut self, patch: FactorBlockerProjectionPatch) {
        let retained_units = self
            .retained_units_after_patch(&patch)
            .expect("validated blocker patch must preserve retained-unit accounting");
        match (&mut self.storage, patch.0) {
            (
                FactorBlockerProjectionStorage::Difference { classes, .. },
                FactorBlockerProjectionPatchInner::Difference(writes),
            ) => {
                for (key, class) in writes {
                    if class.is_empty() {
                        classes.remove(&key);
                    } else {
                        classes.insert(key, Arc::new(class));
                    }
                }
            }
            (
                FactorBlockerProjectionStorage::AntiJoin { classes, .. },
                FactorBlockerProjectionPatchInner::AntiJoin(writes),
            ) => {
                for (key, class) in writes {
                    if class.left.is_empty() && class.right_count.is_zero() {
                        classes.remove(&key);
                    } else {
                        classes.insert(key, Arc::new(class));
                    }
                }
            }
            _ => unreachable!("blocker patch/storage mismatch"),
        }
        self.retained_units = retained_units;
        #[cfg(test)]
        assert_eq!(
            self.retained_units,
            Self::recount_retained_units(&self.storage)
        );
    }
}
