use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use super::{MaterializedRelPlanState, RelObservationForest};
use crate::{CanonicalRowKey, RelExpr, RelQueryError, RelationDelta, SourceGammaSupportImage662};

/// Lossless, source-authenticated historical reconstruction result. Each
/// source image and relation transition is checked against the full retained
/// operator graph, not only its user-visible projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceTypedGraphReplay710 {
    forest: Arc<RelObservationForest>,
    plans: Box<[MaterializedRelPlanState]>,
    initial_revision: kernel_types::RevisionId,
    verified_steps: usize,
}

impl SourceTypedGraphReplay710 {
    pub fn forest(&self) -> &RelObservationForest {
        &self.forest
    }
    pub fn plans(&self) -> &[MaterializedRelPlanState] {
        &self.plans
    }
    pub fn initial_revision(&self) -> kernel_types::RevisionId {
        self.initial_revision
    }
    pub fn verified_steps(&self) -> usize {
        self.verified_steps
    }
    pub fn revision(&self) -> Option<kernel_types::RevisionId> {
        self.forest.world_revision
    }

    /// Replays the original typed DAG under an independently authenticated B1
    /// support and exact WAL transition sequence. Non-injective quotient classes
    /// are rejected rather than assigned an arbitrary representative.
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
        let (mut source, _) = decode_authenticated_images710(
            &relations,
            initial_images,
            initial_revision,
            true,
            context,
            registry,
        )?;
        let mut quotient_masses = super::source_quotient_replay711::decode_quotient_images711(
            &relations,
            initial_images,
            initial_revision,
            context,
            registry,
        )?;
        let binding =
            kernel_semantics::SchemaAuthority::certify(context, registry).map_err(|_| invalid())?;
        let mut plans = Vec::with_capacity(roots.len());
        for root in roots {
            let mut plan =
                MaterializedRelPlanState::build_with_source_and_scan_seeds_and_schema_binding(
                    root,
                    &source,
                    &binding,
                    registry,
                    &BTreeMap::new(),
                )?;
            plan.bind_revision(initial_revision)?;
            plans.push(plan);
        }
        let (mut forest, _) = RelObservationForest::build_with_stats_source_bound(
            roots, &source, &binding, registry,
        )?;
        forest.bind_revision(initial_revision)?;
        let mut previous = initial_revision;
        for (revision, deltas, images) in transitions {
            if *revision <= previous
                || deltas.is_empty()
                || deltas.keys().any(|relation| !relations.contains(relation))
            {
                return Err(invalid());
            }
            for (relation, delta) in deltas {
                let expected_type = RelExpr::Scan(*relation).typecheck(context, registry)?;
                if delta.result_type != expected_type {
                    return Err(invalid());
                }
                let rows = source.relations.get_mut(relation).ok_or_else(invalid)?;
                super::continuation_bridge705::apply_exact_bag_delta708(
                    rows,
                    &delta.removed,
                    &delta.inserted,
                )?;
            }
            let trusted_masses = super::source_quotient_replay711::decode_quotient_images711(
                &relations, images, *revision, context, registry,
            )?;
            super::source_quotient_replay711::certify_quotient_step711(
                &mut quotient_masses,
                deltas,
                &trusted_masses,
                context,
                registry,
            )?;
            let calculated = source_bag_masses710(&relations, &source, context, registry)?;
            if trusted_masses != calculated {
                return Err(invalid());
            }
            let (next_forest, _) = forest.candidate_from_relation_deltas_for_revision(
                *revision, deltas, context, registry,
            )?;
            if !forest.certifies_typed_source_step709(&next_forest, deltas, context, registry) {
                return Err(invalid());
            }
            for plan in &mut plans {
                let dependencies = plan.query.scan_relations();
                let relevant = deltas
                    .iter()
                    .filter(|(relation, _)| dependencies.contains(relation))
                    .map(|(relation, delta)| (*relation, delta.clone()))
                    .collect::<BTreeMap<_, _>>();
                let next_plan = if relevant.is_empty() {
                    plan.clone()
                } else {
                    plan.candidate_from_relation_deltas_for_revision(
                        *revision, &relevant, context, registry,
                    )?
                    .0
                };
                if !plan.certifies_typed_source_step709(&next_plan, deltas, context, registry) {
                    return Err(invalid());
                }
                *plan = next_plan;
            }
            for (root, plan) in plans.iter().enumerate() {
                let ty = roots[root].typecheck(context, registry)?;
                if !crate::relation_oracles::relation_values_semantically_equivalent(
                    &next_forest.root_output_value(root, context, registry)?,
                    &plan.output_value(context, registry)?,
                    &ty,
                    context,
                    registry,
                )? {
                    return Err(invalid());
                }
            }
            forest = next_forest;
            previous = *revision;
        }
        Ok(Self {
            forest: Arc::new(forest),
            plans: plans.into_boxed_slice(),
            initial_revision,
            verified_steps: transitions.len(),
        })
    }
}

fn source_bag_masses710(
    relations: &BTreeSet<kernel_types::SemanticId>,
    source: &kernel_model::FiniteModel,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<BTreeMap<kernel_types::SemanticId, BTreeMap<CanonicalRowKey, u64>>, RelQueryError> {
    let mut out = BTreeMap::new();
    for relation in relations {
        let ty = RelExpr::Scan(*relation).typecheck(context, registry)?;
        let equivalences = super::relation_column_equivalences(&ty);
        let mut counts = BTreeMap::<CanonicalRowKey, u64>::new();
        for row in source
            .relations
            .get(relation)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?
        {
            let key = crate::canonical_row_key(row, equivalences, context, registry)?;
            let count = counts.entry(key).or_default();
            *count = count
                .checked_add(1)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        }
        out.insert(*relation, counts);
    }
    Ok(out)
}

pub(super) fn decode_authenticated_images710(
    relations: &std::collections::BTreeSet<kernel_types::SemanticId>,
    images: &[crate::SourceGammaSupportImage662],
    at: kernel_types::RevisionId,
    reify: bool,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<
    (
        kernel_model::FiniteModel,
        BTreeMap<kernel_types::SemanticId, BTreeMap<CanonicalRowKey, u64>>,
    ),
    RelQueryError,
> {
    let invalid = || RelQueryError::InconsistentIncrementalDelta;
    if images.len() != relations.len() {
        return Err(invalid());
    }
    let mut model = kernel_model::FiniteModel::default();
    let mut masses = BTreeMap::new();
    let mut previous_relation = None;
    for image in images {
        if !relations.contains(&image.relation)
            || previous_relation.is_some_and(|last| image.relation <= last)
            || image.revision > at
            || image.schema_revision != context.revision().schema
            || image.environment_revision != context.revision().environment
        {
            return Err(invalid());
        }
        previous_relation = Some(image.relation);
        let ty = RelExpr::Scan(image.relation).typecheck(context, registry)?;
        if !matches!(ty.semantics, kernel_schema::RelationSemantics::Bag { .. }) {
            return Err(invalid());
        }
        let classes = match &image.support {
            crate::SourceGammaSupportKind662::Current { classes, .. } => classes
                .iter()
                .map(|(key, handles)| (key, handles.len() as u64))
                .collect::<Vec<_>>(),
            crate::SourceGammaSupportKind662::Historical { classes } => classes
                .iter()
                .map(|(key, mass)| (key, *mass))
                .collect::<Vec<_>>(),
        };
        let mut previous_key: Option<&Vec<u8>> = None;
        let mut rows = Vec::new();
        let mut class_masses = BTreeMap::new();
        let mut total = 0usize;
        for (encoded, mass) in classes {
            if mass == 0 || previous_key.is_some_and(|old| old >= encoded) || mass > 1_000_000 {
                return Err(invalid());
            }
            previous_key = Some(encoded);
            let keys =
                kernel_semantics::decode_canonical_eq_key_tuple(encoded).map_err(|_| invalid())?;
            if keys.len() != ty.columns.len()
                || kernel_semantics::encode_canonical_eq_key_tuple(&keys) != *encoded
            {
                return Err(invalid());
            }
            let row = keys
                .into_iter()
                .map(super::continuation_bridge705::reify_injective_source_key708)
                .collect::<Result<Vec<_>, _>>()?;
            let checked = crate::canonical_row_key(
                &row,
                super::relation_column_equivalences(&ty),
                context,
                registry,
            )?;
            if kernel_semantics::encode_canonical_eq_key_tuple(&checked) != *encoded {
                return Err(invalid());
            }
            let copies = usize::try_from(mass).map_err(|_| invalid())?;
            total = total.checked_add(copies).ok_or_else(invalid)?;
            if total > 1_000_000 {
                return Err(invalid());
            }
            if class_masses.insert(checked, mass).is_some() {
                return Err(invalid());
            }
            if reify {
                rows.extend(std::iter::repeat_n(row, copies));
            }
        }
        if reify {
            model.relations.insert(image.relation, rows);
        }
        masses.insert(image.relation, class_masses);
    }
    Ok((model, masses))
}
