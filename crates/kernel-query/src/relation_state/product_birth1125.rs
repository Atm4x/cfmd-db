use super::{CanonicalRowKey, OccurrenceHandle, RelQueryError, RelationBaseWitness, Value};
use cfmd_allocator::NativeAllocation;
use std::{ops::Range, sync::Arc};

fn invalid() -> RelQueryError {
    RelQueryError::InconsistentIncrementalDelta
}

/// An alias-local interval of a pinned B1 class, in its actual logical order.
/// Birth handles are supplied by the exact source derivative, not inferred from values.
#[derive(Debug, Clone)]
pub struct B1ProductAxis1125 {
    source: RelationBaseWitness,
    class: CanonicalRowKey,
    first: usize,
    len: usize,
    births: Arc<Vec<usize, NativeAllocation>>,
}

impl B1ProductAxis1125 {
    pub fn bind(
        source: &RelationBaseWitness,
        row: &[Value],
        ranks: Range<usize>,
        births: &[OccurrenceHandle],
    ) -> Result<Self, RelQueryError> {
        let class = source.canonical_key(row)?;
        if ranks.start > ranks.end || ranks.end > source.live_gamma_class_mass1122(row)? {
            return Err(invalid());
        }
        let mut local = Vec::with_capacity_in(births.len(), NativeAllocation);
        for &handle in births {
            let rank = source
                .class_rank_of_handle1125(&class, handle)
                .ok_or_else(invalid)?;
            if !ranks.contains(&rank) {
                return Err(invalid());
            }
            local.push(rank - ranks.start);
        }
        local.sort_unstable();
        if local.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(invalid());
        }
        Ok(Self {
            source: source.clone(),
            class,
            first: ranks.start,
            len: ranks.len(),
            births: Arc::new(local),
        })
    }

    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn source(&self) -> &RelationBaseWitness {
        &self.source
    }
    pub fn select(&self, rank: usize) -> Option<OccurrenceHandle> {
        if rank >= self.len {
            return None;
        }
        self.source
            .class_handle_at_rank1125(&self.class, self.first + rank)
    }
    pub fn rank(&self, handle: OccurrenceHandle) -> Option<usize> {
        let rank = self
            .source
            .class_rank_of_handle1125(&self.class, handle)?
            .checked_sub(self.first)?;
        (rank < self.len).then_some(rank)
    }
    fn is_birth(&self, rank: usize) -> bool {
        self.births.binary_search(&rank).is_ok()
    }
    fn survivors_before(&self, rank: usize) -> usize {
        rank - self.births.partition_point(|born| *born < rank)
    }
}

/// Ordered Cartesian coordinates for one compatible class product. When restricted
/// to births, excludes the all-survivor subproduct without enumerating any tuples.
#[derive(Debug)]
pub struct B1ProductBirth1125 {
    axes: Vec<B1ProductAxis1125, NativeAllocation>,
    suffix: Vec<(u64, u64), NativeAllocation>,
    only_births: bool,
    mass: u64,
}

impl B1ProductBirth1125 {
    pub fn bind(
        axes: impl IntoIterator<Item = B1ProductAxis1125>,
        only_births: bool,
    ) -> Result<Arc<Self>, RelQueryError> {
        let mut stored = Vec::new_in(NativeAllocation);
        stored.extend(axes);
        if stored.is_empty() {
            return Err(invalid());
        }
        let mut suffix = Vec::with_capacity_in(stored.len() + 1, NativeAllocation);
        suffix.resize(stored.len() + 1, (0u64, 0u64));
        if stored.iter().any(B1ProductAxis1125::is_empty) {
            return Ok(Arc::new(Self {
                axes: stored,
                suffix,
                only_births,
                mass: 0,
            }));
        }
        suffix[stored.len()] = (1, 1);
        for i in (0..stored.len()).rev() {
            let axis = &stored[i];
            let n = u64::try_from(axis.len()).map_err(|_| invalid())?;
            let survivor =
                u64::try_from(axis.survivors_before(axis.len())).map_err(|_| invalid())?;
            suffix[i] = (
                n.checked_mul(suffix[i + 1].0).ok_or_else(invalid)?,
                survivor.checked_mul(suffix[i + 1].1).ok_or_else(invalid)?,
            );
        }
        let mass = if only_births {
            suffix[0].0 - suffix[0].1
        } else {
            suffix[0].0
        };
        Ok(Arc::new(Self {
            axes: stored,
            suffix,
            only_births,
            mass,
        }))
    }

    pub fn mass(&self) -> u64 {
        self.mass
    }
    pub fn arity(&self) -> usize {
        self.axes.len()
    }
    fn prefix(&self, i: usize, rank: usize, already_born: bool) -> u64 {
        let total = (rank as u64) * self.suffix[i + 1].0;
        if already_born || !self.only_births {
            total
        } else {
            total - (self.axes[i].survivors_before(rank) as u64) * self.suffix[i + 1].1
        }
    }

    pub fn visit_at(
        &self,
        mut ordinal: u64,
        mut visit: impl FnMut(usize, OccurrenceHandle),
    ) -> Result<(), RelQueryError> {
        if ordinal >= self.mass {
            return Err(invalid());
        }
        let mut born = !self.only_births;
        for (i, axis) in self.axes.iter().enumerate() {
            let rank = if born {
                usize::try_from(ordinal / self.suffix[i + 1].0).map_err(|_| invalid())?
            } else {
                let (mut lo, mut hi) = (0, axis.len());
                while lo < hi {
                    let mid = lo + (hi - lo) / 2;
                    if self.prefix(i, mid + 1, born) <= ordinal {
                        lo = mid + 1;
                    } else {
                        hi = mid;
                    }
                }
                lo
            };
            let handle = axis.select(rank).ok_or_else(invalid)?;
            ordinal -= self.prefix(i, rank, born);
            born |= axis.is_birth(rank);
            visit(i, handle);
        }
        if ordinal != 0 || !born {
            return Err(invalid());
        }
        Ok(())
    }

    pub fn rank_of(&self, handles: &[OccurrenceHandle]) -> Option<u64> {
        if self.mass == 0 || handles.len() != self.axes.len() {
            return None;
        }
        let mut ordinal = 0u64;
        let mut born = !self.only_births;
        for (i, (axis, handle)) in self.axes.iter().zip(handles).enumerate() {
            let rank = axis.rank(*handle)?;
            ordinal = ordinal.checked_add(self.prefix(i, rank, born))?;
            born |= axis.is_birth(rank);
        }
        (born && ordinal < self.mass).then_some(ordinal)
    }

    pub fn range(self: &Arc<Self>, ranks: Range<u64>) -> Result<B1ProductRange1125, RelQueryError> {
        if ranks.start > ranks.end || ranks.end > self.mass {
            return Err(invalid());
        }
        Ok(B1ProductRange1125 {
            birth: self.clone(),
            first: ranks.start,
            end: ranks.end,
        })
    }
}

#[derive(Debug, Clone)]
pub struct B1ProductRange1125 {
    birth: Arc<B1ProductBirth1125>,
    first: u64,
    end: u64,
}
impl B1ProductRange1125 {
    pub fn mass(&self) -> u64 {
        self.end - self.first
    }
    pub fn retire_prefix(&mut self, mass: u64) -> Result<(), RelQueryError> {
        if mass > self.mass() {
            return Err(invalid());
        }
        self.first += mass;
        Ok(())
    }
    pub fn visit_at(
        &self,
        ordinal: u64,
        visit: impl FnMut(usize, OccurrenceHandle),
    ) -> Result<(), RelQueryError> {
        if ordinal >= self.mass() {
            return Err(invalid());
        }
        self.birth.visit_at(self.first + ordinal, visit)
    }
    pub fn rank_of(&self, handles: &[OccurrenceHandle]) -> Option<u64> {
        let rank = self.birth.rank_of(handles)?;
        (self.first..self.end)
            .contains(&rank)
            .then(|| rank - self.first)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RelExpr;
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
        TypeExpr,
    };
    use kernel_semantics::{EquivalenceModule, SemanticRegistry};
    use kernel_types::{RevisionId, SchemaRevisionId, SemanticEnvId, SemanticId, StableRowHandle};

    fn fixture(n: usize, classes: usize) -> RelationBaseWitness {
        let eq = SemanticId::new(1125_010);
        let relation = SemanticId::new(1125_011);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1125));
        environment.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(1125));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let rows = (0..n)
            .map(|i| vec![Value::I64((i % classes) as i64)])
            .collect::<Vec<_>>();
        let ty = RelExpr::Scan(relation)
            .typecheck(&context, &registry)
            .unwrap();
        RelationBaseWitness::build(RevisionId::new(0), relation, &rows, ty, &context, &registry)
            .unwrap()
    }
    fn h(slot: usize) -> StableRowHandle {
        StableRowHandle {
            slot,
            generation: 0,
        }
    }
    fn select(product: &B1ProductBirth1125, rank: u64) -> Vec<StableRowHandle> {
        let mut out = Vec::new();
        product
            .visit_at(rank, |i, h| {
                assert_eq!(i, out.len());
                out.push(h)
            })
            .unwrap();
        out
    }
    #[test]
    fn cont1125_product_finite_oracle_all_birth_masks_nonmonotone_aliases() {
        let original = fixture(6, 2);
        let order = [h(4), h(3), h(0), h(5), h(2), h(1)];
        let source = original.admit_recovered_order1106(&order).unwrap();
        let class = [h(4), h(0), h(2)];
        let row = [Value::I64(0)];
        for (i, &handle) in class.iter().enumerate() {
            assert_eq!(
                source.live_gamma_class_handle_at_rank1125(&row, i).unwrap(),
                Some(handle)
            );
            assert_eq!(
                source
                    .live_gamma_class_rank_of_handle1125(&row, handle)
                    .unwrap(),
                Some(i)
            );
        }
        assert_eq!(
            source
                .live_gamma_class_rank_of_handle1125(&row, h(1))
                .unwrap(),
            None
        );
        assert_eq!(
            source
                .live_gamma_class_rank_of_handle1125(
                    &row,
                    StableRowHandle {
                        slot: 4,
                        generation: 1
                    }
                )
                .unwrap(),
            None
        );
        for a in 0..8u32 {
            for b in 0..8u32 {
                for c in 0..8u32 {
                    let masks = [a, b, c];
                    let axes = masks
                        .iter()
                        .map(|&mask| {
                            let births = class
                                .iter()
                                .enumerate()
                                .filter_map(|(i, &h)| ((mask >> i) & 1 != 0).then_some(h))
                                .collect::<Vec<_>>();
                            B1ProductAxis1125::bind(&source, &row, 0..3, &births).unwrap()
                        })
                        .collect::<Vec<_>>();
                    let product = B1ProductBirth1125::bind(axes, true).unwrap();
                    let mut oracle = Vec::new();
                    for i in 0..3 {
                        for j in 0..3 {
                            for k in 0..3 {
                                let tuple = [class[i], class[j], class[k]];
                                if ((a >> i) | (b >> j) | (c >> k)) & 1 != 0 {
                                    oracle.push(tuple);
                                } else {
                                    assert_eq!(product.rank_of(&tuple), None);
                                }
                            }
                        }
                    }
                    assert_eq!(product.mass(), oracle.len() as u64);
                    for (i, tuple) in oracle.iter().enumerate() {
                        assert_eq!(select(&product, i as u64), tuple);
                        assert_eq!(product.rank_of(tuple), Some(i as u64));
                    }
                    assert!(
                        product
                            .visit_at(product.mass(), |_, _| panic!("out of bounds callback"))
                            .is_err()
                    );
                }
            }
        }
        let slice = B1ProductAxis1125::bind(&source, &row, 1..3, &[h(2)]).unwrap();
        assert_eq!(slice.select(0), Some(h(0)));
        assert_eq!(slice.rank(h(4)), None);
        assert!(B1ProductAxis1125::bind(&source, &row, 1..3, &[h(4)]).is_err());
        assert!(B1ProductAxis1125::bind(&source, &row, 0..3, &[h(2), h(2)]).is_err());
        assert!(B1ProductAxis1125::bind(&source, &row, 0..4, &[]).is_err());
    }
    #[test]
    fn cont1125_product_large_exact_births_range_overflow() {
        let source = fixture(4096, 1);
        let row = [Value::I64(0)];
        let axis = B1ProductAxis1125::bind(&source, &row, 0..4096, &[h(2048)]).unwrap();
        let product =
            B1ProductBirth1125::bind([axis.clone(), axis.clone(), axis.clone()], false).unwrap();
        assert_eq!(product.mass(), 4096u64.pow(3));
        assert_eq!(select(&product, 0), [h(0); 3]);
        assert_eq!(select(&product, product.mass() - 1), [h(4095); 3]);
        let births =
            B1ProductBirth1125::bind([axis.clone(), axis.clone(), axis.clone()], true).unwrap();
        assert_eq!(births.mass(), 4096u64.pow(3) - 4095u64.pow(3));
        for rank in [0, 1, 4095, births.mass() / 2, births.mass() - 1] {
            let tuple = select(&births, rank);
            assert!(tuple.contains(&h(2048)));
            assert_eq!(births.rank_of(&tuple), Some(rank));
        }
        let mut range = births.range(10..births.mass()).unwrap();
        range.retire_prefix(4096).unwrap();
        let mut tuple = Vec::new();
        range.visit_at(0, |_, h| tuple.push(h)).unwrap();
        assert_eq!(births.rank_of(&tuple), Some(4106));
        assert_eq!(range.rank_of(&tuple), Some(0));
        assert_eq!(range.rank_of(&select(&births, 4105)), None);
        assert!(range.retire_prefix(range.mass() + 1).is_err());
        assert!(B1ProductBirth1125::bind(std::iter::repeat_n(axis.clone(), 6), false).is_err());
        let empty = B1ProductAxis1125::bind(&source, &row, 0..0, &[]).unwrap();
        assert_eq!(
            B1ProductBirth1125::bind([axis, empty], true)
                .unwrap()
                .mass(),
            0
        );
    }
}
