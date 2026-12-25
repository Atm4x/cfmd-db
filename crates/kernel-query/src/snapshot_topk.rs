use cfmd_allocator::NativeAllocation;
use std::cmp::Ordering;

/// Exact streaming top-k boundary: a max heap of k entries and a compact
/// buffer of ties with its current worst key. Rows are materialized only on
/// admission; the tie buffer does not retain a second copy of the key.
pub(super) struct SnapshotTopK<K, R> {
    k: usize,
    descending: bool,
    kept: Vec<(K, usize, Option<R>), NativeAllocation>,
    ties: Vec<(usize, R), NativeAllocation>,
}

impl<K: Ord, R> SnapshotTopK<K, R> {
    pub(super) fn new(k: usize, descending: bool) -> Self {
        assert!(k != 0);
        Self {
            k,
            descending,
            kept: Vec::with_capacity_in(k.min(64), NativeAllocation),
            ties: Vec::new_in(NativeAllocation),
        }
    }

    fn compare(descending: bool, a: &K, b: &K) -> Ordering {
        if descending { b.cmp(a) } else { a.cmp(b) }
    }

    pub(super) fn push_with(
        &mut self,
        key: K,
        ordinal: usize,
        materialize: impl FnOnce(Option<R>) -> R,
    ) {
        let compare = |a: &K, b: &K| Self::compare(self.descending, a, b);
        if self.kept.len() < self.k {
            self.kept.push((key, ordinal, Some(materialize(None))));
            let mut i = self.kept.len() - 1;
            while i != 0 {
                let parent = (i - 1) / 2;
                if compare(&self.kept[parent].0, &self.kept[i].0) != Ordering::Less {
                    break;
                }
                self.kept.swap(i, parent);
                i = parent;
            }
            return;
        }
        match compare(&key, &self.kept[0].0) {
            Ordering::Greater => {}
            Ordering::Equal => self.ties.push((ordinal, materialize(None))),
            Ordering::Less => {
                let mut evicted = std::mem::replace(&mut self.kept[0], (key, ordinal, None));
                let mut i = 0;
                loop {
                    let left = 2 * i + 1;
                    if left >= self.k {
                        break;
                    }
                    let right = left + 1;
                    let child = if right < self.k
                        && compare(&self.kept[left].0, &self.kept[right].0) == Ordering::Less
                    {
                        right
                    } else {
                        left
                    };
                    if compare(&self.kept[i].0, &self.kept[child].0) != Ordering::Less {
                        break;
                    }
                    self.kept.swap(i, child);
                    i = child;
                }
                let row = if evicted.0 == self.kept[0].0 {
                    self.ties
                        .push((evicted.1, evicted.2.take().expect("evicted top-k row")));
                    materialize(None)
                } else {
                    self.ties.clear();
                    materialize(evicted.2.take())
                };
                self.kept[i].2 = Some(row);
            }
        }
    }

    pub(super) fn finish(mut self) -> Vec<R> {
        self.kept.sort_unstable_by(|a, b| {
            Self::compare(self.descending, &a.0, &b.0).then(a.1.cmp(&b.1))
        });
        if self.ties.is_empty() {
            return self
                .kept
                .into_iter()
                .map(|(_, _, row)| row.expect("admitted top-k row"))
                .collect();
        }
        let worst = &self.kept.last().expect("ties require a full heap").0;
        let boundary = self.kept.partition_point(|entry| &entry.0 != worst);
        self.ties.sort_unstable_by_key(|entry| entry.0);
        let mut out = Vec::with_capacity(self.kept.len() + self.ties.len());
        let mut heap = self.kept.into_iter();
        out.extend(
            heap.by_ref()
                .take(boundary)
                .map(|(_, _, row)| row.expect("admitted top-k row")),
        );
        let mut ties = self.ties.into_iter().peekable();
        for (_, ordinal, row) in heap {
            while ties.peek().is_some_and(|tie| tie.0 < ordinal) {
                out.push(ties.next().expect("peeked tie").1);
            }
            out.push(row.expect("admitted top-k row"));
        }
        out.extend(ties.map(|(_, row)| row));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhaustive_stream_preserves_stable_boundary_and_reuses_only_evicted_rows() {
        for n in 1..=8 {
            for mut digits in 0..3usize.pow(n as u32) {
                let input = (0..n)
                    .map(|i| {
                        let key = digits % 3;
                        digits /= 3;
                        (key, i)
                    })
                    .collect::<Vec<_>>();
                for descending in [false, true] {
                    for k in 1..=n + 1 {
                        let mut expected = input.clone();
                        expected.sort_by(|a, b| {
                            SnapshotTopK::<usize, (usize, usize)>::compare(descending, &a.0, &b.0)
                        });
                        if k < expected.len() {
                            let threshold = expected[k - 1].0;
                            expected
                                .truncate(k + expected[k..].partition_point(|r| r.0 == threshold));
                        }
                        let mut heap = SnapshotTopK::new(k, descending);
                        for &(key, i) in &input {
                            heap.push_with(key, i, |recycled| {
                                if let Some((old, _)) = recycled {
                                    assert_eq!(
                                        SnapshotTopK::<usize, (usize, usize)>::compare(
                                            descending, &key, &old
                                        ),
                                        Ordering::Less
                                    );
                                }
                                (key, i)
                            });
                        }
                        assert_eq!(heap.finish(), expected);
                    }
                }
            }
        }
    }

    #[test]
    fn rejected_rows_never_materialize_and_monotone_replacements_reuse() {
        let mut heap = SnapshotTopK::new(3, false);
        let mut fresh = 0;
        let mut reused = 0;
        for i in (0..1024).rev() {
            heap.push_with(i, 1023 - i, |old: Option<Vec<usize>>| {
                let mut row = if let Some(old) = old {
                    reused += 1;
                    old
                } else {
                    fresh += 1;
                    Vec::with_capacity(2)
                };
                row.clear();
                row.push(i);
                row
            });
        }
        for i in 1024..2048 {
            heap.push_with(i, i, |_| panic!("rejected row materialized"));
        }
        assert_eq!((fresh, reused), (3, 1021));
        assert_eq!(heap.finish(), vec![vec![0], vec![1], vec![2]]);
    }
}
