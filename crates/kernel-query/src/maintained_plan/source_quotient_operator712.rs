use std::collections::{BTreeMap, BTreeSet};

use super::source_quotient_replay711::{
    SourceQuotientMasses711, certify_quotient_step711, decode_quotient_images711,
};
use crate::{CanonicalRowKey, RelExpr, RelQueryError, RelationDelta, SourceGammaSupportImage662};

type Classes = BTreeMap<CanonicalRowKey, u64>;

/// Exact quotient abstraction of an admitted operator DAG, including every
/// intermediate input support. It is NOT a certificate for raw occurrences,
/// representative values, physical Plan/Forest identity, or Γ ownership.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceQuotientOperatorNode712 {
    expression: RelExpr,
    classes: Classes,
    inputs: Vec<Self>,
}

impl SourceQuotientOperatorNode712 {
    pub fn expression(&self) -> &RelExpr {
        &self.expression
    }
    pub fn classes(&self) -> &Classes {
        &self.classes
    }
    pub fn inputs(&self) -> &[Self] {
        &self.inputs
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceQuotientOperatorReplay712 {
    revisions: Vec<kernel_types::RevisionId>,
    states: Vec<Vec<SourceQuotientOperatorNode712>>,
}

impl SourceQuotientOperatorReplay712 {
    pub fn revisions(&self) -> &[kernel_types::RevisionId] {
        &self.revisions
    }
    pub fn states(&self) -> &[Vec<SourceQuotientOperatorNode712>] {
        &self.states
    }
    pub fn final_roots(&self) -> &[SourceQuotientOperatorNode712] {
        self.states.last().map_or(&[], Vec::as_slice)
    }

    /// Replays only operator laws that factor through their typed canonical
    /// input classes. Other operators fail closed, not by routing to rows.
    pub fn replay(
        roots: &[RelExpr],
        initial_revision: kernel_types::RevisionId,
        initial_images: &[SourceGammaSupportImage662],
        transitions: &[(
            kernel_types::RevisionId,
            BTreeMap<kernel_types::SemanticId, RelationDelta>,
            Vec<SourceGammaSupportImage662>,
        )],
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        let invalid = || RelQueryError::InconsistentIncrementalDelta;
        if roots.is_empty() {
            return Err(invalid());
        }
        let relations = roots
            .iter()
            .flat_map(RelExpr::scan_relations)
            .collect::<BTreeSet<_>>();
        if relations.is_empty() {
            return Err(invalid());
        }
        let mut masses = decode_quotient_images711(
            &relations,
            initial_images,
            initial_revision,
            context,
            registry,
        )?;
        let mut states = vec![build_roots(roots, &masses, context, registry)?];
        let mut revisions = vec![initial_revision];
        for (revision, deltas, images) in transitions {
            if *revision <= *revisions.last().ok_or_else(invalid)?
                || deltas.is_empty()
                || deltas.keys().any(|relation| !relations.contains(relation))
            {
                return Err(invalid());
            }
            let expected =
                decode_quotient_images711(&relations, images, *revision, context, registry)?;
            certify_quotient_step711(&mut masses, deltas, &expected, context, registry)?;
            states.push(build_roots(roots, &masses, context, registry)?);
            revisions.push(*revision);
        }
        Ok(Self { revisions, states })
    }
}

fn build_roots(
    roots: &[RelExpr],
    masses: &SourceQuotientMasses711,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<Vec<SourceQuotientOperatorNode712>, RelQueryError> {
    roots
        .iter()
        .map(|root| build_node(root, masses, context, registry))
        .collect()
}

fn build_node(
    expr: &RelExpr,
    masses: &SourceQuotientMasses711,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<SourceQuotientOperatorNode712, RelQueryError> {
    let invalid = || RelQueryError::InconsistentIncrementalDelta;
    let ty = expr.typecheck(context, registry)?;
    let eqs = super::relation_column_equivalences(&ty);
    let (inputs, classes) = match expr {
        RelExpr::Scan(relation) => (
            Vec::new(),
            masses.get(relation).cloned().ok_or_else(invalid)?,
        ),
        RelExpr::Distinct {
            input,
            column_equivalences,
        } => {
            let child = build_node(input, masses, context, registry)?;
            let input_ty = input.typecheck(context, registry)?;
            if super::relation_column_equivalences(&input_ty) != column_equivalences.as_slice() {
                return Err(invalid());
            }
            let classes = child.classes.keys().map(|key| (key.clone(), 1)).collect();
            (vec![child], classes)
        }
        RelExpr::PromoteToBag(input) => {
            let child = build_node(input, masses, context, registry)?;
            let classes = child.classes.clone();
            (vec![child], classes)
        }
        RelExpr::JoinEq {
            left,
            right,
            left_column,
            right_column,
            equivalence,
        } => {
            let l = build_node(left, masses, context, registry)?;
            let r = build_node(right, masses, context, registry)?;
            let lt = left.typecheck(context, registry)?;
            let rt = right.typecheck(context, registry)?;
            if super::relation_column_equivalences(&lt).get(*left_column) != Some(equivalence)
                || super::relation_column_equivalences(&rt).get(*right_column) != Some(equivalence)
            {
                return Err(invalid());
            }
            let set = matches!(ty.semantics, kernel_schema::RelationSemantics::Set { .. });
            let mut indexed_right =
                BTreeMap::<kernel_semantics::CanonicalEqKey, Vec<(&CanonicalRowKey, &u64)>>::new();
            for (rk, rm) in &r.classes {
                indexed_right
                    .entry(rk[*right_column].clone())
                    .or_default()
                    .push((rk, rm));
            }
            let mut classes = Classes::new();
            for (lk, lm) in &l.classes {
                if let Some(matches) = indexed_right.get(&lk[*left_column]) {
                    for (rk, rm) in matches {
                        let key: CanonicalRowKey = lk
                            .iter()
                            .chain(rk.iter())
                            .cloned()
                            .collect::<Vec<_>>()
                            .into();
                        let count = classes.entry(key).or_default();
                        let product = lm.checked_mul(**rm).ok_or_else(invalid)?;
                        *count = if set {
                            1
                        } else {
                            count.checked_add(product).ok_or_else(invalid)?
                        };
                    }
                }
            }
            (vec![l, r], classes)
        }
        RelExpr::Union { left, right } | RelExpr::Difference { left, right } => {
            let l = build_node(left, masses, context, registry)?;
            let r = build_node(right, masses, context, registry)?;
            let left_ty = left.typecheck(context, registry)?;
            let right_ty = right.typecheck(context, registry)?;
            if super::relation_column_equivalences(&left_ty) != eqs
                || super::relation_column_equivalences(&right_ty) != eqs
            {
                return Err(invalid());
            }
            let set = matches!(ty.semantics, kernel_schema::RelationSemantics::Set { .. });
            let mut classes = l.classes.clone();
            if matches!(expr, RelExpr::Union { .. }) {
                for (key, mass) in &r.classes {
                    let count = classes.entry(key.clone()).or_default();
                    *count = if set {
                        1
                    } else {
                        count.checked_add(*mass).ok_or_else(invalid)?
                    };
                }
            } else {
                classes.retain(|key, mass| {
                    let right = r.classes.get(key).copied().unwrap_or_default();
                    *mass = if set && right > 0 {
                        0
                    } else {
                        mass.saturating_sub(right)
                    };
                    *mass > 0
                });
            }
            (vec![l, r], classes)
        }
        RelExpr::AntiJoin {
            left,
            right,
            left_column,
            right_column,
            equivalence,
        } => {
            let l = build_node(left, masses, context, registry)?;
            let r = build_node(right, masses, context, registry)?;
            let lt = left.typecheck(context, registry)?;
            let rt = right.typecheck(context, registry)?;
            if super::relation_column_equivalences(&lt).get(*left_column) != Some(equivalence)
                || super::relation_column_equivalences(&rt).get(*right_column) != Some(equivalence)
            {
                return Err(invalid());
            }
            let blockers = r
                .classes
                .keys()
                .map(|key| key[*right_column].clone())
                .collect::<BTreeSet<_>>();
            let classes = l
                .classes
                .iter()
                .filter(|(key, _)| !blockers.contains(&key[*left_column]))
                .map(|(key, mass)| (key.clone(), *mass))
                .collect();
            (vec![l, r], classes)
        }
        RelExpr::FilterEqConst {
            input,
            column,
            value,
            equivalence,
        } => {
            let child = build_node(input, masses, context, registry)?;
            let input_ty = input.typecheck(context, registry)?;
            if super::relation_column_equivalences(&input_ty).get(*column) != Some(equivalence) {
                return Err(invalid());
            }
            let target = registry
                .canonical_equivalence_key(context, *equivalence, value)
                .map_err(RelQueryError::from)?;
            let classes = child
                .classes
                .iter()
                .filter(|(key, _)| key[*column] == target)
                .map(|(key, mass)| (key.clone(), *mass))
                .collect();
            (vec![child], classes)
        }
        RelExpr::FilterEqColumns {
            input,
            left_column,
            right_column,
            equivalence,
        } => {
            let child = build_node(input, masses, context, registry)?;
            let input_ty = input.typecheck(context, registry)?;
            let input_eq = super::relation_column_equivalences(&input_ty);
            if input_eq.get(*left_column) != Some(equivalence)
                || input_eq.get(*right_column) != Some(equivalence)
            {
                return Err(invalid());
            }
            let classes = child
                .classes
                .iter()
                .filter(|(key, _)| key[*left_column] == key[*right_column])
                .map(|(key, mass)| (key.clone(), *mass))
                .collect();
            (vec![child], classes)
        }
        RelExpr::Project { input, columns } => {
            let child = build_node(input, masses, context, registry)?;
            let set = matches!(ty.semantics, kernel_schema::RelationSemantics::Set { .. });
            let mut classes = Classes::new();
            for (key, mass) in &child.classes {
                let projected: CanonicalRowKey = columns
                    .iter()
                    .map(|c| key[*c].clone())
                    .collect::<Vec<_>>()
                    .into();
                let target = classes.entry(projected).or_default();
                *target = if set {
                    1
                } else {
                    target.checked_add(*mass).ok_or_else(invalid)?
                };
            }
            (vec![child], classes)
        }
        _ => return Err(invalid()),
    };
    Ok(SourceQuotientOperatorNode712 {
        expression: expr.clone(),
        classes,
        inputs,
    })
}
