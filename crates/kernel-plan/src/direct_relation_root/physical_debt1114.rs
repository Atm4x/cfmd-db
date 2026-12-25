use super::*;
use cfmd_allocator::MetadataAllocation;
use kernel_durability::{
    MIGRATION_RESIDUAL_FRAGMENT_LIMIT1114, MIGRATION_RESIDUAL_INSPECTED_BYTES1114,
    MIGRATION_RESIDUAL_OBJECT_BYTES1114,
};

const SLOTS: usize = ChunkAuthority62::PRIVATE_GRAPH_CHUNK_SLOTS1114;
const CHUNK_HEADER: usize = ChunkAuthority62::PRIVATE_GRAPH_CHUNK_HEADER1114;
const SLOT_MAX: usize = ChunkAuthority62::PRIVATE_GRAPH_SLOT_MAX1114;
const HEADER: u8 = 0;
const FREE: u8 = 1;
const CHUNK: u8 = 2;

type PageKey1114 = (SemanticId, u8, usize);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PhysicalPageSpan1114 {
    key: PageKey1114,
    before: usize,
    after: usize,
}
impl PhysicalPageSpan1114 {
    fn upper(self) -> usize {
        self.before.max(self.after)
    }
}
pub(super) type PageSpans1114 = Vec<PhysicalPageSpan1114, MetadataAllocation>;

/// Metadata only; row payload and order still belong to the existing graph
/// and target Physical/B1. Exact payload mass is maintained by its sparse
/// before/after deltas. Link overhead is conservatively bounded per slot.
#[derive(Clone, Debug)]
pub(super) struct OrderedPhysicalPlacement1114 {
    payloads: PersistentOrdMap<usize, usize>,
    header_upper: usize,
}
impl OrderedPhysicalPlacement1114 {
    pub(super) fn initial(
        leaf: &DirectRelationRoot,
        graph: &OrderedOccurrenceGraph1105,
    ) -> Result<Self, PhysicalExecutionError> {
        let (payloads, header_upper) = leaf
            .physical
            .private_graph_payloads1114(graph.placement_frontier1106(), graph.len())?;
        Ok(Self {
            payloads,
            header_upper,
        })
    }
    #[cfg(test)]
    pub(super) fn assert_payloads1114(
        &self,
        leaf: &DirectRelationRoot,
        graph: &OrderedOccurrenceGraph1105,
    ) {
        let rebuilt = Self::initial(leaf, graph).unwrap();
        assert_eq!(self.payloads, rebuilt.payloads);
    }
    fn chunk_bound(&self, index: usize, frontier: usize) -> Option<usize> {
        let start = index.checked_mul(SLOTS)?;
        if start >= frontier {
            return Some(0);
        }
        let slots = (frontier - start).min(SLOTS);
        CHUNK_HEADER
            .checked_add(slots.checked_mul(SLOT_MAX)?)?
            .checked_add(*self.payloads.get(&index)?)
    }
    pub(super) fn preview(
        &self,
        relation: SemanticId,
        old: &OrderedOccurrenceGraph1105,
        new: &OrderedOccurrenceGraph1105,
        delta: &[kernel_query::OccurrenceChange1105],
        work: &mut OccurrenceWork1105,
    ) -> Result<(Self, PageSpans1114), PhysicalExecutionError> {
        let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
        let mut next = self.clone();
        // At most two payload endpoints plus both endpoint/neighbor triples.
        let dirty_capacity = delta
            .len()
            .checked_mul(8)
            .ok_or(kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        let dirty_bytes = plan_layout1253::<usize>(dirty_capacity)?;
        work.reserve_plan_layout1253(dirty_bytes)?;
        let mut dirty = Vec::with_capacity_in(dirty_capacity, MetadataAllocation);
        let mut structural = false;
        for edit in delta {
            let before = edit.before.as_ref();
            let after = edit.after.as_ref();
            let old_handle = before
                .map(|e| old.placed_handle1106(&e.identity).ok_or_else(invalid))
                .transpose()?;
            let new_handle = after
                .map(|e| new.placed_handle1106(&e.identity).ok_or_else(invalid))
                .transpose()?;
            if old_handle.is_none() && new_handle.is_none() {
                return Err(invalid());
            }
            if let (Some(a), Some(b)) = (old_handle, new_handle) {
                if a != b {
                    return Err(invalid());
                }
            }
            let row_changed = before.map(|e| &e.row) != after.map(|e| &e.row);
            let order_changed = before.map(|e| &e.order) != after.map(|e| &e.order);
            if row_changed {
                if let (Some(e), Some(h)) = (before, old_handle) {
                    let index = h.slot / SLOTS;
                    dirty.push(index);
                    let bytes = next.payloads.get(&index).copied().ok_or_else(invalid)?;
                    let removed = ChunkAuthority62::private_graph_row_payload1114(&e.row)?;
                    work.insert_plan_map1253(
                        &mut next.payloads,
                        index,
                        bytes.checked_sub(removed).ok_or_else(invalid)?,
                    )?;
                }
                if let (Some(e), Some(h)) = (after, new_handle) {
                    let index = h.slot / SLOTS;
                    dirty.push(index);
                    let bytes = next.payloads.get(&index).copied().unwrap_or(0);
                    let inserted = ChunkAuthority62::private_graph_row_payload1114(&e.row)?;
                    work.insert_plan_map1253(
                        &mut next.payloads,
                        index,
                        bytes.checked_add(inserted).ok_or_else(invalid)?,
                    )?;
                }
            }
            if order_changed {
                structural = true;
                for (g, e, h) in [(old, before, old_handle), (new, after, new_handle)] {
                    if let (Some(e), Some(h)) = (e, h) {
                        dirty.push(h.slot / SLOTS);
                        for neighbor in g
                            .placed_neighbors1114(&e.identity)
                            .ok_or_else(invalid)?
                            .into_iter()
                            .flatten()
                        {
                            dirty.push(neighbor.slot / SLOTS);
                        }
                    }
                }
            }
        }
        dirty.sort_unstable();
        dirty.dedup();
        let old_free = old
            .placement_frontier1106()
            .checked_sub(old.len())
            .ok_or_else(invalid)?;
        let new_free = new
            .placement_frontier1106()
            .checked_sub(new.len())
            .ok_or_else(invalid)?;
        if new_free < old_free {
            return Err(invalid());
        }
        let free_count = if new_free > old_free {
            new_free.div_ceil(SLOTS) - old_free / SLOTS
        } else {
            0
        };
        let span_capacity = dirty
            .len()
            .checked_add(free_count)
            .and_then(|n| n.checked_add(1))
            .ok_or(kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        work.reserve_plan_layout1253(plan_layout1253::<PhysicalPageSpan1114>(span_capacity)?)?;
        let mut spans = Vec::with_capacity_in(span_capacity, MetadataAllocation);
        for &index in &dirty {
            spans.push(PhysicalPageSpan1114 {
                key: (relation, CHUNK, index),
                before: self
                    .chunk_bound(index, old.placement_frontier1106())
                    .ok_or_else(invalid)?,
                after: next
                    .chunk_bound(index, new.placement_frontier1106())
                    .ok_or_else(invalid)?,
            });
        }
        drop(dirty);
        work.release_plan_layout1253(dirty_bytes);
        if new_free > old_free {
            // Fresh private allocation never consumes the retired free stack.
            for index in old_free / SLOTS..new_free.div_ceil(SLOTS) {
                let start = index.checked_mul(SLOTS).ok_or_else(invalid)?;
                spans.push(PhysicalPageSpan1114 {
                    key: (relation, FREE, index),
                    before: old_free.saturating_sub(start).min(SLOTS) * 8,
                    after: new_free.saturating_sub(start).min(SLOTS) * 8,
                });
            }
        }
        if structural
            || !spans.is_empty()
            || new.placement_frontier1106() != old.placement_frontier1106()
        {
            spans.push(PhysicalPageSpan1114 {
                key: (relation, HEADER, 0),
                before: self.header_upper,
                after: self.header_upper,
            });
        }
        Ok((next, spans))
    }
}

#[cfg(test)]
pub(super) fn merge_page_spans1114(acc: &mut PageSpans1114, step: &[PhysicalPageSpan1114]) {
    for span in step {
        let size = span.upper();
        if let Some(found) = acc.iter_mut().find(|s| s.key == span.key) {
            found.before = found.before.max(size);
            found.after = found.after.max(size);
        } else {
            acc.push(PhysicalPageSpan1114 {
                key: span.key,
                before: size,
                after: size,
            });
        }
    }
}

#[cfg(test)]
pub(super) fn assert_page_spans1114(
    relation: SemanticId,
    old: &DirectRelationRoot,
    new: &DirectRelationRoot,
    spans: &[PhysicalPageSpan1114],
) -> usize {
    let a = old.checkpoint_physical_image1032().unwrap();
    let b = new.checkpoint_physical_image1032().unwrap();
    let (ah, af) = a.native_frames().unwrap();
    let (bh, bf) = b.native_frames().unwrap();
    let av = a.native_free1097().unwrap();
    let bv = b.native_free1097().unwrap();
    let check = |kind, index, before, after| {
        let span = spans
            .iter()
            .find(|s| s.key == (relation, kind, index))
            .unwrap_or_else(|| panic!("uncovered native page {kind}/{index}"));
        assert!(
            span.before >= before && span.after >= after,
            "underestimated {kind}/{index}: {span:?} actual {before}/{after}"
        );
    };
    if ah != bh {
        check(HEADER, 0, ah.len(), bh.len());
    }
    let mut count = 0;
    a.native_directory1095()
        .unwrap()
        .try_visit_changed_leaves1096(b.native_directory1095().unwrap(), |kind, index, _, _| {
            let i = index as usize;
            match kind {
                0 => {}
                1 => {
                    check(
                        FREE,
                        i,
                        if i < av.len() {
                            av.get(i).unwrap().bytes().len()
                        } else {
                            0
                        },
                        if i < bv.len() {
                            bv.get(i).unwrap().bytes().len()
                        } else {
                            0
                        },
                    );
                    count += 1;
                }
                2 => {
                    check(
                        CHUNK,
                        i,
                        if i < af.len() {
                            af.get(i).unwrap().len()
                        } else {
                            0
                        },
                        if i < bf.len() {
                            bf.get(i).unwrap().len()
                        } else {
                            0
                        },
                    );
                    count += 1;
                }
                _ => panic!("unexpected page kind"),
            }
            Ok::<(), ()>(())
        })
        .unwrap();
    count
}

/// Unique native page debt over the outstanding durable suffix. A page is
/// charged twice its maximum endpoint size among still-unretired steps;
/// retirement of *any* prefix cannot increase this bound. The per-page
/// ordered multiset makes each step's insertion/removal sparse, including
/// hot repeated updates. No logical row image or second publisher is here.
#[derive(Debug, Default)]
pub(crate) struct OrderedPhysicalDebt1114 {
    pages: ReplayMap1257<PageKey1114, ReplayMap1257<(usize, RevisionId), ()>>,
    inspected_bytes: usize,
    fragments: usize,
    _header: Option<kernel_query::ReplayHeaderCharge1257>,
}
impl OrderedPhysicalDebt1114 {
    pub(super) fn clone_for_edit1258(&self) -> Self {
        Self {
            pages: self.pages.clone(),
            inspected_bytes: self.inspected_bytes,
            fragments: self.fragments,
            _header: None,
        }
    }
    pub(super) fn into_shared1258(
        mut self,
        alloc: &kernel_query::ReplayBackingAllocation1257,
    ) -> Arc<Self> {
        assert!(self._header.is_none());
        self._header =
            Some(alloc.charge_header(plan_arc_layout1253::<Self>().expect("debt header layout")));
        Arc::new(self)
    }
    #[cfg(test)]
    pub(super) fn backing_layout1258(&self) -> usize {
        self.pages.estimated_heap_bytes()
            + self
                .pages
                .values()
                .map(|history| history.estimated_heap_bytes())
                .sum::<usize>()
            + plan_arc_layout1253::<Self>().unwrap()
    }
    fn max_size(history: &ReplayMap1257<(usize, RevisionId), ()>) -> usize {
        history
            .len()
            .checked_sub(1)
            .and_then(|rank| history.key_at_rank(rank))
            .map_or(0, |&(n, _)| n)
    }
    fn replace_cost(&mut self, old: usize, new: usize) -> Option<()> {
        self.inspected_bytes = self
            .inspected_bytes
            .checked_sub(old.checked_mul(2)?)?
            .checked_add(new.checked_mul(2)?)?;
        self.fragments = self
            .fragments
            .checked_sub(old.div_ceil(MIGRATION_RESIDUAL_OBJECT_BYTES1114))?
            .checked_add(new.div_ceil(MIGRATION_RESIDUAL_OBJECT_BYTES1114))?;
        Some(())
    }
    pub(super) fn reserve(
        &self,
        revision: RevisionId,
        spans: &[PhysicalPageSpan1114],
        work: &mut OccurrenceWork1105,
    ) -> Result<Option<Self>, kernel_query::RelQueryError> {
        let mut next = self.clone_for_edit1258();
        let alloc = work.replay_backing_allocator1257()?;
        next.pages.set_allocator1257(alloc.clone());
        for &span in spans {
            let mut history = next.pages.get(&span.key).cloned().unwrap_or_default();
            history.set_allocator1257(alloc.clone());
            let old = Self::max_size(&history);
            let key = (span.upper(), revision);
            if history.contains_key(&key) {
                return Ok(None);
            }
            // Charge the actual sparse receipt visit; physical byte/fragment
            // debt remains independent from the requested-layout ledger.
            work.charge(1)?;
            if next.replace_cost(old, old.max(span.upper())).is_none() {
                return Ok(None);
            }
            if next.inspected_bytes > MIGRATION_RESIDUAL_INSPECTED_BYTES1114
                || next.fragments > MIGRATION_RESIDUAL_FRAGMENT_LIMIT1114
            {
                return Ok(None);
            }
            work.insert_replay_map1257(&mut history, key, ())?;
            work.insert_replay_map1257(&mut next.pages, span.key, history)?;
        }
        Ok(Some(next))
    }
    pub(super) fn retirement_headroom1256(spans: usize) -> Option<usize> {
        use crate::runtime_impl::{MIGRATION_GRAPH_WORK1090, MIGRATION_SUFFIX_RECORDS1090};
        type Outer = ReplayMap1257<PageKey1114, ReplayMap1257<(usize, RevisionId), ()>>;
        type Inner = ReplayMap1257<(usize, RevisionId), ()>;
        // Every span consumes at least one of the original graph work units;
        // each page has at most one history entry per admitted record.
        let outer_remove = Outer::private_remove_layout_for_entries1256(MIGRATION_GRAPH_WORK1090)?;
        let inner_remove =
            Inner::private_remove_layout_for_entries1256(MIGRATION_SUFFIX_RECORDS1090)?;
        let nested = Outer::private_mut_layout_for_entries1256(MIGRATION_GRAPH_WORK1090)?
            .checked_add(inner_remove)?;
        spans.checked_mul(outer_remove.max(nested))
    }
    pub(super) fn retire(
        &mut self,
        revision: RevisionId,
        spans: &[PhysicalPageSpan1114],
        work: &mut OccurrenceWork1105,
        alloc: &kernel_query::ReplayBackingAllocation1257,
    ) -> Result<(), kernel_query::RelQueryError> {
        use kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105 as Budget;
        self.pages.set_allocator1257(alloc.clone());
        for &span in spans {
            let key = (span.upper(), revision);
            let history = self
                .pages
                .get(&span.key)
                .expect("admitted native page charge");
            assert!(history.contains_key(&key), "exact native page receipt");
            let old = Self::max_size(history);
            let new = if history.len() == 1 {
                work.reserve_plan_layout1253(
                    self.pages.private_remove_layout1256().ok_or(Budget)?,
                )?;
                let (next, removed) = std::mem::take(&mut self.pages).into_remove1085(&span.key);
                assert!(removed.is_some());
                self.pages = next;
                0
            } else {
                let bytes = self
                    .pages
                    .cow_path_layout1245(&span.key, false)
                    .and_then(|n| n.checked_add(history.private_remove_layout1256()?))
                    .ok_or(Budget)?;
                work.reserve_plan_layout1253(bytes)?;
                let history = self
                    .pages
                    .get_mut(&span.key)
                    .expect("private native page history");
                history.set_allocator1257(alloc.clone());
                let (next, removed) = std::mem::take(history).into_remove1085(&key);
                assert!(removed.is_some());
                *history = next;
                Self::max_size(history)
            };
            self.replace_cost(old, new)
                .expect("native page refund arithmetic");
        }
        Ok(())
    }
    pub(crate) fn totals(&self) -> (usize, usize, usize) {
        (self.pages.len(), self.fragments, self.inspected_bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cont1114_native_page_debt_is_unique_and_refundable() {
        let rel = SemanticId::new(1);
        let page = |(index, bytes)| PhysicalPageSpan1114 {
            key: (rel, CHUNK, index),
            before: bytes,
            after: bytes,
        };
        let large = page((0, 4 * 1024 * 1024));
        let small = page((0, 128));
        let other = page((1, 4 * 1024 * 1024));
        let mut debt = OrderedPhysicalDebt1114::default();
        for revision in 1..=90 {
            debt = debt
                .reserve(
                    RevisionId::new(revision),
                    &[large],
                    &mut OccurrenceWork1105::new(1000),
                )
                .unwrap()
                .unwrap();
        }
        assert_eq!(debt.totals(), (1, 64, 8 * 1024 * 1024));
        debt = debt
            .reserve(
                RevisionId::new(91),
                &[small, other],
                &mut OccurrenceWork1105::new(1000),
            )
            .unwrap()
            .unwrap();
        assert_eq!(debt.totals(), (2, 128, 16 * 1024 * 1024));
        assert!(
            debt.reserve(
                RevisionId::new(92),
                &[page((2, 1))],
                &mut OccurrenceWork1105::new(1000)
            )
            .unwrap()
            .is_none()
        );
        for revision in 1..=90 {
            debt.retire(
                RevisionId::new(revision),
                &[large],
                &mut OccurrenceWork1105::new(usize::MAX),
                &Default::default(),
            )
            .unwrap();
        }
        assert_eq!(debt.totals(), (2, 65, 8 * 1024 * 1024 + 256));
        debt.retire(
            RevisionId::new(91),
            &[small, other],
            &mut OccurrenceWork1105::new(usize::MAX),
            &Default::default(),
        )
        .unwrap();
        assert_eq!(debt.totals(), (0, 0, 0));
    }
}
