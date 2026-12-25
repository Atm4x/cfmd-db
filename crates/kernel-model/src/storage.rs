use std::{
    collections::{BTreeMap, BTreeSet},
    ops::{Deref, DerefMut, Index},
    sync::Arc,
};

use kernel_persistent::{
    PersistentOrdMap, PersistentOrdMapStorageProbe, PersistentOrdSet, PersistentVec,
    PersistentVecStorageProbe,
};
use kernel_types::SemanticId;

use crate::{Carrier, CarrierOwner, Value};

#[derive(Debug, Clone)]
pub struct CowValue<T>(pub(super) Arc<T>);

impl<T: PartialEq> PartialEq for CowValue<T> {
    fn eq(&self, other: &Self) -> bool {
        self.shares_storage_with(other) || self.0 == other.0
    }
}

impl<T: Eq> Eq for CowValue<T> {}

impl<T> CowValue<T> {
    /// Shared immutable storage certifies exact value identity before mutation.
    #[must_use]
    pub fn shares_storage_with(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl<T: Default> Default for CowValue<T> {
    fn default() -> Self {
        Self(Arc::new(T::default()))
    }
}

impl<T> From<T> for CowValue<T> {
    fn from(value: T) -> Self {
        Self(Arc::new(value))
    }
}

impl<T> Deref for CowValue<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T: Clone> DerefMut for CowValue<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        Arc::make_mut(&mut self.0)
    }
}

#[derive(Debug, Clone)]
pub struct CowMap<K, V>(pub(super) Arc<BTreeMap<K, V>>);

impl<K: Ord, V: PartialEq> PartialEq for CowMap<K, V> {
    fn eq(&self, other: &Self) -> bool {
        self.shares_storage_with(other) || self.0 == other.0
    }
}

impl<K: Ord, V: Eq> Eq for CowMap<K, V> {}

impl<K, V> CowMap<K, V> {
    /// Shared immutable map storage certifies an empty extensional delta.
    #[must_use]
    pub fn shares_storage_with(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl<K, V> Default for CowMap<K, V> {
    fn default() -> Self {
        Self(Arc::new(BTreeMap::new()))
    }
}

impl<K, V> From<BTreeMap<K, V>> for CowMap<K, V> {
    fn from(value: BTreeMap<K, V>) -> Self {
        Self(Arc::new(value))
    }
}

impl<K, V> Deref for CowMap<K, V> {
    type Target = BTreeMap<K, V>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<K: Clone + Ord, V: Clone> DerefMut for CowMap<K, V> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        Arc::make_mut(&mut self.0)
    }
}

impl<'a, K, V> IntoIterator for &'a CowMap<K, V> {
    type Item = (&'a K, &'a V);
    type IntoIter = std::collections::btree_map::Iter<'a, K, V>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

/// Rank/select inversion over one immutable deletion bitmap/tree.
///
/// If D is the set of deleted base ordinals, the survivor count through i is
/// (i + 1) - |{d in D : d <= i}|. Binary-searching its first value > rank
/// avoids enumerating deleted rows even when almost all base rows disappeared.
fn select_live_base_position(
    base_len: usize,
    deleted: &PersistentOrdSet<usize>,
    rank: usize,
) -> Option<usize> {
    if rank >= base_len.checked_sub(deleted.len())? {
        return None;
    }
    // Deleted ordinal d[j] removes one unit of live rank at d[j] - j.
    // This sequence is monotone. Find the number of deletions preceding
    // survivor rank with binary search over D, not the N-row base.
    let mut low = 0;
    let mut high = deleted.len();
    while low < high {
        let mid = low + (high - low) / 2;
        let deletion = *deleted.value_at_rank(mid)?;
        if deletion.checked_sub(mid)? <= rank {
            low = mid + 1;
        } else {
            high = mid;
        }
    }
    let base_position = rank.checked_add(low)?;
    (base_position < base_len && !deleted.contains(&base_position)).then_some(base_position)
}

/// One factorized logical relation root over an immutable materialized base.
///
/// `removed_base_positions` is expressed in the base coordinate system, while
/// `inserted_tail` is the ordered survivor tail accumulated after the base.
/// Both are persistent structures, so successor revisions path-copy only the
/// changed metadata/pages instead of retaining a fresh O(N) row buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct RelationRowsDeltaRoot {
    base: Arc<Vec<Vec<Value>>>,
    removed_base_positions: PersistentOrdSet<usize>,
    inserted_tail: PersistentVec<Vec<Value>>,
}

impl RelationRowsDeltaRoot {
    fn len(&self) -> usize {
        self.base
            .len()
            .saturating_sub(self.removed_base_positions.len())
            .saturating_add(self.inserted_tail.len())
    }

    fn materialize_owned(&self) -> Vec<Vec<Value>> {
        let mut rows = Vec::with_capacity(self.len());
        rows.extend(
            self.base
                .iter()
                .enumerate()
                .filter(|(index, _)| !self.removed_base_positions.contains(index))
                .map(|(_, row)| row.clone()),
        );
        rows.extend(self.inserted_tail.iter().cloned());
        rows
    }

    fn map_survivor_rank_to_base_position(&self, rank: usize) -> Option<usize> {
        let base_survivors = self
            .base
            .len()
            .saturating_sub(self.removed_base_positions.len());
        if rank >= base_survivors {
            return None;
        }
        select_live_base_position(self.base.len(), &self.removed_base_positions, rank)
    }

    fn apply_patch(&self, removed_positions: &[usize], inserted: Vec<Vec<Value>>) -> Option<Self> {
        if removed_positions.windows(2).any(|pair| pair[0] >= pair[1])
            || removed_positions
                .last()
                .is_some_and(|index| *index >= self.len())
        {
            return None;
        }

        let base_survivors = self
            .base
            .len()
            .saturating_sub(self.removed_base_positions.len());
        let mut removed_base_positions = self.removed_base_positions.clone();
        let mut removed_inserted = Vec::new();
        for &position in removed_positions {
            if position < base_survivors {
                let base_position = self.map_survivor_rank_to_base_position(position)?;
                if !removed_base_positions.insert(base_position) {
                    return None;
                }
            } else {
                let tail_index = position - base_survivors;
                if tail_index >= self.inserted_tail.len() {
                    return None;
                }
                removed_inserted.push(tail_index);
            }
        }

        removed_inserted.sort_unstable_by(|left, right| right.cmp(left));
        let mut inserted_tail = self.inserted_tail.clone();
        for index in removed_inserted {
            inserted_tail.remove(index);
        }
        for row in inserted {
            inserted_tail.push(row);
        }

        Some(Self {
            base: Arc::clone(&self.base),
            removed_base_positions,
            inserted_tail,
        })
    }
}

/// One materialized Carrier base with a rank certificate only when the
/// physical logical order is not numerical identity order. Shared by all tails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct CarrierOrderedBase1106 {
    rows: Vec<Arc<Carrier>>,
    ranks: Option<PersistentOrdMap<kernel_types::StableRowHandle, usize>>,
}
impl std::ops::Deref for CarrierOrderedBase1106 {
    type Target = Vec<Arc<Carrier>>;
    fn deref(&self) -> &Self::Target {
        &self.rows
    }
}
impl CarrierOrderedBase1106 {
    fn new(rows: Vec<Arc<Carrier>>) -> Option<Self> {
        let ranks = if rows
            .windows(2)
            .all(|p| p[0].occurrence().slot < p[1].occurrence().slot)
        {
            None
        } else {
            let mut ranks = PersistentOrdMap::default();
            let mut slots = PersistentOrdSet::default();
            for (rank, carrier) in rows.iter().enumerate() {
                let h = carrier.occurrence();
                if !slots.insert(h.slot) || ranks.insert(h, rank).is_some() {
                    return None;
                }
            }
            Some(ranks)
        };
        Some(Self { rows, ranks })
    }
    fn rank(&self, handle: kernel_types::StableRowHandle) -> Option<usize> {
        match &self.ranks {
            Some(ranks) => ranks.get(&handle).copied(),
            None => self
                .rows
                .binary_search_by_key(&handle, |carrier| carrier.occurrence())
                .ok(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct CarrierRelationRowsDeltaRoot {
    base: Arc<CarrierOrderedBase1106>,
    removed_base_positions: PersistentOrdSet<usize>,
    replaced_base_positions: PersistentOrdMap<usize, Arc<Carrier>>,
    inserted_tail: PersistentVec<Arc<Carrier>>,
}

impl CarrierRelationRowsDeltaRoot {
    fn len(&self) -> usize {
        self.base
            .len()
            .saturating_sub(self.removed_base_positions.len())
            .saturating_add(self.inserted_tail.len())
    }

    fn map_survivor_rank_to_base_position(&self, rank: usize) -> Option<usize> {
        let base_survivors = self
            .base
            .len()
            .saturating_sub(self.removed_base_positions.len());
        if rank >= base_survivors {
            return None;
        }
        select_live_base_position(self.base.len(), &self.removed_base_positions, rank)
    }

    fn carrier(&self, index: usize) -> Option<&Arc<Carrier>> {
        let base_survivors = self
            .base
            .len()
            .saturating_sub(self.removed_base_positions.len());
        if index < base_survivors {
            let base_position = self.map_survivor_rank_to_base_position(index)?;
            self.replaced_base_positions
                .get(&base_position)
                .or_else(|| self.base.get(base_position))
        } else {
            self.inserted_tail.get(index - base_survivors)
        }
    }

    fn apply_source_updates(
        &self,
        relation: SemanticId,
        updates: &[(usize, Arc<Carrier>)],
    ) -> Option<Self> {
        let base_survivors = self
            .base
            .len()
            .checked_sub(self.removed_base_positions.len())?;
        let mut base_changes = Vec::with_capacity(updates.len().min(base_survivors));
        let mut tail_changes = Vec::new();
        let mut previous = None;
        for (position, new) in updates {
            if previous.is_some_and(|last| last >= *position)
                || new.owner() != CarrierOwner::Relation(relation)
                || new.relation_row().is_none()
                || self.carrier(*position)?.occurrence() != new.occurrence()
            {
                return None;
            }
            if *position < base_survivors {
                let base_position = self.map_survivor_rank_to_base_position(*position)?;
                base_changes.push((base_position, Some(Arc::clone(new))));
            } else {
                tail_changes.push((*position - base_survivors, Arc::clone(new)));
            }
            previous = Some(*position);
        }
        let mut next = self.clone();
        if !next
            .replaced_base_positions
            .patch_sorted_unique_owned(&base_changes)
        {
            return None;
        }
        for (index, carrier) in tail_changes {
            next.inserted_tail.set(index, carrier);
        }
        Some(next)
    }

    fn apply_patch(
        &self,
        removed_positions: &[usize],
        inserted: Vec<Arc<Carrier>>,
    ) -> Option<Self> {
        if removed_positions.windows(2).any(|pair| pair[0] >= pair[1])
            || removed_positions
                .last()
                .is_some_and(|index| *index >= self.len())
        {
            return None;
        }

        let base_survivors = self
            .base
            .len()
            .saturating_sub(self.removed_base_positions.len());
        let mut removed_base_positions = self.removed_base_positions.clone();
        let mut replaced_base_positions = self.replaced_base_positions.clone();
        let mut removed_inserted = Vec::new();
        for &position in removed_positions {
            if position < base_survivors {
                let base_position = self.map_survivor_rank_to_base_position(position)?;
                if !removed_base_positions.insert(base_position) {
                    return None;
                }
                replaced_base_positions.remove(&base_position);
            } else {
                let tail_index = position - base_survivors;
                if tail_index >= self.inserted_tail.len() {
                    return None;
                }
                removed_inserted.push(tail_index);
            }
        }

        removed_inserted.sort_unstable_by(|left, right| right.cmp(left));
        let mut inserted_tail = self.inserted_tail.clone();
        for index in removed_inserted {
            inserted_tail.remove(index);
        }
        for carrier in inserted {
            inserted_tail.push(carrier);
        }

        Some(Self {
            base: Arc::clone(&self.base),
            removed_base_positions,
            replaced_base_positions,
            inserted_tail,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum SharedRelationRowsRepr {
    Materialized(Arc<Vec<Vec<Value>>>),
    DeltaRoot(Arc<RelationRowsDeltaRoot>),
    CarrierMaterialized(Arc<CarrierOrderedBase1106>),
    CarrierDeltaRoot(Arc<CarrierRelationRowsDeltaRoot>),
}

#[derive(Debug)]
pub struct SharedRelationRowsStorageProbe {
    removed: Option<PersistentOrdMapStorageProbe<usize, ()>>,
    inserted: Option<PersistentVecStorageProbe<Vec<Value>>>,
    carrier_inserted: Option<PersistentVecStorageProbe<Arc<Carrier>>>,
    carrier_replaced: Option<PersistentOrdMapStorageProbe<usize, Arc<Carrier>>>,
}

impl SharedRelationRowsStorageProbe {
    #[must_use]
    pub fn total_nodes(&self) -> usize {
        self.removed
            .as_ref()
            .map_or(0, PersistentOrdMapStorageProbe::total_nodes)
            + self
                .inserted
                .as_ref()
                .map_or(0, PersistentVecStorageProbe::total_nodes)
            + self
                .carrier_inserted
                .as_ref()
                .map_or(0, PersistentVecStorageProbe::total_nodes)
            + self
                .carrier_replaced
                .as_ref()
                .map_or(0, PersistentOrdMapStorageProbe::total_nodes)
    }

    #[must_use]
    pub fn is_fully_reclaimed(&self) -> bool {
        self.removed
            .as_ref()
            .is_none_or(PersistentOrdMapStorageProbe::is_fully_reclaimed)
            && self
                .inserted
                .as_ref()
                .is_none_or(PersistentVecStorageProbe::is_fully_reclaimed)
            && self
                .carrier_inserted
                .as_ref()
                .is_none_or(PersistentVecStorageProbe::is_fully_reclaimed)
            && self
                .carrier_replaced
                .as_ref()
                .is_none_or(PersistentOrdMapStorageProbe::is_fully_reclaimed)
    }
}

#[derive(Debug)]
pub struct SharedRelationRows(pub(super) SharedRelationRowsRepr);

impl Clone for SharedRelationRows {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl Default for SharedRelationRows {
    fn default() -> Self {
        Self::from(Vec::new())
    }
}

impl From<Vec<Vec<Value>>> for SharedRelationRows {
    fn from(rows: Vec<Vec<Value>>) -> Self {
        Self(SharedRelationRowsRepr::Materialized(Arc::new(rows)))
    }
}

impl SharedRelationRows {
    #[must_use]
    pub fn from_relation_carriers(relation: SemanticId, rows: Vec<Arc<Carrier>>) -> Option<Self> {
        if rows.iter().any(|carrier| {
            carrier.owner() != CarrierOwner::Relation(relation) || carrier.relation_row().is_none()
        }) {
            return None;
        }
        Some(Self(SharedRelationRowsRepr::CarrierMaterialized(Arc::new(
            CarrierOrderedBase1106::new(rows)?,
        ))))
    }

    /// Consumes a freshly decoded legacy row image without copying its values.
    /// A shared or factorized root cannot be consumed through this capability.
    #[must_use]
    pub fn into_unique_materialized_rows(self) -> Result<Vec<Vec<Value>>, Self> {
        match self.0 {
            SharedRelationRowsRepr::Materialized(rows) => Arc::try_unwrap(rows)
                .map_err(|rows| Self(SharedRelationRowsRepr::Materialized(rows))),
            other => Err(Self(other)),
        }
    }

    #[must_use]
    pub fn is_carrier_owned(&self) -> bool {
        matches!(
            self.0,
            SharedRelationRowsRepr::CarrierMaterialized(_)
                | SharedRelationRowsRepr::CarrierDeltaRoot(_)
        )
    }

    /// Exact logical rank of a Carrier occurrence in a certified ordered root.
    ///
    /// Nonmonotone migration bases carry a persistent rank certificate; ordinary
    /// appends still use monotone stable handles. The base certificate is shared
    /// by all survivor/tail transitions, without retaining another row image.
    #[must_use]
    pub fn carrier_rank_in_order(&self, handle: kernel_types::StableRowHandle) -> Option<usize> {
        match &self.0 {
            SharedRelationRowsRepr::CarrierMaterialized(rows) => rows.rank(handle),
            SharedRelationRowsRepr::CarrierDeltaRoot(root) => {
                if let Some(base_index) = root.base.rank(handle) {
                    if root.removed_base_positions.contains(&base_index) {
                        return None;
                    }
                    return Some(base_index - root.removed_base_positions.rank_before(&base_index));
                }
                let mut low = 0;
                let mut high = root.inserted_tail.len();
                while low < high {
                    let middle = low + (high - low) / 2;
                    let carrier = root.inserted_tail.get(middle)?;
                    if carrier.occurrence() < handle {
                        low = middle + 1;
                    } else {
                        high = middle;
                    }
                }
                let carrier = root.inserted_tail.get(low)?;
                (carrier.occurrence() == handle)
                    .then_some(root.base.len() - root.removed_base_positions.len() + low)
            }
            SharedRelationRowsRepr::Materialized(_) | SharedRelationRowsRepr::DeltaRoot(_) => None,
        }
    }

    #[must_use]
    pub fn carrier_at(&self, index: usize) -> Option<&Arc<Carrier>> {
        match &self.0 {
            SharedRelationRowsRepr::CarrierMaterialized(rows) => rows.get(index),
            SharedRelationRowsRepr::CarrierDeltaRoot(root) => root.carrier(index),
            SharedRelationRowsRepr::Materialized(_) | SharedRelationRowsRepr::DeltaRoot(_) => None,
        }
    }

    #[must_use]
    pub fn patch_carriers_persistent(
        &self,
        relation: SemanticId,
        removed_positions: &[usize],
        inserted: Vec<Arc<Carrier>>,
    ) -> Option<Self> {
        if inserted.iter().any(|carrier| {
            carrier.owner() != CarrierOwner::Relation(relation) || carrier.relation_row().is_none()
        }) {
            return None;
        }
        if removed_positions.windows(2).any(|pair| pair[0] >= pair[1])
            || removed_positions
                .last()
                .is_some_and(|index| *index >= self.len())
        {
            return None;
        }
        match &self.0 {
            SharedRelationRowsRepr::CarrierMaterialized(base) => {
                let mut removed_base_positions = PersistentOrdSet::default();
                for &position in removed_positions {
                    removed_base_positions.insert(position);
                }
                Some(Self(SharedRelationRowsRepr::CarrierDeltaRoot(Arc::new(
                    CarrierRelationRowsDeltaRoot {
                        base: Arc::clone(base),
                        removed_base_positions,
                        replaced_base_positions: PersistentOrdMap::default(),
                        inserted_tail: PersistentVec::from_vec(inserted),
                    },
                ))))
            }
            SharedRelationRowsRepr::CarrierDeltaRoot(root) => root
                .apply_patch(removed_positions, inserted)
                .map(|next| Self(SharedRelationRowsRepr::CarrierDeltaRoot(Arc::new(next)))),
            SharedRelationRowsRepr::Materialized(_) | SharedRelationRowsRepr::DeltaRoot(_) => None,
        }
    }

    /// Same-handle Carrier replacements preserve original Bag rank and B1 identity.
    /// The persistent root, not an auxiliary row catalog, owns overwritten base slots.
    #[must_use]
    pub fn patch_carriers_native(
        &self,
        relation: SemanticId,
        removed_positions: &[usize],
        updated: &[(usize, Arc<Carrier>)],
        created: Vec<Arc<Carrier>>,
    ) -> Option<Self> {
        if updated
            .iter()
            .any(|(position, _)| removed_positions.binary_search(position).is_ok())
        {
            return None;
        }
        let with_updates = match &self.0 {
            SharedRelationRowsRepr::CarrierMaterialized(base) => CarrierRelationRowsDeltaRoot {
                base: Arc::clone(base),
                removed_base_positions: PersistentOrdSet::default(),
                replaced_base_positions: PersistentOrdMap::default(),
                inserted_tail: PersistentVec::default(),
            }
            .apply_source_updates(relation, updated)?,
            SharedRelationRowsRepr::CarrierDeltaRoot(root) => {
                root.apply_source_updates(relation, updated)?
            }
            _ => return None,
        };
        Self(SharedRelationRowsRepr::CarrierDeltaRoot(Arc::new(
            with_updates,
        )))
        .patch_carriers_persistent(relation, removed_positions, created)
    }

    /// Identical immutable row roots certify exact physical and ordered row equality.
    #[must_use]
    pub fn shares_storage_with(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (
                SharedRelationRowsRepr::Materialized(left),
                SharedRelationRowsRepr::Materialized(right),
            ) => Arc::ptr_eq(left, right),
            (SharedRelationRowsRepr::DeltaRoot(left), SharedRelationRowsRepr::DeltaRoot(right)) => {
                Arc::ptr_eq(left, right)
            }
            (
                SharedRelationRowsRepr::CarrierMaterialized(left),
                SharedRelationRowsRepr::CarrierMaterialized(right),
            ) => Arc::ptr_eq(left, right),
            (
                SharedRelationRowsRepr::CarrierDeltaRoot(left),
                SharedRelationRowsRepr::CarrierDeltaRoot(right),
            ) => Arc::ptr_eq(left, right),
            _ => false,
        }
    }

    /// Certifies the exact appended physical suffix without visiting the source rows.
    /// The shared base and empty removal set are immutable kernel-owned evidence;
    /// logical equality alone is insufficient to establish ordered Bag identity.
    #[must_use]
    pub fn certified_appended_suffix_from(&self, source: &Self) -> Option<Vec<Vec<Value>>> {
        match (&source.0, &self.0) {
            (SharedRelationRowsRepr::DeltaRoot(old), SharedRelationRowsRepr::DeltaRoot(next))
                if Arc::ptr_eq(&old.base, &next.base)
                    && old.inserted_tail.len() < next.inserted_tail.len()
                    && old
                        .removed_base_positions
                        .shares_root_with(&next.removed_base_positions)
                    && old.inserted_tail.is_exact_prefix_of(&next.inserted_tail) =>
            {
                (old.inserted_tail.len()..next.inserted_tail.len())
                    .map(|index| next.inserted_tail.get(index).cloned())
                    .collect()
            }
            (
                SharedRelationRowsRepr::CarrierDeltaRoot(old),
                SharedRelationRowsRepr::CarrierDeltaRoot(next),
            ) if Arc::ptr_eq(&old.base, &next.base)
                && old.inserted_tail.len() < next.inserted_tail.len()
                && old
                    .removed_base_positions
                    .shares_root_with(&next.removed_base_positions)
                && old
                    .replaced_base_positions
                    .shares_root_with(&next.replaced_base_positions)
                && old.inserted_tail.is_exact_prefix_of(&next.inserted_tail) =>
            {
                (old.inserted_tail.len()..next.inserted_tail.len())
                    .map(|index| next.inserted_tail.get(index)?.relation_row().cloned())
                    .collect()
            }
            (
                SharedRelationRowsRepr::Materialized(source_rows),
                SharedRelationRowsRepr::DeltaRoot(next),
            ) if Arc::ptr_eq(source_rows, &next.base) && next.removed_base_positions.is_empty() => {
                Some(next.inserted_tail.iter().cloned().collect())
            }
            (
                SharedRelationRowsRepr::CarrierMaterialized(source_rows),
                SharedRelationRowsRepr::CarrierDeltaRoot(next),
            ) if Arc::ptr_eq(source_rows, &next.base)
                && next.removed_base_positions.is_empty()
                && next.replaced_base_positions.is_empty() =>
            {
                next.inserted_tail
                    .iter()
                    .map(|carrier| carrier.relation_row().cloned())
                    .collect()
            }
            _ => None,
        }
    }

    /// Checks an exact certified append against borrowed expected rows, without
    /// constructing a duplicate owned suffix for the validator.
    #[must_use]
    pub fn certifies_appended_rows_from(&self, source: &Self, expected: &[Vec<Value>]) -> bool {
        match (&source.0, &self.0) {
            (SharedRelationRowsRepr::DeltaRoot(old), SharedRelationRowsRepr::DeltaRoot(next)) => {
                Arc::ptr_eq(&old.base, &next.base)
                    && old.inserted_tail.len() < next.inserted_tail.len()
                    && old
                        .removed_base_positions
                        .shares_root_with(&next.removed_base_positions)
                    && old.inserted_tail.is_exact_prefix_of(&next.inserted_tail)
                    && next.inserted_tail.len() - old.inserted_tail.len() == expected.len()
                    && next
                        .inserted_tail
                        .iter_from(old.inserted_tail.len())
                        .eq(expected.iter())
            }
            (
                SharedRelationRowsRepr::CarrierDeltaRoot(old),
                SharedRelationRowsRepr::CarrierDeltaRoot(next),
            ) => {
                Arc::ptr_eq(&old.base, &next.base)
                    && old.inserted_tail.len() < next.inserted_tail.len()
                    && old
                        .removed_base_positions
                        .shares_root_with(&next.removed_base_positions)
                    && old
                        .replaced_base_positions
                        .shares_root_with(&next.replaced_base_positions)
                    && old.inserted_tail.is_exact_prefix_of(&next.inserted_tail)
                    && next.inserted_tail.len() - old.inserted_tail.len() == expected.len()
                    && next
                        .inserted_tail
                        .iter_from(old.inserted_tail.len())
                        .zip(expected)
                        .all(|(carrier, row)| {
                            carrier.relation_row().is_some_and(|actual| actual == row)
                        })
            }
            (
                SharedRelationRowsRepr::Materialized(old),
                SharedRelationRowsRepr::DeltaRoot(next),
            ) => {
                Arc::ptr_eq(old, &next.base)
                    && next.removed_base_positions.is_empty()
                    && next.inserted_tail.len() == expected.len()
                    && next.inserted_tail.iter().eq(expected.iter())
            }
            (
                SharedRelationRowsRepr::CarrierMaterialized(old),
                SharedRelationRowsRepr::CarrierDeltaRoot(next),
            ) => {
                Arc::ptr_eq(old, &next.base)
                    && next.removed_base_positions.is_empty()
                    && next.replaced_base_positions.is_empty()
                    && next.inserted_tail.len() == expected.len()
                    && next
                        .inserted_tail
                        .iter()
                        .zip(expected)
                        .all(|(carrier, row)| {
                            carrier.relation_row().is_some_and(|actual| actual == row)
                        })
            }
            _ => false,
        }
    }

    #[must_use]
    pub fn len(&self) -> usize {
        match &self.0 {
            SharedRelationRowsRepr::Materialized(rows) => rows.len(),
            SharedRelationRowsRepr::DeltaRoot(root) => root.len(),
            SharedRelationRowsRepr::CarrierMaterialized(rows) => rows.len(),
            SharedRelationRowsRepr::CarrierDeltaRoot(root) => root.len(),
        }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Transfer a freshly formed immutable row array into its next owner.
    /// No implicit clone/rebuild for an already-shared or persistent source.
    pub fn into_fresh_materialized_rows1698(self) -> Option<Vec<Vec<Value>>> {
        let SharedRelationRowsRepr::Materialized(rows) = self.0 else {
            return None;
        };
        Arc::into_inner(rows)
    }

    #[must_use]
    pub fn materialize_owned(&self) -> Vec<Vec<Value>> {
        match &self.0 {
            SharedRelationRowsRepr::Materialized(rows) => rows.as_ref().clone(),
            SharedRelationRowsRepr::DeltaRoot(root) => root.materialize_owned(),
            SharedRelationRowsRepr::CarrierMaterialized(rows) => rows
                .iter()
                .map(|carrier| {
                    carrier
                        .relation_row()
                        .expect("relation Carrier payload")
                        .clone()
                })
                .collect(),
            SharedRelationRowsRepr::CarrierDeltaRoot(root) => {
                let mut rows = Vec::with_capacity(root.len());
                rows.extend(
                    root.base
                        .iter()
                        .enumerate()
                        .filter(|(index, _)| !root.removed_base_positions.contains(index))
                        .map(|(index, carrier)| {
                            root.replaced_base_positions
                                .get(&index)
                                .unwrap_or(carrier)
                                .relation_row()
                                .expect("relation Carrier payload")
                                .clone()
                        }),
                );
                rows.extend(root.inserted_tail.iter().map(|carrier| {
                    carrier
                        .relation_row()
                        .expect("relation Carrier payload")
                        .clone()
                }));
                rows
            }
        }
    }

    #[must_use]
    pub fn append_persistent(&self, inserted: Vec<Vec<Value>>) -> Self {
        self.patch_persistent(&[], inserted)
            .expect("empty-removal persistent append must be valid")
    }

    #[must_use]
    pub fn patch_persistent(
        &self,
        removed_positions: &[usize],
        inserted: Vec<Vec<Value>>,
    ) -> Option<Self> {
        if removed_positions.windows(2).any(|pair| pair[0] >= pair[1])
            || removed_positions
                .last()
                .is_some_and(|index| *index >= self.len())
        {
            return None;
        }
        let root = match &self.0 {
            SharedRelationRowsRepr::Materialized(base) => {
                let mut removed_base_positions = PersistentOrdSet::default();
                for &position in removed_positions {
                    removed_base_positions.insert(position);
                }
                RelationRowsDeltaRoot {
                    base: Arc::clone(base),
                    removed_base_positions,
                    inserted_tail: PersistentVec::from_vec(inserted),
                }
            }
            SharedRelationRowsRepr::DeltaRoot(root) => {
                return root
                    .apply_patch(removed_positions, inserted)
                    .map(|next| Self(SharedRelationRowsRepr::DeltaRoot(Arc::new(next))));
            }
            SharedRelationRowsRepr::CarrierMaterialized(_)
            | SharedRelationRowsRepr::CarrierDeltaRoot(_) => return None,
        };
        Some(Self(SharedRelationRowsRepr::DeltaRoot(Arc::new(root))))
    }

    #[must_use]
    pub fn has_materialized_projection(&self) -> bool {
        match &self.0 {
            SharedRelationRowsRepr::Materialized(_)
            | SharedRelationRowsRepr::CarrierMaterialized(_) => true,
            SharedRelationRowsRepr::DeltaRoot(_) | SharedRelationRowsRepr::CarrierDeltaRoot(_) => {
                false
            }
        }
    }

    #[must_use]
    pub fn owned_delta_row_count(&self) -> usize {
        match &self.0 {
            SharedRelationRowsRepr::Materialized(rows) => rows.len(),
            SharedRelationRowsRepr::DeltaRoot(root) => root.inserted_tail.len(),
            SharedRelationRowsRepr::CarrierMaterialized(rows) => rows.len(),
            SharedRelationRowsRepr::CarrierDeltaRoot(root) => root
                .inserted_tail
                .len()
                .saturating_add(root.replaced_base_positions.len()),
        }
    }

    #[must_use]
    pub fn persistent_delta_structural_nodes(&self) -> usize {
        match &self.0 {
            SharedRelationRowsRepr::Materialized(_)
            | SharedRelationRowsRepr::CarrierMaterialized(_) => 0,
            SharedRelationRowsRepr::DeltaRoot(root) => {
                root.removed_base_positions.structural_node_count()
                    + root.inserted_tail.structural_node_count()
            }
            SharedRelationRowsRepr::CarrierDeltaRoot(root) => {
                root.removed_base_positions.structural_node_count()
                    + root.replaced_base_positions.structural_node_count()
                    + root.inserted_tail.structural_node_count()
            }
        }
    }

    #[must_use]
    pub fn unique_delta_storage_probe_against(
        &self,
        successor: &Self,
    ) -> SharedRelationRowsStorageProbe {
        match (&self.0, &successor.0) {
            (
                SharedRelationRowsRepr::DeltaRoot(current),
                SharedRelationRowsRepr::DeltaRoot(next),
            ) if Arc::ptr_eq(&current.base, &next.base) => SharedRelationRowsStorageProbe {
                removed: Some(
                    current
                        .removed_base_positions
                        .unique_storage_probe_against(&next.removed_base_positions),
                ),
                inserted: Some(
                    current
                        .inserted_tail
                        .unique_storage_probe_against(&next.inserted_tail),
                ),
                carrier_inserted: None,
                carrier_replaced: None,
            },
            (
                SharedRelationRowsRepr::CarrierDeltaRoot(current),
                SharedRelationRowsRepr::CarrierDeltaRoot(next),
            ) if Arc::ptr_eq(&current.base, &next.base) => SharedRelationRowsStorageProbe {
                removed: Some(
                    current
                        .removed_base_positions
                        .unique_storage_probe_against(&next.removed_base_positions),
                ),
                inserted: None,
                carrier_inserted: Some(
                    current
                        .inserted_tail
                        .unique_storage_probe_against(&next.inserted_tail),
                ),
                carrier_replaced: Some(
                    current
                        .replaced_base_positions
                        .unique_storage_probe_against(&next.replaced_base_positions),
                ),
            },
            _ => SharedRelationRowsStorageProbe {
                removed: None,
                inserted: None,
                carrier_inserted: None,
                carrier_replaced: None,
            },
        }
    }

    #[must_use]
    pub fn persistent_delta_nodes_new_since(&self, predecessor: &Self) -> usize {
        match (&self.0, &predecessor.0) {
            (
                SharedRelationRowsRepr::Materialized(_)
                | SharedRelationRowsRepr::CarrierMaterialized(_),
                _,
            ) => 0,
            (
                SharedRelationRowsRepr::DeltaRoot(current),
                SharedRelationRowsRepr::DeltaRoot(previous),
            ) if Arc::ptr_eq(&current.base, &previous.base) => {
                current
                    .removed_base_positions
                    .structural_node_count()
                    .saturating_sub(
                        current
                            .removed_base_positions
                            .shared_structural_node_count_with(&previous.removed_base_positions),
                    )
                    + current
                        .inserted_tail
                        .structural_node_count()
                        .saturating_sub(
                            current
                                .inserted_tail
                                .shared_structural_node_count_with(&previous.inserted_tail),
                        )
            }
            (SharedRelationRowsRepr::DeltaRoot(current), _) => {
                current.removed_base_positions.structural_node_count()
                    + current.inserted_tail.structural_node_count()
            }
            (
                SharedRelationRowsRepr::CarrierDeltaRoot(current),
                SharedRelationRowsRepr::CarrierDeltaRoot(previous),
            ) if Arc::ptr_eq(&current.base, &previous.base) => {
                current
                    .removed_base_positions
                    .structural_node_count()
                    .saturating_sub(
                        current
                            .removed_base_positions
                            .shared_structural_node_count_with(&previous.removed_base_positions),
                    )
                    + current
                        .replaced_base_positions
                        .structural_node_count()
                        .saturating_sub(
                            current
                                .replaced_base_positions
                                .shared_structural_node_count_with(
                                    &previous.replaced_base_positions,
                                ),
                        )
                    + current
                        .inserted_tail
                        .structural_node_count()
                        .saturating_sub(
                            current
                                .inserted_tail
                                .shared_structural_node_count_with(&previous.inserted_tail),
                        )
            }
            (SharedRelationRowsRepr::CarrierDeltaRoot(current), _) => {
                current.removed_base_positions.structural_node_count()
                    + current.replaced_base_positions.structural_node_count()
                    + current.inserted_tail.structural_node_count()
            }
        }
    }

    #[must_use]
    pub fn get(&self, index: usize) -> Option<&Vec<Value>> {
        match &self.0 {
            SharedRelationRowsRepr::Materialized(rows) => rows.get(index),
            SharedRelationRowsRepr::DeltaRoot(root) => {
                let base_survivors = root
                    .base
                    .len()
                    .saturating_sub(root.removed_base_positions.len());
                if index < base_survivors {
                    let base_position = root.map_survivor_rank_to_base_position(index)?;
                    root.base.get(base_position)
                } else {
                    root.inserted_tail.get(index - base_survivors)
                }
            }
            SharedRelationRowsRepr::CarrierMaterialized(rows) => {
                rows.get(index).and_then(|carrier| carrier.relation_row())
            }
            SharedRelationRowsRepr::CarrierDeltaRoot(root) => root
                .carrier(index)
                .and_then(|carrier| carrier.relation_row()),
        }
    }

    #[must_use]
    pub fn iter(&self) -> SharedRelationRowsIter<'_> {
        SharedRelationRowsIter {
            rows: self,
            base_index: 0,
            tail_index: 0,
            remaining: self.len(),
        }
    }

    #[must_use]
    pub fn to_vec(&self) -> Vec<Vec<Value>> {
        self.materialize_owned()
    }

    pub fn push(&mut self, row: Vec<Value>) {
        self.materialized_mut().push(row);
    }

    fn materialized_mut(&mut self) -> &mut Vec<Vec<Value>> {
        if let SharedRelationRowsRepr::DeltaRoot(_) = &self.0 {
            let rows = self.materialize_owned();
            self.0 = SharedRelationRowsRepr::Materialized(Arc::new(rows));
        }
        match &mut self.0 {
            SharedRelationRowsRepr::Materialized(rows) => Arc::make_mut(rows),
            SharedRelationRowsRepr::DeltaRoot(_) => unreachable!(),
            SharedRelationRowsRepr::CarrierMaterialized(_)
            | SharedRelationRowsRepr::CarrierDeltaRoot(_) => {
                panic!("Carrier-owned relation cannot be mutated through legacy row authority")
            }
        }
    }
}

#[derive(Clone)]
pub struct SharedRelationRowsIter<'a> {
    rows: &'a SharedRelationRows,
    base_index: usize,
    tail_index: usize,
    remaining: usize,
}

impl<'a> Iterator for SharedRelationRowsIter<'a> {
    type Item = &'a Vec<Value>;

    fn next(&mut self) -> Option<Self::Item> {
        match &self.rows.0 {
            SharedRelationRowsRepr::Materialized(rows) => {
                let value = rows.get(self.base_index);
                self.base_index = self.base_index.saturating_add(1);
                if value.is_some() {
                    self.remaining = self.remaining.saturating_sub(1);
                }
                value
            }
            SharedRelationRowsRepr::DeltaRoot(root) => {
                while self.base_index < root.base.len() {
                    let index = self.base_index;
                    self.base_index += 1;
                    if !root.removed_base_positions.contains(&index) {
                        self.remaining = self.remaining.saturating_sub(1);
                        return root.base.get(index);
                    }
                }
                let value = root.inserted_tail.get(self.tail_index);
                self.tail_index = self.tail_index.saturating_add(1);
                if value.is_some() {
                    self.remaining = self.remaining.saturating_sub(1);
                }
                value
            }
            SharedRelationRowsRepr::CarrierMaterialized(rows) => {
                let value = rows
                    .get(self.base_index)
                    .and_then(|carrier| carrier.relation_row());
                self.base_index = self.base_index.saturating_add(1);
                if value.is_some() {
                    self.remaining = self.remaining.saturating_sub(1);
                }
                value
            }
            SharedRelationRowsRepr::CarrierDeltaRoot(root) => {
                while self.base_index < root.base.len() {
                    let index = self.base_index;
                    self.base_index += 1;
                    if !root.removed_base_positions.contains(&index) {
                        self.remaining = self.remaining.saturating_sub(1);
                        return root
                            .replaced_base_positions
                            .get(&index)
                            .or_else(|| root.base.get(index))
                            .and_then(|carrier| carrier.relation_row());
                    }
                }
                let value = root
                    .inserted_tail
                    .get(self.tail_index)
                    .and_then(|carrier| carrier.relation_row());
                self.tail_index = self.tail_index.saturating_add(1);
                if value.is_some() {
                    self.remaining = self.remaining.saturating_sub(1);
                }
                value
            }
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl PartialEq for SharedRelationRows {
    fn eq(&self, other: &Self) -> bool {
        self.materialize_owned() == other.materialize_owned()
    }
}

impl Eq for SharedRelationRows {}

impl Index<usize> for SharedRelationRows {
    type Output = Vec<Value>;

    fn index(&self, index: usize) -> &Self::Output {
        self.get(index).expect("relation row index out of bounds")
    }
}

impl<'a> IntoIterator for &'a SharedRelationRows {
    type Item = &'a Vec<Value>;
    type IntoIter = SharedRelationRowsIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl PartialEq<Vec<Vec<Value>>> for SharedRelationRows {
    fn eq(&self, other: &Vec<Vec<Value>>) -> bool {
        self.materialize_owned() == *other
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RelationStore(pub(super) CowMap<SemanticId, SharedRelationRows>);

impl RelationStore {
    #[must_use]
    pub fn shares_storage_with(&self, other: &Self) -> bool {
        self.0.shares_storage_with(&other.0)
    }

    pub fn insert(
        &mut self,
        relation: SemanticId,
        rows: Vec<Vec<Value>>,
    ) -> Option<SharedRelationRows> {
        self.0.insert(relation, rows.into())
    }

    pub fn insert_shared(
        &mut self,
        relation: SemanticId,
        rows: SharedRelationRows,
    ) -> Option<SharedRelationRows> {
        self.0.insert(relation, rows)
    }

    pub fn insert_carriers(&mut self, relation: SemanticId, rows: Vec<Arc<Carrier>>) -> bool {
        let Some(rows) = SharedRelationRows::from_relation_carriers(relation, rows) else {
            return false;
        };
        self.0.insert(relation, rows);
        true
    }

    pub fn patch_carriers_persistent(
        &mut self,
        relation: SemanticId,
        removed_positions: &[usize],
        inserted: Vec<Arc<Carrier>>,
    ) -> bool {
        let Some(current) = self.0.get(&relation) else {
            if removed_positions.is_empty() {
                return self.insert_carriers(relation, inserted);
            }
            return false;
        };
        let Some(next) = current.patch_carriers_persistent(relation, removed_positions, inserted)
        else {
            return false;
        };
        self.0.insert(relation, next);
        true
    }

    pub fn patch_carriers_native(
        &mut self,
        relation: SemanticId,
        removed_positions: &[usize],
        updated: &[(usize, Arc<Carrier>)],
        created: Vec<Arc<Carrier>>,
    ) -> bool {
        let Some(next) = self.0.get(&relation).and_then(|current| {
            current.patch_carriers_native(relation, removed_positions, updated, created)
        }) else {
            return false;
        };
        self.0.insert(relation, next);
        true
    }

    /// Removes exact physical positions while preserving the relation's current
    /// authoritative representation. Carrier-owned roots remain Carrier-owned;
    /// legacy roots remain persistent legacy roots. This is the normalization
    /// seam for lifecycle cleanup and never materializes one representation into
    /// the other.
    pub fn remove_positions_persistent(
        &mut self,
        relation: SemanticId,
        removed_positions: &[usize],
    ) -> bool {
        let Some(current) = self.0.get(&relation) else {
            return removed_positions.is_empty();
        };
        let next = if current.is_carrier_owned() {
            current.patch_carriers_persistent(relation, removed_positions, Vec::new())
        } else {
            current.patch_persistent(removed_positions, Vec::new())
        };
        let Some(next) = next else {
            return false;
        };
        self.0.insert(relation, next);
        true
    }

    #[must_use]
    pub fn get(&self, relation: &SemanticId) -> Option<&SharedRelationRows> {
        self.0.get(relation)
    }

    #[must_use]
    pub fn get_shared(&self, relation: &SemanticId) -> Option<&SharedRelationRows> {
        self.0.get(relation)
    }

    #[must_use]
    pub fn materialize_owned(&self, relation: &SemanticId) -> Option<Vec<Vec<Value>>> {
        self.0
            .get(relation)
            .map(SharedRelationRows::materialize_owned)
    }

    pub fn get_mut(&mut self, relation: &SemanticId) -> Option<&mut Vec<Vec<Value>>> {
        self.0
            .get_mut(relation)
            .map(SharedRelationRows::materialized_mut)
    }

    pub fn append_persistent(&mut self, relation: SemanticId, inserted: Vec<Vec<Value>>) {
        let next = match self.0.get(&relation) {
            Some(rows) => rows.append_persistent(inserted),
            None => SharedRelationRows::from(inserted),
        };
        self.0.insert(relation, next);
    }

    pub fn patch_persistent(
        &mut self,
        relation: SemanticId,
        removed_positions: &[usize],
        inserted: Vec<Vec<Value>>,
    ) -> bool {
        let Some(current) = self.0.get(&relation) else {
            if removed_positions.is_empty() {
                self.0.insert(relation, SharedRelationRows::from(inserted));
                return true;
            }
            return false;
        };
        let Some(next) = current.patch_persistent(removed_positions, inserted) else {
            return false;
        };
        self.0.insert(relation, next);
        true
    }

    pub fn detach_materialized_projections(&mut self) {
        // Persistent relation roots no longer retain lazy contiguous projections.
    }

    pub fn remove(&mut self, relation: &SemanticId) -> Option<SharedRelationRows> {
        self.0.remove(relation)
    }
}

impl Deref for RelationStore {
    type Target = BTreeMap<SemanticId, SharedRelationRows>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for RelationStore {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<'a> IntoIterator for &'a RelationStore {
    type Item = (&'a SemanticId, &'a SharedRelationRows);
    type IntoIter = std::collections::btree_map::Iter<'a, SemanticId, SharedRelationRows>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

/// Short incidence sets own their coordinates inline. Larger sets retain
/// the existing persistent set owner, with no separate coordinate authority.
#[derive(Debug, Clone, PartialEq, Eq)]
enum FieldIncidenceSet1065<T: Ord + Clone> {
    Empty,
    One(T),
    Two(T, T),
    Many(PersistentOrdSet<T>),
}

impl<T: Ord + Clone> FieldIncidenceSet1065<T> {
    fn from_sorted_by<D>(values: &[D], key: impl Fn(&D) -> &T) -> Self {
        match values {
            [] => Self::Empty,
            [a] => Self::One(key(a).clone()),
            [a, b] => Self::Two(key(a).clone(), key(b).clone()),
            _ => Self::Many(
                PersistentOrdSet::from_sorted_unique_by1065(values, key).expect("sorted incidence"),
            ),
        }
    }
    fn extend_sorted_by<D>(&mut self, values: &[D], key: impl Fn(&D) -> &T) {
        if self.is_empty() {
            *self = Self::from_sorted_by(values, key);
            return;
        }
        if let Self::Many(set) = self
            && set.append_disjoint_sorted_by1065(values, &key)
        {
            return;
        }
        for value in values {
            self.insert(key(value).clone());
        }
    }
    fn len(&self) -> usize {
        match self {
            Self::Empty => 0,
            Self::One(_) => 1,
            Self::Two(..) => 2,
            Self::Many(v) => v.len(),
        }
    }
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn iter(&self) -> impl Iterator<Item = &T> {
        let (a, b, many) = match self {
            Self::Empty => (None, None, None),
            Self::One(a) => (Some(a), None, None),
            Self::Two(a, b) => (Some(a), Some(b), None),
            Self::Many(v) => (None, None, Some(v)),
        };
        a.into_iter()
            .chain(b)
            .chain(many.into_iter().flat_map(PersistentOrdSet::iter))
    }
    fn insert(&mut self, value: T) {
        match self {
            Self::Empty => *self = Self::One(value),
            Self::One(a) if *a == value => {}
            Self::One(a) => {
                *self = if *a < value {
                    Self::Two(a.clone(), value)
                } else {
                    Self::Two(value, a.clone())
                };
            }
            Self::Two(a, b) if *a == value || *b == value => {}
            Self::Two(a, b) => {
                let mut set = PersistentOrdSet::default();
                set.insert(a.clone());
                set.insert(b.clone());
                set.insert(value);
                *self = Self::Many(set);
            }
            Self::Many(v) => {
                v.insert(value);
            }
        }
    }
    fn remove(&mut self, value: &T) {
        match self {
            Self::One(a) if a == value => *self = Self::Empty,
            Self::Two(a, b) if a == value => *self = Self::One(b.clone()),
            Self::Two(a, b) if b == value => *self = Self::One(a.clone()),
            Self::Many(v) => {
                v.remove(value);
                match v.len() {
                    0 => *self = Self::Empty,
                    1 => {
                        let value = v.iter().next().unwrap().clone();
                        *self = Self::One(value);
                    }
                    2 => {
                        let mut it = v.iter();
                        let pair =
                            Self::Two(it.next().unwrap().clone(), it.next().unwrap().clone());
                        drop(it);
                        *self = pair;
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum FieldIncidenceTypes1065 {
    Empty,
    One(SemanticId, FieldIncidenceSet1065<ModelFieldKey>),
    Many(PersistentOrdMap<SemanticId, FieldIncidenceSet1065<ModelFieldKey>>),
}

impl FieldIncidenceTypes1065 {
    fn get(&self, ty: &SemanticId) -> Option<&FieldIncidenceSet1065<ModelFieldKey>> {
        match self {
            Self::Empty => None,
            Self::One(t, s) => (t == ty).then_some(s),
            Self::Many(v) => v.get(ty),
        }
    }
    fn get_mut(&mut self, ty: &SemanticId) -> Option<&mut FieldIncidenceSet1065<ModelFieldKey>> {
        match self {
            Self::Empty => None,
            Self::One(t, s) => (t == ty).then_some(s),
            Self::Many(v) => v.get_mut(ty),
        }
    }
    fn values(&self) -> impl Iterator<Item = &FieldIncidenceSet1065<ModelFieldKey>> {
        let (single, many) = match self {
            Self::Empty => (None, None),
            Self::One(_, s) => (Some(s), None),
            Self::Many(v) => (None, Some(v)),
        };
        single
            .into_iter()
            .chain(many.into_iter().flat_map(PersistentOrdMap::values))
    }
    fn is_empty(&self) -> bool {
        matches!(self, Self::Empty)
    }
    fn insert(&mut self, ty: SemanticId, set: FieldIncidenceSet1065<ModelFieldKey>) {
        match self {
            Self::Empty => *self = Self::One(ty, set),
            Self::One(t, s) if *t == ty => *s = set,
            Self::One(t, s) => {
                let mut v = PersistentOrdMap::default();
                v.insert(*t, s.clone());
                v.insert(ty, set);
                *self = Self::Many(v);
            }
            Self::Many(v) => {
                v.insert(ty, set);
            }
        }
    }
    fn remove(&mut self, ty: &SemanticId) {
        match self {
            Self::One(t, _) if t == ty => *self = Self::Empty,
            Self::Many(v) => {
                v.remove(ty);
                if v.is_empty() {
                    *self = Self::Empty;
                } else if v.len() == 1 {
                    let (ty, set) = v.iter().next().unwrap();
                    *self = Self::One(*ty, set.clone());
                }
            }
            _ => {}
        }
    }
}

// Sorted staging is operation-local; all final pages are the existing
// PersistentAllocation owners. No coordinate or value shadow is retained.
fn publish_field_additions1065<K: Ord + Clone, V: Clone, A: std::alloc::Allocator>(
    map: &mut PersistentOrdMap<K, V>,
    edits: Vec<(K, V), A>,
) {
    if edits.is_empty() {
        return;
    }
    if map.is_empty() {
        *map = PersistentOrdMap::from_sorted_unique_in1059(edits).expect("sorted field additions");
    } else if map
        .iter()
        .next_back()
        .is_some_and(|(key, _)| key < &edits[0].0)
    {
        assert!(map.append_disjoint_sorted_suffix_in1059(edits));
    } else if edits.len() > 32
        && map
            .rank_before(&edits.last().unwrap().0)
            .saturating_sub(map.rank_before(&edits[0].0))
            <= edits.len().saturating_mul(4)
    {
        assert!(map.upsert_sorted_by1064(&edits, |_, _, v| v.clone()));
    } else {
        for (key, value) in edits {
            map.insert(key, value);
        }
    }
}

type FieldOwnerEvent1065 = (kernel_types::EntityId, SemanticId);
type FieldReferenceEvent1065 = (kernel_types::EntityId, SemanticId, ModelFieldKey);

fn add_field_incidence1065<A: std::alloc::Allocator + Copy>(
    owner_index: &mut PersistentOrdMap<kernel_types::EntityId, FieldIncidenceSet1065<SemanticId>>,
    reference_index: &mut PersistentOrdMap<kernel_types::EntityId, FieldIncidenceTypes1065>,
    mut owners: Vec<FieldOwnerEvent1065, A>,
    mut refs: Vec<FieldReferenceEvent1065, A>,
    allocator: A,
) {
    let _phase = cfmd_allocator::AllocationPhase::start("fields1065_incidence_publish");
    owners.sort_unstable();
    debug_assert!(owners.windows(2).all(|p| p[0] < p[1]));
    refs.sort_unstable();
    refs.dedup();
    let mut owner_edits = Vec::new_in(allocator);
    let mut begin = 0;
    while begin < owners.len() {
        let owner = owners[begin].0;
        let end = begin + owners[begin..].partition_point(|e| e.0 == owner);
        let group = &owners[begin..end];
        let fields = if let Some(source) = owner_index.get(&owner) {
            let mut next = source.clone();
            next.extend_sorted_by(group, |e| &e.1);
            next
        } else {
            FieldIncidenceSet1065::from_sorted_by(group, |e| &e.1)
        };
        owner_edits.push((owner, fields));
        begin = end;
    }
    publish_field_additions1065(owner_index, owner_edits);
    let mut reference_edits = Vec::new_in(allocator);
    begin = 0;
    while begin < refs.len() {
        let id = refs[begin].0;
        let end = begin + refs[begin..].partition_point(|e| e.0 == id);
        let mut types = reference_index
            .get(&id)
            .cloned()
            .unwrap_or(FieldIncidenceTypes1065::Empty);
        while begin < end {
            let ty = refs[begin].1;
            let type_end = begin + refs[begin..end].partition_point(|e| e.1 == ty);
            let group = &refs[begin..type_end];
            if let Some(set) = types.get_mut(&ty) {
                set.extend_sorted_by(group, |e| &e.2);
            } else {
                types.insert(ty, FieldIncidenceSet1065::from_sorted_by(group, |e| &e.2));
            }
            begin = type_end;
        }
        reference_edits.push((id, types));
    }
    publish_field_additions1065(reference_index, reference_edits);
}

/// Finite coordinate authority: one immutable B-tree base and an exact
/// persistent map of outstanding changed coordinates. Shared revisions retain
/// the base; sparse writes allocate only the delta search path.
#[derive(Debug, Clone)]
pub struct ModelFields {
    base: Arc<BTreeMap<(SemanticId, kernel_types::EntityId), Value>>,
    delta: PersistentOrdMap<(SemanticId, kernel_types::EntityId), Option<Value>>,
    len: usize,
    // Source-issued reverse incidence derivative; values remain exclusively
    // in `base`/`delta`, never copied into this index.
    entity_incidence: PersistentOrdMap<kernel_types::EntityId, FieldIncidenceTypes1065>,
    owner_coordinates: PersistentOrdMap<kernel_types::EntityId, FieldIncidenceSet1065<SemanticId>>,
}

type ModelFieldKey = (SemanticId, kernel_types::EntityId);

impl Default for ModelFields {
    fn default() -> Self {
        Self {
            base: Arc::new(BTreeMap::new()),
            delta: PersistentOrdMap::default(),
            len: 0,
            entity_incidence: PersistentOrdMap::default(),
            owner_coordinates: PersistentOrdMap::default(),
        }
    }
}

impl From<BTreeMap<ModelFieldKey, Value>> for ModelFields {
    fn from(base: BTreeMap<ModelFieldKey, Value>) -> Self {
        let _phase = cfmd_allocator::AllocationPhase::start("fields1065_cold_build");
        let allocator = cfmd_allocator::MetadataAllocation;
        let mut owners = Vec::with_capacity_in(base.len(), allocator);
        let mut refs = Vec::new_in(allocator);
        for (coordinate, value) in &base {
            owners.push((coordinate.1, coordinate.0));
            value.visit_typed_entity_references(&mut |ty, id| refs.push((id, ty, *coordinate)));
        }
        let mut owner_coordinates = PersistentOrdMap::default();
        let mut entity_incidence = PersistentOrdMap::default();
        add_field_incidence1065(
            &mut owner_coordinates,
            &mut entity_incidence,
            owners,
            refs,
            allocator,
        );
        Self {
            len: base.len(),
            base: Arc::new(base),
            delta: PersistentOrdMap::default(),
            entity_incidence,
            owner_coordinates,
        }
    }
}

impl ModelFields {
    /// Distinct owners of retained field coordinates, without reading field values.
    pub fn field_owners(&self) -> impl Iterator<Item = &kernel_types::EntityId> {
        self.owner_coordinates.keys()
    }

    /// Borrow the existing source-issued owner incidence without copying values.
    pub fn owner_field_ids1062(
        &self,
        owner: kernel_types::EntityId,
    ) -> impl Iterator<Item = &SemanticId> {
        self.owner_coordinates
            .get(&owner)
            .into_iter()
            .flat_map(FieldIncidenceSet1065::iter)
    }

    /// Exact number of retained coordinates for this owner, independent of their values.
    #[must_use]
    pub fn owner_field_count(&self, owner: kernel_types::EntityId) -> usize {
        self.owner_coordinates
            .get(&owner)
            .map_or(0, FieldIncidenceSet1065::len)
    }

    /// Retract only the coordinates belonging to the supplied owners. The
    /// same value authority and reverse reference derivative are maintained by remove().
    pub fn remove_owners(&mut self, owners: &BTreeSet<kernel_types::EntityId>) -> usize {
        let mut removed = 0;
        for &owner in owners {
            let fields = self
                .owner_coordinates
                .get(&owner)
                .map(|fields| fields.iter().copied().collect::<Vec<_>>())
                .unwrap_or_default();
            for field in fields {
                if self.remove(&(field, owner)).is_some() {
                    removed += 1;
                }
            }
        }
        removed
    }

    fn update_owner_coordinates(&mut self, coordinate: ModelFieldKey, inserted: bool) {
        let (field, owner) = coordinate;
        if let Some(fields) = self.owner_coordinates.get_mut(&owner) {
            if inserted {
                fields.insert(field);
            } else {
                fields.remove(&field);
            }
            if fields.is_empty() {
                self.owner_coordinates.remove(&owner);
            }
        } else if inserted {
            self.owner_coordinates
                .insert(owner, FieldIncidenceSet1065::One(field));
        }
    }

    /// True if any typed reference with this numeric entity ID is retained.
    /// Lifecycle membership currently uses untyped EntityId; fail closed for
    /// *any* type, at O(log number_of_IDs), without scanning the fields.
    #[must_use]
    pub fn contains_entity_reference(&self, entity: kernel_types::EntityId) -> bool {
        self.entity_incidence.get(&entity).is_some()
    }

    /// Exact coordinate measure for a typed reference. Cross-type reuse of the
    /// same EntityId does not affect this count.
    #[must_use]
    pub fn typed_entity_reference_coordinate_count(
        &self,
        entity_type: SemanticId,
        entity: kernel_types::EntityId,
    ) -> usize {
        self.entity_incidence
            .get(&entity)
            .and_then(|types| types.get(&entity_type))
            .map_or(0, FieldIncidenceSet1065::len)
    }

    /// Borrowed typed posting set; no copied field values or global scan.
    pub fn typed_entity_reference_coordinates(
        &self,
        entity_type: SemanticId,
        entity: kernel_types::EntityId,
    ) -> impl Iterator<Item = &ModelFieldKey> {
        self.entity_incidence
            .get(&entity)
            .into_iter()
            .flat_map(move |types| types.get(&entity_type))
            .flat_map(FieldIncidenceSet1065::iter)
    }

    /// Untyped compatibility measure is the UNION of typed coordinate sets,
    /// not their sum: a field may reference two types with one numeric ID.
    #[must_use]
    pub fn entity_reference_coordinate_count(&self, entity: kernel_types::EntityId) -> usize {
        self.entity_reference_coordinates(entity).count()
    }

    pub fn entity_reference_coordinates(
        &self,
        entity: kernel_types::EntityId,
    ) -> impl Iterator<Item = &ModelFieldKey> {
        // Preserve the previous globally sorted/unique coordinate iteration
        // contract, even when two reference types share a numeric ID.
        // This projection is diagnostic; lifecycle checks use the allocation-
        // free contains_entity_reference() fast path.
        let mut coordinates = self
            .entity_incidence
            .get(&entity)
            .into_iter()
            .flat_map(FieldIncidenceTypes1065::values)
            .flat_map(FieldIncidenceSet1065::iter)
            .collect::<Vec<_>>();
        coordinates.sort_unstable();
        coordinates.dedup();
        coordinates.into_iter()
    }

    /// Sparse update of a two-level immutable index keyed by numeric ID and
    /// type. Every mutation owns the same delta edge as the ModelFields value;
    /// no independent retained row or field-value catalog is introduced.
    fn collect_entity_references1063<A: std::alloc::Allocator>(
        value: Option<&Value>,
        identities: &mut Vec<(SemanticId, kernel_types::EntityId), A>,
    ) {
        identities.clear();
        if let Some(value) = value {
            value.visit_typed_entity_references(&mut |entity_type, id| {
                identities.push((entity_type, id));
            });
        }
        identities.sort_unstable();
        identities.dedup();
    }

    fn update_entity_incidence1063(
        &mut self,
        coordinate: ModelFieldKey,
        old: &[(SemanticId, kernel_types::EntityId)],
        new: &[(SemanticId, kernel_types::EntityId)],
    ) {
        let (mut i, mut j) = (0, 0);
        while i < old.len() || j < new.len() {
            let ((entity_type, id), inserted) = match (old.get(i), new.get(j)) {
                (Some(a), Some(b)) if a == b => {
                    i += 1;
                    j += 1;
                    continue;
                }
                (Some(a), Some(b)) if a < b => {
                    i += 1;
                    (*a, false)
                }
                (Some(_), Some(b)) | (None, Some(b)) => {
                    j += 1;
                    (*b, true)
                }
                (Some(a), None) => {
                    i += 1;
                    (*a, false)
                }
                (None, None) => break,
            };
            if let Some(by_type) = self.entity_incidence.get_mut(&id) {
                if let Some(coordinates) = by_type.get_mut(&entity_type) {
                    if inserted {
                        coordinates.insert(coordinate);
                    } else {
                        coordinates.remove(&coordinate);
                    }
                    if coordinates.is_empty() {
                        by_type.remove(&entity_type);
                    }
                } else if inserted {
                    by_type.insert(entity_type, FieldIncidenceSet1065::One(coordinate));
                }
                if by_type.is_empty() {
                    self.entity_incidence.remove(&id);
                }
            } else if inserted {
                self.entity_incidence.insert(
                    id,
                    FieldIncidenceTypes1065::One(
                        entity_type,
                        FieldIncidenceSet1065::One(coordinate),
                    ),
                );
            }
        }
    }

    #[must_use]
    pub fn from_sorted_unique(entries: Vec<(ModelFieldKey, Value)>) -> Option<Self> {
        if entries.windows(2).any(|pair| pair[0].0 >= pair[1].0) {
            return None;
        }
        Some(entries.into_iter().collect::<BTreeMap<_, _>>().into())
    }

    #[must_use]
    pub fn shares_storage_with(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.base, &other.base) && self.delta.shares_root_with(&other.delta)
    }

    #[must_use]
    pub fn shares_base_with(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.base, &other.base)
    }

    #[must_use]
    pub fn changed_coordinate_count(&self) -> usize {
        self.delta.len()
    }

    #[must_use]
    pub const fn len(&self) -> usize {
        self.len
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[must_use]
    pub fn get(&self, key: &ModelFieldKey) -> Option<&Value> {
        match self.delta.get(key) {
            Some(patch) => patch.as_ref(),
            None => self.base.get(key),
        }
    }

    #[must_use]
    pub fn contains_key(&self, key: &ModelFieldKey) -> bool {
        self.get(key).is_some()
    }

    /// Shared exact field write. Returning the preimage is optional: the WAL
    /// already owns its complement and must not clone discarded preimages.
    fn write1063<A: std::alloc::Allocator>(
        &mut self,
        key: ModelFieldKey,
        value: Option<Value>,
        take_previous: bool,
        before_refs: &mut Vec<(SemanticId, kernel_types::EntityId), A>,
        after_refs: &mut Vec<(SemanticId, kernel_types::EntityId), A>,
    ) -> Option<Value> {
        let old = self.get(&key);
        if old == value.as_ref() {
            return if take_previous { old.cloned() } else { None };
        }
        let had_value = old.is_some();
        let has_value = value.is_some();
        Self::collect_entity_references1063(old, before_refs);
        Self::collect_entity_references1063(value.as_ref(), after_refs);
        if had_value != has_value {
            self.update_owner_coordinates(key, has_value);
        }
        self.update_entity_incidence1063(key, before_refs, after_refs);
        if had_value != has_value {
            if has_value {
                self.len += 1;
            } else {
                self.len -= 1;
            }
        }
        if self.delta.is_empty()
            && let Some(base) = Arc::get_mut(&mut self.base)
        {
            let old = match value {
                Some(v) => base.insert(key, v),
                None => base.remove(&key),
            };
            return if take_previous { old } else { None };
        }
        let old = if take_previous {
            self.get(&key).cloned()
        } else {
            None
        };
        if self.base.get(&key) == value.as_ref() {
            self.delta.remove(&key);
        } else {
            self.delta.insert(key, value);
        }
        old
    }

    pub fn insert(&mut self, key: ModelFieldKey, value: Value) -> Option<Value> {
        self.write1063(
            key,
            Some(value),
            true,
            &mut Vec::new_in(cfmd_allocator::MetadataAllocation),
            &mut Vec::new_in(cfmd_allocator::MetadataAllocation),
        )
    }

    pub fn remove(&mut self, key: &ModelFieldKey) -> Option<Value> {
        self.write1063(
            *key,
            None,
            true,
            &mut Vec::new_in(cfmd_allocator::MetadataAllocation),
            &mut Vec::new_in(cfmd_allocator::MetadataAllocation),
        )
    }

    /// Apply the existing ordered write stream, including repeated coordinates.
    /// All temporary typed identities are operation-local and reused. This is
    /// not an independent batch authority; canonicality is checked by the caller.
    pub fn apply_writes1063<'a>(
        &mut self,
        writes: impl IntoIterator<Item = (ModelFieldKey, Option<&'a Value>)>,
    ) {
        self.apply_writes_in1063(writes, cfmd_allocator::MetadataAllocation);
    }

    pub fn apply_writes_in1063<'a, A: std::alloc::Allocator + Copy>(
        &mut self,
        writes: impl IntoIterator<Item = (ModelFieldKey, Option<&'a Value>)>,
        allocator: A,
    ) {
        let _phase = cfmd_allocator::AllocationPhase::start("fields1063_apply_writes");
        let mut before = Vec::new_in(allocator);
        let mut after = Vec::new_in(allocator);
        for (key, value) in writes {
            if self.get(&key) == value {
                continue;
            }
            self.write1063(key, value.cloned(), false, &mut before, &mut after);
        }
    }

    /// Canonical WAL streams can publish new coordinates as one sorted batch.
    /// General repeated/interleaved writes keep the exact scalar semantics.
    pub fn apply_canonical_writes_in1065<'a, A, I>(&mut self, writes: I, allocator: A)
    where
        A: std::alloc::Allocator + Copy,
        I: ExactSizeIterator<Item = (ModelFieldKey, Option<&'a Value>)> + Clone,
    {
        let mut previous = None;
        if writes.len() < 32
            || !writes.clone().all(|(key, value)| {
                let ordered = previous.is_none_or(|p| p < key);
                previous = Some(key);
                ordered
                    && value.is_some()
                    && !self.base.contains_key(&key)
                    && !self.delta.contains_key(&key)
            })
        {
            self.apply_writes_in1063(writes, allocator);
            return;
        }
        let _phase = cfmd_allocator::AllocationPhase::start("fields1063_apply_writes");
        let _bulk = cfmd_allocator::AllocationPhase::start("fields1065_fresh_batch");
        let mut owners = Vec::with_capacity_in(writes.len(), allocator);
        let mut refs = Vec::new_in(allocator);
        let mut fields = Vec::with_capacity_in(writes.len(), allocator);
        for (key, value) in writes {
            let value = value.expect("certified fresh field");
            owners.push((key.1, key.0));
            value.visit_typed_entity_references(&mut |ty, id| refs.push((id, ty, key)));
            fields.push((key, Some(value.clone())));
        }
        add_field_incidence1065(
            &mut self.owner_coordinates,
            &mut self.entity_incidence,
            owners,
            refs,
            allocator,
        );
        self.len += fields.len();
        if self.delta.is_empty()
            && let Some(base) = Arc::get_mut(&mut self.base)
        {
            for (key, value) in fields {
                base.insert(key, value.unwrap());
            }
        } else {
            publish_field_additions1065(&mut self.delta, fields);
        }
    }

    pub fn retain(&mut self, mut keep: impl FnMut(&ModelFieldKey, &Value) -> bool) {
        let removed: Vec<_> = self
            .iter()
            .filter(|(k, v)| !keep(k, v))
            .map(|(k, _)| *k)
            .collect();
        for key in removed {
            self.remove(&key);
        }
    }

    #[must_use]
    pub fn iter(&self) -> ModelFieldsIter<'_> {
        if self.delta.is_empty() {
            ModelFieldsIter::Base(self.base.iter())
        } else {
            ModelFieldsIter::Merged {
                base: self.base.iter().peekable(),
                delta: self.delta.iter().peekable(),
            }
        }
    }

    pub fn keys(&self) -> impl Iterator<Item = &ModelFieldKey> {
        self.iter().map(|(k, _)| k)
    }

    pub fn values(&self) -> impl Iterator<Item = &Value> {
        self.iter().map(|(_, v)| v)
    }

    /// Exact extensional comparison. Shared immutable bases and shared delta
    /// pages certify equality without visiting their field coordinates.
    pub fn visit_exact_changes(
        &self,
        other: &Self,
        mut visit: impl FnMut(&ModelFieldKey, Option<&Value>, Option<&Value>),
    ) {
        if self.shares_storage_with(other) {
            return;
        }
        let _phase = cfmd_allocator::AllocationPhase::start("fields1062_exact_diff");
        if self.shares_base_with(other) {
            self.delta
                .visit_exact_changes(&other.delta, |key, before, after| {
                    let before = match before {
                        Some(patch) => patch.as_ref(),
                        None => self.base.get(key),
                    };
                    let after = match after {
                        Some(patch) => patch.as_ref(),
                        None => other.base.get(key),
                    };
                    if before != after {
                        visit(key, before, after);
                    }
                });
        } else {
            visit_union_field_values(self.iter(), other.iter(), visit);
        }
    }
}

fn visit_union_field_values<'a>(
    source: impl Iterator<Item = (&'a ModelFieldKey, &'a Value)>,
    target: impl Iterator<Item = (&'a ModelFieldKey, &'a Value)>,
    mut visit: impl FnMut(&'a ModelFieldKey, Option<&'a Value>, Option<&'a Value>),
) {
    let mut source = source.peekable();
    let mut target = target.peekable();
    loop {
        let (key, old, new) = match (source.peek(), target.peek()) {
            (Some((a, _)), Some((b, _))) => match a.cmp(b) {
                std::cmp::Ordering::Less => {
                    let (key, value) = source.next().expect("key examined");
                    (key, Some(value), None)
                }
                std::cmp::Ordering::Greater => {
                    let (key, value) = target.next().expect("key examined");
                    (key, None, Some(value))
                }
                std::cmp::Ordering::Equal => {
                    let (key, old) = source.next().expect("key examined");
                    let (_, new) = target.next().expect("key examined");
                    (key, Some(old), Some(new))
                }
            },
            (Some(_), None) => {
                let (key, value) = source.next().expect("key examined");
                (key, Some(value), None)
            }
            (None, Some(_)) => {
                let (key, value) = target.next().expect("key examined");
                (key, None, Some(value))
            }
            (None, None) => break,
        };
        if old != new {
            visit(key, old, new);
        }
    }
}

pub enum ModelFieldsIter<'a> {
    Base(std::collections::btree_map::Iter<'a, ModelFieldKey, Value>),
    Merged {
        base: std::iter::Peekable<std::collections::btree_map::Iter<'a, ModelFieldKey, Value>>,
        delta: std::iter::Peekable<
            kernel_persistent::PersistentOrdMapIter<'a, ModelFieldKey, Option<Value>>,
        >,
    },
}

impl<'a> Iterator for ModelFieldsIter<'a> {
    type Item = (&'a ModelFieldKey, &'a Value);

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Base(iter) => iter.next(),
            Self::Merged { base, delta } => loop {
                match (base.peek(), delta.peek()) {
                    (Some((left, _)), Some((right, _))) => match left.cmp(right) {
                        std::cmp::Ordering::Less => return base.next(),
                        std::cmp::Ordering::Greater => {
                            let (key, patch) = delta.next().expect("key examined");
                            if let Some(value) = patch {
                                return Some((key, value));
                            }
                        }
                        std::cmp::Ordering::Equal => {
                            base.next();
                            let (key, patch) = delta.next().expect("key examined");
                            if let Some(value) = patch {
                                return Some((key, value));
                            }
                        }
                    },
                    (Some(_), None) => return base.next(),
                    (None, Some(_)) => {
                        let (key, patch) = delta.next().expect("key examined");
                        if let Some(value) = patch {
                            return Some((key, value));
                        }
                    }
                    (None, None) => return None,
                }
            },
        }
    }
}

impl PartialEq for ModelFields {
    fn eq(&self, other: &Self) -> bool {
        if self.shares_storage_with(other) {
            return true;
        }
        if self.len != other.len {
            return false;
        }
        if self.shares_base_with(other) {
            let mut equal = true;
            self.visit_exact_changes(other, |_, _, _| equal = false);
            equal
        } else {
            self.iter().eq(other.iter())
        }
    }
}

impl Eq for ModelFields {}

impl Index<&ModelFieldKey> for ModelFields {
    type Output = Value;
    fn index(&self, key: &ModelFieldKey) -> &Value {
        self.get(key).expect("missing field coordinate")
    }
}

impl<'a> IntoIterator for &'a ModelFields {
    type Item = (&'a ModelFieldKey, &'a Value);
    type IntoIter = ModelFieldsIter<'a>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[cfg(test)]
mod cont443_model_field_reference_incidence_tests {
    use super::*;
    use kernel_types::EntityId;

    #[test]
    fn typed_reverse_incidence_keeps_same_numeric_id_in_distinct_namespaces() {
        let entity = EntityId::new(44_490);
        let owner = EntityId::new(44_491);
        let type_a = SemanticId::new(44_492);
        let type_b = SemanticId::new(44_493);
        let coord = (SemanticId::new(44_494), owner);
        let other_coord = (SemanticId::new(44_495), owner);
        let reference_a = Value::HistoricalEntityId {
            entity_type: type_a,
            id: entity,
        };
        let reference_b = Value::LiveEntityRef {
            entity_type: type_b,
            id: entity,
        };
        let both = Value::Seq(
            vec![
                reference_a.clone(),
                reference_a.clone(),
                reference_b.clone(),
                reference_b.clone(),
            ]
            .into(),
        );
        let mut fields = ModelFields::from(BTreeMap::from([
            (coord, both.clone()),
            (other_coord, reference_b.clone()),
        ]));
        assert_eq!(
            fields.typed_entity_reference_coordinate_count(type_a, entity),
            1
        );
        assert_eq!(
            fields.typed_entity_reference_coordinate_count(type_b, entity),
            2
        );
        assert_eq!(
            fields
                .typed_entity_reference_coordinates(type_a, entity)
                .copied()
                .collect::<Vec<_>>(),
            vec![coord]
        );
        assert_eq!(
            fields
                .typed_entity_reference_coordinates(type_b, entity)
                .copied()
                .collect::<Vec<_>>(),
            vec![coord, other_coord]
        );
        // The untyped projection is a UNION, not the sum (1+2): one field
        // coordinate may reference the same numeric ID under both types.
        assert_eq!(fields.entity_reference_coordinate_count(entity), 2);
        assert!(fields.contains_entity_reference(entity));
        let frozen = fields.clone();
        fields.insert(coord, reference_a);
        assert_eq!(
            fields.typed_entity_reference_coordinate_count(type_a, entity),
            1
        );
        assert_eq!(
            fields.typed_entity_reference_coordinate_count(type_b, entity),
            1
        );
        assert_eq!(fields.entity_reference_coordinate_count(entity), 2);
        fields.insert(coord, Value::I64(44));
        assert_eq!(
            fields.typed_entity_reference_coordinate_count(type_a, entity),
            0
        );
        assert_eq!(
            fields.typed_entity_reference_coordinate_count(type_b, entity),
            1
        );
        assert!(fields.contains_entity_reference(entity));
        assert_eq!(
            frozen.typed_entity_reference_coordinate_count(type_a, entity),
            1
        );
        assert_eq!(
            frozen.typed_entity_reference_coordinate_count(type_b, entity),
            2
        );
        // Exact typed rebuild from the same canonical field values.
        let rebuilt = ModelFields::from(
            fields
                .iter()
                .map(|(key, value)| (*key, value.clone()))
                .collect::<BTreeMap<_, _>>(),
        );
        assert_eq!(rebuilt, fields);
        assert_eq!(
            rebuilt.typed_entity_reference_coordinate_count(type_b, entity),
            1
        );
        fields.remove(&other_coord);
        assert_eq!(fields.entity_reference_coordinate_count(entity), 0);
        assert!(!fields.contains_entity_reference(entity));
        assert_eq!(frozen.entity_reference_coordinate_count(entity), 2);
        // Lifecycle membership is untyped: it must see *either* type.
        fields.insert(coord, reference_b);
        assert_eq!(
            fields.typed_entity_reference_coordinate_count(type_a, entity),
            0
        );
        assert!(fields.contains_entity_reference(entity));
        fields.retain(|_, _| false);
        assert!(!fields.contains_entity_reference(entity));
        assert_eq!(
            frozen.typed_entity_reference_coordinate_count(type_a, entity),
            1
        );
    }

    #[test]
    fn borrowed_nested_index_tracks_cow_mutations_and_rebuild_exactly() {
        let referenced = EntityId::new(44_301);
        let other = EntityId::new(44_302);
        let key = (SemanticId::new(44_303), other);
        let another = (SemanticId::new(44_304), other);
        let nested = Value::Map {
            key_equivalence: SemanticId::new(44_305),
            entries: vec![(
                Value::Option(Some(crate::PayloadBox::new(Value::LiveEntityRef {
                    entity_type: SemanticId::new(44_306),
                    id: referenced,
                }))),
                Value::Bag {
                    equivalence: SemanticId::new(44_307),
                    entries: vec![(
                        Value::HistoricalEntityId {
                            entity_type: SemanticId::new(44_306),
                            id: referenced,
                        },
                        4,
                    )]
                    .into(),
                },
            )]
            .into(),
        };
        let mut original = ModelFields::from(BTreeMap::from([(key, nested.clone())]));
        assert_eq!(original.entity_reference_coordinate_count(referenced), 1);
        assert_eq!(
            original
                .entity_reference_coordinates(referenced)
                .copied()
                .collect::<Vec<_>>(),
            vec![key]
        );
        let retained = original.clone();
        original.insert(another, Value::Seq(vec![nested.clone()].into()));
        assert_eq!(original.entity_reference_coordinate_count(referenced), 2);
        assert_eq!(retained.entity_reference_coordinate_count(referenced), 1);
        original.insert(key, Value::I64(22));
        assert_eq!(original.entity_reference_coordinate_count(referenced), 1);
        original.remove(&another);
        assert_eq!(original.entity_reference_coordinate_count(referenced), 0);
        assert_eq!(retained.entity_reference_coordinate_count(referenced), 1);
        original.insert(key, nested);
        assert_eq!(original.entity_reference_coordinate_count(referenced), 1);
        let rebuilt = ModelFields::from(
            original
                .iter()
                .map(|(k, v)| (*k, v.clone()))
                .collect::<BTreeMap<_, _>>(),
        );
        assert_eq!(rebuilt, original);
        assert_eq!(rebuilt.entity_reference_coordinate_count(referenced), 1);
        original.retain(|_, _| false);
        assert_eq!(original.entity_reference_coordinate_count(referenced), 0);
        assert_eq!(retained.entity_reference_coordinate_count(referenced), 1);
    }
}

#[cfg(test)]
mod cont451_owner_coordinate_tests {
    use super::*;
    use kernel_types::EntityId;

    #[test]
    fn sparse_owner_retraction_matches_independent_rebuild_and_source_immutability() {
        let ref_type = SemanticId::new(45_101);
        let target = EntityId::new(45_102);
        let mut expected = BTreeMap::<ModelFieldKey, Value>::new();
        for index in 0..2_048_u128 {
            let owner = EntityId::new(50_000 + index);
            expected.insert((SemanticId::new(51_001), owner), Value::I64(index as i64));
            expected.insert(
                (SemanticId::new(51_002), owner),
                Value::HistoricalEntityId {
                    entity_type: ref_type,
                    id: target,
                },
            );
        }
        let frozen = ModelFields::from(expected.clone());
        assert_eq!(frozen.len(), 4_096);
        assert_eq!(
            frozen.typed_entity_reference_coordinate_count(ref_type, target),
            2_048
        );
        let mut next = frozen.clone();
        for index in 0..32_u128 {
            let owner = EntityId::new(50_000 + index);
            let key = (SemanticId::new(51_001), owner);
            next.insert(key, Value::I64(-1));
            expected.insert(key, Value::I64(-1));
        }
        next.insert(
            (SemanticId::new(51_003), EntityId::new(50_013)),
            Value::I64(90),
        );
        expected.insert(
            (SemanticId::new(51_003), EntityId::new(50_013)),
            Value::I64(90),
        );
        next.remove(&(SemanticId::new(51_002), EntityId::new(50_025)));
        expected.remove(&(SemanticId::new(51_002), EntityId::new(50_025)));
        assert_eq!(next.owner_field_count(EntityId::new(50_013)), 3);
        assert_eq!(next.owner_field_count(EntityId::new(50_025)), 1);
        let removed_owners: BTreeSet<EntityId> = [
            EntityId::new(50_013),
            EntityId::new(50_025),
            EntityId::new(50_099),
            EntityId::new(999_999),
        ]
        .into_iter()
        .collect();
        expected.retain(|&(_, owner), _| !removed_owners.contains(&owner));
        assert_eq!(next.remove_owners(&removed_owners), 6);
        assert_eq!(next.remove_owners(&removed_owners), 0);
        assert!(next.iter().eq(expected.iter()));
        assert_eq!(next.len(), expected.len());
        for &owner in &removed_owners {
            assert_eq!(next.owner_field_count(owner), 0);
        }
        assert_eq!(next.owner_field_count(EntityId::new(50_100)), 2);
        assert_eq!(
            next.typed_entity_reference_coordinate_count(ref_type, target),
            2_045
        );
        assert_eq!(
            frozen.typed_entity_reference_coordinate_count(ref_type, target),
            2_048
        );
        assert_eq!(frozen.owner_field_count(EntityId::new(50_013)), 2);
        assert!(
            frozen
                .get(&(SemanticId::new(51_002), EntityId::new(50_025)))
                .is_some()
        );
        let rebuilt = ModelFields::from(expected);
        assert_eq!(next, rebuilt);
        assert_eq!(
            next.owner_field_count(EntityId::new(50_100)),
            rebuilt.owner_field_count(EntityId::new(50_100))
        );
    }

    #[test]
    fn cont1065_fresh_batch_matches_scalar_across_pinned_bases_and_domains() {
        let field = |i: u128| SemanticId::new(106510 + i);
        let owner = |i: u128| EntityId::new(100 + i);
        let value = |i: u128| {
            Value::Seq(
                vec![
                    Value::LiveEntityRef {
                        entity_type: field(10 + i % 2),
                        id: EntityId::new(i % 17),
                    },
                    Value::HistoricalEntityId {
                        entity_type: field(10 + i % 2),
                        id: EntityId::new(i % 17),
                    },
                    Value::HistoricalEntityId {
                        entity_type: field(11 + i % 2),
                        id: EntityId::new(i % 17),
                    },
                ]
                .into(),
            )
        };
        let mut actual = ModelFields::default();
        let mut scalar = ModelFields::default();
        for batch in 0..8u128 {
            let pinned = actual.clone();
            let before = scalar
                .iter()
                .map(|(k, v)| (*k, v.clone()))
                .collect::<BTreeMap<_, _>>();
            let mut writes = BTreeMap::new();
            for i in 0..128u128 {
                let n = batch * 128 + i;
                writes.insert((field(1), owner(n)), Some(value(n)));
                writes.insert((field(2), owner(n)), Some(value(n + 5)));
                writes.insert((field(3), owner(i)), Some(Value::I64(n as i64)));
            }
            // First batch and all later new-coordinate-only batches reach
            // sorted bulk; mixed existing coordinates exercise general writes.
            if batch % 2 == 0 {
                writes.retain(|k, _| !scalar.contains_key(k));
                actual.apply_canonical_writes_in1065(
                    writes.iter().map(|(k, v)| (*k, v.as_ref())),
                    cfmd_allocator::MetadataAllocation,
                );
            } else {
                actual.apply_canonical_writes_in1065(
                    writes.iter().map(|(k, v)| (*k, v.as_ref())),
                    cfmd_allocator::HistoryScratchAllocation,
                );
            }
            for (k, v) in writes {
                scalar.insert(k, v.unwrap());
            }
            assert!(actual.iter().eq(scalar.iter()));
            assert_eq!(actual.owner_coordinates, scalar.owner_coordinates);
            assert_eq!(actual.entity_incidence, scalar.entity_incidence);
            assert!(pinned.iter().eq(before.iter()));
            let cold = ModelFields::from(
                scalar
                    .iter()
                    .map(|(k, v)| (*k, v.clone()))
                    .collect::<BTreeMap<_, _>>(),
            );
            assert_eq!(cold.entity_incidence, scalar.entity_incidence);
            assert_eq!(cold.owner_coordinates, scalar.owner_coordinates);
        }
        let key = (field(1), owner(1));
        let original = scalar.get(&key).unwrap().clone();
        let v = Value::I64(12);
        let writes = (0..64)
            .map(|i| (key, if i % 2 == 0 { Some(&v) } else { None }))
            .chain(std::iter::once((key, Some(&original))))
            .collect::<Vec<_>>();
        actual.apply_canonical_writes_in1065(
            writes.iter().copied(),
            cfmd_allocator::HistoryScratchAllocation,
        );
        for (k, v) in writes {
            if let Some(v) = v {
                scalar.insert(k, v.clone());
            } else {
                scalar.remove(&k);
            }
        }
        assert!(actual.iter().eq(scalar.iter()));
        assert_eq!(actual.owner_coordinates, scalar.owner_coordinates);
        assert_eq!(actual.entity_incidence, scalar.entity_incidence);
    }

    #[test]
    fn cont1065_inline_incidence_promotes_and_demotes_without_snapshot_mutation() {
        let ty = SemanticId::new(106501);
        let other_ty = SemanticId::new(106502);
        let id = EntityId::new(17);
        let owner = EntityId::new(18);
        let coordinate = |i: u128| (SemanticId::new(20 + i), owner);
        let value = |t| Value::LiveEntityRef { entity_type: t, id };
        let mut actual = ModelFields::default();
        let mut expected = BTreeMap::new();
        for i in 0..6 {
            let v = value(if i == 5 { other_ty } else { ty });
            actual.insert(coordinate(i), v.clone());
            expected.insert(coordinate(i), v);
            let rebuild = ModelFields::from(expected.clone());
            assert_eq!(actual.owner_coordinates, rebuild.owner_coordinates);
            assert_eq!(actual.entity_incidence, rebuild.entity_incidence);
        }
        let pinned = actual.clone();
        let original = expected.clone();
        for i in (0..6).rev() {
            actual.remove(&coordinate(i));
            expected.remove(&coordinate(i));
            let rebuild = ModelFields::from(expected.clone());
            assert_eq!(actual.owner_coordinates, rebuild.owner_coordinates);
            assert_eq!(actual.entity_incidence, rebuild.entity_incidence);
            assert!(pinned.iter().eq(original.iter()));
        }
        assert!(actual.is_empty());
        assert!(!actual.contains_entity_reference(id));
    }

    #[test]
    fn cont1063_field_write_stream_preserves_exact_nested_incidence() {
        let key = |i: u128| (SemanticId::new(106300 + i % 4), EntityId::new(1 + i / 4));
        let value = |i: u128| {
            Value::Seq(
                vec![
                    Value::LiveEntityRef {
                        entity_type: SemanticId::new(7 + i % 3),
                        id: EntityId::new(10 + i % 5),
                    },
                    Value::HistoricalEntityId {
                        entity_type: SemanticId::new(8 + i % 3),
                        id: EntityId::new(10 + i % 5),
                    },
                    Value::HistoricalEntityId {
                        entity_type: SemanticId::new(8 + i % 3),
                        id: EntityId::new(10 + i % 5),
                    },
                ]
                .into(),
            )
        };
        let baseline: BTreeMap<_, _> = (0..256).map(|i| (key(i), value(i))).collect();
        let pinned = ModelFields::from(baseline.clone());
        let mut actual = pinned.clone();
        let mut scalar = pinned.clone();
        let mut oracle = baseline.clone();
        let mut rng = 1063u64;
        for step in 0..64 {
            let writes: Vec<_> = (0..32)
                .map(|j| {
                    rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
                    let k = key((rng % 384) as u128);
                    let v = match (j + step) % 4 {
                        0 => None,
                        1 => Some(Value::I64(j)),
                        _ => Some(value((rng >> 13) as u128)),
                    };
                    (k, v)
                })
                .collect();
            if step % 2 == 0 {
                actual.apply_writes1063(writes.iter().map(|(k, v)| (*k, v.as_ref())));
            } else {
                actual.apply_writes_in1063(
                    writes.iter().map(|(k, v)| (*k, v.as_ref())),
                    cfmd_allocator::HistoryScratchAllocation,
                );
            }
            for (k, v) in writes {
                if let Some(v) = v {
                    scalar.insert(k, v.clone());
                    oracle.insert(k, v);
                } else {
                    scalar.remove(&k);
                    oracle.remove(&k);
                }
            }
            let rebuilt = ModelFields::from(oracle.clone());
            assert!(actual.iter().eq(oracle.iter()));
            assert_eq!(actual.len(), oracle.len());
            assert_eq!(actual, scalar);
            assert_eq!(actual.owner_coordinates, rebuilt.owner_coordinates);
            assert_eq!(actual.entity_incidence, rebuilt.entity_incidence);
            assert!(pinned.iter().eq(baseline.iter()));
        }
    }

    #[test]
    fn cont1062_exact_field_delta_skips_shared_pages_and_preserves_tombstones() {
        let field = SemanticId::new(106201);
        let coordinate = |i: u128| (field, EntityId::new(i + 1));
        let base_values = (0..256)
            .map(|i| (coordinate(i), Value::I64(i as i64)))
            .collect::<BTreeMap<_, _>>();
        let base = ModelFields::from(base_values);
        let mut retained = base.clone();
        for i in 256..8192 {
            retained.insert(coordinate(i), Value::I64(i as i64));
        }
        for i in 0..64 {
            retained.insert(coordinate(i), Value::I64(-(i as i64) - 1));
        }
        for i in 64..96 {
            retained.remove(&coordinate(i));
        }
        let old = retained.clone();
        let mut target = retained.clone();
        let mut expected = old
            .iter()
            .map(|(k, v)| (*k, v.clone()))
            .collect::<BTreeMap<_, _>>();
        let oracle = |a: &ModelFields,
                      b: &ModelFields,
                      a_values: &BTreeMap<ModelFieldKey, Value>,
                      b_values: &BTreeMap<ModelFieldKey, Value>| {
            let keys = a_values
                .keys()
                .chain(b_values.keys())
                .copied()
                .collect::<BTreeSet<_>>();
            let desired = keys
                .into_iter()
                .filter_map(|k| {
                    let a = a_values.get(&k);
                    let b = b_values.get(&k);
                    (a != b).then(|| (k, a.cloned(), b.cloned()))
                })
                .collect::<Vec<_>>();
            let mut got = Vec::new();
            a.visit_exact_changes(b, |k, x, y| got.push((*k, x.cloned(), y.cloned())));
            assert_eq!(got, desired);
        };
        let mut rng = 1062u64;
        let old_values = expected.clone();
        for step in 0..256 {
            rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
            let i = if step < 96 {
                step
            } else {
                (rng % 9000) as u128
            };
            let key = coordinate(i);
            match step % 4 {
                0 => {
                    target.remove(&key);
                    expected.remove(&key);
                }
                1 => {
                    let value = Value::I64(i as i64);
                    target.insert(key, value.clone());
                    expected.insert(key, value);
                }
                2 => {
                    let value = Value::F64Bits(rng);
                    target.insert(key, value.clone());
                    expected.insert(key, value);
                }
                _ => {
                    let value = Value::I64(-(i as i64) - 1);
                    target.insert(key, value.clone());
                    expected.insert(key, value);
                }
            }
            if step % 17 == 0 {
                assert!(old.shares_base_with(&target));
                oracle(&old, &target, &old_values, &expected);
                oracle(&target, &old, &expected, &old_values);
            }
        }
        let rebuilt = ModelFields::from(expected.clone());
        oracle(&target, &rebuilt, &expected, &expected);
        oracle(&old, &rebuilt, &old_values, &expected);
        assert!(old.iter().eq(old_values.iter()));
        assert!(target.iter().eq(expected.iter()));
        assert_eq!(old.owner_field_count(EntityId::new(65)), 0);
        assert_eq!(base.owner_field_count(EntityId::new(65)), 1);
    }

    #[test]
    fn owner_index_handles_first_write_last_delete_and_reinsertion() {
        let owner = EntityId::new(80_101);
        let field = SemanticId::new(80_102);
        let mut fields = ModelFields::default();
        assert_eq!(fields.owner_field_count(owner), 0);
        fields.insert((field, owner), Value::I64(1));
        fields.insert((field, owner), Value::I64(2));
        assert_eq!(fields.owner_field_count(owner), 1);
        let old = fields.clone();
        assert_eq!(fields.remove_owners(&[owner].into_iter().collect()), 1);
        assert_eq!(fields.owner_field_count(owner), 0);
        assert_eq!(old.owner_field_count(owner), 1);
        fields.insert((field, owner), Value::I64(3));
        assert_eq!(fields.owner_field_count(owner), 1);
        assert_eq!(fields.remove(&(field, owner)), Some(Value::I64(3)));
        assert_eq!(fields.owner_field_count(owner), 0);
    }
}

#[cfg(test)]
mod pass643_append_certificate_tests {
    use super::*;

    #[test]
    fn long_immutable_prefix_certifies_only_exact_suffix() {
        let source = SharedRelationRows::from(
            (0..20_000)
                .map(|value| vec![Value::I64(value)])
                .collect::<Vec<_>>(),
        );
        let expected = vec![vec![Value::I64(20_001)]];
        let next = source.append_persistent(expected.clone());
        assert!(next.certifies_appended_rows_from(&source, &expected));
        assert!(!next.certifies_appended_rows_from(&source, &[vec![Value::I64(20_002)]]));
        assert!(!next.certifies_appended_rows_from(&source, &[]));
    }

    #[test]
    fn immutable_base_certifies_exact_bag_suffix_and_never_accepts_replacement_or_delete() {
        let symbols = ["a", "A", "b"];
        for old_len in 0..=4_u32 {
            for suffix_len in 0..=3_u32 {
                for mut old_code in 0..3_usize.pow(old_len) {
                    let old = (0..old_len)
                        .map(|_| {
                            let index = old_code % symbols.len();
                            old_code /= symbols.len();
                            vec![Value::Text(symbols[index].into())]
                        })
                        .collect::<Vec<_>>();
                    let source = SharedRelationRows::from(old.clone());
                    for mut suffix_code in 0..3_usize.pow(suffix_len) {
                        let appended = (0..suffix_len)
                            .map(|_| {
                                let index = suffix_code % symbols.len();
                                suffix_code /= symbols.len();
                                vec![Value::Text(symbols[index].into())]
                            })
                            .collect::<Vec<_>>();
                        let next = source.append_persistent(appended.clone());
                        assert_eq!(
                            next.certified_appended_suffix_from(&source),
                            Some(appended.clone())
                        );
                        assert!(next.certifies_appended_rows_from(&source, &appended));
                        assert!(
                            !next.certifies_appended_rows_from(&source, &[vec![Value::I64(77)]])
                        );
                        let mut full = old.clone();
                        full.extend(appended);
                        assert_eq!(next.materialize_owned(), full);
                        let independently_built = SharedRelationRows::from(full);
                        assert!(
                            independently_built
                                .certified_appended_suffix_from(&source)
                                .is_none()
                        );
                        if !old.is_empty() {
                            let removed = source.patch_persistent(&[0], Vec::new()).unwrap();
                            assert!(removed.certified_appended_suffix_from(&source).is_none());
                        }
                        assert!(next.certified_appended_suffix_from(&next).is_none());
                    }
                }
            }
        }
    }
}

#[test]
fn cont1698_fresh_rewrite_rows_transfer_the_same_backing() {
    let source_rows = vec![vec![Value::I64(13)], vec![Value::I64(27)]];
    let outer = source_rows.as_ptr();
    let first = source_rows[0].as_ptr();
    let fresh = SharedRelationRows::from(source_rows);
    let same = fresh.into_fresh_materialized_rows1698().unwrap();
    assert_eq!(same.as_ptr(), outer);
    assert_eq!(same[0].as_ptr(), first);
    let original = SharedRelationRows::from(same);
    assert!(
        original
            .clone()
            .into_fresh_materialized_rows1698()
            .is_none()
    );
    assert_eq!(original.iter().next(), Some(&vec![Value::I64(13)]));
    assert_eq!(
        original
            .into_fresh_materialized_rows1698()
            .unwrap()
            .as_ptr(),
        outer
    );
}
