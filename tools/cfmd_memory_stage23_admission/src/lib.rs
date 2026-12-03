//! An isolated, fully quota-accounted typed-column transaction experiment.
//! It is not an OOM-safe replacement for CFMD's Arc-backed persistent storage.

use std::alloc::{AllocError, Allocator, Layout, System};
use std::ptr::NonNull;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Debug)]
pub struct Quota {
    limit: usize,
    live: AtomicUsize,
    peak: AtomicUsize,
    attempts: AtomicUsize,
    injected_failure: AtomicUsize,
}

impl Quota {
    pub const fn new(limit: usize) -> Self {
        Self {
            limit,
            live: AtomicUsize::new(0),
            peak: AtomicUsize::new(0),
            attempts: AtomicUsize::new(0),
            injected_failure: AtomicUsize::new(0),
        }
    }

    pub fn live(&self) -> usize {
        self.live.load(Ordering::Acquire)
    }

    pub fn peak(&self) -> usize {
        self.peak.load(Ordering::Acquire)
    }

    pub fn attempts(&self) -> usize {
        self.attempts.load(Ordering::Acquire)
    }

    /// Fail a specified numbered allocation attempt, counting from one.
    /// Set to zero to disable fault injection and reset the attempt counter.
    pub fn fail_on_attempt(&self, attempt: usize) {
        self.attempts.store(0, Ordering::Release);
        self.injected_failure.store(attempt, Ordering::Release);
    }
}

unsafe impl Allocator for Quota {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        let attempt = self.attempts.fetch_add(1, Ordering::AcqRel) + 1;
        if self.injected_failure.load(Ordering::Acquire) == attempt {
            return Err(AllocError);
        }
        self.live
            .try_update(Ordering::AcqRel, Ordering::Acquire, |old| {
                let next = old.checked_add(layout.size())?;
                (next <= self.limit).then_some(next)
            })
            .map_err(|_| AllocError)?;
        match System.allocate(layout) {
            Ok(ptr) => {
                self.peak.fetch_max(self.live(), Ordering::AcqRel);
                Ok(ptr)
            }
            Err(error) => {
                self.live.fetch_sub(layout.size(), Ordering::AcqRel);
                Err(error)
            }
        }
    }

    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        unsafe { System.deallocate(ptr, layout) };
        self.live.fetch_sub(layout.size(), Ordering::AcqRel);
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum AdmissionError {
    Memory,
    CapacityOverflow,
    Shape,
    RowOutOfBounds,
    ColumnOutOfBounds,
    TypeMismatch,
}

fn reserve_exact<T>(vec: &mut Vec<T, &Quota>, len: usize) -> Result<(), AdmissionError> {
    vec.try_reserve_exact(len).map_err(|_| AdmissionError::Memory)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextSpan {
    offset: usize,
    length: usize,
}

#[derive(Debug)]
pub enum Column<'q> {
    I64(Vec<i64, &'q Quota>),
    Text {
        bytes: Vec<u8, &'q Quota>,
        spans: Vec<TextSpan, &'q Quota>,
    },
}

impl Column<'_> {
    fn len(&self) -> usize {
        match self {
            Self::I64(data) => data.len(),
            Self::Text { spans, .. } => spans.len(),
        }
    }
}

#[derive(Clone, Copy)]
pub enum InitialColumn<'a> {
    I64(&'a [i64]),
    Text(&'a [&'a str]),
}

#[derive(Debug)]
pub struct AdmittedRelation<'q> {
    quota: &'q Quota,
    columns: Vec<Column<'q>, &'q Quota>,
    rows: usize,
}

impl<'q> AdmittedRelation<'q> {
    pub fn try_new(quota: &'q Quota, inputs: &[InitialColumn<'_>]) -> Result<Self, AdmissionError> {
        let mut columns = Vec::new_in(quota);
        reserve_exact(&mut columns, inputs.len())?;
        let mut rows = None;
        for input in inputs {
            let column = match input {
                InitialColumn::I64(values) => {
                    let mut out = Vec::new_in(quota);
                    reserve_exact(&mut out, values.len())?;
                    out.extend_from_slice(values);
                    Column::I64(out)
                }
                InitialColumn::Text(values) => {
                    let total = values.iter().try_fold(0usize, |count, value| {
                        count.checked_add(value.len())
                    }).ok_or(AdmissionError::CapacityOverflow)?;
                    let mut bytes = Vec::new_in(quota);
                    let mut spans = Vec::new_in(quota);
                    reserve_exact(&mut bytes, total)?;
                    reserve_exact(&mut spans, values.len())?;
                    for value in *values {
                        spans.push(TextSpan { offset: bytes.len(), length: value.len() });
                        bytes.extend_from_slice(value.as_bytes());
                    }
                    Column::Text { bytes, spans }
                }
            };
            if let Some(expected) = rows {
                if expected != column.len() {
                    return Err(AdmissionError::Shape);
                }
            } else {
                rows = Some(column.len());
            }
            columns.push(column);
        }
        Ok(Self { quota, columns, rows: rows.unwrap_or(0) })
    }

    pub fn rows(&self) -> usize { self.rows }
    pub fn columns(&self) -> usize { self.columns.len() }

    pub fn i64_at(&self, col: usize, row: usize) -> Result<i64, AdmissionError> {
        match self.columns.get(col).ok_or(AdmissionError::ColumnOutOfBounds)? {
            Column::I64(v) => v.get(row).copied().ok_or(AdmissionError::RowOutOfBounds),
            Column::Text { .. } => Err(AdmissionError::TypeMismatch),
        }
    }

    pub fn text_at(&self, col: usize, row: usize) -> Result<&str, AdmissionError> {
        match self.columns.get(col).ok_or(AdmissionError::ColumnOutOfBounds)? {
            Column::Text { bytes, spans } => {
                let span = spans.get(row).ok_or(AdmissionError::RowOutOfBounds)?;
                Ok(std::str::from_utf8(&bytes[span.offset..span.offset + span.length])
                    .expect("text input was valid UTF-8"))
            }
            Column::I64(_) => Err(AdmissionError::TypeMismatch),
        }
    }

    pub fn try_snapshot(&self) -> Result<Self, AdmissionError> {
        let mut columns = Vec::new_in(self.quota);
        reserve_exact(&mut columns, self.columns.len())?;
        for col in &self.columns {
            match col {
                Column::I64(v) => {
                    let mut values = Vec::new_in(self.quota);
                    reserve_exact(&mut values, v.len())?;
                    values.extend_from_slice(v);
                    columns.push(Column::I64(values));
                }
                Column::Text { bytes, spans } => {
                    let mut next_bytes = Vec::new_in(self.quota);
                    let mut next_spans = Vec::new_in(self.quota);
                    reserve_exact(&mut next_bytes, bytes.len())?;
                    reserve_exact(&mut next_spans, spans.len())?;
                    next_bytes.extend_from_slice(bytes);
                    next_spans.extend_from_slice(spans);
                    columns.push(Column::Text { bytes: next_bytes, spans: next_spans });
                }
            }
        }
        Ok(Self { quota: self.quota, columns, rows: self.rows })
    }

    /// Builds a complete candidate before exposing any mutable state.
    /// When compact_text is false, the immutable text arena can retain holes;
    /// true rebuilds the arena with only surviving strings.
    pub fn prepare_swap_remove(
        &mut self,
        index: usize,
        compact_text: bool,
    ) -> Result<PreparedRowDeletion<'_, 'q>, AdmissionError> {
        if index >= self.rows {
            return Err(AdmissionError::RowOutOfBounds);
        }
        let mut next = if compact_text {
            self.copy_after_compacted_delete(index)?
        } else {
            let mut staged = self.try_snapshot()?;
            for col in &mut staged.columns {
                match col {
                    Column::I64(values) => { values.swap_remove(index); }
                    Column::Text { spans, .. } => { spans.swap_remove(index); }
                }
            }
            staged.rows -= 1;
            staged
        };
        next.rows = self.rows - 1;
        Ok(PreparedRowDeletion { target: self, staged: next })
    }

    fn copy_after_compacted_delete(&self, index: usize) -> Result<Self, AdmissionError> {
        let mut columns = Vec::new_in(self.quota);
        reserve_exact(&mut columns, self.columns.len())?;
        for col in &self.columns {
            match col {
                Column::I64(original) => {
                    let mut values = Vec::new_in(self.quota);
                    reserve_exact(&mut values, original.len() - 1)?;
                    for row in 0..original.len() - 1 {
                        let source = if row == index { original.len() - 1 } else { row };
                        values.push(original[source]);
                    }
                    columns.push(Column::I64(values));
                }
                Column::Text { bytes, spans } => {
                    let survivors = spans.len() - 1;
                    let total = (0..survivors).try_fold(0usize, |total, row| {
                        let source = if row == index { spans.len() - 1 } else { row };
                        total.checked_add(spans[source].length)
                    }).ok_or(AdmissionError::CapacityOverflow)?;
                    let mut next_bytes = Vec::new_in(self.quota);
                    let mut next_spans = Vec::new_in(self.quota);
                    reserve_exact(&mut next_bytes, total)?;
                    reserve_exact(&mut next_spans, survivors)?;
                    for row in 0..survivors {
                        let source = if row == index { spans.len() - 1 } else { row };
                        let span = spans[source];
                        next_spans.push(TextSpan { offset: next_bytes.len(), length: span.length });
                        next_bytes.extend_from_slice(&bytes[span.offset..span.offset + span.length]);
                    }
                    columns.push(Column::Text { bytes: next_bytes, spans: next_spans });
                }
            }
        }
        Ok(Self { quota: self.quota, columns, rows: self.rows - 1 })
    }
}

#[must_use = "dropping a prepared deletion aborts publication"]
pub struct PreparedRowDeletion<'t, 'q> {
    target: &'t mut AdmittedRelation<'q>,
    staged: AdmittedRelation<'q>,
}

impl PreparedRowDeletion<'_, '_> {
    pub fn candidate(&self) -> &AdmittedRelation<'_> { &self.staged }

    pub fn commit(mut self) {
        std::mem::swap(self.target, &mut self.staged);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> (Vec<i64>, Vec<&'static str>) {
        ((0..65).collect(), (0..65).map(|i| if i % 2 == 0 { "alpha" } else { "русский λ" }).collect())
    }

    #[test]
    fn row_removal_is_atomic_across_mixed_columns() {
        let quota = Quota::new(100_000);
        let (ids, strings) = input();
        let mut relation = AdmittedRelation::try_new(&quota, &[
            InitialColumn::I64(&ids), InitialColumn::Text(&strings),
            InitialColumn::I64(&ids), InitialColumn::Text(&strings),
        ]).unwrap();
        let snapshot = relation.try_snapshot().unwrap();
        let before = quota.live();
        let pending = relation.prepare_swap_remove(5, false).unwrap();
        assert_eq!(pending.candidate().i64_at(0, 5), Ok(64));
        drop(pending);
        assert_eq!(relation.rows(), 65);
        assert_eq!(relation.text_at(1, 5), Ok("русский λ"));
        assert_eq!(quota.live(), before);
        relation.prepare_swap_remove(5, true).unwrap().commit();
        assert_eq!(relation.rows(), 64);
        assert_eq!(relation.i64_at(2, 5), Ok(64));
        assert_eq!(relation.text_at(3, 5), Ok("alpha"));
        assert_eq!(snapshot.i64_at(0, 5), Ok(5));
        assert_eq!(snapshot.text_at(1, 5), Ok("русский λ"));
    }

    #[test]
    fn invalid_index_rejected_before_allocating() {
        let quota = Quota::new(100_000);
        let (ids, strings) = input();
        let mut relation = AdmittedRelation::try_new(&quota, &[
            InitialColumn::I64(&ids), InitialColumn::Text(&strings),
        ]).unwrap();
        quota.fail_on_attempt(0);
        assert!(matches!(relation.prepare_swap_remove(65, false), Err(AdmissionError::RowOutOfBounds)));
        assert_eq!(quota.attempts(), 0);
    }

    #[test]
    fn all_injected_allocation_failures_preserve_old_state() {
        for compact in [false, true] {
            let quota = Quota::new(100_000);
            let (ids, strings) = input();
            let mut relation = AdmittedRelation::try_new(&quota, &[
                InitialColumn::I64(&ids), InitialColumn::Text(&strings),
                InitialColumn::I64(&ids), InitialColumn::Text(&strings),
            ]).unwrap();
            quota.fail_on_attempt(0);
            drop(relation.prepare_swap_remove(5, compact).unwrap());
            let attempts = quota.attempts();
            assert!(attempts >= 7);
            for failure in 1..=attempts {
                quota.fail_on_attempt(failure);
                let before = quota.live();
                assert!(matches!(relation.prepare_swap_remove(5, compact), Err(AdmissionError::Memory)));
                assert_eq!(relation.i64_at(0, 5), Ok(5));
                assert_eq!(relation.text_at(1, 64), Ok("alpha"));
                assert_eq!(quota.live(), before);
            }
            quota.fail_on_attempt(attempts + 1);
            let pending = relation.prepare_swap_remove(5, compact).unwrap();
            let attempts_before_commit = quota.attempts();
            pending.commit();
            assert_eq!(quota.attempts(), attempts_before_commit);
            assert_eq!(relation.i64_at(2, 5), Ok(64));
        }
    }

    #[test]
    fn exact_peak_quota_denial_preserves_relation() {
        let (ids, strings) = input();
        let calibration = Quota::new(100_000);
        let mut trial = AdmittedRelation::try_new(&calibration, &[
            InitialColumn::I64(&ids), InitialColumn::Text(&strings),
        ]).unwrap();
        trial.prepare_swap_remove(5, true).unwrap().commit();
        let peak = calibration.peak();
        let limit = Quota::new(peak - 1);
        let mut relation = AdmittedRelation::try_new(&limit, &[
            InitialColumn::I64(&ids), InitialColumn::Text(&strings),
        ]).unwrap();
        let before = limit.live();
        assert!(matches!(relation.prepare_swap_remove(5, true), Err(AdmissionError::Memory)));
        assert_eq!(limit.live(), before);
        assert_eq!(relation.rows(), 65);
        assert_eq!(relation.i64_at(0, 5), Ok(5));
    }

    #[test]
    fn repeated_rows_snapshots_and_compaction_match_vec_oracle() {
        let quota = Quota::new(16_000_000);
        let (ids, strings) = input();
        let mut relation = AdmittedRelation::try_new(&quota, &[
            InitialColumn::I64(&ids), InitialColumn::Text(&strings),
        ]).unwrap();
        let mut expected_ids = ids;
        let mut expected_strings = strings;
        let old = relation.try_snapshot().unwrap();
        for i in 0..55 {
            let row = (i * 17 + 5) % relation.rows();
            relation.prepare_swap_remove(row, i % 3 == 0).unwrap().commit();
            expected_ids.swap_remove(row);
            expected_strings.swap_remove(row);
            for j in 0..relation.rows() {
                assert_eq!(relation.i64_at(0, j), Ok(expected_ids[j]));
                assert_eq!(relation.text_at(1, j), Ok(expected_strings[j]));
            }
        }
        assert_eq!(old.rows(), 65);
        assert_eq!(old.i64_at(0, 0), Ok(0));
        assert_eq!(old.text_at(1, 0), Ok("alpha"));
    }

    #[test]
    fn dropping_all_versions_frees_every_quota_byte() {
        let quota = Quota::new(100_000);
        {
            let (ids, strings) = input();
            let mut relation = AdmittedRelation::try_new(&quota, &[
                InitialColumn::I64(&ids), InitialColumn::Text(&strings),
            ]).unwrap();
            let old = relation.try_snapshot().unwrap();
            relation.prepare_swap_remove(12, false).unwrap().commit();
            assert!(quota.live() > 0);
            drop(old);
        }
        assert_eq!(quota.live(), 0);
    }
}
