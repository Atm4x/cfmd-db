use super::source_native_count1157::CountShape1157;
use super::source_native_mixed1159::{Bags1159, MixedShape1159};
use super::*;
use kernel_schema::Schema;
use kernel_semantics::{EquivalenceModule, SchemaBinding, SemanticRegistry};
use kernel_types::{RevisionId, SemanticId};

#[derive(Clone, Copy)]
enum NativeRoot1160 {
    Count(CountShape1157),
    Mixed(MixedShape1159),
}

impl NativeRoot1160 {
    fn parse(query: &RelExpr, schema: &Schema) -> Option<Self> {
        CountShape1157::parse(query, schema)
            .map(Self::Count)
            .or_else(|| MixedShape1159::parse(query, schema).map(Self::Mixed))
    }
}

impl RelObservationForest {
    /// Ordered cohort of independently certified factorized projections. The
    /// grammar currently consists of the native exact PFC1/2 and PFC3 roots;
    /// root order, repetition, owner count and combinations are not fixed.
    pub fn admits_source_native_cohort1160(roots: &[RelExpr], schema: &Schema) -> bool {
        !roots.is_empty()
            && roots
                .iter()
                .all(|root| NativeRoot1160::parse(root, schema).is_some())
    }

    pub fn build_source_native_cohort1160(
        roots: &[RelExpr],
        source: &dyn RelationReadSource,
        binding: &SchemaBinding,
        registry: &SemanticRegistry,
        revision: RevisionId,
    ) -> Result<Self, RelQueryError> {
        let invalid = || RelQueryError::InconsistentIncrementalDelta;
        let context = binding.context();
        if roots.is_empty() {
            return Err(invalid());
        }
        let shapes = roots
            .iter()
            .map(|root| NativeRoot1160::parse(root, &context.schema).ok_or_else(invalid))
            .collect::<Result<Vec<_>, _>>()?;
        let _phase = cfmd_allocator::AllocationPhase::start("cont1160_native_cohort_source");
        let (mut forest, _) = Self::build_with_stats_inner(
            roots,
            source,
            context,
            registry,
            None,
            Some(binding),
            true,
        )?;
        forest.bind_revision(revision)?;
        if forest.factor_owner_routes.iter().any(Option::is_none)
            || !forest.certifies_factorized_source_topology698(registry)
        {
            return Err(invalid());
        }
        let mut counts = BTreeMap::<
            (SemanticId, SemanticId, SemanticId),
            Vec<(i64, i64), cfmd_allocator::HistoryScratchAllocation>,
        >::new();
        let mut bags = BTreeMap::<[SemanticId; 3], Bags1159>::new();
        let mut mixed_outputs = BTreeMap::<MixedShape1159, [Vec<Row>; 2]>::new();
        for (root, shape) in shapes.into_iter().enumerate() {
            let expected = match shape {
                NativeRoot1160::Count(shape) => {
                    if registry
                        .resolve_primitive_equivalence(context, shape.eq)?
                        .map(|module| module.contract())
                        != Some(EquivalenceModule::I64Exact)
                    {
                        return Err(invalid());
                    }
                    let groups = match counts.entry((shape.left, shape.right, shape.eq)) {
                        std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
                        std::collections::btree_map::Entry::Vacant(entry) => {
                            entry.insert(shape.independent_groups(source)?)
                        }
                    };
                    shape.independent_projection(groups)?
                }
                NativeRoot1160::Mixed(shape) => {
                    shape.certify_equivalence(context, registry)?;
                    let support = match bags.entry(shape.relations) {
                        std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
                        std::collections::btree_map::Entry::Vacant(entry) => {
                            entry.insert(shape.read_bags(source, context, registry)?)
                        }
                    };
                    let mut key = shape;
                    key.sum = false;
                    let outputs = match mixed_outputs.entry(key) {
                        std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
                        std::collections::btree_map::Entry::Vacant(entry) => {
                            entry.insert(shape.independent_outputs(support)?)
                        }
                    };
                    outputs[usize::from(shape.sum)].clone()
                }
            };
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
