use std::{collections::BTreeMap, sync::Arc};

use super::{
    MaterializedRelPlanState, RelCausalCapsule, RelCausalCapsulePayload, RelObservationForest,
    RelQueryError, RelationDelta, RelationReadSource,
};
use crate::{AggregateSpec, CanonicalRowKey, RelExpr};

/// An original-source-bound, non-durable witness for one shared three-relation
/// factor owner serving grouped COUNT and grouped exact F64 SUM.
/// Does not authorize PFC2 durable receipts or arbitrary factorized operators.
#[derive(Debug, Clone)]
pub struct SourceCountExactSumFactorWitness705 {
    plans: Box<[MaterializedRelPlanState]>,
    forest: Arc<RelObservationForest>,
    bags: BTreeMap<kernel_types::SemanticId, BTreeMap<CanonicalRowKey, u64>>,
    initial_revision706: kernel_types::RevisionId,
    transition_chain706: [u8; 32],
}

/// Reifies only canonical classes whose scalar identity retains the exact
/// original Value, without reconstructing a representative of a quotient.
/// Non-injective equivalences (including ASCII case-folded text) fail closed.
pub(super) fn reify_injective_source_key708(
    key: kernel_semantics::CanonicalEqKey,
) -> Result<kernel_model::Value, RelQueryError> {
    use kernel_model::Value;
    use kernel_semantics::CanonicalEqKey;
    Ok(match key {
        CanonicalEqKey::Unit => Value::Unit,
        CanonicalEqKey::Bool(value) => Value::Bool(value),
        CanonicalEqKey::I64(value) => Value::I64(value),
        CanonicalEqKey::F64Bits(value) => Value::F64Bits(value),
        CanonicalEqKey::TextExact(value) => Value::Text(value),
        CanonicalEqKey::LiveEntityId { entity_type, id } => {
            Value::LiveEntityRef { entity_type, id }
        }
        CanonicalEqKey::HistoricalEntityId { entity_type, id } => {
            Value::HistoricalEntityId { entity_type, id }
        }
        _ => return Err(RelQueryError::InconsistentIncrementalDelta),
    })
}

/// Exact bag delta transport used before any operator-specific replay.
/// Multiset deletion is checked before mutation, then applied in one stable pass.
/// Neither SQL fallback nor reconstructed query results authorize this transition.
pub(super) fn apply_exact_bag_delta708(
    rows: &mut Vec<Vec<kernel_model::Value>>,
    removed: &[Vec<kernel_model::Value>],
    inserted: &[Vec<kernel_model::Value>],
) -> Result<(), RelQueryError> {
    use std::collections::HashMap;
    let invalid = || RelQueryError::InconsistentIncrementalDelta;
    if removed.is_empty() {
        rows.extend(inserted.iter().cloned());
        return Ok(());
    }
    let mut requested = HashMap::<&Vec<kernel_model::Value>, usize>::new();
    for row in removed {
        let count = requested.entry(row).or_default();
        *count = count.checked_add(1).ok_or_else(invalid)?;
    }
    let mut missing = requested.clone();
    for row in rows.iter() {
        if let Some(count) = missing.get_mut(row) {
            if *count > 0 {
                *count -= 1;
            }
        }
    }
    if missing.values().any(|count| *count != 0) {
        return Err(invalid());
    }
    rows.retain(|row| {
        if let Some(count) = requested.get_mut(row) {
            if *count > 0 {
                *count -= 1;
                return false;
            }
        }
        true
    });
    rows.extend(inserted.iter().cloned());
    Ok(())
}

impl SourceCountExactSumFactorWitness705 {
    #[must_use]
    pub fn admits_mixed_count_sum_roots707(roots: &[RelExpr]) -> bool {
        Self::admitted_queries(roots)
    }

    #[must_use]
    pub fn root_queries707(&self) -> &[RelExpr] {
        &self.forest.root_expressions
    }

    pub fn capture_original_plan_root707(
        &self,
        root: usize,
    ) -> Result<RelCausalCapsule, RelQueryError> {
        RelCausalCapsule::capture(
            self.plans
                .get(root)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?,
        )
    }

    pub fn certifies_original_plan_root707(
        &self,
        original: &RelCausalCapsule,
        root: usize,
        source: &impl RelationReadSource,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> bool {
        let Some(plan) = self.plans.get(root) else {
            return false;
        };
        let RelCausalCapsulePayload::Plan(actual) = &original.payload else {
            return false;
        };
        actual.as_ref() == plan
            && plan.revision == self.forest.root_revisions[root]
            && plan.transition_epoch == self.forest.transition_epoch
            && self
                .forest
                .certifies_factorized_source_topology698(registry)
            && Self::bags(
                &self.forest.root_expressions,
                source,
                self.forest.semantic_context.context(),
                registry,
            )
            .is_ok_and(|bags| bags == self.bags)
    }

    fn admitted_queries(roots: &[RelExpr]) -> bool {
        if roots.len() != 2 {
            return false;
        }
        let (
            RelExpr::Group {
                input: count_input,
                group_columns: count_columns,
                group_equivalences: count_equivalences,
                aggregate: AggregateSpec::Count { .. },
            },
            RelExpr::Group {
                input: sum_input,
                group_columns: sum_columns,
                group_equivalences: sum_equivalences,
                aggregate: AggregateSpec::ExactF64Sum { .. },
            },
        ) = (&roots[0], &roots[1])
        else {
            return false;
        };
        if count_input != sum_input
            || count_columns != sum_columns
            || count_equivalences != sum_equivalences
            || count_columns.is_empty()
        {
            return false;
        }
        let RelExpr::JoinEq { left, right, .. } = count_input.as_ref() else {
            return false;
        };
        let (
            RelExpr::JoinEq {
                left: inner_left,
                right: inner_right,
                ..
            },
            RelExpr::Scan(_),
        ) = (left.as_ref(), right.as_ref())
        else {
            return false;
        };
        if !matches!(
            (inner_left.as_ref(), inner_right.as_ref()),
            (RelExpr::Scan(_), RelExpr::Scan(_))
        ) {
            return false;
        }
        count_input.scan_relations().len() == 3
    }

    fn bags(
        roots: &[RelExpr],
        source: &impl RelationReadSource,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<BTreeMap<kernel_types::SemanticId, BTreeMap<CanonicalRowKey, u64>>, RelQueryError>
    {
        let mut bags = BTreeMap::new();
        for relation in roots[0].scan_relations() {
            let ty = RelExpr::Scan(relation).typecheck(context, registry)?;
            if !matches!(ty.semantics, kernel_schema::RelationSemantics::Bag { .. }) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            let equivalences = super::relation_column_equivalences(&ty);
            let mut counts = BTreeMap::<CanonicalRowKey, u64>::new();
            source.visit_rows(relation, &mut |row| {
                let key = crate::canonical_row_key(&row.to_vec(), equivalences, context, registry)?;
                let entry = counts.entry(key).or_default();
                *entry = entry
                    .checked_add(1)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                Ok(())
            })?;
            bags.insert(relation, counts);
        }
        Ok(bags)
    }

    pub fn issue_from_pinned_source705(
        plans: &[MaterializedRelPlanState],
        forest: &RelObservationForest,
        source: &impl RelationReadSource,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        let invalid = || RelQueryError::InconsistentIncrementalDelta;
        let roots = plans
            .iter()
            .map(|plan| plan.query.clone())
            .collect::<Vec<_>>();
        if !Self::admitted_queries(&roots)
            || roots.as_slice() != forest.root_expressions.as_ref()
            || forest.roots.len() != 2
            || forest.factor_nodes.len() != 1
            || !forest.certifies_factorized_source_topology698(registry)
            || forest.transition_epoch != 1
            || plans.iter().any(|plan| plan.transition_epoch != 1)
        {
            return Err(invalid());
        }
        let revision = plans[0]
            .revision
            .ok_or(RelQueryError::RevisionBindingMismatch)?;
        if forest.world_revision != Some(revision)
            || forest
                .root_revisions
                .iter()
                .any(|root| *root != Some(revision))
            || plans.iter().any(|plan| {
                plan.revision != Some(revision) || plan.semantic_context != forest.semantic_context
            })
        {
            return Err(invalid());
        }
        let binding = &forest.semantic_context;
        let bags = Self::bags(&roots, source, binding.context(), registry)?;
        for plan in plans {
            let mut expected =
                MaterializedRelPlanState::build_with_source_and_scan_seeds_and_schema_binding(
                    &plan.query,
                    source,
                    binding,
                    registry,
                    &BTreeMap::new(),
                )?;
            expected.bind_revision(revision)?;
            if expected != *plan {
                return Err(invalid());
            }
        }
        let (mut expected, stats) =
            RelObservationForest::build_with_stats_source_bound(&roots, source, binding, registry)?;
        expected.bind_revision(revision)?;
        if stats.factor_workload_selected_owners != 1 || expected != *forest {
            return Err(invalid());
        }
        let transition_chain706 = Self::initial_chain706(revision, &bags, binding.context());
        Ok(Self {
            plans: plans.to_vec().into_boxed_slice(),
            forest: Arc::new(forest.clone()),
            bags,
            initial_revision706: revision,
            transition_chain706,
        })
    }

    pub fn advance_pinned705(
        &self,
        revision: kernel_types::RevisionId,
        deltas: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
        target_source: &impl RelationReadSource,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        let invalid = || RelQueryError::InconsistentIncrementalDelta;
        if self
            .forest
            .world_revision
            .is_none_or(|previous| revision <= previous)
            || deltas.is_empty()
            || self.forest.transition_epoch == u64::MAX
            || !deltas.keys().all(|id| self.bags.contains_key(id))
        {
            return Err(invalid());
        }
        let context = self.forest.semantic_context.context();
        let mut next_bags = self.bags.clone();
        for (id, delta) in deltas {
            let ty = RelExpr::Scan(*id).typecheck(context, registry)?;
            if ty != delta.result_type {
                return Err(invalid());
            }
            let equivalences = super::relation_column_equivalences(&ty);
            let rows = next_bags.get_mut(id).ok_or_else(invalid)?;
            for removed in &delta.removed {
                let key = crate::canonical_row_key(removed, equivalences, context, registry)?;
                let mass = rows.get_mut(&key).ok_or_else(invalid)?;
                *mass = mass.checked_sub(1).ok_or_else(invalid)?;
                if *mass == 0 {
                    rows.remove(&key);
                }
            }
            for inserted in &delta.inserted {
                let key = crate::canonical_row_key(inserted, equivalences, context, registry)?;
                let mass = rows.entry(key).or_default();
                *mass = mass.checked_add(1).ok_or_else(invalid)?;
            }
        }
        if next_bags
            != Self::bags(
                &self.forest.root_expressions,
                target_source,
                context,
                registry,
            )?
        {
            return Err(invalid());
        }
        let (next_forest, effects) = self
            .forest
            .candidate_from_relation_deltas_for_revision(revision, deltas, context, registry)?;
        if !next_forest.certifies_factorized_source_topology698(registry)
            || next_forest.factor_nodes != self.forest.factor_nodes
            || next_forest.factor_owner_routes != self.forest.factor_owner_routes
            || next_forest.factor_root_programs != self.forest.factor_root_programs
            || next_forest.fanout_plans != self.forest.fanout_plans
        {
            return Err(invalid());
        }
        let mut next_plans = Vec::with_capacity(self.plans.len());
        for (root, plan) in self.plans.iter().enumerate() {
            let (candidate, effect) = plan
                .candidate_from_relation_deltas_for_revision(revision, deltas, context, registry)?;
            if effects.get(root) != Some(&effect) {
                return Err(invalid());
            }
            let mut independently_built =
                MaterializedRelPlanState::build_with_source_and_scan_seeds_and_schema_binding(
                    &candidate.query,
                    target_source,
                    &candidate.semantic_context,
                    registry,
                    &BTreeMap::new(),
                )?;
            independently_built.bind_revision(revision)?;
            let expected = independently_built.output_value(context, registry)?;
            if candidate.output_value(context, registry)? != expected
                || next_forest.root_output_value(root, context, registry)? != expected
            {
                return Err(invalid());
            }
            next_plans.push(candidate);
        }
        let transition_chain706 = Self::advance_chain706(
            self.transition_chain706,
            self.forest.world_revision.ok_or_else(invalid)?,
            revision,
            next_forest.transition_epoch,
            deltas,
            &next_bags,
            context,
            registry,
        )?;
        Ok(Self {
            plans: next_plans.into_boxed_slice(),
            forest: Arc::new(next_forest),
            bags: next_bags,
            initial_revision706: self.initial_revision706,
            transition_chain706,
        })
    }

    #[must_use]
    pub fn certifies_recovered_root705(
        &self,
        capsule: &RelCausalCapsule,
        root: usize,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> bool {
        let RelCausalCapsulePayload::Forest {
            forest,
            root: recovered,
        } = &capsule.payload
        else {
            return false;
        };
        root < self.plans.len()
            && *recovered == root
            && forest.as_ref() == self.forest.as_ref()
            && forest.certifies_factorized_source_topology698(registry)
            && self.plans[root].transition_epoch == forest.transition_epoch
            && self.plans[root].revision == forest.root_revisions[root]
    }

    fn update_bags_hash706(
        digest: &mut sha2::Sha256,
        bags: &BTreeMap<kernel_types::SemanticId, BTreeMap<CanonicalRowKey, u64>>,
    ) {
        use sha2::Digest;
        digest.update((bags.len() as u64).to_le_bytes());
        for (relation, classes) in bags {
            digest.update(relation.raw().to_le_bytes());
            digest.update((classes.len() as u64).to_le_bytes());
            for (key, mass) in classes {
                let bytes = kernel_semantics::encode_canonical_eq_key_tuple(key);
                digest.update((bytes.len() as u64).to_le_bytes());
                digest.update(bytes);
                digest.update(mass.to_le_bytes());
            }
        }
    }

    fn initial_chain706(
        revision: kernel_types::RevisionId,
        bags: &BTreeMap<kernel_types::SemanticId, BTreeMap<CanonicalRowKey, u64>>,
        context: &kernel_schema::SemanticContext,
    ) -> [u8; 32] {
        use sha2::Digest;
        let mut hash = sha2::Sha256::new();
        hash.update(b"CFMD-PFC3-COUNT-EXACT-F64SUM-operator-source-initial-v1");
        hash.update(revision.raw().to_le_bytes());
        hash.update(context.revision().schema.raw().to_le_bytes());
        hash.update(context.revision().environment.raw().to_le_bytes());
        Self::update_bags_hash706(&mut hash, bags);
        hash.finalize().into()
    }

    fn advance_chain706(
        prior: [u8; 32],
        from: kernel_types::RevisionId,
        to: kernel_types::RevisionId,
        epoch: u64,
        deltas: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
        bags: &BTreeMap<kernel_types::SemanticId, BTreeMap<CanonicalRowKey, u64>>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<[u8; 32], RelQueryError> {
        use sha2::Digest;
        let invalid = || RelQueryError::InconsistentIncrementalDelta;
        let mut hash = sha2::Sha256::new();
        hash.update(b"CFMD-PFC3-COUNT-EXACT-F64SUM-operator-source-transition-v1");
        hash.update(prior);
        hash.update(from.raw().to_le_bytes());
        hash.update(to.raw().to_le_bytes());
        hash.update(epoch.to_le_bytes());
        hash.update((deltas.len() as u64).to_le_bytes());
        for (relation, delta) in deltas {
            hash.update(relation.raw().to_le_bytes());
            let ty = RelExpr::Scan(*relation).typecheck(context, registry)?;
            if delta.result_type != ty {
                return Err(invalid());
            }
            let equivalences = super::relation_column_equivalences(&ty);
            for rows in [&delta.removed, &delta.inserted] {
                let mut classes = BTreeMap::<CanonicalRowKey, u64>::new();
                for row in rows {
                    let key = crate::canonical_row_key(row, equivalences, context, registry)?;
                    let entry = classes.entry(key).or_default();
                    *entry = entry.checked_add(1).ok_or_else(invalid)?;
                }
                Self::update_bags_hash706(&mut hash, &BTreeMap::from([(*relation, classes)]));
            }
        }
        Self::update_bags_hash706(&mut hash, bags);
        Ok(hash.finalize().into())
    }

    #[must_use]
    pub fn chain_identity706(&self) -> (kernel_types::RevisionId, [u8; 32]) {
        (self.initial_revision706, self.transition_chain706)
    }
    #[must_use]
    pub fn source_epoch706(&self) -> (Option<kernel_types::RevisionId>, u64) {
        (self.forest.world_revision, self.forest.transition_epoch)
    }

    pub fn certify_native_initial1159(
        roots: &[RelExpr],
        revision: kernel_types::RevisionId,
        images: &[crate::SourceGammaSupportImage662],
        source: &dyn crate::RelationReadSource,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<[u8; 32], RelQueryError> {
        use super::source_native_mixed1159::MixedShape1159;
        let invalid = || RelQueryError::InconsistentIncrementalDelta;
        let shape = MixedShape1159::pair(roots, &context.schema).ok_or_else(invalid)?;
        shape.certify_equivalence(context, registry)?;
        let (_, bags) = super::source_graph_replay710::decode_authenticated_images710(
            &roots[0].scan_relations(),
            images,
            revision,
            false,
            context,
            registry,
        )?;
        if bags != shape.read_bags(source, context, registry)? {
            return Err(invalid());
        }
        Ok(Self::initial_chain706(revision, &bags, context))
    }

    /// Runtime PFC3 transcript certification. Exact native shapes never build a
    /// dense Plan, including when validating a receipt from the older issuer.
    pub fn certify_authenticated_operator_history1159(
        roots: &[RelExpr],
        initial_revision: kernel_types::RevisionId,
        initial: &[crate::SourceGammaSupportImage662],
        transitions: &[(
            kernel_types::RevisionId,
            BTreeMap<kernel_types::SemanticId, RelationDelta>,
            Vec<crate::SourceGammaSupportImage662>,
        )],
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(kernel_types::RevisionId, [u8; 32], u64), RelQueryError> {
        use super::source_native_mixed1159::MixedShape1159;
        let invalid = || RelQueryError::InconsistentIncrementalDelta;
        let Some(shape) = MixedShape1159::pair(roots, &context.schema) else {
            let proof = Self::replay_authenticated_operator_history706(
                roots,
                initial_revision,
                initial,
                transitions,
                context,
                registry,
            )?;
            let (origin, chain) = proof.chain_identity706();
            let (revision, epoch) = proof.source_epoch706();
            if origin != initial_revision
                || revision != Some(transitions.last().map_or(initial_revision, |step| step.0))
            {
                return Err(invalid());
            }
            return Ok((origin, chain, epoch));
        };
        shape.certify_equivalence(context, registry)?;
        let relations = roots[0].scan_relations();
        let decode = |images: &[crate::SourceGammaSupportImage662], at, reify| {
            super::source_graph_replay710::decode_authenticated_images710(
                &relations, images, at, reify, context, registry,
            )
        };
        let (source, mut bags) = decode(initial, initial_revision, true)?;
        let binding =
            kernel_semantics::SchemaAuthority::certify(context, registry).map_err(|_| invalid())?;
        let mut forest = RelObservationForest::build_source_native_mixed1159(
            roots,
            &source,
            &binding,
            registry,
            initial_revision,
        )?;
        drop(source);
        let mut chain = Self::initial_chain706(initial_revision, &bags, context);
        let mut revision = initial_revision;
        for (target, deltas, images) in transitions {
            if *target <= revision || deltas.is_empty() {
                return Err(invalid());
            }
            let (_, authenticated) = decode(images, *target, false)?;
            for (relation, delta) in deltas {
                let ty = RelExpr::Scan(*relation).typecheck(context, registry)?;
                if delta.result_type != ty {
                    return Err(invalid());
                }
                let classes = bags.get_mut(relation).ok_or_else(invalid)?;
                let equivalences = super::relation_column_equivalences(&ty);
                for row in &delta.removed {
                    let key = crate::canonical_row_key(row, equivalences, context, registry)?;
                    let count = classes.get_mut(&key).ok_or_else(invalid)?;
                    *count = count.checked_sub(1).ok_or_else(invalid)?;
                    if *count == 0 {
                        classes.remove(&key);
                    }
                }
                for row in &delta.inserted {
                    let key = crate::canonical_row_key(row, equivalences, context, registry)?;
                    let count = classes.entry(key).or_default();
                    *count = count.checked_add(1).ok_or_else(invalid)?;
                }
            }
            if bags != authenticated {
                return Err(invalid());
            }
            let (next, _) = forest
                .candidate_from_relation_deltas_for_revision(*target, deltas, context, registry)?;
            if !next.certifies_factorized_source_topology698(registry)
                || next.factor_nodes != forest.factor_nodes
                || next.factor_owner_routes != forest.factor_owner_routes
                || next.factor_root_programs != forest.factor_root_programs
                || next.fanout_plans != forest.fanout_plans
            {
                return Err(invalid());
            }
            shape.certify_outputs(&bags, &next, registry)?;
            chain = Self::advance_chain706(
                chain,
                revision,
                *target,
                next.transition_epoch,
                deltas,
                &bags,
                context,
                registry,
            )?;
            forest = next;
            revision = *target;
        }
        Ok((initial_revision, chain, forest.transition_epoch))
    }

    /// Independently replays a three-source COUNT/ExactF64Sum operator world from
    /// authenticated B1 class masses and chronological relation deltas. It
    /// intentionally admits only losslessly reifiable I64/F64-bitwise classes:
    /// a general equivalence class need not identify its original row value.
    /// Each step passes through the existing dual Plan/Factor transition proof.
    pub fn replay_authenticated_operator_history706(
        roots: &[RelExpr],
        initial_revision: kernel_types::RevisionId,
        initial: &[crate::SourceGammaSupportImage662],
        transitions: &[(
            kernel_types::RevisionId,
            BTreeMap<kernel_types::SemanticId, RelationDelta>,
            Vec<crate::SourceGammaSupportImage662>,
        )],
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        let invalid = || RelQueryError::InconsistentIncrementalDelta;
        if !Self::admitted_queries(roots) {
            return Err(invalid());
        }
        let relations = roots[0].scan_relations();
        let decode = |images: &[crate::SourceGammaSupportImage662],
                      at: kernel_types::RevisionId,
                      reify: bool| {
            super::source_graph_replay710::decode_authenticated_images710(
                &relations, images, at, reify, context, registry,
            )
        };
        let (mut source, _) = decode(initial, initial_revision, true)?;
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
        let (mut forest, stats) = RelObservationForest::build_with_stats_source_bound(
            roots, &source, &binding, registry,
        )?;
        if stats.factor_workload_selected_owners != 1 {
            return Err(invalid());
        }
        forest.bind_revision(initial_revision)?;
        let mut proof = Self::issue_from_pinned_source705(&plans, &forest, &source, registry)?;
        let mut revision = initial_revision;
        for (target_revision, deltas, images) in transitions {
            if *target_revision <= revision || deltas.is_empty() {
                return Err(invalid());
            }
            for (relation, delta) in deltas {
                let ty = RelExpr::Scan(*relation).typecheck(context, registry)?;
                if delta.result_type != ty {
                    return Err(invalid());
                }
                let rows = source.relations.get_mut(relation).ok_or_else(invalid)?;
                apply_exact_bag_delta708(rows, &delta.removed, &delta.inserted)?;
            }
            let (_, authenticated_masses) = decode(images, *target_revision, false)?;
            if Self::bags(roots, &source, context, registry)? != authenticated_masses {
                return Err(invalid());
            }
            proof = proof.advance_pinned705(*target_revision, deltas, &source, registry)?;
            revision = *target_revision;
        }
        Ok(proof)
    }
}

#[cfg(test)]
mod cont708_exact_bag_transport_tests {
    use super::apply_exact_bag_delta708;
    use kernel_model::Value;

    #[test]
    fn cont708_lossless_scalar_reification_is_injective_and_rejects_folded_text() {
        use super::reify_injective_source_key708;
        use kernel_semantics::CanonicalEqKey;
        use kernel_types::{EntityId, SemanticId};
        let ty = SemanticId::new(708);
        let id = EntityId::new(17);
        let admitted = [
            (CanonicalEqKey::Unit, Value::Unit),
            (CanonicalEqKey::Bool(false), Value::Bool(false)),
            (CanonicalEqKey::I64(i64::MIN), Value::I64(i64::MIN)),
            (
                CanonicalEqKey::F64Bits(f64::NAN.to_bits()),
                Value::F64Bits(f64::NAN.to_bits()),
            ),
            (
                CanonicalEqKey::TextExact("AbC".to_owned().into()),
                Value::Text("AbC".to_owned().into()),
            ),
            (
                CanonicalEqKey::LiveEntityId {
                    entity_type: ty,
                    id,
                },
                Value::LiveEntityRef {
                    entity_type: ty,
                    id,
                },
            ),
            (
                CanonicalEqKey::HistoricalEntityId {
                    entity_type: ty,
                    id,
                },
                Value::HistoricalEntityId {
                    entity_type: ty,
                    id,
                },
            ),
        ];
        for (key, value) in admitted {
            assert_eq!(reify_injective_source_key708(key).unwrap(), value);
        }
        assert!(
            reify_injective_source_key708(CanonicalEqKey::TextAsciiCaseInsensitive(
                "abc".to_owned().into()
            ),)
            .is_err()
        );
        assert!(reify_injective_source_key708(
            CanonicalEqKey::Seq(vec![CanonicalEqKey::I64(1)].into()),
        ).is_err());
    }

    #[test]
    fn cont708_transport_is_atomic_on_underflow_and_preserves_order_and_f64_bits() {
        let a = vec![Value::I64(1), Value::F64Bits((-0.0_f64).to_bits())];
        let b = vec![Value::I64(1), Value::F64Bits(0.0_f64.to_bits())];
        let c = vec![Value::I64(2), Value::F64Bits(f64::NAN.to_bits())];
        let mut rows = vec![a.clone(), b.clone(), a.clone(), c.clone(), b.clone()];
        let old = rows.clone();
        assert!(
            apply_exact_bag_delta708(&mut rows, &[a.clone(), a.clone(), a.clone()], &[]).is_err()
        );
        assert_eq!(rows, old);
        assert!(apply_exact_bag_delta708(&mut rows, &[vec![Value::I64(999)]], &[]).is_err());
        assert_eq!(rows, old);
        apply_exact_bag_delta708(&mut rows, &[a.clone(), b.clone()], &[a.clone(), c.clone()])
            .unwrap();
        assert_eq!(
            rows,
            vec![
                a,
                c.clone(),
                b,
                vec![Value::I64(1), Value::F64Bits((-0.0_f64).to_bits())],
                c
            ]
        );
    }

    #[test]
    #[ignore]
    fn cont708_exact_bag_delta_transport_diagnostic_microbenchmark() {
        use std::time::Instant;
        for removed_count in [128usize, 512, 1536] {
            let original = (0..8192)
                .map(|index| vec![Value::I64(index as i64)])
                .collect::<Vec<_>>();
            let removed = (0..removed_count)
                .map(|index| vec![Value::I64(((index * 127) % 8192) as i64)])
                .collect::<Vec<_>>();
            let inserted = (0..removed_count)
                .map(|index| vec![Value::I64((8192 + index) as i64)])
                .collect::<Vec<_>>();
            let mut old_times = Vec::new();
            let mut new_times = Vec::new();
            for iteration in 0..7 {
                let mut old = original.clone();
                let mut new = original.clone();
                if iteration % 2 == 0 {
                    let start = Instant::now();
                    for row in &removed {
                        let position = old.iter().position(|item| item == row).unwrap();
                        old.remove(position);
                    }
                    old.extend(inserted.iter().cloned());
                    old_times.push(start.elapsed().as_micros());
                    let start = Instant::now();
                    apply_exact_bag_delta708(&mut new, &removed, &inserted).unwrap();
                    new_times.push(start.elapsed().as_micros());
                } else {
                    let start = Instant::now();
                    apply_exact_bag_delta708(&mut new, &removed, &inserted).unwrap();
                    new_times.push(start.elapsed().as_micros());
                    let start = Instant::now();
                    for row in &removed {
                        let position = old.iter().position(|item| item == row).unwrap();
                        old.remove(position);
                    }
                    old.extend(inserted.iter().cloned());
                    old_times.push(start.elapsed().as_micros());
                }
                assert_eq!(old, new);
            }
            old_times.sort_unstable();
            new_times.sort_unstable();
            println!(
                "CONT708_TRANSPORT|removed={removed_count}|old_us={}|new_us={}",
                old_times[3], new_times[3]
            );
        }
    }

    #[test]
    fn cont708_transport_matches_ordered_multiset_reference_across_dense_churn() {
        for seed in 0..25_u64 {
            let mut fast = (0..1024)
                .map(|i| vec![Value::I64(((i * 17 + seed as usize) % 79) as i64)])
                .collect::<Vec<_>>();
            let mut reference = fast.clone();
            let removed = (0..179)
                .map(|i| vec![Value::I64(((i * 17 + seed as usize) % 79) as i64)])
                .collect::<Vec<_>>();
            let inserted = (0..240)
                .map(|i| vec![Value::I64(((i * 41 + seed as usize) % 67) as i64)])
                .collect::<Vec<_>>();
            for row in &removed {
                let position = reference
                    .iter()
                    .position(|existing| existing == row)
                    .unwrap();
                reference.remove(position);
            }
            reference.extend(inserted.iter().cloned());
            apply_exact_bag_delta708(&mut fast, &removed, &inserted).unwrap();
            assert_eq!(fast, reference, "seed={seed}");
        }
    }
}
