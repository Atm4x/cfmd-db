use super::*;
use crate::CanonicalRowKey;
use kernel_schema::{RelationSemantics, ScalarType, Schema, TypeExpr};
use kernel_semantics::{CanonicalEqKey, EquivalenceModule, SchemaBinding, SemanticRegistry};
use kernel_types::{RevisionId, SemanticId};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct MixedShape1159 {
    pub relations: [SemanticId; 3],
    eq: SemanticId,
    value_eq: SemanticId,
    pub(super) group_column: usize,
    pub(super) sum: bool,
}

pub(super) type Bags1159 = BTreeMap<SemanticId, BTreeMap<CanonicalRowKey, u64>>;

impl MixedShape1159 {
    pub(super) fn parse(query: &RelExpr, schema: &Schema) -> Option<Self> {
        let RelExpr::Group {
            input,
            group_columns,
            group_equivalences,
            aggregate,
        } = query
        else {
            return None;
        };
        let RelExpr::JoinEq {
            left,
            right,
            left_column: 4,
            right_column: 0,
            equivalence,
        } = input.as_ref()
        else {
            return None;
        };
        let RelExpr::JoinEq {
            left: a,
            right: b,
            left_column: 1,
            right_column: 0,
            equivalence: inner_eq,
        } = left.as_ref()
        else {
            return None;
        };
        let (RelExpr::Scan(a), RelExpr::Scan(b), RelExpr::Scan(c)) =
            (a.as_ref(), b.as_ref(), right.as_ref())
        else {
            return None;
        };
        let eq = *equivalence;
        if *inner_eq != eq || a == b || a == c || b == c || group_equivalences.as_slice() != [eq] {
            return None;
        }
        let [group_column @ (1 | 4)] = group_columns.as_slice() else {
            return None;
        };
        let relations = [*a, *b, *c];
        let first = schema.relation(*a)?;
        let RelationSemantics::Bag {
            column_equivalences,
        } = &first.semantics
        else {
            return None;
        };
        let [e0, e1, value_eq] = column_equivalences.as_slice() else {
            return None;
        };
        if *e0 != eq
            || *e1 != eq
            || first.columns.as_slice()
                != [
                    TypeExpr::Scalar(ScalarType::I64),
                    TypeExpr::Scalar(ScalarType::I64),
                    TypeExpr::Scalar(ScalarType::F64),
                ]
        {
            return None;
        }
        for relation in [*b, *c] {
            let def = schema.relation(relation)?;
            if def.columns.as_slice()
                != [
                    TypeExpr::Scalar(ScalarType::I64),
                    TypeExpr::Scalar(ScalarType::I64),
                ]
                || !matches!(&def.semantics, RelationSemantics::Bag { column_equivalences } if column_equivalences.as_slice() == [eq,eq])
            {
                return None;
            }
        }
        let sum = match aggregate {
            crate::AggregateSpec::Count { result_equivalence } if *result_equivalence == eq => {
                false
            }
            crate::AggregateSpec::ExactF64Sum {
                value_column: 2,
                result_equivalence,
            } if result_equivalence == value_eq => true,
            _ => return None,
        };
        Some(Self {
            relations,
            eq,
            value_eq: *value_eq,
            group_column: *group_column,
            sum,
        })
    }

    pub(super) fn pair(roots: &[RelExpr], schema: &Schema) -> Option<Self> {
        if !SourceCountExactSumFactorWitness705::admits_mixed_count_sum_roots707(roots) {
            return None;
        }
        let count = Self::parse(&roots[0], schema)?;
        let sum = Self::parse(&roots[1], schema)?;
        (sum == Self { sum: true, ..count } && !count.sum).then_some(count)
    }

    pub(super) fn certify_equivalence(
        self,
        context: &kernel_schema::SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<(), RelQueryError> {
        if registry
            .resolve_primitive_equivalence(context, self.eq)?
            .map(|m| m.contract())
            != Some(EquivalenceModule::I64Exact)
            || registry
                .resolve_primitive_equivalence(context, self.value_eq)?
                .map(|m| m.contract())
                != Some(EquivalenceModule::F64Bitwise)
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        Ok(())
    }

    pub(super) fn read_bags(
        self,
        source: &dyn RelationReadSource,
        context: &kernel_schema::SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<Bags1159, RelQueryError> {
        let mut bags = BTreeMap::new();
        for relation in self.relations {
            let ty = RelExpr::Scan(relation).typecheck(context, registry)?;
            let mut classes = BTreeMap::<CanonicalRowKey, u64>::new();
            let mut count = 0usize;
            let expected = source.row_count(relation)?;
            source.visit_rows(relation, &mut |row| {
                count = count
                    .checked_add(1)
                    .ok_or(RelQueryError::TransitionEpochExhausted)?;
                let key = crate::canonical_row_key(
                    &row.to_vec(),
                    relation_column_equivalences(&ty),
                    context,
                    registry,
                )?;
                let mass = classes.entry(key).or_default();
                *mass = mass
                    .checked_add(1)
                    .ok_or(RelQueryError::TransitionEpochExhausted)?;
                Ok(())
            })?;
            if count != expected {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            bags.insert(relation, classes);
        }
        Ok(bags)
    }

    pub(super) fn independent_outputs(
        self,
        bags: &Bags1159,
    ) -> Result<[Vec<Row>; 2], RelQueryError> {
        use CanonicalEqKey::{F64Bits, I64};
        let invalid = || RelQueryError::InconsistentIncrementalDelta;
        let [a, b, c] = self.relations;
        let mut tails = BTreeMap::<i64, u64>::new();
        for (key, &mass) in bags.get(&c).ok_or_else(invalid)? {
            let [I64(j), I64(_)] = key.as_slice() else {
                return Err(invalid());
            };
            let n = tails.entry(*j).or_default();
            *n = n.checked_add(mass).ok_or_else(invalid)?;
        }
        let mut weights = BTreeMap::<i64, u64>::new();
        for (key, &mass) in bags.get(&b).ok_or_else(invalid)? {
            let [I64(k), I64(j)] = key.as_slice() else {
                return Err(invalid());
            };
            let contribution = mass
                .checked_mul(tails.get(j).copied().unwrap_or(0))
                .ok_or_else(invalid)?;
            let n = weights.entry(*k).or_default();
            *n = n.checked_add(contribution).ok_or_else(invalid)?;
        }
        let mut heads = BTreeMap::<i64, (u64, kernel_aggregate::ExactF64Sum)>::new();
        for (key, &mass) in bags.get(&a).ok_or_else(invalid)? {
            let [I64(_), I64(k), F64Bits(bits)] = key.as_slice() else {
                return Err(invalid());
            };
            if weights.get(k).copied().unwrap_or(0) == 0 {
                continue;
            }
            let (count, sum) = heads.entry(*k).or_default();
            *count = count.checked_add(mass).ok_or_else(invalid)?;
            sum.add_many(f64::from_bits(*bits), mass)
                .map_err(|_| invalid())?;
        }
        let mut groups = BTreeMap::<i64, (u64, kernel_aggregate::ExactF64Sum)>::new();
        for (key, &mass) in bags.get(&b).ok_or_else(invalid)? {
            let [I64(k), I64(j)] = key.as_slice() else {
                return Err(invalid());
            };
            let weight = mass
                .checked_mul(tails.get(j).copied().unwrap_or(0))
                .ok_or_else(invalid)?;
            let Some((head_count, head_sum)) = heads.get(k) else {
                continue;
            };
            if weight == 0 {
                continue;
            }
            let n = head_count.checked_mul(weight).ok_or_else(invalid)?;
            let (count, sum) = groups
                .entry(if self.group_column == 1 { *k } else { *j })
                .or_default();
            *count = count.checked_add(n).ok_or_else(invalid)?;
            let mut contribution = head_sum.clone();
            contribution.multiply_exact(&kernel_exact::ExactNatural::from_u64(weight));
            sum.merge(&contribution);
        }
        let expected_count = groups
            .iter()
            .map(|(&key, (count, _))| {
                Ok(vec![
                    Value::I64(key),
                    Value::I64(i64::try_from(*count).map_err(|_| invalid())?),
                ])
            })
            .collect::<Result<Vec<Row>, RelQueryError>>()?;
        let expected_sum = groups
            .iter()
            .map(|(&key, (_, sum))| vec![Value::I64(key), Value::F64Bits(sum.finish().to_bits())])
            .collect::<Vec<Row>>();
        Ok([expected_count, expected_sum])
    }

    pub(super) fn certify_outputs(
        self,
        bags: &Bags1159,
        forest: &RelObservationForest,
        registry: &SemanticRegistry,
    ) -> Result<(), RelQueryError> {
        let invalid = || RelQueryError::InconsistentIncrementalDelta;
        for (root, expected) in self.independent_outputs(bags)?.into_iter().enumerate() {
            let mut actual = forest
                .root_output_value(root, forest.semantic_context.context(), registry)?
                .into_rows();
            actual.sort_unstable_by_key(|row| match row.first() {
                Some(Value::I64(key)) => *key,
                _ => i64::MIN,
            });
            if actual != expected {
                return Err(invalid());
            }
        }
        Ok(())
    }
}

impl RelExpr {
    pub fn is_native_mixed_shape1159(&self, schema: &Schema) -> bool {
        MixedShape1159::parse(self, schema).is_some()
    }
}

impl RelObservationForest {
    pub fn admits_source_native_mixed1159(roots: &[RelExpr], schema: &Schema) -> bool {
        MixedShape1159::pair(roots, schema).is_some()
    }

    pub fn build_source_native_mixed1159(
        roots: &[RelExpr],
        source: &dyn RelationReadSource,
        binding: &SchemaBinding,
        registry: &SemanticRegistry,
        revision: RevisionId,
    ) -> Result<Self, RelQueryError> {
        let invalid = || RelQueryError::InconsistentIncrementalDelta;
        let context = binding.context();
        let shape = MixedShape1159::pair(roots, &context.schema).ok_or_else(invalid)?;
        shape.certify_equivalence(context, registry)?;
        let _phase = cfmd_allocator::AllocationPhase::start("cont1159_native_mixed_source");
        let (mut forest, stats) = Self::build_with_stats_inner(
            roots,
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
            || forest.cells.len() != 3
            || forest.factor_owner_routes[0].is_none()
            || forest.factor_owner_routes[0] != forest.factor_owner_routes[1]
            || !forest.certifies_factorized_source_topology698(registry)
        {
            return Err(invalid());
        }
        shape.certify_outputs(
            &shape.read_bags(source, context, registry)?,
            &forest,
            registry,
        )?;
        Ok(forest)
    }
}
