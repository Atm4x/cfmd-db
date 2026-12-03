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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColumnKind {
    Number,
    Text,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellRef<'a> {
    Number(i64),
    Text(&'a str),
}

#[derive(Clone, Copy)]
struct Span {
    offset: usize,
    len: usize,
}

enum Page<'q> {
    Number(Vec<i64, &'q Quota>),
    Text {
        spans: Vec<Span, &'q Quota>,
        bytes: Vec<u8, &'q Quota>,
    },
}

impl Page<'_> {
    fn len(&self) -> usize {
        match self {
            Self::Number(values) => values.len(),
            Self::Text { spans, .. } => spans.len(),
        }
    }
    fn cell(&self, at: usize) -> CellRef<'_> {
        match self {
            Self::Number(values) => CellRef::Number(values[at]),
            Self::Text { spans, bytes } => {
                let span = spans[at];
                CellRef::Text(
                    std::str::from_utf8(&bytes[span.offset..span.offset + span.len])
                        .expect("valid UTF-8 came from str input"),
                )
            }
        }
    }
    fn text_bytes(&self) -> usize {
        match self {
            Self::Number(_) => 0,
            Self::Text { bytes, .. } => bytes.len(),
        }
    }
}

fn build_page<'q, 'r>(
    quota: &'q Quota,
    kind: ColumnKind,
    len: usize,
    reader: impl Fn(usize) -> CellRef<'r>,
) -> Result<Page<'q>, ArenaError> {
    match kind {
        ColumnKind::Number => {
            let mut values = Vec::new_in(quota);
            reserve(&mut values, len)?;
            for i in 0..len {
                let CellRef::Number(value) = reader(i) else {
                    return Err(ArenaError::InvalidShape);
                };
                values.push(value);
            }
            Ok(Page::Number(values))
        }
        ColumnKind::Text => {
            let mut total = 0usize;
            for i in 0..len {
                let CellRef::Text(text) = reader(i) else {
                    return Err(ArenaError::InvalidShape);
                };
                total = total.checked_add(text.len()).ok_or(ArenaError::Capacity)?;
            }
            let mut spans = Vec::new_in(quota);
            let mut bytes = Vec::new_in(quota);
            reserve(&mut spans, len)?;
            reserve(&mut bytes, total)?;
            for i in 0..len {
                let CellRef::Text(value) = reader(i) else {
                    unreachable!()
                };
                spans.push(Span {
                    offset: bytes.len(),
                    len: value.len(),
                });
                bytes.extend_from_slice(value.as_bytes());
            }
            Ok(Page::Text { spans, bytes })
        }
    }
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
    kind: ColumnKind,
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
        kind: ColumnKind,
        input: &[CellRef<'_>],
    ) -> Result<Self, ArenaError> {
        Self::try_new_with_reader(
            quota,
            page_size,
            max_pages,
            max_revisions,
            kind,
            input.len(),
            |i| input[i],
        )
    }

    pub fn try_new_with_reader<'r>(
        quota: &'q Quota,
        page_size: usize,
        max_pages: usize,
        max_revisions: usize,
        kind: ColumnKind,
        len: usize,
        reader: impl Fn(usize) -> CellRef<'r>,
    ) -> Result<Self, ArenaError> {
        if page_size == 0 || max_revisions < 2 {
            return Err(ArenaError::InvalidShape);
        }
        let _ = page_size
            .checked_mul(DIRECTORY_FANOUT)
            .ok_or(ArenaError::Capacity)?;
        let page_count = len.div_ceil(page_size);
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
        for i in 0..page_count {
            let start = i * page_size;
            let count = (len - start).min(page_size);
            pages[i].page = Some(build_page(quota, kind, count, |j| reader(start + j))?);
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
            kind,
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
            rows: len,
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
    pub fn at(&self, id: RevisionId, row: usize) -> Result<CellRef<'_>, ArenaError> {
        let rev = self.revision(id)?;
        if row >= rev.rows {
            return Err(ArenaError::RowOutOfBounds);
        }
        Ok(self
            .page(self.resolve_page(rev, row / self.page_size))
            .cell(row % self.page_size))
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
        let last_row = last_source.cell(last_offset);
        let mut staged: [Option<Page<'q>>; 2] = [None, None];
        let mut work = CopyWork::default();
        let new_pages;
        if target_page == last_page {
            if source.len() > 1 {
                let page = build_page(self.quota, self.kind, source.len() - 1, |i| {
                    if i == target_offset {
                        last_row
                    } else {
                        source.cell(i)
                    }
                })?;
                work.copied_rows += page.len();
                work.copied_text_bytes += page.text_bytes();
                work.copied_pages += 1;
                staged[0] = Some(page);
                new_pages = 1;
            } else {
                new_pages = 0;
            }
        } else {
            let page = build_page(self.quota, self.kind, source.len(), |i| {
                if i == target_offset {
                    last_row
                } else {
                    source.cell(i)
                }
            })?;
            work.copied_rows += page.len();
            work.copied_text_bytes += page.text_bytes();
            work.copied_pages += 1;
            staged[0] = Some(page);
            if last_offset > 0 {
                let page = build_page(self.quota, self.kind, last_source.len() - 1, |i| {
                    last_source.cell(i)
                })?;
                work.copied_rows += page.len();
                work.copied_text_bytes += page.text_bytes();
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
mod typed_tests {
    use super::*;

    #[test]
    fn rejects_mismatched_payload_without_retained_allocations() {
        let quota = Quota::new(1_000_000);
        let numbers = [CellRef::Number(4), CellRef::Text("unexpected")];
        assert!(matches!(
            PageArena::try_new(&quota, 4, 8, 4, ColumnKind::Number, &numbers),
            Err(ArenaError::InvalidShape)
        ));
        assert_eq!(quota.live(), 0);
        assert!(matches!(
            PageArena::try_new(&quota, 4, 8, 4, ColumnKind::Text, &numbers),
            Err(ArenaError::InvalidShape)
        ));
        assert_eq!(quota.live(), 0);
    }

    #[test]
    fn typed_cow_pages_preserve_historical_unicode_and_numbers() {
        for page_size in [1, 8, 32, 256] {
            let q = Quota::new(8_000_000);
            let a: Vec<_> = (0..315).map(|i| i as i64 * 37 - 19).collect();
            let b: Vec<_> = (0..315)
                .map(|i| format!("λ中文{i}-{}", "z".repeat(i % 71)))
                .collect();
            let mut numbers = PageArena::try_new_with_reader(
                &q,
                page_size,
                600,
                5,
                ColumnKind::Number,
                a.len(),
                |i| CellRef::Number(a[i]),
            )
            .unwrap();
            let mut texts = PageArena::try_new_with_reader(
                &q,
                page_size,
                600,
                5,
                ColumnKind::Text,
                b.len(),
                |i| CellRef::Text(&b[i]),
            )
            .unwrap();
            let old_n = numbers.pin_current();
            let old_t = texts.pin_current();
            let mut current_a = a.clone();
            let mut current_b = b.clone();
            for i in 0..210 {
                let at = (i * 71 + 23) % current_a.len();
                let n = numbers.prepare_swap_remove(at).unwrap();
                let t = texts.prepare_swap_remove(at).unwrap();
                assert_eq!(n.copied().copied_text_bytes, 0);
                n.commit();
                t.commit();
                current_a.swap_remove(at);
                current_b.swap_remove(at);
                for idx in [0, at.min(current_a.len() - 1), current_a.len() - 1] {
                    assert_eq!(
                        numbers.at(numbers.current(), idx).unwrap(),
                        CellRef::Number(current_a[idx])
                    );
                    assert_eq!(
                        texts.at(texts.current(), idx).unwrap(),
                        CellRef::Text(&current_b[idx])
                    );
                }
            }
            for idx in [0, 151, 314] {
                assert_eq!(numbers.at(old_n, idx).unwrap(), CellRef::Number(a[idx]));
                assert_eq!(texts.at(old_t, idx).unwrap(), CellRef::Text(&b[idx]));
            }
            numbers.unpin(old_n).unwrap();
            texts.unpin(old_t).unwrap();
            drop(numbers);
            drop(texts);
            assert_eq!(q.live(), 0);
        }
    }

    #[test]
    fn valid_empty_columns_and_invalid_rows() {
        let q = Quota::new(2_000_000);
        let mut numbers =
            PageArena::try_new_with_reader(&q, 32, 4, 3, ColumnKind::Number, 0, |_| unreachable!())
                .unwrap();
        assert_eq!(numbers.rows(), 0);
        assert!(matches!(
            numbers.prepare_swap_remove(0),
            Err(ArenaError::RowOutOfBounds)
        ));
        assert_eq!(numbers.active_pages(), 0);
        drop(numbers);
        assert_eq!(q.live(), 0);
    }
}
