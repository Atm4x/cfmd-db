mod class_pages;
mod ordered_pages;
mod product_birth1125;
pub use product_birth1125::{B1ProductAxis1125, B1ProductBirth1125, B1ProductRange1125};
mod source_gamma_support662;
use super::quotient::CanonicalKeyScratch;
use super::{
    CanonicalRowKey, Change, ExactDelta, ExactDeltaSink, ExactDeltaView, FineChange,
    FineChangeKind, PlannedDeltaEffect, PreparedRewrite, PreparedStructuralRewrite, RelExpr,
    RelQueryError, RelType, RelationDeltaView, RelationValue, RewriteActionLaw, RewriteEffect,
    RewriteFootprint, RewriteSpec, Row, SemanticWriteCoordinate, StructuralRewriteEffect, Value,
    bidirectional_unmatched_semantic_rows, canonical_row_key, project_rows, rel_delta_optimized,
    relation_column_equivalences, relation_value_from_rows, validate_query_equivalence,
    value_shape_matches_type,
};
use cfmd_allocator::MetadataAllocation;
use class_pages::{CanonicalClassPages, CanonicalClassPagesProbe, from_sorted_class_pages1681};
use kernel_persistent::{
    PersistentOrdMap, PersistentOrdMapIter, PersistentOrdMapStorageProbe, PersistentOrdSet,
    PersistentVec,
};
use ordered_pages::{
    OrderedHandleLookupCursor, OrderedOccurrencePages, OrderedOccurrencePagesProbe,
};
pub use source_gamma_support662::{SourceGammaSupportImage662, SourceGammaSupportKind662};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet, BinaryHeap},
    sync::Arc,
};

type OccurrenceHandle = kernel_types::StableRowHandle;
type NativeHandleMap1682 = kernel_persistent::AllocatedOrdMap1257<
    OccurrenceHandle,
    (),
    crate::ReplayBackingAllocation1257,
>;
type NativeHandleIter1682<'a> = kernel_persistent::AllocatedOrdMapIter1257<
    'a,
    OccurrenceHandle,
    (),
    crate::ReplayBackingAllocation1257,
>;
type NativeHandleProbe1682 =
    PersistentOrdMapStorageProbe<OccurrenceHandle, (), crate::ReplayBackingAllocation1257>;

fn build_sorted_handle_map1682(
    handles: impl Iterator<Item = OccurrenceHandle>,
    count: usize,
) -> Option<NativeHandleMap1682> {
    NativeHandleMap1682::from_sorted_compact_stream1655(
        handles.map(|h| (h, ())),
        count,
        Default::default(),
    )
}

// Every column/id coordinate has a single retained posting authority.
// The per-type buckets are the only persistent stable-handle postings.
fn for_each_typed_indexed_entity(
    value: &Value,
    mut emit: impl FnMut(kernel_types::SemanticId, kernel_types::EntityId),
) {
    match value {
        Value::HistoricalEntityId { entity_type, id }
        | Value::LiveEntityRef { entity_type, id } => emit(*entity_type, *id),
        _ => {
            let mut identities = Vec::new_in(MetadataAllocation);
            value.visit_typed_entity_references(&mut |ty, id| identities.push((ty, id)));
            identities.sort_unstable();
            identities.dedup();
            for (ty, id) in identities {
                emit(ty, id);
            }
        }
    }
}

fn for_each_indexed_entity(value: &Value, mut emit: impl FnMut(kernel_types::EntityId)) {
    let mut ids = Vec::new();
    for_each_typed_indexed_entity(value, |_, id| ids.push(id));
    ids.sort_unstable();
    ids.dedup();
    for id in ids {
        emit(id);
    }
}

#[derive(Debug, Clone)]
enum OccurrenceHandles {
    Empty,
    One(OccurrenceHandle),
    Ordered(NativeHandleMap1682),
    // Positional input belongs to the bulk builder (and generic posting
    // fixtures), never to a published native B1 class or posting.
    Positional(Arc<Vec<OccurrenceHandle, MetadataAllocation>>),
}

enum OccurrenceHandlesIter<'a> {
    Empty,
    One(Option<&'a OccurrenceHandle>),
    Ordered(NativeHandleIter1682<'a>),
    Positional(std::slice::Iter<'a, OccurrenceHandle>),
}

impl<'a> Iterator for OccurrenceHandlesIter<'a> {
    type Item = &'a OccurrenceHandle;

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Empty => None,
            Self::One(value) => value.take(),
            Self::Ordered(iter) => iter.next().map(|(h, _)| h),
            Self::Positional(iter) => iter.next(),
        }
    }
}

impl OccurrenceHandles {
    fn len(&self) -> usize {
        match self {
            Self::Empty => 0,
            Self::One(_) => 1,
            Self::Ordered(handles) => handles.len(),
            Self::Positional(handles) => handles.len(),
        }
    }

    fn iter_from(&self, start: usize) -> OccurrenceHandlesIter<'_> {
        match self {
            Self::Empty => OccurrenceHandlesIter::Empty,
            Self::One(handle) => OccurrenceHandlesIter::One((start == 0).then_some(handle)),
            Self::Ordered(handles) => {
                OccurrenceHandlesIter::Ordered(handles.iter_from_rank1103(start))
            }
            Self::Positional(handles) => {
                OccurrenceHandlesIter::Positional(handles[start.min(handles.len())..].iter())
            }
        }
    }

    fn get(&self, index: usize) -> Option<&OccurrenceHandle> {
        match self {
            Self::Empty => None,
            Self::One(handle) => (index == 0).then_some(handle),
            Self::Ordered(handles) => handles.key_at_rank(index),
            Self::Positional(handles) => handles.get(index),
        }
    }

    fn structural_node_count(&self) -> usize {
        match self {
            Self::Ordered(handles) => handles.structural_node_count(),
            Self::Positional(_) => panic!("unsealed occurrence build owner"),
            Self::Empty | Self::One(_) => 0,
        }
    }

    fn shared_structural_node_count_with(&self, other: &Self) -> usize {
        match (self, other) {
            (Self::Ordered(left), Self::Ordered(right)) => {
                left.shared_structural_node_count_with(right)
            }
            _ => 0,
        }
    }

    #[cfg(test)]
    fn shares_storage_with(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Ordered(left), Self::Ordered(right)) => left.shares_root_with(right),
            _ => false,
        }
    }

    fn unique_storage_probe_against(&self, other: &Self) -> Option<NativeHandleProbe1682> {
        let Self::Ordered(left) = self else {
            return None;
        };
        let empty = NativeHandleMap1682::default();
        let right = match other {
            Self::Ordered(right) => right,
            _ => &empty,
        };
        Some(left.unique_storage_probe_against(right))
    }
}

/// Native B1 classes are ordered by stable handle, not by the timing of
/// individual edits. Cardinality, membership and FIFO all use the same root.
#[derive(Debug, Clone)]
struct OccurrenceBucket {
    handles: OccurrenceHandles,
}

impl PartialEq for OccurrenceBucket {
    fn eq(&self, other: &Self) -> bool {
        match (&self.handles, &other.handles) {
            (OccurrenceHandles::Ordered(left), OccurrenceHandles::Ordered(right)) => left == right,
            _ => self.len() == other.len() && self.iter().eq(other.iter()),
        }
    }
}

impl Eq for OccurrenceBucket {}

impl OccurrenceBucket {
    fn empty() -> Self {
        Self {
            handles: OccurrenceHandles::Empty,
        }
    }

    fn single(handle: OccurrenceHandle) -> Self {
        Self {
            handles: OccurrenceHandles::One(handle),
        }
    }

    fn try_from_sorted1103(mut handles: Vec<OccurrenceHandle>) -> Result<Self, RelQueryError> {
        Ok(match handles.len() {
            0 => Self::empty(),
            1 => Self::single(handles.pop().unwrap()),
            n => Self {
                handles: OccurrenceHandles::Ordered(
                    build_sorted_handle_map1682(handles.into_iter(), n)
                        .ok_or(RelQueryError::InconsistentIncrementalDelta)?,
                ),
            },
        })
    }

    fn from_vec(handles: Vec<OccurrenceHandle>) -> Self {
        Self::try_from_sorted1103(handles).expect("certified sorted occurrence sequence")
    }

    #[cfg(test)]
    fn from_positional1103(handles: impl Iterator<Item = OccurrenceHandle>) -> Self {
        let mut bucket = Self::empty();
        for handle in handles {
            bucket.push_positional1103(handle);
        }
        bucket
    }

    fn from_sorted_slice1103(handles: &[OccurrenceHandle]) -> Result<Self, RelQueryError> {
        Ok(match handles {
            [] => Self::empty(),
            [handle] => Self::single(*handle),
            _ => Self {
                handles: OccurrenceHandles::Ordered(
                    build_sorted_handle_map1682(handles.iter().copied(), handles.len())
                        .ok_or(RelQueryError::InconsistentIncrementalDelta)?,
                ),
            },
        })
    }

    fn seal_ordered1103(&mut self) -> Result<(), RelQueryError> {
        if self.is_ordered1103() {
            return Ok(());
        }
        let OccurrenceHandles::Positional(handles) =
            std::mem::replace(&mut self.handles, OccurrenceHandles::Empty)
        else {
            unreachable!()
        };
        let mut handles = Arc::unwrap_or_clone(handles);
        if handles.windows(2).any(|pair| pair[0] >= pair[1]) {
            handles.sort_unstable();
        }
        *self = Self::from_sorted_slice1103(&handles)?;
        Ok(())
    }

    fn is_ordered1103(&self) -> bool {
        !matches!(self.handles, OccurrenceHandles::Positional(_))
    }

    fn positional_slice1103(&self) -> &[OccurrenceHandle] {
        match &self.handles {
            OccurrenceHandles::Empty => &[],
            OccurrenceHandles::One(handle) => std::slice::from_ref(handle),
            OccurrenceHandles::Positional(handles) => handles,
            OccurrenceHandles::Ordered(_) => unreachable!("native owner is not a staging sequence"),
        }
    }

    fn len(&self) -> usize {
        self.handles.len()
    }

    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn iter(&self) -> impl Iterator<Item = &OccurrenceHandle> {
        self.handles.iter_from(0)
    }

    fn iter_from(&self, start: usize) -> impl Iterator<Item = &OccurrenceHandle> {
        self.handles.iter_from(start)
    }

    fn get(&self, index: usize) -> Option<&OccurrenceHandle> {
        self.handles.get(index)
    }

    fn contains_sorted1056(&self, handle: OccurrenceHandle) -> bool {
        match &self.handles {
            OccurrenceHandles::Empty => false,
            OccurrenceHandles::One(h) => *h == handle,
            OccurrenceHandles::Ordered(handles) => handles.contains_key(&handle),
            // Only the independent malformed/positional fixture can enter
            // this branch; native admission requires a sealed ordered owner.
            OccurrenceHandles::Positional(handles) => handles.binary_search(&handle).is_ok(),
        }
    }

    fn push_positional1103(&mut self, handle: OccurrenceHandle) {
        match &mut self.handles {
            OccurrenceHandles::Empty => self.handles = OccurrenceHandles::One(handle),
            OccurrenceHandles::One(previous) => {
                let mut handles = Vec::with_capacity_in(2, MetadataAllocation);
                handles.extend([*previous, handle]);
                self.handles = OccurrenceHandles::Positional(Arc::new(handles));
            }
            OccurrenceHandles::Positional(handles) => Arc::make_mut(handles).push(handle),
            OccurrenceHandles::Ordered(_) => {
                unreachable!("positional input cannot edit a native owner")
            }
        }
    }

    fn cold_positional_arclayout1364() -> usize {
        std::alloc::Layout::new::<(
            std::sync::atomic::AtomicUsize,
            std::sync::atomic::AtomicUsize,
            Vec<OccurrenceHandle, MetadataAllocation>,
        )>()
        .size()
    }
    fn push_cold_positional1364(
        &mut self,
        handle: OccurrenceHandle,
        work: &mut crate::OccurrenceWork1105,
    ) -> Result<(), RelQueryError> {
        use RelQueryError::{
            InconsistentIncrementalDelta as Bad, OccurrenceWorkBudgetExceeded1105 as Budget,
        };
        match &mut self.handles {
            OccurrenceHandles::One(previous) => {
                let extent = Self::cold_positional_arclayout1364()
                    .checked_add(
                        std::alloc::Layout::array::<OccurrenceHandle>(2)
                            .map_err(|_| Budget)?
                            .size(),
                    )
                    .ok_or(Budget)?;
                work.reserve_native_cold_layout1348(extent)?;
                let mut handles = Vec::new_in(MetadataAllocation);
                handles.try_reserve_exact(2).map_err(|_| Budget)?;
                handles.extend([*previous, handle]);
                self.handles = OccurrenceHandles::Positional(Arc::new(handles));
            }
            OccurrenceHandles::Positional(handles) => {
                let handles = Arc::get_mut(handles).ok_or(Bad)?;
                let needed = handles.len().checked_add(1).ok_or(Budget)?;
                try_reserve_cold_roster1364(handles, needed, work)?;
                handles.push(handle);
            }
            _ => return Err(Bad),
        }
        Ok(())
    }
    fn seal_cold_positional1364(
        &mut self,
        work: &mut crate::OccurrenceWork1105,
    ) -> Result<(), RelQueryError> {
        use RelQueryError::{
            InconsistentIncrementalDelta as Bad, OccurrenceWorkBudgetExceeded1105 as Budget,
        };
        let OccurrenceHandles::Positional(handles) = &self.handles else {
            return Err(Bad);
        };
        if Arc::strong_count(handles) != 1 {
            return Err(Bad);
        }
        let live = std::alloc::Layout::array::<OccurrenceHandle>(handles.capacity())
            .map_err(|_| Budget)?
            .size()
            .checked_add(Self::cold_positional_arclayout1364())
            .ok_or(Budget)?;
        let n = handles.len();
        let pages = NativeHandleMap1682::compact_requested_layout1655(n).ok_or(Budget)?;
        let alloc = work.replay_backing_allocator1257()?;
        work.reserve_native_cold_layout1348(pages)?;
        let OccurrenceHandles::Positional(handles) =
            std::mem::replace(&mut self.handles, OccurrenceHandles::Empty)
        else {
            return Err(Bad);
        };
        let mut handles = Arc::try_unwrap(handles).map_err(|_| Bad)?;
        if handles.windows(2).any(|p| p[0] >= p[1]) {
            work.sort_native_cold_fixed_index1421(&mut handles, |h| *h)?;
        }
        let mut tree = NativeHandleMap1682::from_sorted_compact_stream1655(
            handles.into_iter().map(|h| (h, ())),
            n,
            alloc,
        )
        .ok_or(Bad)?;
        if tree.estimated_heap_bytes() != pages {
            return Err(Bad);
        }
        tree.set_allocator1257(Default::default());
        self.handles = OccurrenceHandles::Ordered(tree);
        work.release_native_cold_layout1348(live);
        work.retain_native_cold_placement1349(pages, pages)
    }

    fn insert_ordered1103(&mut self, handle: OccurrenceHandle) -> bool {
        match &mut self.handles {
            OccurrenceHandles::Empty => self.handles = OccurrenceHandles::One(handle),
            OccurrenceHandles::One(previous) => {
                if *previous == handle {
                    return false;
                }
                let pair = if *previous < handle {
                    [*previous, handle]
                } else {
                    [handle, *previous]
                };
                self.handles = OccurrenceHandles::Ordered(
                    build_sorted_handle_map1682(pair.into_iter(), 2).unwrap(),
                );
            }
            OccurrenceHandles::Ordered(handles) => return handles.insert(handle, ()).is_none(),
            OccurrenceHandles::Positional(_) => return false,
        }
        true
    }

    fn insert_batch1103(&mut self, handles: &[OccurrenceHandle]) -> Result<(), RelQueryError> {
        if handles.is_empty() {
            return Ok(());
        }
        if !self.is_ordered1103() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        if handles.len() > 1
            && handles.windows(2).all(|p| p[0] < p[1])
            && self
                .get(self.len().saturating_sub(1))
                .is_none_or(|last| last < &handles[0])
        {
            match &mut self.handles {
                OccurrenceHandles::Empty => {
                    *self = Self::from_sorted_slice1103(handles)?;
                    return Ok(());
                }
                OccurrenceHandles::One(previous) => {
                    let mut suffix = Vec::with_capacity_in(handles.len() + 1, MetadataAllocation);
                    suffix.push(*previous);
                    suffix.extend_from_slice(handles);
                    *self = Self::from_sorted_slice1103(&suffix)?;
                    return Ok(());
                }
                OccurrenceHandles::Ordered(tree) => {
                    if !tree.append_disjoint_sorted_keys1682(handles, |h| h, |_| ()) {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                    return Ok(());
                }
                OccurrenceHandles::Positional(_) => unreachable!(),
            }
        }
        for &handle in handles {
            if !self.insert_ordered1103(handle) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
        }
        Ok(())
    }

    fn push(&mut self, handle: OccurrenceHandle) {
        assert!(self.insert_ordered1103(handle), "fresh ordered occurrence");
    }

    fn pop_front(&mut self) -> Option<OccurrenceHandle> {
        let handle = self.get(0).copied()?;
        assert!(self.remove_handle(handle));
        Some(handle)
    }

    fn drop_prefix(&mut self, count: usize) {
        assert!(count <= self.len());
        if count == 0 {
            return;
        }
        if count == self.len() {
            self.handles = OccurrenceHandles::Empty;
            return;
        }
        if count == 1 {
            self.pop_front().expect("valid prefix");
            return;
        }
        let mut handles = Vec::with_capacity_in(count, MetadataAllocation);
        handles.extend(self.iter().take(count).copied());
        assert!(self.remove_sorted1103(&handles));
    }

    fn remove_sorted1103(&mut self, removed: &[OccurrenceHandle]) -> bool {
        match removed {
            [] => true,
            [handle] => self.remove_handle(*handle),
            _ => {
                let OccurrenceHandles::Ordered(tree) = &mut self.handles else {
                    return false;
                };
                if !tree.remove_sorted_map_keys1682(removed) {
                    return false;
                }
                if tree.len() <= 1 {
                    self.handles = tree
                        .key_at_rank(0)
                        .copied()
                        .map_or(OccurrenceHandles::Empty, OccurrenceHandles::One);
                }
                true
            }
        }
    }

    fn edit_class_members_admitted1682(
        &mut self,
        requested: &[OccurrenceHandle],
        insert: bool,
        work: &mut crate::OccurrenceWork1105,
    ) -> Result<(), RelQueryError> {
        use RelQueryError::{
            InconsistentIncrementalDelta as Bad, OccurrenceWorkBudgetExceeded1105 as Budget,
        };
        if requested.is_empty() {
            return Ok(());
        }
        work.charge(requested.len())?;
        if requested.windows(2).any(|pair| pair[0] >= pair[1]) {
            return Err(Bad);
        }
        match &mut self.handles {
            OccurrenceHandles::Ordered(map) => {
                for &h in requested {
                    let old =
                        work.edit_explicit_index1666(map, h, insert.then_some(()), |a, b, w| {
                            w.charge(1)?;
                            Ok(a.cmp(b))
                        })?;
                    if old.is_some() == insert {
                        return Err(Bad);
                    }
                }
                if map.len() <= 1 {
                    self.handles = map
                        .key_at_rank(0)
                        .copied()
                        .map_or(OccurrenceHandles::Empty, OccurrenceHandles::One);
                }
                Ok(())
            }
            OccurrenceHandles::Positional(_) => Err(Bad),
            OccurrenceHandles::One(old) if !insert => {
                if requested != [*old] {
                    return Err(Bad);
                }
                self.handles = OccurrenceHandles::Empty;
                Ok(())
            }
            OccurrenceHandles::Empty if !insert => Err(Bad),
            OccurrenceHandles::Empty if requested.len() == 1 => {
                self.handles = OccurrenceHandles::One(requested[0]);
                Ok(())
            }
            _ => {
                let old = self.get(0).copied();
                let n = requested
                    .len()
                    .checked_add(usize::from(old.is_some()))
                    .ok_or(Budget)?;
                let cut = old.map_or(requested.len(), |h| requested.partition_point(|r| *r < h));
                let source = requested[..cut]
                    .iter()
                    .copied()
                    .chain(old)
                    .chain(requested[cut..].iter().copied());
                let pages = NativeHandleMap1682::compact_requested_layout1655(n).ok_or(Budget)?;
                let alloc = work.replay_backing_allocator1257()?;
                work.reserve_plan_layout1253(pages)?;
                let mut tree = NativeHandleMap1682::try_from_sorted_stream1672(
                    source.map(|h| Ok((h, ()))),
                    n,
                    alloc,
                    |a, b| {
                        work.charge(1)?;
                        Ok(a.cmp(b))
                    },
                    |layout| {
                        if layout == Some(pages) {
                            Ok(())
                        } else {
                            Err(Bad)
                        }
                    },
                )?
                .ok_or(Bad)?;
                tree.set_allocator1257(Default::default());
                self.handles = OccurrenceHandles::Ordered(tree);
                Ok(())
            }
        }
    }

    fn remove_handle(&mut self, handle: OccurrenceHandle) -> bool {
        match &mut self.handles {
            OccurrenceHandles::Empty => false,
            OccurrenceHandles::One(previous) => {
                if *previous != handle {
                    return false;
                }
                self.handles = OccurrenceHandles::Empty;
                true
            }
            OccurrenceHandles::Ordered(handles) => {
                if handles.remove(&handle).is_none() {
                    return false;
                }
                if handles.len() <= 1 {
                    self.handles = handles
                        .key_at_rank(0)
                        .copied()
                        .map_or(OccurrenceHandles::Empty, OccurrenceHandles::One);
                }
                true
            }
            OccurrenceHandles::Positional(_) => false,
        }
    }
}

fn group_keyed_occurrences(
    mut keyed: Vec<(CanonicalRowKey, OccurrenceHandle)>,
    set_semantics: bool,
) -> Result<Vec<(CanonicalRowKey, OccurrenceBucket)>, RelQueryError> {
    keyed.sort_unstable_by(|left, right| left.0.cmp(&right.0).then_with(|| left.1.cmp(&right.1)));
    let mut grouped = Vec::<(CanonicalRowKey, OccurrenceBucket)>::new();
    let mut entries = keyed.into_iter().peekable();
    while let Some((key, handle)) = entries.next() {
        let bucket = if entries.peek().is_some_and(|(next, _)| *next == key) {
            if set_semantics {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            let mut handles = vec![handle];
            while entries.peek().is_some_and(|(next, _)| *next == key) {
                handles.push(entries.next().unwrap().1);
            }
            OccurrenceBucket::try_from_sorted1103(handles)?
        } else {
            OccurrenceBucket::single(handle)
        };
        grouped.push((key, bucket));
    }
    Ok(grouped)
}

/// Sorted input builds the final class pages in bulk. Arbitrarily ordered
/// input promotes the prefix into the same mutable paged owner and uses
/// borrowed comparisons; no per-occurrence key or second class map is retained.
struct GroupedOccurrenceBuilder {
    sorted: Vec<(CanonicalRowKey, OccurrenceBucket)>,
    classes: Option<CanonicalClassPages>,
    scratch: CanonicalKeyScratch,
    set_semantics: bool,
    count: usize,
    cold_class_layout1364: usize,
}

impl GroupedOccurrenceBuilder {
    fn new(result_type: &RelType) -> Self {
        Self {
            sorted: Vec::new(),
            classes: None,
            scratch: CanonicalKeyScratch::new(result_type.columns.len()),
            set_semantics: matches!(
                result_type.semantics,
                kernel_schema::RelationSemantics::Set { .. }
            ),
            count: 0,
            cold_class_layout1364: 0,
        }
    }

    fn push(
        &mut self,
        values: impl IntoIterator<Item = Result<kernel_semantics::CanonicalEqKey, RelQueryError>>,
        handle: OccurrenceHandle,
    ) -> Result<(), RelQueryError> {
        self.scratch.fill(values)?;
        self.push_filled1362(handle).map(|_| ())
    }

    fn push_filled1362(&mut self, handle: OccurrenceHandle) -> Result<bool, RelQueryError> {
        let mut inserted = false;
        if self.classes.is_none() {
            match self
                .sorted
                .last_mut()
                .map(|(key, bucket)| (key.as_slice().cmp(self.scratch.as_slice()), bucket))
            {
                Some((std::cmp::Ordering::Equal, bucket)) => {
                    if self.set_semantics {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                    bucket.push_positional1103(handle);
                }
                Some((std::cmp::Ordering::Greater, _)) => {
                    self.classes = Some(
                        from_sorted_class_pages1681(std::mem::take(&mut self.sorted))
                            .ok_or(RelQueryError::InconsistentIncrementalDelta)?,
                    );
                }
                _ => {
                    self.sorted
                        .push((self.scratch.take_key(), OccurrenceBucket::single(handle)));
                    inserted = true;
                }
            }
        }
        if let Some(classes) = self.classes.as_mut() {
            if let Some(bucket) = classes.get_mut(self.scratch.as_slice()) {
                if self.set_semantics {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
                bucket.push_positional1103(handle);
            } else {
                classes.insert(self.scratch.take_key(), OccurrenceBucket::single(handle));
                inserted = true;
            }
        }
        self.count = self
            .count
            .checked_add(1)
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        Ok(inserted)
    }

    fn push_cold_cells1362(
        &mut self,
        row: &[Value],
        canonicalizers: &[kernel_semantics::CompiledEquivalence],
        handle: OccurrenceHandle,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        work: &mut crate::OccurrenceWork1105,
    ) -> Result<(), RelQueryError> {
        let base = work.begin_cold_gamma_backing1362();
        // Source text inherited by Exact is not a new backing allocation.
        self.scratch.fill(
            row.iter()
                .zip(canonicalizers)
                .map(|(value, e)| work.eq_key1242(context, registry, e.equivalence(), value)),
        )?;
        let tuple = self.push_cold_group1364(handle, work)?;
        if tuple.is_none() {
            self.scratch.fill(std::iter::empty())?;
        }
        work.settle_cold_gamma_backing1362(base, tuple.is_some())?;
        if let Some(tuple) = tuple {
            work.retain_native_cold_placement1349(tuple, tuple)?;
        }
        Ok(())
    }

    fn take_cold_tuple1381(
        scratch: &mut CanonicalKeyScratch,
        work: &mut crate::OccurrenceWork1105,
    ) -> Result<(CanonicalRowKey, usize), RelQueryError> {
        let bytes = CanonicalRowKey::requested_layout_bytes(scratch.as_slice().len())
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        work.reserve_native_cold_layout1348(bytes)?;
        Ok((scratch.take_key(), bytes))
    }

    fn promote_cold_classes1364(
        &mut self,
        work: &mut crate::OccurrenceWork1105,
    ) -> Result<(), RelQueryError> {
        use RelQueryError::{
            InconsistentIncrementalDelta as Bad, OccurrenceWorkBudgetExceeded1105 as Budget,
        };
        let (n, capacity) = (self.sorted.len(), self.sorted.capacity());
        let staging = std::alloc::Layout::array::<(CanonicalRowKey, OccurrenceBucket)>(capacity)
            .map_err(|_| Budget)?
            .size();
        let pages = CanonicalClassPages::compact_requested_layout1655(n).ok_or(Budget)?;
        let alloc = if pages == 0 {
            Default::default()
        } else {
            work.replay_backing_allocator1257()?
        };
        work.reserve_native_cold_layout1348(pages)?;
        let classes = CanonicalClassPages::try_from_sorted_compact_in1642(
            std::mem::take(&mut self.sorted),
            alloc,
            |a, b| work.compare_cold_gamma_cells1364(a.as_slice(), b.as_slice()),
            |layout| {
                if layout == Some(pages) {
                    Ok(())
                } else {
                    Err(Bad)
                }
            },
        )?
        .ok_or(Bad)?;
        if classes.estimated_heap_bytes() != pages {
            return Err(Bad);
        }
        let allocation = staging.checked_add(pages).ok_or(Budget)?;
        work.release_native_cold_layout1348(allocation.checked_sub(pages).ok_or(Bad)?);
        self.classes = Some(classes);
        self.cold_class_layout1364 = pages;
        Ok(())
    }
    fn push_cold_group1364(
        &mut self,
        handle: OccurrenceHandle,
        work: &mut crate::OccurrenceWork1105,
    ) -> Result<Option<usize>, RelQueryError> {
        use RelQueryError::{
            InconsistentIncrementalDelta as Bad, OccurrenceWorkBudgetExceeded1105 as Budget,
        };
        self.count = self.count.checked_add(1).ok_or(Budget)?;
        if self.classes.is_none() {
            let order = self
                .sorted
                .last()
                .map(|(key, _)| {
                    work.compare_cold_gamma_cells1364(key.as_slice(), self.scratch.as_slice())
                })
                .transpose()?;
            match order {
                Some(std::cmp::Ordering::Equal) => {
                    if self.set_semantics {
                        return Err(Bad);
                    }
                    self.sorted
                        .last_mut()
                        .expect("compared class")
                        .1
                        .push_cold_positional1364(handle, work)?;
                    return Ok(None);
                }
                Some(std::cmp::Ordering::Greater) => self.promote_cold_classes1364(work)?,
                _ => {
                    let needed = self.sorted.len().checked_add(1).ok_or(Budget)?;
                    try_reserve_cold_roster1364(&mut self.sorted, needed, work)?;
                    let (key, tuple) = Self::take_cold_tuple1381(&mut self.scratch, work)?;
                    self.sorted.push((key, OccurrenceBucket::single(handle)));
                    return Ok(Some(tuple));
                }
            }
        }
        let classes = self.classes.as_mut().expect("same sole class owner");
        classes.set_allocator1257(work.replay_backing_allocator1257()?);
        let (found, overlap) =
            work.edit_existing_cold_gamma1364(classes, self.scratch.as_slice())?;
        self.cold_class_layout1364 = self
            .cold_class_layout1364
            .checked_add(overlap)
            .ok_or(Budget)?;
        if let Some(bucket) = found {
            if self.set_semantics {
                return Err(Bad);
            }
            bucket.push_cold_positional1364(handle, work)?;
            return Ok(None);
        }
        let (key, tuple) = Self::take_cold_tuple1381(&mut self.scratch, work)?;
        let growth = work.insert_cold_gamma1364(classes, key, OccurrenceBucket::single(handle))?;
        self.cold_class_layout1364 = self
            .cold_class_layout1364
            .checked_add(growth)
            .ok_or(Budget)?;
        if classes.len().is_power_of_two() {
            // Geometric exact reconciliations visit at most a geometric
            // series of page counts; no whole-map census per row.
            let exact = classes.estimated_heap_bytes();
            work.release_native_cold_layout1348(
                self.cold_class_layout1364.checked_sub(exact).ok_or(Bad)?,
            );
            self.cold_class_layout1364 = exact;
        }
        Ok(Some(tuple))
    }
    fn finish_cold1364(
        mut self,
        work: &mut crate::OccurrenceWork1105,
    ) -> Result<(CanonicalClassPages, usize), RelQueryError> {
        use RelQueryError::{
            InconsistentIncrementalDelta as Bad, OccurrenceWorkBudgetExceeded1105 as Budget,
        };
        if self.classes.is_none() {
            self.promote_cold_classes1364(work)?;
        }
        let mut classes = self.classes.take().expect("promoted");
        let n = classes
            .values()
            .filter(|bucket| !bucket.is_ordered1103())
            .count();
        let pending_bytes = std::alloc::Layout::array::<CanonicalRowKey>(n)
            .map_err(|_| Budget)?
            .size();
        work.reserve_native_cold_layout1348(pending_bytes)?;
        let mut pending = Vec::new();
        pending.try_reserve_exact(n).map_err(|_| Budget)?;
        pending.extend(
            classes
                .iter()
                .filter(|(_, bucket)| !bucket.is_ordered1103())
                .map(|(key, _)| key.clone()),
        );
        for key in pending.iter() {
            let (found, overlap) =
                work.edit_existing_cold_gamma1364(&mut classes, key.as_slice())?;
            self.cold_class_layout1364 = self
                .cold_class_layout1364
                .checked_add(overlap)
                .ok_or(Budget)?;
            found.ok_or(Bad)?.seal_cold_positional1364(work)?;
        }
        drop(pending);
        work.release_native_cold_layout1348(pending_bytes);
        let actual = classes.estimated_heap_bytes();
        if self.cold_class_layout1364 < actual {
            return Err(Bad);
        }
        work.retain_native_cold_placement1349(self.cold_class_layout1364, actual)?;
        classes.set_allocator1257(Default::default());
        Ok((classes, self.count))
    }

    fn finish(self) -> Result<(CanonicalClassPages, usize), RelQueryError> {
        let mut classes = match self.classes {
            Some(classes) => classes,
            None => from_sorted_class_pages1681(self.sorted)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?,
        };
        // Only genuine duplicate classes have a positional build owner.
        // Seal each once in bulk, never sort/rebuild on live transitions.
        let pending = classes
            .iter()
            .filter(|(_, bucket)| !bucket.is_ordered1103())
            .map(|(key, _)| key.clone())
            .collect::<Vec<_>>();
        for key in pending {
            let bucket = classes.get_mut(&key).expect("owned class");
            bucket.seal_ordered1103()?;
        }
        Ok((classes, self.count))
    }
}

impl<'a> IntoIterator for &'a OccurrenceBucket {
    type Item = &'a OccurrenceHandle;
    type IntoIter = OccurrenceHandlesIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        self.handles.iter_from(0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelationDelta {
    pub inserted: Vec<Row>,
    pub removed: Vec<Row>,
    pub result_type: RelType,
}

/// Exact Γ-occurrence certificate emitted by relational execution together
/// with its result rows. Fresh output positions are already bound to stable
/// generation-zero handles, so a physical owner can adopt the persistent
/// occurrence root without canonicalizing the result again.
#[derive(Debug, Clone)]
pub struct RelationOccurrenceCertificate {
    result_type: RelType,
    semantic_context: kernel_semantics::SchemaBinding,
    occurrences: CanonicalClassPages,
    row_count: usize,
}

/// Opaque Γ evidence for one exact semantic row. The canonical key is public
/// only by reference; construction is sealed behind `RelationRowCanonicalizer`
/// so downstream storage code cannot forge a key and present it as certified
/// query evidence.
#[derive(Debug, Clone)]
pub struct CertifiedCanonicalRowKey {
    authority: Arc<RelationCanonicalAuthority>,
    key: CanonicalRowKey,
}

#[derive(Debug)]
struct RelationCanonicalAuthority {
    result_type: RelType,
    semantic_context: kernel_semantics::SchemaBinding,
    canonicalizers: Vec<kernel_semantics::CompiledEquivalence>,
}

/// Compiled Γ authority for a single relation result type/context. Reusing one
/// instance lets an operator both make its semantic decision and emit sealed
/// row-aligned evidence without canonicalizing the same row again downstream.
#[derive(Debug, Clone)]
pub struct RelationRowCanonicalizer {
    authority: Arc<RelationCanonicalAuthority>,
}

impl CertifiedCanonicalRowKey {
    #[must_use]
    pub fn canonical_key(&self) -> &CanonicalRowKey {
        &self.key
    }
}

impl RelationRowCanonicalizer {
    pub fn compile(
        result_type: RelType,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        let binding =
            kernel_semantics::SchemaBinding::certify_source_or_new(None, context, registry)?;
        Self::compile_bound(result_type, &binding, registry)
    }

    pub fn compile_bound(
        result_type: RelType,
        binding: &kernel_semantics::SchemaBinding,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        binding.project(registry)?;
        let canonicalizers =
            RelationBaseWitness::compile_canonicalizers(&result_type, binding.context(), registry)?;
        Ok(Self {
            authority: Arc::new(RelationCanonicalAuthority {
                result_type,
                semantic_context: binding.clone(),
                canonicalizers,
            }),
        })
    }

    #[must_use]
    pub fn schema_binding(&self) -> &kernel_semantics::SchemaBinding {
        &self.authority.semantic_context
    }

    pub fn certify_row(&self, row: &Row) -> Result<CertifiedCanonicalRowKey, RelQueryError> {
        if row.len() != self.authority.result_type.columns.len()
            || !row
                .iter()
                .zip(&self.authority.result_type.columns)
                .all(|(value, ty)| value_shape_matches_type(value, ty))
        {
            return Err(RelQueryError::TypeMismatch);
        }
        let key =
            CanonicalRowKey::try_from_iter(row.iter().zip(&self.authority.canonicalizers).map(
                |(value, equivalence)| {
                    equivalence
                        .canonical_key(value)
                        .map_err(RelQueryError::from)
                },
            ))?;
        Ok(CertifiedCanonicalRowKey {
            authority: Arc::clone(&self.authority),
            key,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelationScanOccurrenceSeed {
    relation: kernel_types::SemanticId,
    result_type: RelType,
    semantic_context: kernel_semantics::SchemaBinding,
    canonical_keys_by_row: CanonicalRowEvidence,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CanonicalRowEvidence {
    Dense(PersistentVec<CanonicalRowKey>),
    StableOrder(OrderedOccurrencePages),
}

impl CanonicalRowEvidence {
    pub(crate) fn from_dense(values: Vec<CanonicalRowKey>) -> Self {
        Self::Dense(PersistentVec::from_vec(values))
    }

    pub(crate) fn len(&self) -> usize {
        match self {
            Self::Dense(values) => values.len(),
            Self::StableOrder(values) => values.len(),
        }
    }

    pub(crate) fn iter(&self) -> Box<dyn Iterator<Item = &CanonicalRowKey> + '_> {
        match self {
            Self::Dense(values) => Box::new(values.iter()),
            Self::StableOrder(values) => Box::new(values.values()),
        }
    }

    fn dense_mut(&mut self) -> Result<&mut PersistentVec<CanonicalRowKey>, RelQueryError> {
        match self {
            Self::Dense(values) => Ok(values),
            Self::StableOrder(_) => Err(RelQueryError::StructuralRewriteBaseMismatch),
        }
    }
}

impl RelationScanOccurrenceSeed {
    #[must_use]
    pub const fn relation(&self) -> kernel_types::SemanticId {
        self.relation
    }

    #[must_use]
    pub const fn result_type(&self) -> &RelType {
        &self.result_type
    }

    #[must_use]
    pub fn semantic_context(&self) -> &kernel_schema::SemanticContext {
        self.semantic_context.context()
    }

    #[must_use]
    pub fn schema_binding(&self) -> &kernel_semantics::SchemaBinding {
        &self.semantic_context
    }

    #[must_use]
    pub fn row_count(&self) -> usize {
        self.canonical_keys_by_row.len()
    }

    /// Returns true only when this execution seed is a persistent view of the
    /// exact logical-order evidence owned by `witness`, rather than an
    /// independently rebuilt row-key vector.
    #[must_use]
    pub fn shares_logical_order_root_with(&self, witness: &RelationBaseWitness) -> bool {
        match &self.canonical_keys_by_row {
            CanonicalRowEvidence::StableOrder(values) => {
                values.shares_root_with(&witness.ordered_occurrences)
            }
            CanonicalRowEvidence::Dense(_) => false,
        }
    }

    pub(crate) fn canonical_keys_by_row(&self) -> CanonicalRowEvidence {
        self.canonical_keys_by_row.clone()
    }

    /// Advances row-aligned Γ evidence with the same survivor-order + append
    /// law used by logical relation delta application. Unchanged rows are never
    /// re-canonicalized; only delta rows cross Γ again.
    #[cfg(test)]
    pub(crate) fn advance_logical_delta(
        &self,
        delta: &RelationDelta,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        if delta.result_type != self.result_type || context != self.semantic_context.context() {
            return Err(RelQueryError::StructuralRewriteBaseMismatch);
        }
        let equivalences = relation_column_equivalences(&self.result_type);
        let mut removals = BTreeMap::<CanonicalRowKey, usize>::new();
        for row in &delta.removed {
            let key = canonical_row_key(row, equivalences, context, registry)?;
            *removals.entry(key).or_default() += 1;
        }

        let CanonicalRowEvidence::Dense(current) = &self.canonical_keys_by_row else {
            return Err(RelQueryError::StructuralRewriteBaseMismatch);
        };
        let mut next = Vec::with_capacity(
            current
                .len()
                .saturating_sub(delta.removed.len())
                .saturating_add(delta.inserted.len()),
        );
        for key in current {
            let remove = removals.get_mut(key).is_some_and(|count| {
                if *count == 0 {
                    false
                } else {
                    *count -= 1;
                    true
                }
            });
            if !remove {
                next.push(key.clone());
            }
        }
        if removals.values().any(|count| *count != 0) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        for row in &delta.inserted {
            next.push(canonical_row_key(row, equivalences, context, registry)?);
        }
        Ok(Self {
            relation: self.relation,
            result_type: self.result_type.clone(),
            semantic_context: self.semantic_context.clone(),
            canonical_keys_by_row: CanonicalRowEvidence::from_dense(next),
        })
    }
    pub fn apply_prepared_storage_transition<I>(
        &mut self,
        prepared: &PreparedRelationRewrite<I>,
        removed_positions: &[usize],
    ) -> Result<(), RelQueryError> {
        if prepared.relation() != self.relation
            || removed_positions.len() != prepared.removed_occurrence_keys().len()
            || prepared.inserted_occurrence_keys().len()
                != prepared.inserted_occurrence_handles().len()
        {
            return Err(RelQueryError::StructuralRewriteBaseMismatch);
        }
        for (&position, expected_key) in removed_positions
            .iter()
            .zip(prepared.removed_occurrence_keys())
        {
            let dense = self.canonical_keys_by_row.dense_mut()?;
            let actual = dense
                .get(position)
                .ok_or(RelQueryError::StructuralRewriteBaseMismatch)?;
            if actual != expected_key {
                return Err(RelQueryError::StructuralRewriteBaseMismatch);
            }
            dense.swap_remove(position);
        }
        for key in prepared.inserted_occurrence_keys() {
            self.canonical_keys_by_row.dense_mut()?.push(key.clone());
        }
        Ok(())
    }
}

impl RelationOccurrenceCertificate {
    pub fn from_dense_certified_keys(
        certified: Vec<CertifiedCanonicalRowKey>,
    ) -> Result<Self, RelQueryError> {
        let Some(first) = certified.first() else {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        };
        let authority = Arc::clone(&first.authority);
        if certified
            .iter()
            .any(|item| !Arc::ptr_eq(&item.authority, &authority))
        {
            return Err(RelQueryError::StructuralRewriteBaseMismatch);
        }
        let row_count = certified.len();
        let keyed = certified
            .into_iter()
            .enumerate()
            .map(|(slot, item)| {
                (
                    item.key,
                    OccurrenceHandle {
                        slot,
                        generation: 0,
                    },
                )
            })
            .collect();
        let grouped = group_keyed_occurrences(
            keyed,
            matches!(
                authority.result_type.semantics,
                kernel_schema::RelationSemantics::Set { .. }
            ),
        )?;
        Self::from_sorted_occurrences(
            authority.result_type.clone(),
            &authority.semantic_context,
            grouped,
            row_count,
        )
    }

    #[allow(
        clippy::needless_pass_by_value,
        reason = "Preserve the existing value-taking boundary contract."
    )]
    pub(crate) fn from_dense_set_keys(
        result_type: RelType,
        context: &kernel_semantics::SchemaBinding,
        canonical_keys_by_row: CanonicalRowEvidence,
    ) -> Result<Self, RelQueryError> {
        let row_count = canonical_keys_by_row.len();
        let strictly_sorted = canonical_keys_by_row
            .iter()
            .zip(canonical_keys_by_row.iter().skip(1))
            .all(|(left, right)| left < right);
        let mut grouped = canonical_keys_by_row
            .iter()
            .cloned()
            .enumerate()
            .map(|(slot, key)| {
                (
                    key,
                    OccurrenceBucket::single(OccurrenceHandle {
                        slot,
                        generation: 0,
                    }),
                )
            })
            .collect::<Vec<_>>();
        if !strictly_sorted {
            grouped.sort_unstable_by(|left, right| left.0.cmp(&right.0));
            if grouped.windows(2).any(|pair| pair[0].0 == pair[1].0) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
        }
        Self::from_sorted_occurrences(result_type, context, grouped, row_count)
    }

    fn from_sorted_occurrences(
        result_type: RelType,
        context: &kernel_semantics::SchemaBinding,
        grouped: Vec<(CanonicalRowKey, OccurrenceBucket)>,
        row_count: usize,
    ) -> Result<Self, RelQueryError> {
        let occurrences = from_sorted_class_pages1681(grouped)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        if occurrences
            .values()
            .map(OccurrenceBucket::len)
            .sum::<usize>()
            != row_count
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        Ok(Self {
            result_type,
            semantic_context: context.clone(),
            occurrences,
            row_count,
        })
    }

    #[must_use]
    pub fn schema_binding(&self) -> &kernel_semantics::SchemaBinding {
        &self.semantic_context
    }

    #[must_use]
    pub const fn result_type(&self) -> &RelType {
        &self.result_type
    }

    #[must_use]
    pub const fn row_count(&self) -> usize {
        self.row_count
    }

    #[must_use]
    pub fn shares_occurrence_root_with(&self, witness: &RelationBaseWitness) -> bool {
        self.occurrences.shares_root_with(&witness.occurrences)
    }
}

/// One relation Rewrite intent whose derived effect is pinned to an exact
/// Γ-validated `RelationDelta`. The structural Rewrite is the sole authority:
/// the delta is projected from its sealed effect rather than mirrored in a
/// second independently mutable field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparedRelationRewrite<I = Value> {
    rewrite: PreparedStructuralRewrite<
        RelationValue,
        I,
        RelationStructuralEffect,
        kernel_semantics::SemanticRegistry,
    >,
}

/// Source-relative, exhaustive in-process B1 page-range audit result.
/// This is not a durable root certificate, page reference or commit receipt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GammaPagePartitionEvidence {
    pub revision: kernel_types::RevisionId,
    pub relation: kernel_types::SemanticId,
    pub classes: usize,
    pub pages: usize,
    pub occurrences: usize,
    pub next_occurrence_slot: usize,
}

/// Exact Γ-canonical support witness for one authoritative relation base.
///
/// Clones share the persistent support root and an unforgeable in-process
/// authority token. Runtime owners can therefore bind a prepared Rewrite to
/// the exact source base in O(1), while advancing the witness only along the
/// touched delta support.
#[derive(Debug, Clone)]
pub struct RelationBaseWitness {
    revision: kernel_types::RevisionId,
    relation: kernel_types::SemanticId,
    result_type: RelType,
    semantic_context: kernel_semantics::SchemaBinding,
    content: Arc<RelationBaseContent>,
    authority: Arc<()>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct GroupedEntityPostings {
    coordinates: NativePostingMap1689<(usize, kernel_types::EntityId), TypedPostingGroup>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct TypedPostingGroup {
    types: CompactTypeBuckets,
}
type NativePostingMap1689<K, V> =
    kernel_persistent::AllocatedOrdMap1257<K, V, crate::ReplayBackingAllocation1257>;
type NativePostingIter1689<'a, K, V> =
    kernel_persistent::AllocatedOrdMapIter1257<'a, K, V, crate::ReplayBackingAllocation1257>;

fn issue_ordered_postings1689<K: Ord + Clone, V: Clone>(
    values: impl Iterator<Item = (K, V)>,
    len: usize,
    alloc: crate::ReplayBackingAllocation1257,
) -> Option<NativePostingMap1689<K, V>> {
    let mut map = NativePostingMap1689::from_sorted_compact_stream1655(values, len, alloc)?;
    map.set_allocator1257(Default::default());
    Some(map)
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
enum CompactTypeBuckets {
    #[default]
    Empty,
    One(kernel_types::SemanticId, OccurrenceBucket),
    Many(NativePostingMap1689<kernel_types::SemanticId, OccurrenceBucket>),
}

enum CompactTypeIter<'a> {
    Empty,
    One(Option<(&'a kernel_types::SemanticId, &'a OccurrenceBucket)>),
    Many(NativePostingIter1689<'a, kernel_types::SemanticId, OccurrenceBucket>),
}

impl<'a> Iterator for CompactTypeIter<'a> {
    type Item = (&'a kernel_types::SemanticId, &'a OccurrenceBucket);
    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Empty => None,
            Self::One(item) => item.take(),
            Self::Many(iter) => iter.next(),
        }
    }
}

impl<'a> IntoIterator for &'a CompactTypeBuckets {
    type Item = (&'a kernel_types::SemanticId, &'a OccurrenceBucket);
    type IntoIter = CompactTypeIter<'a>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl CompactTypeBuckets {
    fn len(&self) -> usize {
        match self {
            Self::Empty => 0,
            Self::One(..) => 1,
            Self::Many(map) => map.len(),
        }
    }
    fn is_empty(&self) -> bool {
        matches!(self, Self::Empty)
    }
    fn iter(&self) -> CompactTypeIter<'_> {
        match self {
            Self::Empty => CompactTypeIter::Empty,
            Self::One(ty, bucket) => CompactTypeIter::One(Some((ty, bucket))),
            Self::Many(map) => CompactTypeIter::Many(map.iter()),
        }
    }
    fn values(&self) -> impl Iterator<Item = &OccurrenceBucket> + '_ {
        self.iter().map(|(_, bucket)| bucket)
    }
    fn get(&self, ty: &kernel_types::SemanticId) -> Option<&OccurrenceBucket> {
        match self {
            Self::Empty => None,
            Self::One(key, bucket) => (key == ty).then_some(bucket),
            Self::Many(map) => map.get(ty),
        }
    }
    fn insert(&mut self, ty: kernel_types::SemanticId, bucket: OccurrenceBucket) {
        match self {
            Self::Empty => *self = Self::One(ty, bucket),
            Self::One(key, value) if *key == ty => *value = bucket,
            Self::One(key, value) => {
                let mut many = NativePostingMap1689::default();
                many.insert(*key, value.clone());
                many.insert(ty, bucket);
                *self = Self::Many(many);
            }
            Self::Many(map) => {
                map.insert(ty, bucket);
            }
        }
    }
    fn edit_admitted1689(
        &mut self,
        ty: kernel_types::SemanticId,
        bucket: Option<OccurrenceBucket>,
        work: &mut crate::OccurrenceWork1105,
    ) -> Result<(), RelQueryError> {
        use RelQueryError::{
            InconsistentIncrementalDelta as Bad, OccurrenceWorkBudgetExceeded1105 as Budget,
        };
        work.charge(1)?;
        match (&mut *self, bucket) {
            (Self::Empty, Some(bucket)) => *self = Self::One(ty, bucket),
            (Self::Empty, None) => return Err(Bad),
            (Self::One(key, _), None) if *key == ty => *self = Self::Empty,
            (Self::One(..), None) => return Err(Bad),
            (Self::One(key, bucket), Some(new)) if *key == ty => *bucket = new,
            (Self::One(key, bucket), Some(new)) => {
                type Index = NativePostingMap1689<kernel_types::SemanticId, OccurrenceBucket>;
                let retained = Index::compact_requested_layout1655(2).ok_or(Budget)?;
                let alloc = work.replay_backing_allocator1257()?;
                work.reserve_plan_layout1253(retained)?;
                let old = (*key, bucket.clone());
                let new = (ty, new);
                *self = Self::Many(
                    issue_ordered_postings1689(
                        if old.0 < new.0 {
                            [old, new]
                        } else {
                            [new, old]
                        }
                        .into_iter(),
                        2,
                        alloc,
                    )
                    .ok_or(Bad)?,
                );
            }
            (Self::Many(map), value) => {
                let remove = value.is_none();
                let old = work.edit_explicit_index1666(map, ty, value, |a, b, w| {
                    w.charge(1)?;
                    Ok(a.cmp(b))
                })?;
                if remove && old.is_none() {
                    return Err(Bad);
                }
                if map.len() == 1 {
                    let (key, value) = map.iter().next().expect("single retained posting type");
                    *self = Self::One(*key, value.clone());
                }
            }
        }
        Ok(())
    }
    fn remove(&mut self, ty: &kernel_types::SemanticId) {
        match self {
            Self::Empty => {}
            Self::One(key, _) if key == ty => *self = Self::Empty,
            Self::One(..) => {}
            Self::Many(map) => {
                map.remove(ty);
                if map.len() == 1 {
                    let (key, bucket) = map.iter().next().expect("single type bucket");
                    *self = Self::One(*key, bucket.clone());
                } else if map.is_empty() {
                    *self = Self::Empty;
                }
            }
        }
    }
}

struct PostingBuildEvent1079 {
    id: kernel_types::EntityId,
    ty: kernel_types::SemanticId,
    handle: OccurrenceHandle,
    column: usize,
    ordinal: usize,
}

impl PostingBuildEvent1079 {
    fn coordinate(&self) -> (usize, kernel_types::EntityId) {
        (self.column, self.id)
    }
}

struct PostingBuild1079 {
    events: Vec<PostingBuildEvent1079, MetadataAllocation>,
    scratch: Vec<(kernel_types::SemanticId, kernel_types::EntityId), MetadataAllocation>,
}

impl Default for PostingBuild1079 {
    fn default() -> Self {
        Self {
            events: Vec::new_in(MetadataAllocation),
            scratch: Vec::new_in(MetadataAllocation),
        }
    }
}

fn try_reserve_cold_roster1364<T, A: std::alloc::Allocator>(
    vector: &mut Vec<T, A>,
    needed: usize,
    work: &mut crate::OccurrenceWork1105,
) -> Result<(), RelQueryError> {
    use RelQueryError::OccurrenceWorkBudgetExceeded1105 as Budget;
    if needed <= vector.capacity() {
        return Ok(());
    }
    let capacity = needed.max(vector.capacity().checked_mul(2).ok_or(Budget)?);
    let old = std::alloc::Layout::array::<T>(vector.capacity())
        .map_err(|_| Budget)?
        .size();
    let new = std::alloc::Layout::array::<T>(capacity)
        .map_err(|_| Budget)?
        .size();
    work.reserve_native_cold_layout1348(new)?;
    vector
        .try_reserve_exact(capacity - vector.len())
        .map_err(|_| Budget)?;
    work.release_native_cold_layout1348(old);
    Ok(())
}

impl PostingBuild1079 {
    fn push(
        &mut self,
        column: usize,
        ty: kernel_types::SemanticId,
        id: kernel_types::EntityId,
        handle: OccurrenceHandle,
    ) {
        self.events.push(PostingBuildEvent1079 {
            id,
            ty,
            handle,
            column,
            ordinal: self.events.len(),
        });
    }

    fn push_value(&mut self, column: usize, value: &Value, handle: OccurrenceHandle) {
        match value {
            Value::HistoricalEntityId { entity_type, id }
            | Value::LiveEntityRef { entity_type, id } => {
                self.push(column, *entity_type, *id, handle)
            }
            _ => {
                self.scratch.clear();
                value.visit_typed_entity_references(&mut |ty, id| self.scratch.push((ty, id)));
                self.scratch.sort_unstable();
                self.scratch.dedup();
                for &(ty, id) in &self.scratch {
                    self.events.push(PostingBuildEvent1079 {
                        id,
                        ty,
                        handle,
                        column,
                        ordinal: self.events.len(),
                    });
                }
            }
        }
    }

    fn push_value_cold1353(
        &mut self,
        column: usize,
        value: &Value,
        handle: OccurrenceHandle,
        work: &mut crate::OccurrenceWork1105,
    ) -> Result<(), RelQueryError> {
        use RelQueryError::OccurrenceWorkBudgetExceeded1105 as Budget;
        if let Value::HistoricalEntityId { entity_type, id }
        | Value::LiveEntityRef { entity_type, id } = value
        {
            let needed = self.events.len().checked_add(1).ok_or(Budget)?;
            try_reserve_cold_roster1364(&mut self.events, needed, work)?;
            self.push(column, *entity_type, *id, handle);
            return Ok(());
        }
        let mut leaves = Some(0usize);
        value.visit_typed_entity_references(&mut |_, _| {
            leaves = leaves.and_then(|n| n.checked_add(1))
        });
        let leaves = leaves.ok_or(Budget)?;
        if leaves == 0 {
            return Ok(());
        }
        try_reserve_cold_roster1364(&mut self.scratch, leaves, work)?;
        self.scratch.clear();
        value.visit_typed_entity_references(&mut |ty, id| self.scratch.push((ty, id)));
        self.scratch.sort_unstable();
        self.scratch.dedup();
        let needed = self
            .events
            .len()
            .checked_add(self.scratch.len())
            .ok_or(Budget)?;
        try_reserve_cold_roster1364(&mut self.events, needed, work)?;
        for &(ty, id) in &self.scratch {
            self.events.push(PostingBuildEvent1079 {
                id,
                ty,
                handle,
                column,
                ordinal: self.events.len(),
            });
        }
        Ok(())
    }

    fn finish_cold1353(
        mut self,
        work: &mut crate::OccurrenceWork1105,
    ) -> Result<GroupedEntityPostings, RelQueryError> {
        use RelQueryError::{
            InconsistentIncrementalDelta as Bad, OccurrenceWorkBudgetExceeded1105 as Budget,
        };
        use std::alloc::Layout;
        let scratch = Layout::array::<(kernel_types::SemanticId, kernel_types::EntityId)>(
            self.scratch.capacity(),
        )
        .map_err(|_| Budget)?
        .size();
        drop(self.scratch);
        work.release_native_cold_layout1348(scratch);
        self.events
            .sort_unstable_by_key(|e| (e.column, e.id, e.ty, e.handle));
        if self.events.windows(2).any(|p| {
            (p[0].coordinate(), p[0].ty, p[0].handle) == (p[1].coordinate(), p[1].ty, p[1].handle)
        }) {
            return Err(Bad);
        }
        let key_eq =
            |a: &PostingBuildEvent1079, b: &PostingBuildEvent1079| a.coordinate() == b.coordinate();
        let ty_eq = |a: &PostingBuildEvent1079, b: &PostingBuildEvent1079| a.ty == b.ty;
        let mut pages = 0usize;
        let mut count = 0usize;
        type Coordinate = (usize, kernel_types::EntityId);
        for coordinate in self.events.chunk_by(key_eq) {
            count = count.checked_add(1).ok_or(Budget)?;
            let mut types = 0usize;
            for ty in coordinate.chunk_by(ty_eq) {
                types = types.checked_add(1).ok_or(Budget)?;
                if ty.len() > 1 {
                    let n = ty.len();
                    let layout =
                        NativeHandleMap1682::compact_requested_layout1655(n).ok_or(Budget)?;
                    pages = pages.checked_add(layout).ok_or(Budget)?;
                }
            }
            if types > 1 {
                let layout=NativePostingMap1689::<kernel_types::SemanticId,OccurrenceBucket>::compact_requested_layout1655(types).ok_or(Budget)?;
                pages = pages.checked_add(layout).ok_or(Budget)?;
            }
        }
        let outer =
            NativePostingMap1689::<Coordinate, TypedPostingGroup>::compact_requested_layout1655(
                count,
            )
            .ok_or(Budget)?;
        pages = pages.checked_add(outer).ok_or(Budget)?;
        let alloc = if pages == 0 {
            Default::default()
        } else {
            work.replay_backing_allocator1257()?
        };
        work.reserve_native_cold_layout1348(pages)?;
        let coordinates = self.events.chunk_by(key_eq).map(|coordinate| {
            let mut types = coordinate.chunk_by(ty_eq).peekable();
            let one = types.next().expect("nonempty coordinate");
            let build = |slice: &[PostingBuildEvent1079]| {
                let bucket = if slice.len() == 1 {
                    OccurrenceBucket::single(slice[0].handle)
                } else {
                    OccurrenceBucket {
                        handles: OccurrenceHandles::Ordered(
                            issue_ordered_postings1689(
                                slice.iter().map(|e| (e.handle, ())),
                                slice.len(),
                                alloc.clone(),
                            )
                            .expect("preverified FIFO"),
                        ),
                    }
                };
                (slice[0].ty, bucket)
            };
            let types = if types.peek().is_none() {
                let (ty, bucket) = build(one);
                CompactTypeBuckets::One(ty, bucket)
            } else {
                let len = 1 + types.clone().count();
                CompactTypeBuckets::Many(
                    issue_ordered_postings1689(
                        std::iter::once(one).chain(types).map(build),
                        len,
                        alloc.clone(),
                    )
                    .expect("preverified type order"),
                )
            };
            (coordinate[0].coordinate(), TypedPostingGroup { types })
        });
        let coordinates =
            issue_ordered_postings1689(coordinates, count, alloc.clone()).ok_or(Bad)?;
        let events = Layout::array::<PostingBuildEvent1079>(self.events.capacity())
            .map_err(|_| Budget)?
            .size();
        drop(self.events);
        work.release_native_cold_layout1348(events);
        work.retain_native_cold_placement1349(pages, pages)?;
        Ok(GroupedEntityPostings { coordinates })
    }

    #[cfg(test)]
    fn finish(self) -> GroupedEntityPostings {
        self.finish_with_order1103(false).unwrap()
    }

    fn finish_ordered1103(self) -> Result<GroupedEntityPostings, RelQueryError> {
        self.finish_with_order1103(true)
    }

    fn finish_with_order1103(
        mut self,
        ordered: bool,
    ) -> Result<GroupedEntityPostings, RelQueryError> {
        let _phase = cfmd_allocator::AllocationPhase::start("cont1079_posting_publish");
        self.events.sort_unstable_by(|a, b| {
            a.column
                .cmp(&b.column)
                .then_with(|| a.id.cmp(&b.id))
                .then_with(|| a.ty.cmp(&b.ty))
                .then_with(|| {
                    if ordered {
                        a.handle.cmp(&b.handle)
                    } else {
                        a.ordinal.cmp(&b.ordinal)
                    }
                })
        });
        let count = usize::from(!self.events.is_empty())
            + self
                .events
                .windows(2)
                .filter(|pair| pair[0].coordinate() != pair[1].coordinate())
                .count();
        if ordered
            && self.events.windows(2).any(|p| {
                p[0].coordinate() == p[1].coordinate()
                    && p[0].ty == p[1].ty
                    && p[0].handle == p[1].handle
            })
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let mut begin = 0;
        let groups = std::iter::from_fn(|| {
            let coordinate = self.events.get(begin)?.coordinate();
            let mut types = CompactTypeBuckets::Empty;
            while self
                .events
                .get(begin)
                .is_some_and(|e| e.coordinate() == coordinate)
            {
                let ty = self.events[begin].ty;
                let mut end = begin + 1;
                while self
                    .events
                    .get(end)
                    .is_some_and(|e| e.coordinate() == coordinate && e.ty == ty)
                {
                    end += 1;
                }
                let slice = &self.events[begin..end];
                let bucket = if ordered {
                    match slice.len() {
                        1 => OccurrenceBucket::single(slice[0].handle),
                        _ => OccurrenceBucket {
                            handles: OccurrenceHandles::Ordered(
                                build_sorted_handle_map1682(
                                    slice.iter().map(|e| e.handle),
                                    slice.len(),
                                )
                                .expect("certified posting order"),
                            ),
                        },
                    }
                } else {
                    #[cfg(test)]
                    {
                        OccurrenceBucket::from_positional1103(slice.iter().map(|e| e.handle))
                    }
                    #[cfg(not(test))]
                    {
                        unreachable!("only native postings are published")
                    }
                };
                types.insert(ty, bucket);
                begin = end;
            }
            Some((coordinate, TypedPostingGroup { types }))
        });
        Ok(GroupedEntityPostings {
            coordinates: issue_ordered_postings1689(groups, count, Default::default())
                .expect("grouped coordinates strictly ordered"),
        })
    }
}

/// Independent exact inclusion + cardinality + FIFO proof, not a rebuilt index.
struct PostingAudit1079<'a> {
    actual: &'a GroupedEntityPostings,
    scratch: Vec<(kernel_types::EntityId, kernel_types::SemanticId), MetadataAllocation>,
    typed_mass: usize,
    untyped_mass: usize,
}

impl<'a> PostingAudit1079<'a> {
    fn new(actual: &'a GroupedEntityPostings) -> Self {
        Self {
            actual,
            scratch: Vec::new_in(MetadataAllocation),
            typed_mass: 0,
            untyped_mass: 0,
        }
    }

    fn check_value(&mut self, column: usize, value: &Value, handle: OccurrenceHandle) -> bool {
        let contains = |id, ty| {
            self.actual
                .typed(column, ty, id)
                .is_some_and(|bucket| bucket.contains_sorted1056(handle))
        };
        match value {
            Value::HistoricalEntityId { entity_type, id }
            | Value::LiveEntityRef { entity_type, id } => {
                let Some(typed) = self.typed_mass.checked_add(1) else {
                    return false;
                };
                let Some(untyped) = self.untyped_mass.checked_add(1) else {
                    return false;
                };
                self.typed_mass = typed;
                self.untyped_mass = untyped;
                contains(*id, *entity_type)
            }
            _ => {
                self.scratch.clear();
                value.visit_typed_entity_references(&mut |ty, id| self.scratch.push((id, ty)));
                self.scratch.sort_unstable();
                self.scratch.dedup();
                let Some(typed) = self.typed_mass.checked_add(self.scratch.len()) else {
                    return false;
                };
                let distinct = usize::from(!self.scratch.is_empty())
                    + self
                        .scratch
                        .windows(2)
                        .filter(|pair| pair[0].0 != pair[1].0)
                        .count();
                let Some(untyped) = self.untyped_mass.checked_add(distinct) else {
                    return false;
                };
                self.typed_mass = typed;
                self.untyped_mass = untyped;
                self.scratch.iter().all(|&(id, ty)| contains(id, ty))
            }
        }
    }

    fn finish(self) -> bool {
        let mut typed_mass = 0usize;
        let mut untyped_mass = 0usize;
        for ((column, id), group) in &self.actual.coordinates {
            if group.types.is_empty()
                || matches!(&group.types, CompactTypeBuckets::Many(map) if map.len() < 2)
            {
                return false;
            }
            for bucket in group.types.values() {
                if bucket.is_empty() {
                    return false;
                }
                let mut previous = None;
                for handle in bucket {
                    if previous.is_some_and(|prior| handle <= prior) {
                        return false;
                    }
                    previous = Some(handle);
                }
                let Some(next) = typed_mass.checked_add(bucket.len()) else {
                    return false;
                };
                typed_mass = next;
            }
            let count = if group.types.len() == 1 {
                group.types.values().next().unwrap().len()
            } else {
                self.actual.count(*column, *id)
            };
            let Some(next) = untyped_mass.checked_add(count) else {
                return false;
            };
            untyped_mass = next;
        }
        typed_mass == self.typed_mass && untyped_mass == self.untyped_mass
    }
}

impl GroupedEntityPostings {
    fn typed(
        &self,
        column: usize,
        ty: kernel_types::SemanticId,
        id: kernel_types::EntityId,
    ) -> Option<&OccurrenceBucket> {
        self.coordinates.get(&(column, id))?.types.get(&ty)
    }

    fn visit_untyped_handles(
        &self,
        column: usize,
        id: kernel_types::EntityId,
        mut emit: impl FnMut(OccurrenceHandle),
    ) {
        let Some(group) = self.coordinates.get(&(column, id)) else {
            return;
        };
        if group.types.len() == 1 {
            if let Some(bucket) = group.types.values().next() {
                for &handle in bucket {
                    emit(handle);
                }
            }
            return;
        }
        // Stable-handle streams are ordered; k-way merge uses O(type_count)
        // temporary memory instead of constructing an all-postings set.
        let mut cursors = group
            .types
            .values()
            .map(OccurrenceBucket::iter)
            .collect::<Vec<_>>();
        let mut frontier = BinaryHeap::<Reverse<(OccurrenceHandle, usize)>>::new();
        for (index, cursor) in cursors.iter_mut().enumerate() {
            if let Some(&handle) = cursor.next() {
                frontier.push(Reverse((handle, index)));
            }
        }
        let mut previous = None;
        while let Some(Reverse((handle, index))) = frontier.pop() {
            if previous != Some(handle) {
                emit(handle);
                previous = Some(handle);
            }
            if let Some(&next) = cursors[index].next() {
                frontier.push(Reverse((next, index)));
            }
        }
    }

    fn handles(&self, column: usize, id: kernel_types::EntityId) -> Vec<OccurrenceHandle> {
        let mut handles = Vec::new();
        self.visit_untyped_handles(column, id, |handle| handles.push(handle));
        handles
    }

    fn count(&self, column: usize, id: kernel_types::EntityId) -> usize {
        let Some(group) = self.coordinates.get(&(column, id)) else {
            return 0;
        };
        if group.types.len() == 1 {
            return group.types.values().next().map_or(0, OccurrenceBucket::len);
        }
        let mut count = 0;
        self.visit_untyped_handles(column, id, |_| count += 1);
        count
    }

    fn insert(
        &mut self,
        column: usize,
        ty: kernel_types::SemanticId,
        id: kernel_types::EntityId,
        handle: OccurrenceHandle,
    ) {
        let mut group = self
            .coordinates
            .get(&(column, id))
            .cloned()
            .unwrap_or_default();
        let mut bucket = group
            .types
            .get(&ty)
            .cloned()
            .unwrap_or_else(|| OccurrenceBucket::from_vec(Vec::new()));
        bucket.push(handle);
        group.types.insert(ty, bucket);
        self.coordinates.insert((column, id), group);
    }

    #[cfg(test)]
    fn from_rows<'a>(rows: impl IntoIterator<Item = (&'a Row, OccurrenceHandle)>) -> Self {
        let mut out = Self::default();
        for (row, handle) in rows {
            for (column, value) in row.iter().enumerate() {
                for_each_typed_indexed_entity(value, |ty, id| out.insert(column, ty, id, handle));
            }
        }
        out
    }

    fn advance_source_mixed652(
        &self,
        delta: &RelationDelta,
        removed: &[OccurrenceHandle],
        inserted: &[OccurrenceHandle],
    ) -> Result<Self, RelQueryError> {
        self.advance_impl1103(delta, removed, inserted)
    }

    fn advance_same_handles644(
        &self,
        delta: &RelationDelta,
        handles: &[OccurrenceHandle],
    ) -> Result<Self, RelQueryError> {
        self.advance_source_mixed652(delta, handles, handles)
    }

    fn advance(
        &self,
        delta: &RelationDelta,
        removed: &[OccurrenceHandle],
        inserted: &[OccurrenceHandle],
    ) -> Result<Self, RelQueryError> {
        self.advance_impl1103(delta, removed, inserted)
    }

    fn advance_impl1103(
        &self,
        delta: &RelationDelta,
        removed: &[OccurrenceHandle],
        inserted: &[OccurrenceHandle],
    ) -> Result<Self, RelQueryError> {
        self.advance_borrowed_postings1485(
            delta.removed.iter().map(Vec::as_slice),
            removed,
            delta.inserted.iter().map(Vec::as_slice),
            inserted,
        )
    }

    fn advance_borrowed_postings1485<'a>(
        &self,
        old: impl ExactSizeIterator<Item = &'a [Value]>,
        removed: &[OccurrenceHandle],
        next: impl ExactSizeIterator<Item = &'a [Value]>,
        inserted: &[OccurrenceHandle],
    ) -> Result<Self, RelQueryError> {
        if old.len() != removed.len() || next.len() != inserted.len() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        type Coordinate = (usize, kernel_types::EntityId);
        struct Event {
            coordinate: Coordinate,
            ty: kernel_types::SemanticId,
            handle: OccurrenceHandle,
            remove: bool,
        }
        let phase = cfmd_allocator::AllocationPhase::start("b11061_posting_events");
        let mut events = Vec::new_in(MetadataAllocation);
        for ((row, &handle), remove) in old
            .zip(removed)
            .map(|pair| (pair, true))
            .chain(next.zip(inserted).map(|pair| (pair, false)))
        {
            for (column, value) in row.iter().enumerate() {
                for_each_typed_indexed_entity(value, |ty, id| {
                    events.push(Event {
                        coordinate: (column, id),
                        ty,
                        handle,
                        remove,
                    })
                });
            }
        }
        if events.is_empty() {
            return Ok(self.clone());
        }
        events.sort_unstable_by_key(|e| (e.coordinate, e.ty, !e.remove, e.handle));
        drop(phase);
        let _phase = cfmd_allocator::AllocationPhase::start("b11061_posting_publish");
        let disjoint = removed.is_empty()
            && self
                .coordinates
                .iter()
                .next_back()
                .is_none_or(|(last, _)| *last < events[0].coordinate);
        let mut next = self.clone();
        let mut suffix = Vec::new_in(MetadataAllocation);
        let mut changes = Vec::new_in(MetadataAllocation);
        let mut begin = 0;
        while begin < events.len() {
            let coordinate = events[begin].coordinate;
            let end = begin + events[begin..].partition_point(|e| e.coordinate == coordinate);
            let mut group = self
                .coordinates
                .get(&coordinate)
                .cloned()
                .unwrap_or_default();
            let mut changed = false;
            while begin < end {
                let ty = events[begin].ty;
                let type_end = begin + events[begin..end].partition_point(|e| e.ty == ty);
                let split = begin + events[begin..type_end].partition_point(|e| e.remove);
                let mut bucket = group
                    .types
                    .get(&ty)
                    .cloned()
                    .unwrap_or_else(OccurrenceBucket::empty);
                if !bucket.is_ordered1103() {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
                let (deletes, adds) = events[begin..type_end].split_at(split - begin);
                if deletes.windows(2).any(|w| w[0].handle == w[1].handle)
                    || adds.windows(2).any(|w| w[0].handle == w[1].handle)
                {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
                // Exact same-handle changes cancel before any persistent edit.
                // Verify all deletes against the immutable ordered owner.
                if !deletes.iter().all(|e| bucket.contains_sorted1056(e.handle)) {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
                if deletes.len() == adds.len()
                    && deletes
                        .iter()
                        .map(|e| e.handle)
                        .eq(adds.iter().map(|e| e.handle))
                {
                    begin = type_end;
                    continue;
                }
                changed = true;
                for event in deletes.iter() {
                    if adds
                        .binary_search_by_key(&event.handle, |e| e.handle)
                        .is_err()
                    {
                        if !bucket.remove_handle(event.handle) {
                            return Err(RelQueryError::InconsistentIncrementalDelta);
                        }
                    }
                }
                if adds.len() > 1 {
                    let mut added = Vec::with_capacity_in(adds.len(), MetadataAllocation);
                    added.extend(
                        adds.iter()
                            .filter(|e| {
                                deletes
                                    .binary_search_by_key(&e.handle, |d| d.handle)
                                    .is_err()
                            })
                            .map(|e| e.handle),
                    );
                    bucket.insert_batch1103(&added)?;
                } else if let Some(event) = adds.first() {
                    if deletes
                        .binary_search_by_key(&event.handle, |e| e.handle)
                        .is_err()
                        && !bucket.insert_ordered1103(event.handle)
                    {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                }
                if bucket.is_empty() {
                    group.types.remove(&ty);
                } else {
                    group.types.insert(ty, bucket);
                }
                begin = type_end;
            }
            if !changed {
                continue;
            }
            if disjoint {
                suffix.push((coordinate, group));
            } else {
                changes.push((coordinate, (!group.types.is_empty()).then_some(group)));
            }
        }
        let accepted = if disjoint {
            next.coordinates
                .append_disjoint_sorted_suffix_in1059(suffix)
        } else if changes.iter().all(|(_, group)| group.is_some()) {
            // Rank span bounds density without a secondary index. Only
            // insertion/update-only batches use the same-height upsert.
            let dense = changes.len() > 32 && {
                let first = self.coordinates.rank_before(&changes[0].0);
                let last = self.coordinates.rank_before(&changes.last().unwrap().0);
                last.saturating_sub(first) <= changes.len().saturating_mul(4)
            };
            if dense {
                let _phase = cfmd_allocator::AllocationPhase::start("b11065_posting_dense_upsert");
                next.coordinates
                    .upsert_sorted_by1064(&changes, |_, _, group| group.as_ref().unwrap().clone())
            } else {
                let _phase = cfmd_allocator::AllocationPhase::start("b11065_posting_sparse_upsert");
                for (coordinate, group) in changes {
                    next.coordinates.insert(coordinate, group.unwrap());
                }
                true
            }
        } else {
            let _phase = cfmd_allocator::AllocationPhase::start("b11065_posting_delete_patch");
            next.coordinates.patch_sorted_unique_owned(&changes)
        };
        if !accepted {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        Ok(next)
    }

    /// Source-certified B1 handles are unique within each sign. One scalar
    /// tuple sort deduplicates nested same-cell refs and cancels opposite
    /// signs before any resident posting edit. No per-cell lookup vector.
    fn advance_borrowed_postings_admitted1688<'a>(
        &self,
        old: impl ExactSizeIterator<Item = &'a [Value]>,
        removed: &[OccurrenceHandle],
        next: impl ExactSizeIterator<Item = &'a [Value]>,
        inserted: &[OccurrenceHandle],
        work: &mut crate::OccurrenceWork1105,
    ) -> Result<Self, RelQueryError> {
        use RelQueryError::{
            InconsistentIncrementalDelta as Bad, OccurrenceWorkBudgetExceeded1105 as Budget,
        };
        if old.len() != removed.len() || next.len() != inserted.len() {
            return Err(Bad);
        }
        type Coordinate = (usize, kernel_types::EntityId);
        type Event = (Coordinate, kernel_types::SemanticId, OccurrenceHandle, bool);
        fn layout<T>(n: usize) -> Result<usize, RelQueryError> {
            std::alloc::Layout::array::<T>(n)
                .map(|l| l.size())
                .map_err(|_| Budget)
        }
        let mut events = Vec::<Event, _>::new_in(MetadataAllocation);
        for ((row, &handle), insert) in old
            .zip(removed)
            .map(|p| (p, false))
            .chain(next.zip(inserted).map(|p| (p, true)))
        {
            for (column, value) in row.iter().enumerate() {
                value.try_visit_indexed_entity_nodes1688(&mut |identity| {
                    work.charge(1)?;
                    let Some((ty, id)) = identity else {
                        return Ok::<_, RelQueryError>(());
                    };
                    if events.len() == events.capacity() {
                        let old = events.capacity();
                        let new = old.checked_mul(2).ok_or(Budget)?.max(4);
                        work.reserve_plan_layout1253(layout::<Event>(new)?)?;
                        events.try_reserve_exact(new - old).map_err(|_| Budget)?;
                        work.release_plan_layout1253(layout::<Event>(old)?);
                    }
                    events.push(((column, id), ty, handle, insert));
                    Ok(())
                })?;
            }
        }
        if events.is_empty() {
            return Ok(self.clone());
        }
        kernel_semantics::checked_canonical_sort1307(&mut events, |a, b| {
            work.charge(1)?;
            Ok::<_, RelQueryError>(a.cmp(b))
        })?;
        let n = events.len();
        let mut cursor = 0;
        for i in 0..n {
            work.charge(1)?;
            if i == 0 || events[i] != events[cursor - 1] {
                events[cursor] = events[i];
                cursor += 1;
            }
        }
        events.truncate(cursor);
        let same_coordinate = |a: &Event, b: &Event| a.0 == b.0;
        let same_type = |a: &Event, b: &Event| a.1 == b.1;
        let same_handle = |a: &Event, b: &Event| a.2 == b.2;
        let memory = layout::<Event>(events.capacity())?;
        let limit = events
            .chunk_by(same_coordinate)
            .flat_map(|group| group.chunk_by(same_type))
            .map(|group| group.len())
            .max()
            .ok_or(Bad)?;
        let scratch = layout::<OccurrenceHandle>(limit)?
            .checked_mul(2)
            .ok_or(Budget)?;
        work.reserve_plan_layout1253(scratch)?;
        let mut retire = Vec::with_capacity_in(limit, MetadataAllocation);
        let mut birth = Vec::with_capacity_in(limit, MetadataAllocation);
        let mut result = self.clone();
        for coordinate in events.chunk_by(same_coordinate) {
            let key = coordinate[0].0;
            let mut group = self
                .coordinates
                .try_get_by1276(|candidate| {
                    work.charge(1)?;
                    Ok::<_, RelQueryError>(candidate.cmp(&key))
                })?
                .map(|(_, group)| group.clone())
                .unwrap_or_default();
            let mut changed = false;
            for ty in coordinate.chunk_by(same_type) {
                retire.clear();
                birth.clear();
                let mut bucket = group
                    .types
                    .get(&ty[0].1)
                    .cloned()
                    .unwrap_or_else(OccurrenceBucket::empty);
                for signed in ty.chunk_by(same_handle) {
                    work.charge(1)?;
                    let h = signed[0].2;
                    match signed {
                        [both0, both1] if !both0.3 && both1.3 => {
                            if !bucket.contains_sorted1056(h) {
                                return Err(Bad);
                            }
                        }
                        [event] if event.3 => birth.push(h),
                        [..] if signed.len() == 1 => retire.push(h),
                        _ => return Err(Bad),
                    }
                }
                if retire.is_empty() && birth.is_empty() {
                    continue;
                }
                changed = true;
                bucket.edit_class_members_admitted1682(&retire, false, work)?;
                bucket.edit_class_members_admitted1682(&birth, true, work)?;
                group.types.edit_admitted1689(
                    ty[0].1,
                    (!bucket.is_empty()).then_some(bucket),
                    work,
                )?;
            }
            if !changed {
                continue;
            }
            work.edit_explicit_index1666(
                &mut result.coordinates,
                coordinate[0].0,
                (!group.types.is_empty()).then_some(group),
                |a, b, w| {
                    w.charge(1)?;
                    Ok(a.cmp(b))
                },
            )?;
        }
        drop((events, retire, birth));
        work.release_plan_layout1253(memory.checked_add(scratch).ok_or(Budget)?);
        Ok(result)
    }

    fn rebase(&self, ordered: &OrderedOccurrencePages) -> Result<Self, RelQueryError> {
        let mut output = Self::default();
        for ((column, id), group) in &self.coordinates {
            for (ty, bucket) in &group.types {
                for handle in bucket {
                    let rank = ordered
                        .rank_of(handle)
                        .ok_or(RelQueryError::StructuralRewriteBaseMismatch)?;
                    output.insert(
                        *column,
                        *ty,
                        *id,
                        OccurrenceHandle {
                            slot: rank,
                            generation: 0,
                        },
                    );
                }
            }
        }
        Ok(output)
    }

    #[cfg(test)]
    fn numeric_snapshot(&self) -> BTreeMap<(usize, kernel_types::EntityId), OccurrenceBucket> {
        self.coordinates
            .iter()
            .map(|(key, _)| (*key, OccurrenceBucket::from_vec(self.handles(key.0, key.1))))
            .collect()
    }
}

#[derive(Debug, Clone)]
pub struct RelationBaseContent {
    canonicalizers: Vec<kernel_semantics::CompiledEquivalence>,
    occurrences: CanonicalClassPages,
    ordered_occurrences: OrderedOccurrencePages,
    entity_postings: GroupedEntityPostings,
    next_occurrence_slot: usize,
}

impl kernel_model::NativeRelationOrder1117 for RelationBaseContent {
    fn len(&self) -> usize {
        self.ordered_occurrences.len()
    }
    fn handle_at(&self, rank: usize) -> Option<kernel_types::StableRowHandle> {
        self.ordered_occurrences.handle_at_rank(rank)
    }
    fn rank_of(&self, handle: kernel_types::StableRowHandle) -> Option<usize> {
        self.ordered_occurrences.rank_of(&handle)
    }
}

impl RelationBaseWitness {
    pub fn pin_native_order1117(&self) -> kernel_model::PinnedRelationOrder1117 {
        kernel_model::PinnedRelationOrder1117(self.content.clone())
    }
}

impl std::ops::Deref for RelationBaseWitness {
    type Target = RelationBaseContent;

    fn deref(&self) -> &Self::Target {
        &self.content
    }
}

#[cfg(test)]
impl std::ops::DerefMut for RelationBaseWitness {
    fn deref_mut(&mut self) -> &mut Self::Target {
        Arc::make_mut(&mut self.content)
    }
}

/// Historical Γ carries only the support information needed to certify exact
/// value deltas. Current-revision projection shares the B1 source without a
/// clone of its nodes; the first historical inverse converts once to a compact
/// multiplicity carrier. Historical states cannot authorize physical handles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RelationSupportWitness {
    Current(RelationBaseWitness),
    Historical(historical_gamma_support::CompactHistoricalGammaSupport),
}

impl RelationSupportWitness {
    #[must_use]
    pub const fn relation(&self) -> kernel_types::SemanticId {
        match self {
            Self::Current(witness) => witness.relation,
            Self::Historical(witness) => witness.relation(),
        }
    }

    #[must_use]
    pub fn result_type(&self) -> &RelType {
        match self {
            Self::Current(witness) => &witness.result_type,
            Self::Historical(witness) => witness.result_type(),
        }
    }

    #[must_use]
    pub fn semantic_context(&self) -> &kernel_schema::SemanticContext {
        match self {
            Self::Current(witness) => witness.semantic_context.context(),
            Self::Historical(witness) => witness.semantic_context(),
        }
    }

    pub fn advance_exact(
        &self,
        target_revision: kernel_types::RevisionId,
        delta: &RelationDelta,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        match self {
            Self::Current(witness) => Ok(Self::Current(witness.advance(
                target_revision,
                delta,
                registry,
            )?)),
            Self::Historical(witness) => Ok(Self::Historical(
                witness.transition(target_revision, delta)?,
            )),
        }
    }

    /// Value-only inverses cannot recover historical stable-handle identity.
    /// Historical state therefore transitions to a multiplicity-only authority.
    pub fn rewind_exact(
        &self,
        source_revision: kernel_types::RevisionId,
        forward_delta: &RelationDelta,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        self.rewind_exact_rows(
            source_revision,
            &forward_delta.inserted,
            &forward_delta.removed,
            &forward_delta.result_type,
            registry,
        )
    }

    /// An exact inverse of a source-bound forward relation transition. The
    /// inverse swaps borrowed row slices, never materializing inverse rows.
    pub fn rewind_exact_rows(
        &self,
        source_revision: kernel_types::RevisionId,
        forward_inserted: &[crate::Row],
        forward_removed: &[crate::Row],
        result_type: &RelType,
        _registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        if let Self::Current(witness) = self {
            if result_type == &witness.result_type
                && forward_removed.is_empty()
                && forward_inserted.len() == witness.ordered_occurrences.len()
            {
                let mut removed_keys = forward_inserted
                    .iter()
                    .map(|row| witness.canonical_key(row))
                    .collect::<Result<Vec<_>, _>>()?;
                removed_keys.sort_unstable();
                let mut removed = removed_keys.iter();
                for (key, bucket) in &witness.occurrences {
                    for _ in 0..bucket.len() {
                        if removed.next() != Some(key) {
                            return Err(RelQueryError::InconsistentIncrementalDelta);
                        }
                    }
                }
                if removed.next().is_some() {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
                return Ok(Self::Historical(
                    historical_gamma_support::CompactHistoricalGammaSupport::empty_from(
                        witness,
                        source_revision,
                    ),
                ));
            }
        }
        match self {
            Self::Current(witness) => {
                historical_gamma_support::CompactHistoricalGammaSupport::project(witness)
                    .rewind_exact_rows(
                        source_revision,
                        forward_inserted,
                        forward_removed,
                        result_type,
                    )
            }
            Self::Historical(witness) => witness.rewind_exact_rows(
                source_revision,
                forward_inserted,
                forward_removed,
                result_type,
            ),
        }
        .map(Self::Historical)
    }

    /// Historical multiplicity only; this is never an occurrence authority.
    pub fn gamma_class_mass1154(&self, row: &crate::Row) -> Result<usize, RelQueryError> {
        match self {
            Self::Current(witness) => Ok(witness.live_gamma_class_handles(row)?.count()),
            Self::Historical(witness) => witness.gamma_class_mass1154(row),
        }
    }

    pub fn validate_exact_delta(
        &self,
        delta: &RelationDelta,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), RelQueryError> {
        match self {
            Self::Current(witness) => witness.apply_delta_supports(delta, registry).map(|_| ()),
            Self::Historical(witness) => witness.validate_exact_delta(delta),
        }
    }
}

/// Structural persistent-node accounting for one relation witness. This is a
/// kernel diagnostic used by retention/GC hostile tests; it deliberately
/// counts persistent data-structure nodes rather than attempting allocator
/// byte accounting for semantic values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RelationWitnessStorageStats {
    pub occurrence_map_nodes: usize,
    pub ordered_map_nodes: usize,
    pub bucket_vector_nodes: usize,
}

/// Exact persistent-source patch derived from a relation base witness and one
/// semantic delta. Removal ordinals are expressed in the source logical row
/// order; the successor witness is the same Γ-canonical support authority
/// advanced by that delta.
#[derive(Debug, Clone)]
pub struct RelationBaseDeltaAdvance {
    // An in-process source identity proof. The receipt must not authorize an
    // equal-but-distinct witness, nor a historical revision with the same id.
    source_revision: kernel_types::RevisionId,
    source_authority: Arc<()>,
    exact_delta: RelationDelta,
    removed_positions: Vec<usize>,
    removed_handles: Vec<kernel_types::StableRowHandle>,
    inserted_handles: Vec<kernel_types::StableRowHandle>,
    successor: RelationBaseWitness,
}

/// In-process source certificate for value replacement at unchanged B1 identities.
/// A physical-root issuer must additionally certify exact old row bytes before
/// this witness can authorize durable publication.
#[derive(Debug, Clone)]
pub struct RelationBaseUpdateAdvance644 {
    source_revision: kernel_types::RevisionId,
    source_authority: Arc<()>,
    updates: Vec<(kernel_types::StableRowHandle, Row, Row)>,
    successor: RelationBaseWitness,
}

/// A single B1 successor for a finite partial map of exact occurrence edits.
/// Only the source-owned B1 authority may issue the fresh handles.
#[derive(Debug, Clone)]
pub struct RelationBaseMixedAdvance652 {
    source_revision: kernel_types::RevisionId,
    source_authority: Arc<()>,
    removed: Vec<(OccurrenceHandle, Row)>,
    updated: Vec<(OccurrenceHandle, Row, Row)>,
    created: Vec<Row>,
    created_handles: Vec<OccurrenceHandle>,
    successor: RelationBaseWitness,
}

impl RelationBaseMixedAdvance652 {
    #[must_use]
    pub fn certifies_transition(
        &self,
        source: &RelationBaseWitness,
        target: kernel_types::RevisionId,
        removed: &[(OccurrenceHandle, Row)],
        updated: &[(OccurrenceHandle, Row, Row)],
        created: &[Row],
    ) -> bool {
        self.source_revision == source.revision
            && Arc::ptr_eq(&self.source_authority, &source.authority)
            && self.successor.revision == target
            && self.removed == removed
            && self.updated == updated
            && self.created == created
    }

    #[must_use]
    pub fn successor(&self) -> &RelationBaseWitness {
        &self.successor
    }

    #[must_use]
    pub fn created_handles(&self) -> &[OccurrenceHandle] {
        &self.created_handles
    }

    #[must_use]
    pub fn removed(&self) -> &[(OccurrenceHandle, Row)] {
        &self.removed
    }

    #[must_use]
    pub fn updated(&self) -> &[(OccurrenceHandle, Row, Row)] {
        &self.updated
    }

    #[must_use]
    pub fn created(&self) -> &[Row] {
        &self.created
    }
}

impl RelationBaseUpdateAdvance644 {
    #[must_use]
    pub fn certifies_transition(
        &self,
        source: &RelationBaseWitness,
        target: kernel_types::RevisionId,
        updates: &[(kernel_types::StableRowHandle, Row, Row)],
    ) -> bool {
        self.source_revision == source.revision
            && Arc::ptr_eq(&self.source_authority, &source.authority)
            && self.successor.revision == target
            && self.updates == updates
    }

    #[must_use]
    pub const fn successor(&self) -> &RelationBaseWitness {
        &self.successor
    }

    #[must_use]
    pub fn updates(&self) -> &[(kernel_types::StableRowHandle, Row, Row)] {
        &self.updates
    }
}

impl RelationBaseDeltaAdvance {
    /// Authorizes reuse of this source-relative advance only for a clone of
    /// the exact immutable witness which computed it. Nothing about physical
    /// placement follows from this certification.
    #[must_use]
    pub fn certifies_transition(
        &self,
        witness: &RelationBaseWitness,
        target_revision: kernel_types::RevisionId,
        delta: &RelationDelta,
    ) -> bool {
        self.source_revision == witness.revision
            && Arc::ptr_eq(&self.source_authority, &witness.authority)
            && self.successor.revision == target_revision
            && self.exact_delta == *delta
    }

    /// The transition receipt itself owns the exact normalized delta.
    /// A second endpoint-owned delta map would duplicate the same authority.
    #[must_use]
    pub fn matches_exact_delta(&self, delta: &RelationDelta) -> bool {
        self.exact_delta == *delta
    }

    /// Borrow the unique owned semantic effect carried by this source-bound receipt.
    #[must_use]
    pub const fn exact_delta(&self) -> &RelationDelta {
        &self.exact_delta
    }

    #[must_use]
    pub fn removed_positions(&self) -> &[usize] {
        &self.removed_positions
    }

    #[must_use]
    pub const fn successor(&self) -> &RelationBaseWitness {
        &self.successor
    }

    #[must_use]
    pub fn removed_handles(&self) -> &[kernel_types::StableRowHandle] {
        &self.removed_handles
    }

    #[must_use]
    pub fn inserted_handles(&self) -> &[kernel_types::StableRowHandle] {
        &self.inserted_handles
    }

    #[must_use]
    pub fn into_successor(self) -> RelationBaseWitness {
        self.successor
    }
}

impl RelationWitnessStorageStats {
    #[must_use]
    pub const fn total_nodes(self) -> usize {
        self.occurrence_map_nodes
            .saturating_add(self.ordered_map_nodes)
            .saturating_add(self.bucket_vector_nodes)
    }
}

/// Weak probe for persistent nodes unique to one witness relative to a direct
/// successor. Holding the probe never prolongs the lifetime of those nodes.
#[derive(Debug)]
pub struct RelationWitnessStorageProbe {
    occurrence_map: CanonicalClassPagesProbe,
    ordered_map: OrderedOccurrencePagesProbe,
    bucket_vectors: Vec<NativeHandleProbe1682>,
}

impl RelationWitnessStorageProbe {
    #[must_use]
    pub fn total_nodes(&self) -> usize {
        self.occurrence_map
            .total_nodes()
            .saturating_add(self.ordered_map.total_nodes())
            .saturating_add(
                self.bucket_vectors
                    .iter()
                    .map(PersistentOrdMapStorageProbe::total_nodes)
                    .sum::<usize>(),
            )
    }

    #[must_use]
    pub fn live_nodes(&self) -> usize {
        self.occurrence_map
            .live_nodes()
            .saturating_add(self.ordered_map.live_nodes())
            .saturating_add(
                self.bucket_vectors
                    .iter()
                    .map(PersistentOrdMapStorageProbe::live_nodes)
                    .sum::<usize>(),
            )
    }

    #[must_use]
    pub fn is_fully_reclaimed(&self) -> bool {
        self.live_nodes() == 0
    }
}

enum ClassRemoval {
    FifoPrefix(usize),
    ExactOne(OccurrenceHandle),
    Exact(BTreeSet<OccurrenceHandle>),
}

struct ClassOccurrenceAction {
    removal: ClassRemoval,
    append: Vec<OccurrenceHandle>,
}

impl Default for ClassOccurrenceAction {
    fn default() -> Self {
        Self {
            removal: ClassRemoval::FifoPrefix(0),
            append: Vec::new(),
        }
    }
}

impl ClassOccurrenceAction {
    fn apply_same_handle644(
        &self,
        source: Option<&OccurrenceBucket>,
        set_semantics: bool,
    ) -> Result<Option<OccurrenceBucket>, RelQueryError> {
        self.apply(source, set_semantics)
    }
}

impl ClassOccurrenceAction {
    fn delete_fifo(&mut self) -> Result<usize, RelQueryError> {
        match &mut self.removal {
            ClassRemoval::FifoPrefix(count) => {
                let previous = *count;
                *count = count
                    .checked_add(1)
                    .ok_or(RelQueryError::DerivedIdentityExhausted)?;
                Ok(previous)
            }
            ClassRemoval::ExactOne(_) | ClassRemoval::Exact(_) => {
                Err(RelQueryError::InconsistentIncrementalDelta)
            }
        }
    }

    fn delete_exact(&mut self, handle: OccurrenceHandle) -> Result<(), RelQueryError> {
        match &mut self.removal {
            ClassRemoval::FifoPrefix(0) => self.removal = ClassRemoval::ExactOne(handle),
            ClassRemoval::ExactOne(previous) => {
                if *previous == handle {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
                self.removal = ClassRemoval::Exact(BTreeSet::from([*previous, handle]));
            }
            ClassRemoval::Exact(handles) => {
                if !handles.insert(handle) {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
            }
            ClassRemoval::FifoPrefix(_) => return Err(RelQueryError::InconsistentIncrementalDelta),
        }
        Ok(())
    }

    fn apply(
        &self,
        source: Option<&OccurrenceBucket>,
        set_semantics: bool,
    ) -> Result<Option<OccurrenceBucket>, RelQueryError> {
        let mut bucket = source.cloned().unwrap_or_else(OccurrenceBucket::empty);
        if !bucket.is_ordered1103() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        match &self.removal {
            ClassRemoval::FifoPrefix(count) => {
                if *count > bucket.len() {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
                bucket.drop_prefix(*count);
            }
            ClassRemoval::ExactOne(handle) => {
                if !bucket.remove_handle(*handle) {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
            }
            ClassRemoval::Exact(handles) => {
                if handles.len() > bucket.len() {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
                let mut removed = Vec::with_capacity_in(handles.len(), MetadataAllocation);
                removed.extend(handles.iter().copied());
                if !bucket.remove_sorted1103(&removed) {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
            }
        }
        if set_semantics && bucket.len() + self.append.len() > 1 {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        bucket.insert_batch1103(&self.append)?;
        Ok((!bucket.is_empty()).then_some(bucket))
    }
}

struct RelationSupportTransition {
    occurrences: CanonicalClassPages,
    ordered_occurrences: OrderedOccurrencePages,
    next_occurrence_slot: usize,
    removed_keys: Vec<CanonicalRowKey>,
    inserted_keys: Vec<CanonicalRowKey>,
    removed_handles: Vec<kernel_types::StableRowHandle>,
    inserted_handles: Vec<kernel_types::StableRowHandle>,
    removed_positions: Vec<usize>,
}

impl PartialEq for RelationBaseWitness {
    fn eq(&self, other: &Self) -> bool {
        self.revision == other.revision
            && self.relation == other.relation
            && self.result_type == other.result_type
            && self.semantic_context == other.semantic_context
            && self.occurrences == other.occurrences
            && self.ordered_occurrences == other.ordered_occurrences
            && self.next_occurrence_slot == other.next_occurrence_slot
    }
}

impl Eq for RelationBaseWitness {}

impl RelationBaseWitness {
    /// Check a newly reconstructed *live* canonical projection without resetting
    /// the source's semantic occurrence high-watermark.  A pure DELETE of the
    /// highest issued handle leaves no evidence of that retired ID in the live
    /// rows.  The independently supplied source witness remains authoritative
    /// for subsequent occurrence allocation after recovery.
    #[must_use]
    pub fn certifies_live_reconstruction(&self, rebuilt: &Self) -> bool {
        self.revision == rebuilt.revision
            && self.relation == rebuilt.relation
            && self.result_type == rebuilt.result_type
            && self.semantic_context == rebuilt.semantic_context
            && self.occurrences == rebuilt.occurrences
            && self.ordered_occurrences == rebuilt.ordered_occurrences
            && self.entity_postings == rebuilt.entity_postings
            && self.next_occurrence_slot >= rebuilt.next_occurrence_slot
    }

    /// Independently certifies all live Γ and FIFO facts from borrowed relation
    /// rows, without allocating a second witness or owned relation image.
    pub fn certify_borrowed_live_rows<'a>(
        &self,
        rows: impl Iterator<Item = &'a Vec<Value>>,
        result_type: &RelType,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<bool, RelQueryError> {
        if self.result_type != *result_type || self.semantic_context.context() != context {
            return Ok(false);
        }
        let canonicalizers = Self::compile_canonicalizers(result_type, context, registry)?;
        let mut expected = self.ordered_occurrences.iter();
        let mut count = 0usize;
        let mut posting_audit = PostingAudit1079::new(&self.entity_postings);
        for row in rows {
            let Some((handle, key)) = expected.next() else {
                return Ok(false);
            };
            if row.len() != canonicalizers.len() || key.len() != row.len() {
                return Ok(false);
            }
            if handle.slot >= self.next_occurrence_slot {
                return Ok(false);
            }
            for (column, ((value, equivalence), canonical)) in
                row.iter().zip(&canonicalizers).zip(key.iter()).enumerate()
            {
                if !value_shape_matches_type(value, &result_type.columns[column])
                    || !equivalence
                        .matches_canonical_key(value, canonical)
                        .map_err(RelQueryError::from)?
                {
                    return Ok(false);
                }
                if !posting_audit.check_value(column, value, *handle) {
                    return Ok(false);
                }
            }
            count += 1;
        }
        if expected.next().is_some()
            || self
                .occurrences
                .values()
                .map(OccurrenceBucket::len)
                .sum::<usize>()
                != count
        {
            return Ok(false);
        }
        let set_semantics = matches!(
            result_type.semantics,
            kernel_schema::RelationSemantics::Set { .. }
        );
        let mut occurrence_lookup = OrderedHandleLookupCursor::new();
        for (key, bucket) in &self.occurrences {
            if bucket.is_empty() || (set_semantics && bucket.len() != 1) {
                return Ok(false);
            }
            let mut previous = None;
            for handle in bucket {
                if previous.is_some_and(|p| handle <= p)
                    || self
                        .ordered_occurrences
                        .get_with_cursor(handle, &mut occurrence_lookup)
                        != Some(key)
                {
                    return Ok(false);
                }
                previous = Some(handle);
            }
        }
        if !posting_audit.finish() {
            return Ok(false);
        }
        Ok(true)
    }

    /// True only when logical order is represented independently of identity.
    pub fn has_explicit_occurrence_order1106(&self) -> bool {
        self.ordered_occurrences.is_explicit1106()
    }

    /// Initial private graph admission. Every B1 identity is bound exactly once
    /// to an immutable structural order key. No raw rows are retained here.
    pub fn bind_private_graph_order1106(
        mut self,
        entries: impl IntoIterator<Item = (OccurrenceHandle, crate::RetainedOrder1295)>,
    ) -> Result<Self, RelQueryError> {
        if !Arc::make_mut(&mut self.content)
            .ordered_occurrences
            .query_order1106(entries)
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        self.authority = Arc::new(());
        Ok(self)
    }

    pub fn bind_private_graph_order_admitted1664<I>(
        mut self,
        entries: impl Fn() -> I,
        work: &mut crate::OccurrenceWork1105,
    ) -> Result<Self, RelQueryError>
    where
        I: Iterator<Item = (OccurrenceHandle, crate::RetainedOrder1295)>,
    {
        Arc::make_mut(&mut self.content)
            .ordered_occurrences
            .query_order_admitted1664(entries, work)?;
        self.authority = Arc::new(());
        Ok(self)
    }

    /// Cold admission of an independently supplied physical FIFO order.
    /// The unordered identity builder is deliberately not an order certificate.
    pub fn admit_recovered_order1106(
        mut self,
        handles: &[OccurrenceHandle],
    ) -> Result<Self, RelQueryError> {
        if !Arc::make_mut(&mut self.content)
            .ordered_occurrences
            .recovered_order1106(handles)
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        self.authority = Arc::new(());
        Ok(self)
    }

    pub fn admit_recovered_cold_order1351(
        mut self,
        handles: &[OccurrenceHandle],
        work: &mut crate::OccurrenceWork1105,
    ) -> Result<Self, RelQueryError> {
        Arc::make_mut(&mut self.content)
            .ordered_occurrences
            .recovered_order_cold1351(handles, work)?;
        self.authority = Arc::new(());
        Ok(self)
    }
    pub fn inherit_source_order1109(mut self, source: &Self) -> Result<Self, RelQueryError> {
        if !Arc::make_mut(&mut self.content)
            .ordered_occurrences
            .inherit_source_order1109(&source.ordered_occurrences)
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        self.authority = Arc::new(());
        Ok(self)
    }

    pub fn restore_source_birth_order1109(
        mut self,
        source: &Self,
        births: &[OccurrenceHandle],
    ) -> Result<Self, RelQueryError> {
        if !Arc::make_mut(&mut self.content)
            .ordered_occurrences
            .restore_source_birth_order1109(
                &source.ordered_occurrences,
                births,
                source.next_occurrence_slot,
            )
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        self.authority = Arc::new(());
        Ok(self)
    }

    pub fn iter_occurrence_handles_by_identity1109(
        &self,
    ) -> impl Iterator<Item = OccurrenceHandle> + '_ {
        self.ordered_occurrences
            .identity_iter1106()
            .map(|(handle, _)| *handle)
    }

    /// Exact edit of the private graph's order metadata after the same B1
    /// identities have been admitted by a raw mixed transition.
    #[doc(hidden)]
    pub fn private_query_class_index_requested1681(
        &self,
        credit: &crate::CoveredPreviewBudget1252,
    ) -> usize {
        let mut seen = std::collections::BTreeSet::new();
        let top = self
            .occurrences
            .audit_requested_owners1665(&mut seen, |a| a.0.issued_by1665(credit));
        let owners = |a: &crate::ReplayBackingAllocation1257| a.0.issued_by1665(credit);
        let buckets = self
            .occurrences
            .values()
            .filter_map(|b| match &b.handles {
                OccurrenceHandles::Ordered(map) => Some(map),
                _ => None,
            })
            .map(|map| map.audit_requested_owners1665(&mut seen, owners))
            .sum::<usize>();
        let mut postings = self
            .entity_postings
            .coordinates
            .audit_requested_owners1665(&mut seen, owners);
        for group in self.entity_postings.coordinates.values() {
            if let CompactTypeBuckets::Many(types) = &group.types {
                postings += types.audit_requested_owners1665(&mut seen, owners);
            }
            for bucket in group.types.values() {
                if let OccurrenceHandles::Ordered(map) = &bucket.handles {
                    postings += map.audit_requested_owners1665(&mut seen, owners);
                }
            }
        }
        top + buckets
            + postings
            + self
                .ordered_occurrences
                .identity_observed_layout1683(credit)
    }
    #[doc(hidden)]
    pub fn private_query_order_index_requested1671(
        &self,
        credit: &crate::CoveredPreviewBudget1252,
    ) -> usize {
        self.ordered_occurrences
            .query_order_index_requested1671(credit)
    }
    #[doc(hidden)]
    pub fn private_query_order_resident_layout1311(
        &self,
        target: &crate::CoveredPreviewBudget1252,
    ) -> usize {
        self.ordered_occurrences
            .query_order_resident_layout1311(target)
    }
    pub fn patch_private_graph_order1106(
        mut self,
        edits: &[(OccurrenceHandle, crate::RetainedOrder1295)],
    ) -> Result<Self, RelQueryError> {
        if edits.is_empty() {
            return Ok(self);
        }
        if !Arc::make_mut(&mut self.content)
            .ordered_occurrences
            .patch_query_order1106(edits)
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        self.authority = Arc::new(());
        Ok(self)
    }

    pub fn patch_private_graph_order_admitted1666(
        mut self,
        edits: &[(OccurrenceHandle, crate::RetainedOrder1295)],
        work: &mut crate::OccurrenceWork1105,
    ) -> Result<Self, RelQueryError> {
        if edits.is_empty() {
            return Ok(self);
        }
        Arc::make_mut(&mut self.content)
            .ordered_occurrences
            .patch_query_order_admitted1666(edits, work)?;
        self.authority = Arc::new(());
        Ok(self)
    }

    /// Exact physical occurrence handles in logical row order.
    ///
    /// These handles are the source-relative identity already owned by the base
    /// witness. Carrier publication reuses them instead of inventing a second
    /// occurrence namespace.
    #[must_use]
    pub fn occurrence_handles_in_logical_order(&self) -> Vec<kernel_types::StableRowHandle> {
        self.ordered_occurrences
            .iter()
            .map(|(handle, _)| *handle)
            .collect()
    }

    /// Borrowed immutable logical occurrence order; no temporary handle array.
    #[must_use]
    pub fn iter_occurrence_handles_in_logical_order(
        &self,
    ) -> impl DoubleEndedIterator<Item = kernel_types::StableRowHandle> + '_ {
        self.ordered_occurrences.iter().map(|(handle, _)| *handle)
    }

    /// Explicit O(N) audit of the complete source B1 Γ partition. Each callback
    /// receives one bounded borrowed class range, with no row materialization
    /// and no separately retained Γ directory. Source-wide coverage follows
    /// from a bijection to the existing ordered occurrence root: every bucket
    /// handle resolves to that same canonical class, handles are unique within
    /// a class, and the total cardinality equals the ordered root's cardinality.
    /// This audit is NOT run during open or ordinary point reads.
    pub fn visit_exhaustive_gamma_page_ranges<E: From<RelQueryError>>(
        &self,
        page_capacity: usize,
        visitor: &mut dyn FnMut(
            &[kernel_semantics::CanonicalEqKey],
            usize,
            usize,
            usize,
            &[OccurrenceHandle],
        ) -> Result<(), E>,
    ) -> Result<GammaPagePartitionEvidence, E> {
        self.visit_exhaustive_gamma_page_ranges_in1055(page_capacity, visitor, std::alloc::Global)
    }

    /// Same Γ partition proof with caller-owned bounded audit scratch.
    pub fn visit_exhaustive_gamma_page_ranges_in1055<E: From<RelQueryError>>(
        &self,
        page_capacity: usize,
        visitor: &mut dyn FnMut(
            &[kernel_semantics::CanonicalEqKey],
            usize,
            usize,
            usize,
            &[OccurrenceHandle],
        ) -> Result<(), E>,
        allocator: impl std::alloc::Allocator,
    ) -> Result<GammaPagePartitionEvidence, E> {
        if !(1..=256).contains(&page_capacity) {
            return Err(RelQueryError::InvalidRevisionTransition.into());
        }
        let set_semantics = matches!(
            self.result_type.semantics,
            kernel_schema::RelationSemantics::Set { .. }
        );
        let mut last_slot = None;
        for (handle, _) in self.ordered_occurrences.identity_iter1106() {
            if last_slot.is_some_and(|last| handle.slot <= last)
                || handle.slot >= self.next_occurrence_slot
            {
                return Err(RelQueryError::InvalidRevisionTransition.into());
            }
            last_slot = Some(handle.slot);
        }
        let mut evidence = GammaPagePartitionEvidence {
            revision: self.revision,
            relation: self.relation,
            classes: 0,
            pages: 0,
            occurrences: 0,
            next_occurrence_slot: self.next_occurrence_slot,
        };
        let mut lookup = OrderedHandleLookupCursor::new();
        let mut page = Vec::with_capacity_in(page_capacity, allocator);
        let mut previous_key: Option<&CanonicalRowKey> = None;
        for (key, bucket) in &self.occurrences {
            if bucket.is_empty()
                || (set_semantics && bucket.len() != 1)
                || previous_key.is_some_and(|previous| previous >= key)
            {
                return Err(RelQueryError::InvalidRevisionTransition.into());
            }
            previous_key = Some(key);
            evidence.classes = evidence
                .classes
                .checked_add(1)
                .ok_or(RelQueryError::InvalidRevisionTransition)?;
            let count = bucket.len();
            let page_count = count.div_ceil(page_capacity);
            let mut previous_handle = None;
            for page_index in 0..page_count {
                page.clear();
                let start = page_index * page_capacity;
                for &handle in bucket.iter_from(start).take(page_capacity) {
                    if previous_handle.is_some_and(|last| last >= handle)
                        || self
                            .ordered_occurrences
                            .get_with_cursor(&handle, &mut lookup)
                            != Some(key)
                    {
                        return Err(RelQueryError::InvalidRevisionTransition.into());
                    }
                    previous_handle = Some(handle);
                    page.push(handle);
                }
                if page.is_empty() || page.len() != (count - start).min(page_capacity) {
                    return Err(RelQueryError::InvalidRevisionTransition.into());
                }
                visitor(key.as_ref(), count, page_index, page_count, &page)?;
                evidence.pages = evidence
                    .pages
                    .checked_add(1)
                    .ok_or(RelQueryError::InvalidRevisionTransition)?;
                evidence.occurrences = evidence
                    .occurrences
                    .checked_add(page.len())
                    .ok_or(RelQueryError::InvalidRevisionTransition)?;
            }
        }
        if evidence.occurrences != self.ordered_occurrences.len() {
            return Err(RelQueryError::InvalidRevisionTransition.into());
        }
        Ok(evidence)
    }

    /// The cold source seal needs the exact Γ partition proof, not a
    /// materialized emission page. Examine every identity/class/rank in the
    /// original roots with typed key comparisons and no scratch roster.
    pub fn certify_cold_gamma_partition1398(
        &self,
        work: &mut crate::OccurrenceWork1105,
    ) -> Result<(), RelQueryError> {
        let bad = || RelQueryError::InvalidRevisionTransition;
        let mut last_slot = None;
        for (handle, _) in self.ordered_occurrences.identity_iter1106() {
            if last_slot.is_some_and(|last| last >= handle.slot)
                || handle.slot >= self.next_occurrence_slot
            {
                return Err(bad());
            }
            last_slot = Some(handle.slot);
        }
        let set = matches!(
            self.result_type.semantics,
            kernel_schema::RelationSemantics::Set { .. }
        );
        let mut last_class: Option<&CanonicalRowKey> = None;
        let mut lookup = OrderedHandleLookupCursor::new();
        let mut total = 0usize;
        for (key, bucket) in &self.occurrences {
            if bucket.is_empty() || set && bucket.len() != 1 {
                return Err(bad());
            }
            if let Some(prior) = last_class {
                if !work
                    .compare_cold_gamma_cells1364(prior.as_slice(), key.as_slice())?
                    .is_lt()
                {
                    return Err(bad());
                }
            }
            last_class = Some(key);
            let mut last_handle = None;
            let mut class_count = 0usize;
            for handle in bucket {
                if last_handle.is_some_and(|last: &OccurrenceHandle| last >= handle) {
                    return Err(bad());
                }
                let admitted = self
                    .ordered_occurrences
                    .get_with_cursor(handle, &mut lookup)
                    .ok_or_else(bad)?;
                if !admitted.ptr_eq(key)
                    && !work
                        .compare_cold_gamma_cells1364(admitted.as_slice(), key.as_slice())?
                        .is_eq()
                {
                    return Err(bad());
                }
                last_handle = Some(handle);
                class_count = class_count.checked_add(1).ok_or_else(bad)?;
            }
            if class_count != bucket.len() {
                return Err(bad());
            }
            total = total.checked_add(class_count).ok_or_else(bad)?;
        }
        if total != self.ordered_occurrences.len() {
            return Err(bad());
        }
        Ok(())
    }

    /// Certifies that a borrowed physical row belongs to the exact pinned B1
    /// Γ-class assigned to one source-relative semantic handle. This does not
    /// trust the physical row's position or perform a whole-relation scan.
    pub fn certifies_physical_row_for_handle(
        &self,
        handle: OccurrenceHandle,
        row: &[Value],
    ) -> Result<bool, RelQueryError> {
        let Some(expected) = self.ordered_occurrences.get(&handle) else {
            return Ok(false);
        };
        if row.len() != self.canonicalizers.len()
            || row.len() != self.result_type.columns.len()
            || row.len() != expected.len()
        {
            return Ok(false);
        }
        for (((value, ty), equivalence), canonical) in row
            .iter()
            .zip(&self.result_type.columns)
            .zip(&self.canonicalizers)
            .zip(expected.iter())
        {
            if !value_shape_matches_type(value, ty)
                || !equivalence.matches_canonical_key(value, canonical)?
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub fn certifies_cold_physical_gamma1399(
        &self,
        handle: OccurrenceHandle,
        row: &[Value],
        work: &mut crate::OccurrenceWork1105,
    ) -> Result<bool, RelQueryError> {
        let Some(expected) = self.ordered_occurrences.get(&handle) else {
            return Ok(false);
        };
        if row.len() != self.canonicalizers.len()
            || row.len() != self.result_type.columns.len()
            || row.len() != expected.len()
        {
            return Ok(false);
        }
        for (((value, ty), equivalence), canonical) in row
            .iter()
            .zip(&self.result_type.columns)
            .zip(&self.canonicalizers)
            .zip(expected.iter())
        {
            if !work.validate_cold_gamma_type1433(value, ty)?
                || !work.matches_cold_physical_gamma1399(equivalence, value, canonical)?
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Check an edited row against its source-issued B1 class and postings.
    pub fn certifies_source_live_row1056(
        &self,
        handle: OccurrenceHandle,
        row: &[Value],
    ) -> Result<bool, RelQueryError> {
        let Some(key) = self.ordered_occurrences.get(&handle) else {
            return Ok(false);
        };
        let Some(bucket) = self.occurrences.get(key) else {
            return Ok(false);
        };
        Ok(handle.slot < self.next_occurrence_slot
            && bucket.contains_sorted1056(handle)
            && (!matches!(
                self.result_type.semantics,
                kernel_schema::RelationSemantics::Set { .. }
            ) || bucket.len() == 1)
            && self.certifies_physical_row_for_handle(handle, row)?
            && self.certifies_typed_scalar_postings_for_row1054(handle, row))
    }

    /// Exact Set mass at a historical endpoint. The caller has audited the
    /// source partition and authenticated the net edits against raw HEAD rows.
    /// Unchanged classes retain admitted mass; only edited classes enter scratch.
    pub fn certify_historical_set_edits1055<'a>(
        &self,
        edits: impl Iterator<Item = (OccurrenceHandle, Option<&'a [Value]>)>,
    ) -> Result<bool, RelQueryError> {
        if !matches!(
            self.result_type.semantics,
            kernel_schema::RelationSemantics::Set { .. }
        ) {
            return Ok(true);
        }
        // Every admitted Set class has exactly one source occurrence. Use
        // that stable source-relative handle as its exact class coordinate.
        // Only restored classes absent from HEAD need their canonical tuples.
        let allocator = cfmd_allocator::HistoryScratchAllocation;
        let mut events = Vec::new_in(allocator);
        let mut absent = Vec::new_in(allocator);
        let mut keys = Vec::new_in(allocator);
        let mut scratch = CanonicalKeyScratch::new(self.canonicalizers.len());
        let mut previous = None;
        for (handle, row) in edits {
            if previous.is_some_and(|h| h >= handle) || handle.generation != 0 {
                return Ok(false);
            }
            previous = Some(handle);
            if let Some(key) = self.ordered_occurrences.get(&handle) {
                let Some(bucket) = self.occurrences.get(key) else {
                    return Ok(false);
                };
                if bucket.len() != 1 || !bucket.contains_sorted1056(handle) {
                    return Ok(false);
                }
                events.push((handle, false));
            }
            if let Some(row) = row {
                if row.len() != self.canonicalizers.len() {
                    return Err(RelQueryError::EquivalenceArityMismatch);
                }
                scratch.fill(row.iter().zip(&self.canonicalizers).map(
                    |(value, equivalence)| equivalence.canonical_key(value).map_err(Into::into),
                ))?;
                if let Some(bucket) = self.occurrences.get(scratch.as_slice()) {
                    if bucket.len() != 1 {
                        return Ok(false);
                    }
                    let owner = *bucket.iter().next().expect("one admitted Set occurrence");
                    events.push((owner, true));
                } else {
                    absent.push(scratch.append_to(&mut keys));
                }
            }
        }
        events.sort_unstable();
        for group in events.chunk_by(|a, b| a.0 == b.0) {
            let added = group.iter().filter(|(_, add)| *add).count();
            let removed = group.len() - added;
            if 1usize
                .checked_sub(removed)
                .and_then(|n| n.checked_add(added))
                .is_none_or(|n| n > 1)
            {
                return Ok(false);
            }
        }
        // Offsets are stable across slab growth. Exact lexicographic ordering
        // and equality exclude duplicate absent classes without hashes.
        absent.sort_unstable_by(|a, b| keys[a.clone()].cmp(&keys[b.clone()]));
        if absent
            .windows(2)
            .any(|pair| keys[pair[0].clone()] == keys[pair[1].clone()])
        {
            return Ok(false);
        }
        Ok(true)
    }

    /// Source-native Γ-class reader over the authoritative B1 occurrence root.
    /// Canonicalizes the requested class once and borrows its exact live FIFO
    /// handles. No full-relation scan or independently retained postings.
    pub fn live_gamma_class_handles(
        &self,
        row: &[Value],
    ) -> Result<impl Iterator<Item = kernel_types::StableRowHandle> + '_, RelQueryError> {
        let key = self.canonical_key(row)?;
        let explicit = self.ordered_occurrences.explicit_class_iter1106(&key);
        let ordinary = if explicit.is_some() {
            None
        } else {
            self.occurrences.get(&key)
        };
        Ok(explicit.into_iter().flatten().chain(
            ordinary
                .into_iter()
                .flat_map(|bucket| bucket.iter().copied()),
        ))
    }

    pub fn canonical_class_key1122(
        &self,
        handle: kernel_types::StableRowHandle,
    ) -> Option<&CanonicalRowKey> {
        self.ordered_occurrences.get(&handle)
    }

    fn class_handle_at_rank1125(
        &self,
        key: &CanonicalRowKey,
        rank: usize,
    ) -> Option<OccurrenceHandle> {
        if self.ordered_occurrences.is_explicit1106() {
            self.ordered_occurrences
                .explicit_class_handle1106(key, rank)
        } else {
            self.occurrences.get(key)?.get(rank).copied()
        }
    }

    fn class_rank_of_handle1125(
        &self,
        key: &CanonicalRowKey,
        handle: OccurrenceHandle,
    ) -> Option<usize> {
        if self.ordered_occurrences.get(&handle)? != key {
            return None;
        }
        if self.ordered_occurrences.is_explicit1106() {
            return self
                .ordered_occurrences
                .explicit_class_rank1125(key, handle);
        }
        match &self.occurrences.get(key)?.handles {
            OccurrenceHandles::Empty => None,
            OccurrenceHandles::One(only) => (*only == handle).then_some(0),
            OccurrenceHandles::Ordered(handles) => handles.rank_of(&handle),
            OccurrenceHandles::Positional(_) => None,
        }
    }

    pub fn live_gamma_class_handle_at_rank1125(
        &self,
        row: &[Value],
        rank: usize,
    ) -> Result<Option<OccurrenceHandle>, RelQueryError> {
        Ok(self.class_handle_at_rank1125(&self.canonical_key(row)?, rank))
    }

    pub fn live_gamma_class_rank_of_handle1125(
        &self,
        row: &[Value],
        handle: OccurrenceHandle,
    ) -> Result<Option<usize>, RelQueryError> {
        Ok(self.class_rank_of_handle1125(&self.canonical_key(row)?, handle))
    }

    pub fn live_gamma_class_mass1122(&self, row: &[Value]) -> Result<usize, RelQueryError> {
        let key = self.canonical_key(row)?;
        Ok(self.occurrences.get(&key).map_or(0, |bucket| bucket.len()))
    }

    #[must_use]
    pub fn occurrence_count(&self) -> usize {
        self.ordered_occurrences.len()
    }

    /// Monotone semantic occurrence allocation frontier, including retired IDs.
    /// This value must survive checkpoint and WAL recovery even when the
    /// greatest previously issued occurrence was deleted.
    #[must_use]
    pub fn next_occurrence_slot(&self) -> usize {
        self.next_occurrence_slot
    }

    #[must_use]
    pub fn logical_position_of_handle(
        &self,
        handle: kernel_types::StableRowHandle,
    ) -> Option<usize> {
        self.ordered_occurrences.rank_of(&handle)
    }

    pub fn logical_position_of_handle_admitted1660(
        &self,
        handle: kernel_types::StableRowHandle,
        work: &mut crate::OccurrenceWork1105,
    ) -> Result<Option<usize>, crate::RelQueryError> {
        self.ordered_occurrences.rank_of_admitted1660(handle, work)
    }
    pub fn occurrence_handle_at_position_admitted1660(
        &self,
        rank: usize,
        work: &mut crate::OccurrenceWork1105,
    ) -> Result<Option<kernel_types::StableRowHandle>, crate::RelQueryError> {
        self.ordered_occurrences
            .handle_at_rank_admitted1660(rank, work)
    }

    /// Exact immutable order pages, not extensional equality or a rank scan.
    pub fn shares_handle_order1098(&self, source: &Self) -> bool {
        self.ordered_occurrences
            .shares_root_with(&source.ordered_occurrences)
    }

    /// Identity membership without constructing the rank-prefix projection.
    pub fn contains_occurrence_handle1056(&self, handle: kernel_types::StableRowHandle) -> bool {
        self.ordered_occurrences.contains_key(&handle)
    }

    /// Exact rank-to-identity lookup from the retained B1 source, without
    /// allocating a second ordered occurrence catalog.
    #[must_use]
    pub fn occurrence_handle_at_position(
        &self,
        position: usize,
    ) -> Option<kernel_types::StableRowHandle> {
        self.ordered_occurrences.handle_at_rank(position)
    }

    #[must_use]
    pub fn unique_historical_entity_position(
        &self,
        column: usize,
        entity: kernel_types::EntityId,
    ) -> Option<usize> {
        let handles = self.entity_postings.handles(column, entity);
        (handles.len() == 1)
            .then(|| self.ordered_occurrences.rank_of(&handles[0]))
            .flatten()
    }

    #[must_use]
    pub fn unique_typed_entity_position(
        &self,
        column: usize,
        entity_type: kernel_types::SemanticId,
        entity: kernel_types::EntityId,
    ) -> Option<usize> {
        let bucket = self.entity_postings.typed(column, entity_type, entity)?;
        if bucket.len() != 1 {
            return None;
        }
        self.ordered_occurrences.rank_of(bucket.iter().next()?)
    }

    #[must_use]
    pub fn entity_reference_occurrence_count(
        &self,
        column: usize,
        entity: kernel_types::EntityId,
    ) -> usize {
        self.historical_entity_occurrence_count(column, entity)
    }

    #[must_use]
    pub fn historical_entity_occurrence_count(
        &self,
        column: usize,
        entity: kernel_types::EntityId,
    ) -> usize {
        self.entity_postings.count(column, entity)
    }

    #[must_use]
    pub fn typed_entity_occurrence_count(
        &self,
        column: usize,
        entity_type: kernel_types::SemanticId,
        entity: kernel_types::EntityId,
    ) -> usize {
        self.entity_postings
            .typed(column, entity_type, entity)
            .map_or(0, OccurrenceBucket::len)
    }

    /// Prove completeness of the scalar identity postings used by the
    /// historical point reader. Together with one membership check per raw
    /// HEAD row, equal mass excludes omitted, extra and duplicate handles.
    /// Nested-value postings are not used by this specialization.
    pub fn certifies_typed_scalar_posting_mass1054(&self) -> bool {
        use kernel_schema::{ScalarType, TypeExpr};
        for (column, ty) in self.result_type.columns.iter().enumerate() {
            let TypeExpr::Scalar(ScalarType::HistoricalEntityId(kind)) = ty else {
                continue;
            };
            let mut mass = 0usize;
            for ((position, _), group) in &self.entity_postings.coordinates {
                if *position != column {
                    continue;
                }
                let Some(bucket) = group.types.get(kind) else {
                    return false;
                };
                if group.types.len() != 1 || bucket.is_empty() {
                    return false;
                }
                let Some(next) = mass.checked_add(bucket.len()) else {
                    return false;
                };
                mass = next;
            }
            if mass != self.occurrence_count() {
                return false;
            }
        }
        true
    }

    pub fn certifies_typed_scalar_postings_for_row1054(
        &self,
        handle: OccurrenceHandle,
        row: &[Value],
    ) -> bool {
        use kernel_schema::{ScalarType, TypeExpr};
        for (column, ty) in self.result_type.columns.iter().enumerate() {
            let TypeExpr::Scalar(ScalarType::HistoricalEntityId(kind)) = ty else {
                continue;
            };
            let Some(Value::HistoricalEntityId { entity_type, id }) = row.get(column) else {
                return false;
            };
            if kind != entity_type {
                return false;
            }
            let Some(bucket) = self.entity_postings.typed(column, *kind, *id) else {
                return false;
            };
            if !bucket.contains_sorted1056(handle) {
                return false;
            }
        }
        true
    }

    /// Borrow the existing typed postings without an intermediate position vector.
    pub fn iter_typed_entity_handles1054(
        &self,
        column: usize,
        entity_type: kernel_types::SemanticId,
        entity: kernel_types::EntityId,
    ) -> impl Iterator<Item = OccurrenceHandle> + '_ {
        self.entity_postings
            .typed(column, entity_type, entity)
            .into_iter()
            .flat_map(|bucket| bucket.iter().copied())
    }

    #[must_use]
    pub fn typed_entity_positions(
        &self,
        column: usize,
        entity_type: kernel_types::SemanticId,
        entity: kernel_types::EntityId,
    ) -> Vec<usize> {
        let mut positions = self
            .entity_postings
            .typed(column, entity_type, entity)
            .into_iter()
            .flat_map(OccurrenceBucket::iter)
            .filter_map(|handle| self.ordered_occurrences.rank_of(handle))
            .collect::<Vec<_>>();
        if self.ordered_occurrences.is_explicit1106() {
            positions.sort_unstable();
        }
        positions
    }

    #[must_use]
    pub fn historical_entity_positions(
        &self,
        column: usize,
        entity: kernel_types::EntityId,
    ) -> Vec<usize> {
        let mut positions = self
            .entity_postings
            .handles(column, entity)
            .iter()
            .filter_map(|handle| self.ordered_occurrences.rank_of(handle))
            .collect::<Vec<_>>();
        if self.ordered_occurrences.is_explicit1106() {
            positions.sort_unstable();
        }
        positions
    }

    fn advance_entity_postings(
        &self,
        delta: &RelationDelta,
        removed: &[OccurrenceHandle],
        inserted: &[OccurrenceHandle],
    ) -> Result<GroupedEntityPostings, RelQueryError> {
        self.entity_postings.advance(delta, removed, inserted)
    }

    #[cfg(test)]
    fn historical_postings_snapshot(
        &self,
    ) -> BTreeMap<(usize, kernel_types::EntityId), OccurrenceBucket> {
        self.entity_postings.numeric_snapshot()
    }

    /// Rebinds a maintained row-identical observation to a new semantic
    /// context without rescanning or re-canonicalizing rows.
    ///
    /// Callers must already hold a structural transport certificate proving
    /// that the relation's row representation is unchanged. This method still
    /// independently verifies the target relation type and compiled
    /// equivalence semantics before reusing the persistent occurrence roots.
    pub fn rebind_observation_identity_context(
        &self,
        target_relation: kernel_types::SemanticId,
        target: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        let relation = target
            .schema
            .relation(target_relation)
            .ok_or(RelQueryError::UnknownRelation(target_relation))?;
        let target_type = RelType {
            columns: relation.columns.clone(),
            semantics: relation.semantics.clone(),
        };
        if target_type != self.result_type {
            return Err(RelQueryError::TypeMismatch);
        }
        let canonicalizers = Self::compile_canonicalizers(&target_type, target, registry)?;
        if canonicalizers != self.canonicalizers {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        let mut rebound = self.clone();
        rebound.relation = target_relation;
        rebound.semantic_context = kernel_semantics::SchemaBinding::certify_source_or_new(
            Some(&self.semantic_context),
            target,
            registry,
        )?;
        Arc::make_mut(&mut rebound.content).canonicalizers = canonicalizers;
        rebound.authority = Arc::new(());
        Ok(rebound)
    }

    /// Reissue an already certified row-identical witness under a new schema epoch.
    /// The caller owns the physical identity transport; changed canonicalizers
    /// require a new witness rather than pretending the old B1 is equivalent.
    pub fn reissue_passthrough_migration1097(
        &self,
        target_revision: kernel_types::RevisionId,
        relation: kernel_types::SemanticId,
        result_type: &RelType,
        binding: &kernel_semantics::SchemaBinding,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Option<Self>, RelQueryError> {
        if target_revision <= self.revision || result_type != &self.result_type {
            return Err(RelQueryError::InvalidRevisionTransition);
        }
        let target = binding.context();
        let definition = target
            .schema
            .relation(relation)
            .ok_or(RelQueryError::UnknownRelation(relation))?;
        if definition.columns != result_type.columns
            || definition.semantics != result_type.semantics
        {
            return Err(RelQueryError::TypeMismatch);
        }
        let canonicalizers = Self::compile_canonicalizers(result_type, target, registry)?;
        if canonicalizers != self.canonicalizers {
            return Ok(None);
        }
        let mut issued = self.clone();
        issued.revision = target_revision;
        issued.relation = relation;
        issued.semantic_context = binding.clone();
        issued.authority = Arc::new(());
        Ok(Some(issued))
    }

    /// O(1) restricted projection of this persistent Γ occurrence root for
    /// support-only validation/history transport.
    #[must_use]
    pub fn support_witness(&self) -> RelationSupportWitness {
        RelationSupportWitness::Current(self.clone())
    }

    /// Residualizes a certified stale Set intent against this current Γ root
    /// without scanning/materializing the relation. Exact current row values
    /// needed by removals are fetched only for the touched Γ classes through
    /// `row_at_logical_position`.
    pub fn residualize_delta_against_support<F>(
        &self,
        delta: &RelationDelta,
        mut row_at_logical_position: F,
    ) -> Result<RelationDelta, RelQueryError>
    where
        F: FnMut(usize) -> Option<Row>,
    {
        if delta.result_type != self.result_type {
            return Err(RelQueryError::TypeMismatch);
        }
        if !matches!(
            self.result_type.semantics,
            kernel_schema::RelationSemantics::Set { .. }
        ) {
            return Ok(delta.clone());
        }

        let removed_keys = delta
            .removed
            .iter()
            .map(|row| self.canonical_key(row))
            .collect::<Result<Vec<_>, _>>()?;
        let inserted_keys = delta
            .inserted
            .iter()
            .map(|row| self.canonical_key(row))
            .collect::<Result<Vec<_>, _>>()?;
        let removed_set = removed_keys.iter().cloned().collect::<BTreeSet<_>>();
        let inserted_set = inserted_keys.iter().cloned().collect::<BTreeSet<_>>();
        if !removed_set.is_disjoint(&inserted_set) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }

        let mut class_state = BTreeMap::<CanonicalRowKey, bool>::new();
        let mut removed = Vec::new();
        for key in removed_keys {
            let present = *class_state
                .entry(key.clone())
                .or_insert_with(|| self.occurrences.contains_key(&key));
            if !present {
                continue;
            }
            let handle = self
                .occurrences
                .get(&key)
                .and_then(|bucket| bucket.iter().next().copied())
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let position = self
                .ordered_occurrences
                .rank_of(&handle)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            removed.push(
                row_at_logical_position(position)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?,
            );
            class_state.insert(key, false);
        }

        let mut inserted = Vec::new();
        for (row, key) in delta.inserted.iter().zip(inserted_keys) {
            let present = *class_state
                .entry(key.clone())
                .or_insert_with(|| self.occurrences.contains_key(&key));
            if present {
                continue;
            }
            inserted.push(row.clone());
            class_state.insert(key, true);
        }

        Ok(RelationDelta {
            inserted,
            removed,
            result_type: self.result_type.clone(),
        })
    }

    /// Rebinds this exact semantic relation to a fresh dense generation-zero
    /// storage-handle domain in the exact physical row order certified by
    /// `seed`, without canonicalizing any row again.
    ///
    /// This is intentionally seed-driven rather than witness-logical-order
    /// driven: a physical overlay may use swap-remove order while the semantic
    /// witness preserves survivor-order + append. Compaction must bind the
    /// semantic classes to the rows it actually materialized.
    pub fn rebind_dense_storage_identity_from_seed(
        &self,
        revision: kernel_types::RevisionId,
        seed: &RelationScanOccurrenceSeed,
    ) -> Result<Self, RelQueryError> {
        if seed.relation != self.relation
            || seed.result_type != self.result_type
            || seed.semantic_context.context() != self.semantic_context.context()
        {
            return Err(RelQueryError::StructuralRewriteBaseMismatch);
        }
        let row_count = seed.row_count();
        let mut ordered = Vec::with_capacity(row_count);
        let mut keyed = Vec::with_capacity(row_count);
        for (slot, key) in seed.canonical_keys_by_row.iter().enumerate() {
            let handle = OccurrenceHandle {
                slot,
                generation: 0,
            };
            ordered.push((handle, key.clone()));
            keyed.push((key.clone(), handle));
        }
        let grouped = group_keyed_occurrences(
            keyed,
            matches!(
                self.result_type.semantics,
                kernel_schema::RelationSemantics::Set { .. }
            ),
        )?;
        let ordered_occurrences = OrderedOccurrencePages::from_sorted_unique_owned(ordered)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let occurrences = from_sorted_class_pages1681(grouped)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let entity_postings = self.entity_postings.rebase(&self.ordered_occurrences)?;
        Ok(Self {
            revision,
            relation: self.relation,
            result_type: self.result_type.clone(),
            semantic_context: self.semantic_context.clone(),
            content: Arc::new(RelationBaseContent {
                canonicalizers: self.canonicalizers.clone(),
                occurrences,
                ordered_occurrences,
                entity_postings,
                next_occurrence_slot: row_count,
            }),
            authority: Arc::new(()),
        })
    }

    /// Structural persistent-node footprint reachable from this witness.
    #[must_use]
    pub fn storage_stats(&self) -> RelationWitnessStorageStats {
        RelationWitnessStorageStats {
            occurrence_map_nodes: self.occurrences.structural_node_count(),
            ordered_map_nodes: self.ordered_occurrences.structural_node_count(),
            bucket_vector_nodes: self
                .occurrences
                .values()
                .map(|bucket| bucket.handles.structural_node_count())
                .sum(),
        }
    }

    /// Exact number of persistent nodes newly introduced by this witness
    /// relative to a direct predecessor. For a lineage produced only by
    /// persistent path-copy transitions, summing this value across successors
    /// gives the exact structural-node growth retained by pinning the lineage.
    #[must_use]
    pub fn structural_nodes_new_since(&self, predecessor: &Self) -> usize {
        let occurrence_map_nodes = self.occurrences.structural_node_count().saturating_sub(
            self.occurrences
                .shared_structural_node_count_with(&predecessor.occurrences),
        );
        let ordered_map_nodes = self
            .ordered_occurrences
            .structural_node_count()
            .saturating_sub(
                self.ordered_occurrences
                    .shared_structural_node_count_with(&predecessor.ordered_occurrences),
            );
        let mut bucket_vector_nodes = 0usize;
        for (key, bucket) in &self.occurrences {
            let nodes = bucket.handles.structural_node_count();
            bucket_vector_nodes = bucket_vector_nodes.saturating_add(
                predecessor.occurrences.get(key).map_or(nodes, |previous| {
                    nodes.saturating_sub(
                        bucket
                            .handles
                            .shared_structural_node_count_with(&previous.handles),
                    )
                }),
            );
        }
        occurrence_map_nodes
            .saturating_add(ordered_map_nodes)
            .saturating_add(bucket_vector_nodes)
    }

    /// Weak probe for nodes reachable only from this witness when compared to
    /// a direct successor. Once all older roots are dropped these nodes must be
    /// reclaimed; the probe itself cannot keep them alive.
    #[must_use]
    pub fn unique_storage_probe_against(&self, successor: &Self) -> RelationWitnessStorageProbe {
        let occurrence_map = self
            .occurrences
            .unique_storage_probe_against(&successor.occurrences);
        let ordered_map = self
            .ordered_occurrences
            .unique_storage_probe_against(&successor.ordered_occurrences);
        let mut bucket_vectors = Vec::new();
        for (key, bucket) in &self.occurrences {
            if let Some(next) = successor.occurrences.get(key) {
                if let Some(probe) = bucket.handles.unique_storage_probe_against(&next.handles)
                    && probe.total_nodes() != 0
                {
                    bucket_vectors.push(probe);
                }
            } else {
                if let Some(probe) = bucket
                    .handles
                    .unique_storage_probe_against(&OccurrenceHandles::Empty)
                    && probe.total_nodes() != 0
                {
                    bucket_vectors.push(probe);
                }
            }
        }
        RelationWitnessStorageProbe {
            occurrence_map,
            ordered_map,
            bucket_vectors,
        }
    }

    pub fn from_occurrence_certificate(
        revision: kernel_types::RevisionId,
        relation: kernel_types::SemanticId,
        certificate: RelationOccurrenceCertificate,
        target_type: RelType,
        target_context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        if certificate.result_type != target_type {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        let source_canonicalizers = Self::compile_canonicalizers(
            &certificate.result_type,
            certificate.semantic_context.context(),
            registry,
        )?;
        let canonicalizers = Self::compile_canonicalizers(&target_type, target_context, registry)?;
        if source_canonicalizers != canonicalizers {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        let ordered_occurrences = Self::ordered_occurrences_from_support(
            &certificate.occurrences,
            certificate.row_count,
        )?;
        Ok(Self {
            revision,
            relation,
            result_type: target_type,
            semantic_context: kernel_semantics::SchemaAuthority::certify(target_context, registry)?,
            content: Arc::new(RelationBaseContent {
                canonicalizers,
                occurrences: certificate.occurrences,
                ordered_occurrences,
                entity_postings: GroupedEntityPostings::default(),
                next_occurrence_slot: certificate.row_count,
            }),
            authority: Arc::new(()),
        })
    }

    pub fn build(
        revision: kernel_types::RevisionId,
        relation: kernel_types::SemanticId,
        rows: &[Row],
        result_type: RelType,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        Self::build_with_schema_binding(
            revision,
            relation,
            rows,
            result_type,
            context,
            registry,
            None,
        )
    }

    pub fn build_with_schema_binding(
        revision: kernel_types::RevisionId,
        relation: kernel_types::SemanticId,
        rows: &[Row],
        result_type: RelType,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        binding: Option<&kernel_semantics::SchemaBinding>,
    ) -> Result<Self, RelQueryError> {
        Self::build_from_row_visit1071::<RelQueryError>(
            revision,
            relation,
            result_type,
            context,
            registry,
            binding,
            |consume| {
                for (slot, row) in rows.iter().enumerate() {
                    consume(
                        OccurrenceHandle {
                            slot,
                            generation: 0,
                        },
                        row,
                    )?;
                }
                Ok(())
            },
        )
    }

    /// Rebuilds the semantic base witness over an already Carrier-owned relation
    /// while preserving the exact stable occurrence namespace carried by the
    /// relation root. This is used at runtime admission/reopen; assigning a fresh
    /// dense handle domain here would silently sever source-relative identity.
    pub fn build_with_occurrence_handles(
        revision: kernel_types::RevisionId,
        relation: kernel_types::SemanticId,
        rows: &[Row],
        handles: &[kernel_types::StableRowHandle],
        result_type: RelType,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        Self::build_with_occurrence_handles_and_schema_binding(
            revision,
            relation,
            rows,
            handles,
            result_type,
            context,
            registry,
            None,
        )
    }

    pub fn build_with_occurrence_handles_and_schema_binding(
        revision: kernel_types::RevisionId,
        relation: kernel_types::SemanticId,
        rows: &[Row],
        handles: &[kernel_types::StableRowHandle],
        result_type: RelType,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        binding: Option<&kernel_semantics::SchemaBinding>,
    ) -> Result<Self, RelQueryError> {
        if rows.len() != handles.len() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        Self::build_from_row_visit1071::<RelQueryError>(
            revision,
            relation,
            result_type,
            context,
            registry,
            binding,
            |consume| {
                for (row, handle) in rows.iter().zip(handles.iter().copied()) {
                    consume(handle, row)?;
                }
                Ok(())
            },
        )
    }

    /// Rebuilds a source-relative B1 certificate from exact old raw occurrences
    /// and the independently retained monotone allocation frontier. Deleted
    /// maximum-slot occurrences cannot be recovered from live handles alone.
    /// This is a pure reconstruction, not a historical checkpoint admission.
    #[allow(clippy::too_many_arguments)]
    pub fn build_with_occurrence_frontier719(
        revision: kernel_types::RevisionId,
        relation: kernel_types::SemanticId,
        rows: &[Row],
        handles: &[kernel_types::StableRowHandle],
        next_occurrence_slot: usize,
        result_type: RelType,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        binding: Option<&kernel_semantics::SchemaBinding>,
    ) -> Result<Self, RelQueryError> {
        Self::build_with_occurrence_handles_and_schema_binding(
            revision,
            relation,
            rows,
            handles,
            result_type,
            context,
            registry,
            binding,
        )?
        .admit_recovered_order1106(handles)?
        .restore_checkpoint_frontier1048(next_occurrence_slot)
    }

    /// Restore the explicitly persisted B1 frontier on a newly rebuilt witness.
    /// The caller must admit the checkpoint authority independently.
    pub fn restore_checkpoint_frontier1048(
        mut self,
        next_occurrence_slot: usize,
    ) -> Result<Self, RelQueryError> {
        if next_occurrence_slot < self.next_occurrence_slot {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        if self.next_occurrence_slot != next_occurrence_slot {
            Arc::make_mut(&mut self.content).next_occurrence_slot = next_occurrence_slot;
            self.authority = Arc::new(());
        }
        Ok(self)
    }

    /// Construct the exact source-relative Γ witness from borrowed Carrier rows.
    /// No owned row image or alternative row authority is created during recovery.
    pub fn build_from_borrowed_rows_with_schema_binding<'a>(
        revision: kernel_types::RevisionId,
        relation: kernel_types::SemanticId,
        rows: impl Iterator<Item = &'a Row>,
        mut handle_at: impl FnMut(usize) -> Option<kernel_types::StableRowHandle>,
        result_type: RelType,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        binding: Option<&kernel_semantics::SchemaBinding>,
    ) -> Result<Self, RelQueryError> {
        Self::build_from_row_visit1071::<RelQueryError>(
            revision,
            relation,
            result_type,
            context,
            registry,
            binding,
            |consume| {
                for (rank, row) in rows.enumerate() {
                    let handle =
                        handle_at(rank).ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                    consume(handle, row)?;
                }
                Ok(())
            },
        )
    }

    /// Build the exact Gamma witness from a fallible synchronous row stream.
    pub fn build_from_row_visit1071<E: From<RelQueryError>>(
        revision: kernel_types::RevisionId,
        relation: kernel_types::SemanticId,
        result_type: RelType,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        binding: Option<&kernel_semantics::SchemaBinding>,
        visit: impl FnOnce(
            &mut dyn FnMut(kernel_types::StableRowHandle, &[Value]) -> Result<(), E>,
        ) -> Result<(), E>,
    ) -> Result<Self, E> {
        Self::build_from_row_visit_cold_optional1353(
            revision,
            relation,
            result_type,
            context,
            registry,
            binding,
            None,
            visit,
        )
    }

    /// The physical cold Query already verified the independently sourced
    /// output extent and row/handle FIFO; meter its B1 posting owner here.
    pub fn build_from_verified_cold_row_visit1353<E: From<RelQueryError>>(
        revision: kernel_types::RevisionId,
        relation: kernel_types::SemanticId,
        result_type: RelType,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        binding: &kernel_semantics::SchemaBinding,
        work: &mut crate::OccurrenceWork1105,
        visit: impl FnOnce(
            &mut dyn FnMut(kernel_types::StableRowHandle, &[Value]) -> Result<(), E>,
        ) -> Result<(), E>,
    ) -> Result<Self, E> {
        if binding.context() != context {
            return Err(RelQueryError::SemanticRevisionMismatch.into());
        }
        work.begin_semantic_entries1261(binding, registry);
        Self::build_from_row_visit_cold_optional1353(
            revision,
            relation,
            result_type,
            binding.context(),
            registry,
            Some(binding),
            Some(work),
            visit,
        )
    }

    fn build_from_row_visit_cold_optional1353<E: From<RelQueryError>>(
        revision: kernel_types::RevisionId,
        relation: kernel_types::SemanticId,
        result_type: RelType,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        binding: Option<&kernel_semantics::SchemaBinding>,
        mut cold: Option<&mut crate::OccurrenceWork1105>,
        visit: impl FnOnce(
            &mut dyn FnMut(kernel_types::StableRowHandle, &[Value]) -> Result<(), E>,
        ) -> Result<(), E>,
    ) -> Result<Self, E> {
        let canonicalizers = Self::compile_canonicalizers(&result_type, context, registry)?;
        let cold_scratch1362 = if result_type.columns.len() > 4 && cold.is_some() {
            CanonicalRowKey::requested_layout_bytes(result_type.columns.len())
                .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?
        } else {
            0
        };
        if let Some(work) = cold.as_deref_mut() {
            work.reserve_native_cold_layout1348(cold_scratch1362)?;
        }
        let mut grouped = GroupedOccurrenceBuilder::new(&result_type);
        let _posting_phase =
            cfmd_allocator::AllocationPhase::start("cont1079_posting_row_visit_and_support");
        let mut entity_postings = PostingBuild1079::default();
        let mut max_slot: Option<usize> = None;
        visit(&mut |handle, row| {
            if row.len() != result_type.columns.len() {
                return Err(RelQueryError::TypeMismatch.into());
            }
            if let Some(work) = cold.as_deref_mut() {
                for (value, ty) in row.iter().zip(&result_type.columns) {
                    if !work.validate_cold_gamma_type1433(value, ty)? {
                        return Err(RelQueryError::TypeMismatch.into());
                    }
                }
                grouped.push_cold_cells1362(
                    row,
                    &canonicalizers,
                    handle,
                    context,
                    registry,
                    work,
                )?;
            } else {
                if !row
                    .iter()
                    .zip(&result_type.columns)
                    .all(|(value, ty)| value_shape_matches_type(value, ty))
                {
                    return Err(RelQueryError::TypeMismatch.into());
                }
                let key = row.iter().zip(&canonicalizers).map(|(value, equivalence)| {
                    equivalence.canonical_key(value).map_err(Into::into)
                });
                grouped.push(key, handle)?;
            }
            max_slot = Some(max_slot.map_or(handle.slot, |old| old.max(handle.slot)));
            for (column, value) in row.iter().enumerate() {
                if let Some(work) = cold.as_deref_mut() {
                    entity_postings.push_value_cold1353(column, value, handle, work)?;
                } else {
                    entity_postings.push_value(column, value, handle);
                }
            }
            Ok(())
        })?;
        let next_occurrence_slot = max_slot.map_or(Ok(0), |slot| {
            slot.checked_add(1)
                .ok_or(RelQueryError::DerivedIdentityExhausted)
        })?;
        let mut witness = Self::from_grouped_occurrences(
            revision,
            relation,
            result_type,
            context,
            registry,
            binding,
            canonicalizers,
            grouped,
            next_occurrence_slot,
            cold.as_deref_mut(),
        )?;
        let content = Arc::make_mut(&mut witness.content);
        content.entity_postings = if let Some(work) = cold {
            work.release_native_cold_layout1348(cold_scratch1362);
            entity_postings.finish_cold1353(work)?
        } else {
            entity_postings.finish_ordered1103()?
        };
        Ok(witness)
    }

    pub fn build_columnar(
        revision: kernel_types::RevisionId,
        relation: kernel_types::SemanticId,
        row_count: usize,
        columns: &[&[Value]],
        result_type: RelType,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        if columns.len() != result_type.columns.len()
            || columns.iter().any(|column| column.len() != row_count)
        {
            return Err(RelQueryError::TypeMismatch);
        }
        let canonicalizers = Self::compile_canonicalizers(&result_type, context, registry)?;
        let mut grouped = GroupedOccurrenceBuilder::new(&result_type);
        let _phase = cfmd_allocator::AllocationPhase::start("cont1079_posting_columns_and_support");
        let mut entity_postings = PostingBuild1079::default();
        for slot in 0..row_count {
            let handle = OccurrenceHandle {
                slot,
                generation: 0,
            };
            let key = columns
                .iter()
                .zip(&result_type.columns)
                .zip(&canonicalizers)
                .enumerate()
                .map(|(index, ((column, ty), equivalence))| {
                    let value = column.get(slot).ok_or(RelQueryError::TypeMismatch)?;
                    if !value_shape_matches_type(value, ty) {
                        return Err(RelQueryError::TypeMismatch);
                    }
                    entity_postings.push_value(index, value, handle);
                    equivalence.canonical_key(value).map_err(Into::into)
                });
            grouped.push(key, handle)?;
        }
        let mut witness = Self::from_grouped_occurrences(
            revision,
            relation,
            result_type,
            context,
            registry,
            None,
            canonicalizers,
            grouped,
            row_count,
            None,
        )?;
        Arc::make_mut(&mut witness.content).entity_postings =
            entity_postings.finish_ordered1103()?;
        Ok(witness)
    }

    fn compile_canonicalizers(
        result_type: &RelType,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Vec<kernel_semantics::CompiledEquivalence>, RelQueryError> {
        let equivalences = relation_column_equivalences(result_type);
        if equivalences.len() != result_type.columns.len() {
            return Err(RelQueryError::TypeMismatch);
        }
        for (column_type, equivalence) in result_type.columns.iter().zip(equivalences) {
            validate_query_equivalence(*equivalence, column_type, context, registry)?;
        }
        equivalences
            .iter()
            .map(|equivalence| {
                registry
                    .compile_equivalence(context, *equivalence)
                    .map_err(Into::into)
            })
            .collect()
    }

    fn from_grouped_occurrences(
        revision: kernel_types::RevisionId,
        relation: kernel_types::SemanticId,
        result_type: RelType,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        binding: Option<&kernel_semantics::SchemaBinding>,
        canonicalizers: Vec<kernel_semantics::CompiledEquivalence>,
        grouped: GroupedOccurrenceBuilder,
        row_count: usize,
        cold: Option<&mut crate::OccurrenceWork1105>,
    ) -> Result<Self, RelQueryError> {
        let mut cold = cold;
        let (occurrences, count) = if let Some(work) = cold.as_deref_mut() {
            grouped.finish_cold1364(work)?
        } else {
            grouped.finish()?
        };
        let ordered_occurrences =
            Self::ordered_occurrences_from_support_cold1359(&occurrences, count, cold)?;
        let schema_binding = if let Some(binding) = binding {
            if binding.context() != context {
                return Err(RelQueryError::SemanticRevisionMismatch);
            }
            binding.project(registry)?;
            binding.clone()
        } else {
            kernel_semantics::SchemaAuthority::certify(context, registry)?
        };
        Ok(Self {
            revision,
            relation,
            result_type,
            semantic_context: schema_binding,
            content: Arc::new(RelationBaseContent {
                canonicalizers,
                occurrences,
                ordered_occurrences,
                entity_postings: GroupedEntityPostings::default(),
                next_occurrence_slot: row_count,
            }),
            authority: Arc::new(()),
        })
    }

    fn ordered_occurrences_from_support(
        occurrences: &CanonicalClassPages,
        row_count: usize,
    ) -> Result<OrderedOccurrencePages, RelQueryError> {
        Self::ordered_occurrences_from_support_cold1359(occurrences, row_count, None)
    }

    fn ordered_occurrences_from_support_cold1359(
        occurrences: &CanonicalClassPages,
        row_count: usize,
        mut cold: Option<&mut crate::OccurrenceWork1105>,
    ) -> Result<OrderedOccurrencePages, RelQueryError> {
        use RelQueryError::OccurrenceWorkBudgetExceeded1105 as Budget;
        // The allocating owner is selected before admitting this exact
        // scalar identity layout, rather than charging already-built pages.
        if row_count != 0 {
            if let Some(work) = cold.as_deref_mut() {
                drop(work.replay_backing_allocator1257()?);
            }
        }
        let admitted = if let Some(work) = cold.as_deref_mut() {
            let staging =
                std::alloc::Layout::array::<(OccurrenceHandle, CanonicalRowKey)>(row_count)
                    .map_err(|_| Budget)?
                    .size();
            let (new, retained) =
                OrderedOccurrencePages::cold_identity_page_layout1359(row_count).ok_or(Budget)?;
            let transfer = staging.checked_add(new).ok_or(Budget)?;
            work.reserve_native_cold_layout1348(transfer)?;
            Some((transfer, retained))
        } else {
            None
        };
        let mut ordered = if admitted.is_some() {
            let mut vec = Vec::new();
            vec.try_reserve_exact(row_count).map_err(|_| Budget)?;
            vec
        } else {
            Vec::with_capacity(row_count)
        };
        for (key, handles) in occurrences {
            for handle in handles {
                if ordered.len() == row_count {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
                ordered.push((*handle, key.clone()));
            }
        }
        if ordered.len() != row_count {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        if let (Some(work), Some((transfer, retained))) = (cold, admitted) {
            work.sort_native_cold_fixed_index1421(&mut ordered, |(handle, _)| *handle)?;
            let pages = OrderedOccurrencePages::from_cold_identity_pages1683(ordered, work)?;
            if pages.identity_page_requested_layout1359() != retained {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            work.retain_native_cold_placement1349(transfer, retained)?;
            Ok(pages)
        } else {
            ordered.sort_unstable_by_key(|(handle, _)| *handle);
            OrderedOccurrencePages::from_sorted_unique_owned(ordered)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)
        }
    }

    /// Returns execution-facing row evidence directly from this witness
    /// authority. Occurrence buckets remove the oldest live handle, matching
    /// logical survivor-order for both Set and Bag; stable slots are monotone
    /// creation ordinals, so ordered live occurrences are survivor-order + append.
    pub fn logical_scan_occurrence_seed(
        &self,
    ) -> Result<RelationScanOccurrenceSeed, RelQueryError> {
        Ok(RelationScanOccurrenceSeed {
            relation: self.relation,
            result_type: self.result_type.clone(),
            semantic_context: self.semantic_context.clone(),
            canonical_keys_by_row: CanonicalRowEvidence::StableOrder(
                self.ordered_occurrences.clone(),
            ),
        })
    }

    #[must_use]
    pub const fn revision(&self) -> kernel_types::RevisionId {
        self.revision
    }

    #[must_use]
    pub const fn relation(&self) -> kernel_types::SemanticId {
        self.relation
    }

    #[must_use]
    pub const fn result_type(&self) -> &RelType {
        &self.result_type
    }

    #[must_use]
    pub fn semantic_context(&self) -> &kernel_schema::SemanticContext {
        self.semantic_context.context()
    }

    #[must_use]
    pub fn schema_binding(&self) -> &kernel_semantics::SchemaBinding {
        &self.semantic_context
    }

    pub fn schema_projection<'a>(
        &'a self,
        registry: &'a kernel_semantics::SemanticRegistry,
    ) -> Result<kernel_semantics::SchemaProjection<'a>, RelQueryError> {
        self.semantic_context.project(registry).map_err(Into::into)
    }

    /// Bind an already certified, immutable schema epoch without copying its definitions.
    /// Equal numeric revision identifiers never substitute for exact contract equality.
    pub fn bind_schema_binding(
        &mut self,
        binding: kernel_semantics::SchemaBinding,
    ) -> Result<(), RelQueryError> {
        if binding.context() != self.semantic_context.context() {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        self.semantic_context = binding;
        Ok(())
    }

    /// Returns true when two witnesses share the exact persistent Γ-occurrence
    /// root rather than merely describing extensionally equal support.
    #[must_use]
    pub fn shares_occurrence_root_with(&self, other: &Self) -> bool {
        self.occurrences.shares_root_with(&other.occurrences)
    }

    pub fn scan_occurrence_seed(
        &self,
        handles_by_row: &[kernel_types::StableRowHandle],
    ) -> Result<RelationScanOccurrenceSeed, RelQueryError> {
        let live_count = self
            .occurrences
            .values()
            .map(OccurrenceBucket::len)
            .sum::<usize>();
        if handles_by_row.len() != live_count {
            return Err(RelQueryError::StructuralRewriteBaseMismatch);
        }

        let dense_limit = live_count.saturating_mul(4).saturating_add(1024);
        let canonical_keys_by_row = if self.next_occurrence_slot <= dense_limit {
            let mut by_slot = vec![None; self.next_occurrence_slot];
            for (key, handles) in &self.occurrences {
                for handle in handles {
                    let entry = by_slot
                        .get_mut(handle.slot)
                        .ok_or(RelQueryError::StructuralRewriteBaseMismatch)?;
                    if entry.is_some() {
                        return Err(RelQueryError::StructuralRewriteBaseMismatch);
                    }
                    *entry = Some((handle.generation, key.clone()));
                }
            }
            let mut keys = Vec::with_capacity(handles_by_row.len());
            for handle in handles_by_row {
                let (generation, key) = by_slot
                    .get_mut(handle.slot)
                    .and_then(Option::take)
                    .ok_or(RelQueryError::StructuralRewriteBaseMismatch)?;
                if generation != handle.generation {
                    return Err(RelQueryError::StructuralRewriteBaseMismatch);
                }
                keys.push(key);
            }
            if by_slot.into_iter().any(|entry| entry.is_some()) {
                return Err(RelQueryError::StructuralRewriteBaseMismatch);
            }
            keys
        } else {
            let mut by_handle = BTreeMap::new();
            for (key, handles) in &self.occurrences {
                for handle in handles {
                    if by_handle.insert(*handle, key.clone()).is_some() {
                        return Err(RelQueryError::StructuralRewriteBaseMismatch);
                    }
                }
            }
            let mut keys = Vec::with_capacity(handles_by_row.len());
            for handle in handles_by_row {
                keys.push(
                    by_handle
                        .remove(handle)
                        .ok_or(RelQueryError::StructuralRewriteBaseMismatch)?,
                );
            }
            if !by_handle.is_empty() {
                return Err(RelQueryError::StructuralRewriteBaseMismatch);
            }
            keys
        };

        Ok(RelationScanOccurrenceSeed {
            relation: self.relation,
            result_type: self.result_type.clone(),
            semantic_context: self.semantic_context.clone(),
            canonical_keys_by_row: CanonicalRowEvidence::from_dense(canonical_keys_by_row),
        })
    }

    /// Certifies the identity storage-handle domain used by a freshly
    /// factorized current relation. This check deliberately does not
    /// canonicalize any row: the Γ root was already built by this witness.
    #[must_use]
    pub fn certifies_identity_storage_handles(
        &self,
        handles: &[kernel_types::StableRowHandle],
    ) -> bool {
        self.next_occurrence_slot == handles.len()
            && handles
                .iter()
                .copied()
                .enumerate()
                .all(|(slot, handle)| handle.slot == slot && handle.generation == 0)
            && self
                .occurrences
                .values()
                .map(OccurrenceBucket::len)
                .sum::<usize>()
                == handles.len()
    }

    fn canonical_key(&self, row: &[Value]) -> Result<CanonicalRowKey, RelQueryError> {
        if row.len() != self.canonicalizers.len() {
            return Err(RelQueryError::EquivalenceArityMismatch);
        }
        let mut scratch = CanonicalKeyScratch::new(row.len());
        scratch.fill(
            row.iter()
                .zip(&self.canonicalizers)
                .map(|(value, equivalence)| equivalence.canonical_key(value).map_err(Into::into)),
        )?;
        Ok(self
            .occurrences
            .get_key_value(scratch.as_slice())
            .map_or_else(|| scratch.take_key(), |(key, _)| key.clone()))
    }

    /// Exact issuance authority, including genesis revision zero. Equal
    /// content is not an authorization to substitute a different B1 branch.
    #[must_use]
    pub fn certifies_source_authority647(&self, other: &Self) -> bool {
        self.revision == other.revision
            && self.relation == other.relation
            && self.semantic_context == other.semantic_context
            && Arc::ptr_eq(&self.authority, &other.authority)
    }

    #[must_use]
    pub fn certifies_same_base(&self, other: &Self) -> bool {
        if self.relation != other.relation
            || self.result_type != other.result_type
            || self.semantic_context != other.semantic_context
        {
            return false;
        }
        if self.revision == other.revision && Arc::ptr_eq(&self.authority, &other.authority) {
            return true;
        }
        if self.revision != kernel_types::RevisionId::new(0) {
            return false;
        }
        self.occurrences == other.occurrences
            && self.next_occurrence_slot == other.next_occurrence_slot
    }

    fn apply_delta_supports(
        &self,
        delta: &RelationDelta,
        _registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationSupportTransition, RelQueryError> {
        if delta.result_type != self.result_type {
            return Err(RelQueryError::TypeMismatch);
        }
        let removed_keys = delta
            .removed
            .iter()
            .map(|row| self.canonical_key(row))
            .collect::<Result<Vec<_>, _>>()?;
        let inserted_keys = delta
            .inserted
            .iter()
            .map(|row| self.canonical_key(row))
            .collect::<Result<Vec<_>, _>>()?;
        self.apply_delta_support_keys(delta, &removed_keys, &inserted_keys, None)
    }

    /// CONT24 BLOCK-DECISION / canonical support + occurrence order.
    /// GOAL: exact Bag FIFO / Set uniqueness; stable handle-to-key witness;
    /// source logical rank; atomic immutable successor. This capability is
    /// REQUIRED, but the *current separate persistent AVL updates* are not a
    /// mathematical requirement.
    /// MEASURED in CONT23 at N=20k, one AntiJoin output row: derive.patch
    /// median ~12.02 us, nested witness support ~6.66 us in the heavily
    /// instrumented binary. Their medians belong to DIFFERENT profiling scopes.
    /// REBUILD: isolated dual-radix root + inline singleton class / persistent
    /// counted-trie many class, `rnd/cont24/occurrence_compact.rs`. Its u64
    /// canonical IDs DO NOT yet represent arbitrary CFMD Γ/equality contexts.
    /// Status: independent R&D only; production implementation unchanged.
    fn apply_delta_support_keys(
        &self,
        delta: &RelationDelta,
        removed_keys: &[CanonicalRowKey],
        inserted_keys: &[CanonicalRowKey],
        exact_removed: Option<&[OccurrenceHandle]>,
    ) -> Result<RelationSupportTransition, RelQueryError> {
        if delta.result_type != self.result_type
            || removed_keys.len() != delta.removed.len()
            || inserted_keys.len() != delta.inserted.len()
        {
            return Err(RelQueryError::TypeMismatch);
        }
        if exact_removed.is_some_and(|handles| handles.len() != removed_keys.len()) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let set_semantics = matches!(
            self.result_type.semantics,
            kernel_schema::RelationSemantics::Set { .. }
        );
        let phase1061 = cfmd_allocator::AllocationPhase::start("b11061_classes");
        if removed_keys.is_empty() && inserted_keys.len() > 1 {
            // The canonical class order is required by the published witness,
            // not for grouping an already-monotone *disjoint* input stream.
            // Consume such a source once, preserving FIFO without a transient
            // BTree/HashMap and without repeating a lookup for every class.
            let sorted_disjoint = self
                .occurrences
                .iter()
                .next_back()
                .is_none_or(|(last, _)| last < &inserted_keys[0])
                && inserted_keys.windows(2).all(|pair| pair[0] <= pair[1]);
            let mut inserted_handles = Vec::with_capacity(inserted_keys.len());
            let mut owners = Vec::with_capacity(inserted_keys.len());
            let mut next_occurrence_slot = self.next_occurrence_slot;
            let mut grouped =
                BTreeMap::<CanonicalRowKey, (OccurrenceBucket, OccurrenceBucket)>::new();
            let mut sorted_groups =
                Vec::<(CanonicalRowKey, OccurrenceBucket), _>::new_in(MetadataAllocation);
            for key in inserted_keys {
                let handle = OccurrenceHandle {
                    slot: next_occurrence_slot,
                    generation: 0,
                };
                next_occurrence_slot = next_occurrence_slot
                    .checked_add(1)
                    .ok_or(RelQueryError::DerivedIdentityExhausted)?;
                if sorted_disjoint {
                    if let Some((previous_key, handles)) = sorted_groups.last_mut()
                        && previous_key == key
                    {
                        if set_semantics {
                            return Err(RelQueryError::InconsistentIncrementalDelta);
                        }
                        handles.push_positional1103(handle);
                    } else {
                        sorted_groups.push((key.clone(), OccurrenceBucket::single(handle)));
                    }
                    owners.push(sorted_groups.last().expect("inserted class").0.clone());
                } else {
                    let existing = self.occurrences.get_key_value(key);
                    if set_semantics && (existing.is_some() || grouped.contains_key(key)) {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                    let owner = existing.map_or(key, |(owner, _)| owner);
                    let entry = grouped.entry(owner.clone());
                    owners.push(entry.key().clone());
                    entry
                        .or_insert_with(|| {
                            (
                                existing
                                    .map(|(_, bucket)| bucket.clone())
                                    .unwrap_or_else(OccurrenceBucket::empty),
                                OccurrenceBucket::empty(),
                            )
                        })
                        .1
                        .push_positional1103(handle);
                }
                inserted_handles.push(handle);
            }
            let mut occurrences = self.occurrences.clone();
            let accepted = if sorted_disjoint {
                for (_, bucket) in &mut sorted_groups {
                    bucket.seal_ordered1103()?;
                }
                occurrences.append_disjoint_sorted_suffix_in1059(sorted_groups)
            } else {
                let changes = grouped
                    .into_iter()
                    .map(|(key, (mut base, suffix))| {
                        base.insert_batch1103(suffix.positional_slice1103())?;
                        Ok((key, Some(base)))
                    })
                    .collect::<Result<Vec<_>, RelQueryError>>()?;
                occurrences.patch_sorted_unique_owned(&changes)
            };
            if !accepted {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            let inserted_keys = owners;
            drop(phase1061);
            let _phase1061 = cfmd_allocator::AllocationPhase::start("b11061_ordered");
            let mut ordered = Vec::with_capacity_in(inserted_handles.len(), MetadataAllocation);
            ordered.extend(
                inserted_handles
                    .iter()
                    .copied()
                    .zip(inserted_keys.iter().cloned()),
            );
            let mut ordered_occurrences = self.ordered_occurrences.clone();
            if !ordered_occurrences.append_disjoint_sorted_suffix_in1061(ordered) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            return Ok(RelationSupportTransition {
                occurrences,
                ordered_occurrences,
                next_occurrence_slot,
                removed_keys: Vec::new(),
                inserted_keys,
                removed_handles: Vec::new(),
                inserted_handles,
                removed_positions: Vec::new(),
            });
        }
        let mut actions = BTreeMap::<CanonicalRowKey, ClassOccurrenceAction>::new();
        let mut removed_handles = Vec::with_capacity(delta.removed.len());
        let mut explicit_fifo = BTreeMap::<CanonicalRowKey, usize>::new();
        for (index, key) in removed_keys.iter().enumerate() {
            let action = actions.entry(key.clone()).or_default();
            let source = self
                .occurrences
                .get(key)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let handle = if let Some(handles) = exact_removed {
                let handle = handles[index];
                if !source.contains_sorted1056(handle) {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
                action.delete_exact(handle)?;
                handle
            } else if self.ordered_occurrences.is_explicit1106() {
                let rank = explicit_fifo.entry(key.clone()).or_default();
                let handle = self
                    .class_handle_at_rank1125(key, *rank)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                *rank += 1;
                action.delete_exact(handle)?;
                handle
            } else {
                source
                    .iter_from(action.delete_fifo()?)
                    .next()
                    .copied()
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?
            };
            removed_handles.push(handle);
        }
        let mut next_occurrence_slot = self.next_occurrence_slot;
        let mut inserted_handles = Vec::with_capacity(delta.inserted.len());
        for key in inserted_keys {
            let handle = OccurrenceHandle {
                slot: next_occurrence_slot,
                generation: 0,
            };
            next_occurrence_slot = next_occurrence_slot
                .checked_add(1)
                .ok_or(RelQueryError::DerivedIdentityExhausted)?;
            actions.entry(key.clone()).or_default().append.push(handle);
            inserted_handles.push(handle);
        }
        let changes = actions
            .iter()
            .map(|(key, action)| {
                action
                    .apply(self.occurrences.get(key), set_semantics)
                    .map(|bucket| (key.clone(), bucket))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut occurrences = self.occurrences.clone();
        if !occurrences.patch_sorted_unique_owned(&changes) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let inserted_keys = inserted_keys
            .iter()
            .map(|key| {
                occurrences
                    .get_key_value(key)
                    .map(|(owner, _)| owner.clone())
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)
            })
            .collect::<Result<Vec<_>, _>>()?;
        // The exact source-bound delete/append effect is one partial action on
        // the ordered occurrence root. The removed handles were certified by
        // the Γ-class FIFO source above, not inferred from global row ranks.
        // Validate every source key and every fresh birth while applying one
        // immutable page-directory patch; neither operation has an interim root.
        drop(phase1061);
        let _phase1061 = cfmd_allocator::AllocationPhase::start("b11061_ordered");
        let mut ordinal_action = Vec::with_capacity_in(
            removed_handles.len() + inserted_handles.len(),
            MetadataAllocation,
        );
        ordinal_action.extend(
            removed_handles
                .iter()
                .zip(removed_keys)
                .map(|(&handle, key)| (handle, (Some(key), None))),
        );
        ordinal_action.extend(
            inserted_handles
                .iter()
                .zip(&inserted_keys)
                .map(|(&handle, key)| (handle, (None, Some(key)))),
        );
        ordinal_action.sort_unstable_by_key(|(handle, _)| *handle);
        let mut ordered_occurrences = self.ordered_occurrences.clone();
        let removed_positions = ordered_occurrences
            .patch_source_bound_with_positions(&ordinal_action)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        Ok(RelationSupportTransition {
            occurrences,
            ordered_occurrences,
            next_occurrence_slot,
            removed_keys: removed_keys.to_vec(),
            inserted_keys,
            removed_handles,
            inserted_handles,
            removed_positions,
        })
    }

    /// Certifies an epoch-only lift using the actual immutable Γ payload,
    /// not an extensional comparison or a hash. The source and successor have
    /// different source-bound authorities, but exactly one shared content root.
    /// No information about physical placement follows from this certificate.
    #[must_use]
    pub fn certifies_unchanged_content_from(&self, source: &Self) -> bool {
        self.revision > source.revision
            && self.relation == source.relation
            && self.result_type == source.result_type
            && self.semantic_context == source.semantic_context
            && Arc::ptr_eq(&self.content, &source.content)
            && !Arc::ptr_eq(&self.authority, &source.authority)
    }

    /// Shared immutable occurrence/order/key payload across a schema lift.
    #[must_use]
    pub fn shares_passthrough_content1118(&self, source: &Self) -> bool {
        self.relation == source.relation
            && self.result_type == source.result_type
            && Arc::ptr_eq(&self.content, &source.content)
    }

    /// Exact identity lift for a content-unchanged relation under the same
    /// pinned semantic contract. The immutable Γ/FIFO and historical support
    /// roots are shared; only the revision-local receipt authority changes.
    /// A caller may not use this across schema or Γ migration.
    pub fn identity_lift_unchanged_revision(
        &self,
        target_revision: kernel_types::RevisionId,
        target_context: &kernel_schema::SemanticContext,
    ) -> Result<Self, RelQueryError> {
        if target_revision <= self.revision {
            return Err(RelQueryError::InvalidRevisionTransition);
        }
        if self.semantic_context.context() != target_context {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        let mut target = self.clone();
        target.revision = target_revision;
        target.authority = Arc::new(());
        Ok(target)
    }

    /// Borrow the same immutable Γ content and the same source witness identity
    /// under a root-certified epoch. The caller must own the exact root pin;
    /// this method does not certify which parent root contains this witness.
    pub fn admitted_source_epoch(
        &self,
        root_revision: kernel_types::RevisionId,
        context: &kernel_schema::SemanticContext,
    ) -> Result<Self, RelQueryError> {
        if root_revision < self.revision || self.semantic_context.context() != context {
            return Err(RelQueryError::InvalidRevisionTransition);
        }
        let mut admitted = self.clone();
        admitted.revision = root_revision;
        Ok(admitted)
    }

    pub fn advance(
        &self,
        target_revision: kernel_types::RevisionId,
        delta: &RelationDelta,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        Ok(self
            .advance_with_source_positions(target_revision, delta, registry)?
            .into_successor())
    }

    /// Advances this exact support witness and simultaneously resolves every
    /// removed occurrence to its source logical ordinal in O(delta log N).
    /// No relation row buffer is materialized or scanned.
    /// RND-STAGE: `support -> handle rank -> historical -> successor` with each stage
    /// reported separately under CFMD_PASS653_PROFILE. No universal timing invariant.
    /// Issue a single B1 successor from exact source occurrence identities.
    /// The delta carries the value footprint for Γ, but the selected removals
    /// come from the supplied live handles, never from same-value FIFO lookup.
    /// Caller must bind the handles to one current Physical/B1 head before WAL.
    pub fn advance_exact_source_handles641(
        &self,
        target_revision: kernel_types::RevisionId,
        delta: &RelationDelta,
        removed_handles: &[kernel_types::StableRowHandle],
        _registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationBaseDeltaAdvance, RelQueryError> {
        if target_revision <= self.revision || delta.result_type != self.result_type {
            return Err(RelQueryError::InvalidRevisionTransition);
        }
        let phase1061 = cfmd_allocator::AllocationPhase::start("b11061_keys");
        let mut scratch = CanonicalKeyScratch::new(self.canonicalizers.len());
        let mut keys = |rows: &[Row]| -> Result<_, RelQueryError> {
            let mut keys = Vec::with_capacity_in(rows.len(), MetadataAllocation);
            for row in rows {
                if row.len() != self.canonicalizers.len() {
                    return Err(RelQueryError::EquivalenceArityMismatch);
                }
                scratch.fill(row.iter().zip(&self.canonicalizers).map(
                    |(value, equivalence)| equivalence.canonical_key(value).map_err(Into::into),
                ))?;
                keys.push(
                    self.occurrences
                        .get_key_value(scratch.as_slice())
                        .map_or_else(|| scratch.take_key(), |(key, _)| key.clone()),
                );
            }
            Ok(keys)
        };
        let removed_keys = keys(&delta.removed)?;
        let inserted_keys = keys(&delta.inserted)?;
        drop(phase1061);
        let phase1061 = cfmd_allocator::AllocationPhase::start("b11061_support");
        let transition = self.apply_delta_support_keys(
            delta,
            &removed_keys,
            &inserted_keys,
            Some(removed_handles),
        )?;
        drop(phase1061);
        let phase1061 = cfmd_allocator::AllocationPhase::start("b11061_postings");
        let entity_postings = self.advance_entity_postings(
            delta,
            &transition.removed_handles,
            &transition.inserted_handles,
        )?;
        drop(phase1061);
        let _phase1061 = cfmd_allocator::AllocationPhase::start("b11061_receipt");
        let successor = Self {
            revision: target_revision,
            relation: self.relation,
            result_type: self.result_type.clone(),
            semantic_context: self.semantic_context.clone(),
            content: Arc::new(RelationBaseContent {
                canonicalizers: self.canonicalizers.clone(),
                occurrences: transition.occurrences,
                ordered_occurrences: transition.ordered_occurrences,
                entity_postings,
                next_occurrence_slot: transition.next_occurrence_slot,
            }),
            authority: Arc::new(()),
        };
        Ok(RelationBaseDeltaAdvance {
            source_revision: self.revision,
            source_authority: Arc::clone(&self.authority),
            exact_delta: delta.clone(),
            removed_positions: transition.removed_positions,
            removed_handles: transition.removed_handles,
            inserted_handles: transition.inserted_handles,
            successor,
        })
    }

    /// Issue one simultaneous B1 successor for delete, replace and birth.
    /// The source occurrence identities and all old canonical keys are checked
    /// before applying one ordered-key/class/posting patch. Set validity is
    /// tested against the final class cardinalities, permitting atomic swaps.
    pub fn advance_exact_source_mixed652(
        &self,
        target_revision: kernel_types::RevisionId,
        removed: &[(OccurrenceHandle, Row)],
        updated: &[(OccurrenceHandle, Row, Row)],
        created: &[Row],
        _registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationBaseMixedAdvance652, RelQueryError> {
        let (successor, created_handles) = self.advance_mixed_with_births1104(
            target_revision,
            removed,
            updated,
            created,
            None,
            None,
            None,
        )?;
        Ok(RelationBaseMixedAdvance652 {
            source_revision: self.revision,
            source_authority: Arc::clone(&self.authority),
            removed: removed.to_vec(),
            updated: updated.to_vec(),
            created: created.to_vec(),
            created_handles,
            successor,
        })
    }

    /// Private migration candidates may carry source provenance through a
    /// predicate transition. This is not an ordinary committed birth issuer:
    /// the enclosing migration must bind the handles to the exact source
    /// causal prefix and issue a fresh target epoch only at publication.
    pub fn advance_private_query_mixed1104(
        &self,
        target_revision: kernel_types::RevisionId,
        removed: &[(OccurrenceHandle, Row)],
        updated: &[(OccurrenceHandle, Row, Row)],
        created: &[Row],
        source_handles: &[OccurrenceHandle],
        source_frontier: usize,
    ) -> Result<Self, RelQueryError> {
        self.advance_private_query_borrowed1485(
            target_revision,
            removed,
            updated,
            created,
            source_handles,
            source_frontier,
            None,
        )
    }

    pub fn advance_private_query_borrowed1485<R: AsRef<[Value]>, C: AsRef<[Value]>>(
        &self,
        target_revision: kernel_types::RevisionId,
        removed: &[(OccurrenceHandle, R)],
        updated: &[(OccurrenceHandle, R, R)],
        created: &[C],
        source_handles: &[OccurrenceHandle],
        source_frontier: usize,
        authority: Option<(
            &mut crate::OccurrenceWork1105,
            &kernel_semantics::SemanticRegistry,
        )>,
    ) -> Result<Self, RelQueryError> {
        if source_handles.len() != created.len()
            || source_frontier < self.next_occurrence_slot
            || source_handles
                .iter()
                .any(|h| h.generation != 0 || h.slot >= source_frontier)
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        if removed.is_empty() && updated.is_empty() && created.is_empty() {
            return self
                .identity_lift_unchanged_revision(target_revision, self.semantic_context())?
                .restore_checkpoint_frontier1048(source_frontier);
        }
        Ok(self
            .advance_mixed_with_births1104(
                target_revision,
                removed,
                updated,
                created,
                Some((source_handles, source_frontier)),
                authority,
                None,
            )?
            .0)
    }

    pub fn advance_private_query_fused_order1675<R: AsRef<[Value]>, C: AsRef<[Value]>>(
        &self,
        target_revision: kernel_types::RevisionId,
        removed: &[(OccurrenceHandle, R)],
        updated: &[(OccurrenceHandle, R, R)],
        created: &[C],
        source_handles: &[OccurrenceHandle],
        source_frontier: usize,
        labels: &[(OccurrenceHandle, crate::RetainedOrder1295)],
        work: &mut crate::OccurrenceWork1105,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        if source_handles.len() != created.len()
            || source_frontier < self.next_occurrence_slot
            || source_handles
                .iter()
                .any(|h| h.generation != 0 || h.slot >= source_frontier)
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        if removed.is_empty() && updated.is_empty() && created.is_empty() {
            return self
                .identity_lift_unchanged_revision(target_revision, self.semantic_context())?
                .restore_checkpoint_frontier1048(source_frontier)?
                .patch_private_graph_order_admitted1666(labels, work);
        }
        Ok(self
            .advance_mixed_with_births1104(
                target_revision,
                removed,
                updated,
                created,
                Some((source_handles, source_frontier)),
                Some((work, registry)),
                Some(labels),
            )?
            .0)
    }

    fn advance_mixed_with_births1104<R: AsRef<[Value]>, C: AsRef<[Value]>>(
        &self,
        target_revision: kernel_types::RevisionId,
        removed: &[(OccurrenceHandle, R)],
        updated: &[(OccurrenceHandle, R, R)],
        created: &[C],
        private_births: Option<(&[OccurrenceHandle], usize)>,
        mut authority: Option<(
            &mut crate::OccurrenceWork1105,
            &kernel_semantics::SemanticRegistry,
        )>,
        fused_labels: Option<&[(OccurrenceHandle, crate::RetainedOrder1295)]>,
    ) -> Result<(Self, Vec<OccurrenceHandle>), RelQueryError> {
        if target_revision <= self.revision
            || (removed.is_empty() && updated.is_empty() && created.is_empty())
        {
            return Err(RelQueryError::InvalidRevisionTransition);
        }
        use RelQueryError::OccurrenceWorkBudgetExceeded1105 as Budget;
        type Patch = (
            OccurrenceHandle,
            (Option<CanonicalRowKey>, Option<CanonicalRowKey>),
        );
        let input = removed.len().checked_add(updated.len()).ok_or(Budget)?;
        let output = updated.len().checked_add(created.len()).ok_or(Budget)?;
        let coords = input.checked_add(created.len()).ok_or(Budget)?;
        let pair_bytes = |n: usize| {
            std::alloc::Layout::array::<(&[Value], OccurrenceHandle)>(n)
                .map(|l| l.size())
                .map_err(|_| Budget)
        };
        let patch_bytes = std::alloc::Layout::array::<Patch>(coords)
            .map_err(|_| Budget)?
            .size();
        let roster_bytes = pair_bytes(input)?
            .checked_add(pair_bytes(output)?)
            .ok_or(Budget)?;
        if let Some((work, _)) = &mut authority {
            work.reserve_plan_layout1253(roster_bytes.checked_add(patch_bytes).ok_or(Budget)?)?;
        }
        // One exact canonical owner per touched class. Per-occurrence
        // changes sort by a dense private *class tag*, never by source Text.
        type Index = kernel_persistent::AllocatedOrdMap1257<
            CanonicalRowKey,
            (usize, Option<OccurrenceBucket>),
            crate::ReplayBackingAllocation1257,
        >;
        type Event = (usize, bool, OccurrenceHandle);
        let mut actions = Index::default();
        let event_capacity = input.checked_add(output).ok_or(Budget)?;
        let event_bytes = std::alloc::Layout::array::<Event>(event_capacity)
            .map_err(|_| Budget)?
            .size();
        if let Some((work, _)) = &mut authority {
            work.reserve_plan_layout1253(event_bytes)?;
        }
        let mut events = Vec::<Event, _>::with_capacity_in(event_capacity, MetadataAllocation);
        let scratch_bytes = if self.canonicalizers.len() > 4 {
            CanonicalRowKey::requested_layout_bytes(self.canonicalizers.len())
                .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?
        } else {
            0
        };
        if let Some((work, registry)) = &mut authority {
            work.begin_semantic_entries1261(self.schema_binding(), registry);
            work.reserve_plan_layout1253(scratch_bytes)?;
        }
        let mut scratch = CanonicalKeyScratch::new(self.canonicalizers.len());
        let mut canonical_key1487 = |row: &[Value],
                                     issued: &mut Index,
                                     authority: &mut Option<(
            &mut crate::OccurrenceWork1105,
            &kernel_semantics::SemanticRegistry,
        )>|
         -> Result<(CanonicalRowKey, usize), RelQueryError> {
            if row.len() != self.canonicalizers.len() {
                return Err(RelQueryError::EquivalenceArityMismatch);
            }
            if let Some((work, registry)) = authority {
                let base = work.b1_key_scope1489();
                scratch.fill(row.iter().zip(&self.canonicalizers).map(|(value, e)| {
                    work.eq_key1242(self.semantic_context(), registry, e.equivalence(), value)
                }))?;
                if let Some((key, (ordinal, _))) = issued.try_get_by1276(|candidate| {
                    work.compare_placement_class1663(candidate.as_slice(), scratch.as_slice())
                })? {
                    scratch.fill(std::iter::empty())?;
                    work.finish_b1_key_probe1489(base);
                    return Ok((key.clone(), *ordinal));
                }
                let previous = self.occurrences.try_get_by1276(|candidate| {
                    work.compare_placement_class1663(candidate.as_slice(), scratch.as_slice())
                })?;
                let (key, old) = if let Some((key, bucket)) = previous {
                    scratch.fill(std::iter::empty())?;
                    work.finish_b1_key_probe1489(base);
                    (key.clone(), Some(bucket.clone()))
                } else {
                    (scratch.take_key_observed1489(work)?, None)
                };
                let ordinal = issued.len();
                if work
                    .edit_explicit_index1666(
                        issued,
                        key.clone(),
                        Some((ordinal, old)),
                        |a, b, w| w.compare_placement_class1663(a.as_slice(), b.as_slice()),
                    )?
                    .is_some()
                {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
                return Ok((key, ordinal));
            }
            scratch.fill(
                row.iter()
                    .zip(&self.canonicalizers)
                    .map(|(value, e)| e.canonical_key(value).map_err(Into::into)),
            )?;
            if let Some((key, (ordinal, _))) = issued.get_key_value(scratch.as_slice()) {
                return Ok((key.clone(), *ordinal));
            }
            let (key, old) =
                if let Some((key, bucket)) = self.occurrences.get_key_value(scratch.as_slice()) {
                    (key.clone(), Some(bucket.clone()))
                } else {
                    (scratch.take_key(), None)
                };
            let ordinal = issued.len();
            assert!(issued.insert(key.clone(), (ordinal, old)).is_none());
            Ok((key, ordinal))
        };

        let mut ordered_patch = Vec::<Patch, _>::with_capacity_in(coords, MetadataAllocation);
        let mut old_rows = Vec::with_capacity_in(input, MetadataAllocation);
        let mut old_handles = Vec::with_capacity_in(input, MetadataAllocation);
        let mut new_rows = Vec::with_capacity_in(output, MetadataAllocation);
        let mut new_handles = Vec::with_capacity_in(output, MetadataAllocation);
        for (handle, old) in removed {
            let (key, ordinal) = canonical_key1487(old.as_ref(), &mut actions, &mut authority)?;
            if self.ordered_occurrences.get(handle) != Some(&key) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            events.push((ordinal, false, *handle));
            ordered_patch.push((*handle, (Some(key), None)));
            old_rows.push(old.as_ref());
            old_handles.push(*handle);
        }
        for (handle, old, new) in updated {
            let (old_key, old_ordinal) =
                canonical_key1487(old.as_ref(), &mut actions, &mut authority)?;
            let (new_key, new_ordinal) =
                canonical_key1487(new.as_ref(), &mut actions, &mut authority)?;
            if self.ordered_occurrences.get(handle) != Some(&old_key) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            if old_ordinal != new_ordinal {
                events.push((old_ordinal, false, *handle));
                events.push((new_ordinal, true, *handle));
            }
            ordered_patch.push((*handle, (Some(old_key), Some(new_key))));
            old_rows.push(old.as_ref());
            old_handles.push(*handle);
            new_rows.push(new.as_ref());
            new_handles.push(*handle);
        }
        let mut next_slot = self.next_occurrence_slot;
        let mut created_handles = Vec::with_capacity(if private_births.is_none() {
            created.len()
        } else {
            0
        });
        for (index, row) in created.iter().enumerate() {
            let (key, ordinal) = canonical_key1487(row.as_ref(), &mut actions, &mut authority)?;
            let handle = if let Some((handles, frontier)) = private_births {
                let handle = handles[index];
                if self.ordered_occurrences.contains_key(&handle) {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
                next_slot = frontier;
                handle
            } else {
                let handle = OccurrenceHandle {
                    slot: next_slot,
                    generation: 0,
                };
                next_slot = next_slot
                    .checked_add(1)
                    .ok_or(RelQueryError::DerivedIdentityExhausted)?;
                handle
            };
            events.push((ordinal, true, handle));
            ordered_patch.push((handle, (None, Some(key))));
            if private_births.is_none() {
                created_handles.push(handle);
            }
            new_rows.push(row.as_ref());
            new_handles.push(handle);
        }
        drop(canonical_key1487);
        drop(scratch);
        if let Some((work, _)) = &mut authority {
            work.release_plan_layout1253(scratch_bytes);
        }
        // The existing identity roster is the sole duplicate certificate.
        // No second BTreeSet of every touched handle. Neither the class
        // bucket nor the authoritative B1 map has been edited yet.
        if let Some((work, _)) = &mut authority {
            kernel_semantics::checked_canonical_sort1307(&mut ordered_patch, |a, b| {
                work.charge(1)?;
                Ok::<_, RelQueryError>(a.0.cmp(&b.0))
            })?;
        } else {
            ordered_patch.sort_unstable_by_key(|(handle, _)| *handle);
        }
        for pair in ordered_patch.windows(2) {
            if let Some((work, _)) = &mut authority {
                work.charge(1)?;
            }
            if pair[0].0 == pair[1].0 {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
        }
        if let Some((_, frontier)) = private_births {
            next_slot = frontier;
        }
        let set_semantics = matches!(
            self.result_type.semantics,
            kernel_schema::RelationSemantics::Set { .. }
        );
        let class_phase = cfmd_allocator::AllocationPhase::start("b11103_native_classes");
        if let Some((work, _)) = &mut authority {
            kernel_semantics::checked_canonical_sort1307(&mut events, |a, b| {
                work.charge(1)?;
                Ok::<_, RelQueryError>(a.cmp(b))
            })?;
        } else {
            events.sort_unstable();
        }
        type Range = (usize, usize, usize);
        let range_bytes = std::alloc::Layout::array::<Range>(actions.len())
            .map_err(|_| Budget)?
            .size();
        if let Some((work, _)) = &mut authority {
            work.reserve_plan_layout1253(range_bytes)?;
        }
        let mut ranges = Vec::<Range, _>::with_capacity_in(actions.len(), MetadataAllocation);
        ranges.resize(actions.len(), (0, 0, 0));
        let mut cursor = 0usize;
        let mut max_group = 0usize;
        let mut edited_classes = 0;
        for group in events.chunk_by(|x, y| x.0 == y.0) {
            let deletes = group.partition_point(|event| !event.1);
            let end = cursor.checked_add(group.len()).ok_or(Budget)?;
            ranges[group[0].0] = (cursor, cursor + deletes, end);
            max_group = max_group.max(deletes).max(group.len() - deletes);
            cursor = end;
            edited_classes += 1;
        }
        let handles_bytes = std::alloc::Layout::array::<OccurrenceHandle>(max_group)
            .map_err(|_| Budget)?
            .size();
        let class_bytes = std::alloc::Layout::array::<(CanonicalRowKey, Option<OccurrenceBucket>)>(
            edited_classes,
        )
        .map_err(|_| Budget)?
        .size();
        if let Some((work, _)) = &mut authority {
            work.reserve_plan_layout1253(handles_bytes.checked_add(class_bytes).ok_or(Budget)?)?;
        }
        let mut handles = Vec::with_capacity_in(max_group, MetadataAllocation);
        let mut class_changes = Vec::with_capacity_in(edited_classes, MetadataAllocation);
        for (key, (ordinal, old)) in actions.iter() {
            let (start, mid, end) = ranges[*ordinal];
            if start == end {
                continue;
            }
            if let Some((work, _)) = &mut authority {
                work.charge(end - start)?;
            }
            let mut bucket = old.clone().unwrap_or_else(OccurrenceBucket::empty);
            if !bucket.is_ordered1103() {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            handles.clear();
            handles.extend(events[start..mid].iter().map(|r| r.2));
            if let Some((work, _)) = &mut authority {
                bucket.edit_class_members_admitted1682(&handles, false, work)?;
            } else if !bucket.remove_sorted1103(&handles) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            handles.clear();
            handles.extend(events[mid..end].iter().map(|r| r.2));
            if set_semantics && bucket.len() + handles.len() > 1 {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            if let Some((work, _)) = &mut authority {
                bucket.edit_class_members_admitted1682(&handles, true, work)?;
            } else {
                bucket.insert_batch1103(&handles)?;
            }
            let kept = (!bucket.is_empty()).then_some(bucket);
            class_changes.push((key.clone(), kept));
        }
        let action_bytes = actions.estimated_heap_bytes();
        drop(actions);
        drop(handles);
        drop(ranges);
        drop(events);
        if let Some((work, _)) = &mut authority {
            work.release_plan_layout1253(
                event_bytes
                    .checked_add(range_bytes)
                    .and_then(|b| b.checked_add(handles_bytes))
                    .and_then(|b| b.checked_add(action_bytes))
                    .ok_or(Budget)?,
            );
        }
        let mut occurrences = self.occurrences.clone();
        if let Some((work, _)) = &mut authority {
            // Canonical class pages use the same observed native COW route
            // as the private Order maps, with actual typed key admission.
            // Edits are consuming: the current private prefix is not pinned
            // just to apply the next class in this already verified batch.
            for (key, bucket) in class_changes {
                work.edit_explicit_index1666(&mut occurrences, key, bucket, |a, b, w| {
                    w.compare_placement_class1663(a.as_slice(), b.as_slice())
                })?;
            }
        } else if !occurrences.patch_sorted_unique_owned(&class_changes) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        if let Some((work, _)) = &mut authority {
            work.release_plan_layout1253(class_bytes);
        }
        drop(class_phase);
        let mut ordered_occurrences = self.ordered_occurrences.clone();
        if let (Some(labels), Some((work, _))) = (fused_labels, &mut authority) {
            for (_, (_, wanted)) in &mut ordered_patch {
                if let Some(key) = wanted {
                    let Some((owner, _)) = occurrences.try_get_by1276(|candidate| {
                        work.compare_placement_class1663(candidate.as_slice(), key.as_slice())
                    })?
                    else {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    };
                    *key = owner.clone();
                }
            }
            ordered_occurrences.patch_graph_classes_and_order1675(&ordered_patch, labels, work)?;
        } else {
            if !ordered_occurrences.try_patch_sorted_by(
                &ordered_patch,
                |_, actual, (expected, wanted)| {
                    if actual != expected.as_ref() {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                    wanted
                        .as_ref()
                        .map(|key| {
                            occurrences
                                .get_key_value(key)
                                .map(|(owner, _)| owner.clone())
                                .ok_or(RelQueryError::InconsistentIncrementalDelta)
                        })
                        .transpose()
                },
            )? {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
        }
        drop(ordered_patch);
        if let Some((work, _)) = &mut authority {
            work.release_plan_layout1253(patch_bytes);
        }
        let entity_postings = if let Some((work, _)) = &mut authority {
            self.entity_postings
                .advance_borrowed_postings_admitted1688(
                    old_rows.into_iter(),
                    &old_handles,
                    new_rows.into_iter(),
                    &new_handles,
                    work,
                )?
        } else {
            self.entity_postings.advance_borrowed_postings1485(
                old_rows.into_iter(),
                &old_handles,
                new_rows.into_iter(),
                &new_handles,
            )?
        };
        drop(old_handles);
        drop(new_handles);
        if let Some((work, _)) = &mut authority {
            work.release_plan_layout1253(roster_bytes);
        }
        let successor = Self {
            revision: target_revision,
            relation: self.relation,
            result_type: self.result_type.clone(),
            semantic_context: self.semantic_context.clone(),
            content: Arc::new(RelationBaseContent {
                canonicalizers: self.canonicalizers.clone(),
                occurrences,
                ordered_occurrences,
                entity_postings,
                next_occurrence_slot: next_slot,
            }),
            authority: Arc::new(()),
        };
        Ok((successor, created_handles))
    }

    /// Replaces rows at source-bound B1 identities without retiring or rebirthing
    /// an occurrence. This is a semantic witness, not physical row-byte authority.
    /// Class FIFO and entity postings remain ordered by stable handle, even if
    /// an old handle moves into a class containing newer occurrences.
    pub fn advance_exact_source_updates644(
        &self,
        target_revision: kernel_types::RevisionId,
        updates: &[(kernel_types::StableRowHandle, Row, Row)],
        _registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationBaseUpdateAdvance644, RelQueryError> {
        if target_revision <= self.revision || updates.is_empty() {
            return Err(RelQueryError::InvalidRevisionTransition);
        }
        let mut seen = BTreeSet::new();
        let mut actions = BTreeMap::<CanonicalRowKey, ClassOccurrenceAction>::new();
        let mut ordered_patch = Vec::with_capacity(updates.len());
        let mut delta = RelationDelta {
            result_type: self.result_type.clone(),
            removed: Vec::with_capacity(updates.len()),
            inserted: Vec::with_capacity(updates.len()),
        };
        let mut handles = Vec::with_capacity(updates.len());
        for (handle, old, new) in updates {
            if !seen.insert(*handle) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            let old_key = self.canonical_key(old)?;
            let new_key = self.canonical_key(new)?;
            if self.ordered_occurrences.get(handle) != Some(&old_key) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            if old_key != new_key {
                actions.entry(old_key).or_default().delete_exact(*handle)?;
                actions
                    .entry(new_key.clone())
                    .or_default()
                    .append
                    .push(*handle);
            }
            ordered_patch.push((*handle, new_key));
            delta.removed.push(old.clone());
            delta.inserted.push(new.clone());
            handles.push(*handle);
        }
        let set_semantics = matches!(
            self.result_type.semantics,
            kernel_schema::RelationSemantics::Set { .. }
        );
        let class_phase = cfmd_allocator::AllocationPhase::start("b11103_native_classes");
        let class_changes = actions
            .iter()
            .map(|(key, action)| {
                action
                    .apply_same_handle644(self.occurrences.get(key), set_semantics)
                    .map(|bucket| (key.clone(), bucket))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut occurrences = self.occurrences.clone();
        if !occurrences.patch_sorted_unique_owned(&class_changes) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        drop(class_phase);
        ordered_patch.sort_unstable_by_key(|(handle, _)| *handle);
        let mut ordered_occurrences = self.ordered_occurrences.clone();
        let patched =
            ordered_occurrences.try_patch_sorted_by(&ordered_patch, |_, actual, wanted| {
                if actual.is_none() {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
                occurrences
                    .get_key_value(wanted)
                    .map(|(owner, _)| Some(owner.clone()))
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)
            })?;
        if !patched {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let entity_postings = self
            .entity_postings
            .advance_same_handles644(&delta, &handles)?;
        let successor = Self {
            revision: target_revision,
            relation: self.relation,
            result_type: self.result_type.clone(),
            semantic_context: self.semantic_context.clone(),
            content: Arc::new(RelationBaseContent {
                canonicalizers: self.canonicalizers.clone(),
                occurrences,
                ordered_occurrences,
                entity_postings,
                next_occurrence_slot: self.next_occurrence_slot,
            }),
            authority: Arc::new(()),
        };
        Ok(RelationBaseUpdateAdvance644 {
            source_revision: self.revision,
            source_authority: Arc::clone(&self.authority),
            updates: updates.to_vec(),
            successor,
        })
    }

    /// RND-PROFILE 20k instrumented, mixed derive+prepare invocations: witness total
    /// 7.66 us; support 6.66, rank 0.05, historical 0.05 (median; logging perturbs).
    pub fn advance_with_source_positions(
        &self,
        target_revision: kernel_types::RevisionId,
        delta: &RelationDelta,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationBaseDeltaAdvance, RelQueryError> {
        self.advance_with_source_positions_cow(
            target_revision,
            std::borrow::Cow::Borrowed(delta),
            registry,
        )
    }

    /// Transfer the normalized delta into the sole certified transition receipt.
    /// This avoids an independent deep copy of every inserted/removed row.
    pub fn advance_with_source_positions_owned(
        &self,
        target_revision: kernel_types::RevisionId,
        delta: RelationDelta,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationBaseDeltaAdvance, RelQueryError> {
        self.advance_with_source_positions_cow(
            target_revision,
            std::borrow::Cow::Owned(delta),
            registry,
        )
    }

    fn advance_with_source_positions_cow(
        &self,
        target_revision: kernel_types::RevisionId,
        delta: std::borrow::Cow<'_, RelationDelta>,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationBaseDeltaAdvance, RelQueryError> {
        let rnd_enabled = std::env::var_os("CFMD_PASS653_PROFILE").is_some();
        let rnd_started = rnd_enabled.then(std::time::Instant::now);
        // RND-STAGE: exact canonical support mutation.
        let transition = self.apply_delta_supports(&delta, registry)?;
        let rnd_support_us = rnd_started.map_or(0.0, |t| t.elapsed().as_secs_f64() * 1e6);
        let rnd_rank_started = rnd_enabled.then(std::time::Instant::now);
        // The same immutable source-page fold that certified the successor
        // already emitted source-global ranks, independently of event order.
        let removed_positions = transition.removed_positions.clone();
        let rnd_rank_us = rnd_rank_started.map_or(0.0, |t| t.elapsed().as_secs_f64() * 1e6);
        let rnd_history_started = rnd_enabled.then(std::time::Instant::now);
        // RND-STAGE: historical stable-entity witness.
        let entity_postings = self.advance_entity_postings(
            &delta,
            &transition.removed_handles,
            &transition.inserted_handles,
        )?;
        let rnd_history_us = rnd_history_started.map_or(0.0, |t| t.elapsed().as_secs_f64() * 1e6);
        let successor = Self {
            revision: target_revision,
            relation: self.relation,
            result_type: self.result_type.clone(),
            semantic_context: self.semantic_context.clone(),
            content: Arc::new(RelationBaseContent {
                canonicalizers: self.canonicalizers.clone(),
                occurrences: transition.occurrences,
                ordered_occurrences: transition.ordered_occurrences,
                entity_postings,
                next_occurrence_slot: transition.next_occurrence_slot,
            }),
            authority: Arc::new(()),
        };
        if rnd_enabled {
            eprintln!(
                "RND_WITNESS_STAGE|support_us={rnd_support_us:.3}|rank_us={rnd_rank_us:.3}|history_us={rnd_history_us:.3}|total_us={:.3}",
                rnd_started.expect("profile timer").elapsed().as_secs_f64() * 1e6
            );
        }
        Ok(RelationBaseDeltaAdvance {
            source_revision: self.revision,
            source_authority: Arc::clone(&self.authority),
            exact_delta: delta.into_owned(),
            removed_positions,
            removed_handles: transition.removed_handles,
            inserted_handles: transition.inserted_handles,
            successor,
        })
    }

    pub fn advance_storage_resolved(
        &self,
        target_revision: kernel_types::RevisionId,
        resolved: &StorageResolvedRelationDelta,
    ) -> Result<Self, RelQueryError> {
        if resolved.relation != self.relation
            || resolved.semantic_context.context() != self.semantic_context.context()
        {
            return Err(RelQueryError::StructuralRewriteBaseMismatch);
        }
        let transition = self.apply_delta_support_keys(
            &resolved.delta,
            &resolved.removed_keys,
            &resolved.inserted_keys,
            None,
        )?;
        let entity_postings = self.advance_entity_postings(
            &resolved.delta,
            &transition.removed_handles,
            &transition.inserted_handles,
        )?;
        Ok(Self {
            revision: target_revision,
            relation: self.relation,
            result_type: self.result_type.clone(),
            semantic_context: self.semantic_context.clone(),
            content: Arc::new(RelationBaseContent {
                canonicalizers: self.canonicalizers.clone(),
                occurrences: transition.occurrences,
                ordered_occurrences: transition.ordered_occurrences,
                entity_postings,
                next_occurrence_slot: transition.next_occurrence_slot,
            }),
            authority: Arc::new(()),
        })
    }

    pub(crate) fn advance_with_expected_handles(
        &self,
        target_revision: kernel_types::RevisionId,
        delta: &RelationDelta,
        removed_handles: &[kernel_types::StableRowHandle],
        inserted_handles: &[kernel_types::StableRowHandle],
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Option<Self>, RelQueryError> {
        let transition = self.apply_delta_supports(delta, registry)?;
        if transition.removed_handles != removed_handles
            || transition.inserted_handles != inserted_handles
        {
            return Ok(None);
        }
        let entity_postings = self.advance_entity_postings(
            delta,
            &transition.removed_handles,
            &transition.inserted_handles,
        )?;
        Ok(Some(Self {
            revision: target_revision,
            relation: self.relation,
            result_type: self.result_type.clone(),
            semantic_context: self.semantic_context.clone(),
            content: Arc::new(RelationBaseContent {
                canonicalizers: self.canonicalizers.clone(),
                occurrences: transition.occurrences,
                ordered_occurrences: transition.ordered_occurrences,
                entity_postings,
                next_occurrence_slot: transition.next_occurrence_slot,
            }),
            authority: Arc::new(()),
        }))
    }
}

impl<I> PreparedRelationRewrite<I> {
    #[must_use]
    pub fn relation(&self) -> kernel_types::SemanticId {
        self.rewrite.effect().base.relation()
    }

    #[must_use]
    pub const fn rewrite(
        &self,
    ) -> &PreparedStructuralRewrite<
        RelationValue,
        I,
        RelationStructuralEffect,
        kernel_semantics::SemanticRegistry,
    > {
        &self.rewrite
    }

    #[must_use]
    pub fn delta(&self) -> &RelationDelta {
        self.rewrite.effect().delta()
    }

    #[must_use]
    pub fn base_witness(&self) -> &RelationBaseWitness {
        &self.rewrite.effect().base
    }

    #[must_use]
    pub fn removed_occurrence_handles(&self) -> &[kernel_types::StableRowHandle] {
        &self.rewrite.effect().removed_handles
    }

    #[must_use]
    pub fn inserted_occurrence_handles(&self) -> &[kernel_types::StableRowHandle] {
        &self.rewrite.effect().inserted_handles
    }

    #[must_use]
    pub fn removed_occurrence_keys(&self) -> &[CanonicalRowKey] {
        &self.rewrite.effect().removed_keys
    }

    #[must_use]
    pub fn inserted_occurrence_keys(&self) -> &[CanonicalRowKey] {
        &self.rewrite.effect().inserted_keys
    }

    #[must_use]
    pub fn advanced_base_witness(
        &self,
        target_revision: kernel_types::RevisionId,
    ) -> RelationBaseWitness {
        self.rewrite.effect().advanced_base_witness(target_revision)
    }

    pub fn apply_structural(
        &self,
        old: &RelationValue,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationValue, RelQueryError> {
        self.rewrite.apply_structural_with(old, registry)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelationStructuralEffect {
    delta: RelationDelta,
    base: RelationBaseWitness,
    next_occurrences: CanonicalClassPages,
    next_ordered_occurrences: OrderedOccurrencePages,
    next_entity_postings: GroupedEntityPostings,
    next_occurrence_slot: usize,
    removed_keys: Vec<CanonicalRowKey>,
    inserted_keys: Vec<CanonicalRowKey>,
    removed_handles: Vec<kernel_types::StableRowHandle>,
    inserted_handles: Vec<kernel_types::StableRowHandle>,
}

impl RelationStructuralEffect {
    fn prepare_detached(
        relation: kernel_types::SemanticId,
        old: &RelationValue,
        delta: &RelationDelta,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        let expected_set = matches!(
            delta.result_type.semantics,
            kernel_schema::RelationSemantics::Set { .. }
        );
        if expected_set != matches!(old, RelationValue::Set { .. }) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let base = RelationBaseWitness::build(
            kernel_types::RevisionId::new(0),
            relation,
            old.rows(),
            delta.result_type.clone(),
            context,
            registry,
        )?;
        Self::prepare_on_base(&base, delta, registry)
    }

    fn prepare_on_base(
        base: &RelationBaseWitness,
        delta: &RelationDelta,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        let transition = base.apply_delta_supports(delta, registry)?;
        let next_entity_postings = base.advance_entity_postings(
            delta,
            &transition.removed_handles,
            &transition.inserted_handles,
        )?;
        Ok(Self {
            delta: delta.clone(),
            base: base.clone(),
            next_occurrences: transition.occurrences,
            next_ordered_occurrences: transition.ordered_occurrences,
            next_entity_postings,
            next_occurrence_slot: transition.next_occurrence_slot,
            removed_keys: transition.removed_keys,
            inserted_keys: transition.inserted_keys,
            removed_handles: transition.removed_handles,
            inserted_handles: transition.inserted_handles,
        })
    }

    #[must_use]
    pub fn delta(&self) -> &RelationDelta {
        &self.delta
    }

    #[must_use]
    pub fn certifies_base_witness(&self, base: &RelationBaseWitness) -> bool {
        self.base.certifies_same_base(base)
    }

    #[must_use]
    fn advanced_base_witness(
        &self,
        target_revision: kernel_types::RevisionId,
    ) -> RelationBaseWitness {
        RelationBaseWitness {
            revision: target_revision,
            relation: self.base.relation,
            result_type: self.base.result_type.clone(),
            semantic_context: self.base.semantic_context.clone(),
            content: Arc::new(RelationBaseContent {
                canonicalizers: self.base.canonicalizers.clone(),
                occurrences: self.next_occurrences.clone(),
                ordered_occurrences: self.next_ordered_occurrences.clone(),
                entity_postings: self.next_entity_postings.clone(),
                next_occurrence_slot: self.next_occurrence_slot,
            }),
            authority: Arc::new(()),
        }
    }

    fn rewrite_footprint(&self, relation: kernel_types::SemanticId) -> RewriteFootprint {
        let mut footprint = RewriteFootprint::default();
        for key in &self.removed_keys {
            record_relation_class_action(
                &mut footprint,
                relation,
                key,
                relation_class_action(&self.base.result_type.semantics, false),
            );
        }
        for key in &self.inserted_keys {
            record_relation_class_action(
                &mut footprint,
                relation,
                key,
                relation_class_action(&self.base.result_type.semantics, true),
            );
        }
        footprint
    }
}

impl StructuralRewriteEffect<RelationValue, kernel_semantics::SemanticRegistry>
    for RelationStructuralEffect
{
    type Error = RelQueryError;

    fn apply_structural_with(
        &self,
        old: &RelationValue,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationValue, Self::Error> {
        apply_prepared_relation_effect(old, self, registry)
    }
}

/// Cross-crate row-identity evidence for a relation delta.
///
/// This value is deliberately **not** a semantic certificate or publication
/// capability: callers may construct it, and every maintained leaf validates
/// the supplied handles against its current storage-handle snapshot before it
/// can produce a detached candidate. Authoritative publication remains owned
/// by `kernel-plan::RuntimeRevisionCell`.
///
/// The row payload is carried for operator semantics, while handles let `Scan`
/// update its local snapshot without repeating semantic membership search over
/// the whole base relation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageResolvedRelationDelta {
    relation: kernel_types::SemanticId,
    delta: RelationDelta,
    removed_handles: Vec<kernel_types::StableRowHandle>,
    inserted_handles: Vec<kernel_types::StableRowHandle>,
    semantic_context: kernel_semantics::SchemaBinding,
    removed_keys: Vec<CanonicalRowKey>,
    inserted_keys: Vec<CanonicalRowKey>,
}

impl StorageResolvedRelationDelta {
    /// Project one exact source-issued finite edit into a maintained signed delta.
    /// Updates retain their occurrence ID; fresh IDs come only from the issuer.
    pub fn from_source_mixed_advance653(
        relation: kernel_types::SemanticId,
        source: &RelationBaseWitness,
        target_revision: kernel_types::RevisionId,
        issued: &RelationBaseMixedAdvance652,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        schema_binding: Option<&kernel_semantics::SchemaBinding>,
    ) -> Result<Self, RelQueryError> {
        if source.relation() != relation
            || source.semantic_context() != context
            || !issued.certifies_transition(
                source,
                target_revision,
                issued.removed(),
                issued.updated(),
                issued.created(),
            )
            || issued.created_handles().len() != issued.created().len()
        {
            return Err(RelQueryError::StructuralRewriteBaseMismatch);
        }
        let mut removed_rows = Vec::new();
        let mut removed_handles = Vec::new();
        let mut inserted_rows = Vec::new();
        let mut inserted_handles = Vec::new();
        for (handle, row) in issued.removed() {
            removed_handles.push(*handle);
            removed_rows.push(row.clone());
        }
        for (handle, old, new) in issued.updated() {
            removed_handles.push(*handle);
            removed_rows.push(old.clone());
            inserted_handles.push(*handle);
            inserted_rows.push(new.clone());
        }
        for (&handle, row) in issued.created_handles().iter().zip(issued.created()) {
            inserted_handles.push(handle);
            inserted_rows.push(row.clone());
        }
        Self::from_parts_with_schema_binding(
            relation,
            RelationDelta {
                removed: removed_rows,
                inserted: inserted_rows,
                result_type: source.result_type().clone(),
            },
            removed_handles,
            inserted_handles,
            context,
            registry,
            schema_binding,
        )
    }

    /// Turn the same source-issued B1 Update witness into a signed maintained
    /// delta without rebirthing the occurrence or selecting equal Bag rows.
    /// Publication still requires the physical authority and WAL admission.
    pub fn from_source_update_advance648(
        relation: kernel_types::SemanticId,
        source: &RelationBaseWitness,
        target_revision: kernel_types::RevisionId,
        issued: &RelationBaseUpdateAdvance644,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        schema_binding: Option<&kernel_semantics::SchemaBinding>,
    ) -> Result<Self, RelQueryError> {
        if source.relation() != relation
            || source.semantic_context() != context
            || issued.updates().is_empty()
            || !issued.certifies_transition(source, target_revision, issued.updates())
        {
            return Err(RelQueryError::StructuralRewriteBaseMismatch);
        }
        let delta = RelationDelta {
            removed: issued
                .updates()
                .iter()
                .map(|(_, old, _)| old.clone())
                .collect(),
            inserted: issued
                .updates()
                .iter()
                .map(|(_, _, new)| new.clone())
                .collect(),
            result_type: source.result_type().clone(),
        };
        let handles = issued
            .updates()
            .iter()
            .map(|(handle, _, _)| *handle)
            .collect::<Vec<_>>();
        Self::from_parts_with_schema_binding(
            relation,
            delta,
            handles.clone(),
            handles,
            context,
            registry,
            schema_binding,
        )
    }

    pub fn from_parts(
        relation: kernel_types::SemanticId,
        delta: RelationDelta,
        removed_handles: Vec<kernel_types::StableRowHandle>,
        inserted_handles: Vec<kernel_types::StableRowHandle>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        Self::from_parts_with_schema_binding(
            relation,
            delta,
            removed_handles,
            inserted_handles,
            context,
            registry,
            None,
        )
    }

    pub fn from_parts_with_schema_binding(
        relation: kernel_types::SemanticId,
        delta: RelationDelta,
        removed_handles: Vec<kernel_types::StableRowHandle>,
        inserted_handles: Vec<kernel_types::StableRowHandle>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        source_binding: Option<&kernel_semantics::SchemaBinding>,
    ) -> Result<Self, RelQueryError> {
        if source_binding.is_some_and(|source| {
            !std::ptr::eq(source.context(), context) && source.context() != context
        }) {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        let binding = kernel_semantics::SchemaBinding::certify_source_or_new(
            source_binding,
            context,
            registry,
        )?;
        if removed_handles.len() != delta.removed.len()
            || inserted_handles.len() != delta.inserted.len()
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let equivalences = relation_column_equivalences(&delta.result_type);
        let removed_keys = delta
            .removed
            .iter()
            .map(|row| canonical_row_key(row, equivalences, context, registry))
            .collect::<Result<Vec<_>, _>>()?;
        let inserted_keys = delta
            .inserted
            .iter()
            .map(|row| canonical_row_key(row, equivalences, context, registry))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            relation,
            delta,
            removed_handles,
            inserted_handles,
            semantic_context: binding,
            removed_keys,
            inserted_keys,
        })
    }

    #[must_use]
    pub fn relation(&self) -> kernel_types::SemanticId {
        self.relation
    }

    #[must_use]
    pub fn delta(&self) -> &RelationDelta {
        &self.delta
    }

    #[must_use]
    pub fn removed_handles(&self) -> &[kernel_types::StableRowHandle] {
        &self.removed_handles
    }

    #[must_use]
    pub fn inserted_handles(&self) -> &[kernel_types::StableRowHandle] {
        &self.inserted_handles
    }

    pub(super) fn inserted_keys(&self) -> &[CanonicalRowKey] {
        &self.inserted_keys
    }

    #[must_use]
    pub fn semantic_context(&self) -> &kernel_schema::SemanticContext {
        self.semantic_context.context()
    }

    #[must_use]
    pub fn schema_binding(&self) -> &kernel_semantics::SchemaBinding {
        &self.semantic_context
    }
}

pub(super) fn validate_exact_delta_view_rows<D: ExactDeltaView<Row>>(
    delta: &D,
    ty: &RelType,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<(), RelQueryError> {
    let mut error = None;
    delta.visit_exact(|weight, row| {
        if weight.is_zero() || error.is_some() {
            return;
        }
        if let Err(next) = MaterializedSetSupportState::validate_rows(
            std::slice::from_ref(row),
            ty,
            context,
            registry,
        ) {
            error = Some(next);
        }
    });
    error.map_or(Ok(()), Err)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct RelationMutationPlan {
    remove_indices: Vec<usize>,
    inserted: Vec<Row>,
    canonical_keys: CanonicalRelationMutationKeys,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CanonicalRelationMutationKeys {
    removed: Vec<CanonicalRowKey>,
    inserted: Vec<CanonicalRowKey>,
}

#[derive(Debug)]
#[allow(
    clippy::large_enum_variant,
    reason = "Preserve inline state ownership without adding allocations."
)]
pub(super) enum MaintainedScanCommitPatch {
    Semantic(RelationMutationPlan),
    StorageResolved(StorageResolvedScanPatch),
}

#[derive(Debug)]
pub(super) struct StorageResolvedScanPatch {
    pub(super) removed_handles: Vec<kernel_types::StableRowHandle>,
    pub(super) inserted: Vec<(kernel_types::StableRowHandle, CanonicalRowKey, Row)>,
    pub(super) updated: Vec<(kernel_types::StableRowHandle, CanonicalRowKey, Row)>,
    pub(super) next_base_witness: Option<RelationBaseWitness>,
}

pub(super) fn plan_relation_mutation(
    value: &PersistentVec<Row>,
    delta: &RelationDelta,
    ty: &RelType,
    canonical_lookup: &super::CanonicalRowPositionIndex,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<RelationMutationPlan, RelQueryError> {
    let equivalences = relation_column_equivalences(ty);
    let mut removed_per_key = BTreeMap::<CanonicalRowKey, usize>::new();
    let mut remove_indices = Vec::with_capacity(delta.removed.len());
    let mut removed_keys = Vec::with_capacity(delta.removed.len());
    for removed in &delta.removed {
        let key = canonical_row_key(removed, equivalences, context, registry)?;
        let used = removed_per_key.entry(key.clone()).or_default();
        let bucket = canonical_lookup
            .positions(&key)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let index = bucket
            .len()
            .checked_sub(*used + 1)
            .and_then(|position| bucket.get(position).copied())
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        *used += 1;
        remove_indices.push(index);
        removed_keys.push(key);
    }

    let is_set = matches!(ty.semantics, kernel_schema::RelationSemantics::Set { .. });
    let mut inserted_keys = Vec::with_capacity(delta.inserted.len());
    let mut inserted_set = std::collections::BTreeSet::new();
    for inserted in &delta.inserted {
        let key = canonical_row_key(inserted, equivalences, context, registry)?;
        if is_set {
            let existing = canonical_lookup
                .positions(&key)
                .map_or(0, PersistentVec::len);
            let removing = removed_per_key.get(&key).copied().unwrap_or(0);
            if existing > removing || !inserted_set.insert(key.clone()) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
        }
        inserted_keys.push(key);
    }
    let _ = value;
    Ok(RelationMutationPlan {
        remove_indices,
        inserted: delta.inserted.clone(),
        canonical_keys: CanonicalRelationMutationKeys {
            removed: removed_keys,
            inserted: inserted_keys,
        },
    })
}

pub(super) fn commit_relation_mutation(
    value: &mut PersistentVec<Row>,
    canonical_lookup: &mut super::CanonicalRowPositionIndex,
    plan: RelationMutationPlan,
) {
    let keys = plan.canonical_keys;
    let mut removals = plan
        .remove_indices
        .into_iter()
        .zip(keys.removed)
        .collect::<Vec<_>>();
    removals.sort_unstable_by_key(|entry| std::cmp::Reverse(entry.0));
    for (index, _) in removals {
        canonical_lookup.remove_position(index);
        value.swap_remove(index);
    }
    for (row, key) in plan.inserted.into_iter().zip(keys.inserted) {
        value.push(row);
        canonical_lookup.push_key(key);
    }
}

fn relation_class_action(
    semantics: &kernel_schema::RelationSemantics,
    present: bool,
) -> RewriteActionLaw {
    match semantics {
        kernel_schema::RelationSemantics::Set { .. } => {
            if present {
                RewriteActionLaw::EnsurePresent
            } else {
                RewriteActionLaw::EnsureAbsent
            }
        }
        // Bag classes carry exact multiplicity, not boolean presence. Until the rewrite law
        // records the signed multiplicity delta/algebra, overlapping bag-class writes require
        // generic coordination rather than being weakened into set semantics.
        kernel_schema::RelationSemantics::Bag { .. } => RewriteActionLaw::Opaque,
    }
}

fn record_relation_class_action(
    footprint: &mut RewriteFootprint,
    relation: kernel_types::SemanticId,
    key: &CanonicalRowKey,
    action: RewriteActionLaw,
) {
    use std::collections::btree_map::Entry;

    let coordinate = SemanticWriteCoordinate::RelationClass {
        relation,
        canonical_key: kernel_semantics::encode_canonical_eq_key_tuple(key).into_boxed_slice(),
    };
    match footprint.writes.entry(coordinate) {
        Entry::Vacant(entry) => {
            entry.insert(action);
        }
        Entry::Occupied(mut entry) if entry.get() != &action => {
            entry.insert(RewriteActionLaw::Opaque);
        }
        Entry::Occupied(_) => {}
    }
}

impl RelationDelta {
    #[must_use]
    pub fn as_delta_view(&self) -> RelationDeltaView<'_> {
        RelationDeltaView {
            removed: &self.removed,
            inserted: &self.inserted,
        }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.inserted.is_empty() && self.removed.is_empty()
    }

    /// Canonical dynamic footprint of this concrete relation effect.
    ///
    /// Coordinates use the pinned Γ canonical tuple encoding directly rather
    /// than a host hash, so coordination authority is not weakened by hash
    /// collision or Rust equality.
    pub fn rewrite_footprint(
        &self,
        relation: kernel_types::SemanticId,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RewriteFootprint, RelQueryError> {
        Self::rewrite_footprint_borrowed(
            relation,
            &self.removed,
            &self.inserted,
            &self.result_type,
            context,
            registry,
        )
    }

    pub fn rewrite_footprint_borrowed(
        relation: kernel_types::SemanticId,
        removed: &[Row],
        inserted: &[Row],
        result_type: &RelType,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RewriteFootprint, RelQueryError> {
        let mut footprint = RewriteFootprint::default();
        Self::for_each_rewrite_class_action_borrowed(
            removed,
            inserted,
            result_type,
            context,
            registry,
            |canonical_key, action| {
                use std::collections::btree_map::Entry;
                let coordinate = SemanticWriteCoordinate::RelationClass {
                    relation,
                    canonical_key,
                };
                match footprint.writes.entry(coordinate) {
                    Entry::Vacant(entry) => {
                        entry.insert(action);
                    }
                    Entry::Occupied(mut entry) if entry.get() != &action => {
                        entry.insert(RewriteActionLaw::Opaque);
                    }
                    Entry::Occupied(_) => {}
                }
            },
        )?;
        Ok(footprint)
    }

    /// Emits exact Γ-class actions directly from borrowed rows. The caller owns
    /// coordinate collision folding and any derived history representation.
    /// There is one canonicalization law, regardless of the consumer.
    pub fn for_each_rewrite_class_action_borrowed(
        removed: &[Row],
        inserted: &[Row],
        result_type: &RelType,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        mut visit: impl FnMut(Box<[u8]>, RewriteActionLaw),
    ) -> Result<(), RelQueryError> {
        Self::for_each_rewrite_class_action_bytes1064(
            removed,
            inserted,
            result_type,
            context,
            registry,
            |bytes, action| visit(Box::from(bytes), action),
        )
    }

    /// Borrow the exact canonical encoding until the next scratch use.
    pub fn for_each_rewrite_class_action_bytes1064(
        removed: &[Row],
        inserted: &[Row],
        result_type: &RelType,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        mut visit: impl FnMut(&[u8], RewriteActionLaw),
    ) -> Result<(), RelQueryError> {
        let equivalences = relation_column_equivalences(result_type);
        let mut keys = CanonicalKeyScratch::new(equivalences.len());
        let mut encoded = Vec::new_in(cfmd_allocator::CodecAllocation);
        for (rows, present) in [(removed, false), (inserted, true)] {
            let action = relation_class_action(&result_type.semantics, present);
            for row in rows {
                if row.len() != equivalences.len() {
                    return Err(RelQueryError::EquivalenceArityMismatch);
                }
                keys.fill(row.iter().zip(equivalences).map(|(value, equivalence)| {
                    registry
                        .canonical_equivalence_key(context, *equivalence, value)
                        .map_err(Into::into)
                }))?;
                kernel_semantics::encode_canonical_eq_key_tuple_into1060(
                    keys.as_slice(),
                    &mut encoded,
                );
                visit(encoded.as_slice(), action.clone());
            }
        }
        Ok(())
    }

    pub fn apply_to_value(
        &self,
        old: RelationValue,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationValue, RelQueryError> {
        apply_relation_delta_to_value(old, self, context, registry)
    }

    /// Residualizes this exact relation effect against a newer relation value.
    ///
    /// Set deltas denote presence intents (`EnsurePresent` / `EnsureAbsent`) in
    /// the rewrite-law layer.  When a stale transition has already been
    /// certified coordination-free, an intervening equal presence intent may
    /// therefore have satisfied part of the original effect.  This method
    /// removes exactly those already-satisfied set actions using the pinned Γ
    /// canonical classes.  Bag deltas retain their exact multiplicity delta;
    /// overlapping bag writes are not classified as coordination-free by the
    /// rewrite-law engine.
    pub fn residualize_against(
        &self,
        current: &RelationValue,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        if !matches!(
            self.result_type.semantics,
            kernel_schema::RelationSemantics::Set { .. }
        ) {
            return Ok(self.clone());
        }

        let equivalences = relation_column_equivalences(&self.result_type);
        let mut current_by_key = BTreeMap::<CanonicalRowKey, Row>::new();
        for row in current.rows() {
            let key = canonical_row_key(row, equivalences, context, registry)?;
            if current_by_key.insert(key, row.clone()).is_some() {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
        }

        let removed_keys = self
            .removed
            .iter()
            .map(|row| canonical_row_key(row, equivalences, context, registry))
            .collect::<Result<BTreeSet<_>, _>>()?;
        let inserted_keys = self
            .inserted
            .iter()
            .map(|row| canonical_row_key(row, equivalences, context, registry))
            .collect::<Result<BTreeSet<_>, _>>()?;
        if !removed_keys.is_disjoint(&inserted_keys) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }

        let mut removed = Vec::new();
        for row in &self.removed {
            let key = canonical_row_key(row, equivalences, context, registry)?;
            if let Some(existing) = current_by_key.remove(&key) {
                removed.push(existing);
            }
        }

        let mut inserted = Vec::new();
        for row in &self.inserted {
            let key = canonical_row_key(row, equivalences, context, registry)?;
            if let std::collections::btree_map::Entry::Vacant(entry) = current_by_key.entry(key) {
                entry.insert(row.clone());
                inserted.push(row.clone());
            }
        }

        Ok(Self {
            inserted,
            removed,
            result_type: self.result_type.clone(),
        })
    }

    pub fn between_values(
        old: &RelationValue,
        next: &RelationValue,
        result_type: RelType,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        relation_delta_between_values(old, next, result_type, context, registry)
    }

    /// Exact Γ-quotient delta directly over revision-owned row iterators.
    /// Canonical keys and occurrence counts are computed once for both directions;
    /// only surplus occurrences are materialized into the result.
    pub fn between_rows<'a>(
        old: impl Iterator<Item = &'a Row> + Clone,
        next: impl Iterator<Item = &'a Row> + Clone,
        result_type: RelType,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        let (inserted, removed) = bidirectional_unmatched_semantic_rows(
            old,
            next,
            relation_column_equivalences(&result_type),
            context,
            registry,
        )?;
        Ok(Self {
            inserted,
            removed,
            result_type,
        })
    }

    /// Compiles this Γ-validated relation delta into one intent-bearing
    /// prepared Rewrite. The exact endpoint is derived through the same pinned
    /// semantic relation-delta application used by maintained queries; callers
    /// cannot substitute a different endpoint while retaining the delta intent.
    pub fn prepare_rewrite<I>(
        &self,
        relation: kernel_types::SemanticId,
        old: &RelationValue,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        spec: &RewriteSpec,
        explicit_inputs: Vec<I>,
    ) -> Result<PreparedRewrite<RelationValue, I>, RelQueryError> {
        let structural =
            RelationStructuralEffect::prepare_detached(relation, old, self, context, registry)?;
        let required = structural.rewrite_footprint(relation);
        if !spec.footprint.conservatively_covers(&required) {
            return Err(RelQueryError::RewriteFootprintMismatch);
        }
        let endpoint = structural.apply_structural_with(old, registry)?;
        Ok(spec.prepare(
            explicit_inputs,
            RewriteEffect::Fine(FineChange::new(FineChangeKind::Relation, endpoint)),
        ))
    }

    pub fn prepare_relation_rewrite<I>(
        &self,
        relation: kernel_types::SemanticId,
        old: &RelationValue,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        spec: &RewriteSpec,
        explicit_inputs: Vec<I>,
    ) -> Result<PreparedRelationRewrite<I>, RelQueryError> {
        let structural =
            RelationStructuralEffect::prepare_detached(relation, old, self, context, registry)?;
        let required = structural.rewrite_footprint(relation);
        if !spec.footprint.conservatively_covers(&required) {
            return Err(RelQueryError::RewriteFootprintMismatch);
        }
        Ok(PreparedRelationRewrite {
            rewrite: spec.prepare_structural_with_context(
                explicit_inputs,
                structural,
                FineChangeKind::Relation,
            ),
        })
    }

    pub fn prepare_relation_rewrite_on_base<I>(
        &self,
        base: &RelationBaseWitness,
        registry: &kernel_semantics::SemanticRegistry,
        spec: &RewriteSpec,
        explicit_inputs: Vec<I>,
    ) -> Result<PreparedRelationRewrite<I>, RelQueryError> {
        let structural = RelationStructuralEffect::prepare_on_base(base, self, registry)?;
        let required = structural.rewrite_footprint(base.relation());
        if !spec.footprint.conservatively_covers(&required) {
            return Err(RelQueryError::RewriteFootprintMismatch);
        }
        Ok(PreparedRelationRewrite {
            rewrite: spec.prepare_structural_with_context(
                explicit_inputs,
                structural,
                FineChangeKind::Relation,
            ),
        })
    }
}

type SupportLookup = PersistentOrdMap<CanonicalRowKey, usize>;

#[derive(Debug, Clone, PartialEq, Eq)]
struct SetSupportPatchEntry {
    key: CanonicalRowKey,
    representative: Row,
    after: kernel_exact::ExactNatural,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SetSupportPatch {
    entries: Vec<SetSupportPatchEntry>,
}

#[derive(Debug)]
struct SupportDeltaPlan {
    key: CanonicalRowKey,
    representative: Row,
    removals: kernel_exact::ExactNatural,
    insertions: kernel_exact::ExactNatural,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaterializedSetSupportState {
    result_type: RelType,
    semantic_context: kernel_semantics::SchemaBinding,
    supports: PersistentVec<(Row, kernel_exact::ExactNatural)>,
    support_lookup: SupportLookup,
}

impl MaterializedSetSupportState {
    pub fn build(
        rows: &[Row],
        result_type: RelType,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        Self::build_with_binding(rows, result_type, context, registry, None)
    }

    pub fn build_bound(
        rows: &[Row],
        result_type: RelType,
        source_binding: &kernel_semantics::SchemaBinding,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        Self::build_with_binding(
            rows,
            result_type,
            source_binding.context(),
            registry,
            Some(source_binding),
        )
    }

    fn build_with_binding(
        rows: &[Row],
        result_type: RelType,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        source_binding: Option<&kernel_semantics::SchemaBinding>,
    ) -> Result<Self, RelQueryError> {
        if !matches!(
            result_type.semantics,
            kernel_schema::RelationSemantics::Set { .. }
        ) {
            return Err(RelQueryError::TypeMismatch);
        }
        Self::validate_rows(rows, &result_type, context, registry)?;
        let (supports, support_lookup) = canonical_row_supports(
            rows,
            relation_column_equivalences(&result_type),
            context,
            registry,
        )?;
        Ok(Self {
            result_type,
            semantic_context: kernel_semantics::SchemaBinding::certify_source_or_new(
                source_binding,
                context,
                registry,
            )?,
            supports: supports.into(),
            support_lookup,
        })
    }

    #[must_use]
    pub fn result_type(&self) -> &RelType {
        &self.result_type
    }

    #[must_use]
    pub fn semantic_context(&self) -> &kernel_schema::SemanticContext {
        self.semantic_context.context()
    }

    #[must_use]
    pub fn schema_binding(&self) -> &kernel_semantics::SchemaBinding {
        &self.semantic_context
    }

    pub fn support_count(
        &self,
        row: &Row,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<i64, RelQueryError> {
        self.check_context(context)?;
        Self::validate_rows(
            std::slice::from_ref(row),
            &self.result_type,
            context,
            registry,
        )?;
        let key = canonical_row_key(
            row,
            relation_column_equivalences(&self.result_type),
            context,
            registry,
        )?;
        let count = self
            .support_lookup
            .get(&key)
            .map_or_else(kernel_exact::ExactNatural::zero, |index| {
                self.supports[*index].1.clone()
            });
        count
            .to_u64()
            .and_then(|value| i64::try_from(value).ok())
            .ok_or(RelQueryError::DerivedIdentityExhausted)
    }

    pub(super) fn output_value(&self) -> RelationValue {
        let rows = self
            .supports
            .iter()
            .filter(|(_, count)| !count.is_zero())
            .map(|(row, _)| row.clone())
            .collect();
        relation_value_from_rows(rows, &self.result_type)
    }

    pub fn apply_rows_delta(
        &mut self,
        inserted_rows: Vec<Row>,
        removed_rows: Vec<Row>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationDelta, RelQueryError> {
        let delta = RelationDelta {
            inserted: inserted_rows,
            removed: removed_rows,
            result_type: self.result_type.clone(),
        };
        let planned = self.plan_delta_view(&delta.as_delta_view(), context, registry)?;
        let effect = materialize_set_support_effect(&planned.effect, self.result_type.clone())?;
        self.commit_support_patch(planned.patch);
        Ok(effect)
    }

    pub(super) fn plan_delta_view<D: ExactDeltaView<Row>>(
        &self,
        delta: &D,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PlannedDeltaEffect<SetSupportPatch, ExactDelta<Row>>, RelQueryError> {
        self.check_context(context)?;
        let column_equivalences = relation_column_equivalences(&self.result_type);
        let mut changes = Vec::<SupportDeltaPlan>::new();
        let mut change_lookup = BTreeMap::<CanonicalRowKey, usize>::new();
        let mut visit_error = None;
        delta.visit_exact(|weight, row| {
            if weight.is_zero() || visit_error.is_some() {
                return;
            }
            if let Err(error) = Self::validate_rows(
                std::slice::from_ref(row),
                &self.result_type,
                context,
                registry,
            ) {
                visit_error = Some(error);
                return;
            }
            let key = match canonical_row_key(row, column_equivalences, context, registry) {
                Ok(key) => key,
                Err(error) => {
                    visit_error = Some(error);
                    return;
                }
            };
            let change_index = if let Some(index) = change_lookup.get(&key).copied() {
                index
            } else {
                let index = changes.len();
                change_lookup.insert(key.clone(), index);
                changes.push(SupportDeltaPlan {
                    key,
                    representative: row.clone(),
                    removals: kernel_exact::ExactNatural::zero(),
                    insertions: kernel_exact::ExactNatural::zero(),
                });
                index
            };
            if weight.is_negative() {
                changes[change_index]
                    .removals
                    .add_assign(weight.magnitude());
            } else {
                changes[change_index]
                    .insertions
                    .add_assign(weight.magnitude());
            }
        });
        if let Some(error) = visit_error {
            return Err(error);
        }

        let mut patch_entries = Vec::with_capacity(changes.len());
        let mut effect = ExactDelta::<Row>::default();
        for change in changes {
            let before = self
                .support_lookup
                .get(&change.key)
                .map_or_else(kernel_exact::ExactNatural::zero, |index| {
                    self.supports[*index].1.clone()
                });
            let mut after = before.clone();
            if !after.checked_sub_assign(&change.removals) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            after.add_assign(&change.insertions);
            if !crate::support_transition_law709::SupportLaw709::Distinct.is_visible(&before)
                && crate::support_transition_law709::SupportLaw709::Distinct.is_visible(&after)
            {
                effect.push_exact(
                    kernel_exact::ExactInteger::from_i64(1),
                    change.representative.clone(),
                );
            } else if crate::support_transition_law709::SupportLaw709::Distinct.is_visible(&before)
                && !crate::support_transition_law709::SupportLaw709::Distinct.is_visible(&after)
            {
                effect.push_exact(
                    kernel_exact::ExactInteger::from_i64(-1),
                    change.representative.clone(),
                );
            }
            patch_entries.push(SetSupportPatchEntry {
                key: change.key,
                representative: change.representative,
                after,
            });
        }
        Ok(PlannedDeltaEffect {
            patch: SetSupportPatch {
                entries: patch_entries,
            },
            effect,
        })
    }

    pub(super) fn commit_support_patch(&mut self, patch: SetSupportPatch) {
        for entry in patch.entries {
            if let Some(index) = self.support_lookup.get(&entry.key).copied() {
                self.supports[index].1 = entry.after;
            } else if !entry.after.is_zero() {
                let index = self.supports.len();
                self.supports
                    .push((entry.representative.clone(), entry.after));
                self.support_lookup.insert(entry.key, index);
            }
        }
    }

    pub(super) fn validate_rows(
        rows: &[Row],
        result_type: &RelType,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), RelQueryError> {
        let equivalences = relation_column_equivalences(result_type);
        if equivalences.len() != result_type.columns.len() {
            return Err(RelQueryError::TypeMismatch);
        }
        for (column_type, equivalence) in result_type.columns.iter().zip(equivalences) {
            validate_query_equivalence(*equivalence, column_type, context, registry)?;
        }
        Self::validate_row_shapes(rows, result_type)
    }

    pub(super) fn validate_row_shapes(
        rows: &[Row],
        result_type: &RelType,
    ) -> Result<(), RelQueryError> {
        for row in rows {
            if row.len() != result_type.columns.len()
                || !row
                    .iter()
                    .zip(&result_type.columns)
                    .all(|(value, ty)| value_shape_matches_type(value, ty))
            {
                return Err(RelQueryError::TypeMismatch);
            }
        }
        Ok(())
    }

    #[cfg(test)]
    pub(super) fn test_shares_storage_with(&self, other: &Self) -> (bool, bool) {
        (
            self.supports.shares_storage_with(&other.supports),
            self.support_lookup.shares_root_with(&other.support_lookup),
        )
    }

    #[cfg(test)]
    pub(super) fn test_support_count_exact_at(
        &self,
        index: usize,
    ) -> Option<&kernel_exact::ExactNatural> {
        self.supports.get(index).map(|(_, count)| count)
    }

    #[cfg(test)]
    pub(super) fn test_support_class_count(&self) -> usize {
        self.support_lookup.len()
    }

    fn check_context(&self, context: &kernel_schema::SemanticContext) -> Result<(), RelQueryError> {
        if context == self.semantic_context.context() {
            Ok(())
        } else {
            Err(RelQueryError::SemanticRevisionMismatch)
        }
    }
}

fn materialize_set_support_effect<D: ExactDeltaView<Row>>(
    effect: &D,
    result_type: RelType,
) -> Result<RelationDelta, RelQueryError> {
    let mut inserted = Vec::new();
    let mut removed = Vec::new();
    let mut error = None;
    effect.visit_exact(|weight, row| {
        if error.is_some() || weight.is_zero() {
            return;
        }
        if weight.magnitude() != &kernel_exact::ExactNatural::one() {
            error = Some(RelQueryError::InconsistentIncrementalDelta);
            return;
        }
        if weight.is_negative() {
            removed.push(row.clone());
        } else {
            inserted.push(row.clone());
        }
    });
    if let Some(error) = error {
        return Err(error);
    }
    Ok(RelationDelta {
        inserted,
        removed,
        result_type,
    })
}

fn canonical_row_supports(
    rows: &[Row],
    column_equivalences: &[kernel_types::SemanticId],
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<(Vec<(Row, kernel_exact::ExactNatural)>, SupportLookup), RelQueryError> {
    let mut supports: Vec<(Row, kernel_exact::ExactNatural)> = Vec::new();
    let mut lookup = SupportLookup::default();
    for row in rows {
        let key = canonical_row_key(row, column_equivalences, context, registry)?;
        if let Some(index) = lookup.get(&key).copied() {
            supports[index].1.add_u128(1);
        } else {
            let index = supports.len();
            supports.push((row.clone(), kernel_exact::ExactNatural::one()));
            lookup.insert(key, index);
        }
    }
    Ok((supports, lookup))
}

pub(super) fn apply_relation_delta_to_value(
    old: RelationValue,
    delta: &RelationDelta,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<RelationValue, RelQueryError> {
    let column_equivalences = relation_column_equivalences(&delta.result_type);
    let expected_set = matches!(
        delta.result_type.semantics,
        kernel_schema::RelationSemantics::Set { .. }
    );
    if expected_set != matches!(old, RelationValue::Set { .. }) {
        return Err(RelQueryError::InconsistentIncrementalDelta);
    }
    if delta.removed.is_empty() && (delta.inserted.is_empty() || !expected_set) {
        let mut rows = old.into_rows();
        rows.extend(delta.inserted.iter().cloned());
        return Ok(match &delta.result_type.semantics {
            kernel_schema::RelationSemantics::Bag { .. } => RelationValue::Bag(rows),
            kernel_schema::RelationSemantics::Set {
                column_equivalences,
            } => RelationValue::Set {
                rows,
                column_equivalences: column_equivalences.clone(),
            },
        });
    }
    let rows = old.into_rows();
    let mut support_counts = BTreeMap::<CanonicalRowKey, usize>::new();
    let mut row_keys = Vec::with_capacity(rows.len());
    for row in &rows {
        let key = canonical_row_key(row, column_equivalences, context, registry)?;
        *support_counts.entry(key.clone()).or_default() += 1;
        row_keys.push(key);
    }
    let mut removals = BTreeMap::<CanonicalRowKey, usize>::new();
    for removed in &delta.removed {
        let key = canonical_row_key(removed, column_equivalences, context, registry)?;
        let Some(count) = support_counts.get_mut(&key) else {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        };
        if *count == 0 {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        *count -= 1;
        *removals.entry(key).or_default() += 1;
    }
    for inserted in &delta.inserted {
        let key = canonical_row_key(inserted, column_equivalences, context, registry)?;
        if expected_set && support_counts.get(&key).copied().unwrap_or_default() != 0 {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        *support_counts.entry(key).or_default() += 1;
    }

    let mut next_rows = Vec::with_capacity(rows.len() + delta.inserted.len());
    for (row, key) in rows.into_iter().zip(row_keys) {
        let remove = removals.get_mut(&key).is_some_and(|count| {
            if *count == 0 {
                false
            } else {
                *count -= 1;
                true
            }
        });
        if !remove {
            next_rows.push(row);
        }
    }
    next_rows.extend(delta.inserted.iter().cloned());
    Ok(match &delta.result_type.semantics {
        kernel_schema::RelationSemantics::Bag { .. } => RelationValue::Bag(next_rows),
        kernel_schema::RelationSemantics::Set {
            column_equivalences,
        } => RelationValue::Set {
            rows: next_rows,
            column_equivalences: column_equivalences.clone(),
        },
    })
}

fn apply_prepared_relation_effect(
    old: &RelationValue,
    effect: &RelationStructuralEffect,
    _registry: &kernel_semantics::SemanticRegistry,
) -> Result<RelationValue, RelQueryError> {
    let expected_set = matches!(
        effect.delta.result_type.semantics,
        kernel_schema::RelationSemantics::Set { .. }
    );
    if expected_set != matches!(old, RelationValue::Set { .. }) {
        return Err(RelQueryError::StructuralRewriteBaseMismatch);
    }

    let mut support_counts = BTreeMap::<CanonicalRowKey, usize>::new();
    let mut row_keys = Vec::with_capacity(old.rows().len());
    for row in old.rows() {
        let key = effect.base.canonical_key(row)?;
        *support_counts.entry(key.clone()).or_default() += 1;
        row_keys.push(key);
    }
    if support_counts.len() != effect.base.occurrences.len()
        || !support_counts.iter().all(|(key, count)| {
            effect.base.occurrences.get(key).map(OccurrenceBucket::len) == Some(*count)
        })
    {
        return Err(RelQueryError::StructuralRewriteBaseMismatch);
    }

    let mut removals = BTreeMap::<CanonicalRowKey, usize>::new();
    for key in &effect.removed_keys {
        *removals.entry(key.clone()).or_default() += 1;
    }
    let mut next_rows = Vec::with_capacity(
        old.rows().len().saturating_sub(effect.delta.removed.len()) + effect.delta.inserted.len(),
    );
    for (row, key) in old.rows().iter().cloned().zip(row_keys) {
        let remove = removals.get_mut(&key).is_some_and(|count| {
            if *count == 0 {
                false
            } else {
                *count -= 1;
                true
            }
        });
        if !remove {
            next_rows.push(row);
        }
    }
    next_rows.extend(effect.delta.inserted.iter().cloned());
    Ok(match &effect.delta.result_type.semantics {
        kernel_schema::RelationSemantics::Bag { .. } => RelationValue::Bag(next_rows),
        kernel_schema::RelationSemantics::Set {
            column_equivalences,
        } => RelationValue::Set {
            rows: next_rows,
            column_equivalences: column_equivalences.clone(),
        },
    })
}

fn relation_delta_between_values(
    old: &RelationValue,
    next: &RelationValue,
    result_type: RelType,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<RelationDelta, RelQueryError> {
    RelationDelta::between_rows(
        old.rows().iter(),
        next.rows().iter(),
        result_type,
        context,
        registry,
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum MaterializedRelDeltaOperator {
    ProjectSet { input: RelExpr, columns: Vec<usize> },
    Distinct { input: RelExpr },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaterializedRelDeltaState {
    query: RelExpr,
    semantic_context: kernel_schema::SemanticContext,
    operator: MaterializedRelDeltaOperator,
    supports: MaterializedSetSupportState,
}

impl MaterializedRelDeltaState {
    pub fn build(
        query: &RelExpr,
        old: &kernel_model::FiniteModel,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Option<Self>, RelQueryError> {
        query.prepare(context, registry)?;
        match query {
            RelExpr::Project { input, columns } => {
                let input_type = input.typecheck(context, registry)?;
                if !matches!(
                    input_type.semantics,
                    kernel_schema::RelationSemantics::Set { .. }
                ) {
                    return Ok(None);
                }
                let result_type = query.typecheck(context, registry)?;
                let old_rows =
                    project_rows(input.evaluate(old, context, registry)?.into_rows(), columns)?;
                let supports =
                    MaterializedSetSupportState::build(&old_rows, result_type, context, registry)?;
                Ok(Some(Self {
                    query: query.clone(),
                    semantic_context: context.clone(),
                    operator: MaterializedRelDeltaOperator::ProjectSet {
                        input: input.as_ref().clone(),
                        columns: columns.clone(),
                    },
                    supports,
                }))
            }
            RelExpr::Distinct { input, .. } => {
                let result_type = query.typecheck(context, registry)?;
                let old_rows = input.evaluate(old, context, registry)?.into_rows();
                let supports =
                    MaterializedSetSupportState::build(&old_rows, result_type, context, registry)?;
                Ok(Some(Self {
                    query: query.clone(),
                    semantic_context: context.clone(),
                    operator: MaterializedRelDeltaOperator::Distinct {
                        input: input.as_ref().clone(),
                    },
                    supports,
                }))
            }
            _ => Ok(None),
        }
    }

    #[must_use]
    pub fn query(&self) -> &RelExpr {
        &self.query
    }

    #[must_use]
    pub fn support_state(&self) -> &MaterializedSetSupportState {
        &self.supports
    }

    pub fn apply_model_change(
        &mut self,
        old: &kernel_model::FiniteModel,
        change: &Change<kernel_model::FiniteModel>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationDelta, RelQueryError> {
        if context != &self.semantic_context {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        let (input, projected_columns) = match &self.operator {
            MaterializedRelDeltaOperator::ProjectSet { input, columns } => {
                (input, Some(columns.as_slice()))
            }
            MaterializedRelDeltaOperator::Distinct { input } => (input, None),
        };
        let input_delta = rel_delta_optimized(input, old, change, context, registry)?
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let (inserted, removed) = if let Some(columns) = projected_columns {
            (
                project_rows(input_delta.inserted, columns)?,
                project_rows(input_delta.removed, columns)?,
            )
        } else {
            (input_delta.inserted, input_delta.removed)
        };
        self.supports
            .apply_rows_delta(inserted, removed, context, registry)
    }
}

mod cont45_first_brick;
mod cont55_direct_edge;
pub use cont55_direct_edge::DeferredOccurrenceAuthority;

mod historical_gamma_support;

#[cfg(test)]
mod cont130_compact_occurrence_tests {
    use super::{OccurrenceBucket, OccurrenceHandles};
    use kernel_types::StableRowHandle;

    fn handle(slot: usize) -> StableRowHandle {
        StableRowHandle {
            slot,
            generation: 0,
        }
    }

    #[test]
    fn inline_class_promotes_demotes_and_preserves_fifo_and_retained_snapshots() {
        let mut bucket = OccurrenceBucket::from_vec(Vec::new());
        assert!(matches!(bucket.handles, OccurrenceHandles::Empty));
        bucket.push(handle(1));
        assert!(matches!(bucket.handles, OccurrenceHandles::One(_)));
        assert_eq!(bucket.handles.structural_node_count(), 0);
        let pinned_single = bucket.clone();
        for slot in 2..300 {
            bucket.push(handle(slot));
        }
        assert!(matches!(bucket.handles, OccurrenceHandles::Ordered(_)));
        let pinned_large = bucket.clone();
        for slot in 1..299 {
            assert_eq!(bucket.pop_front(), Some(handle(slot)));
        }
        assert_eq!(
            bucket.iter().copied().collect::<Vec<_>>(),
            vec![handle(299)]
        );
        assert!(matches!(bucket.handles, OccurrenceHandles::One(_)));
        assert_eq!(bucket.handles.structural_node_count(), 0);
        assert_eq!(
            pinned_single.iter().copied().collect::<Vec<_>>(),
            vec![handle(1)]
        );
        assert_eq!(pinned_large.len(), 299);
        assert_eq!(bucket.pop_front(), Some(handle(299)));
        assert!(bucket.is_empty());
        bucket.push(handle(300));
        assert_eq!(
            bucket.iter().copied().collect::<Vec<_>>(),
            vec![handle(300)]
        );
    }

    #[test]
    fn fifo_head_uses_direct_suffix_and_retained_owners_remain_exact() {
        let mut bucket = OccurrenceBucket::from_vec((0..4_096).map(handle).collect());
        let retained = bucket.clone();
        for slot in 0..2_000 {
            assert_eq!(bucket.pop_front(), Some(handle(slot)));
        }
        assert_eq!(bucket.iter().count(), 2_096);
        assert_eq!(bucket.iter().next(), Some(&handle(2_000)));
        assert_eq!((&bucket).into_iter().last(), Some(&handle(4_095)));
        assert_eq!(retained.iter().count(), 4_096);
        assert_eq!(retained.iter().next(), Some(&handle(0)));
    }

    #[test]
    fn compact_bucket_exact_remove_and_clone_independence() {
        let mut bucket = OccurrenceBucket::from_vec(vec![handle(1), handle(2), handle(3)]);
        let old = bucket.clone();
        assert!(bucket.remove_handle(handle(2)));
        assert!(!bucket.remove_handle(handle(2)));
        assert_eq!(
            bucket.iter().copied().collect::<Vec<_>>(),
            vec![handle(1), handle(3)]
        );
        assert_eq!(
            old.iter().copied().collect::<Vec<_>>(),
            vec![handle(1), handle(2), handle(3)]
        );
        assert!(bucket.remove_handle(handle(1)));
        assert!(matches!(bucket.handles, OccurrenceHandles::One(_)));
        assert_eq!(bucket.iter().copied().collect::<Vec<_>>(), vec![handle(3)]);
    }
}

#[cfg(test)]
#[test]
fn cont1690_admitted_typed_postings_match_independent_nested_source_oracle() {
    use kernel_types::{EntityId, SemanticId, StableRowHandle};
    let h = |slot| StableRowHandle {
        slot,
        generation: 0,
    };
    let item = |ty, id| Value::HistoricalEntityId {
        entity_type: SemanticId::new(ty),
        id: EntityId::new(id),
    };
    let seq = |items: Vec<Value>| vec![Value::Seq(items.into())];
    let row0 = seq(vec![item(1, 9), item(1, 9), item(2, 9)]);
    let row1 = seq(vec![item(1, 9), item(2, 9), item(1, 10)]);
    let row2 = seq(vec![item(2, 9), item(2, 9)]);
    let row3 = seq(vec![item(1, 9), item(1, 9), item(2, 11)]);
    let row4 = seq(vec![item(2, 9), item(2, 9), item(2, 11)]);
    let source = GroupedEntityPostings::from_rows([(&row0, h(0)), (&row1, h(1)), (&row2, h(2))]);
    let expected = GroupedEntityPostings::from_rows([(&row0, h(0)), (&row3, h(1)), (&row4, h(4))]);
    let issue = |work: &mut crate::OccurrenceWork1105| {
        source.advance_borrowed_postings_admitted1688(
            [row1.as_slice(), row2.as_slice()].into_iter(),
            &[h(1), h(2)],
            [row3.as_slice(), row4.as_slice()].into_iter(),
            &[h(1), h(4)],
            work,
        )
    };
    let pool = Arc::new(crate::CoveredPreviewBudget1252::new(65536));
    let mut work =
        crate::OccurrenceWork1105::new(1024).with_shared_preview_budget1252(Arc::clone(&pool));
    let result = issue(&mut work).unwrap();
    assert_eq!(result, expected);
    assert_eq!(
        result
            .typed(0, SemanticId::new(1), EntityId::new(9))
            .unwrap()
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        vec![h(0), h(1)]
    );
    assert_eq!(
        result
            .typed(0, SemanticId::new(2), EntityId::new(9))
            .unwrap()
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        vec![h(0), h(4)]
    );
    assert_eq!(
        source
            .typed(0, SemanticId::new(2), EntityId::new(9))
            .unwrap()
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        vec![h(0), h(1), h(2)]
    );
    let used = work.used();
    let mut short = crate::OccurrenceWork1105::new(used - 1);
    assert!(matches!(
        issue(&mut short),
        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    ));
    drop(work);
    assert!(pool.reserved() > 0);
    drop(result);
    assert_eq!(pool.reserved(), 0);
    println!(
        "CONT1690_TYPED_POSTING actual_nodes_and_events={used} independent_nested_source=true pin_and_exact_release=true one_short=true PASS"
    );
}

#[cfg(test)]
mod borrowed_certification_tests;

#[cfg(test)]
mod posting_build1078_tests {
    use super::*;
    #[test]
    fn bulk_postings_equal_incremental_exact_fifo() {
        for n in [0, 1, 64, 4096, 32768] {
            let mut events = Vec::new_in(MetadataAllocation);
            let mut rng = 7u64;
            for i in 0..n {
                rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
                let col = (rng >> 32) as usize % 4;
                let ty = kernel_types::SemanticId((rng % 7) as u128);
                let id = kernel_types::EntityId(((rng >> 8) % 8192) as u128);
                let h = OccurrenceHandle {
                    slot: n - i,
                    generation: (i % 3) as u64,
                };
                events.push((col, ty, id, h));
            }
            let a = std::time::Instant::now();
            let mut expected = GroupedEntityPostings::default();
            for &(c, t, id, h) in &events {
                let mut group = expected
                    .coordinates
                    .get(&(c, id))
                    .cloned()
                    .unwrap_or_default();
                let mut bucket = group
                    .types
                    .get(&t)
                    .cloned()
                    .unwrap_or_else(OccurrenceBucket::empty);
                bucket.push_positional1103(h);
                group.types.insert(t, bucket);
                expected.coordinates.insert((c, id), group);
            }
            let old = a.elapsed();
            let a = std::time::Instant::now();
            let mut bulk = PostingBuild1079::default();
            for &(c, t, id, h) in &events {
                bulk.push(c, t, id, h);
            }
            let actual = bulk.finish();
            let new = a.elapsed();
            assert_eq!(expected, actual);
            println!(
                "POSTINGS_RND,{n},{},{},ORACLE_PASS",
                old.as_nanos(),
                new.as_nanos()
            );
        }
    }
}

#[cfg(test)]
mod posting_audit1079_tests {
    use super::*;
    use kernel_types::{EntityId, SemanticId};
    fn h(slot: usize) -> OccurrenceHandle {
        OccurrenceHandle {
            slot,
            generation: 0,
        }
    }
    fn v(ty: u128, id: u128) -> Value {
        Value::HistoricalEntityId {
            entity_type: SemanticId::new(ty),
            id: EntityId::new(id),
        }
    }
    #[test]
    fn cont1363_cold_gamma_typed_backing_is_one_class_and_exact_independent() {
        use kernel_schema::{
            RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext,
            SemanticEnvironment, StructuralEquivalenceDef, TypeExpr,
        };
        use kernel_types::{RevisionId, SchemaRevisionId, SemanticEnvId};
        let (relation, text, option, int) = (
            SemanticId::new(1),
            SemanticId::new(2),
            SemanticId::new(3),
            SemanticId::new(4),
        );
        let mut reg = kernel_semantics::SemanticRegistry::default();
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
        environment.pin_module(
            text,
            reg.install_equivalence(kernel_semantics::EquivalenceModule::TextAsciiCaseInsensitive),
        );
        environment.pin_module(
            int,
            reg.install_equivalence(kernel_semantics::EquivalenceModule::I64Exact),
        );
        let mut schema = Schema::new(SchemaRevisionId::new(1));
        schema
            .define_structural_equivalence(option, StructuralEquivalenceDef::Option { inner: text })
            .unwrap();
        let columns = std::iter::once(TypeExpr::Option(Box::new(TypeExpr::Scalar(
            ScalarType::Text,
        ))))
        .chain(std::iter::repeat_n(TypeExpr::Scalar(ScalarType::I64), 4))
        .collect();
        schema
            .define_relation(RelationDef {
                id: relation,
                columns,
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![option, int, int, int, int],
                },
            })
            .unwrap();
        let ctx = SemanticContext {
            schema,
            environment,
        };
        let binding =
            kernel_semantics::SchemaBinding::certify_source_or_new(None, &ctx, &reg).unwrap();
        let result = RelExpr::Scan(relation).typecheck(&ctx, &reg).unwrap();
        let len = 300 * 1024;
        let row = |s: &str, x: i64| {
            vec![
                Value::Option(Some(kernel_model::PayloadBox::new(Value::Text(s.into())))),
                Value::I64(x),
                Value::I64(0),
                Value::I64(0),
                Value::I64(0),
            ]
        };
        let rows = (0..257)
            .rev()
            .map(|n| row("Z", n))
            .chain([
                row("Z", 256),
                row(&"A".repeat(len), 0),
                row(&"a".repeat(len), 0),
                row("B", 0),
                row("b", 0),
            ])
            .collect::<Vec<_>>();
        let warm = RelationBaseWitness::build_from_borrowed_rows_with_schema_binding(
            RevisionId::new(1),
            relation,
            rows.iter(),
            |n| Some(h(n)),
            result.clone(),
            &ctx,
            &reg,
            Some(&binding),
        )
        .unwrap();
        let run = |cap| {
            let mut work = crate::OccurrenceWork1105::new(usize::MAX)
                .with_native_cold_scan1265()
                .with_covered_scratch_limit1241(cap);
            work.begin_native_cold_query1277(rows.len());
            let witness =
                RelationBaseWitness::build_from_verified_cold_row_visit1353::<RelQueryError>(
                    RevisionId::new(1),
                    relation,
                    result.clone(),
                    &ctx,
                    &reg,
                    &binding,
                    &mut work,
                    |consume| {
                        for (i, row) in rows.iter().enumerate() {
                            consume(h(i), row)?;
                        }
                        Ok(())
                    },
                );
            (witness, work)
        };
        let (cold, work) = run(usize::MAX);
        assert!(warm.certifies_live_reconstruction(&cold.unwrap()));
        let peak = work.covered_scratch_peak1241();
        assert_eq!(
            work.key_backing_reserved1243(),
            0,
            "temporary candidate backing transferred once or refunded"
        );
        assert!(
            work.native_cold_placement_resident1349() > len
                && work.native_cold_placement_resident1349() < 2 * len
        );
        assert!(matches!(
            run(peak - 1).0,
            Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
        ));
        let (witness, mut work) = run(peak);
        let witness = witness.unwrap();
        assert_eq!(witness.content.occurrences.len(), 259);
        assert!(
            witness
                .content
                .occurrences
                .values()
                .filter(|bucket| bucket.len() == 2)
                .count()
                == 3
        );
        let mut audit = crate::OccurrenceWork1105::new(0).with_native_cold_scan1265();
        witness
            .certify_cold_gamma_partition1398(&mut audit)
            .unwrap();
        let rank = rows.len() - 4;
        let before = audit.test_cold_canonical_text_requested1361();
        assert!(
            witness
                .certifies_cold_physical_gamma1399(h(rank), &rows[rank], &mut audit)
                .unwrap()
        );
        assert_eq!(
            audit.test_cold_canonical_text_requested1361() - before,
            2 * len
        );
        let mut forged = witness.clone();
        let extra: CanonicalRowKey =
            std::iter::once(kernel_semantics::CanonicalEqKey::I64(999)).collect();
        Arc::make_mut(&mut forged.content)
            .occurrences
            .insert(extra, OccurrenceBucket::single(h(0)));
        assert!(forged.certify_cold_gamma_partition1398(&mut audit).is_err());
        assert!(
            forged
                .visit_exhaustive_gamma_page_ranges_in1055::<RelQueryError>(
                    256,
                    &mut |_, _, _, _, _| Ok(()),
                    MetadataAllocation
                )
                .is_err()
        );
        let retained = work.native_cold_placement_resident1349();
        work.begin_native_cold_query1277(0);
        assert_eq!(work.native_cold_placement_resident1349(), retained);
        println!(
            "CONT1363_COLD_GAMMA bytes={len} resident={retained} peak={peak} nested_typed=true same_class_and_fifo=true one_short=true PASS"
        );
    }
    #[test]
    fn cont1354_cold_posting_pages_exact_across_merge_and_one_short() {
        let text = Value::Text("p".repeat(300 * 1024).into());
        let rows = (0..255)
            .map(|i| {
                vec![
                    Value::Seq(
                        vec![
                            v(1, 9),
                            v(1, 9),
                            v(2, 9),
                            v((i % 13 + 1) as u128, (i % 31) as u128),
                            text.clone(),
                        ]
                        .into(),
                    ),
                    v(2, (i % 101) as u128),
                ]
            })
            .collect::<Vec<_>>();
        let mut old = PostingBuild1079::default();
        for (i, row) in rows.iter().enumerate() {
            for (column, cell) in row.iter().enumerate() {
                old.push_value(column, cell, h(rows.len() - i));
            }
        }
        let old = old.finish_ordered1103().unwrap();
        let try_make = |work: &mut crate::OccurrenceWork1105| {
            work.begin_native_cold_query1277(rows.len());
            let mut fresh = PostingBuild1079::default();
            for (i, row) in rows.iter().enumerate() {
                for (column, cell) in row.iter().enumerate() {
                    fresh.push_value_cold1353(column, cell, h(rows.len() - i), work)?;
                }
            }
            fresh.finish_cold1353(work)
        };
        let mut ample = crate::OccurrenceWork1105::new(usize::MAX)
            .with_native_cold_scan1265()
            .with_covered_scratch_limit1241(usize::MAX);
        let actual = try_make(&mut ample).unwrap();
        assert_eq!(actual, old);
        let mut verify = PostingAudit1079::new(&actual);
        for (i, row) in rows.iter().enumerate() {
            for (column, cell) in row.iter().enumerate() {
                assert!(verify.check_value(column, cell, h(rows.len() - i)));
            }
        }
        assert!(verify.finish());
        let mut exact = actual.coordinates.estimated_heap_bytes();
        for (_, group) in &actual.coordinates {
            if let CompactTypeBuckets::Many(types) = &group.types {
                exact += types.estimated_heap_bytes();
            }
            for bucket in group.types.values() {
                if let OccurrenceHandles::Ordered(handles) = &bucket.handles {
                    exact += handles.estimated_heap_bytes();
                }
            }
        }
        let peak = ample.covered_scratch_peak1241();
        assert_eq!(ample.native_cold_placement_resident1349(), exact);
        assert!(peak > exact);
        let mut one_short = crate::OccurrenceWork1105::new(usize::MAX)
            .with_native_cold_scan1265()
            .with_covered_scratch_limit1241(peak - 1);
        assert_eq!(
            try_make(&mut one_short),
            Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
        );
        ample.begin_native_cold_query1277(0);
        assert_eq!(ample.native_cold_placement_resident1349(), exact);
        println!(
            "CONT1354_COLD_POSTING rows={} resident={exact} peak={peak} same_fifo_and_support=true one_short=true next_relation_keeps_resident=true PASS",
            rows.len()
        );
    }

    #[test]
    fn exact_posting_audit_rejects_corruptions_and_preserves_nested_dedup() {
        let rows = vec![
            vec![Value::Seq(vec![v(1, 9), v(1, 9), v(2, 9), v(1, 8)].into())],
            vec![v(1, 9)],
            vec![v(1, 9)],
        ];
        let make =
            || GroupedEntityPostings::from_rows(rows.iter().enumerate().map(|(i, r)| (r, h(i))));
        let audit = |actual: &GroupedEntityPostings| {
            let mut a = PostingAudit1079::new(actual);
            for (i, r) in rows.iter().enumerate() {
                if !a.check_value(0, &r[0], h(i)) {
                    return false;
                }
            }
            a.finish()
        };
        let correct = make();
        assert!(audit(&correct));
        let mut bulk = PostingBuild1079::default();
        for (i, r) in rows.iter().enumerate() {
            bulk.push_value(0, &r[0], h(i));
        }
        assert_eq!(correct, bulk.finish());
        let c = (0, EntityId::new(9));
        let ty = SemanticId::new(1);
        for handles in [
            vec![h(0), h(1), h(1)],
            vec![h(0), h(2), h(1)],
            vec![h(0), h(1)],
            vec![h(0), h(1), h(2), h(3)],
        ] {
            let mut bad = correct.clone();
            let mut group = bad.coordinates.get(&c).unwrap().clone();
            group.types.insert(
                ty,
                OccurrenceBucket::from_positional1103(handles.into_iter()),
            );
            bad.coordinates.insert(c, group);
            assert!(!audit(&bad));
        }
        let mut extra = correct.clone();
        extra
            .coordinates
            .insert((1, EntityId::new(11)), TypedPostingGroup::default());
        assert!(!audit(&extra));
        let mut extra = correct.clone();
        extra.insert(0, SemanticId::new(3), EntityId::new(9), h(0));
        assert!(!audit(&extra));
    }
}
