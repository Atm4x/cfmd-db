use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use cfmd_allocator::{AllocationPhase, MetadataAllocation, PersistentAllocation};
use kernel_identity::{DenseEntityIds, LocalEntityId};
use kernel_persistent::{PersistentOrdMap, PersistentOrdSet};
use kernel_types::{EntityId, SemanticId, StableRowHandle};

use crate::{FiniteModel, Value};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LiveRefConsumers {
    fields: BTreeSet<(SemanticId, EntityId)>,
    relation_rows: BTreeMap<SemanticId, BTreeSet<usize>>,
}

impl LiveRefConsumers {
    #[must_use]
    pub fn fields(&self) -> &BTreeSet<(SemanticId, EntityId)> {
        &self.fields
    }
    #[must_use]
    pub fn relation_rows(&self) -> &BTreeMap<SemanticId, BTreeSet<usize>> {
        &self.relation_rows
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LiveRefSensitivityIndex {
    pub(super) field_by_target:
        PersistentOrdMap<LocalEntityId, PersistentOrdSet<(SemanticId, EntityId)>>,
    pub(super) field_unresolved:
        PersistentOrdMap<EntityId, PersistentOrdSet<(SemanticId, EntityId)>>,
    pub(super) relations: BTreeMap<SemanticId, Arc<RelationLiveRefSensitivity>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum RelationRefTarget {
    Dense(LocalEntityId),
    Unresolved(EntityId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum RelationRowToken {
    Stable(StableRowHandle),
    Base(usize),
    Tail(u64),
}

/// The native B1 order root supplies identity membership and rank without a second catalog.
pub trait NativeRelationOrder1117: std::fmt::Debug + Send + Sync {
    fn len(&self) -> usize;
    fn handle_at(&self, rank: usize) -> Option<StableRowHandle>;
    fn rank_of(&self, handle: StableRowHandle) -> Option<usize>;
}

#[derive(Debug, Clone)]
pub struct PinnedRelationOrder1117(pub Arc<dyn NativeRelationOrder1117>);
impl PartialEq for PinnedRelationOrder1117 {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl Eq for PinnedRelationOrder1117 {}

/// Compact reconstructible reverse-reference authority for one relation.
///
/// Native rows use stable B1 handles and the shared immutable order authority.
/// Base/Tail belongs only to the independent finite model.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct RelationLiveRefSensitivity {
    pub(super) by_target: PersistentOrdMap<LocalEntityId, PersistentOrdSet<RelationRowToken>>,
    pub(super) unresolved: PersistentOrdMap<EntityId, PersistentOrdSet<RelationRowToken>>,
    row_targets:
        PersistentOrdMap<RelationRowToken, Arc<Vec<RelationRefTarget, PersistentAllocation>>>,
    native_order: Option<PinnedRelationOrder1117>,
    base_len: usize,
    removed_base_positions: PersistentOrdSet<usize>,
    active_tail: PersistentOrdSet<u64>,
    next_tail: u64,
}

impl RelationLiveRefSensitivity {
    fn collect_targets<A: std::alloc::Allocator>(
        row: &[Value],
        ids: &DenseEntityIds,
        targets: &mut Vec<RelationRefTarget, A>,
    ) {
        targets.clear();
        for value in row {
            value.visit_live_refs(&mut |target| {
                targets.push(ids.local(target).map_or(
                    RelationRefTarget::Unresolved(target),
                    RelationRefTarget::Dense,
                ))
            });
        }
        targets.sort_unstable();
        targets.dedup();
    }

    fn insert_reverse(&mut self, token: RelationRowToken, targets: &[RelationRefTarget]) {
        for target in targets {
            match *target {
                RelationRefTarget::Dense(target) => {
                    if let Some(tokens) = self.by_target.get_mut(&target) {
                        tokens.insert(token);
                    } else {
                        let mut tokens = PersistentOrdSet::default();
                        tokens.insert(token);
                        self.by_target.insert(target, tokens);
                    }
                }
                RelationRefTarget::Unresolved(target) => {
                    if let Some(tokens) = self.unresolved.get_mut(&target) {
                        tokens.insert(token);
                    } else {
                        let mut tokens = PersistentOrdSet::default();
                        tokens.insert(token);
                        self.unresolved.insert(target, tokens);
                    }
                }
            }
        }
    }

    #[cfg(test)]
    fn remove_reverse(&mut self, token: RelationRowToken, targets: &[RelationRefTarget]) {
        for target in targets {
            match *target {
                RelationRefTarget::Dense(target) => {
                    let remove_key = self.by_target.get_mut(&target).is_some_and(|tokens| {
                        tokens.remove(&token);
                        tokens.is_empty()
                    });
                    if remove_key {
                        self.by_target.remove(&target);
                    }
                }
                RelationRefTarget::Unresolved(target) => {
                    let remove_key = self.unresolved.get_mut(&target).is_some_and(|tokens| {
                        tokens.remove(&token);
                        tokens.is_empty()
                    });
                    if remove_key {
                        self.unresolved.remove(&target);
                    }
                }
            }
        }
    }

    fn install_targets_with_scratch1059(
        &mut self,
        token: RelationRowToken,
        row: &[Value],
        ids: &DenseEntityIds,
        scratch: &mut Vec<RelationRefTarget, MetadataAllocation>,
    ) {
        Self::collect_targets(row, ids, scratch);
        if scratch.is_empty() {
            return;
        }
        self.insert_reverse(token, scratch);
        let mut retained = Vec::with_capacity_in(scratch.len(), PersistentAllocation);
        retained.extend_from_slice(scratch);
        self.row_targets.insert(token, Arc::new(retained));
    }
    #[cfg(test)]
    fn install_targets(&mut self, token: RelationRowToken, row: &[Value], ids: &DenseEntityIds) {
        self.install_targets_with_scratch1059(
            token,
            row,
            ids,
            &mut Vec::new_in(MetadataAllocation),
        );
    }

    fn len(&self) -> usize {
        if let Some(order) = &self.native_order {
            return order.0.len();
        }
        self.base_len
            .saturating_sub(self.removed_base_positions.len())
            .saturating_add(self.active_tail.len())
    }

    fn base_position_for_survivor_rank(&self, rank: usize) -> Option<usize> {
        let survivors = self
            .base_len
            .saturating_sub(self.removed_base_positions.len());
        if rank >= survivors {
            return None;
        }
        let mut low = rank;
        let mut high = self.base_len;
        while low < high {
            let mid = low + (high - low) / 2;
            let removed_through = self.removed_base_positions.rank_before(&mid)
                + usize::from(self.removed_base_positions.contains(&mid));
            let survivors_through = mid.saturating_add(1).saturating_sub(removed_through);
            if survivors_through > rank {
                high = mid;
            } else {
                low = mid.saturating_add(1);
            }
        }
        (low < self.base_len && !self.removed_base_positions.contains(&low)).then_some(low)
    }

    fn token_at_rank(&self, rank: usize) -> Option<RelationRowToken> {
        if let Some(order) = &self.native_order {
            return order.0.handle_at(rank).map(RelationRowToken::Stable);
        }
        let base_survivors = self
            .base_len
            .saturating_sub(self.removed_base_positions.len());
        if rank < base_survivors {
            self.base_position_for_survivor_rank(rank)
                .map(RelationRowToken::Base)
        } else {
            self.active_tail
                .value_at_rank(rank - base_survivors)
                .copied()
                .map(RelationRowToken::Tail)
        }
    }

    fn current_rank(&self, token: RelationRowToken) -> Option<usize> {
        match token {
            RelationRowToken::Stable(handle) => self.native_order.as_ref()?.0.rank_of(handle),
            RelationRowToken::Base(position) => (position < self.base_len
                && !self.removed_base_positions.contains(&position))
            .then(|| position.saturating_sub(self.removed_base_positions.rank_before(&position))),
            RelationRowToken::Tail(token) => self.active_tail.rank_of(&token).map(|rank| {
                self.base_len
                    .saturating_sub(self.removed_base_positions.len())
                    .saturating_add(rank)
            }),
        }
    }

    #[cfg(test)]
    fn remove_row_at(&mut self, position: usize) -> Option<()> {
        let token = self.token_at_rank(position)?;
        match token {
            RelationRowToken::Stable(_) => return None,
            RelationRowToken::Base(position) => {
                self.removed_base_positions.insert(position);
            }
            RelationRowToken::Tail(token) => {
                self.active_tail.remove(&token);
            }
        }
        if let Some(targets) = self.row_targets.remove(&token) {
            self.remove_reverse(token, targets.as_ref());
        }
        Some(())
    }

    fn append_rows<'a>(
        &mut self,
        rows: impl Iterator<Item = &'a [Value]>,
        count: usize,
        ids: &DenseEntityIds,
    ) -> Option<()> {
        let count = u64::try_from(count).ok()?;
        let end = self.next_tail.checked_add(count)?;
        if count == 0 {
            return Some(());
        }
        if !self
            .active_tail
            .append_disjoint_range1059(self.next_tail..end)
        {
            return None;
        }
        let mut scratch = Vec::new_in(MetadataAllocation);
        for (token, row) in (self.next_tail..end).zip(rows) {
            self.install_targets_with_scratch1059(
                RelationRowToken::Tail(token),
                row,
                ids,
                &mut scratch,
            );
        }
        self.next_tail = end;
        Some(())
    }

    fn apply_delta(
        &self,
        removed_positions: &[usize],
        inserted: &[Vec<Value>],
        ids: &DenseEntityIds,
    ) -> Option<Self> {
        self.apply_finite_delta1052(removed_positions, inserted, &[], ids)
    }

    /// Exact source-token edits. Unchanged targets never touch persistent support.
    fn apply_finite_delta1052(
        &self,
        removed: &[usize],
        inserted: &[Vec<Value>],
        replacements: &[(usize, usize)],
        ids: &DenseEntityIds,
    ) -> Option<Self> {
        let _phase = AllocationPhase::start("refs1059_relation_delta");
        if self.native_order.is_some() {
            return None;
        }
        if removed.windows(2).any(|p| p[0] >= p[1])
            || removed.last().is_some_and(|p| *p >= self.len())
        {
            return None;
        }
        let mut position_scratch = Vec::new_in(MetadataAllocation);
        let mut insertion_scratch = Vec::new_in(MetadataAllocation);
        let (by_position, by_insertion) = if replacements.len() <= 1 {
            (replacements, replacements)
        } else {
            position_scratch.extend_from_slice(replacements);
            position_scratch.sort_unstable();
            insertion_scratch.extend_from_slice(replacements);
            insertion_scratch.sort_unstable_by_key(|p| p.1);
            (position_scratch.as_slice(), insertion_scratch.as_slice())
        };
        if by_position.windows(2).any(|p| p[0].0 == p[1].0)
            || by_insertion.windows(2).any(|p| p[0].1 == p[1].1)
            || by_position
                .iter()
                .any(|&(p, i)| removed.binary_search(&p).is_err() || i >= inserted.len())
        {
            return None;
        }
        if removed.len() == 1 && inserted.len() == 1 && replacements.len() == 1 {
            let token = self.token_at_rank(removed[0])?;
            if !self.row_targets.contains_key(&token)
                && !inserted[0].iter().any(Value::contains_live_ref)
            {
                return Some(self.clone());
            }
        }
        let appended = inserted.len().checked_sub(replacements.len())?;
        let end = self.next_tail.checked_add(u64::try_from(appended).ok()?)?;
        let mut next = self.clone();
        let mut dense = Vec::new_in(MetadataAllocation);
        let mut unresolved = Vec::new_in(MetadataAllocation);
        let mut targets = Vec::new_in(MetadataAllocation);
        let mut base_removals = Vec::new_in(MetadataAllocation);
        let mut tail_removals = Vec::new_in(MetadataAllocation);
        let mut emit = |target, token, present| match target {
            RelationRefTarget::Dense(key) => dense.push((key, token, present)),
            RelationRefTarget::Unresolved(key) => unresolved.push((key, token, present)),
        };
        let mut update = |token: RelationRowToken, row: Option<&[Value]>| {
            targets.clear();
            if let Some(row) = row {
                Self::collect_targets(row, ids, &mut targets);
            }
            let old = self
                .row_targets
                .get(&token)
                .map_or(&[][..], |t| t.as_slice());
            if old == targets.as_slice() {
                return;
            }
            for &target in old {
                if targets.binary_search(&target).is_err() {
                    emit(target, token, false);
                }
            }
            for &target in &targets {
                if old.binary_search(&target).is_err() {
                    emit(target, token, true);
                }
            }
            if targets.is_empty() {
                next.row_targets.remove(&token);
            } else {
                let mut v = Vec::with_capacity_in(targets.len(), PersistentAllocation);
                v.extend_from_slice(&targets);
                next.row_targets.insert(token, Arc::new(v));
            }
        };
        for &position in removed {
            let token = self.token_at_rank(position)?;
            if let Ok(index) = by_position.binary_search_by_key(&position, |p| p.0) {
                update(token, Some(&inserted[by_position[index].1]));
            } else {
                update(token, None);
                match token {
                    RelationRowToken::Stable(_) => return None,
                    RelationRowToken::Base(p) => base_removals.push((p, true)),
                    RelationRowToken::Tail(t) => tail_removals.push(t),
                }
            }
        }
        let mut token = self.next_tail;
        for (i, row) in inserted.iter().enumerate() {
            if by_insertion.binary_search_by_key(&i, |p| p.1).is_ok() {
                continue;
            }
            update(RelationRowToken::Tail(token), Some(row));
            token += 1;
        }
        if token != end {
            return None;
        }
        // Source ranks are increasing, so these token subsequences are sorted.
        if !next.removed_base_positions.apply_sorted_membership_by1059(
            &base_removals,
            |p| &p.0,
            |p| p.1,
        ) || !next
            .active_tail
            .apply_sorted_membership_by1059(&tail_removals, |p| p, |_| false)
            || !next
                .active_tail
                .append_disjoint_range1059(self.next_tail..end)
        {
            return None;
        }
        next.next_tail = end;
        // The candidate owns a private COW root. Grouping by target touches the
        // outer map once per changed support, without rebuilding scattered pages.
        Self::patch(&mut next.by_target, &mut dense)?;
        Self::patch(&mut next.unresolved, &mut unresolved)?;
        Some(next)
    }

    fn patch<K: Ord + Clone>(
        map: &mut PersistentOrdMap<K, PersistentOrdSet<RelationRowToken>>,
        edits: &mut [(K, RelationRowToken, bool)],
    ) -> Option<()> {
        edits.sort_unstable();
        for group in edits.chunk_by(|a, b| a.0 == b.0) {
            let key = &group[0].0;
            if let Some(set) = map.get_mut(key) {
                if !set.apply_sorted_membership_by1059(group, |p| &p.1, |p| p.2) {
                    return None;
                }
                if set.is_empty() {
                    map.remove(key);
                }
            } else {
                let mut set = PersistentOrdSet::default();
                if !set.apply_sorted_membership_by1059(group, |p| &p.1, |p| p.2) {
                    return None;
                }
                map.insert(key.clone(), set);
            }
        }
        Some(())
    }
    fn apply_native_delta1117(
        &self,
        removed: &[usize],
        inserted: &[Vec<Value>],
        handles: &[StableRowHandle],
        replacements: &[(usize, usize)],
        target: PinnedRelationOrder1117,
        ids: &DenseEntityIds,
    ) -> Option<Self> {
        let _phase = AllocationPhase::start("refs1117_native_delta");
        let source = &self.native_order.as_ref()?.0;
        if inserted.len() != handles.len()
            || removed.windows(2).any(|p| p[0] >= p[1])
            || source
                .len()
                .checked_sub(removed.len())?
                .checked_add(inserted.len())?
                != target.0.len()
        {
            return None;
        }
        let mut old = Vec::with_capacity_in(removed.len(), MetadataAllocation);
        for &rank in removed {
            old.push((source.handle_at(rank)?, rank));
        }
        old.sort_unstable();
        let mut incoming = Vec::with_capacity_in(handles.len(), MetadataAllocation);
        incoming.extend(handles.iter().copied().enumerate().map(|(i, h)| (h, i)));
        incoming.sort_unstable();
        if incoming.windows(2).any(|p| p[0].0 == p[1].0) {
            return None;
        }
        let mut actual_replacements = Vec::new_in(MetadataAllocation);
        for &(handle, rank) in &old {
            let replacement = incoming.binary_search_by_key(&handle, |p| p.0).ok();
            if target.0.rank_of(handle).is_some() != replacement.is_some() {
                return None;
            }
            if let Some(i) = replacement {
                actual_replacements.push((rank, incoming[i].1));
            }
        }
        actual_replacements.sort_unstable();
        let mut claimed = Vec::new_in(MetadataAllocation);
        claimed.extend_from_slice(replacements);
        claimed.sort_unstable();
        if claimed != actual_replacements {
            return None;
        }
        for &(handle, _) in &incoming {
            if target.0.rank_of(handle).is_none()
                || (source.rank_of(handle).is_some()
                    != old.binary_search_by_key(&handle, |p| p.0).is_ok())
            {
                return None;
            }
        }
        let mut next = self.clone();
        next.native_order = Some(target);
        let mut dense = Vec::new_in(MetadataAllocation);
        let mut unresolved = Vec::new_in(MetadataAllocation);
        let mut targets = Vec::new_in(MetadataAllocation);
        let mut emit = |target, token, present| match target {
            RelationRefTarget::Dense(key) => dense.push((key, token, present)),
            RelationRefTarget::Unresolved(key) => unresolved.push((key, token, present)),
        };
        let mut update = |handle, row: Option<&[Value]>| {
            let token = RelationRowToken::Stable(handle);
            targets.clear();
            if let Some(row) = row {
                Self::collect_targets(row, ids, &mut targets);
            }
            let old = self
                .row_targets
                .get(&token)
                .map_or(&[][..], |t| t.as_slice());
            if old == targets.as_slice() {
                return;
            }
            for &t in old {
                if targets.binary_search(&t).is_err() {
                    emit(t, token, false);
                }
            }
            for &t in &targets {
                if old.binary_search(&t).is_err() {
                    emit(t, token, true);
                }
            }
            if targets.is_empty() {
                next.row_targets.remove(&token);
            } else {
                let mut v = Vec::with_capacity_in(targets.len(), PersistentAllocation);
                v.extend_from_slice(&targets);
                next.row_targets.insert(token, Arc::new(v));
            }
        };
        for &(handle, _) in &old {
            if incoming.binary_search_by_key(&handle, |p| p.0).is_err() {
                update(handle, None);
            }
        }
        for (&handle, row) in handles.iter().zip(inserted) {
            update(handle, Some(row));
        }
        Self::patch(&mut next.by_target, &mut dense)?;
        Self::patch(&mut next.unresolved, &mut unresolved)?;
        Some(next)
    }

    #[cfg(test)]
    fn apply_scalar_oracle1059(
        &self,
        removed: &[usize],
        inserted: &[Vec<Value>],
        replacements: &[(usize, usize)],
        ids: &DenseEntityIds,
    ) -> Option<Self> {
        if removed.windows(2).any(|p| p[0] >= p[1])
            || removed.last().is_some_and(|p| *p >= self.len())
        {
            return None;
        }
        let mut replaced_positions = BTreeSet::new();
        let mut replaced_insertions = BTreeSet::new();
        let mut next = self.clone();
        for &(position, insertion) in replacements {
            if removed.binary_search(&position).is_err()
                || !replaced_positions.insert(position)
                || !replaced_insertions.insert(insertion)
            {
                return None;
            }
            let token = self.token_at_rank(position)?;
            let row = inserted.get(insertion)?;
            if let Some(targets) = next.row_targets.remove(&token) {
                next.remove_reverse(token, targets.as_ref());
            }
            next.install_targets(token, row, ids);
        }
        for &position in removed.iter().rev() {
            if !replaced_positions.contains(&position) {
                next.remove_row_at(position)?;
            }
        }
        next.append_rows(
            inserted.iter().enumerate().filter_map(|(i, row)| {
                (!replaced_insertions.contains(&i)).then_some(row.as_slice())
            }),
            inserted.len().checked_sub(replaced_insertions.len())?,
            ids,
        )?;
        Some(next)
    }

    pub(super) fn row_positions(
        &self,
        tokens: &PersistentOrdSet<RelationRowToken>,
    ) -> BTreeSet<usize> {
        tokens
            .iter()
            .filter_map(|token| self.current_rank(*token))
            .collect()
    }
}

impl LiveRefSensitivityIndex {
    /// Compares the observable reverse-reference supports, not the internal
    /// Base/Tail row-token encoding, which can differ after legal compaction.
    #[must_use]
    pub fn observationally_equivalent832(&self, other: &Self, ids: &DenseEntityIds) -> bool {
        for index in 0..ids.len() {
            let Some(external) = ids.external_at(index) else {
                return false;
            };
            let Some(local) = ids.local(external) else {
                return false;
            };
            if self.consumers(local) != other.consumers(local) {
                return false;
            }
        }
        let mut unresolved = BTreeSet::new();
        for (&target, _) in self
            .field_unresolved
            .iter()
            .chain(other.field_unresolved.iter())
        {
            unresolved.insert(target);
        }
        for sensitivity in self.relations.values().chain(other.relations.values()) {
            for (&target, _) in sensitivity.unresolved.iter() {
                unresolved.insert(target);
            }
        }
        unresolved
            .into_iter()
            .all(|target| self.unresolved(target) == other.unresolved(target))
    }
    /// True when any field or relation references an entity outside the
    /// source-certified dense live-identity universe.
    #[must_use]
    pub fn has_unresolved_targets(&self) -> bool {
        !self.field_unresolved.is_empty()
            || self
                .relations
                .values()
                .any(|relation| !relation.unresolved.is_empty())
    }

    #[must_use]
    pub fn relation_has_live_refs(&self, relation: SemanticId) -> bool {
        self.relations
            .get(&relation)
            .is_some_and(|s| !s.by_target.is_empty() || !s.unresolved.is_empty())
    }

    #[must_use]
    pub fn compile(model: &FiniteModel, ids: &DenseEntityIds) -> Self {
        let mut field_by_target = BTreeMap::<LocalEntityId, BTreeSet<_>>::new();
        let mut field_unresolved = BTreeMap::<EntityId, BTreeSet<_>>::new();
        for (&field, value) in &model.fields {
            let mut targets = Vec::new();
            value.collect_live_refs(&mut targets);
            for target in targets {
                if let Some(local) = ids.local(target) {
                    field_by_target.entry(local).or_default().insert(field);
                } else {
                    field_unresolved.entry(target).or_default().insert(field);
                }
            }
        }
        let relations = model
            .relations
            .iter()
            .map(|(&relation, rows)| (relation, Arc::new(Self::compile_relation(rows, ids))))
            .collect();
        Self {
            field_by_target: field_by_target
                .into_iter()
                .map(|(target, coordinates)| (target, coordinates.into_iter().collect()))
                .collect(),
            field_unresolved: field_unresolved
                .into_iter()
                .map(|(target, coordinates)| (target, coordinates.into_iter().collect()))
                .collect(),
            relations,
        }
    }

    /// Reconstructs exact reverse-reference support from a borrowed physical
    /// occurrence stream, retaining only rows which actually reference entities.
    /// Relation payloads are never accumulated in a FiniteModel or temporary Vec.
    pub fn compile_from_non_relation_rows<E>(
        view: crate::ModelNonRelationView<'_>,
        ids: &DenseEntityIds,
        relations: impl IntoIterator<Item = SemanticId>,
        mut order: impl FnMut(SemanticId) -> Option<PinnedRelationOrder1117>,
        mut visit: impl FnMut(SemanticId, &mut dyn FnMut(&[Value])) -> Result<(), E>,
    ) -> Result<Option<Self>, E> {
        let _phase = AllocationPhase::start("refs1059_cold_compile");
        let mut scratch = Vec::new_in(MetadataAllocation);
        let mut refs =
            Self::default().with_field_delta(&crate::ModelFields::default(), view.fields, ids);
        for relation in relations {
            let mut support = RelationLiveRefSensitivity {
                native_order: order(relation),
                ..Default::default()
            };
            let mut count = 0usize;
            let mut valid = true;
            visit(relation, &mut |row| {
                RelationLiveRefSensitivity::collect_targets(row, ids, &mut scratch);
                if !scratch.is_empty() {
                    let token = match &support.native_order {
                        Some(order) => order.0.handle_at(count).map(RelationRowToken::Stable),
                        None => Some(RelationRowToken::Base(count)),
                    };
                    if let Some(token) = token {
                        support.insert_reverse(token, &scratch);
                        let mut retained =
                            Vec::with_capacity_in(scratch.len(), PersistentAllocation);
                        retained.extend_from_slice(&scratch);
                        support.row_targets.insert(token, Arc::new(retained));
                    } else {
                        valid = false;
                    }
                }
                count += 1;
            })?;
            if !valid
                || support
                    .native_order
                    .as_ref()
                    .is_some_and(|o| o.0.len() != count)
            {
                return Ok(None);
            }
            if support.native_order.is_none() {
                support.base_len = count;
            }
            refs.relations.insert(relation, Arc::new(support));
        }
        Ok(Some(refs))
    }

    /// Reuses validated immutable source relation witnesses when dense IDs
    /// preserve all prior ordinals. Changed support is compiled exactly from
    /// the target; no transaction-local row index is constructed.
    #[must_use]
    pub fn compile_with_source_frame(
        model: &FiniteModel,
        ids: &DenseEntityIds,
        source_model: &FiniteModel,
        source_ids: &DenseEntityIds,
        source_refs: &Self,
    ) -> Self {
        let old_ids_stable = source_ids.len() <= ids.len()
            && (0..source_ids.len())
                .all(|index| source_ids.external_at(index) == ids.external_at(index));
        if !old_ids_stable {
            return Self::compile(model, ids);
        }
        let field_refs = self::LiveRefSensitivityIndex::with_field_delta(
            source_refs,
            &source_model.fields,
            &model.fields,
            ids,
        );
        let relations = model
            .relations
            .iter()
            .map(|(&relation, rows)| {
                let shared = source_model
                    .relations
                    .get_shared(&relation)
                    .is_some_and(|old| old.shares_storage_with(rows));
                let refs = if shared {
                    source_refs.relations.get(&relation).cloned()
                } else {
                    None
                };
                (
                    relation,
                    refs.unwrap_or_else(|| Arc::new(Self::compile_relation(rows, ids))),
                )
            })
            .collect();
        Self {
            field_by_target: field_refs.field_by_target,
            field_unresolved: field_refs.field_unresolved,
            relations,
        }
    }

    /// Advances field reverse references from exact immutable field changes.
    ///
    /// The already validated source index supplies unchanged references. New
    /// targets are resolved against the same stable dense identity universe;
    /// the caller must still validate the changed field types and reject any
    /// unresolved live targets before admitting the resulting revision.
    #[must_use]
    pub fn with_field_delta(
        &self,
        previous: &crate::ModelFields,
        current: &crate::ModelFields,
        ids: &DenseEntityIds,
    ) -> Self {
        let _phase = AllocationPhase::start("refs1059_field_delta");
        let mut next = self.clone();
        let mut old_targets = Vec::new_in(MetadataAllocation);
        let mut new_targets = Vec::new_in(MetadataAllocation);
        current.visit_exact_changes(previous, |&coordinate, new, old| {
            old_targets.clear();
            new_targets.clear();
            if let Some(value) = old {
                value.collect_live_refs(&mut old_targets);
            }
            if let Some(value) = new {
                value.collect_live_refs(&mut new_targets);
            }
            old_targets.sort_unstable();
            old_targets.dedup();
            new_targets.sort_unstable();
            new_targets.dedup();
            for target in old_targets
                .iter()
                .filter(|target| new_targets.binary_search(target).is_err())
            {
                if let Some(local) = ids.local(*target) {
                    let remove = next
                        .field_by_target
                        .get_mut(&local)
                        .is_some_and(|consumers| {
                            consumers.remove(&coordinate);
                            consumers.is_empty()
                        });
                    if remove {
                        next.field_by_target.remove(&local);
                    }
                } else {
                    let remove = next
                        .field_unresolved
                        .get_mut(target)
                        .is_some_and(|consumers| {
                            consumers.remove(&coordinate);
                            consumers.is_empty()
                        });
                    if remove {
                        next.field_unresolved.remove(target);
                    }
                }
            }
            for target in new_targets
                .iter()
                .filter(|target| old_targets.binary_search(target).is_err())
            {
                if let Some(local) = ids.local(*target) {
                    if let Some(consumers) = next.field_by_target.get_mut(&local) {
                        consumers.insert(coordinate);
                    } else {
                        next.field_by_target
                            .insert(local, [coordinate].into_iter().collect());
                    }
                } else if let Some(consumers) = next.field_unresolved.get_mut(target) {
                    consumers.insert(coordinate);
                } else {
                    next.field_unresolved
                        .insert(*target, [coordinate].into_iter().collect());
                }
            }
        });
        next
    }

    fn compile_relation(
        rows: &crate::SharedRelationRows,
        ids: &DenseEntityIds,
    ) -> RelationLiveRefSensitivity {
        let mut sensitivity = RelationLiveRefSensitivity {
            base_len: rows.len(),
            ..Default::default()
        };
        let _phase = AllocationPhase::start("refs1059_cold_compile_relation");
        let mut scratch = Vec::new_in(MetadataAllocation);
        for (position, row) in rows.iter().enumerate() {
            sensitivity.install_targets_with_scratch1059(
                RelationRowToken::Base(position),
                row,
                ids,
                &mut scratch,
            );
        }
        sensitivity
    }

    #[must_use]
    pub fn has_consumers1052(&self, target: LocalEntityId) -> bool {
        self.field_by_target
            .get(&target)
            .is_some_and(|set| !set.is_empty())
            || self.relations.values().any(|relation| {
                relation
                    .by_target
                    .get(&target)
                    .is_some_and(|set| !set.is_empty())
            })
    }

    /// Borrow exact surviving field consumers from the existing reverse root.
    pub fn field_consumer_coordinates1062(
        &self,
        target: LocalEntityId,
    ) -> impl Iterator<Item = &(SemanticId, EntityId)> {
        self.field_by_target
            .get(&target)
            .into_iter()
            .flat_map(PersistentOrdSet::iter)
    }

    /// Visit the exact source logical ranks for one referenced entity without
    /// materializing a per-target map/set. A stale token fails closed.
    pub fn visit_relation_consumer_positions1055(
        &self,
        target: LocalEntityId,
        mut visit: impl FnMut(SemanticId, usize),
    ) -> Option<()> {
        for (&relation, sensitivity) in &self.relations {
            if let Some(tokens) = sensitivity.by_target.get(&target) {
                for &token in tokens {
                    visit(relation, sensitivity.current_rank(token)?);
                }
            }
        }
        Some(())
    }

    pub fn visit_relation_consumer_handles1117(
        &self,
        target: LocalEntityId,
        mut visit: impl FnMut(SemanticId, StableRowHandle),
    ) -> Option<()> {
        for (&relation, sensitivity) in &self.relations {
            if let Some(tokens) = sensitivity.by_target.get(&target) {
                for &token in tokens {
                    let RelationRowToken::Stable(handle) = token else {
                        return None;
                    };
                    visit(relation, handle);
                }
            }
        }
        Some(())
    }

    /// Bind the already certified finite oracle to the admitted native order once.
    /// Only referencing occurrences are translated; no row catalog is rebuilt.
    pub fn bind_native_orders1117(
        &mut self,
        mut pin: impl FnMut(SemanticId) -> Option<PinnedRelationOrder1117>,
    ) -> Option<()> {
        for (&relation, support) in &mut self.relations {
            let order = pin(relation)?;
            if support.native_order.as_ref() == Some(&order) {
                continue;
            }
            if support.len() != order.0.len() {
                return None;
            }
            if support.native_order.is_some() {
                // Artifact-only rebinding may preserve order with a new B1 content Arc.
                for (&token, _) in &support.row_targets {
                    let RelationRowToken::Stable(handle) = token else {
                        return None;
                    };
                    if Some(support.current_rank(token)?) != order.0.rank_of(handle) {
                        return None;
                    }
                }
                Arc::make_mut(support).native_order = Some(order);
                continue;
            }
            let mut next = RelationLiveRefSensitivity {
                native_order: Some(order),
                ..Default::default()
            };
            for (&token, targets) in &support.row_targets {
                let handle = next
                    .native_order
                    .as_ref()?
                    .0
                    .handle_at(support.current_rank(token)?)?;
                let token = RelationRowToken::Stable(handle);
                next.insert_reverse(token, targets);
                next.row_targets.insert(token, Arc::clone(targets));
            }
            *support = Arc::new(next);
        }
        Some(())
    }

    pub fn with_native_relation_delta1117(
        &self,
        relation: SemanticId,
        removed: &[usize],
        inserted: &[Vec<Value>],
        handles: &[StableRowHandle],
        replacements: &[(usize, usize)],
        target: PinnedRelationOrder1117,
        ids: &DenseEntityIds,
    ) -> Option<Self> {
        let updated = self.relations.get(&relation)?.apply_native_delta1117(
            removed,
            inserted,
            handles,
            replacements,
            target,
            ids,
        )?;
        let mut next = self.clone();
        next.relations.insert(relation, Arc::new(updated));
        Some(next)
    }

    #[must_use]
    pub fn consumers(&self, target: LocalEntityId) -> Option<LiveRefConsumers> {
        let mut consumers = LiveRefConsumers::default();
        if let Some(fields) = self.field_by_target.get(&target) {
            consumers.fields.extend(fields.iter().copied());
        }
        for (&relation, sensitivity) in &self.relations {
            if let Some(tokens) = sensitivity.by_target.get(&target) {
                consumers
                    .relation_rows
                    .insert(relation, sensitivity.row_positions(tokens));
            }
        }
        (!consumers.fields.is_empty() || !consumers.relation_rows.is_empty()).then_some(consumers)
    }

    #[must_use]
    pub fn unresolved(&self, target: EntityId) -> Option<LiveRefConsumers> {
        let mut consumers = LiveRefConsumers::default();
        if let Some(fields) = self.field_unresolved.get(&target) {
            consumers.fields.extend(fields.iter().copied());
        }
        for (&relation, sensitivity) in &self.relations {
            if let Some(tokens) = sensitivity.unresolved.get(&target) {
                consumers
                    .relation_rows
                    .insert(relation, sensitivity.row_positions(tokens));
            }
        }
        (!consumers.fields.is_empty() || !consumers.relation_rows.is_empty()).then_some(consumers)
    }

    #[must_use]
    pub fn with_relation_delta(
        &self,
        relation: SemanticId,
        removed_positions: &[usize],
        inserted: &[Vec<Value>],
        ids: &DenseEntityIds,
    ) -> Option<Self> {
        let mut next_relations = self.relations.clone();
        let next = match self.relations.get(&relation) {
            Some(current) => current.apply_delta(removed_positions, inserted, ids)?,
            None if removed_positions.is_empty() => {
                let mut next = RelationLiveRefSensitivity::default();
                next.append_rows(inserted.iter().map(Vec::as_slice), inserted.len(), ids)?;
                next
            }
            None => return None,
        };
        next_relations.insert(relation, Arc::new(next));
        Some(Self {
            field_by_target: self.field_by_target.clone(),
            field_unresolved: self.field_unresolved.clone(),
            relations: next_relations,
        })
    }

    /// Source-issued finite edit preserving the rank of same-handle updates.
    pub fn with_relation_finite_delta1052(
        &self,
        relation: SemanticId,
        removed: &[usize],
        inserted: &[Vec<Value>],
        replacements: &[(usize, usize)],
        ids: &DenseEntityIds,
    ) -> Option<Self> {
        if replacements.is_empty() {
            return self.with_relation_delta(relation, removed, inserted, ids);
        }
        let updated = self.relations.get(&relation)?.apply_finite_delta1052(
            removed,
            inserted,
            replacements,
            ids,
        )?;
        let mut next = self.clone();
        next.relations.insert(relation, Arc::new(updated));
        Some(next)
    }

    /// Rebases an exact non-reference relation to the canonical no-target frame.
    /// This is equivalent to a full reverse-reference compile when both the
    /// source relation and all appended rows contain no live references.
    #[must_use]
    pub fn with_nonreferencing_relations_rebased(
        &self,
        lengths: &[(SemanticId, usize)],
    ) -> Option<Self> {
        if lengths
            .iter()
            .any(|(relation, _)| self.relation_has_live_refs(*relation))
        {
            return None;
        }
        let mut next = self.clone();
        for &(relation, len) in lengths {
            if !next.relations.contains_key(&relation) {
                return None;
            }
            next.relations.insert(
                relation,
                Arc::new(RelationLiveRefSensitivity {
                    base_len: len,
                    ..Default::default()
                }),
            );
        }
        Some(next)
    }

    #[must_use]
    pub fn with_relations_recompiled(
        &self,
        model: &FiniteModel,
        ids: &DenseEntityIds,
        relations: &BTreeSet<SemanticId>,
    ) -> Self {
        let mut next_relations = self.relations.clone();
        for &relation in relations {
            if let Some(rows) = model.relations.get_shared(&relation) {
                next_relations.insert(relation, Arc::new(Self::compile_relation(rows, ids)));
            } else {
                next_relations.remove(&relation);
            }
        }
        Self {
            field_by_target: self.field_by_target.clone(),
            field_unresolved: self.field_unresolved.clone(),
            relations: next_relations,
        }
    }
}

#[cfg(test)]
mod cont1059_reverse_batch_tests {
    use super::*;
    fn row(k: usize) -> Vec<Value> {
        let ty = SemanticId::new(10);
        let live = |i| Value::LiveEntityRef {
            entity_type: ty,
            id: EntityId::new(i),
        };
        match k % 7 {
            0 => vec![Value::I64(k as i64)],
            1 => vec![live(1), live(1)],
            2 => vec![live(3), live(7)],
            3 => vec![live(1), live(7)],
            4 => vec![live(99), live(1)],
            5 => vec![Value::Seq(vec![live(3), live(99), live(3)].into())],
            _ => vec![Value::HistoricalEntityId {
                entity_type: ty,
                id: EntityId::new(3),
            }],
        }
    }
    #[test]
    fn batch_matches_scalar_tokens_and_full_rebuild_across_mixed_chains() {
        let ids = DenseEntityIds::compile_ordered(
            [EntityId::new(7), EntityId::new(1), EntityId::new(3)].iter(),
        )
        .unwrap();
        let rel = SemanticId::new(1059);
        for seed in 0..64usize {
            let mut data = (0..24).map(|i| row(i + seed)).collect::<Vec<_>>();
            let mut model = FiniteModel::default();
            model.relations.insert(rel, data.clone());
            let mut source = LiveRefSensitivityIndex::compile(&model, &ids).relations[&rel]
                .as_ref()
                .clone();
            for step in 0..32usize {
                let pinned = source.clone();
                let removed = (0..data.len())
                    .filter(|i| (i + seed + step) % 7 == 0)
                    .collect::<Vec<_>>();
                let inserted = (0..5).map(|i| row(i * 3 + seed + step)).collect::<Vec<_>>();
                let replacements = removed
                    .iter()
                    .take(3)
                    .enumerate()
                    .rev()
                    .filter_map(|(i, &p)| (i % 2 == 0).then_some((p, 4 - i)))
                    .collect::<Vec<_>>();
                let actual = source
                    .apply_finite_delta1052(&removed, &inserted, &replacements, &ids)
                    .unwrap();
                let oracle = source
                    .apply_scalar_oracle1059(&removed, &inserted, &replacements, &ids)
                    .unwrap();
                assert_eq!(actual, oracle, "seed={seed} step={step}");
                assert_eq!(source, pinned);
                let mut next_data = Vec::new();
                for (p, r) in data.into_iter().enumerate() {
                    if let Some(&(_, i)) = replacements.iter().find(|(pos, _)| *pos == p) {
                        next_data.push(inserted[i].clone());
                    } else if removed.binary_search(&p).is_err() {
                        next_data.push(r);
                    }
                }
                for (i, r) in inserted.into_iter().enumerate() {
                    if !replacements.iter().any(|(_, index)| *index == i) {
                        next_data.push(r);
                    }
                }
                data = next_data;
                model.relations.insert(rel, data.clone());
                let rebuilt = LiveRefSensitivityIndex::compile(&model, &ids);
                let current = LiveRefSensitivityIndex {
                    relations: BTreeMap::from([(rel, Arc::new(actual.clone()))]),
                    ..Default::default()
                };
                assert!(current.observationally_equivalent832(&rebuilt, &ids));
                source = actual;
            }
        }
    }
    #[test]
    fn invalid_replacements_and_rank_coordinates_are_rejected() {
        let ids = DenseEntityIds::default();
        let mut source = RelationLiveRefSensitivity {
            base_len: 4,
            ..Default::default()
        };
        for i in 0..4 {
            source.install_targets(RelationRowToken::Base(i), &row(i), &ids);
        }
        let rows = vec![row(1), row(2)];
        for (removed, replaced) in [
            (vec![1, 1], vec![]),
            (vec![4], vec![]),
            (vec![1], vec![(2, 0)]),
            (vec![1], vec![(1, 2)]),
            (vec![1], vec![(1, 0), (1, 1)]),
            (vec![1, 2], vec![(1, 0), (2, 0)]),
        ] {
            let pinned = source.clone();
            assert!(
                source
                    .apply_finite_delta1052(&removed, &rows, &replaced, &ids)
                    .is_none()
            );
            assert_eq!(source, pinned);
        }
    }
}
