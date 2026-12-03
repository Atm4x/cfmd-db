//! Isolated Rust 1.100 experiment: two independent COW physical histories, one atomic revision root.

use cfmd_memory_stage23_admission::Quota;
use cfmd_memory_stage29_typed_arena as column;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Memory,
    Capacity,
    Shape,
    RowOutOfBounds,
    InvalidRevision,
}

impl From<column::ArenaError> for Error {
    fn from(error: column::ArenaError) -> Self {
        match error {
            column::ArenaError::Memory => Self::Memory,
            column::ArenaError::Capacity => Self::Capacity,
            column::ArenaError::InvalidShape => Self::Shape,
            column::ArenaError::RowOutOfBounds => Self::RowOutOfBounds,
            column::ArenaError::InvalidRevision => Self::InvalidRevision,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RevisionId {
    slot: usize,
    generation: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row<'a> {
    pub number: i64,
    pub text: &'a str,
}

struct Version {
    number: column::RevisionId,
    text: column::RevisionId,
    pins: usize,
}

struct VersionSlot {
    generation: u64,
    version: Option<Version>,
    next_free: Option<usize>,
}

pub struct Table<'q> {
    numbers: column::PageArena<'q>,
    text: column::PageArena<'q>,
    versions: Vec<VersionSlot, &'q Quota>,
    head: RevisionId,
    free: Option<usize>,
}

impl<'q> Table<'q> {
    pub fn try_new(
        quota: &'q Quota,
        page_size: usize,
        max_pages: usize,
        max_versions: usize,
        numbers: &[i64],
        texts: &[&str],
    ) -> Result<Self, Error> {
        if numbers.len() != texts.len() || max_versions < 2 {
            return Err(Error::Shape);
        }
        let numbers = column::PageArena::try_new_with_reader(
            quota,
            page_size,
            max_pages,
            max_versions,
            column::ColumnKind::Number,
            numbers.len(),
            |i| column::CellRef::Number(numbers[i]),
        )?;
        let text = column::PageArena::try_new_with_reader(
            quota,
            page_size,
            max_pages,
            max_versions,
            column::ColumnKind::Text,
            texts.len(),
            |i| column::CellRef::Text(texts[i]),
        )?;
        let mut versions = Vec::new_in(quota);
        versions
            .try_reserve_exact(max_versions)
            .map_err(|_| Error::Memory)?;
        for i in 0..max_versions {
            versions.push(VersionSlot {
                generation: 0,
                version: None,
                next_free: (i + 1 < max_versions).then_some(i + 1),
            });
        }
        versions[0].version = Some(Version {
            number: numbers.current(),
            text: text.current(),
            pins: 0,
        });
        versions[0].next_free = None;
        Ok(Self {
            numbers,
            text,
            versions,
            head: RevisionId {
                slot: 0,
                generation: 0,
            },
            free: Some(1),
        })
    }

    fn version(&self, id: RevisionId) -> Result<&Version, Error> {
        let slot = self.versions.get(id.slot).ok_or(Error::InvalidRevision)?;
        if slot.generation != id.generation {
            return Err(Error::InvalidRevision);
        }
        slot.version.as_ref().ok_or(Error::InvalidRevision)
    }

    pub fn current(&self) -> RevisionId {
        self.head
    }
    pub fn rows(&self) -> usize {
        self.numbers.rows()
    }
    pub fn at(&self, id: RevisionId, row: usize) -> Result<Row<'_>, Error> {
        let version = self.version(id)?;
        let column::CellRef::Number(number) = self.numbers.at(version.number, row)? else {
            unreachable!("numeric tree must only contain numeric pages")
        };
        let column::CellRef::Text(text) = self.text.at(version.text, row)? else {
            unreachable!("text tree must only contain text pages")
        };
        Ok(Row { number, text })
    }

    pub fn pin_current(&mut self) -> RevisionId {
        let id = self.head;
        self.numbers.pin_current();
        self.text.pin_current();
        self.versions[id.slot].version.as_mut().unwrap().pins += 1;
        id
    }
    pub fn unpin(&mut self, id: RevisionId) -> Result<(), Error> {
        let version = self.version(id)?;
        if version.pins == 0 {
            return Err(Error::InvalidRevision);
        }
        let (n, t) = (version.number, version.text);
        self.numbers.unpin(n)?;
        self.text.unpin(t)?;
        self.versions[id.slot].version.as_mut().unwrap().pins -= 1;
        if id != self.head && self.version(id)?.pins == 0 {
            self.release_version(id.slot);
        }
        Ok(())
    }
    fn release_version(&mut self, id: usize) {
        let slot = &mut self.versions[id];
        slot.version = None;
        slot.generation = slot
            .generation
            .checked_add(1)
            .expect("revision generation exhausted");
        slot.next_free = self.free;
        self.free = Some(id);
    }

    pub fn prepare_swap_remove(&mut self, row: usize) -> Result<PreparedDelete<'_, 'q>, Error> {
        if row >= self.rows() {
            return Err(Error::RowOutOfBounds);
        }
        let version_slot = self.free.ok_or(Error::Capacity)?;
        let numbers = self.numbers.prepare_swap_remove(row)?;
        let text = self.text.prepare_swap_remove(row)?;
        Ok(PreparedDelete {
            numbers,
            text,
            versions: &mut self.versions,
            head: &mut self.head,
            free: &mut self.free,
            version_slot,
        })
    }
}

#[must_use = "dropping a prepared deletion cancels both column changes"]
pub struct PreparedDelete<'a, 'q> {
    numbers: column::PreparedDelete<'a, 'q>,
    text: column::PreparedDelete<'a, 'q>,
    versions: &'a mut Vec<VersionSlot, &'q Quota>,
    head: &'a mut RevisionId,
    free: &'a mut Option<usize>,
    version_slot: usize,
}

impl PreparedDelete<'_, '_> {
    pub fn commit(self) -> RevisionId {
        let n = self.numbers.commit();
        let t = self.text.commit();
        let slot = &mut self.versions[self.version_slot];
        assert!(slot.version.is_none());
        assert_eq!(*self.free, Some(self.version_slot));
        *self.free = slot.next_free;
        slot.next_free = None;
        let id = RevisionId {
            slot: self.version_slot,
            generation: slot.generation,
        };
        slot.version = Some(Version {
            number: n,
            text: t,
            pins: 0,
        });
        let old = *self.head;
        *self.head = id;
        if self.versions[old.slot].version.as_ref().unwrap().pins == 0 {
            let slot = &mut self.versions[old.slot];
            slot.version = None;
            slot.generation = slot
                .generation
                .checked_add(1)
                .expect("revision generation exhausted");
            slot.next_free = *self.free;
            *self.free = Some(old.slot);
        }
        id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data(len: usize) -> (Vec<i64>, Vec<String>) {
        let a = (0..len).map(|i| (i as i64) * 17 - 5).collect();
        let b = (0..len)
            .map(|i| format!("λ-русский-{i}-{}", "q".repeat(i % 59)))
            .collect();
        (a, b)
    }
    fn construct<'q>(quota: &'q Quota, a: &[i64], b: &[String], page: usize) -> Table<'q> {
        let refs: Vec<_> = b.iter().map(String::as_str).collect();
        Table::try_new(quota, page, a.len().div_ceil(page) * 2 + 40, 12, a, &refs).unwrap()
    }
    fn check(table: &Table<'_>, a: &[i64], b: &[String]) {
        assert_eq!(table.rows(), a.len());
        for i in 0..a.len() {
            let row = table.at(table.current(), i).unwrap();
            assert_eq!(row.number, a[i]);
            assert_eq!(row.text, b[i]);
        }
    }

    #[test]
    fn multi_column_atomic_long_churn() {
        for page in [4, 8, 32, 256] {
            let (mut a, mut b) = data(1100);
            let qa = Quota::new(64_000_000);
            let mut table = construct(&qa, &a, &b, page);
            let initial = table.pin_current();
            for k in 0..380usize {
                let at = (k * 173 + k * k * 7 + 11) % a.len();
                if k % 9 == 0 {
                    let memory = qa.live();
                    drop(table.prepare_swap_remove(at).unwrap());
                    assert_eq!(memory, qa.live());
                }
                table.prepare_swap_remove(at).unwrap().commit();
                a.swap_remove(at);
                b.swap_remove(at);
                check(&table, &a, &b);
                if k % 11 == 0 {
                    assert_eq!(table.at(initial, 0).unwrap().number, -5);
                    assert_eq!(
                        table.at(initial, 1099).unwrap().text,
                        "λ-русский-1099-".to_string() + &"q".repeat(1099 % 59)
                    );
                }
            }
            table.unpin(initial).unwrap();
            assert_eq!(table.at(initial, 0), Err(Error::InvalidRevision));
            drop(table);
            assert_eq!(qa.live(), 0);
        }
    }

    #[test]
    fn every_injected_failure_is_atomic() {
        let (a, b) = data(96);
        let quota = Quota::new(20_000_000);
        let mut table = construct(&quota, &a, &b, 8);
        let pinned = table.pin_current();
        quota.fail_on_attempt(0);
        let baseline = quota.live();
        let op = table.prepare_swap_remove(17).unwrap();
        let attempts = quota.attempts();
        drop(op);
        assert_eq!(quota.live(), baseline);
        assert!(attempts > 5);
        for n in 1..=attempts {
            quota.fail_on_attempt(n);
            assert_eq!(
                table.prepare_swap_remove(17).err(),
                Some(Error::Memory),
                "attempt {n}"
            );
            assert_eq!(quota.live(), baseline);
            check(&table, &a, &b);
            assert_eq!(table.at(pinned, 17).unwrap().text, b[17]);
        }
        quota.fail_on_attempt(0);
        let op = table.prepare_swap_remove(17).unwrap();
        let before = quota.attempts();
        op.commit();
        assert_eq!(quota.attempts(), before);
        assert_eq!(table.rows(), 95);
        table.unpin(pinned).unwrap();
    }

    #[test]
    fn tiny_revision_pool_fails_before_mutation() {
        let (a, b) = data(20);
        let q = Quota::new(4_000_000);
        let refs: Vec<_> = b.iter().map(String::as_str).collect();
        let mut t = Table::try_new(&q, 4, 80, 2, &a, &refs).unwrap();
        let old = t.pin_current();
        let new = t.prepare_swap_remove(3).unwrap().commit();
        assert_eq!(t.rows(), 19);
        assert_eq!(t.prepare_swap_remove(4).err(), Some(Error::Capacity));
        assert_eq!(t.current(), new);
        t.unpin(old).unwrap();
        t.prepare_swap_remove(4).unwrap().commit();
        assert_eq!(t.rows(), 18);
    }

    #[test]
    fn invalid_shape_and_rows() {
        let q = Quota::new(2_000_000);
        assert!(matches!(
            Table::try_new(&q, 8, 32, 4, &[1], &[]),
            Err(Error::Shape)
        ));
        let (a, b) = data(15);
        let mut t = construct(&q, &a, &b, 8);
        assert_eq!(t.prepare_swap_remove(99).err(), Some(Error::RowOutOfBounds));
        assert_eq!(t.rows(), 15);
    }
}

#[cfg(test)]
mod additional_tests {
    use super::*;
    use cfmd_memory_stage25_radix_arena as baseline;
    use cfmd_memory_stage27_bounded_staging as old_column;

    #[test]
    fn multiple_pins_and_generation_reuse() {
        let q = Quota::new(10_000_000);
        let a: Vec<_> = (0..128).map(i64::from).collect();
        let b: Vec<_> = (0..128).map(|_| "alpha β").collect();
        let mut t = Table::try_new(&q, 8, 320, 4, &a, &b).unwrap();
        let old = t.pin_current();
        assert_eq!(t.pin_current(), old);
        t.prepare_swap_remove(12).unwrap().commit();
        assert_eq!(t.at(old, 12).unwrap().number, 12);
        t.unpin(old).unwrap();
        assert_eq!(t.at(old, 12).unwrap().text, "alpha β");
        t.unpin(old).unwrap();
        assert_eq!(t.at(old, 12), Err(Error::InvalidRevision));
        for _ in 0..30 {
            t.prepare_swap_remove(0).unwrap().commit();
        }
        assert_eq!(t.at(old, 12), Err(Error::InvalidRevision));
        drop(t);
        assert_eq!(q.live(), 0);
    }

    #[test]
    fn snapshots_do_not_allocate_and_capacity_is_fallible() {
        let a: Vec<_> = (0..96).map(i64::from).collect();
        let b: Vec<_> = (0..96).map(|_| "hello".repeat(256)).collect();
        let refs: Vec<_> = b.iter().map(String::as_str).collect();
        let baseline_quota = Quota::new(12_000_000);
        let t = Table::try_new(&baseline_quota, 8, 256, 4, &a, &refs).unwrap();
        let base = baseline_quota.peak();
        drop(t);
        assert_eq!(baseline_quota.live(), 0);
        let limit_quota = Quota::new(base + 1);
        let mut table = Table::try_new(&limit_quota, 8, 256, 4, &a, &refs).unwrap();
        limit_quota.fail_on_attempt(1);
        let snap = table.pin_current();
        table.unpin(snap).unwrap();
        assert_eq!(limit_quota.attempts(), 0);
        let head = table.current();
        assert_eq!(table.prepare_swap_remove(6).err(), Some(Error::Memory));
        assert_eq!(table.current(), head);
        assert_eq!(table.rows(), 96);
        assert_eq!(table.at(head, 6).unwrap().text, b[6]);
        drop(table);
        assert_eq!(limit_quota.live(), 0);
    }

    #[test]
    fn stage25_vs_stage27_exact_oracle() {
        for (rows, page, steps) in [
            (520usize, 8usize, 450usize),
            (2048, 32, 900),
            (8192, 8, 800),
            (8192, 256, 650),
            (33000, 32, 450),
            (66000, 256, 350),
        ] {
            let mut a: Vec<_> = (0..rows).map(|x| (x as i64) * 123 - 77).collect();
            let mut b: Vec<_> = (0..rows)
                .map(|x| format!("λ-{x}-{}", "q".repeat(x % 23)))
                .collect();
            let original_b = b.clone();
            let q25 = Quota::new(100_000_000);
            let q27 = Quota::new(100_000_000);
            let max_pages = rows.div_ceil(page) * 2 + 48;
            let inputs25: Vec<_> = a
                .iter()
                .zip(&b)
                .map(|(&number, text)| baseline::RowRef { number, text })
                .collect();
            let inputs27: Vec<_> = a
                .iter()
                .zip(&b)
                .map(|(&number, text)| cfmd_memory_stage27_bounded_staging::RowRef { number, text })
                .collect();
            let mut old =
                baseline::PageArena::try_new(&q25, page, max_pages, 8, &inputs25).unwrap();
            let mut new =
                old_column::PageArena::try_new(&q27, page, max_pages, 8, &inputs27).unwrap();
            let h25 = old.pin_current();
            let h27 = new.pin_current();
            for k in 0..steps {
                let index = (k * 1349 + 17 * k * k + 41) % a.len();
                if k % 13 == 0 {
                    let m25 = q25.live();
                    let m27 = q27.live();
                    drop(old.prepare_swap_remove(index).unwrap());
                    drop(new.prepare_swap_remove(index).unwrap());
                    assert_eq!(q25.live(), m25);
                    assert_eq!(q27.live(), m27);
                }
                old.prepare_swap_remove(index).unwrap().commit();
                new.prepare_swap_remove(index).unwrap().commit();
                a.swap_remove(index);
                b.swap_remove(index);
                for j in [0, index.min(a.len() - 1), a.len() / 2, a.len() - 1] {
                    let x = old.at(old.current(), j).unwrap();
                    let y = new.at(new.current(), j).unwrap();
                    assert_eq!((x.number, x.text), (a[j], b[j].as_str()));
                    assert_eq!((y.number, y.text), (x.number, x.text));
                }
                if k % 41 == 0 {
                    for j in [0, rows / 2, rows - 1] {
                        let x = old.at(h25, j).unwrap();
                        let y = new.at(h27, j).unwrap();
                        assert_eq!(
                            (x.number, x.text),
                            ((j as i64) * 123 - 77, original_b[j].as_str())
                        );
                        assert_eq!((y.number, y.text), (x.number, x.text));
                    }
                }
            }
            old.unpin(h25).unwrap();
            new.unpin(h27).unwrap();
            drop(old);
            drop(new);
            assert_eq!(q25.live(), 0);
            assert_eq!(q27.live(), 0);
        }
    }
}

#[cfg(test)]
mod parity_tests {
    use super::*;

    #[test]
    fn paired_roots_match_single_certificate_on_2500_mutations() {
        for (rows, page, steps) in [
            (512usize, 8usize, 470usize),
            (2048, 32, 510),
            (4096, 64, 520),
            (8192, 8, 500),
            (16384, 256, 500),
        ] {
            let mut numbers: Vec<_> = (0..rows).map(|i| i as i64 * 79 + 13).collect();
            let mut strings: Vec<_> = (0..rows)
                .map(|i| format!("数据-{i}-{}", "λ".repeat(i % 97)))
                .collect();
            let refs: Vec<_> = strings.iter().map(String::as_str).collect();
            let single_rows: Vec<_> = numbers
                .iter()
                .zip(&strings)
                .map(|(&number, text)| cfmd_memory_stage27_bounded_staging::RowRef { number, text })
                .collect();
            let quota_single = Quota::new(150_000_000);
            let quota_pair = Quota::new(150_000_000);
            let max_pages = rows.div_ceil(page) * 2 + 64;
            let mut one = cfmd_memory_stage27_bounded_staging::PageArena::try_new(
                &quota_single,
                page,
                max_pages,
                8,
                &single_rows,
            )
            .unwrap();
            let mut two = Table::try_new(&quota_pair, page, max_pages, 8, &numbers, &refs).unwrap();
            let historical_one = one.pin_current();
            let historical_two = two.pin_current();
            for k in 0..steps {
                let row = (k * 209 + 19 * k * k + 73) % numbers.len();
                if k % 17 == 0 {
                    let original_one = quota_single.live();
                    let original_two = quota_pair.live();
                    drop(one.prepare_swap_remove(row).unwrap());
                    drop(two.prepare_swap_remove(row).unwrap());
                    assert_eq!(quota_single.live(), original_one);
                    assert_eq!(quota_pair.live(), original_two);
                }
                one.prepare_swap_remove(row).unwrap().commit();
                two.prepare_swap_remove(row).unwrap().commit();
                numbers.swap_remove(row);
                strings.swap_remove(row);
                for at in [
                    0,
                    row.min(numbers.len() - 1),
                    numbers.len() / 2,
                    numbers.len() - 1,
                ] {
                    let o = one.at(one.current(), at).unwrap();
                    let t = two.at(two.current(), at).unwrap();
                    assert_eq!((o.number, o.text), (numbers[at], strings[at].as_str()));
                    assert_eq!((t.number, t.text), (o.number, o.text));
                }
                if k % 41 == 0 {
                    for at in [0, rows / 2, rows - 1] {
                        let o = one.at(historical_one, at).unwrap();
                        let t = two.at(historical_two, at).unwrap();
                        assert_eq!((o.number, o.text), (t.number, t.text));
                    }
                }
            }
            one.unpin(historical_one).unwrap();
            two.unpin(historical_two).unwrap();
            drop(one);
            drop(two);
            assert_eq!(quota_single.live(), 0);
            assert_eq!(quota_pair.live(), 0);
        }
    }
}

#[cfg(test)]
mod stage29_differential_tests {
    use super::*;
    use cfmd_memory_stage28_multicolumn as previous;

    #[test]
    fn independent_stage28_oracle_and_multi_generation_snapshots() {
        for (rows, page, steps) in [
            (520usize, 8usize, 410usize),
            (2048, 32, 500),
            (8192, 8, 450),
            (16384, 256, 400),
            (65536, 256, 250),
        ] {
            let mut numbers: Vec<_> = (0..rows).map(|i| i as i64 * 103 - 43).collect();
            let mut texts: Vec<_> = (0..rows)
                .map(|i| format!("русский-λ-{i}-{}", "x".repeat(i % 77)))
                .collect();
            let refs: Vec<_> = texts.iter().map(String::as_str).collect();
            let q28 = Quota::new(300_000_000);
            let q29 = Quota::new(300_000_000);
            let max_pages = rows.div_ceil(page) * 2 + 64;
            let mut old =
                previous::Table::try_new(&q28, page, max_pages, 8, &numbers, &refs).unwrap();
            let mut new = Table::try_new(&q29, page, max_pages, 8, &numbers, &refs).unwrap();
            let old_snapshot = old.pin_current();
            let new_snapshot = new.pin_current();
            for step in 0..steps {
                let at = (step * 1231 + 41 * step * step + 17) % numbers.len();
                if step % 23 == 0 {
                    let a = q28.live();
                    let b = q29.live();
                    drop(old.prepare_swap_remove(at).unwrap());
                    drop(new.prepare_swap_remove(at).unwrap());
                    assert_eq!(q28.live(), a);
                    assert_eq!(q29.live(), b);
                }
                old.prepare_swap_remove(at).unwrap().commit();
                new.prepare_swap_remove(at).unwrap().commit();
                numbers.swap_remove(at);
                texts.swap_remove(at);
                for idx in [
                    0,
                    at.min(numbers.len() - 1),
                    numbers.len() / 2,
                    numbers.len() - 1,
                ] {
                    let before = old.at(old.current(), idx).unwrap();
                    let after = new.at(new.current(), idx).unwrap();
                    assert_eq!(
                        (before.number, before.text),
                        (numbers[idx], texts[idx].as_str())
                    );
                    assert_eq!(
                        after,
                        Row {
                            number: before.number,
                            text: before.text
                        }
                    );
                }
                if step % 37 == 0 {
                    for idx in [0, rows / 2, rows - 1] {
                        let a = old.at(old_snapshot, idx).unwrap();
                        let b = new.at(new_snapshot, idx).unwrap();
                        assert_eq!(a.number, b.number);
                        assert_eq!(a.text, b.text);
                    }
                }
            }
            old.unpin(old_snapshot).unwrap();
            new.unpin(new_snapshot).unwrap();
            drop(old);
            drop(new);
            assert_eq!(q28.live(), 0);
            assert_eq!(q29.live(), 0);
        }
    }

    #[test]
    fn typed_layout_uses_less_retained_quota_than_placeholder_columns() {
        let rows = 2048usize;
        let a: Vec<_> = (0..rows).map(|i| i as i64).collect();
        let b: Vec<_> = (0..rows)
            .map(|i| format!("λ{i:08}{}", "x".repeat(48)))
            .collect();
        let refs: Vec<_> = b.iter().map(String::as_str).collect();
        let quota_old = Quota::new(40_000_000);
        let quota_new = Quota::new(40_000_000);
        let old = previous::Table::try_new(&quota_old, 32, 200, 8, &a, &refs).unwrap();
        let new = Table::try_new(&quota_new, 32, 200, 8, &a, &refs).unwrap();
        assert_eq!(old.rows(), new.rows());
        assert!(
            quota_new.live() < quota_old.live(),
            "typed pages must remove placeholder payload and references"
        );
        drop(new);
        drop(old);
        assert_eq!((quota_new.live(), quota_old.live()), (0, 0));
    }
}
