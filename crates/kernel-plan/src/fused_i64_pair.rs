//! Capability-exact I64 Bag pair: one FIFO class authority per relation,
//! one stable-handle-to-physical index, no B1 ordered index or Γ membership frame.
mod snapshot_v1;
pub mod wal_v1;

use std::{
    collections::BTreeMap,
    sync::{Arc, RwLock},
};

use kernel_model::Value;
use kernel_persistent::{PersistentOrdMap, PersistentVec};
use kernel_query::{RelType, RelationDelta, Row};
use kernel_types::{RevisionId, SemanticId, StableRowHandle};

use crate::rnd_cont62_chunk_authority::{ChunkAuthority62, ChunkCodec, PhysicalShape63};
use crate::{DirectChunkEncoding, PhysicalExecutionError, PhysicalRowId};

#[derive(Clone, Debug)]
enum Fifo {
    Inline(Option<StableRowHandle>),
    Paged {
        handles: PersistentVec<StableRowHandle>,
        head: usize,
        compact: bool,
    },
}

impl Fifo {
    fn from_vec_with_policy(mut handles: Vec<StableRowHandle>, compact: bool) -> Self {
        if compact && handles.len() <= 1 {
            return Self::Inline(handles.pop());
        }
        Self::Paged {
            handles: PersistentVec::from_vec(handles),
            head: 0,
            compact,
        }
    }

    fn len(&self) -> usize {
        match self {
            Self::Inline(handle) => usize::from(handle.is_some()),
            Self::Paged { handles, head, .. } => handles.len() - head,
        }
    }

    fn first(&self) -> Option<StableRowHandle> {
        match self {
            Self::Inline(handle) => *handle,
            Self::Paged { handles, head, .. } => handles.get(*head).copied(),
        }
    }

    fn iter(&self) -> impl Iterator<Item = StableRowHandle> + '_ {
        let single = match self {
            Self::Inline(handle) => *handle,
            Self::Paged { .. } => None,
        };
        let paged = match self {
            Self::Inline(_) => None,
            Self::Paged { handles, head, .. } => Some(handles.iter_from(*head)),
        };
        single
            .into_iter()
            .chain(paged.into_iter().flatten().copied())
    }

    fn pop(&mut self) -> Option<StableRowHandle> {
        match self {
            Self::Inline(handle) => handle.take(),
            Self::Paged {
                handles,
                head,
                compact,
            } => {
                let first = handles.get(*head).copied()?;
                *head += 1;
                if *compact && handles.len() - *head <= 1 {
                    let remaining = handles.get(*head).copied();
                    *self = Self::Inline(remaining);
                } else if *head >= 64 && *head * 2 >= handles.len() {
                    let remaining = handles.iter_from(*head).copied().collect();
                    *self = Self::Paged {
                        handles: PersistentVec::from_vec(remaining),
                        head: 0,
                        compact: *compact,
                    };
                }
                Some(first)
            }
        }
    }

    fn push(&mut self, handle: StableRowHandle) {
        match self {
            Self::Inline(None) => *self = Self::Inline(Some(handle)),
            Self::Inline(Some(old)) => {
                *self = Self::Paged {
                    handles: PersistentVec::from_vec(vec![*old, handle]),
                    head: 0,
                    compact: true,
                };
            }
            Self::Paged { handles, .. } => handles.push(handle),
        }
    }

    fn estimated_heap_bytes(&self) -> usize {
        match self {
            Self::Inline(_) => 0,
            Self::Paged { handles, .. } => handles.estimated_heap_bytes(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ClassFrontier {
    key: i64,
    source_count: usize,
    successor_count: usize,
}

#[derive(Clone, Debug)]
struct Relation {
    relation: SemanticId,
    classes: PersistentOrdMap<i64, Fifo>,
    locations: PersistentOrdMap<StableRowHandle, PhysicalRowId>,
    physical: ChunkAuthority62,
    next_slot: usize,
    compact_fifo: bool,
}

impl Relation {
    fn install(
        relation: SemanticId,
        rows: &[Row],
        external_order: bool,
        compact_fifo: bool,
    ) -> Result<Self, PhysicalExecutionError> {
        Self::install_with_physical(relation, rows, compact_fifo, || {
            if external_order {
                ChunkAuthority62::install_rows_external_order(
                    &[PhysicalShape63::I64],
                    rows.iter().cloned(),
                    ChunkCodec::TypedColumnsV3,
                )
            } else {
                ChunkAuthority62::install_rows(
                    &[PhysicalShape63::I64],
                    rows.iter().cloned(),
                    ChunkCodec::TypedColumnsV3,
                )
            }
        })
    }

    #[cfg(test)]
    fn install_linked_external_for_test(
        relation: SemanticId,
        rows: &[Row],
    ) -> Result<Self, PhysicalExecutionError> {
        Self::install_with_physical(relation, rows, true, || {
            ChunkAuthority62::install_external_linked_layout_for_test(
                &[PhysicalShape63::I64],
                rows.iter().cloned(),
                ChunkCodec::TypedColumnsV3,
            )
        })
    }

    fn install_with_physical(
        relation: SemanticId,
        rows: &[Row],
        compact_fifo: bool,
        physical_builder: impl FnOnce() -> Result<ChunkAuthority62, PhysicalExecutionError>,
    ) -> Result<Self, PhysicalExecutionError> {
        let mut class_lists = BTreeMap::<i64, Vec<StableRowHandle>>::new();
        let mut locations = Vec::with_capacity(rows.len());
        for (slot, row) in rows.iter().enumerate() {
            let key = key_of(row)?;
            let handle = StableRowHandle {
                slot,
                generation: 0,
            };
            class_lists.entry(key).or_default().push(handle);
            locations.push((
                handle,
                PhysicalRowId {
                    slot,
                    generation: 0,
                },
            ));
        }
        let classes = class_lists
            .into_iter()
            .map(|(key, handles)| (key, Fifo::from_vec_with_policy(handles, compact_fifo)))
            .collect();
        let physical = physical_builder()?;
        Ok(Self {
            relation,
            classes,
            locations: PersistentOrdMap::from_sorted_unique_owned(locations)
                .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?,
            physical,
            next_slot: rows.len(),
            compact_fifo,
        })
    }
    fn class(&self, key: i64) -> Option<&Fifo> {
        self.classes.get(&key)
    }
    fn count(&self, key: i64) -> usize {
        self.class(key).map_or(0, Fifo::len)
    }
    fn row(&self, handle: StableRowHandle) -> Option<Row> {
        self.physical.row(*self.locations.get(&handle)?)
    }
    fn key(&self, handle: StableRowHandle) -> Option<i64> {
        self.physical.i64_at(*self.locations.get(&handle)?, 0)
    }
    fn transition<const MATCHED_REPLACE: bool>(
        &self,
        delta: &RelationDelta,
    ) -> Result<
        (
            Self,
            Vec<ClassFrontier>,
            Vec<(StableRowHandle, i64)>,
            Vec<(StableRowHandle, i64)>,
        ),
        PhysicalExecutionError,
    > {
        let mut edited = BTreeMap::<i64, Fifo>::new();
        let mut removed = Vec::with_capacity(delta.removed.len());
        let mut changes = Vec::with_capacity(delta.removed.len() + delta.inserted.len());
        let mut removed_events = Vec::with_capacity(delta.removed.len());
        let mut inserted_events = Vec::with_capacity(delta.inserted.len());
        for row in &delta.removed {
            let key = key_of(row)?;
            let fifo = edited.entry(key).or_insert_with(|| {
                self.class(key)
                    .cloned()
                    .unwrap_or_else(|| Fifo::from_vec_with_policy(Vec::new(), self.compact_fifo))
            });
            let handle = fifo
                .pop()
                .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
            let phys = *self.locations.get(&handle).ok_or(
                PhysicalExecutionError::LogicalPhysicalStateMismatch(self.relation),
            )?;
            if self.key(handle) != Some(key) {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    self.relation,
                ));
            }
            removed.push(phys);
            removed_events.push((handle, key));
            changes.push((handle, None));
        }
        let mut next_slot = self.next_slot;
        let mut new_handles = Vec::with_capacity(delta.inserted.len());
        for row in &delta.inserted {
            let key = key_of(row)?;
            let handle = StableRowHandle {
                slot: next_slot,
                generation: 0,
            };
            next_slot = next_slot
                .checked_add(1)
                .ok_or(PhysicalExecutionError::HandleGenerationExhausted)?;
            edited
                .entry(key)
                .or_insert_with(|| {
                    self.class(key).cloned().unwrap_or_else(|| {
                        Fifo::from_vec_with_policy(Vec::new(), self.compact_fifo)
                    })
                })
                .push(handle);
            new_handles.push(handle);
            inserted_events.push((handle, key));
        }
        let admission = self.physical.plan(&removed, &delta.inserted)?;
        if admission.inserted().len() != new_handles.len() {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        }
        for (handle, (id, _)) in new_handles.into_iter().zip(admission.inserted().iter()) {
            changes.push((handle, Some(*id)));
        }
        changes.sort_unstable_by_key(|(handle, _)| *handle);
        let mut locations = self.locations.clone();
        if !locations.patch_sorted_unique_owned(&changes) {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        }
        let frontier = edited
            .iter()
            .map(|(key, fifo)| ClassFrontier {
                key: *key,
                source_count: self.count(*key),
                successor_count: fifo.len(),
            })
            .collect();
        let mut classes = self.classes.clone();
        if !classes.patch_sorted_unique_owned(
            &edited
                .into_iter()
                .map(|(key, fifo)| (key, (fifo.len() != 0).then_some(fifo)))
                .collect::<Vec<_>>(),
        ) {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        }
        let physical = if MATCHED_REPLACE {
            self.physical.apply(admission)?
        } else {
            #[cfg(test)]
            {
                self.physical.apply_transient_free_for_test(admission)?
            }
            #[cfg(not(test))]
            unreachable!("transient free-stack oracle is test-only")
        };
        Ok((
            Self {
                relation: self.relation,
                classes,
                locations,
                physical,
                next_slot,
                compact_fifo: self.compact_fifo,
            },
            frontier,
            removed_events,
            inserted_events,
        ))
    }

    fn transition_sorted<const MATCHED_REPLACE: bool>(
        &self,
        delta: &RelationDelta,
    ) -> Result<
        (
            Self,
            Vec<ClassFrontier>,
            Vec<(StableRowHandle, i64)>,
            Vec<(StableRowHandle, i64)>,
        ),
        PhysicalExecutionError,
    > {
        if delta.removed.len() + delta.inserted.len() <= 2 {
            return self.transition::<MATCHED_REPLACE>(delta);
        }
        let mut events = Vec::with_capacity(delta.removed.len() + delta.inserted.len());
        for (index, row) in delta.removed.iter().enumerate() {
            events.push((key_of(row)?, false, index));
        }
        for (index, row) in delta.inserted.iter().enumerate() {
            events.push((key_of(row)?, true, index));
        }
        events.sort_unstable_by_key(|(key, inserted, index)| (*key, *inserted, *index));
        let mut edits = Vec::<(i64, (usize, usize))>::new();
        let mut start = 0;
        while start < events.len() {
            let key = events[start].0;
            let mut end = start + 1;
            while end < events.len() && events[end].0 == key {
                end += 1;
            }
            edits.push((key, (start, end)));
            start = end;
        }
        let mut next_slot = self.next_slot;
        let mut new_handles = Vec::with_capacity(delta.inserted.len());
        for _ in &delta.inserted {
            new_handles.push(StableRowHandle {
                slot: next_slot,
                generation: 0,
            });
            next_slot = next_slot
                .checked_add(1)
                .ok_or(PhysicalExecutionError::HandleGenerationExhausted)?;
        }
        let mut removed_handles = vec![None; delta.removed.len()];
        let mut frontier = Vec::with_capacity(edits.len());
        let mut classes = self.classes.clone();
        let patched = classes.try_patch_sorted_by(&edits, |key, source, actions| {
            let mut fifo = source
                .cloned()
                .unwrap_or_else(|| Fifo::from_vec_with_policy(Vec::new(), self.compact_fifo));
            let source_count = fifo.len();
            for (_, inserted, index) in &events[actions.0..actions.1] {
                if *inserted {
                    fifo.push(new_handles[*index]);
                } else {
                    let handle = fifo
                        .pop()
                        .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
                    removed_handles[*index] = Some(handle);
                }
            }
            let successor_count = fifo.len();
            frontier.push(ClassFrontier {
                key: *key,
                source_count,
                successor_count,
            });
            Ok::<Option<Fifo>, PhysicalExecutionError>((successor_count != 0).then_some(fifo))
        })?;
        if !patched {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        }
        frontier.sort_unstable_by_key(|edit| edit.key);
        let mut removed = Vec::with_capacity(delta.removed.len());
        let mut removed_events = Vec::with_capacity(delta.removed.len());
        let mut changes = Vec::with_capacity(delta.removed.len() + delta.inserted.len());
        for (index, maybe_handle) in removed_handles.into_iter().enumerate() {
            let handle = maybe_handle.ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
            let phys = *self.locations.get(&handle).ok_or(
                PhysicalExecutionError::LogicalPhysicalStateMismatch(self.relation),
            )?;
            let key = key_of(&delta.removed[index])?;
            if self.physical.i64_at(phys, 0) != Some(key) {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    self.relation,
                ));
            }
            removed.push(phys);
            removed_events.push((handle, key));
            changes.push((handle, None));
        }
        let admission = self.physical.plan(&removed, &delta.inserted)?;
        if admission.inserted().len() != new_handles.len() {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        }
        let mut inserted_events = Vec::with_capacity(new_handles.len());
        for (index, (handle, (phys, _))) in new_handles
            .into_iter()
            .zip(admission.inserted().iter())
            .enumerate()
        {
            inserted_events.push((handle, key_of(&delta.inserted[index])?));
            changes.push((handle, Some(*phys)));
        }
        changes.sort_unstable_by_key(|(handle, _)| *handle);
        let mut locations = self.locations.clone();
        if !locations.patch_sorted_unique_owned(&changes) {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        }
        let physical = if MATCHED_REPLACE {
            self.physical.apply(admission)?
        } else {
            #[cfg(test)]
            {
                self.physical.apply_transient_free_for_test(admission)?
            }
            #[cfg(not(test))]
            unreachable!("transient free-stack oracle is test-only")
        };
        Ok((
            Self {
                relation: self.relation,
                classes,
                locations,
                physical,
                next_slot,
                compact_fifo: self.compact_fifo,
            },
            frontier,
            removed_events,
            inserted_events,
        ))
    }
}

fn key_of(row: &Row) -> Result<i64, PhysicalExecutionError> {
    match row.as_slice() {
        [Value::I64(value)] => Ok(*value),
        _ => Err(PhysicalExecutionError::PhysicalTypeMismatch),
    }
}

/// Immutable root; all registered outputs are algebraic projections of the
/// same class FIFO roots. Only the physical index stores handle locations.
#[derive(Debug)]
pub struct FusedI64PairRoot {
    revision: RevisionId,
    relations: [Relation; 2],
    gamma: u128,
    anti: usize,
}

impl FusedI64PairRoot {
    pub fn install(
        revision: RevisionId,
        relations: [SemanticId; 2],
        rows: [Vec<Row>; 2],
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        if relations[0] == relations[1] {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        }
        Self::install_with_order(revision, relations, rows, true)
    }

    fn install_with_order(
        revision: RevisionId,
        relations: [SemanticId; 2],
        rows: [Vec<Row>; 2],
        external_order: bool,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        Self::install_with_policies(revision, relations, rows, external_order, true)
    }

    fn install_with_policies(
        revision: RevisionId,
        relations: [SemanticId; 2],
        rows: [Vec<Row>; 2],
        external_order: bool,
        compact_fifo: bool,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        let left = Relation::install(relations[0], &rows[0], external_order, compact_fifo)?;
        let right = Relation::install(relations[1], &rows[1], external_order, compact_fifo)?;
        Self::from_installed(revision, left, right)
    }

    fn from_installed(
        revision: RevisionId,
        left: Relation,
        right: Relation,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        let mut gamma = 0u128;
        let mut anti = 0usize;
        for (key, fifo) in &left.classes {
            let n_left = fifo.len();
            let n_right = right.count(*key);
            gamma = gamma
                .checked_add(
                    (n_left as u128)
                        .checked_mul(n_right as u128)
                        .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?,
                )
                .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
            if n_right == 0 {
                anti = anti
                    .checked_add(n_left)
                    .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
            }
        }
        Ok(Arc::new(Self {
            revision,
            relations: [left, right],
            gamma,
            anti,
        }))
    }
    /// Test-only oracle: same fused B1 and Gamma, but keeps physical linked order.
    #[cfg(test)]
    pub(crate) fn install_linked_for_test(
        revision: RevisionId,
        relations: [SemanticId; 2],
        rows: [Vec<Row>; 2],
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        if relations[0] == relations[1] {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        }
        Self::install_with_order(revision, relations, rows, false)
    }

    #[cfg(test)]
    fn install_paged_fifo_for_test(
        revision: RevisionId,
        relations: [SemanticId; 2],
        rows: [Vec<Row>; 2],
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        Self::install_with_policies(revision, relations, rows, true, false)
    }

    #[cfg(test)]
    fn install_external_linked_layout_for_test(
        revision: RevisionId,
        relations: [SemanticId; 2],
        rows: [Vec<Row>; 2],
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        if relations[0] == relations[1] {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        }
        let left = Relation::install_linked_external_for_test(relations[0], &rows[0])?;
        let right = Relation::install_linked_external_for_test(relations[1], &rows[1])?;
        Self::from_installed(revision, left, right)
    }

    /// Reencode one physical chunk only. Both class roots, handle locations and
    /// logical revision are unchanged; CAS still binds to the exact source Arc.
    pub fn prepare_reencoding(
        self: &Arc<Self>,
        side: usize,
        chunk: usize,
        encoding: DirectChunkEncoding,
    ) -> Result<FusedI64PairCandidate, PhysicalExecutionError> {
        let relation = self
            .relations
            .get(side)
            .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
        let codec = match encoding {
            DirectChunkEncoding::RowMajor => ChunkCodec::RowMajorV1,
            DirectChunkEncoding::ColumnMajor => ChunkCodec::ColumnMajorV2,
            DirectChunkEncoding::TypedColumns => ChunkCodec::TypedColumnsV3,
        };
        let physical = relation
            .physical
            .reencode_chunk(chunk, codec)
            .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
        let mut relations = self.relations.clone();
        relations[side].physical = physical;
        Ok(FusedI64PairCandidate {
            source: Arc::clone(self),
            successor: Arc::new(Self {
                revision: self.revision,
                relations,
                gamma: self.gamma,
                anti: self.anti,
            }),
            anti_added: Vec::new(),
            anti_removed: Vec::new(),
            semantic_change: false,
        })
    }

    /// Diagnostics only; O(live classes + physical chunks), never called by commit.
    #[must_use]
    pub fn storage_stats(&self) -> FusedI64StorageStats {
        let mut live_handles = 0;
        let mut classes = 0;
        let mut slots_ever_issued = 0;
        let mut retained_bytes_estimate = 0;
        for relation in &self.relations {
            live_handles += relation.locations.len();
            classes += relation.classes.len();
            slots_ever_issued += relation.next_slot;
            retained_bytes_estimate += relation.locations.estimated_heap_bytes()
                + relation.classes.estimated_heap_bytes()
                + relation
                    .classes
                    .values()
                    .map(Fifo::estimated_heap_bytes)
                    .sum::<usize>()
                + relation.physical.estimated_retained_bytes();
        }
        FusedI64StorageStats {
            live_handles,
            classes,
            slots_ever_issued,
            retained_bytes_estimate,
        }
    }

    #[must_use]
    pub fn revision(&self) -> RevisionId {
        self.revision
    }
    #[must_use]
    pub fn gamma_count(&self) -> u128 {
        self.gamma
    }
    #[must_use]
    pub fn anti_count(&self) -> usize {
        self.anti
    }
    pub fn anti_rows(&self) -> Result<Vec<Row>, PhysicalExecutionError> {
        let mut handles = Vec::with_capacity(self.anti);
        let (left, right) = (&self.relations[0], &self.relations[1]);
        for (key, fifo) in &left.classes {
            if right.count(*key) == 0 {
                handles.extend(fifo.iter());
            }
        }
        handles.sort_unstable();
        handles
            .into_iter()
            .map(|handle| {
                left.row(handle)
                    .ok_or(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                        left.relation,
                    ))
            })
            .collect()
    }
    pub fn prepare(
        self: &Arc<Self>,
        side: usize,
        target: RevisionId,
        delta: &RelationDelta,
    ) -> Result<FusedI64PairCandidate, PhysicalExecutionError> {
        if delta.removed.len() + delta.inserted.len() <= 2 {
            self.prepare_impl_mode::<true, true, true, false>(side, target, delta)
        } else {
            self.prepare_impl_mode::<true, true, true, true>(side, target, delta)
        }
    }

    #[cfg(test)]
    fn prepare_impl<
        const LINEAR_FRONTIER: bool,
        const MATCHED_REPLACE: bool,
        const FUSED_COUNTS: bool,
    >(
        self: &Arc<Self>,
        side: usize,
        target: RevisionId,
        delta: &RelationDelta,
    ) -> Result<FusedI64PairCandidate, PhysicalExecutionError> {
        self.prepare_impl_mode::<LINEAR_FRONTIER, MATCHED_REPLACE, FUSED_COUNTS, false>(
            side, target, delta,
        )
    }

    fn prepare_impl_mode<
        const LINEAR_FRONTIER: bool,
        const MATCHED_REPLACE: bool,
        const FUSED_COUNTS: bool,
        const SORTED_PATCH: bool,
    >(
        self: &Arc<Self>,
        side: usize,
        target: RevisionId,
        delta: &RelationDelta,
    ) -> Result<FusedI64PairCandidate, PhysicalExecutionError> {
        if target == self.revision || side >= 2 {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let (next, frontier, mut removed_events, mut inserted_events) = if SORTED_PATCH {
            self.relations[side].transition_sorted::<MATCHED_REPLACE>(delta)?
        } else {
            self.relations[side].transition::<MATCHED_REPLACE>(delta)?
        };
        let multi_key_frontier = LINEAR_FRONTIER && side == 0 && frontier.len() > 1;
        if multi_key_frontier {
            removed_events.sort_unstable_by_key(|(_, key)| *key);
            inserted_events.sort_unstable_by_key(|(_, key)| *key);
        }
        let mut removed_cursor = 0;
        let mut inserted_cursor = 0;
        let mut relations = self.relations.clone();
        relations[side] = next;
        let mut gamma = self.gamma;
        let mut anti = self.anti;
        let mut anti_added = Vec::new();
        let mut anti_removed = Vec::new();
        for edit in frontier {
            let key = edit.key;
            let (old_l_count, new_l_count, old_r_count, new_r_count) = if FUSED_COUNTS {
                if side == 0 {
                    let right_count = self.relations[1].count(key);
                    (
                        edit.source_count,
                        edit.successor_count,
                        right_count,
                        right_count,
                    )
                } else {
                    let left_count = self.relations[0].count(key);
                    (
                        left_count,
                        left_count,
                        edit.source_count,
                        edit.successor_count,
                    )
                }
            } else {
                (
                    self.relations[0].count(key),
                    relations[0].count(key),
                    self.relations[1].count(key),
                    relations[1].count(key),
                )
            };
            let old_join = (old_l_count as u128)
                .checked_mul(old_r_count as u128)
                .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
            let new_join = (new_l_count as u128)
                .checked_mul(new_r_count as u128)
                .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
            gamma = gamma
                .checked_sub(old_join)
                .and_then(|v| v.checked_add(new_join))
                .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
            let before = if old_r_count == 0 { old_l_count } else { 0 };
            let after = if new_r_count == 0 { new_l_count } else { 0 };
            anti = anti
                .checked_sub(before)
                .and_then(|v| v.checked_add(after))
                .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
            let old_r_empty = old_r_count == 0;
            let new_r_empty = new_r_count == 0;
            let removed_start = removed_cursor;
            let inserted_start = inserted_cursor;
            if LINEAR_FRONTIER && side == 0 {
                while removed_events
                    .get(removed_cursor)
                    .is_some_and(|(_, k)| *k == key)
                {
                    removed_cursor += 1;
                }
                while inserted_events
                    .get(inserted_cursor)
                    .is_some_and(|(_, k)| *k == key)
                {
                    inserted_cursor += 1;
                }
            }
            match (old_r_empty, new_r_empty) {
                (false, false) => {}
                (true, false) => {
                    if let Some(fifo) = self.relations[0].class(key) {
                        anti_removed.extend(fifo.iter().map(|h| (h, key)));
                    }
                }
                (false, true) => {
                    if let Some(fifo) = relations[0].class(key) {
                        anti_added.extend(fifo.iter().map(|h| (h, key)));
                    }
                }
                (true, true) if side == 0 => {
                    if multi_key_frontier {
                        anti_removed.extend(
                            removed_events[removed_start..removed_cursor]
                                .iter()
                                .copied(),
                        );
                        anti_added.extend(
                            inserted_events[inserted_start..inserted_cursor]
                                .iter()
                                .copied(),
                        );
                    } else {
                        anti_removed
                            .extend(removed_events.iter().filter(|(_, k)| *k == key).copied());
                        anti_added
                            .extend(inserted_events.iter().filter(|(_, k)| *k == key).copied());
                    }
                }
                (true, true) => {}
            }
        }
        anti_added.sort_unstable_by_key(|(handle, _)| *handle);
        anti_removed.sort_unstable_by_key(|(handle, _)| *handle);
        Ok(FusedI64PairCandidate {
            source: Arc::clone(self),
            successor: Arc::new(Self {
                revision: target,
                relations,
                gamma,
                anti,
            }),
            anti_added,
            anti_removed,
            semantic_change: true,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FusedI64StorageStats {
    pub live_handles: usize,
    pub classes: usize,
    pub slots_ever_issued: usize,
    pub retained_bytes_estimate: usize,
}

#[derive(Debug)]
pub struct FusedI64PairCandidate {
    source: Arc<FusedI64PairRoot>,
    successor: Arc<FusedI64PairRoot>,
    anti_added: Vec<(StableRowHandle, i64)>,
    anti_removed: Vec<(StableRowHandle, i64)>,
    semantic_change: bool,
}

impl FusedI64PairCandidate {
    pub fn project_registered_deltas(
        &self,
        anti_type: RelType,
        gamma_type: RelType,
    ) -> Result<Option<(RelationDelta, RelationDelta)>, PhysicalExecutionError> {
        if !self.semantic_change {
            return Ok(None);
        }
        // These exact keys were certified against the source's semantic/physical
        // authority during B1/physical prepare. No second location lookup is
        // necessary when materializing the registered I64 AntiJoin effect.
        let resolve = |events: &[(StableRowHandle, i64)]| {
            events
                .iter()
                .map(|(_, key)| vec![Value::I64(*key)])
                .collect::<Vec<_>>()
        };
        let before = i64::try_from(self.source.gamma)
            .map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?;
        let after = i64::try_from(self.successor.gamma)
            .map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?;
        Ok(Some((
            RelationDelta {
                inserted: resolve(&self.anti_added),
                removed: resolve(&self.anti_removed),
                result_type: anti_type,
            },
            RelationDelta {
                inserted: vec![vec![Value::I64(after)]],
                removed: vec![vec![Value::I64(before)]],
                result_type: gamma_type,
            },
        )))
    }

    #[cfg(test)]
    fn project_registered_deltas_physical_for_test(
        &self,
        anti_type: RelType,
        gamma_type: RelType,
    ) -> Result<Option<(RelationDelta, RelationDelta)>, PhysicalExecutionError> {
        if !self.semantic_change {
            return Ok(None);
        }
        let resolve = |root: &Relation, events: &[(StableRowHandle, i64)]| {
            events
                .iter()
                .map(|(h, _)| {
                    root.row(*h)
                        .ok_or(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                            root.relation,
                        ))
                })
                .collect::<Result<Vec<_>, _>>()
        };
        Ok(Some((
            RelationDelta {
                inserted: resolve(&self.successor.relations[0], &self.anti_added)?,
                removed: resolve(&self.source.relations[0], &self.anti_removed)?,
                result_type: anti_type,
            },
            RelationDelta {
                inserted: vec![vec![Value::I64(
                    i64::try_from(self.successor.gamma)
                        .map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?,
                )]],
                removed: vec![vec![Value::I64(
                    i64::try_from(self.source.gamma)
                        .map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?,
                )]],
                result_type: gamma_type,
            },
        )))
    }
}

#[derive(Debug)]
pub struct FusedI64PairCell {
    current: RwLock<Arc<FusedI64PairRoot>>,
}
impl FusedI64PairCell {
    #[must_use]
    pub fn new(root: Arc<FusedI64PairRoot>) -> Self {
        Self {
            current: RwLock::new(root),
        }
    }
    #[must_use]
    pub fn snapshot(&self) -> Arc<FusedI64PairRoot> {
        self.current
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
    pub fn publish_registered(
        &self,
        candidate: FusedI64PairCandidate,
        anti: RelType,
        gamma: RelType,
    ) -> Result<
        (
            Arc<FusedI64PairRoot>,
            Option<(RelationDelta, RelationDelta)>,
        ),
        PhysicalExecutionError,
    > {
        let deltas = candidate.project_registered_deltas(anti, gamma)?;
        let mut current = self
            .current
            .write()
            .map_err(|_| PhysicalExecutionError::RuntimePublicationPoisoned)?;
        if !Arc::ptr_eq(&current, &candidate.source) {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        *current = Arc::clone(&candidate.successor);
        Ok((candidate.successor, deltas))
    }
}

#[cfg(test)]
mod cont92_tests {
    use super::*;
    use kernel_schema::{RelationSemantics, ScalarType, TypeExpr};
    use std::time::Instant;

    fn rel_type() -> RelType {
        RelType {
            columns: vec![TypeExpr::Scalar(ScalarType::I64)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![],
            },
        }
    }

    fn roots(n: usize) -> (Arc<FusedI64PairRoot>, Arc<FusedI64PairRoot>) {
        let rows = |start: i64, end: i64| {
            (start..end)
                .map(|key| vec![Value::I64(key)])
                .collect::<Vec<_>>()
        };
        let ids = [SemanticId::new(981), SemanticId::new(982)];
        let initial = [rows(0, n as i64), rows(1, n as i64 + 1)];
        let external = FusedI64PairRoot::install(RevisionId::new(0), ids, initial.clone()).unwrap();
        let linked =
            FusedI64PairRoot::install_linked_for_test(RevisionId::new(0), ids, initial).unwrap();
        (external, linked)
    }

    fn delta(removed: &[i64], inserted: &[i64]) -> RelationDelta {
        RelationDelta {
            removed: removed.iter().map(|k| vec![Value::I64(*k)]).collect(),
            inserted: inserted.iter().map(|k| vec![Value::I64(*k)]).collect(),
            result_type: rel_type(),
        }
    }

    #[test]
    fn external_order_matches_linked_physical_and_registered_output() {
        let (mut external, mut linked) = roots(1000);
        let retained_external = Arc::clone(&external);
        let retained_linked = Arc::clone(&linked);
        for i in 0..120 {
            let (side, removed, inserted) = match i % 6 {
                0 => (1, vec![], vec![0]),
                1 => (0, vec![], vec![0]),
                2 => (1, vec![0], vec![]),
                3 => (0, vec![0], vec![]),
                4 => (1, vec![1], vec![1]),
                _ => (0, vec![2], vec![2]),
            };
            let change = delta(&removed, &inserted);
            let target = RevisionId::new(i + 1);
            let a = external.prepare(side, target, &change).unwrap();
            let b = linked.prepare(side, target, &change).unwrap();
            let a_effect = a.project_registered_deltas(rel_type(), rel_type()).unwrap();
            let b_effect = b.project_registered_deltas(rel_type(), rel_type()).unwrap();
            assert_eq!(a_effect, b_effect);
            external = a.successor;
            linked = b.successor;
            assert_eq!(external.gamma_count(), linked.gamma_count());
            assert_eq!(external.anti_count(), linked.anti_count());
            assert_eq!(external.anti_rows().unwrap(), linked.anti_rows().unwrap());
            assert_eq!(
                external.storage_stats().live_handles,
                linked.storage_stats().live_handles
            );
        }
        assert_eq!(retained_external.revision(), RevisionId::new(0));
        assert_eq!(
            retained_external.anti_rows().unwrap(),
            retained_linked.anti_rows().unwrap()
        );
        let source = Arc::clone(&external);
        let codec = source
            .prepare_reencoding(0, 0, DirectChunkEncoding::RowMajor)
            .unwrap();
        assert!(
            codec
                .project_registered_deltas(rel_type(), rel_type())
                .unwrap()
                .is_none()
        );
        assert_eq!(codec.successor.gamma_count(), source.gamma_count());
        assert_eq!(
            codec.successor.anti_rows().unwrap(),
            source.anti_rows().unwrap()
        );
        let cell = FusedI64PairCell::new(external);
        let (_, effects) = cell
            .publish_registered(codec, rel_type(), rel_type())
            .unwrap();
        assert!(effects.is_none());
    }

    #[test]
    fn linear_class_frontier_matches_quadratic_oracle_for_distinct_left_keys() {
        let (root, _) = roots(1000);
        for k in [1, 8, 32, 128] {
            let distinct = (0..k).map(|x| x as i64 + 2001).collect::<Vec<_>>();
            let change = delta(&(0..k).map(|x| x as i64).collect::<Vec<_>>(), &distinct);
            let fast = root.prepare(0, RevisionId::new(1), &change).unwrap();
            let old = root
                .prepare_impl::<false, true, false>(0, RevisionId::new(1), &change)
                .unwrap();
            assert_eq!(fast.successor.gamma_count(), old.successor.gamma_count());
            assert_eq!(
                fast.successor.anti_rows().unwrap(),
                old.successor.anti_rows().unwrap()
            );
            assert_eq!(
                fast.project_registered_deltas(rel_type(), rel_type())
                    .unwrap(),
                old.project_registered_deltas(rel_type(), rel_type())
                    .unwrap()
            );
        }
    }

    #[test]
    fn matched_physical_replacement_preserves_fifo_generation_and_registered_effects() {
        let ids = [SemanticId::new(911), SemanticId::new(912)];
        let rows = |lo, hi| (lo..hi).map(|k| vec![Value::I64(k)]).collect::<Vec<_>>();
        let mut fast =
            FusedI64PairRoot::install(RevisionId::new(0), ids, [rows(0, 2048), rows(4096, 6144)])
                .unwrap();
        let mut oracle = Arc::clone(&fast);
        let retained = Arc::clone(&fast);
        let mut current_keys = (0..2048_i64).collect::<Vec<_>>();
        for revision in 1..=8_u64 {
            let k = match revision % 4 {
                0 => 1,
                1 => 8,
                2 => 64,
                _ => 512,
            };
            let remove = current_keys[..k].to_vec();
            let insert = (0..k)
                .map(|x| 10_000 + revision as i64 * 1024 + x as i64)
                .collect::<Vec<_>>();
            current_keys[..k].copy_from_slice(&insert);
            let change = delta(&remove, &insert);
            // Each branch must either succeed identically or reject identically.
            let next_fast = fast.prepare(0, RevisionId::new(revision + 1), &change);
            let next_old = oracle.prepare_impl::<true, false, false>(
                0,
                RevisionId::new(revision + 1),
                &change,
            );
            assert_eq!(next_fast.is_ok(), next_old.is_ok());
            if let (Ok(next_fast), Ok(next_old)) = (next_fast, next_old) {
                assert_eq!(
                    next_fast
                        .project_registered_deltas(rel_type(), rel_type())
                        .unwrap(),
                    next_old
                        .project_registered_deltas(rel_type(), rel_type())
                        .unwrap()
                );
                fast = next_fast.successor;
                oracle = next_old.successor;
                assert_eq!(fast.gamma_count(), oracle.gamma_count());
                assert_eq!(fast.anti_rows().unwrap(), oracle.anti_rows().unwrap());
                assert_eq!(fast.storage_stats(), oracle.storage_stats());
            }
        }
        assert_eq!(retained.revision(), RevisionId::new(0));
        assert_eq!(retained.anti_count(), 2048);
        assert_eq!(retained.anti_rows().unwrap().len(), 2048);
    }

    #[test]
    fn matched_physical_replacement_checks_multiple_generations() {
        let ids = [SemanticId::new(921), SemanticId::new(922)];
        let mut fast =
            FusedI64PairRoot::install(RevisionId::new(0), ids, [vec![vec![Value::I64(0)]], vec![]])
                .unwrap();
        let mut oracle = Arc::clone(&fast);
        for epoch in 1..=24 {
            let change = delta(&[epoch as i64 - 1], &[epoch as i64]);
            let a = fast.prepare(0, RevisionId::new(epoch), &change).unwrap();
            let b = oracle
                .prepare_impl::<true, false, false>(0, RevisionId::new(epoch), &change)
                .unwrap();
            assert_eq!(
                a.project_registered_deltas(rel_type(), rel_type()).unwrap(),
                b.project_registered_deltas(rel_type(), rel_type()).unwrap()
            );
            fast = a.successor;
            oracle = b.successor;
            assert_eq!(fast.relations[0].locations.len(), 1);
            assert_eq!(fast.anti_rows().unwrap(), oracle.anti_rows().unwrap());
            let handle = fast.relations[0]
                .class(epoch as i64)
                .unwrap()
                .first()
                .unwrap();
            let phys = fast.relations[0].locations.get(&handle).unwrap();
            assert_eq!(phys.slot, 0);
            assert_eq!(phys.generation, u64::from(epoch));
        }
    }

    #[test]
    fn matched_replacement_preserves_existing_freelist_and_codec_transitions() {
        let ids = [SemanticId::new(941), SemanticId::new(942)];
        let rows = |lo, hi| (lo..hi).map(|x| vec![Value::I64(x)]).collect::<Vec<_>>();
        let mut fast =
            FusedI64PairRoot::install(RevisionId::new(0), ids, [rows(0, 1024), rows(5000, 6000)])
                .unwrap();
        let mut baseline = Arc::clone(&fast);
        let cases = [
            (vec![0, 1, 2, 3], vec![2000]),
            (vec![4], vec![2001]),
            (vec![], vec![2002, 2003, 2004]),
            (vec![5, 6], vec![2005, 2006]),
            (vec![7, 8, 9], vec![]),
            (vec![10], vec![2007, 2008]),
            (vec![11], vec![2009]),
        ];
        for (index, (removed, inserted)) in cases.iter().enumerate() {
            if index == 6 {
                let a = fast
                    .prepare_reencoding(0, 0, DirectChunkEncoding::RowMajor)
                    .unwrap();
                let b = baseline
                    .prepare_reencoding(0, 0, DirectChunkEncoding::RowMajor)
                    .unwrap();
                fast = a.successor;
                baseline = b.successor;
            }
            let change = delta(removed, inserted);
            let target = RevisionId::new(index as u64 + 1);
            let a = fast.prepare(0, target, &change).unwrap();
            let b = baseline
                .prepare_impl::<true, false, false>(0, target, &change)
                .unwrap();
            assert_eq!(
                a.project_registered_deltas(rel_type(), rel_type()).unwrap(),
                b.project_registered_deltas(rel_type(), rel_type()).unwrap()
            );
            fast = a.successor;
            baseline = b.successor;
            assert_eq!(fast.gamma_count(), baseline.gamma_count());
            assert_eq!(fast.anti_rows().unwrap(), baseline.anti_rows().unwrap());
            assert_eq!(fast.storage_stats(), baseline.storage_stats());
        }
    }

    #[test]
    #[ignore = "CONT93 release full-prefix 44-pair matched replacement vs transient free-stack oracle"]
    fn matched_replacement_full_prefix_abba() {
        for k in [1, 8, 32, 128, 512] {
            let ids = [SemanticId::new(931), SemanticId::new(932)];
            let rows = |lo, hi| (lo..hi).map(|x| vec![Value::I64(x)]).collect::<Vec<_>>();
            let root = FusedI64PairRoot::install(
                RevisionId::new(0),
                ids,
                [rows(0, 20_000), rows(40_000, 60_000)],
            )
            .unwrap();
            let change = delta(
                &(0..k).map(i64::from).collect::<Vec<_>>(),
                &(0..k).map(|x| i64::from(x) + 20_000).collect::<Vec<_>>(),
            );
            for round in 0..44 {
                let run = |matched: bool| {
                    let cell = FusedI64PairCell::new(Arc::clone(&root));
                    let start = Instant::now();
                    let candidate = if matched {
                        root.prepare(0, RevisionId::new(1), &change).unwrap()
                    } else {
                        root.prepare_impl::<true, false, false>(0, RevisionId::new(1), &change)
                            .unwrap()
                    };
                    let (successor, effects) = cell
                        .publish_registered(candidate, rel_type(), rel_type())
                        .unwrap();
                    (
                        start.elapsed().as_nanos(),
                        successor.gamma_count(),
                        effects.unwrap(),
                        successor.storage_stats(),
                    )
                };
                let (fast, oracle) = if round % 2 == 0 {
                    (run(true), run(false))
                } else {
                    let b = run(false);
                    (run(true), b)
                };
                assert_eq!(
                    (&fast.1, &fast.2, &fast.3),
                    (&oracle.1, &oracle.2, &oracle.3)
                );
                println!("CONT93_MATCHED,{k},{round},{},{}", fast.0, oracle.0);
            }
        }
    }

    #[test]
    #[ignore = "CONT92 O(n²) touched-class output projection versus linear sorted frontier"]
    fn linear_class_frontier_full_prefix_abba() {
        for k in [1, 8, 32, 128, 512] {
            let ids = [SemanticId::new(991), SemanticId::new(992)];
            let rows = |lo, hi| (lo..hi).map(|x| vec![Value::I64(x)]).collect::<Vec<_>>();
            let root = FusedI64PairRoot::install(
                RevisionId::new(0),
                ids,
                [rows(0, 20_000), rows(40_000, 60_000)],
            )
            .unwrap();
            let change = delta(
                &(0..k).map(i64::from).collect::<Vec<_>>(),
                &(0..k).map(|x| i64::from(x) + 20_000).collect::<Vec<_>>(),
            );
            for round in 0..44 {
                let run = |linear: bool| {
                    let cell = FusedI64PairCell::new(Arc::clone(&root));
                    let start = Instant::now();
                    let candidate = if linear {
                        root.prepare(0, RevisionId::new(1), &change).unwrap()
                    } else {
                        root.prepare_impl::<false, true, false>(0, RevisionId::new(1), &change)
                            .unwrap()
                    };
                    let (new, effects) = cell
                        .publish_registered(candidate, rel_type(), rel_type())
                        .unwrap();
                    (
                        start.elapsed().as_nanos(),
                        new.gamma_count(),
                        effects.unwrap(),
                    )
                };
                let (fast, old) = if round % 2 == 0 {
                    (run(true), run(false))
                } else {
                    let b = run(false);
                    (run(true), b)
                };
                assert_eq!(fast.1, old.1);
                assert_eq!(fast.2, old.2);
                println!("CONT92_FRONTIER,{k},{round},{},{}", fast.0, old.0);
            }
        }
    }

    #[test]
    #[ignore = "CONT92 physical external FIFO-order vs linked-order; pinned release 44 AB/BA pairs"]
    fn external_vs_linked_full_gamma_cas_gate() {
        for n in [1000, 10000, 20000] {
            let (external, linked) = roots(n);
            for mode in ["insert", "mixed32"] {
                let change = if mode == "insert" {
                    delta(&[], &[0])
                } else {
                    delta(&(1..=32).collect::<Vec<_>>(), &vec![0; 32])
                };
                for round in 0..44 {
                    let run = |root: &Arc<FusedI64PairRoot>| {
                        let cell = FusedI64PairCell::new(Arc::clone(root));
                        let start = Instant::now();
                        let candidate = root.prepare(1, RevisionId::new(1), &change).unwrap();
                        let (next, effects) = cell
                            .publish_registered(candidate, rel_type(), rel_type())
                            .unwrap();
                        let ns = start.elapsed().as_nanos();
                        (ns, next.gamma_count(), effects.unwrap())
                    };
                    let (fast, slow) = if round % 2 == 0 {
                        (run(&external), run(&linked))
                    } else {
                        let b = run(&linked);
                        (run(&external), b)
                    };
                    assert_eq!(fast.1, slow.1);
                    assert_eq!(fast.2, slow.2);
                    println!("CONT92_ABBA,{n},{mode},{round},{},{}", fast.0, slow.0);
                }
            }
        }
    }
}

#[cfg(test)]
mod cont94_compact_tests {
    use super::*;
    use kernel_schema::{RelationSemantics, ScalarType, TypeExpr};
    use std::time::Instant;

    fn rel_type() -> RelType {
        RelType {
            columns: vec![TypeExpr::Scalar(ScalarType::I64)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![],
            },
        }
    }

    fn rows(start: i64, n: usize) -> Vec<Row> {
        (start..start + n as i64)
            .map(|v| vec![Value::I64(v)])
            .collect()
    }

    fn delta_for(k: usize) -> RelationDelta {
        RelationDelta {
            removed: rows(0, k),
            inserted: rows(20_000, k),
            result_type: rel_type(),
        }
    }

    #[test]
    fn compact_fifo_matches_paged_oracle_with_retained_and_duplicates() {
        let ids = [SemanticId::new(9901), SemanticId::new(9902)];
        let initial = [
            vec![
                vec![Value::I64(1)],
                vec![Value::I64(1)],
                vec![Value::I64(2)],
            ],
            vec![],
        ];
        let mut compact =
            FusedI64PairRoot::install(RevisionId::new(0), ids, initial.clone()).unwrap();
        let mut paged =
            FusedI64PairRoot::install_paged_fifo_for_test(RevisionId::new(0), ids, initial)
                .unwrap();
        let retained = Arc::clone(&compact);
        let changes = [
            RelationDelta {
                removed: vec![vec![Value::I64(1)]],
                inserted: vec![vec![Value::I64(2)]],
                result_type: rel_type(),
            },
            RelationDelta {
                removed: vec![vec![Value::I64(1)]],
                inserted: vec![vec![Value::I64(3)]],
                result_type: rel_type(),
            },
            RelationDelta {
                removed: vec![vec![Value::I64(2)]],
                inserted: vec![vec![Value::I64(2)]],
                result_type: rel_type(),
            },
            RelationDelta {
                removed: vec![vec![Value::I64(2)]],
                inserted: vec![vec![Value::I64(4)]],
                result_type: rel_type(),
            },
        ];
        let ty = rel_type();
        for (index, change) in changes.iter().enumerate() {
            let target = RevisionId::new(index as u64 + 1);
            let new_compact = compact.prepare(0, target, change).unwrap();
            let new_paged = paged.prepare(0, target, change).unwrap();
            assert_eq!(
                new_compact
                    .project_registered_deltas(ty.clone(), ty.clone())
                    .unwrap(),
                new_paged
                    .project_registered_deltas(ty.clone(), ty.clone())
                    .unwrap()
            );
            compact = new_compact.successor;
            paged = new_paged.successor;
            assert_eq!(compact.gamma_count(), paged.gamma_count());
            assert_eq!(compact.anti_rows().unwrap(), paged.anti_rows().unwrap());
            assert_eq!(compact.anti_count(), paged.anti_count());
        }
        assert_eq!(retained.anti_rows().unwrap().len(), 3);
    }

    #[test]
    fn compact_fifo_unique_and_duplicate_retained_estimates() {
        let ids = [SemanticId::new(9931), SemanticId::new(9932)];
        let unique = [rows(0, 20_000), rows(40_000, 20_000)];
        let inline = FusedI64PairRoot::install(RevisionId::new(0), ids, unique.clone()).unwrap();
        let paged =
            FusedI64PairRoot::install_paged_fifo_for_test(RevisionId::new(0), ids, unique).unwrap();
        let inline_bytes = inline.storage_stats().retained_bytes_estimate;
        let paged_bytes = paged.storage_stats().retained_bytes_estimate;
        assert!(inline_bytes < paged_bytes);
        assert_eq!(inline.anti_count(), paged.anti_count());
        eprintln!("CONT94_MEMORY,unique20000,{inline_bytes},{paged_bytes}");
        let duplicates = [vec![vec![Value::I64(7)]; 1024], Vec::new()];
        let inline =
            FusedI64PairRoot::install(RevisionId::new(0), ids, duplicates.clone()).unwrap();
        let paged =
            FusedI64PairRoot::install_paged_fifo_for_test(RevisionId::new(0), ids, duplicates)
                .unwrap();
        assert_eq!(inline.anti_rows().unwrap(), paged.anti_rows().unwrap());
        eprintln!(
            "CONT94_MEMORY,duplicate1024,{},{}",
            inline.storage_stats().retained_bytes_estimate,
            paged.storage_stats().retained_bytes_estimate
        );
    }

    #[test]
    #[ignore = "CONT94 same-binary release AB/BA: inline singleton class vs persistent paged FIFO"]
    fn compact_fifo_full_prefix_abba() {
        for k in [1, 8, 32, 128, 512] {
            let ids = [SemanticId::new(9901), SemanticId::new(9902)];
            let initial = [rows(0, 20_000), rows(40_000, 20_000)];
            let compact =
                FusedI64PairRoot::install(RevisionId::new(0), ids, initial.clone()).unwrap();
            let paged =
                FusedI64PairRoot::install_paged_fifo_for_test(RevisionId::new(0), ids, initial)
                    .unwrap();
            let change = delta_for(k);
            let ty = rel_type();
            for round in 0..44 {
                let run = |root: &Arc<FusedI64PairRoot>| {
                    let cell = FusedI64PairCell::new(Arc::clone(root));
                    let start = Instant::now();
                    let candidate = root.prepare(0, RevisionId::new(1), &change).unwrap();
                    let (_, effects) = cell
                        .publish_registered(candidate, ty.clone(), ty.clone())
                        .unwrap();
                    (start.elapsed().as_nanos(), effects.unwrap())
                };
                let (a, b) = if round % 2 == 0 {
                    (run(&compact), run(&paged))
                } else {
                    let b = run(&paged);
                    (run(&compact), b)
                };
                assert_eq!(a.1, b.1);
                println!("CONT94_COMPACT,{k},{round},{},{}", a.0, b.0);
            }
        }
    }
}

#[cfg(test)]
mod cont95_class_frontier_tests {
    use super::*;
    use kernel_schema::{RelationSemantics, ScalarType, TypeExpr};
    use std::time::Instant;

    fn ty() -> RelType {
        RelType {
            columns: vec![TypeExpr::Scalar(ScalarType::I64)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![],
            },
        }
    }
    fn rows(start: i64, count: usize) -> Vec<Row> {
        (start..start + count as i64)
            .map(|k| vec![Value::I64(k)])
            .collect()
    }
    fn delta(removed: Vec<Row>, inserted: Vec<Row>) -> RelationDelta {
        RelationDelta {
            removed,
            inserted,
            result_type: ty(),
        }
    }
    fn oracle_parity(
        root: &Arc<FusedI64PairRoot>,
        side: usize,
        target: u64,
        change: &RelationDelta,
    ) -> Arc<FusedI64PairRoot> {
        let actual = root.prepare(side, RevisionId::new(target), change);
        let baseline =
            root.prepare_impl::<true, true, false>(side, RevisionId::new(target), change);
        assert_eq!(actual.is_ok(), baseline.is_ok());
        let actual = actual.unwrap();
        let baseline = baseline.unwrap();
        assert_eq!(
            actual.successor.gamma_count(),
            baseline.successor.gamma_count()
        );
        assert_eq!(
            actual.successor.anti_count(),
            baseline.successor.anti_count()
        );
        assert_eq!(
            actual.successor.anti_rows().unwrap(),
            baseline.successor.anti_rows().unwrap()
        );
        assert_eq!(
            actual.project_registered_deltas(ty(), ty()).unwrap(),
            baseline.project_registered_deltas(ty(), ty()).unwrap()
        );
        assert_eq!(
            actual.successor.storage_stats().live_handles,
            baseline.successor.storage_stats().live_handles
        );
        actual.successor
    }

    #[test]
    fn certified_counts_match_rescan_oracle_across_sides_and_barriers() {
        let ids = [SemanticId::new(9501), SemanticId::new(9502)];
        let initial = [
            vec![
                vec![Value::I64(1)],
                vec![Value::I64(1)],
                vec![Value::I64(2)],
                vec![Value::I64(3)],
            ],
            vec![vec![Value::I64(1)], vec![Value::I64(4)]],
        ];
        let mut root = FusedI64PairRoot::install(RevisionId::new(0), ids, initial).unwrap();
        let retained = Arc::clone(&root);
        let steps = [
            (1, delta(rows(1, 1), rows(3, 1))),
            (0, delta(rows(1, 1), rows(5, 1))),
            (1, delta(rows(4, 1), rows(2, 1))),
            (0, delta(rows(2, 1), rows(1, 1))),
            (1, delta(rows(3, 1), rows(1, 1))),
            (0, delta(rows(1, 1), rows(6, 1))),
        ];
        for (round, (side, change)) in steps.iter().enumerate() {
            root = oracle_parity(&root, *side, (round + 1) as u64, change);
        }
        assert_eq!(retained.revision(), RevisionId::new(0));
        assert_eq!(retained.gamma_count(), 2);
        assert_eq!(retained.anti_count(), 2);
    }

    #[test]
    fn certified_counts_match_rescan_oracle_at_wide_multi_key_frontiers() {
        let ids = [SemanticId::new(9511), SemanticId::new(9512)];
        let root =
            FusedI64PairRoot::install(RevisionId::new(0), ids, [rows(0, 20_000), rows(0, 10_000)])
                .unwrap();
        for k in [1, 8, 32, 128, 512] {
            let delta_left = delta(rows(0, k), rows(25_000, k));
            oracle_parity(&root, 0, 1, &delta_left);
            let delta_right = delta(rows(0, k), rows(30_000, k));
            oracle_parity(&root, 1, 1, &delta_right);
        }
    }

    #[test]
    #[ignore = "CONT95 release pinned CPU, 44 AB/BA pairs: source-certified class count frontier vs repeated class-map lookups"]
    fn full_prefix_counts_vs_lookup_abba() {
        let ids = [SemanticId::new(9521), SemanticId::new(9522)];
        let root =
            FusedI64PairRoot::install(RevisionId::new(0), ids, [rows(0, 20_000), rows(0, 10_000)])
                .unwrap();
        for side in [0, 1] {
            for k in [1, 8, 32, 128, 512] {
                let change = delta(rows(0, k), rows(40_000, k));
                for round in 0..44 {
                    let run = |fused: bool| {
                        let cell = FusedI64PairCell::new(Arc::clone(&root));
                        let now = Instant::now();
                        let prepared = if fused {
                            root.prepare_impl::<true, true, true>(side, RevisionId::new(1), &change)
                                .unwrap()
                        } else {
                            root.prepare_impl::<true, true, false>(
                                side,
                                RevisionId::new(1),
                                &change,
                            )
                            .unwrap()
                        };
                        let (_, delta) = cell.publish_registered(prepared, ty(), ty()).unwrap();
                        (now.elapsed().as_nanos(), delta.unwrap())
                    };
                    let (new, old) = if round % 2 == 0 {
                        (run(true), run(false))
                    } else {
                        let old = run(false);
                        (run(true), old)
                    };
                    assert_eq!(new.1, old.1);
                    println!("CONT95_FRONTIER,{side},{k},{round},{},{}", new.0, old.0);
                }
            }
        }
    }
}

#[cfg(test)]
mod cont96_sorted_class_patch_tests {
    use super::*;
    use kernel_schema::{RelationSemantics, ScalarType, TypeExpr};
    use std::time::Instant;

    fn relation_type() -> RelType {
        RelType {
            columns: vec![TypeExpr::Scalar(ScalarType::I64)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![],
            },
        }
    }

    fn rows(start: i64, count: usize) -> Vec<Row> {
        (start..start + count as i64)
            .map(|value| vec![Value::I64(value)])
            .collect()
    }

    fn delta(removed: Vec<Row>, inserted: Vec<Row>) -> RelationDelta {
        RelationDelta {
            removed,
            inserted,
            result_type: relation_type(),
        }
    }

    fn compare(
        root: &Arc<FusedI64PairRoot>,
        side: usize,
        revision: u64,
        change: &RelationDelta,
    ) -> Arc<FusedI64PairRoot> {
        let new = root.prepare(side, RevisionId::new(revision), change);
        let old = root.prepare_impl::<true, true, true>(side, RevisionId::new(revision), change);
        assert_eq!(new.is_ok(), old.is_ok());
        let new = new.unwrap();
        let old = old.unwrap();
        assert_eq!(new.successor.gamma_count(), old.successor.gamma_count());
        assert_eq!(new.successor.anti_count(), old.successor.anti_count());
        assert_eq!(
            new.successor.anti_rows().unwrap(),
            old.successor.anti_rows().unwrap()
        );
        assert_eq!(
            new.project_registered_deltas(relation_type(), relation_type())
                .unwrap(),
            old.project_registered_deltas(relation_type(), relation_type())
                .unwrap(),
        );
        for side in 0..2 {
            let left = &new.successor.relations[side];
            let right = &old.successor.relations[side];
            let left_classes = left
                .classes
                .iter()
                .map(|(key, fifo)| (*key, fifo.iter().collect::<Vec<_>>()))
                .collect::<Vec<_>>();
            let right_classes = right
                .classes
                .iter()
                .map(|(key, fifo)| (*key, fifo.iter().collect::<Vec<_>>()))
                .collect::<Vec<_>>();
            assert_eq!(left_classes, right_classes);
            assert_eq!(
                left.locations
                    .iter()
                    .map(|(k, v)| (*k, *v))
                    .collect::<Vec<_>>(),
                right
                    .locations
                    .iter()
                    .map(|(k, v)| (*k, *v))
                    .collect::<Vec<_>>()
            );
        }
        let cell = FusedI64PairCell::new(Arc::clone(root));
        cell.publish_registered(new, relation_type(), relation_type())
            .unwrap()
            .0
    }

    #[test]
    fn sorted_patch_parity_multirevision_fifo_barriers_and_snapshot() {
        let initial = [
            vec![
                vec![Value::I64(1)],
                vec![Value::I64(2)],
                vec![Value::I64(1)],
            ],
            vec![vec![Value::I64(2)], vec![Value::I64(7)]],
        ];
        let mut root = FusedI64PairRoot::install(
            RevisionId::new(0),
            [SemanticId::new(961), SemanticId::new(962)],
            initial,
        )
        .unwrap();
        let retained = Arc::clone(&root);
        let changes = [
            (0, delta(rows(1, 2), rows(8, 2))),
            (1, delta(rows(2, 1), rows(1, 1))),
            (0, delta(rows(8, 1), rows(1, 2))),
            (1, delta(rows(1, 1), rows(8, 1))),
            (0, delta(rows(1, 1), rows(9, 1))),
            (1, delta(rows(8, 1), rows(2, 1))),
        ];
        for (index, (side, change)) in changes.iter().enumerate() {
            root = compare(&root, *side, (index + 1) as u64, change);
        }
        assert_eq!(retained.revision(), RevisionId::new(0));
        assert_eq!(retained.gamma_count(), 1);
        assert_eq!(retained.anti_count(), 2);
    }

    #[test]
    fn sorted_patch_parity_wide_and_invalid_delta() {
        let root = FusedI64PairRoot::install(
            RevisionId::new(0),
            [SemanticId::new(963), SemanticId::new(964)],
            [rows(0, 20_000), rows(0, 10_000)],
        )
        .unwrap();
        for side in 0..2 {
            for k in [1, 8, 32, 128, 512] {
                compare(&root, side, 1, &delta(rows(0, k), rows(30_000, k)));
                compare(&root, side, 1, &delta(rows(0, k), rows(0, k)));
                let invalid = delta(rows(50_000, 1), rows(30_000, 1));
                assert!(root.prepare(side, RevisionId::new(1), &invalid).is_err());
            }
        }
    }

    #[test]
    #[ignore = "CONT96 full-prefix sorted-patch vs BTreeMap class edits, release CPU pinned 44 AB/BA pairs"]
    fn sorted_patch_public_output_abba() {
        let root = FusedI64PairRoot::install(
            RevisionId::new(0),
            [SemanticId::new(965), SemanticId::new(966)],
            [rows(0, 20_000), rows(0, 10_000)],
        )
        .unwrap();
        for side in [0, 1] {
            for k in [1, 8, 32, 128, 512] {
                let change = delta(rows(0, k), rows(30_000, k));
                for round in 0..44 {
                    let run = |sorted: bool| {
                        let cell = FusedI64PairCell::new(Arc::clone(&root));
                        let clock = Instant::now();
                        let candidate = if sorted {
                            root.prepare(side, RevisionId::new(1), &change).unwrap()
                        } else {
                            root.prepare_impl::<true, true, true>(side, RevisionId::new(1), &change)
                                .unwrap()
                        };
                        let (_, projected) = cell
                            .publish_registered(candidate, relation_type(), relation_type())
                            .unwrap();
                        (clock.elapsed().as_nanos(), projected.unwrap())
                    };
                    let (new, old) = if round % 2 == 0 {
                        (run(true), run(false))
                    } else {
                        let old = run(false);
                        (run(true), old)
                    };
                    assert_eq!(new.1, old.1);
                    println!("CONT96_SORTED,{side},{k},{round},{},{}", new.0, old.0);
                }
            }
        }
    }
}

#[cfg(test)]
mod cont98_slot_layout_tests {
    use super::*;
    use kernel_schema::{RelationSemantics, ScalarType, TypeExpr};
    use std::hint::black_box;
    use std::time::Instant;

    fn relation_type() -> RelType {
        RelType {
            columns: vec![TypeExpr::Scalar(ScalarType::I64)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![],
            },
        }
    }

    fn rows(start: i64, n: usize) -> Vec<Row> {
        (start..start + n as i64)
            .map(|key| vec![Value::I64(key)])
            .collect()
    }

    fn delta(removed: Vec<Row>, inserted: Vec<Row>) -> RelationDelta {
        RelationDelta {
            removed,
            inserted,
            result_type: relation_type(),
        }
    }

    fn roots(n: usize) -> (Arc<FusedI64PairRoot>, Arc<FusedI64PairRoot>) {
        let initial = [rows(0, n), rows(1, n)];
        let ids = [SemanticId::new(98981), SemanticId::new(98982)];
        (
            FusedI64PairRoot::install(RevisionId::new(0), ids, initial.clone()).unwrap(),
            FusedI64PairRoot::install_external_linked_layout_for_test(
                RevisionId::new(0),
                ids,
                initial,
            )
            .unwrap(),
        )
    }

    #[test]
    fn compact_slot_metadata_is_mutually_exclusive_and_smaller() {
        let (compact, linked) = roots(20_000);
        assert_eq!(ChunkAuthority62::slot_size_pair_for_test(), (64, 16));
        for side in 0..2 {
            let a = compact.relations[side].physical.layout_stats_for_test();
            let b = linked.relations[side].physical.layout_stats_for_test();
            assert!(a.3 && a.4 && b.3 && !b.4);
            assert_eq!(a.0, b.0);
            assert_eq!(a.1, b.1);
            assert_eq!(a.2, a.0 * 32 * 16);
            assert_eq!(b.2, b.0 * 32 * 64);
        }
        let a = compact.storage_stats();
        let b = linked.storage_stats();
        assert_eq!(a.live_handles, b.live_handles);
        assert_eq!(a.classes, b.classes);
        println!(
            "CONT98_MEM_SLOTS,compact_bytes={},linked_bytes={},difference={}",
            a.retained_bytes_estimate,
            b.retained_bytes_estimate,
            b.retained_bytes_estimate - a.retained_bytes_estimate
        );
        assert_eq!(
            b.retained_bytes_estimate - a.retained_bytes_estimate,
            40_000 * 48
        );
    }

    #[test]
    fn compact_layout_multirevision_fifo_generations_codec_and_cas_parity() {
        let initial = [
            (0..64).flat_map(|_| rows(0, 5)).collect::<Vec<_>>(),
            (0..64).flat_map(|_| rows(0, 5)).collect::<Vec<_>>(),
        ];
        let ids = [SemanticId::new(98981), SemanticId::new(98982)];
        let mut compact =
            FusedI64PairRoot::install(RevisionId::new(0), ids, initial.clone()).unwrap();
        let mut linked = FusedI64PairRoot::install_external_linked_layout_for_test(
            RevisionId::new(0),
            ids,
            initial,
        )
        .unwrap();
        let retained_compact = Arc::clone(&compact);
        let retained_linked = Arc::clone(&linked);
        for step in 0..96u64 {
            let side = (step as usize) % 2;
            let change = match step % 8 {
                0 => delta(vec![], rows(0, 2)),
                1 => delta(rows(0, 1), vec![]),
                2 => delta(rows(1, 1), rows(20_000 + step as i64, 1)),
                3 => delta(vec![], rows(0, 3)),
                4 => delta(rows(0, 2), rows(1, 2)),
                5 => delta(rows(1, 1), rows(0, 1)),
                6 => delta(vec![], rows(2, 2)),
                _ => delta(rows(2, 2), vec![]),
            };
            let target = RevisionId::new(step + 1);
            let prepared_compact = compact.prepare(side, target, &change).unwrap();
            let prepared_linked = linked.prepare(side, target, &change).unwrap();
            assert_eq!(
                prepared_compact
                    .project_registered_deltas(relation_type(), relation_type())
                    .unwrap(),
                prepared_linked
                    .project_registered_deltas(relation_type(), relation_type())
                    .unwrap()
            );
            let old_compact = Arc::clone(&compact);
            let old_linked = Arc::clone(&linked);
            let cell_compact = FusedI64PairCell::new(Arc::clone(&compact));
            let cell_linked = FusedI64PairCell::new(Arc::clone(&linked));
            let candidate_compact = compact.prepare(side, target, &change).unwrap();
            let candidate_linked = linked.prepare(side, target, &change).unwrap();
            let (a, effect_a) = cell_compact
                .publish_registered(prepared_compact, relation_type(), relation_type())
                .unwrap();
            let (b, effect_b) = cell_linked
                .publish_registered(prepared_linked, relation_type(), relation_type())
                .unwrap();
            assert_eq!(effect_a, effect_b);
            assert!(
                cell_compact
                    .publish_registered(candidate_compact, relation_type(), relation_type())
                    .is_err()
            );
            assert!(
                cell_linked
                    .publish_registered(candidate_linked, relation_type(), relation_type())
                    .is_err()
            );
            compact = a;
            linked = b;
            assert_eq!(compact.gamma_count(), linked.gamma_count());
            assert_eq!(compact.anti_count(), linked.anti_count());
            assert_eq!(compact.anti_rows().unwrap(), linked.anti_rows().unwrap());
            for r in [&old_compact, &old_linked] {
                assert_eq!(r.revision(), RevisionId::new(step));
            }
            if step % 13 == 0 {
                let encoding = match step % 3 {
                    0 => DirectChunkEncoding::RowMajor,
                    1 => DirectChunkEncoding::ColumnMajor,
                    _ => DirectChunkEncoding::TypedColumns,
                };
                let ca = compact
                    .prepare_reencoding(side, (step as usize / 13) % 32, encoding)
                    .unwrap();
                let cb = linked
                    .prepare_reencoding(side, (step as usize / 13) % 32, encoding)
                    .unwrap();
                assert_eq!(
                    ca.project_registered_deltas(relation_type(), relation_type())
                        .unwrap(),
                    None
                );
                assert_eq!(
                    cb.project_registered_deltas(relation_type(), relation_type())
                        .unwrap(),
                    None
                );
                compact = ca.successor;
                linked = cb.successor;
            }
        }
        assert_eq!(retained_compact.revision(), RevisionId::new(0));
        assert_eq!(
            retained_compact.anti_rows().unwrap(),
            retained_linked.anti_rows().unwrap()
        );
    }

    #[test]
    #[ignore = "CONT98 separate-process RSS, Linux /proc VmRSS/VmHWM 96 retained immutable roots"]
    fn retained_history_rss_by_layout() {
        let linked = std::env::var("CONT98_LINKED_LAYOUT").as_deref() == Ok("1");
        let initial = [rows(0, 20_000), rows(1, 20_000)];
        let ids = [SemanticId::new(98981), SemanticId::new(98982)];
        let mut root = if linked {
            FusedI64PairRoot::install_external_linked_layout_for_test(
                RevisionId::new(0),
                ids,
                initial,
            )
            .unwrap()
        } else {
            FusedI64PairRoot::install(RevisionId::new(0), ids, initial).unwrap()
        };
        let rss = || {
            let content = std::fs::read_to_string("/proc/self/status").unwrap();
            let parse = |key: &str| {
                content
                    .lines()
                    .find_map(|line| {
                        line.strip_prefix(key)
                            .and_then(|v| v.split_whitespace().next())
                            .and_then(|v| v.parse::<usize>().ok())
                    })
                    .unwrap_or(0)
            };
            (parse("VmRSS:"), parse("VmHWM:"))
        };
        let start = rss();
        let mut history = vec![Arc::clone(&root)];
        for step in 0..96u64 {
            let before = if step % 2 == 0 {
                rows(1, 128)
            } else {
                rows(30_000, 128)
            };
            let after = if step % 2 == 0 {
                rows(30_000, 128)
            } else {
                rows(1, 128)
            };
            let change = delta(before, after);
            let candidate = root.prepare(0, RevisionId::new(step + 1), &change).unwrap();
            let cell = FusedI64PairCell::new(Arc::clone(&root));
            root = cell
                .publish_registered(candidate, relation_type(), relation_type())
                .unwrap()
                .0;
            history.push(Arc::clone(&root));
        }
        let end = rss();
        println!(
            "CONT98_RSS,layout={},root_estimated_bytes={},root_count={},rss_start_kb={},rss_end_kb={},rss_delta_kb={},peak_kb={},gamma={}",
            if linked { "linked" } else { "compact" },
            root.storage_stats().retained_bytes_estimate,
            history.len(),
            start.0,
            end.0,
            end.0.saturating_sub(start.0),
            end.1,
            root.gamma_count()
        );
        assert_eq!(history[0].revision(), RevisionId::new(0));
        assert_eq!(root.revision(), RevisionId::new(96));
        assert_eq!(history[0].gamma_count(), 19_999);
        black_box(history);
    }

    #[test]
    #[ignore = "CONT98 release full-prefix two-layout AB/BA 3 source sizes x 2 sides x 6 deltas x 44 pairs"]
    fn full_prefix_compact_vs_linked_external_abba() {
        for n in [1_000, 10_000, 20_000] {
            let (compact, linked) = roots(n);
            for side in [0, 1] {
                for k in [0, 1, 8, 32, 128, 512] {
                    let change = if k == 0 {
                        delta(vec![], rows(30_000, 1))
                    } else {
                        delta(rows(1, k), rows(30_000, k))
                    };
                    for round in 0..44 {
                        let run = |root: &Arc<FusedI64PairRoot>| {
                            let cell = FusedI64PairCell::new(Arc::clone(root));
                            let clock = Instant::now();
                            let candidate =
                                root.prepare(side, RevisionId::new(1), &change).unwrap();
                            let (next, output) = cell
                                .publish_registered(candidate, relation_type(), relation_type())
                                .unwrap();
                            let elapsed = clock.elapsed().as_nanos();
                            black_box(next);
                            (elapsed, output)
                        };
                        let (a, b) = if round % 2 == 0 {
                            (run(&compact), run(&linked))
                        } else {
                            let b = run(&linked);
                            (run(&compact), b)
                        };
                        assert_eq!(a.1, b.1);
                        println!("CONT98_ABBA,{n},{side},{k},{round},{},{}", a.0, b.0);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod cont99_retention_tests {
    use super::*;
    use kernel_schema::{RelationSemantics, ScalarType, TypeExpr};
    use std::hint::black_box;

    fn relation_type() -> RelType {
        RelType {
            columns: vec![TypeExpr::Scalar(ScalarType::I64)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![],
            },
        }
    }

    fn rows(start: i64, n: usize) -> Vec<Row> {
        (start..start + n as i64)
            .map(|key| vec![Value::I64(key)])
            .collect()
    }

    fn rss() -> (usize, usize) {
        let contents = std::fs::read_to_string("/proc/self/status").unwrap();
        let value = |prefix: &str| {
            contents
                .lines()
                .find_map(|line| {
                    line.strip_prefix(prefix)
                        .and_then(|v| v.split_whitespace().next())
                        .and_then(|v| v.parse::<usize>().ok())
                })
                .unwrap_or(0)
        };
        (value("VmRSS:"), value("VmHWM:"))
    }

    #[test]
    #[ignore = "CONT99 isolated release allocator/root-retention oracle; run exactly one test per process"]
    fn allocation_and_long_history_probe() {
        let layout = std::env::var("CONT99_LAYOUT").unwrap_or_else(|_| "compact".into());
        assert!(layout == "compact" || layout == "linked");
        let side = std::env::var("CONT99_SIDE")
            .ok()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(0);
        assert!(side <= 1);
        let n = std::env::var("CONT99_N")
            .ok()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(20_000);
        let k = std::env::var("CONT99_K")
            .ok()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(128);
        let steps = std::env::var("CONT99_STEPS")
            .ok()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(256);
        assert!(k > 0 && k < n && n < 30_000 && steps > 0);
        let ids = [SemanticId::new(98981), SemanticId::new(98982)];
        let before = rss();
        let mut root = if layout == "linked" {
            FusedI64PairRoot::install_external_linked_layout_for_test(
                RevisionId::new(0),
                ids,
                [rows(0, n), rows(1, n)],
            )
        } else {
            FusedI64PairRoot::install(RevisionId::new(0), ids, [rows(0, n), rows(1, n)])
        }
        .unwrap();
        let mut history = Vec::with_capacity(steps + 1);
        history.push(Arc::clone(&root));
        for step in 0..steps {
            let (removed, inserted) = if step % 2 == 0 {
                (rows(1, k), rows(30_000, k))
            } else {
                (rows(30_000, k), rows(1, k))
            };
            let delta = RelationDelta {
                inserted,
                removed,
                result_type: relation_type(),
            };
            let candidate = root
                .prepare(side, RevisionId::new((step + 1) as u64), &delta)
                .unwrap();
            let cell = FusedI64PairCell::new(Arc::clone(&root));
            let (next, output) = cell
                .publish_registered(candidate, relation_type(), relation_type())
                .unwrap();
            assert!(output.is_some());
            root = next;
            history.push(Arc::clone(&root));
        }
        assert_eq!(root.revision(), RevisionId::new(steps as u64));
        assert_eq!(history[0].revision(), RevisionId::new(0));
        assert_eq!(history[0].gamma_count(), (n - 1) as u128);
        assert_eq!(
            root.gamma_count(),
            if steps % 2 == 0 {
                (n - 1) as u128
            } else {
                (n - 1 - k) as u128
            }
        );
        let retained_rss = rss();
        let (unique_chunks, unique_metadata_bytes) = {
            let mut seen = std::collections::HashSet::new();
            let mut chunks = 0usize;
            let mut bytes = 0usize;
            for snapshot in &history {
                for relation in &snapshot.relations {
                    for (id, capacity) in relation.physical.physical_chunk_metadata_for_test() {
                        if seen.insert(id) {
                            chunks += 1;
                            bytes += capacity;
                        }
                    }
                }
            }
            (chunks, bytes)
        };
        let structural = root.storage_stats().retained_bytes_estimate;
        black_box(&history);
        drop(root);
        drop(history);
        let final_rss = rss();
        println!(
            "CONT99_RETENTION,layout={layout},side={side},n={n},k={k},steps={steps},rss_before_kb={},rss_retained_kb={},rss_after_drop_kb={},rss_hwm_kb={},root_estimate={structural},unique_physical_chunks={unique_chunks},unique_chunk_metadata_bytes={unique_metadata_bytes}",
            before.0, retained_rss.0, final_rss.0, retained_rss.1,
        );
    }

    #[test]
    #[ignore = "CONT99 pinned 1025 immutable roots, same-source AB/BA full-prefix release probe"]
    fn pinned_history_full_prefix_abba() {
        use std::time::Instant;
        let n = 20_000;
        let ids = [SemanticId::new(98981), SemanticId::new(98982)];
        let initialize = |linked: bool| {
            let mut root = if linked {
                FusedI64PairRoot::install_external_linked_layout_for_test(
                    RevisionId::new(0),
                    ids,
                    [rows(0, n), rows(1, n)],
                )
            } else {
                FusedI64PairRoot::install(RevisionId::new(0), ids, [rows(0, n), rows(1, n)])
            }
            .unwrap();
            let mut history = Vec::with_capacity(1025);
            history.push(Arc::clone(&root));
            for step in 0..1024 {
                let delta = RelationDelta {
                    inserted: if step % 2 == 0 {
                        rows(30_000, 128)
                    } else {
                        rows(1, 128)
                    },
                    removed: if step % 2 == 0 {
                        rows(1, 128)
                    } else {
                        rows(30_000, 128)
                    },
                    result_type: relation_type(),
                };
                let candidate = root
                    .prepare(0, RevisionId::new((step + 1) as u64), &delta)
                    .unwrap();
                root = FusedI64PairCell::new(Arc::clone(&root))
                    .publish_registered(candidate, relation_type(), relation_type())
                    .unwrap()
                    .0;
                history.push(Arc::clone(&root));
            }
            (root, history)
        };
        let (compact, compact_history) = initialize(false);
        let (linked, linked_history) = initialize(true);
        assert_eq!(compact.revision(), linked.revision());
        for side in [0, 1] {
            for k in [0, 1, 128, 512] {
                let delta = RelationDelta {
                    inserted: rows(40_000, if k == 0 { 1 } else { k }),
                    removed: if k == 0 { vec![] } else { rows(1, k) },
                    result_type: relation_type(),
                };
                let run = |root: &Arc<FusedI64PairRoot>| {
                    let cell = FusedI64PairCell::new(Arc::clone(root));
                    let start = Instant::now();
                    let prepared = root.prepare(side, RevisionId::new(1025), &delta).unwrap();
                    let (next, output) = cell
                        .publish_registered(prepared, relation_type(), relation_type())
                        .unwrap();
                    let ns = start.elapsed().as_nanos();
                    black_box(next);
                    (ns, output)
                };
                for round in 0..44 {
                    let (a, b) = if round % 2 == 0 {
                        (run(&compact), run(&linked))
                    } else {
                        let b = run(&linked);
                        (run(&compact), b)
                    };
                    assert_eq!(a.1, b.1);
                    println!("CONT99_PINNED_ABBA,{side},{k},{round},{},{}", a.0, b.0);
                }
            }
        }
        black_box(compact_history);
        black_box(linked_history);
    }
}

#[cfg(test)]
mod cont102_provenance_tests {
    use super::*;
    use kernel_schema::{RelationSemantics, ScalarType, TypeExpr};
    use std::{hint::black_box, io::Write, time::Instant};

    fn ty() -> RelType {
        RelType {
            columns: vec![TypeExpr::Scalar(ScalarType::I64)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![],
            },
        }
    }
    fn source(n: usize) -> Arc<FusedI64PairRoot> {
        FusedI64PairRoot::install(
            RevisionId::new(0),
            [SemanticId::new(42), SemanticId::new(43)],
            [
                (0..n).map(|i| vec![Value::I64(i as i64)]).collect(),
                (1..=n).map(|i| vec![Value::I64(i as i64)]).collect(),
            ],
        )
        .unwrap()
    }
    fn delta(k: usize) -> RelationDelta {
        RelationDelta {
            removed: (1..=k).map(|i| vec![Value::I64(i as i64)]).collect(),
            inserted: (0..k.max(1))
                .map(|i| vec![Value::I64(40000 + i as i64)])
                .collect(),
            result_type: ty(),
        }
    }
    fn timed(
        root: &Arc<FusedI64PairRoot>,
        side: usize,
        delta: &RelationDelta,
        physical: bool,
    ) -> (
        u128,
        Option<(RelationDelta, RelationDelta)>,
        Arc<FusedI64PairRoot>,
    ) {
        let cell = FusedI64PairCell::new(Arc::clone(root));
        let start = Instant::now();
        let candidate = root.prepare(side, RevisionId::new(1), delta).unwrap();
        let output = if physical {
            candidate
                .project_registered_deltas_physical_for_test(ty(), ty())
                .unwrap()
        } else {
            candidate.project_registered_deltas(ty(), ty()).unwrap()
        };
        let mut current = cell.current.write().unwrap();
        assert!(Arc::ptr_eq(&current, &candidate.source));
        *current = Arc::clone(&candidate.successor);
        drop(current);
        let elapsed = start.elapsed().as_nanos();
        black_box(&candidate.successor);
        (elapsed, output, candidate.successor)
    }
    #[test]
    fn exact_anti_output_provenance_parity() {
        let mut a = source(1000);
        for step in 1..=96 {
            let side = step % 2;
            let k = if step % 4 == 0 { 32 } else { 1 };
            let changes = RelationDelta {
                removed: (1..=k).map(|i| vec![Value::I64(i)]).collect(),
                inserted: (1..=k).map(|i| vec![Value::I64(i)]).collect(),
                result_type: ty(),
            };
            let candidate = a
                .prepare(side, RevisionId::new(step as u64), &changes)
                .unwrap();
            assert_eq!(
                candidate.project_registered_deltas(ty(), ty()).unwrap(),
                candidate
                    .project_registered_deltas_physical_for_test(ty(), ty())
                    .unwrap()
            );
            a = FusedI64PairCell::new(Arc::clone(&a))
                .publish_registered(candidate, ty(), ty())
                .unwrap()
                .0;
            if step % 8 == 0 {
                let (recovered, _) =
                    FusedI64PairRoot::decode_snapshot_v1(&a.encode_snapshot_v1(42).unwrap())
                        .unwrap();
                assert_eq!(a.anti_rows().unwrap(), recovered.anti_rows().unwrap());
            }
        }
    }
    #[test]
    #[ignore = "CONT102 release 132 AB/BA pairs complete-prefix provenance events vs physical materialization"]
    fn full_prefix_provenance_abba() {
        let path = std::env::var("CONT102_CSV").unwrap();
        let mut f = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
        writeln!(f, "source,side,change,pair,order,event_ns,physical_ns").unwrap();
        for n in [1000usize, 10000, 20000] {
            let root = source(n);
            for side in [0, 1] {
                for k in [0usize, 1, 8, 32, 128, 512] {
                    let d = delta(k);
                    for pair in 0..132 {
                        let (a, b) = if pair % 2 == 0 {
                            (timed(&root, side, &d, false), timed(&root, side, &d, true))
                        } else {
                            let b = timed(&root, side, &d, true);
                            (timed(&root, side, &d, false), b)
                        };
                        assert_eq!(a.1, b.1);
                        assert_eq!(a.2.gamma_count(), b.2.gamma_count());
                        writeln!(
                            f,
                            "{n},{side},{k},{pair},{},{},{}",
                            if pair % 2 == 0 { "AB" } else { "BA" },
                            a.0,
                            b.0
                        )
                        .unwrap();
                    }
                }
            }
        }
    }
}
