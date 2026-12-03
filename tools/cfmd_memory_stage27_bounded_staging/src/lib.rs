//! Reusable preadmitted COW radix staging with direct two-path routing, isolated Rust 1.100 R&D.
//! Node-path copies are prepared before publication; existing CFMD sources are unchanged.

use cfmd_memory_stage23_admission::Quota;

const DIRECTORY_FANOUT: usize = 64;

#[derive(Debug, PartialEq, Eq)]
pub enum ArenaError {
    Memory,
    InvalidShape,
    Capacity,
    InvalidRevision,
    RowOutOfBounds,
}

fn reserve<T>(v: &mut Vec<T, &Quota>, amount: usize) -> Result<(), ArenaError> {
    v.try_reserve_exact(amount).map_err(|_| ArenaError::Memory)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RevisionId {
    slot: usize,
    generation: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct RowRef<'a> {
    pub number: i64,
    pub text: &'a str,
}

#[derive(Clone, Copy)]
struct Span {
    offset: usize,
    len: usize,
}

struct Page<'q> {
    numbers: Vec<i64, &'q Quota>,
    spans: Vec<Span, &'q Quota>,
    text: Vec<u8, &'q Quota>,
}

impl Page<'_> {
    fn len(&self) -> usize {
        self.numbers.len()
    }

    fn row(&self, at: usize) -> RowRef<'_> {
        let span = self.spans[at];
        let text = std::str::from_utf8(&self.text[span.offset..span.offset + span.len])
            .expect("stored text must originate from valid str");
        RowRef {
            number: self.numbers[at],
            text,
        }
    }
}

fn build_page<'q, 'r>(
    quota: &'q Quota,
    len: usize,
    reader: impl Fn(usize) -> RowRef<'r>,
) -> Result<Page<'q>, ArenaError> {
    let mut total = 0usize;
    for i in 0..len {
        total = total
            .checked_add(reader(i).text.len())
            .ok_or(ArenaError::Capacity)?;
    }
    let mut numbers = Vec::new_in(quota);
    let mut spans = Vec::new_in(quota);
    let mut text = Vec::new_in(quota);
    reserve(&mut numbers, len)?;
    reserve(&mut spans, len)?;
    reserve(&mut text, total)?;
    for i in 0..len {
        let row = reader(i);
        numbers.push(row.number);
        spans.push(Span {
            offset: text.len(),
            len: row.text.len(),
        });
        text.extend_from_slice(row.text.as_bytes());
    }
    Ok(Page {
        numbers,
        spans,
        text,
    })
}

struct PageSlot<'q> {
    page: Option<Page<'q>>,
    references: usize,
    next_free: Option<usize>,
}

#[derive(Clone, Copy)]
struct Node {
    is_leaf: bool,
    len: usize,
    ids: [usize; DIRECTORY_FANOUT],
}
impl Node {
    fn new(is_leaf: bool) -> Self {
        Self {
            is_leaf,
            len: 0,
            ids: [0; DIRECTORY_FANOUT],
        }
    }
    fn values(&self) -> &[usize] {
        &self.ids[..self.len]
    }
    fn push(&mut self, id: usize) {
        assert!(self.len < DIRECTORY_FANOUT);
        self.ids[self.len] = id;
        self.len += 1;
    }
    fn pop(&mut self) {
        assert!(self.len > 0);
        self.len -= 1;
        self.ids[self.len] = 0;
    }
    fn is_empty(&self) -> bool {
        self.len == 0
    }
}

struct NodeSlot {
    node: Option<Node>,
    references: usize,
    next_free: Option<usize>,
}

struct Revision {
    root: Option<usize>,
    rows: usize,
    pins: usize,
}
struct RevisionSlot {
    generation: u64,
    revision: Option<Revision>,
    next_free: Option<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CopyWork {
    pub copied_rows: usize,
    pub copied_text_bytes: usize,
    pub copied_pages: usize,
    pub copied_directory_entries: usize,
    pub copied_directory_chunks: usize,
    pub copied_directory_nodes: usize,
}

pub struct PageArena<'q> {
    quota: &'q Quota,
    page_size: usize,
    root_level: usize,
    pages: Vec<PageSlot<'q>, &'q Quota>,
    nodes: Vec<NodeSlot, &'q Quota>,
    versions: Vec<RevisionSlot, &'q Quota>,
    free_pages: Option<usize>,
    free_nodes: Option<usize>,
    free_versions: Option<usize>,
    head: RevisionId,
    scratch_nodes: Vec<StagedNode, &'q Quota>,
}

#[derive(Clone, Copy)]
struct Change {
    page: usize,
    replacement: Option<usize>,
}
#[derive(Clone, Copy)]
struct StagedNode {
    slot: usize,
    node: Node,
}
struct Stage<'q> {
    staged: Vec<StagedNode, &'q Quota>,
    next_free: Option<usize>,
    work: CopyWork,
}

fn level_span(level: usize) -> usize {
    let mut span = 1usize;
    for _ in 0..level {
        span *= DIRECTORY_FANOUT;
    }
    span
}

impl<'q> PageArena<'q> {
    pub fn try_new(
        quota: &'q Quota,
        page_size: usize,
        max_pages: usize,
        max_revisions: usize,
        input: &[RowRef<'_>],
    ) -> Result<Self, ArenaError> {
        if page_size == 0 || max_revisions < 2 {
            return Err(ArenaError::InvalidShape);
        }
        let _ = page_size
            .checked_mul(DIRECTORY_FANOUT)
            .ok_or(ArenaError::Capacity)?;
        let page_count = input.len().div_ceil(page_size);
        if page_count > max_pages {
            return Err(ArenaError::Capacity);
        }
        let mut capacity = DIRECTORY_FANOUT;
        let mut root_level = 0usize;
        while capacity < max_pages {
            capacity = capacity
                .checked_mul(DIRECTORY_FANOUT)
                .ok_or(ArenaError::Capacity)?;
            root_level += 1;
        }
        let mut baseline_nodes = 0usize;
        let mut remaining = max_pages;
        while remaining > 0 {
            remaining = remaining.div_ceil(DIRECTORY_FANOUT);
            baseline_nodes = baseline_nodes
                .checked_add(remaining)
                .ok_or(ArenaError::Capacity)?;
            if remaining == 1 {
                break;
            }
        }
        let max_nodes = baseline_nodes
            .checked_add(
                max_revisions
                    .checked_mul(2 * (root_level + 1))
                    .ok_or(ArenaError::Capacity)?,
            )
            .and_then(|n| n.checked_add(16))
            .ok_or(ArenaError::Capacity)?;
        let mut pages = Vec::new_in(quota);
        reserve(&mut pages, max_pages)?;
        for i in 0..max_pages {
            pages.push(PageSlot {
                page: None,
                references: 0,
                next_free: (i + 1 < max_pages).then_some(i + 1),
            });
        }
        for (i, rows) in input.chunks(page_size).enumerate() {
            pages[i].page = Some(build_page(quota, rows.len(), |j| rows[j])?);
            pages[i].next_free = None;
        }
        let mut nodes = Vec::new_in(quota);
        reserve(&mut nodes, max_nodes)?;
        for i in 0..max_nodes {
            nodes.push(NodeSlot {
                node: None,
                references: 0,
                next_free: (i + 1 < max_nodes).then_some(i + 1),
            });
        }
        let mut versions = Vec::new_in(quota);
        reserve(&mut versions, max_revisions)?;
        for i in 0..max_revisions {
            versions.push(RevisionSlot {
                generation: 0,
                revision: None,
                next_free: (i + 1 < max_revisions).then_some(i + 1),
            });
        }
        let mut scratch_nodes = Vec::new_in(quota);
        reserve(&mut scratch_nodes, 2 * (root_level + 1))?;
        let mut arena = Self {
            quota,
            page_size,
            root_level,
            pages,
            nodes,
            versions,
            free_pages: (page_count < max_pages).then_some(page_count),
            free_nodes: Some(0),
            free_versions: Some(1),
            head: RevisionId {
                slot: 0,
                generation: 0,
            },
            scratch_nodes,
        };
        let root = if page_count > 0 {
            Some(arena.build_initial(root_level, 0, page_count)?)
        } else {
            None
        };
        if let Some(root) = root {
            arena.nodes[root].references += 1;
        }
        arena.versions[0].revision = Some(Revision {
            root,
            rows: input.len(),
            pins: 0,
        });
        arena.versions[0].next_free = None;
        Ok(arena)
    }

    fn build_initial(
        &mut self,
        level: usize,
        first: usize,
        count: usize,
    ) -> Result<usize, ArenaError> {
        let mut node = Node::new(level == 0);
        if level == 0 {
            for p in first..first + count {
                node.push(p);
                self.pages[p].references += 1;
            }
        } else {
            let span = level_span(level);
            for i in 0..count.div_ceil(span) {
                let child_count = (count - i * span).min(span);
                let id = self.build_initial(level - 1, first + i * span, child_count)?;
                self.nodes[id].references += 1;
                node.push(id);
            }
        }
        let slot = self.free_nodes.ok_or(ArenaError::Capacity)?;
        self.free_nodes = self.nodes[slot].next_free;
        self.nodes[slot].next_free = None;
        self.nodes[slot].node = Some(node);
        Ok(slot)
    }

    fn revision(&self, id: RevisionId) -> Result<&Revision, ArenaError> {
        let slot = self
            .versions
            .get(id.slot)
            .ok_or(ArenaError::InvalidRevision)?;
        if slot.generation != id.generation {
            return Err(ArenaError::InvalidRevision);
        }
        slot.revision.as_ref().ok_or(ArenaError::InvalidRevision)
    }
    fn node(&self, id: usize) -> &Node {
        self.nodes[id].node.as_ref().expect("live node")
    }
    fn page(&self, id: usize) -> &Page<'q> {
        self.pages[id].page.as_ref().expect("live page")
    }
    fn resolve_page(&self, rev: &Revision, page: usize) -> usize {
        let mut node = rev.root.expect("non-empty root");
        for level in (1..=self.root_level).rev() {
            let span = level_span(level);
            let at = (page / span) % DIRECTORY_FANOUT;
            let branch = self.node(node);
            assert!(!branch.is_leaf);
            node = branch.ids[at];
        }
        let leaf = self.node(node);
        assert!(leaf.is_leaf);
        leaf.ids[page % DIRECTORY_FANOUT]
    }
    pub fn current(&self) -> RevisionId {
        self.head
    }
    pub fn rows(&self) -> usize {
        self.revision(self.head).unwrap().rows
    }
    pub fn page_size(&self) -> usize {
        self.page_size
    }
    pub fn at(&self, id: RevisionId, row: usize) -> Result<RowRef<'_>, ArenaError> {
        let rev = self.revision(id)?;
        if row >= rev.rows {
            return Err(ArenaError::RowOutOfBounds);
        }
        Ok(self
            .page(self.resolve_page(rev, row / self.page_size))
            .row(row % self.page_size))
    }
    pub fn pin_current(&mut self) -> RevisionId {
        let id = self.head;
        self.versions[id.slot].revision.as_mut().unwrap().pins += 1;
        id
    }
    pub fn unpin(&mut self, id: RevisionId) -> Result<(), ArenaError> {
        if self.revision(id)?.pins == 0 {
            return Err(ArenaError::InvalidRevision);
        }
        self.versions[id.slot].revision.as_mut().unwrap().pins -= 1;
        if id != self.head && self.revision(id)?.pins == 0 {
            self.discard_revision(id.slot);
        }
        Ok(())
    }
    fn release_page(&mut self, id: usize) {
        let slot = &mut self.pages[id];
        slot.references -= 1;
        if slot.references == 0 {
            slot.page = None;
            slot.next_free = self.free_pages;
            self.free_pages = Some(id);
        }
    }
    fn release_node(&mut self, id: usize) {
        self.nodes[id].references -= 1;
        if self.nodes[id].references != 0 {
            return;
        }
        let node = self.nodes[id].node.take().unwrap();
        if node.is_leaf {
            for &p in node.values() {
                self.release_page(p);
            }
        } else {
            for &n in node.values() {
                self.release_node(n);
            }
        }
        self.nodes[id].next_free = self.free_nodes;
        self.free_nodes = Some(id);
    }
    fn discard_revision(&mut self, slot: usize) {
        let revision = self.versions[slot].revision.take().unwrap();
        if let Some(root) = revision.root {
            self.release_node(root)
        }
        self.versions[slot].generation = self.versions[slot]
            .generation
            .checked_add(1)
            .expect("generation ID exhaustion");
        self.versions[slot].next_free = self.free_versions;
        self.free_versions = Some(slot);
    }
    pub fn active_pages(&self) -> usize {
        self.pages.iter().filter(|p| p.page.is_some()).count()
    }
    pub fn active_revisions(&self) -> usize {
        self.versions
            .iter()
            .filter(|r| r.revision.is_some())
            .count()
    }
    pub fn active_chunks(&self) -> usize {
        self.nodes
            .iter()
            .filter(|n| n.node.as_ref().is_some_and(|v| v.is_leaf))
            .count()
    }
    pub fn active_nodes(&self) -> usize {
        self.nodes.iter().filter(|n| n.node.is_some()).count()
    }
    pub fn tree_depth(&self) -> usize {
        self.root_level + 1
    }
    fn preview_page_slots(&self, amount: usize) -> Result<[Option<usize>; 2], ArenaError> {
        let mut ids = [None, None];
        let mut next = self.free_pages;
        for id in ids.iter_mut().take(amount) {
            let slot = next.ok_or(ArenaError::Capacity)?;
            *id = Some(slot);
            next = self.pages[slot].next_free;
        }
        Ok(ids)
    }

    fn build_delta(
        &self,
        old_id: usize,
        level: usize,
        base: usize,
        changes: &[Change],
        stage: &mut Stage<'q>,
    ) -> Result<Option<usize>, ArenaError> {
        if changes.is_empty() {
            return Ok(Some(old_id));
        }
        let previous = *self.node(old_id);
        let mut node = previous;
        if node.is_leaf {
            debug_assert_eq!(level, 0);
            for change in changes {
                let i = change.page - base;
                match change.replacement {
                    Some(next) => node.ids[i] = next,
                    None => {
                        assert_eq!(i + 1, node.len);
                        node.pop();
                    }
                }
            }
            stage.work.copied_directory_entries += previous.len;
            stage.work.copied_directory_chunks += 1;
        } else {
            debug_assert!(level > 0);
            let span = level_span(level);
            let mut first_change = 0;
            while first_change < changes.len() {
                let child = (changes[first_change].page - base) / span;
                debug_assert!(child < previous.len);
                let mut after = first_change + 1;
                while after < changes.len() && (changes[after].page - base) / span == child {
                    after += 1;
                }
                let child_base = base + child * span;
                let next = self.build_delta(
                    previous.ids[child],
                    level - 1,
                    child_base,
                    &changes[first_change..after],
                    stage,
                )?;
                match next {
                    Some(id) => node.ids[child] = id,
                    None => {
                        assert_eq!(child + 1, node.len);
                        node.pop();
                    }
                }
                first_change = after;
            }
            stage.work.copied_directory_entries += previous.len;
        }
        if node.is_empty() {
            return Ok(None);
        }
        let slot = stage.next_free.ok_or(ArenaError::Capacity)?;
        stage.next_free = self.nodes[slot].next_free;
        if stage.staged.len() == stage.staged.capacity() {
            return Err(ArenaError::Capacity);
        }
        stage.staged.push(StagedNode { slot, node });
        stage.work.copied_directory_nodes += 1;
        Ok(Some(slot))
    }

    pub fn prepare_swap_remove(&mut self, at: usize) -> Result<PreparedDelete<'_, 'q>, ArenaError> {
        let old = self.revision(self.head)?;
        if at >= old.rows {
            return Err(ArenaError::RowOutOfBounds);
        }
        let old_len = old.rows;
        let old_root = old.root.unwrap();
        let last = old_len - 1;
        let target_page = at / self.page_size;
        let last_page = last / self.page_size;
        let target_offset = at % self.page_size;
        let last_offset = last % self.page_size;
        let source = self.page(self.resolve_page(old, target_page));
        let last_source = self.page(self.resolve_page(old, last_page));
        let last_row = last_source.row(last_offset);
        let mut staged: [Option<Page<'q>>; 2] = [None, None];
        let mut work = CopyWork::default();
        let new_pages;
        if target_page == last_page {
            if source.len() > 1 {
                let page = build_page(self.quota, source.len() - 1, |i| {
                    if i == target_offset {
                        last_row
                    } else {
                        source.row(i)
                    }
                })?;
                work.copied_rows += page.len();
                work.copied_text_bytes += page.text.len();
                work.copied_pages += 1;
                staged[0] = Some(page);
                new_pages = 1;
            } else {
                new_pages = 0;
            }
        } else {
            let page = build_page(self.quota, source.len(), |i| {
                if i == target_offset {
                    last_row
                } else {
                    source.row(i)
                }
            })?;
            work.copied_rows += page.len();
            work.copied_text_bytes += page.text.len();
            work.copied_pages += 1;
            staged[0] = Some(page);
            if last_offset > 0 {
                let page = build_page(self.quota, last_source.len() - 1, |i| last_source.row(i))?;
                work.copied_rows += page.len();
                work.copied_text_bytes += page.text.len();
                work.copied_pages += 1;
                staged[1] = Some(page);
                new_pages = 2;
            } else {
                new_pages = 1;
            }
        }
        let page_slots = self.preview_page_slots(new_pages)?;
        let changes: [Change; 2];
        let change_count;
        if target_page == last_page {
            changes = [
                Change {
                    page: target_page,
                    replacement: page_slots[0],
                },
                Change {
                    page: 0,
                    replacement: None,
                },
            ];
            change_count = 1;
        } else {
            changes = [
                Change {
                    page: target_page,
                    replacement: page_slots[0],
                },
                Change {
                    page: last_page,
                    replacement: page_slots[1],
                },
            ];
            change_count = 2;
        }
        let mut stage = Stage {
            staged: std::mem::replace(&mut self.scratch_nodes, Vec::new_in(self.quota)),
            next_free: self.free_nodes,
            work,
        };
        debug_assert!(stage.staged.is_empty());
        let new_root = match self.build_delta(
            old_root,
            self.root_level,
            0,
            &changes[..change_count],
            &mut stage,
        ) {
            Ok(root) => root,
            Err(error) => {
                stage.staged.clear();
                self.scratch_nodes = stage.staged;
                return Err(error);
            }
        };
        let Some(version_slot) = self.free_versions else {
            stage.staged.clear();
            self.scratch_nodes = stage.staged;
            return Err(ArenaError::Capacity);
        };
        Ok(PreparedDelete {
            arena: self,
            new_root,
            staged_pages: staged,
            page_slots,
            staged: stage,
            version_slot,
            new_rows: old_len - 1,
        })
    }
}

#[must_use = "dropping a prepared deletion aborts the change"]
pub struct PreparedDelete<'a, 'q> {
    arena: &'a mut PageArena<'q>,
    new_root: Option<usize>,
    staged_pages: [Option<Page<'q>>; 2],
    staged: Stage<'q>,
    page_slots: [Option<usize>; 2],
    version_slot: usize,
    new_rows: usize,
}
impl PreparedDelete<'_, '_> {
    pub fn copied(&self) -> CopyWork {
        self.staged.work
    }
    pub fn commit(mut self) -> RevisionId {
        for n in 0..2 {
            if let Some(slot) = self.page_slots[n] {
                assert_eq!(self.arena.free_pages, Some(slot));
                self.arena.free_pages = self.arena.pages[slot].next_free;
                self.arena.pages[slot].next_free = None;
                self.arena.pages[slot].page = self.staged_pages[n].take();
                self.arena.pages[slot].references = 0;
            }
        }
        for &item in &self.staged.staged {
            let slot = item.slot;
            assert_eq!(self.arena.free_nodes, Some(slot));
            self.arena.free_nodes = self.arena.nodes[slot].next_free;
            self.arena.nodes[slot].next_free = None;
            if item.node.is_leaf {
                for &p in item.node.values() {
                    self.arena.pages[p].references += 1;
                }
            } else {
                for &n in item.node.values() {
                    self.arena.nodes[n].references += 1;
                }
            }
            self.arena.nodes[slot].node = Some(item.node);
            self.arena.nodes[slot].references = 0;
        }
        if let Some(root) = self.new_root {
            self.arena.nodes[root].references += 1;
        }
        assert_eq!(self.arena.free_versions, Some(self.version_slot));
        self.arena.free_versions = self.arena.versions[self.version_slot].next_free;
        self.arena.versions[self.version_slot].next_free = None;
        let id = RevisionId {
            slot: self.version_slot,
            generation: self.arena.versions[self.version_slot].generation,
        };
        self.arena.versions[self.version_slot].revision = Some(Revision {
            root: self.new_root,
            rows: self.new_rows,
            pins: 0,
        });
        let old = self.arena.head;
        self.arena.head = id;
        if self.arena.revision(old).unwrap().pins == 0 {
            self.arena.discard_revision(old.slot);
        }
        id
    }
}

impl Drop for PreparedDelete<'_, '_> {
    fn drop(&mut self) {
        self.staged.staged.clear();
        self.arena.scratch_nodes =
            std::mem::replace(&mut self.staged.staged, Vec::new_in(self.arena.quota));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(n: usize) -> (Vec<i64>, Vec<String>) {
        let numbers = (0..n).map(|i| (i as i64).wrapping_mul(431) - 99).collect();
        let texts = (0..n)
            .map(|i| match i % 5 {
                0 => format!("русский-λ-{i}"),
                1 => "".to_owned(),
                2 => "abcdefghijklmnopqrstuvwxyz".repeat(3),
                3 => format!("héllo_{i}"),
                _ => "z".repeat(i % 129 + 1),
            })
            .collect();
        (numbers, texts)
    }

    fn build<'q>(
        quota: &'q Quota,
        page_size: usize,
        max_pages: usize,
        max_revisions: usize,
        nums: &[i64],
        strings: &[String],
    ) -> PageArena<'q> {
        let rows: Vec<_> = nums
            .iter()
            .zip(strings)
            .map(|(&number, text)| RowRef { number, text })
            .collect();
        PageArena::try_new(quota, page_size, max_pages, max_revisions, &rows).unwrap()
    }

    fn equals(arena: &PageArena<'_>, id: RevisionId, nums: &[i64], strings: &[String]) {
        for (i, (&num, value)) in nums.iter().zip(strings).enumerate() {
            let row = arena.at(id, i).unwrap();
            assert_eq!(row.number, num, "row={i}");
            assert_eq!(row.text, value, "row={i}");
        }
        assert_eq!(arena.revision(id).unwrap().rows, nums.len());
        assert_eq!(
            arena.at(id, nums.len()).err(),
            Some(ArenaError::RowOutOfBounds)
        );
    }

    #[test]
    fn exact_swap_remove_cross_pages_and_historical_pin() {
        for page_size in [1, 8, 32, 256] {
            let quota = Quota::new(50_000_000);
            let (mut nums, mut text) = input(615);
            let historical_nums = nums.clone();
            let historical_text = text.clone();
            let mut arena = build(&quota, page_size, 1250, 16, &nums, &text);
            let history = arena.pin_current();
            assert_eq!(arena.active_revisions(), 1);
            let snapshot_bytes = quota.live();
            let second = arena.pin_current();
            assert_eq!(quota.live(), snapshot_bytes);
            arena.unpin(second).unwrap();
            for step in 0..550 {
                let index = (step * 31 + 17) % nums.len();
                let pending = arena.prepare_swap_remove(index).unwrap();
                let work = pending.copied();
                assert!(work.copied_pages <= 2);
                assert!(work.copied_rows <= page_size * 2);
                let id = pending.commit();
                nums.swap_remove(index);
                text.swap_remove(index);
                equals(&arena, id, &nums, &text);
                assert_eq!(arena.active_revisions(), 2);
                if step % 17 == 0 {
                    equals(&arena, history, &historical_nums, &historical_text);
                }
            }
            equals(&arena, history, &historical_nums, &historical_text);
            arena.unpin(history).unwrap();
            assert_eq!(arena.active_revisions(), 1);
            assert_eq!(arena.unpin(history), Err(ArenaError::InvalidRevision));
            drop(arena);
            assert_eq!(quota.live(), 0);
        }
    }

    #[test]
    fn admission_refusal_at_every_allocation_preserves_root_and_budget() {
        for page_size in [8, 32, 256] {
            let quota = Quota::new(8_000_000);
            let (nums, text) = input(515);
            let mut arena = build(&quota, page_size, 96, 8, &nums, &text);
            let hold = arena.pin_current();
            quota.fail_on_attempt(0);
            drop(arena.prepare_swap_remove(5).unwrap());
            let count = quota.attempts();
            assert!(count >= 4, "all touched-page arrays are admitted");
            for denied in 1..=count {
                quota.fail_on_attempt(denied);
                let live = quota.live();
                let root = arena.current();
                let pages = arena.active_pages();
                let revs = arena.active_revisions();
                assert!(
                    matches!(arena.prepare_swap_remove(5), Err(ArenaError::Memory)),
                    "denied={denied} of {count}"
                );
                assert_eq!(arena.current(), root);
                assert_eq!(arena.active_pages(), pages);
                assert_eq!(arena.active_revisions(), revs);
                assert_eq!(quota.live(), live);
                equals(&arena, root, &nums, &text);
            }
            quota.fail_on_attempt(count + 1);
            let pending = arena.prepare_swap_remove(5).unwrap();
            let calls_before_commit = quota.attempts();
            let latest = pending.commit();
            assert_eq!(quota.attempts(), calls_before_commit);
            assert_eq!(arena.at(latest, 5).unwrap().number, nums[514]);
            equals(&arena, hold, &nums, &text);
            arena.unpin(hold).unwrap();
            drop(arena);
            assert_eq!(quota.live(), 0);
        }
    }

    #[test]
    fn partial_preparation_cancel_reclaims_each_allocated_buffer() {
        let quota = Quota::new(2_000_000);
        let (nums, text) = input(70);
        let mut arena = build(&quota, 32, 16, 3, &nums, &text);
        let initial = quota.live();
        for index in [0, 31, 32, 63, 64, 69] {
            drop(arena.prepare_swap_remove(index).unwrap());
            assert_eq!(quota.live(), initial);
            assert_eq!(arena.rows(), 70);
        }
    }

    #[test]
    fn bounded_slots_refuse_before_publication() {
        let quota = Quota::new(2_000_000);
        let (nums, text) = input(32);
        let mut arena = build(&quota, 32, 1, 3, &nums, &text);
        let before = quota.live();
        assert!(matches!(
            arena.prepare_swap_remove(1),
            Err(ArenaError::Capacity)
        ));
        assert_eq!(
            arena.current(),
            RevisionId {
                slot: 0,
                generation: 0
            }
        );
        assert_eq!(quota.live(), before);
        let mut arena = build(&quota, 32, 4, 2, &nums, &text);
        let history = arena.pin_current();
        arena.prepare_swap_remove(1).unwrap().commit();
        let current = arena.current();
        let before = quota.live();
        assert!(matches!(
            arena.prepare_swap_remove(1),
            Err(ArenaError::Capacity)
        ));
        assert_eq!(arena.current(), current);
        assert_eq!(quota.live(), before);
        arena.unpin(history).unwrap();
        arena.prepare_swap_remove(1).unwrap().commit();
        assert_eq!(arena.active_revisions(), 1);
    }

    #[test]
    fn generation_tags_reject_stale_revisions() {
        let quota = Quota::new(2_000_000);
        let (nums, text) = input(65);
        let mut arena = build(&quota, 32, 9, 2, &nums, &text);
        let old = arena.pin_current();
        arena.prepare_swap_remove(5).unwrap().commit();
        arena.unpin(old).unwrap();
        let latest = arena.prepare_swap_remove(5).unwrap().commit();
        assert_eq!(arena.at(old, 0).err(), Some(ArenaError::InvalidRevision));
        assert_ne!(old, latest);
    }

    #[test]
    fn single_row_last_page_and_zero_rows() {
        let quota = Quota::new(1_000_000);
        let nums = [7_i64];
        let strings = ["λ".to_string()];
        let mut arena = build(&quota, 32, 3, 2, &nums, &strings);
        let old = arena.pin_current();
        arena.prepare_swap_remove(0).unwrap().commit();
        assert_eq!(arena.rows(), 0);
        assert_eq!(arena.active_pages(), 1);
        assert_eq!(arena.at(old, 0).unwrap().text, "λ");
        arena.unpin(old).unwrap();
        assert_eq!(arena.active_pages(), 0);
        assert!(matches!(
            arena.prepare_swap_remove(0),
            Err(ArenaError::RowOutOfBounds)
        ));
        drop(arena);
        assert_eq!(quota.live(), 0);
    }

    #[test]
    fn quota_boundary_is_not_an_oom_simulation() {
        let (nums, text) = input(65);
        let calibrated = Quota::new(1_000_000);
        let mut arena = build(&calibrated, 32, 15, 5, &nums, &text);
        drop(arena.prepare_swap_remove(0).unwrap());
        let peak = calibrated.peak();
        drop(arena);
        let strict = Quota::new(peak - 1);
        let mut constrained = build(&strict, 32, 15, 5, &nums, &text);
        let before = strict.live();
        assert!(matches!(
            constrained.prepare_swap_remove(0),
            Err(ArenaError::Memory)
        ));
        assert_eq!(strict.live(), before);
        equals(&constrained, constrained.current(), &nums, &text);
    }

    #[test]
    fn all_initialization_denials_leave_zero_quota_bytes() {
        let (nums, strings) = input(37);
        let rows: Vec<_> = nums
            .iter()
            .zip(&strings)
            .map(|(&number, text)| RowRef { number, text })
            .collect();
        let control = Quota::new(1_000_000);
        control.fail_on_attempt(0);
        drop(PageArena::try_new(&control, 8, 24, 8, &rows).unwrap());
        let count = control.attempts();
        for i in 1..=count {
            let quota = Quota::new(1_000_000);
            quota.fail_on_attempt(i);
            assert!(matches!(
                PageArena::try_new(&quota, 8, 24, 8, &rows),
                Err(ArenaError::Memory)
            ));
            assert_eq!(quota.live(), 0, "initialization denial #{i}");
        }
    }

    #[test]
    fn radix_directory_boundaries_and_long_churn() {
        for page_size in [2usize, 8, 32] {
            for page_count in [63usize, 64, 65, 129, 130] {
                let initial_len = page_size * page_count;
                let quota = Quota::new(16_000_000);
                let (mut nums, mut texts) = input(initial_len);
                let saved_nums = nums.clone();
                let saved_texts = texts.clone();
                let mut arena = build(&quota, page_size, page_count * 2 + 32, 4, &nums, &texts);
                let history = arena.pin_current();
                let steps = initial_len.min(700);
                for step in 0..steps {
                    let at = (step * 37 + 19) % nums.len();
                    let before = quota.live();
                    let snapshot = arena.current();
                    let candidate = arena.prepare_swap_remove(at).unwrap();
                    assert!(candidate.copied().copied_directory_chunks <= 2);
                    let new_id = if step % 13 == 0 {
                        drop(candidate);
                        assert_eq!(arena.current(), snapshot);
                        assert_eq!(quota.live(), before);
                        arena.prepare_swap_remove(at).unwrap().commit()
                    } else {
                        candidate.commit()
                    };
                    nums.swap_remove(at);
                    texts.swap_remove(at);
                    equals(&arena, new_id, &nums, &texts);
                    if step % 67 == 0 {
                        equals(&arena, history, &saved_nums, &saved_texts);
                    }
                }
                equals(&arena, history, &saved_nums, &saved_texts);
                arena.unpin(history).unwrap();
                assert_eq!(arena.active_revisions(), 1);
                assert_eq!(
                    arena.active_chunks(),
                    nums.len().div_ceil(page_size).div_ceil(DIRECTORY_FANOUT)
                );
                drop(arena);
                assert_eq!(quota.live(), 0);
            }
        }
    }

    #[test]
    fn failure_injection_when_two_radix_chunks_are_touched() {
        let quota = Quota::new(16_000_000);
        let (nums, text) = input(130 * 8);
        let mut arena = build(&quota, 8, 300, 5, &nums, &text);
        let pinned = arena.pin_current();
        quota.fail_on_attempt(0);
        let pending = arena.prepare_swap_remove(17).unwrap();
        assert_eq!(pending.copied().copied_directory_chunks, 2);
        drop(pending);
        let allocations = quota.attempts();
        assert!(allocations >= 4, "{allocations}");
        for denied in 1..=allocations {
            quota.fail_on_attempt(denied);
            let before = quota.live();
            let root = arena.current();
            assert!(matches!(
                arena.prepare_swap_remove(17),
                Err(ArenaError::Memory)
            ));
            assert_eq!(quota.live(), before);
            assert_eq!(arena.current(), root);
            equals(&arena, root, &nums, &text);
        }
        quota.fail_on_attempt(allocations + 1);
        let candidate = arena.prepare_swap_remove(17).unwrap();
        let before_commit = quota.attempts();
        let id = candidate.commit();
        assert_eq!(quota.attempts(), before_commit);
        assert_eq!(
            arena.at(id, 17).unwrap().number,
            nums.last().copied().unwrap()
        );
        equals(&arena, pinned, &nums, &text);
        arena.unpin(pinned).unwrap();
        drop(arena);
        assert_eq!(quota.live(), 0);
    }

    #[test]
    fn multiple_pinned_roots_retain_chunks_until_last_unpin() {
        let quota = Quota::new(24_000_000);
        let (mut nums, mut texts) = input(1600);
        let mut arena = build(&quota, 8, 1800, 12, &nums, &texts);
        let mut histories: Vec<(RevisionId, Vec<i64>, Vec<String>)> = Vec::new();
        for step in 0..450 {
            if step % 77 == 0 {
                histories.push((arena.pin_current(), nums.clone(), texts.clone()));
            }
            let at = (step * 401 + 29) % nums.len();
            arena.prepare_swap_remove(at).unwrap().commit();
            nums.swap_remove(at);
            texts.swap_remove(at);
            if step % 41 == 0 {
                for (id, saved_nums, saved_texts) in &histories {
                    equals(&arena, *id, saved_nums, saved_texts);
                }
            }
        }
        for (id, saved_nums, saved_texts) in histories {
            equals(&arena, id, &saved_nums, &saved_texts);
            arena.unpin(id).unwrap();
            assert_eq!(arena.at(id, 0).err(), Some(ArenaError::InvalidRevision));
        }
        assert_eq!(arena.active_revisions(), 1);
        assert_eq!(arena.active_pages(), nums.len().div_ceil(8));
        assert_eq!(
            arena.active_chunks(),
            nums.len().div_ceil(8).div_ceil(DIRECTORY_FANOUT)
        );
        drop(arena);
        assert_eq!(quota.live(), 0);
    }

    #[test]
    fn bounded_empty_revisions_and_integer_overflow_are_rejected() {
        let quota = Quota::new(2_000_000);
        let mut arena = PageArena::try_new(&quota, 16, 4, 2, &[]).unwrap();
        assert_eq!(arena.rows(), 0);
        assert_eq!(arena.active_pages(), 0);
        assert_eq!(arena.active_chunks(), 0);
        assert_eq!(
            arena.prepare_swap_remove(0).err(),
            Some(ArenaError::RowOutOfBounds)
        );
        drop(arena);
        assert_eq!(quota.live(), 0);
        assert_eq!(
            PageArena::try_new(&quota, usize::MAX, 4, 2, &[]).err(),
            Some(ArenaError::Capacity),
        );
    }
    #[test]
    fn deep_radix_paths_and_generation_reuse() {
        for (max_pages, expected_depth) in [(65usize, 2usize), (4097, 3), (262145, 4)] {
            let quota = Quota::new(100_000_000);
            let (mut numbers, mut texts) = input(130);
            let saved_numbers = numbers.clone();
            let saved_texts = texts.clone();
            let mut arena = build(&quota, 8, max_pages, 12, &numbers, &texts);
            assert_eq!(arena.tree_depth(), expected_depth);
            let pinned = arena.pin_current();
            for step in 0..100 {
                let at = (step * 13 + 17) % numbers.len();
                let pending = arena.prepare_swap_remove(at).unwrap();
                assert!(pending.copied().copied_directory_nodes <= 2 * expected_depth);
                let before = quota.attempts();
                let new_id = pending.commit();
                assert_eq!(quota.attempts(), before);
                numbers.swap_remove(at);
                texts.swap_remove(at);
                equals(&arena, new_id, &numbers, &texts);
                if step % 17 == 0 {
                    equals(&arena, pinned, &saved_numbers, &saved_texts);
                }
            }
            arena.unpin(pinned).unwrap();
            assert_eq!(arena.active_revisions(), 1);
            drop(arena);
            assert_eq!(quota.live(), 0);
        }
    }

    #[test]
    fn multilevel_two_branch_fault_injection_is_atomic() {
        let quota = Quota::new(50_000_000);
        let (nums, texts) = input(4097 * 8);
        let mut arena = build(&quota, 8, 10000, 6, &nums, &texts);
        assert_eq!(arena.tree_depth(), 3);
        let history = arena.pin_current();
        quota.fail_on_attempt(0);
        let pending = arena.prepare_swap_remove(1).unwrap();
        assert_eq!(pending.copied().copied_directory_chunks, 2);
        assert!(pending.copied().copied_directory_nodes <= 6);
        drop(pending);
        let attempts = quota.attempts();
        assert!(attempts >= 4);
        for denied in 1..=attempts {
            quota.fail_on_attempt(denied);
            let live = quota.live();
            let root = arena.current();
            let nodes = arena.active_nodes();
            assert!(
                matches!(arena.prepare_swap_remove(1), Err(ArenaError::Memory)),
                "{denied}/{attempts}"
            );
            assert_eq!(arena.current(), root);
            assert_eq!(arena.active_nodes(), nodes);
            assert_eq!(quota.live(), live);
        }
        quota.fail_on_attempt(attempts + 1);
        let pending = arena.prepare_swap_remove(1).unwrap();
        let before = quota.attempts();
        let updated = pending.commit();
        assert_eq!(quota.attempts(), before);
        assert_eq!(
            arena.at(updated, 1).unwrap().number,
            nums.last().copied().unwrap()
        );
        equals(&arena, history, &nums, &texts);
        arena.unpin(history).unwrap();
        drop(arena);
        assert_eq!(quota.live(), 0);
    }

    #[test]
    fn terminal_deletion_uses_preallocated_nodes_without_new_quota_attempts() {
        let quota = Quota::new(4_000_000);
        let (mut numbers, mut strings) = input(128);
        let mut arena = build(&quota, 1, 260, 5, &numbers, &strings);
        let historical = arena.pin_current();
        quota.fail_on_attempt(1);
        for _ in 0..48 {
            let tail = numbers.len() - 1;
            let previous_attempts = quota.attempts();
            let pending = arena.prepare_swap_remove(tail).unwrap();
            assert_eq!(quota.attempts(), previous_attempts);
            let after = pending.commit();
            assert_eq!(quota.attempts(), previous_attempts);
            numbers.pop();
            strings.pop();
            equals(&arena, after, &numbers, &strings);
        }
        arena.unpin(historical).unwrap();
        drop(arena);
        assert_eq!(quota.live(), 0);
    }

    #[test]
    fn two_page_preparation_allocates_only_payloads_and_restores_scratch() {
        let quota = Quota::new(8_000_000);
        let (numbers, strings) = input(500);
        let mut arena = build(&quota, 8, 140, 8, &numbers, &strings);
        let historical = arena.pin_current();
        quota.fail_on_attempt(0);
        let budget = quota.live();
        let previous_head = arena.current();
        let pending = arena.prepare_swap_remove(17).unwrap();
        assert_eq!(pending.copied().copied_pages, 2);
        assert_eq!(quota.attempts(), 6);
        drop(pending);
        assert_eq!(quota.live(), budget);
        assert_eq!(arena.current(), previous_head);
        quota.fail_on_attempt(7);
        let pending = arena.prepare_swap_remove(17).unwrap();
        let before_commit = quota.attempts();
        assert_eq!(before_commit, 6);
        let updated = pending.commit();
        assert_eq!(quota.attempts(), before_commit);
        assert_eq!(arena.at(updated, 17).unwrap().number, numbers[499]);
        equals(&arena, historical, &numbers, &strings);
        arena.unpin(historical).unwrap();
        drop(arena);
        assert_eq!(quota.live(), 0);
    }

    #[test]
    fn tiny_leaf_root_stays_single_node() {
        let quota = Quota::new(5_000_000);
        let (mut nums, mut texts) = input(120);
        let mut arena = build(&quota, 32, 50, 5, &nums, &texts);
        assert_eq!(arena.tree_depth(), 1);
        assert_eq!(arena.active_nodes(), 1);
        for step in 0..110 {
            let at = (step * 7 + 9) % nums.len();
            arena.prepare_swap_remove(at).unwrap().commit();
            nums.swap_remove(at);
            texts.swap_remove(at);
            assert!(arena.active_nodes() <= 1);
            equals(&arena, arena.current(), &nums, &texts);
        }
        drop(arena);
        assert_eq!(quota.live(), 0);
    }
}
