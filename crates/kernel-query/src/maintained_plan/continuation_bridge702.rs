use std::{collections::BTreeMap, sync::Arc};

use sha2::{Digest, Sha256};

use crate::{
    AggregateSpec, CanonicalRowKey, SourceGammaSupportImage662, SourceGammaSupportKind662,
    canonical_row_key,
};

use super::{
    MaterializedRelPlanState, RelCausalCapsule, RelCausalCapsulePayload, RelExpr,
    RelObservationForest, RelQueryError, RelationDelta, RelationReadSource,
    relation_column_equivalences,
};

/// Source-bound dual representation of multiple COUNT projections over one
/// two-source bag equijoin. All roots share the same join key and source bags.
/// This is not evidence for arbitrary factorized operators or a durable receipt.
#[derive(Debug, Clone)]
pub struct SourceMultiRootFactorCountWitness702 {
    source_plans: Box<[MaterializedRelPlanState]>,
    source_factor: Arc<RelObservationForest>,
    source_bags: BTreeMap<kernel_types::SemanticId, BTreeMap<CanonicalRowKey, u64>>,
    initial_revision703: kernel_types::RevisionId,
    transition_chain703: [u8; 32],
}

impl SourceMultiRootFactorCountWitness702 {
    #[must_use]
    pub fn admits_count_roots703(queries: &[RelExpr]) -> bool {
        Self::validated_count_roots702(queries) && queries.len() == 2
    }

    fn validated_count_roots702(queries: &[RelExpr]) -> bool {
        if queries.len() < 2 {
            return false;
        }
        let mut first = None;
        let mut projection_shapes = std::collections::BTreeSet::new();
        for query in queries {
            let RelExpr::Group {
                input,
                group_columns,
                group_equivalences,
                aggregate: AggregateSpec::Count { .. },
            } = query
            else {
                return false;
            };
            let RelExpr::JoinEq {
                left,
                right,
                left_column,
                right_column,
                equivalence,
            } = input.as_ref()
            else {
                return false;
            };
            let (RelExpr::Scan(left_relation), RelExpr::Scan(right_relation)) =
                (left.as_ref(), right.as_ref())
            else {
                return false;
            };
            if left_relation == right_relation || *left_column != 0 || *right_column != 0 {
                return false;
            }
            let shape = if group_columns.is_empty() && group_equivalences.is_empty() {
                0
            } else if group_columns.as_slice() == [0]
                && group_equivalences.as_slice() == [*equivalence]
            {
                1
            } else {
                return false;
            };
            if !projection_shapes.insert(shape) {
                return false;
            }
            let binding = (
                *left_relation,
                *right_relation,
                *left_column,
                *right_column,
                *equivalence,
            );
            if first.is_some_and(|previous| previous != binding) {
                return false;
            }
            first = Some(binding);
        }
        true
    }

    fn read_bags702(
        query: &RelExpr,
        source: &impl RelationReadSource,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<BTreeMap<kernel_types::SemanticId, BTreeMap<CanonicalRowKey, u64>>, RelQueryError>
    {
        let mut bags = BTreeMap::new();
        for relation in query.scan_relations() {
            let ty = RelExpr::Scan(relation).typecheck(context, registry)?;
            let equivalences = relation_column_equivalences(&ty);
            let mut counts = BTreeMap::<CanonicalRowKey, u64>::new();
            source.visit_rows(relation, &mut |row| {
                let key = canonical_row_key(&row.to_vec(), equivalences, context, registry)?;
                let entry = counts.entry(key).or_insert(0);
                *entry = entry
                    .checked_add(1)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                Ok(())
            })?;
            bags.insert(relation, counts);
        }
        Ok(bags)
    }

    fn update_bag_digest703(
        digest: &mut Sha256,
        bags: &BTreeMap<kernel_types::SemanticId, BTreeMap<CanonicalRowKey, u64>>,
    ) {
        digest.update((bags.len() as u64).to_le_bytes());
        for (relation, rows) in bags {
            digest.update(relation.raw().to_le_bytes());
            digest.update((rows.len() as u64).to_le_bytes());
            for (row, count) in rows {
                let encoded = kernel_semantics::encode_canonical_eq_key_tuple(row.as_ref());
                digest.update((encoded.len() as u64).to_le_bytes());
                digest.update(encoded);
                digest.update(count.to_le_bytes());
            }
        }
    }

    fn initial_chain703(
        revision: kernel_types::RevisionId,
        bags: &BTreeMap<kernel_types::SemanticId, BTreeMap<CanonicalRowKey, u64>>,
    ) -> [u8; 32] {
        let mut digest = Sha256::new();
        digest.update(b"CFMD-PFC2-typed-source-history-v1");
        digest.update(revision.raw().to_le_bytes());
        digest.update(1_u64.to_le_bytes());
        Self::update_bag_digest703(&mut digest, bags);
        digest.finalize().into()
    }

    #[must_use]
    pub fn transition_chain703(&self) -> [u8; 32] {
        self.transition_chain703
    }

    #[must_use]
    pub fn initial_revision703(&self) -> kernel_types::RevisionId {
        self.initial_revision703
    }

    #[must_use]
    pub fn source_revision703(&self) -> Option<kernel_types::RevisionId> {
        self.source_factor.world_revision
    }

    #[must_use]
    pub fn root_queries703(&self) -> &[RelExpr] {
        &self.source_factor.root_expressions
    }

    pub fn capture_original_plan_root703(
        &self,
        root: usize,
    ) -> Result<RelCausalCapsule, RelQueryError> {
        RelCausalCapsule::capture(
            self.source_plans
                .get(root)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?,
        )
    }

    /// An issued Plan root must match the original chronological Plan state.
    /// The caller must pin/authenticate the independently read source revision.
    pub fn certifies_original_root_at_source703(
        &self,
        original: &RelCausalCapsule,
        root: usize,
        source: &impl RelationReadSource,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> bool {
        let Some(plan) = self.source_plans.get(root) else {
            return false;
        };
        let RelCausalCapsulePayload::Plan(original_plan) = &original.payload else {
            return false;
        };
        original_plan.as_ref() == plan
            && original.revision()
                == self
                    .source_factor
                    .world_revision
                    .unwrap_or(original.revision())
            && self.source_factor.transition_epoch == plan.transition_epoch
            && self
                .source_factor
                .certifies_factorized_source_topology698(registry)
            && Self::read_bags702(
                &plan.query,
                source,
                plan.semantic_context.context(),
                registry,
            )
            .is_ok_and(|source_bags| source_bags == self.source_bags)
    }

    /// Issue only after independent full Plan and shared Factor builds against
    /// the same pinned reader. Exact states include the owner routing, dispatch,
    /// projection program, schema, revision, and retained factor tables.
    pub fn issue_from_pinned_source702(
        plans: &[MaterializedRelPlanState],
        factor: &RelObservationForest,
        source: &impl RelationReadSource,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        let invalid = || RelQueryError::InconsistentIncrementalDelta;
        let queries = plans
            .iter()
            .map(|plan| plan.query.clone())
            .collect::<Vec<_>>();
        if !Self::validated_count_roots702(&queries)
            || plans.len() != factor.roots.len()
            || factor.factor_nodes.len() != 1
            || !factor.factor_owner_routes.iter().all(Option::is_some)
            || !factor.certifies_factorized_source_topology698(registry)
            || factor.transition_epoch != 1
            || plans.iter().any(|plan| plan.transition_epoch != 1)
            || queries.as_slice() != factor.root_expressions.as_ref()
        {
            return Err(invalid());
        }
        let revision = plans[0]
            .revision
            .ok_or(RelQueryError::RevisionBindingMismatch)?;
        if factor.world_revision != Some(revision)
            || factor
                .root_revisions
                .iter()
                .any(|root| *root != Some(revision))
            || plans.iter().any(|plan| {
                plan.revision != Some(revision) || plan.semantic_context != factor.semantic_context
            })
        {
            return Err(invalid());
        }
        let binding = &plans[0].semantic_context;
        for relation in plans[0].query.scan_relations() {
            let ty = RelExpr::Scan(relation).typecheck(binding.context(), registry)?;
            if !matches!(ty.semantics, kernel_schema::RelationSemantics::Bag { .. }) {
                return Err(invalid());
            }
        }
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
        let (mut expected, stats) = RelObservationForest::build_with_stats_source_bound(
            &queries, source, binding, registry,
        )?;
        expected.bind_revision(revision)?;
        if stats.factor_workload_selected_owners != 1 || expected != *factor {
            return Err(invalid());
        }
        let source_bags = Self::read_bags702(&plans[0].query, source, binding.context(), registry)?;
        let transition_chain703 = Self::initial_chain703(revision, &source_bags);
        Ok(Self {
            source_plans: plans.to_vec().into_boxed_slice(),
            source_factor: Arc::new(factor.clone()),
            source_bags,
            initial_revision703: revision,
            transition_chain703,
        })
    }

    /// A chronological source-issued transition. The original certified states
    /// are advanced through the actual typed delta, and the resulting canonical
    /// source bags must equal the target pinned reader. The retained operator
    /// states are advanced chronologically, not replaced by fresh epoch-1 builds.
    /// Caller must authenticate both revision-bound readers externally.
    pub fn advance_from_pinned_transition702(
        &self,
        target_revision: kernel_types::RevisionId,
        deltas: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
        target_source: &impl RelationReadSource,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        let invalid = || RelQueryError::InconsistentIncrementalDelta;
        let current = self
            .source_factor
            .world_revision
            .ok_or(RelQueryError::RevisionBindingMismatch)?;
        if target_revision <= current
            || self.source_factor.transition_epoch == u64::MAX
            || deltas.is_empty()
            || !deltas.keys().all(|relation| {
                self.source_plans[0]
                    .query
                    .scan_relations()
                    .contains(relation)
            })
        {
            return Err(invalid());
        }
        let context = self.source_factor.semantic_context.context();
        let mut next_bags = self.source_bags.clone();
        for (relation, delta) in deltas {
            let ty = RelExpr::Scan(*relation).typecheck(context, registry)?;
            if ty != delta.result_type {
                return Err(invalid());
            }
            let equivalences = relation_column_equivalences(&ty);
            let bags = next_bags.get_mut(relation).ok_or_else(invalid)?;
            for row in &delta.removed {
                let key = canonical_row_key(row, equivalences, context, registry)?;
                let count = bags.get_mut(&key).ok_or_else(invalid)?;
                *count = count.checked_sub(1).ok_or_else(invalid)?;
                if *count == 0 {
                    bags.remove(&key);
                }
            }
            for row in &delta.inserted {
                let key = canonical_row_key(row, equivalences, context, registry)?;
                let count = bags.entry(key).or_insert(0);
                *count = count.checked_add(1).ok_or_else(invalid)?;
            }
        }
        if next_bags
            != Self::read_bags702(
                &self.source_plans[0].query,
                target_source,
                context,
                registry,
            )?
        {
            return Err(invalid());
        }
        let (candidate_factor, factor_effects) = self
            .source_factor
            .candidate_from_relation_deltas_for_revision(
                target_revision,
                deltas,
                context,
                registry,
            )?;
        let mut candidate_plans = Vec::with_capacity(self.source_plans.len());
        for (root, plan) in self.source_plans.iter().enumerate() {
            let (candidate, effect) = plan.candidate_from_relation_deltas_for_revision(
                target_revision,
                deltas,
                context,
                registry,
            )?;
            if factor_effects.get(root) != Some(&effect) {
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
            independently_built.bind_revision(target_revision)?;
            let source_output = independently_built.output_value(context, registry)?;
            if candidate.output_value(context, registry)? != source_output
                || candidate_factor.root_output_value(root, context, registry)? != source_output
            {
                return Err(invalid());
            }
            candidate_plans.push(candidate);
        }
        if !candidate_factor.certifies_factorized_source_topology698(registry) {
            return Err(invalid());
        }
        let next_chain = Self::step_chain704(
            self.transition_chain703,
            current,
            target_revision,
            candidate_factor.transition_epoch,
            deltas,
            &next_bags,
            context,
            registry,
        )?;
        Ok(Self {
            source_plans: candidate_plans.into_boxed_slice(),
            source_factor: Arc::new(candidate_factor),
            source_bags: next_bags,
            initial_revision703: self.initial_revision703,
            transition_chain703: next_chain,
        })
    }

    fn step_chain704(
        chain: [u8; 32],
        source_revision: kernel_types::RevisionId,
        target_revision: kernel_types::RevisionId,
        epoch: u64,
        deltas: &BTreeMap<kernel_types::SemanticId, RelationDelta>,
        next_bags: &BTreeMap<kernel_types::SemanticId, BTreeMap<CanonicalRowKey, u64>>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<[u8; 32], RelQueryError> {
        let mut digest = Sha256::new();
        digest.update(b"CFMD-PFC2-source-transition-v1");
        digest.update(chain);
        digest.update(source_revision.raw().to_le_bytes());
        digest.update(target_revision.raw().to_le_bytes());
        digest.update(epoch.to_le_bytes());
        digest.update((deltas.len() as u64).to_le_bytes());
        for (relation, delta) in deltas {
            digest.update(relation.raw().to_le_bytes());
            let ty = RelExpr::Scan(*relation).typecheck(context, registry)?;
            if ty != delta.result_type {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            let equivalences = relation_column_equivalences(&ty);
            for rows in [&delta.removed, &delta.inserted] {
                let mut counts = BTreeMap::<CanonicalRowKey, u64>::new();
                for row in rows {
                    let key = canonical_row_key(row, equivalences, context, registry)?;
                    let entry = counts.entry(key).or_insert(0);
                    *entry = entry
                        .checked_add(1)
                        .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                }
                Self::update_bag_digest703(&mut digest, &BTreeMap::from([(*relation, counts)]));
            }
        }
        Self::update_bag_digest703(&mut digest, next_bags);
        Ok(digest.finalize().into())
    }

    fn bags_from_images704(
        images: &[SourceGammaSupportImage662],
    ) -> Result<BTreeMap<kernel_types::SemanticId, BTreeMap<CanonicalRowKey, u64>>, RelQueryError>
    {
        let invalid = || RelQueryError::InconsistentIncrementalDelta;
        if images.len() != 2 || images[0].relation >= images[1].relation {
            return Err(invalid());
        }
        let mut bags = BTreeMap::new();
        for image in images {
            let classes = match &image.support {
                SourceGammaSupportKind662::Current { classes, .. } => classes
                    .iter()
                    .map(|(key, handles)| (key.clone(), handles.len() as u64))
                    .collect::<Vec<_>>(),
                SourceGammaSupportKind662::Historical { classes } => classes.clone(),
            };
            let mut rows = BTreeMap::new();
            for (encoded, count) in classes {
                if count == 0 {
                    return Err(invalid());
                }
                let tuple = kernel_semantics::decode_canonical_eq_key_tuple(&encoded)
                    .map_err(|_| invalid())?;
                if kernel_semantics::encode_canonical_eq_key_tuple(&tuple) != encoded
                    || rows.insert(tuple.into(), count).is_some()
                {
                    return Err(invalid());
                }
            }
            bags.insert(image.relation, rows);
        }
        Ok(bags)
    }

    /// Independently replays authenticated B1 relation deltas and exact intermediate
    /// source supports. This validates the issued PFC2 chain, not yet a general
    /// reconstruction of every retained Plan/Forest operator state.
    pub fn replay_source_chain704(
        initial_revision: kernel_types::RevisionId,
        initial_images: &[SourceGammaSupportImage662],
        transitions: &[(
            kernel_types::RevisionId,
            BTreeMap<kernel_types::SemanticId, RelationDelta>,
            Vec<SourceGammaSupportImage662>,
        )],
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<([u8; 32], u64), RelQueryError> {
        let invalid = || RelQueryError::InconsistentIncrementalDelta;
        let binding = context.revision();
        for image in initial_images {
            if image.revision > initial_revision
                || image.schema_revision != binding.schema
                || image.environment_revision != binding.environment
            {
                return Err(invalid());
            }
        }
        let mut bags = Self::bags_from_images704(initial_images)?;
        for relation in bags.keys() {
            let ty = RelExpr::Scan(*relation).typecheck(context, registry)?;
            if !matches!(ty.semantics, kernel_schema::RelationSemantics::Bag { .. }) {
                return Err(invalid());
            }
        }
        let mut chain = Self::initial_chain703(initial_revision, &bags);
        let mut revision = initial_revision;
        let mut epoch = 1_u64;
        for (target, deltas, images) in transitions {
            if *target <= revision
                || deltas.is_empty()
                || !deltas.keys().all(|relation| bags.contains_key(relation))
            {
                return Err(invalid());
            }
            for (relation, delta) in deltas {
                let ty = RelExpr::Scan(*relation).typecheck(context, registry)?;
                if ty != delta.result_type {
                    return Err(invalid());
                }
                let equivalences = relation_column_equivalences(&ty);
                let rows = bags.get_mut(relation).ok_or_else(invalid)?;
                for row in &delta.removed {
                    let key = canonical_row_key(row, equivalences, context, registry)?;
                    let count = rows.get_mut(&key).ok_or_else(invalid)?;
                    *count = count.checked_sub(1).ok_or_else(invalid)?;
                    if *count == 0 {
                        rows.remove(&key);
                    }
                }
                for row in &delta.inserted {
                    let key = canonical_row_key(row, equivalences, context, registry)?;
                    let count = rows.entry(key).or_insert(0);
                    *count = count.checked_add(1).ok_or_else(invalid)?;
                }
            }
            if images.iter().any(|image| {
                image.revision > *target
                    || image.schema_revision != binding.schema
                    || image.environment_revision != binding.environment
            }) || Self::bags_from_images704(images)? != bags
            {
                return Err(invalid());
            }
            epoch = epoch.checked_add(1).ok_or_else(invalid)?;
            chain = Self::step_chain704(
                chain, revision, *target, epoch, deltas, &bags, context, registry,
            )?;
            revision = *target;
        }
        Ok((chain, epoch))
    }

    #[must_use]
    pub fn transition_epoch702(&self) -> u64 {
        self.source_factor.transition_epoch
    }

    /// Strict comparison against *all* issued roots and their one shared owner.
    /// A recovered capsule with equal rows but altered epoch or dispatch fails.
    #[must_use]
    pub fn certifies_recovered_root702(
        &self,
        recovered: &RelCausalCapsule,
        root: usize,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> bool {
        if root >= self.source_plans.len() {
            return false;
        }
        let RelCausalCapsulePayload::Forest {
            forest,
            root: recovered_root,
        } = &recovered.payload
        else {
            return false;
        };
        *recovered_root == root
            && forest.as_ref() == self.source_factor.as_ref()
            && forest.certifies_factorized_source_topology698(registry)
            && self.source_plans[root].transition_epoch == forest.transition_epoch
            && self.source_plans[root].revision == forest.root_revisions[root]
            && self.source_plans[root].query == forest.root_expressions[root]
    }
}
