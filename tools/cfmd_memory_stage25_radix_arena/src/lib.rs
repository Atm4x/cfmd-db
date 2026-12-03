//! Quota-backed bounded two-level COW page directory with allocation-free free lists.
//! Independent Rust 1.100 R&D. Not the production CFMD storage engine.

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

struct DirectoryChunk<'q> {
    page_ids: Vec<usize, &'q Quota>,
}

struct ChunkSlot<'q> {
    chunk: Option<DirectoryChunk<'q>>,
    references: usize,
    next_free: Option<usize>,
}

struct Revision<'q> {
    chunk_ids: Vec<usize, &'q Quota>,
    rows: usize,
    pins: usize,
}

struct RevisionSlot<'q> {
    generation: u64,
    revision: Option<Revision<'q>>,
    next_free: Option<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CopyWork {
    pub copied_rows: usize,
    pub copied_text_bytes: usize,
    pub copied_pages: usize,
    pub copied_directory_entries: usize,
    pub copied_directory_chunks: usize,
}

pub struct PageArena<'q> {
    quota: &'q Quota,
    page_size: usize,
    pages: Vec<PageSlot<'q>, &'q Quota>,
    chunks: Vec<ChunkSlot<'q>, &'q Quota>,
    versions: Vec<RevisionSlot<'q>, &'q Quota>,
    free_pages: Option<usize>,
    free_chunks: Option<usize>,
    free_versions: Option<usize>,
    head: RevisionId,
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
        let page_count = input.len().div_ceil(page_size);
        if page_count > max_pages {
            return Err(ArenaError::Capacity);
        }
        let chunk_count = page_count.div_ceil(DIRECTORY_FANOUT);
        let block_rows = page_size
            .checked_mul(DIRECTORY_FANOUT)
            .ok_or(ArenaError::Capacity)?;
        let max_chunks = max_pages
            .div_ceil(DIRECTORY_FANOUT)
            .checked_add(max_revisions.checked_mul(2).ok_or(ArenaError::Capacity)?)
            .and_then(|n| n.checked_add(8))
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
        let mut chunks = Vec::new_in(quota);
        reserve(&mut chunks, max_chunks)?;
        for i in 0..max_chunks {
            chunks.push(ChunkSlot {
                chunk: None,
                references: 0,
                next_free: (i + 1 < max_chunks).then_some(i + 1),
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
        let mut directory = Vec::new_in(quota);
        reserve(&mut directory, chunk_count)?;
        for (chunk_index, chunk_rows) in input.chunks(block_rows).enumerate() {
            let mut ids = Vec::new_in(quota);
            reserve(&mut ids, chunk_rows.len().div_ceil(page_size))?;
            for rows in chunk_rows.chunks(page_size) {
                let page_id = chunk_index * DIRECTORY_FANOUT + ids.len();
                pages[page_id].page = Some(build_page(quota, rows.len(), |i| rows[i])?);
                pages[page_id].references = 1;
                pages[page_id].next_free = None;
                ids.push(page_id);
            }
            chunks[chunk_index].chunk = Some(DirectoryChunk { page_ids: ids });
            chunks[chunk_index].references = 1;
            chunks[chunk_index].next_free = None;
            directory.push(chunk_index);
        }
        versions[0].revision = Some(Revision {
            chunk_ids: directory,
            rows: input.len(),
            pins: 0,
        });
        versions[0].next_free = None;
        Ok(Self {
            quota,
            page_size,
            pages,
            chunks,
            versions,
            free_pages: (page_count < max_pages).then_some(page_count),
            free_chunks: (chunk_count < max_chunks).then_some(chunk_count),
            free_versions: Some(1),
            head: RevisionId {
                slot: 0,
                generation: 0,
            },
        })
    }

    fn revision(&self, id: RevisionId) -> Result<&Revision<'q>, ArenaError> {
        let slot = self
            .versions
            .get(id.slot)
            .ok_or(ArenaError::InvalidRevision)?;
        if slot.generation != id.generation {
            return Err(ArenaError::InvalidRevision);
        }
        slot.revision.as_ref().ok_or(ArenaError::InvalidRevision)
    }

    fn page(&self, id: usize) -> &Page<'q> {
        self.pages[id].page.as_ref().expect("live directory page")
    }

    fn directory_chunk(&self, chunk: usize) -> &DirectoryChunk<'q> {
        self.chunks[chunk]
            .chunk
            .as_ref()
            .expect("live directory chunk")
    }

    fn resolve_page(&self, rev: &Revision<'q>, index: usize) -> usize {
        self.directory_chunk(rev.chunk_ids[index / DIRECTORY_FANOUT])
            .page_ids[index % DIRECTORY_FANOUT]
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

    fn release_page(&mut self, page_id: usize) {
        let slot = &mut self.pages[page_id];
        slot.references -= 1;
        if slot.references == 0 {
            slot.page = None;
            slot.next_free = self.free_pages;
            self.free_pages = Some(page_id);
        }
    }

    fn release_chunk(&mut self, chunk_id: usize) {
        self.chunks[chunk_id].references -= 1;
        if self.chunks[chunk_id].references == 0 {
            let chunk = self.chunks[chunk_id].chunk.take().unwrap();
            for &page_id in &chunk.page_ids {
                self.release_page(page_id);
            }
            self.chunks[chunk_id].next_free = self.free_chunks;
            self.free_chunks = Some(chunk_id);
        }
    }

    fn discard_revision(&mut self, slot: usize) {
        let revision = self.versions[slot].revision.take().unwrap();
        for &chunk in &revision.chunk_ids {
            self.release_chunk(chunk);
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
            .filter(|v| v.revision.is_some())
            .count()
    }
    pub fn active_chunks(&self) -> usize {
        self.chunks.iter().filter(|c| c.chunk.is_some()).count()
    }

    fn preview_page_slots(&self, amount: usize) -> Result<[Option<usize>; 2], ArenaError> {
        let mut out = [None, None];
        let mut next = self.free_pages;
        for slot in out.iter_mut().take(amount) {
            let index = next.ok_or(ArenaError::Capacity)?;
            *slot = Some(index);
            next = self.pages[index].next_free;
        }
        Ok(out)
    }

    fn preview_chunk_slots(&self, amount: usize) -> Result<[Option<usize>; 2], ArenaError> {
        let mut out = [None, None];
        let mut next = self.free_chunks;
        for slot in out.iter_mut().take(amount) {
            let index = next.ok_or(ArenaError::Capacity)?;
            *slot = Some(index);
            next = self.chunks[index].next_free;
        }
        Ok(out)
    }

    pub fn prepare_swap_remove(&mut self, at: usize) -> Result<PreparedDelete<'_, 'q>, ArenaError> {
        let old = self.revision(self.head)?;
        if at >= old.rows {
            return Err(ArenaError::RowOutOfBounds);
        }
        let old_len = old.rows;
        let last = old_len - 1;
        let target_page = at / self.page_size;
        let last_page = last / self.page_size;
        let target_offset = at % self.page_size;
        let last_offset = last % self.page_size;
        let target_chunk = target_page / DIRECTORY_FANOUT;
        let last_chunk = last_page / DIRECTORY_FANOUT;
        let last_chunk_len = self
            .directory_chunk(old.chunk_ids[last_chunk])
            .page_ids
            .len();
        let target_source = self.page(self.resolve_page(old, target_page));
        let last_source = self.page(self.resolve_page(old, last_page));
        let last_row = last_source.row(last_offset);
        let mut staged: [Option<Page<'q>>; 2] = [None, None];
        let mut work = CopyWork::default();
        let mut num_new_pages = 0;
        if target_page == last_page {
            if target_source.len() > 1 {
                let p = build_page(self.quota, target_source.len() - 1, |i| {
                    if i == target_offset {
                        last_row
                    } else {
                        target_source.row(i)
                    }
                })?;
                work.copied_rows += p.len();
                work.copied_text_bytes += p.text.len();
                work.copied_pages += 1;
                staged[0] = Some(p);
                num_new_pages = 1;
            }
        } else {
            let p = build_page(self.quota, target_source.len(), |i| {
                if i == target_offset {
                    last_row
                } else {
                    target_source.row(i)
                }
            })?;
            work.copied_rows += p.len();
            work.copied_text_bytes += p.text.len();
            work.copied_pages += 1;
            staged[0] = Some(p);
            num_new_pages = 1;
            if last_offset > 0 {
                let p = build_page(self.quota, last_source.len() - 1, |i| last_source.row(i))?;
                work.copied_rows += p.len();
                work.copied_text_bytes += p.text.len();
                work.copied_pages += 1;
                staged[1] = Some(p);
                num_new_pages = 2;
            }
        }
        let page_slots = self.preview_page_slots(num_new_pages)?;
        let mut new_root = Vec::new_in(self.quota);
        reserve(&mut new_root, old.chunk_ids.len())?;
        new_root.extend_from_slice(&old.chunk_ids);
        work.copied_directory_entries += old.chunk_ids.len();

        let mut staged_chunks: [Option<DirectoryChunk<'q>>; 2] = [None, None];
        let mut chunk_targets = [None, None];
        let mut chunk_count = 0;
        let removing_last_page = last_offset == 0;
        let remove_whole_last_chunk = removing_last_page && last_chunk_len == 1;
        for directory_index in [target_chunk, last_chunk] {
            if chunk_targets[..chunk_count].contains(&Some(directory_index)) {
                continue;
            }
            let change_target = staged[0].is_some() && directory_index == target_chunk;
            let change_last = directory_index == last_chunk
                && (staged[1].is_some() || (removing_last_page && !remove_whole_last_chunk));
            if !change_target && !change_last {
                continue;
            }
            let old_chunk = self.directory_chunk(old.chunk_ids[directory_index]);
            let mut ids = Vec::new_in(self.quota);
            reserve(&mut ids, old_chunk.page_ids.len())?;
            ids.extend_from_slice(&old_chunk.page_ids);
            work.copied_directory_entries += ids.len();
            work.copied_directory_chunks += 1;
            if change_target {
                ids[target_page % DIRECTORY_FANOUT] = page_slots[0].unwrap();
            }
            if change_last {
                if removing_last_page {
                    ids.pop();
                } else {
                    ids[last_page % DIRECTORY_FANOUT] = page_slots[1].unwrap();
                }
            }
            staged_chunks[chunk_count] = Some(DirectoryChunk { page_ids: ids });
            chunk_targets[chunk_count] = Some(directory_index);
            chunk_count += 1;
        }
        let chunk_slots = self.preview_chunk_slots(chunk_count)?;
        for n in 0..chunk_count {
            new_root[chunk_targets[n].unwrap()] = chunk_slots[n].unwrap();
        }
        if remove_whole_last_chunk {
            new_root.pop();
        }
        let version_slot = self.free_versions.ok_or(ArenaError::Capacity)?;
        Ok(PreparedDelete {
            arena: self,
            new_root,
            staged_pages: staged,
            page_slots,
            staged_chunks,
            chunk_slots,
            version_slot,
            new_rows: old_len - 1,
            work,
        })
    }
}

#[must_use = "dropping a prepared deletion aborts the change"]
pub struct PreparedDelete<'a, 'q> {
    arena: &'a mut PageArena<'q>,
    new_root: Vec<usize, &'q Quota>,
    staged_pages: [Option<Page<'q>>; 2],
    page_slots: [Option<usize>; 2],
    staged_chunks: [Option<DirectoryChunk<'q>>; 2],
    chunk_slots: [Option<usize>; 2],
    version_slot: usize,
    new_rows: usize,
    work: CopyWork,
}

impl PreparedDelete<'_, '_> {
    pub fn copied(&self) -> CopyWork {
        self.work
    }

    pub fn commit(mut self) -> RevisionId {
        for n in 0..2 {
            if let Some(slot_id) = self.page_slots[n] {
                assert_eq!(self.arena.free_pages, Some(slot_id));
                self.arena.free_pages = self.arena.pages[slot_id].next_free;
                self.arena.pages[slot_id].next_free = None;
                self.arena.pages[slot_id].page = self.staged_pages[n].take();
                self.arena.pages[slot_id].references = 0;
            }
        }
        for n in 0..2 {
            if let Some(slot_id) = self.chunk_slots[n] {
                assert_eq!(self.arena.free_chunks, Some(slot_id));
                self.arena.free_chunks = self.arena.chunks[slot_id].next_free;
                self.arena.chunks[slot_id].next_free = None;
                let chunk = self.staged_chunks[n].take().unwrap();
                for &page_id in &chunk.page_ids {
                    self.arena.pages[page_id].references += 1;
                }
                self.arena.chunks[slot_id].chunk = Some(chunk);
                self.arena.chunks[slot_id].references = 0;
            }
        }
        let directory = std::mem::replace(&mut self.new_root, Vec::new_in(self.arena.quota));
        for &chunk in &directory {
            self.arena.chunks[chunk].references += 1;
        }
        assert_eq!(self.arena.free_versions, Some(self.version_slot));
        self.arena.free_versions = self.arena.versions[self.version_slot].next_free;
        let new_id = RevisionId {
            slot: self.version_slot,
            generation: self.arena.versions[self.version_slot].generation,
        };
        self.arena.versions[self.version_slot].next_free = None;
        self.arena.versions[self.version_slot].revision = Some(Revision {
            chunk_ids: directory,
            rows: self.new_rows,
            pins: 0,
        });
        let old = self.arena.head;
        self.arena.head = new_id;
        if self.arena.revision(old).unwrap().pins == 0 {
            self.arena.discard_revision(old.slot);
        }
        new_id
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
        assert!(allocations >= 8, "{allocations}");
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
}
