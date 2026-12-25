use std::collections::{BTreeMap, BTreeSet};

use cfmd_allocator::MetadataAllocation;
use kernel_persistent::{PersistentOrdMap, PersistentOrdSet, PersistentVec};
use kernel_types::EntityId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LocalEntityId(u32);

impl LocalEntityId {
    #[must_use]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DenseIdentityError {
    CapacityExceeded,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DenseEntitySet {
    words: PersistentVec<u64>,
    len: usize,
}

impl DenseEntitySet {
    #[must_use]
    pub fn with_capacity(entity_capacity: usize) -> Self {
        Self {
            words: std::iter::repeat_n(0, entity_capacity.div_ceil(64)).collect(),
            len: 0,
        }
    }

    pub fn insert(&mut self, entity: LocalEntityId) {
        let word = entity.index() / 64;
        let bit = entity.index() % 64;
        if word >= self.words.len() {
            self.words.resize(word + 1, 0);
        }
        let mask = 1_u64 << bit;
        let old = self.words[word];
        if old & mask == 0 {
            self.words.set(word, old | mask);
            self.len = self.len.saturating_add(1);
        }
    }

    pub fn remove(&mut self, entity: LocalEntityId) -> bool {
        let word = entity.index() / 64;
        let bit = entity.index() % 64;
        if word >= self.words.len() {
            return false;
        }
        let mask = 1_u64 << bit;
        let old = self.words[word];
        if old & mask == 0 {
            return false;
        }
        self.words.set(word, old & !mask);
        self.len = self.len.saturating_sub(1);
        true
    }

    /// Applies distinct membership coordinates in one pass per touched word.
    /// The caller owns the scratch slice; duplicates are rejected before mutation.
    /// Missing removals and repeated insertions are no-ops, as in the scalar API.
    pub fn apply_distinct_changes1058(
        &mut self,
        changes: &mut [(LocalEntityId, bool)],
    ) -> Option<()> {
        changes.sort_unstable_by_key(|&(id, _)| id);
        if changes.windows(2).any(|pair| pair[0].0 == pair[1].0) {
            return None;
        }
        if let Some(&(last, _)) = changes.iter().rev().find(|(_, present)| *present) {
            let required = last.index() / 64 + 1;
            if required > self.words.len() {
                self.words.resize(required, 0);
            }
        }
        for group in changes.chunk_by(|a, b| a.0.index() / 64 == b.0.index() / 64) {
            let word = group[0].0.index() / 64;
            let Some(&old) = self.words.get(word) else {
                continue;
            };
            let mut set = 0u64;
            let mut clear = 0u64;
            for &(id, present) in group {
                let bit = 1u64 << (id.index() % 64);
                if present {
                    set |= bit;
                } else {
                    clear |= bit;
                }
            }
            let new = (old | set) & !clear;
            if old != new {
                self.words.set(word, new);
                self.len = self.len - old.count_ones() as usize + new.count_ones() as usize;
            }
        }
        Some(())
    }

    #[must_use]
    pub fn contains(&self, entity: LocalEntityId) -> bool {
        let word = entity.index() / 64;
        let bit = entity.index() % 64;
        word < self.words.len() && self.words[word] & (1_u64 << bit) != 0
    }

    #[must_use]
    pub const fn len(&self) -> usize {
        self.len
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn iter(&self) -> impl Iterator<Item = LocalEntityId> + '_ {
        self.words
            .iter()
            .copied()
            .enumerate()
            .flat_map(|(word_index, word)| {
                (0_usize..64)
                    .filter(move |&bit| word & (1_u64 << bit) != 0)
                    .map(move |bit| {
                        let index = word_index * 64 + bit;
                        LocalEntityId(
                            u32::try_from(index).expect("dense entity set index fits u32"),
                        )
                    })
            })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DenseEntityIds {
    external_by_local: PersistentVec<EntityId>,
    local_by_external: PersistentOrdMap<EntityId, LocalEntityId>,
}

impl DenseEntityIds {
    pub fn compile(entities: &BTreeSet<EntityId>) -> Result<Self, DenseIdentityError> {
        Self::compile_ordered(entities.iter())
    }

    pub fn compile_ordered<'a>(
        entities: impl IntoIterator<Item = &'a EntityId>,
    ) -> Result<Self, DenseIdentityError> {
        let _phase = cfmd_allocator::AllocationPhase::start("identity1059_cold_compile");
        let entities = entities.into_iter();
        let minimum = entities.size_hint().0;
        if minimum > u32::MAX as usize {
            return Err(DenseIdentityError::CapacityExceeded);
        }
        let mut coordinates = Vec::with_capacity_in(minimum, MetadataAllocation);
        for &external in entities {
            if coordinates.len() >= u32::MAX as usize {
                return Err(DenseIdentityError::CapacityExceeded);
            }
            let local = LocalEntityId(coordinates.len() as u32);
            coordinates.push((external, local));
        }
        let external_by_local = coordinates.iter().map(|p| p.0).collect();
        // Preserve the generic API's encounter order and last ordinal for duplicate IDs.
        if coordinates.windows(2).any(|p| p[0].0 >= p[1].0) {
            coordinates.sort_unstable_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.cmp(&a.1)));
            coordinates.dedup_by_key(|p| p.0);
        }
        let local_by_external = PersistentOrdMap::from_sorted_unique_in1059(coordinates)
            .expect("sorted unique identity coordinates");
        Ok(Self {
            external_by_local,
            local_by_external,
        })
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.external_by_local.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.external_by_local.is_empty()
    }

    /// Deterministic retained-size estimate for physical budgeting.
    /// `BTree` allocator/node overhead is intentionally not part of this value.
    #[must_use]
    pub fn estimated_retained_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            .saturating_add(
                self.external_by_local
                    .len()
                    .saturating_mul(std::mem::size_of::<EntityId>()),
            )
            .saturating_add(
                self.local_by_external
                    .len()
                    .saturating_mul(std::mem::size_of::<(EntityId, LocalEntityId)>()),
            )
    }

    /// Extends a validated source ordinal frame without changing existing ordinals.
    /// New identities are assigned fresh local ordinals, independent of `EntityId` ordering.
    pub fn extend_monotone(
        &self,
        source: &PersistentOrdSet<EntityId>,
        target: &PersistentOrdSet<EntityId>,
    ) -> Option<Self> {
        let mut added = Vec::new();
        let mut valid = true;
        target.visit_exact_changes(source, |entity, target_present, source_present| {
            if !source_present && target_present {
                added.push(*entity);
            } else if source_present && !target_present {
                valid = false;
            }
        });
        if !valid || self.len().checked_add(added.len())? > u32::MAX as usize {
            return None;
        }
        let mut result = self.clone();
        added.sort_unstable();
        for entity in added {
            let local = LocalEntityId(u32::try_from(result.len()).ok()?);
            result.external_by_local.push(entity);
            result.local_by_external.insert(entity, local);
        }
        Some(result)
    }

    /// Preserve the ordinal frame across deletion and resurrection. A tombstone
    /// is an identity coordinate, not membership in a live extent.
    pub fn with_retained_additions1052(
        &self,
        added: impl IntoIterator<Item = EntityId>,
    ) -> Option<Self> {
        let _phase = cfmd_allocator::AllocationPhase::start("identity1059_retained_additions");
        let mut result = self.clone();
        for entity in added {
            if result.local(entity).is_some() {
                continue;
            }
            if result.len() >= u32::MAX as usize {
                return None;
            }
            let local = LocalEntityId(result.len() as u32);
            result.external_by_local.push(entity);
            result.local_by_external.insert(entity, local);
        }
        Some(result)
    }

    /// Distinct increasing IDs, preserving retained ordinals. A disjoint suffix
    /// can use the bulk page producer; scattered inserts use the same private
    /// COW root instead of reconstructing heavily interleaved branches.
    pub fn with_retained_sorted_additions1059<A: std::alloc::Allocator + Copy>(
        &self,
        added: impl IntoIterator<Item = EntityId>,
        allocator: A,
    ) -> Option<Self> {
        let _phase = cfmd_allocator::AllocationPhase::start("identity1059_retained_additions");
        let mut result = self.clone();
        let mut previous = None;
        let mut first = None;
        let mut suffix = Vec::new_in(allocator);
        let mut disjoint = None;
        let mut len = self.len();
        for entity in added {
            if previous.is_some_and(|p| p >= entity) {
                return None;
            }
            previous = Some(entity);
            if self.local(entity).is_some() {
                continue;
            }
            if len >= u32::MAX as usize {
                return None;
            }
            let pair = (entity, LocalEntityId(len as u32));
            len += 1;
            let bulk = *disjoint.get_or_insert_with(|| {
                self.local_by_external
                    .key_at_rank(self.local_by_external.len().saturating_sub(1))
                    .is_none_or(|last| *last < entity)
            });
            if bulk {
                if first.is_none() {
                    first = Some(pair);
                } else {
                    if suffix.is_empty() {
                        suffix.push(first.unwrap());
                    }
                    suffix.push(pair);
                }
            } else {
                result.external_by_local.push(entity);
                result.local_by_external.insert(entity, pair.1);
            }
        }
        if let Some((entity, local)) = first {
            if suffix.is_empty() {
                result.external_by_local.push(entity);
                result.local_by_external.insert(entity, local);
            } else {
                for &(entity, _) in &suffix {
                    result.external_by_local.push(entity);
                }
                if !result
                    .local_by_external
                    .append_disjoint_sorted_suffix_in1059(suffix)
                {
                    return None;
                }
            }
        }
        Some(result)
    }

    #[must_use]
    pub fn local(&self, external: EntityId) -> Option<LocalEntityId> {
        self.local_by_external.get(&external).copied()
    }

    #[must_use]
    pub fn external(&self, local: LocalEntityId) -> Option<EntityId> {
        self.external_by_local.get(local.index()).copied()
    }

    #[must_use]
    pub fn external_at(&self, index: usize) -> Option<EntityId> {
        self.external_by_local.get(index).copied()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentityTransport {
    forward: BTreeMap<EntityId, EntityId>,
    backward: BTreeMap<EntityId, EntityId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdentityTransportError {
    SourceCoverageMismatch,
    TargetCoverageMismatch,
    NotInjective,
    CompositionDomainMismatch,
}

impl IdentityTransport {
    #[must_use]
    pub fn identity(ids: &BTreeSet<EntityId>) -> Self {
        let forward = ids.iter().copied().map(|id| (id, id)).collect();
        Self {
            forward,
            backward: ids.iter().copied().map(|id| (id, id)).collect(),
        }
    }

    pub fn new(
        source: &BTreeSet<EntityId>,
        target: &BTreeSet<EntityId>,
        forward: BTreeMap<EntityId, EntityId>,
    ) -> Result<Self, IdentityTransportError> {
        if forward.keys().copied().collect::<BTreeSet<_>>() != *source {
            return Err(IdentityTransportError::SourceCoverageMismatch);
        }

        let image: BTreeSet<_> = forward.values().copied().collect();
        if image.len() != forward.len() {
            return Err(IdentityTransportError::NotInjective);
        }
        if image != *target {
            return Err(IdentityTransportError::TargetCoverageMismatch);
        }

        let backward = forward.iter().map(|(&a, &b)| (b, a)).collect();
        Ok(Self { forward, backward })
    }

    #[must_use]
    pub fn transport(&self, source: EntityId) -> Option<EntityId> {
        self.forward.get(&source).copied()
    }

    #[must_use]
    pub fn source_ids(&self) -> BTreeSet<EntityId> {
        self.forward.keys().copied().collect()
    }

    #[must_use]
    pub fn target_ids(&self) -> BTreeSet<EntityId> {
        self.backward.keys().copied().collect()
    }

    #[must_use]
    pub fn inverse(&self) -> Self {
        Self {
            forward: self.backward.clone(),
            backward: self.forward.clone(),
        }
    }

    pub fn then(&self, next: &Self) -> Result<Self, IdentityTransportError> {
        let self_target: BTreeSet<_> = self.backward.keys().copied().collect();
        let next_source: BTreeSet<_> = next.forward.keys().copied().collect();
        if self_target != next_source {
            return Err(IdentityTransportError::CompositionDomainMismatch);
        }

        let source: BTreeSet<_> = self.forward.keys().copied().collect();
        let target: BTreeSet<_> = next.backward.keys().copied().collect();
        let mut composed = BTreeMap::new();
        for (&old, &middle) in &self.forward {
            let new = next
                .forward
                .get(&middle)
                .copied()
                .ok_or(IdentityTransportError::CompositionDomainMismatch)?;
            composed.insert(old, new);
        }
        Self::new(&source, &target, composed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(raw: u128) -> EntityId {
        EntityId::new(raw)
    }

    #[test]
    fn dense_entity_set_is_a_compact_exact_local_id_extent() {
        let entities = BTreeSet::from([id(10), id(20), id(30), id(40)]);
        let dense = DenseEntityIds::compile(&entities).unwrap();
        let mut extent = DenseEntitySet::with_capacity(dense.len());
        extent.insert(dense.local(id(10)).unwrap());
        extent.insert(dense.local(id(30)).unwrap());
        assert!(extent.contains(dense.local(id(10)).unwrap()));
        assert!(!extent.contains(dense.local(id(20)).unwrap()));
        assert!(extent.contains(dense.local(id(30)).unwrap()));
        assert_eq!(extent.len(), 2);
    }

    #[test]
    fn dense_entity_ids_round_trip_external_identity_without_reusing_semantics() {
        let entities = BTreeSet::from([id(30), id(10), id(20)]);
        let dense = DenseEntityIds::compile(&entities).unwrap();
        assert_eq!(dense.len(), 3);
        assert_eq!(dense.local(id(10)).unwrap().index(), 0);
        assert_eq!(dense.local(id(20)).unwrap().index(), 1);
        assert_eq!(dense.external(dense.local(id(30)).unwrap()), Some(id(30)));
        assert_eq!(dense.local(id(99)), None);
    }

    #[test]
    fn bijective_transports_form_a_groupoid_under_composition() {
        let a = BTreeSet::from([id(1), id(2)]);
        let b = BTreeSet::from([id(11), id(12)]);
        let c = BTreeSet::from([id(21), id(22)]);
        let ab = IdentityTransport::new(&a, &b, BTreeMap::from([(id(1), id(11)), (id(2), id(12))]))
            .unwrap();
        let bc =
            IdentityTransport::new(&b, &c, BTreeMap::from([(id(11), id(22)), (id(12), id(21))]))
                .unwrap();
        let ac = ab.then(&bc).unwrap();

        assert_eq!(ac.transport(id(1)), Some(id(22)));
        assert_eq!(ac.inverse().transport(id(22)), Some(id(1)));
    }

    #[test]
    fn split_is_not_identity_transport() {
        let source = BTreeSet::from([id(1)]);
        let target = BTreeSet::from([id(10), id(11)]);
        let attempt = IdentityTransport::new(&source, &target, BTreeMap::from([(id(1), id(10))]));
        assert_eq!(attempt, Err(IdentityTransportError::TargetCoverageMismatch));
    }

    #[test]
    fn merge_is_not_identity_transport() {
        let source = BTreeSet::from([id(1), id(2)]);
        let target = BTreeSet::from([id(10)]);
        let attempt = IdentityTransport::new(
            &source,
            &target,
            BTreeMap::from([(id(1), id(10)), (id(2), id(10))]),
        );
        assert_eq!(attempt, Err(IdentityTransportError::NotInjective));
    }
}

#[cfg(test)]
mod cont1058_batch_tests {
    use super::*;

    #[test]
    fn distinct_batch_matches_scalar_and_preserves_pinned_extent() {
        for n in [0, 1, 63, 64, 65, 4096, 16383, 16384, 16385, 65536] {
            let mut source = DenseEntitySet::with_capacity(n);
            for i in 0..n {
                if i % 3 != 1 {
                    source.insert(LocalEntityId(i as u32));
                }
            }
            let original = source.clone();
            for step in 0..16 {
                let mut scalar = source.clone();
                let mut batch = source.clone();
                let mut changes = BTreeMap::new();
                for j in 0..256 {
                    let i = (j * 7919 + step * 65537) % (n + 129);
                    changes.insert(LocalEntityId(i as u32), (j + step) % 3 == 0);
                }
                let mut changes: Vec<_> = changes.into_iter().rev().collect();
                for &(id, present) in &changes {
                    if present {
                        scalar.insert(id);
                    } else {
                        scalar.remove(id);
                    }
                }
                batch.apply_distinct_changes1058(&mut changes).unwrap();
                assert_eq!(batch, scalar, "n={n} step={step}");
                assert_eq!(batch.iter().count(), batch.len());
                assert_eq!(source, original);
            }
        }
    }

    #[test]
    fn duplicate_batch_rejected_before_grow_or_mutation() {
        let mut target = DenseEntitySet::with_capacity(0);
        let original = target.clone();
        let mut changes = [(LocalEntityId(90000), true), (LocalEntityId(90000), false)];
        assert_eq!(target.apply_distinct_changes1058(&mut changes), None);
        assert_eq!(target, original);
        let mut missing = [(LocalEntityId(90000), false)];
        assert_eq!(target.apply_distinct_changes1058(&mut missing), Some(()));
        assert_eq!(target, original);
    }
}

#[cfg(test)]
mod cont1059_identity_tests {
    use super::*;
    fn old_compile(ids: &[EntityId]) -> DenseEntityIds {
        let mut map = PersistentOrdMap::default();
        for (i, &id) in ids.iter().enumerate() {
            map.insert(id, LocalEntityId(i as u32));
        }
        DenseEntityIds {
            external_by_local: ids.iter().copied().collect(),
            local_by_external: map,
        }
    }
    fn old_append(source: &DenseEntityIds, ids: &[EntityId]) -> DenseEntityIds {
        let mut next = source.clone();
        for &id in ids {
            if next.local(id).is_none() {
                let local = LocalEntityId(next.len() as u32);
                next.external_by_local.push(id);
                next.local_by_external.insert(id, local);
            }
        }
        next
    }
    #[test]
    fn cold_and_retained_ordinals_match_scalar_on_arbitrary_encounter_orders() {
        for n in [0, 1, 16, 256, 4096] {
            for seed in 0..16usize {
                let source_ids = (0..n)
                    .map(|i| EntityId::new(((i * 7919 + seed * 13) % (n + 1)) as u128))
                    .collect::<Vec<_>>();
                let source = DenseEntityIds::compile_ordered(source_ids.iter()).unwrap();
                assert_eq!(source, old_compile(&source_ids));
                let adds = (0..128)
                    .map(|i| EntityId::new(((i * 19 + seed * 17) % (n + 97)) as u128))
                    .collect::<Vec<_>>();
                let oracle = old_append(&source, &adds);
                let pinned = source.clone();
                let actual = source
                    .with_retained_additions1052(adds.iter().copied())
                    .unwrap();
                assert_eq!(actual, oracle);
                let mut sorted = adds;
                sorted.sort_unstable();
                sorted.dedup();
                assert_eq!(
                    source
                        .with_retained_sorted_additions1059(
                            sorted.iter().copied(),
                            MetadataAllocation
                        )
                        .unwrap(),
                    old_append(&source, &sorted)
                );
                assert_eq!(source, pinned);
                let suffix = (n + 100..n + 256)
                    .map(|i| EntityId::new(i as u128))
                    .collect::<Vec<_>>();
                assert_eq!(
                    source
                        .with_retained_sorted_additions1059(
                            suffix.iter().copied(),
                            MetadataAllocation
                        )
                        .unwrap(),
                    old_append(&source, &suffix)
                );
            }
        }
        let id = EntityId::new(1);
        let source = DenseEntityIds::compile_ordered([&id, &id]).unwrap();
        assert_eq!(source.local(id), Some(LocalEntityId(1)));
        assert_eq!(source.external_at(0), Some(id));
        assert!(
            source
                .with_retained_sorted_additions1059([id, id], MetadataAllocation)
                .is_none()
        );
        assert!(
            source
                .with_retained_sorted_additions1059([EntityId::new(9), id], MetadataAllocation)
                .is_none()
        );
    }
}
