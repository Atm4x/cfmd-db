//! CONT54: exploratory generic B1-view / B2-view admission contract.
//! No production dispatch, no eager successor dependency, original B1 unchanged.
use super::*;

/// One source-certified logical language of occurrences. Implementations can
/// be immutable witnessed roots or unmaterialized normalized successors.
/// `source_root` supplies compiled Γ semantics, not current successor indexes.
trait OccurrenceView {
    fn source_root(&self) -> &RelationBaseWitness;
    fn current_revision(&self) -> RevisionId;
    fn next_slot(&self) -> usize;
    fn count(&self, key: &CanonicalRowKey) -> usize;
    fn fifo(&self, key: &CanonicalRowKey, offset: usize) -> Option<StableRowHandle>;
    fn logical_rank(&self, handle: StableRowHandle) -> Option<usize>;
    fn current_key(&self, handle: StableRowHandle) -> Option<&CanonicalRowKey>;
}
impl OccurrenceView for RelationBaseWitness {
    fn source_root(&self) -> &RelationBaseWitness {
        self
    }
    fn current_revision(&self) -> RevisionId {
        self.revision
    }
    fn next_slot(&self) -> usize {
        self.next_occurrence_slot
    }
    fn count(&self, key: &CanonicalRowKey) -> usize {
        self.occurrences.get(key).map_or(0, OccurrenceBucket::len)
    }
    fn fifo(&self, key: &CanonicalRowKey, offset: usize) -> Option<StableRowHandle> {
        let bucket = self.occurrences.get(key)?;
        bucket.get(offset)
            .copied()
    }
    fn logical_rank(&self, handle: StableRowHandle) -> Option<usize> {
        self.ordered_occurrences.rank_of(&handle)
    }
    fn current_key(&self, handle: StableRowHandle) -> Option<&CanonicalRowKey> {
        self.ordered_occurrences.get(&handle)
    }
}
impl OccurrenceView for FlatChain<'_> {
    fn source_root(&self) -> &RelationBaseWitness {
        self.source
    }
    fn current_revision(&self) -> RevisionId {
        self.revision
    }
    fn next_slot(&self) -> usize {
        self.next_slot
    }
    fn count(&self, key: &CanonicalRowKey) -> usize {
        self.gamma_count(key)
    }
    fn fifo(&self, key: &CanonicalRowKey, offset: usize) -> Option<StableRowHandle> {
        self.fifo_handle_at(key, offset)
    }
    fn logical_rank(&self, handle: StableRowHandle) -> Option<usize> {
        self.rank_latest_or_general(handle)
    }
    fn current_key(&self, handle: StableRowHandle) -> Option<&CanonicalRowKey> {
        self.key(handle)
    }
}

/// The minimal input B3 needs for occurrence-dependent physical mutations:
/// resolved old/new stable IDs, old logical positions, plus the source/target
/// revision binding. Full Γ/ordered/historical roots are NOT in this receipt.
#[derive(Debug)]
struct ExactOccurrenceReceipt<'view, V: OccurrenceView> {
    source_view: &'view V,
    source_revision: RevisionId,
    target_revision: RevisionId,
    removed: Vec<RemovedOccurrence>,
    inserted: Vec<InsertedOccurrence>,
    touched: BTreeMap<CanonicalRowKey, ClassFrontier>,
    next_slot: usize,
}
impl<V: OccurrenceView> ExactOccurrenceReceipt<'_, V> {
    fn certifies(&self, view: &V, target: RevisionId) -> bool {
        std::ptr::eq(self.source_view, view)
            && self.source_revision == view.current_revision()
            && self.target_revision == target
    }
}

/// Shared admission calculus for witnessed and normalized roots.
/// Conceptually replaces the concrete-witness-only assumption of B1 and
/// returns the same exact occurrence evidence consumed by B2 and B3.
fn admit<'view, V: OccurrenceView>(
    view: &'view V,
    delta: &RelationDelta,
    target: RevisionId,
) -> Result<ExactOccurrenceReceipt<'view, V>, RelQueryError> {
    let source = view.source_root();
    if delta.result_type != source.result_type {
        return Err(RelQueryError::TypeMismatch);
    }
    let is_set = matches!(
        source.result_type.semantics,
        kernel_schema::RelationSemantics::Set { .. }
    );
    let mut touched = BTreeMap::<CanonicalRowKey, ClassFrontier>::new();
    let mut removed = Vec::with_capacity(delta.removed.len());
    let mut inserted = Vec::with_capacity(delta.inserted.len());
    for (delta_row_index, row) in delta.removed.iter().enumerate() {
        let key = source.canonical_key(row)?;
        let frontier = touched.entry(key.clone()).or_insert_with(|| ClassFrontier {
            removed: 0,
            inserted: vec![],
        });
        let handle = view
            .fifo(&key, frontier.removed)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let source_position = view
            .logical_rank(handle)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        if view.current_key(handle) != Some(&key) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        frontier.removed += 1;
        removed.push(RemovedOccurrence {
            handle,
            source_position,
            delta_row_index,
        });
    }
    let mut next_slot = view.next_slot();
    for (delta_row_index, row) in delta.inserted.iter().enumerate() {
        let key = source.canonical_key(row)?;
        let frontier = touched.entry(key.clone()).or_insert_with(|| ClassFrontier {
            removed: 0,
            inserted: vec![],
        });
        let remaining = view
            .count(&key)
            .checked_sub(frontier.removed)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        if is_set && (remaining > 0 || !frontier.inserted.is_empty()) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let following = next_slot
            .checked_add(1)
            .ok_or(RelQueryError::DerivedIdentityExhausted)?;
        let handle = StableRowHandle {
            slot: next_slot,
            generation: 0,
        };
        next_slot = following;
        frontier.inserted.push(handle);
        inserted.push(InsertedOccurrence {
            handle,
            delta_row_index,
        });
    }
    Ok(ExactOccurrenceReceipt {
        source_view: view,
        source_revision: view.current_revision(),
        target_revision: target,
        removed,
        inserted,
        touched,
        next_slot,
    })
}
impl FlatChain<'_> {
    fn advance_generic_view(
        &mut self,
        delta: &RelationDelta,
        target: RevisionId,
    ) -> Result<(Vec<RemovedOccurrence>, Vec<InsertedOccurrence>), RelQueryError> {
        let receipt = admit(self, delta, target)?;
        if !receipt.certifies(self, target) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let ExactOccurrenceReceipt {
            source_view: _,
            source_revision: _,
            target_revision: _,
            removed,
            inserted,
            touched,
            next_slot,
        } = receipt;
        let result = (removed.clone(), inserted.clone());
        self.commit(delta, target, removed, inserted, touched, next_slot);
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{delta, extensionally_equal, fixture};
    use super::*;
    use std::{hint::black_box, time::Instant};

    #[test]
    fn cont54_unified_b1_exact_witness_and_flat_successor_parity() {
        for (set, classes) in [(false, 1), (false, 64), (true, 512)] {
            for n in [512, 4096] {
                let (source, registry) = fixture(n, if set { n } else { classes }, set);
                let first = delta(&source, 0, 300001);
                let b1 = derive_prefix(&source, &first, RevisionId::new(1)).unwrap();
                let p = admit(&source, &first, RevisionId::new(1)).unwrap();
                assert_eq!(b1.removed, p.removed);
                assert_eq!(b1.inserted, p.inserted);
                assert_eq!(b1.touched, p.touched);
                assert_eq!(b1.next_slot, p.next_slot);
                let mut generic = FlatChain::from_accepted(b1);
                let mut previous = FlatChain::from_accepted(
                    derive_prefix(&source, &first, RevisionId::new(1)).unwrap(),
                );
                let mut eager = source
                    .advance(RevisionId::new(1), &first, &registry)
                    .unwrap();
                for step in 2..=96_u64 {
                    let d = delta(&source, 300000 + step as i64 - 1, 300000 + step as i64);
                    let a = generic
                        .advance_generic_view(&d, RevisionId::new(step))
                        .unwrap();
                    let b = previous
                        .advance_direct_fifo(&d, RevisionId::new(step))
                        .unwrap();
                    assert_eq!(a, b);
                    eager = eager.advance(RevisionId::new(step), &d, &registry).unwrap();
                    if step % 8 == 0 || step == 96 {
                        extensionally_equal(&generic.materialize().unwrap(), &eager);
                        extensionally_equal(&previous.materialize().unwrap(), &eager);
                    }
                }
            }
        }
    }

    #[test]
    fn cont54_rejected_generic_admission_does_not_mutate_view() {
        let (source, _) = fixture(512, 512, true);
        let d = delta(&source, 0, 100_001);
        let mut c =
            FlatChain::from_accepted(derive_prefix(&source, &d, RevisionId::new(1)).unwrap());
        let before = c.materialize().unwrap();
        assert!(
            c.advance_generic_view(&delta(&source, 99999, 42), RevisionId::new(2))
                .is_err()
        );
        assert!(
            c.advance_generic_view(&delta(&source, 1, 2), RevisionId::new(2))
                .is_err()
        );
        extensionally_equal(&before, &c.materialize().unwrap());
    }

    #[test]
    fn cont54_b3_receipt_rejects_sibling_view_same_revision_and_stale_target() {
        let (source, _) = fixture(512, 512, true);
        let first = delta(&source, 0, 90001);
        let a =
            FlatChain::from_accepted(derive_prefix(&source, &first, RevisionId::new(1)).unwrap());
        let b =
            FlatChain::from_accepted(derive_prefix(&source, &first, RevisionId::new(1)).unwrap());
        let next = delta(&source, 90001, 90002);
        let receipt = admit(&a, &next, RevisionId::new(2)).unwrap();
        assert!(receipt.certifies(&a, RevisionId::new(2)));
        assert!(!receipt.certifies(&b, RevisionId::new(2)));
        assert!(!receipt.certifies(&a, RevisionId::new(3)));
    }

    #[test]
    fn cont54_unified_generic_vs_specialized_matched_full_benchmark() {
        if std::env::var_os("CFMD_CONT54_BENCH").is_none() {
            return;
        }
        let pairs: usize = std::env::var("CFMD_CONT54_PAIRS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(22);
        for (name, classes, set) in [
            ("bag_one", 1, false),
            ("bag_many", 64, false),
            ("set", 20_000, true),
        ] {
            for n in [1000, 10000, 20000] {
                let (source, _) = fixture(n, classes, set);
                for depth in [2usize, 8, 32] {
                    let deltas = (1..=depth)
                        .map(|i| {
                            let old = if i == 1 { 0 } else { 500_000 + i as i64 - 1 };
                            delta(&source, old, 500_000 + i as i64)
                        })
                        .collect::<Vec<_>>();
                    for pair in 0..pairs {
                        for variant in if pair % 2 == 0 { [0, 1] } else { [1, 0] } {
                            let t = Instant::now();
                            let mut c = FlatChain::from_accepted(
                                derive_prefix(&source, &deltas[0], RevisionId::new(1)).unwrap(),
                            );
                            for (i, d) in deltas.iter().enumerate().skip(1) {
                                let r = if variant == 0 {
                                    c.advance_direct_fifo(d, RevisionId::new(i as u64 + 1))
                                } else {
                                    c.advance_generic_view(d, RevisionId::new(i as u64 + 1))
                                };
                                black_box(r.unwrap());
                            }
                            let root = c.materialize().unwrap();
                            black_box(root.occurrence_count());
                            black_box(root.next_occurrence_slot);
                            black_box(root.entity_postings.coordinates.len());
                            println!(
                                "CONT54_AB,{name},{n},{depth},{pair},{variant},{}",
                                t.elapsed().as_nanos()
                            );
                        }
                    }
                }
            }
        }
    }
}
