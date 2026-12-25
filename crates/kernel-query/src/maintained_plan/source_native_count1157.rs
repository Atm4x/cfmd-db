use super::*;
use kernel_schema::{RelationSemantics, ScalarType, Schema, TypeExpr};
use kernel_semantics::{EquivalenceModule, SchemaBinding, SemanticRegistry};
use kernel_types::{RevisionId, SemanticId};

#[derive(Clone, Copy)]
pub(super) struct CountShape1157 {
    pub(super) left: SemanticId,
    pub(super) right: SemanticId,
    pub(super) eq: SemanticId,
    pub(super) grouped: bool,
}

impl CountShape1157 {
    pub(super) fn parse(query: &RelExpr, schema: &Schema) -> Option<Self> {
        let RelExpr::Group {
            input,
            group_columns,
            group_equivalences,
            aggregate: crate::AggregateSpec::Count { result_equivalence },
        } = query
        else {
            return None;
        };
        let RelExpr::JoinEq {
            left,
            right,
            left_column: 0,
            right_column: 0,
            equivalence,
        } = input.as_ref()
        else {
            return None;
        };
        let (RelExpr::Scan(left), RelExpr::Scan(right)) = (left.as_ref(), right.as_ref()) else {
            return None;
        };
        let eq = *equivalence;
        if *result_equivalence != eq
            || !(group_columns.is_empty() && group_equivalences.is_empty()
                || group_columns.as_slice() == [0] && group_equivalences.as_slice() == [eq])
        {
            return None;
        }
        for relation in [*left, *right] {
            let def = schema.relation(relation)?;
            if def.columns.as_slice() != [TypeExpr::Scalar(ScalarType::I64)]
                || !matches!(&def.semantics, RelationSemantics::Bag { column_equivalences }
                    if column_equivalences.as_slice() == [eq])
            {
                return None;
            }
        }
        Some(Self {
            left: *left,
            right: *right,
            eq,
            grouped: !group_columns.is_empty(),
        })
    }

    fn scan(
        source: &dyn RelationReadSource,
        relation: SemanticId,
    ) -> Result<Vec<i64, cfmd_allocator::HistoryScratchAllocation>, RelQueryError> {
        let expected = source.row_count(relation)?;
        let mut keys = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
        keys.try_reserve_exact(expected)
            .map_err(|_| RelQueryError::TransitionEpochExhausted)?;
        source.visit_rows(relation, &mut |row| {
            let [Value::I64(key)] = row else {
                return Err(RelQueryError::TypeMismatch);
            };
            if keys.len() == expected {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            keys.push(*key);
            Ok(())
        })?;
        if keys.len() != expected {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        keys.sort_unstable();
        Ok(keys)
    }

    pub(super) fn independent_groups(
        self,
        source: &dyn RelationReadSource,
    ) -> Result<Vec<(i64, i64), cfmd_allocator::HistoryScratchAllocation>, RelQueryError> {
        let left = Self::scan(source, self.left)?;
        let right = Self::scan(source, self.right)?;
        let (mut i, mut j) = (0usize, 0usize);
        let mut output = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
        while i < left.len() && j < right.len() {
            let a = left[i];
            let b = right[j];
            if a < b {
                i += 1;
                continue;
            }
            if b < a {
                j += 1;
                continue;
            }
            let ni = i + left[i..].partition_point(|key| *key == a);
            let nj = j + right[j..].partition_point(|key| *key == b);
            let mass = i64::try_from(ni - i)
                .ok()
                .and_then(|x| i64::try_from(nj - j).ok().and_then(|y| x.checked_mul(y)))
                .ok_or(RelQueryError::TransitionEpochExhausted)?;
            output.push((a, mass));
            i = ni;
            j = nj;
        }
        Ok(output)
    }

    pub(super) fn independent_projection(
        self,
        groups: &[(i64, i64)],
    ) -> Result<Vec<Row>, RelQueryError> {
        if self.grouped {
            Ok(groups
                .iter()
                .map(|&(key, mass)| vec![Value::I64(key), Value::I64(mass)])
                .collect())
        } else {
            let total = groups.iter().try_fold(0i64, |total, &(_, mass)| {
                total
                    .checked_add(mass)
                    .ok_or(RelQueryError::TransitionEpochExhausted)
            })?;
            Ok(vec![vec![Value::I64(total)]])
        }
    }
}

impl RelExpr {
    /// Structural prerequisite only; actual issuance additionally checks the pinned primitive equivalence and factor state.
    pub fn is_native_count_shape1157(&self, schema: &Schema) -> bool {
        CountShape1157::parse(self, schema).is_some()
    }
}

impl RelObservationForest {
    /// Rebind one independently reconstructed owner to its WAL-authenticated epoch.
    pub fn shared_source_epoch1158(forest: &Arc<Self>, epoch: u64) -> Arc<Self> {
        if forest.transition_epoch == epoch {
            return Arc::clone(forest);
        }
        let mut rebound = forest.as_ref().clone();
        rebound.transition_epoch = epoch;
        Arc::new(rebound)
    }

    /// Source-only two-scan COUNT. No ordinary operator graph can be substituted if factor admission fails.
    pub fn build_source_native_count1157(
        query: &RelExpr,
        source: &dyn RelationReadSource,
        binding: &SchemaBinding,
        registry: &SemanticRegistry,
        revision: RevisionId,
    ) -> Result<Self, RelQueryError> {
        Self::build_source_native_count_roots1158(
            std::slice::from_ref(query),
            source,
            binding,
            registry,
            revision,
        )
    }

    /// One factor owner for the ordered COUNT projections. No dense fallback.
    pub fn build_source_native_count_roots1158(
        queries: &[RelExpr],
        source: &dyn RelationReadSource,
        binding: &SchemaBinding,
        registry: &SemanticRegistry,
        revision: RevisionId,
    ) -> Result<Self, RelQueryError> {
        let context = binding.context();
        let invalid = || RelQueryError::InconsistentIncrementalDelta;
        if queries.is_empty()
            || queries.len() > 2
            || (queries.len() == 2
                && !SourceMultiRootFactorCountWitness702::admits_count_roots703(queries))
        {
            return Err(invalid());
        }
        let shapes = queries
            .iter()
            .map(|query| CountShape1157::parse(query, &context.schema).ok_or_else(invalid))
            .collect::<Result<Vec<_>, _>>()?;
        let shape = shapes[0];
        if registry
            .resolve_primitive_equivalence(context, shape.eq)?
            .map(|module| module.contract())
            != Some(EquivalenceModule::I64Exact)
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let _phase = cfmd_allocator::AllocationPhase::start("cont1157_native_count_source");
        let (mut forest, stats) = Self::build_with_stats_inner(
            queries,
            source,
            context,
            registry,
            None,
            Some(binding),
            true,
        )?;
        forest.bind_revision(revision)?;
        if stats.factor_workload_selected_owners != 1
            || forest.factor_nodes.len() != 1
            || forest.cells.len() != queries.len() + 1
            || forest.factor_owner_routes[0].is_none()
            || forest
                .factor_owner_routes
                .iter()
                .any(|route| *route != forest.factor_owner_routes[0])
            || !forest.certifies_factorized_source_topology698(registry)
        {
            #[cfg(test)]
            eprintln!(
                "native count topology: owners={} cells={} routes={:?}",
                stats.factor_workload_selected_owners,
                forest.cells.len(),
                forest.factor_owner_routes
            );
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let groups = shape.independent_groups(source)?;
        for (root, shape) in shapes.into_iter().enumerate() {
            let expected = shape.independent_projection(&groups)?;
            let mut actual = forest
                .root_output_value(root, context, registry)?
                .into_rows();
            actual.sort_unstable_by_key(|row| match row.first() {
                Some(Value::I64(key)) => *key,
                _ => i64::MIN,
            });
            if actual != expected {
                return Err(invalid());
            }
        }
        Ok(forest)
    }
}

impl RelCausalCapsule {
    /// Independently reconstruct all retained factor tables and dispatch from the admitted reader, then compare exact state.
    pub fn certifies_source_native_count1157(
        &self,
        source: &dyn RelationReadSource,
        binding: &SchemaBinding,
        registry: &SemanticRegistry,
        revision: RevisionId,
    ) -> bool {
        if self.revision() != revision
            || self.source_transition_epoch692() != 1
            || self.is_plan_origin700()
        {
            return false;
        }
        RelObservationForest::build_source_native_count1157(
            self.query(),
            source,
            binding,
            registry,
            revision,
        )
        .and_then(|forest| Self::capture_forest_root(Arc::new(forest), 0))
        .is_ok_and(|expected| self.certifies_exact_shared_continuation691(&expected, registry))
    }
}
