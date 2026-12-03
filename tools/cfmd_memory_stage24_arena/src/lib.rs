//! Bounded, safe, fallible COW page arena for I64+Text rows.
//! Independent R&D, not integrated with production CFMD structures.

use cfmd_memory_stage23_admission::Quota;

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
            .expect("all stored bytes originate from validated str values");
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
    for index in 0..len {
        total = total
            .checked_add(reader(index).text.len())
            .ok_or(ArenaError::Capacity)?;
    }
    let mut numbers = Vec::new_in(quota);
    let mut spans = Vec::new_in(quota);
    let mut text = Vec::new_in(quota);
    reserve(&mut numbers, len)?;
    reserve(&mut spans, len)?;
    reserve(&mut text, total)?;
    for index in 0..len {
        let row = reader(index);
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
}

struct Revision<'q> {
    page_ids: Vec<usize, &'q Quota>,
    rows: usize,
    pins: usize,
}

struct RevisionSlot<'q> {
    generation: u64,
    revision: Option<Revision<'q>>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CopyWork {
    pub copied_rows: usize,
    pub copied_text_bytes: usize,
    pub copied_pages: usize,
}

pub struct PageArena<'q> {
    quota: &'q Quota,
    page_size: usize,
    pages: Vec<PageSlot<'q>, &'q Quota>,
    versions: Vec<RevisionSlot<'q>, &'q Quota>,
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
        let mut pages = Vec::new_in(quota);
        reserve(&mut pages, max_pages)?;
        pages.resize_with(max_pages, || PageSlot {
            page: None,
            references: 0,
        });
        let mut versions = Vec::new_in(quota);
        reserve(&mut versions, max_revisions)?;
        versions.resize_with(max_revisions, || RevisionSlot {
            generation: 0,
            revision: None,
        });
        let mut page_ids = Vec::new_in(quota);
        reserve(&mut page_ids, page_count)?;
        for (idx, chunk) in input.chunks(page_size).enumerate() {
            let page = build_page(quota, chunk.len(), |i| chunk[i])?;
            pages[idx] = PageSlot {
                page: Some(page),
                references: 1,
            };
            page_ids.push(idx);
        }
        versions[0].revision = Some(Revision {
            page_ids,
            rows: input.len(),
            pins: 0,
        });
        Ok(Self {
            quota,
            page_size,
            pages,
            versions,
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
        self.pages[id]
            .page
            .as_ref()
            .expect("referenced page must exist")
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
        let slot = rev.page_ids[row / self.page_size];
        Ok(self.page(slot).row(row % self.page_size))
    }

    /// Retains the current immutable version in O(1), without heap allocations.
    pub fn pin_current(&mut self) -> RevisionId {
        let id = self.head;
        self.versions[id.slot].revision.as_mut().unwrap().pins += 1;
        id
    }

    /// Releases one previously acquired pin; generations reject stale handles.
    pub fn unpin(&mut self, id: RevisionId) -> Result<(), ArenaError> {
        let rev = self.revision(id)?;
        if rev.pins == 0 {
            return Err(ArenaError::InvalidRevision);
        }
        self.versions[id.slot].revision.as_mut().unwrap().pins -= 1;
        if id != self.head && self.revision(id)?.pins == 0 {
            self.discard_revision(id.slot);
        }
        Ok(())
    }

    fn discard_revision(&mut self, slot: usize) {
        let revision = self.versions[slot].revision.take().unwrap();
        for &page_id in &revision.page_ids {
            let page = &mut self.pages[page_id];
            page.references -= 1;
            if page.references == 0 {
                page.page = None;
            }
        }
        self.versions[slot].generation = self.versions[slot]
            .generation
            .checked_add(1)
            .expect("revision generations must not wrap");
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

    /// Fallible phase. Neither the arena nor its published head is modified.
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
        let mut new_map = Vec::new_in(self.quota);
        reserve(&mut new_map, old.page_ids.len())?;
        new_map.extend_from_slice(&old.page_ids);
        let mut staged: [Option<Page<'q>>; 2] = [None, None];
        let mut slots: [Option<usize>; 2] = [None, None];
        let mut work = CopyWork::default();
        let target_source = self.page(old.page_ids[target_page]);
        let last_source = self.page(old.page_ids[last_page]);
        let last_row = last_source.row(last_offset);
        let mut num_new_pages = 0;
        if target_page == last_page {
            if target_source.len() == 1 {
                new_map.pop();
            } else {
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
            if last_offset == 0 {
                new_map.pop();
            } else {
                let p = build_page(self.quota, last_source.len() - 1, |i| last_source.row(i))?;
                work.copied_rows += p.len();
                work.copied_text_bytes += p.text.len();
                work.copied_pages += 1;
                staged[1] = Some(p);
                num_new_pages = 2;
            }
        }
        for (i, slot) in self.pages.iter().enumerate() {
            if slot.page.is_none() && slots[..num_new_pages].iter().all(|s| *s != Some(i)) {
                if let Some(empty) = slots[..num_new_pages].iter_mut().find(|s| s.is_none()) {
                    *empty = Some(i);
                }
                if slots[..num_new_pages].iter().all(Option::is_some) {
                    break;
                }
            }
        }
        if slots[..num_new_pages].iter().any(Option::is_none) {
            return Err(ArenaError::Capacity);
        }
        if staged[0].is_some() {
            new_map[target_page] = slots[0].unwrap();
        }
        if staged[1].is_some() {
            new_map[last_page] = slots[1].unwrap();
        }
        let version_slot = self
            .versions
            .iter()
            .position(|v| v.revision.is_none())
            .ok_or(ArenaError::Capacity)?;
        Ok(PreparedDelete {
            arena: self,
            new_map,
            staged,
            slots,
            version_slot,
            new_rows: old_len - 1,
            work,
        })
    }
}

#[must_use = "dropping a prepared deletion aborts the change"]
pub struct PreparedDelete<'a, 'q> {
    arena: &'a mut PageArena<'q>,
    new_map: Vec<usize, &'q Quota>,
    staged: [Option<Page<'q>>; 2],
    slots: [Option<usize>; 2],
    version_slot: usize,
    new_rows: usize,
    work: CopyWork,
}

impl PreparedDelete<'_, '_> {
    pub fn copied(&self) -> CopyWork {
        self.work
    }

    /// Only preallocated slot writes and ownership transfers. No allocator requests.
    pub fn commit(mut self) -> RevisionId {
        for index in 0..2 {
            if let Some(slot) = self.slots[index] {
                let page = self.staged[index].take().unwrap();
                self.arena.pages[slot] = PageSlot {
                    page: Some(page),
                    references: 0,
                };
            }
        }
        let map = std::mem::replace(&mut self.new_map, Vec::new_in(self.arena.quota));
        for &page in &map {
            self.arena.pages[page].references += 1;
        }
        let version = self.version_slot;
        let new_id = RevisionId {
            slot: version,
            generation: self.arena.versions[version].generation,
        };
        self.arena.versions[version].revision = Some(Revision {
            page_ids: map,
            rows: self.new_rows,
            pins: 0,
        });
        let old_id = self.arena.head;
        self.arena.head = new_id;
        if self.arena.revision(old_id).unwrap().pins == 0 {
            self.arena.discard_revision(old_id.slot);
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
}
