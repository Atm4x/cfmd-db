//! CONT49: two source-certified transitions over ONE immutable witness.
//! B1 is unchanged. The second B1-style resolution uses the exact first DNF
//! view as its source, instead of prematurely materializing three persistent roots.
//! This is a bounded two-transition algebra, NOT arbitrary-depth publication.
use super::*;

#[derive(Debug)]
struct ComposedSecond<'b, 'a> {
    first: &'b DeltaNormalForm<'a>,
    delta: &'b RelationDelta,
    target: RevisionId,
    removed: Vec<RemovedOccurrence>,
    inserted: Vec<InsertedOccurrence>,
    touched: BTreeMap<CanonicalRowKey, ClassFrontier>,
    next_slot: usize,
    removed_ranks: Vec<usize>,
}

impl<'b, 'a> ComposedSecond<'b, 'a> {
    fn derive(
        first: &'b DeltaNormalForm<'a>,
        delta: &'b RelationDelta,
        target: RevisionId,
    ) -> Result<Self, RelQueryError> {
        let original = first.prefix.source;
        if delta.result_type != original.result_type {
            return Err(RelQueryError::TypeMismatch);
        }
        let set = matches!(
            original.result_type.semantics,
            kernel_schema::RelationSemantics::Set { .. }
        );
        let mut touched = BTreeMap::<CanonicalRowKey, ClassFrontier>::new();
        let mut removed = Vec::with_capacity(delta.removed.len());
        let mut inserted = Vec::with_capacity(delta.inserted.len());
        for (idx, row) in delta.removed.iter().enumerate() {
            let key = original.canonical_key(row)?;
            let frontier = touched.entry(key.clone()).or_insert_with(|| ClassFrontier {
                removed: 0,
                inserted: vec![],
            });
            let handle = first
                .gamma_handles(&key)
                .nth(frontier.removed)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let source_position = first
                .rank(handle)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            if first.key(handle) != Some(&key) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            frontier.removed += 1;
            removed.push(RemovedOccurrence {
                handle,
                source_position,
                delta_row_index: idx,
            });
        }
        let mut next_slot = first.prefix.next_slot;
        for (idx, row) in delta.inserted.iter().enumerate() {
            let key = original.canonical_key(row)?;
            let frontier = touched.entry(key.clone()).or_insert_with(|| ClassFrontier {
                removed: 0,
                inserted: vec![],
            });
            let remaining = first
                .gamma_count(&key)
                .checked_sub(frontier.removed)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            if set && (remaining != 0 || !frontier.inserted.is_empty()) {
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
                delta_row_index: idx,
            });
        }
        let mut removed_ranks = removed
            .iter()
            .map(|r| r.source_position)
            .collect::<Vec<_>>();
        removed_ranks.sort_unstable();
        if removed_ranks.windows(2).any(|w| w[0] == w[1]) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        Ok(Self {
            first,
            delta,
            target,
            removed,
            inserted,
            touched,
            next_slot,
            removed_ranks,
        })
    }

    fn gamma_count(&self, key: &CanonicalRowKey) -> usize {
        let source_count = self.first.gamma_count(key);
        self.touched.get(key).map_or(source_count, |f| {
            source_count - f.removed + f.inserted.len()
        })
    }

    fn gamma_handles(&self, key: &CanonicalRowKey) -> impl Iterator<Item = StableRowHandle> + '_ {
        let removed = self.touched.get(key).map_or(0, |f| f.removed);
        self.first.gamma_handles(key).skip(removed).chain(
            self.touched
                .get(key)
                .into_iter()
                .flat_map(|f| f.inserted.iter().copied()),
        )
    }

    fn rank(&self, handle: StableRowHandle) -> Option<usize> {
        if handle.generation == 0
            && handle.slot >= self.first.prefix.next_slot
            && handle.slot < self.next_slot
        {
            return Some(
                self.first.prefix.source.ordered_occurrences.len()
                    - self.first.prefix.removed.len()
                    + self.first.prefix.inserted.len()
                    - self.removed.len()
                    + handle.slot
                    - self.first.prefix.next_slot,
            );
        }
        let prior = self.first.rank(handle)?;
        if self.removed_ranks.binary_search(&prior).is_ok() {
            return None;
        }
        Some(prior - self.removed_ranks.partition_point(|r| *r < prior))
    }

    fn key(&self, handle: StableRowHandle) -> Option<&CanonicalRowKey> {
        if handle.generation == 0
            && handle.slot >= self.first.prefix.next_slot
            && handle.slot < self.next_slot
        {
            return self
                .touched
                .iter()
                .find(|(_, f)| f.inserted.contains(&handle))
                .map(|(k, _)| k);
        }
        self.rank(handle)?;
        self.first.key(handle)
    }

    // A direct finish: apply both exact transitions to the ORIGINAL immutable
    // witness, without constructing the intermediate persistent triple.
    fn materialize_terminal(&self) -> Result<RelationBaseWitness, RelQueryError> {
        self.materialize_terminal_with_suffix(false)
    }

    fn materialize_terminal_with_suffix(
        &self,
        bulk_suffix: bool,
    ) -> Result<RelationBaseWitness, RelQueryError> {
        let root = self.first.prefix.source;
        let mut keys = BTreeSet::new();
        keys.extend(self.first.prefix.touched.keys().cloned());
        keys.extend(self.touched.keys().cloned());
        let mut occurrences = root.occurrences.clone();
        for key in keys {
            let f1 = self.first.prefix.touched.get(&key);
            let f2 = self.touched.get(&key);
            let root_bucket = root.occurrences.get(&key);
            let root_len = root_bucket.map_or(0, OccurrenceBucket::len);
            let removed1 = f1.map_or(0, |f| f.removed);
            let removed2 = f2.map_or(0, |f| f.removed);
            let original_survivors = root_len
                .checked_sub(removed1)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let original_removed2 = removed2.min(original_survivors);
            let first_insert_removed = removed2 - original_removed2;
            let mut bucket = root_bucket
                .cloned()
                .unwrap_or_else(|| OccurrenceBucket::from_vec(vec![]));
            let removed = removed1
                .checked_add(original_removed2)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            if removed > bucket.len() {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            bucket.drop_prefix(removed);
            if let Some(frontier) = f1 {
                if first_insert_removed > frontier.inserted.len() {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
                for &id in frontier.inserted.iter().skip(first_insert_removed) {
                    bucket.push(id);
                }
            } else if first_insert_removed != 0 {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            if let Some(frontier) = f2 {
                for &id in &frontier.inserted {
                    bucket.push(id);
                }
            }
            if bucket.is_empty() {
                occurrences.remove(&key);
            } else {
                occurrences.insert(key, bucket);
            }
        }

        let mut removed_from_root = BTreeSet::new();
        let mut removed_from_first_insert = BTreeSet::new();
        for r in &self.first.prefix.removed {
            removed_from_root.insert(r.handle);
        }
        for r in &self.removed {
            if r.handle.slot < root.next_occurrence_slot {
                removed_from_root.insert(r.handle);
            } else {
                removed_from_first_insert.insert(r.handle);
            }
        }
        let mut ordered = root.ordered_occurrences.clone();
        for &h in &removed_from_root {
            if ordered.remove(&h).is_none() {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
        }
        // B1 assigns fresh handles monotonically. These are all greater than
        // any handle in the original authoritative ordered root. Preserve that
        // fact instead of doing one AVL root-to-leaf insertion per new handle.
        let mut suffix = Vec::with_capacity(self.first.prefix.inserted.len() + self.inserted.len());
        for (k, f) in &self.first.prefix.touched {
            for &h in &f.inserted {
                if !removed_from_first_insert.contains(&h) {
                    suffix.push((h, k.clone()));
                }
            }
        }
        for (k, f) in &self.touched {
            for &h in &f.inserted {
                suffix.push((h, k.clone()));
            }
        }
        if bulk_suffix {
            suffix.sort_unstable_by_key(|(h, _)| *h);
            if !ordered.append_disjoint_sorted_suffix(suffix) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
        } else {
            for (h, k) in suffix {
                if ordered.insert(h, k).is_some() {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
            }
        }
        let first_postings = root.advance_entity_postings(
            self.first.prefix.delta,
            &self
                .first
                .prefix
                .removed
                .iter()
                .map(|r| r.handle)
                .collect::<Vec<_>>(),
            &self
                .first
                .prefix
                .inserted
                .iter()
                .map(|r| r.handle)
                .collect::<Vec<_>>(),
        )?;
        let entity_postings = first_postings.advance(
            self.delta,
            &self.removed.iter().map(|r| r.handle).collect::<Vec<_>>(),
            &self.inserted.iter().map(|r| r.handle).collect::<Vec<_>>(),
        )?;
        Ok(RelationBaseWitness {
            revision: self.target,
            relation: root.relation,
            result_type: root.result_type.clone(),
            semantic_context: root.semantic_context.clone(),
            content: Arc::new(crate::relation_state::RelationBaseContent {
                canonicalizers: root.canonicalizers.clone(),
                occurrences,
                ordered_occurrences: ordered,
                entity_postings,
                next_occurrence_slot: self.next_slot,
            }),
            authority: Arc::new(()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{delta, fixture};
    use super::*;
    use std::{hint::black_box, time::Instant};

    #[test]
    fn cont49_two_step_composition_matches_full_oracle_all_fixtures() {
        for (set, classes) in [(false, 1), (false, 64), (true, 20000)] {
            for n in [1000, 10000, 20000] {
                let (s, reg) = fixture(n, classes, set);
                let d1 = delta(&s, if set { 13 } else { 0 }, 99991);
                let d2 = delta(&s, if set { 14 } else { 0 }, 99992);
                let first = DeltaNormalForm::derive(&s, &d1, RevisionId::new(1)).unwrap();
                let second = ComposedSecond::derive(&first, &d2, RevisionId::new(2)).unwrap();
                let intermediate = s.advance(RevisionId::new(1), &d1, &reg).unwrap();
                let production = intermediate.advance(RevisionId::new(2), &d2, &reg).unwrap();
                // B1-source adapter equivalence: compare exact removed IDs and ranks
                // with the original B1 run on a materialized intermediate witness.
                let b1 = derive_prefix(&intermediate, &d2, RevisionId::new(2)).unwrap();
                assert_eq!(second.removed, b1.removed);
                assert_eq!(second.inserted, b1.inserted);
                assert_eq!(second.touched, b1.touched);
                for (k, b) in &production.occurrences {
                    assert_eq!(second.gamma_count(k), b.len());
                    assert_eq!(
                        second.gamma_handles(k).collect::<Vec<_>>(),
                        b.iter().copied().collect::<Vec<_>>()
                    );
                }
                for (&h, k) in &production.ordered_occurrences {
                    assert_eq!(second.rank(h), production.logical_position_of_handle(h));
                    assert_eq!(second.key(h), Some(k));
                }
                assert_eq!(second.materialize_terminal().unwrap(), production);
            }
        }
    }

    #[test]
    fn cont49_cancel_first_insert_and_second_insert_same_class() {
        for set in [false, true] {
            let (source, registry) = fixture(128, if set { 128 } else { 8 }, set);
            let first = delta(&source, if set { 13 } else { 0 }, 900001);
            let second = delta(&source, 900001, 900002);
            let oracle1 = source
                .advance(RevisionId::new(1), &first, &registry)
                .unwrap();
            let oracle2 = oracle1
                .advance(RevisionId::new(2), &second, &registry)
                .unwrap();
            let d1 = DeltaNormalForm::derive(&source, &first, RevisionId::new(1)).unwrap();
            let d2 = ComposedSecond::derive(&d1, &second, RevisionId::new(2)).unwrap();
            assert_eq!(d2.removed[0].handle.slot, 128);
            assert_eq!(d2.removed[0].source_position, 127);
            assert_eq!(d2.inserted[0].handle.slot, 129);
            assert_eq!(d2.materialize_terminal().unwrap(), oracle2);
            let invalid = delta(&source, 999000, 1);
            let bad = ComposedSecond::derive(&d1, &invalid, RevisionId::new(2));
            assert!(bad.is_err());
        }
    }

    #[test]
    fn cont49_historical_cancel_and_rebind_parity() {
        use crate::{RelExpr, Value};
        use kernel_schema::{
            RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext,
            SemanticEnvironment, TypeExpr,
        };
        use kernel_semantics::{EquivalenceModule, SemanticRegistry};
        use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};
        let entity_ty = SemanticId::new(949901);
        let relation = SemanticId::new(949902);
        let eq = SemanticId::new(949903);
        let mut registry = SemanticRegistry::default();
        let digest =
            registry.install_equivalence(EquivalenceModule::HistoricalEntityIdExact(entity_ty));
        let mut env = SemanticEnvironment::new(SemanticEnvId::new(949904));
        env.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(949905));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(entity_ty))],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment: env,
        };
        let row = |id: u128| {
            vec![Value::HistoricalEntityId {
                entity_type: entity_ty,
                id: EntityId::new(id),
            }]
        };
        let rows = (0..512).map(|id| row((id % 5) as u128)).collect::<Vec<_>>();
        let ty = RelExpr::Scan(relation)
            .typecheck(&context, &registry)
            .unwrap();
        let source = RelationBaseWitness::build(
            RevisionId::new(0),
            relation,
            &rows,
            ty.clone(),
            &context,
            &registry,
        )
        .unwrap();
        let first = RelationDelta {
            removed: vec![row(0)],
            inserted: vec![row(77)],
            result_type: ty.clone(),
        };
        let second = RelationDelta {
            removed: vec![row(77)],
            inserted: vec![row(88)],
            result_type: ty,
        };
        let o1 = source
            .advance(RevisionId::new(1), &first, &registry)
            .unwrap();
        let o2 = o1.advance(RevisionId::new(2), &second, &registry).unwrap();
        let a = DeltaNormalForm::derive(&source, &first, RevisionId::new(1)).unwrap();
        let b = ComposedSecond::derive(&a, &second, RevisionId::new(2)).unwrap();
        let terminal = b.materialize_terminal().unwrap();
        assert_eq!(terminal.ordered_occurrences, o2.ordered_occurrences);
        assert_eq!(terminal.occurrences, o2.occurrences);
        assert_eq!(
            terminal.historical_postings_snapshot(),
            o2.historical_postings_snapshot()
        );
        for id in [0, 1, 2, 3, 4, 77, 88] {
            assert_eq!(
                terminal.historical_entity_positions(0, EntityId::new(id)),
                o2.historical_entity_positions(0, EntityId::new(id))
            );
        }
    }

    #[test]
    fn cont49_batch_fifo_frontiers_preserve_full_terminal_and_positions() {
        for (set, classes) in [(false, 8), (true, 256)] {
            let (s, registry) = fixture(256, classes, set);
            let (r1, i1, r2, i2) = if set {
                (vec![3, 4], vec![400, 401], vec![400, 401], vec![3, 500])
            } else {
                (
                    vec![0, 1, 1],
                    vec![77, 77, 78],
                    vec![77, 77, 2],
                    vec![77, 79, 1],
                )
            };
            let rows = |vals: Vec<i64>| {
                vals.into_iter()
                    .map(|x| vec![crate::Value::I64(x)])
                    .collect::<Vec<_>>()
            };
            let d1 = RelationDelta {
                removed: rows(r1),
                inserted: rows(i1),
                result_type: s.result_type.clone(),
            };
            let d2 = RelationDelta {
                removed: rows(r2),
                inserted: rows(i2),
                result_type: s.result_type.clone(),
            };
            let original = s.clone();
            let o1 = s.advance(RevisionId::new(1), &d1, &registry).unwrap();
            let o2 = o1.advance(RevisionId::new(2), &d2, &registry).unwrap();
            let first = DeltaNormalForm::derive(&s, &d1, RevisionId::new(1)).unwrap();
            let second = ComposedSecond::derive(&first, &d2, RevisionId::new(2)).unwrap();
            let direct = second.materialize_terminal().unwrap();
            assert_eq!(direct, o2);
            assert_eq!(direct.occurrences, o2.occurrences);
            assert_eq!(
                direct.historical_postings_snapshot(),
                o2.historical_postings_snapshot()
            );
            assert_eq!(s, original);
            let b1 = derive_prefix(&o1, &d2, RevisionId::new(2)).unwrap();
            assert_eq!(second.removed, b1.removed);
            assert_eq!(second.inserted, b1.inserted);
        }
    }

    /// Measured scopes: source → two B1/B2 views → terminal Γ/rank reads;
    /// and the SAME path followed by terminal full witness materialization.
    #[test]
    #[ignore = "CONT49 cumulative two-transition oracle / composed reader / composed full successor"]
    fn cont49_two_stage_matched_benchmark() {
        for (label, set, classes) in [
            ("bag-one", false, 1),
            ("bag-many", false, 64),
            ("set", true, 20000),
        ] {
            for n in [1000usize, 10000, 20000] {
                let (s, reg) = fixture(n, classes, set);
                let d1 = delta(&s, if set { 13 } else { 0 }, 99991);
                let d2 = delta(&s, if set { 14 } else { 0 }, 99992);
                let key = s.canonical_key(&d2.inserted[0]).unwrap();
                let inserted = StableRowHandle {
                    slot: n + 1,
                    generation: 0,
                };
                let mut totals = [0usize; 3];
                for round in 0..22 {
                    for arm in if round % 2 == 0 { [0, 1, 2] } else { [2, 1, 0] } {
                        let start = Instant::now();
                        let mut sum = 0usize;
                        for _ in 0..175 {
                            if arm == 0 {
                                let o1 = s
                                    .advance_with_source_positions(RevisionId::new(1), &d1, &reg)
                                    .unwrap();
                                let o2 = o1
                                    .successor()
                                    .advance_with_source_positions(RevisionId::new(2), &d2, &reg)
                                    .unwrap();
                                sum = sum.wrapping_add(
                                    o2.successor()
                                        .occurrences
                                        .get(&key)
                                        .map_or(0, OccurrenceBucket::len),
                                );
                                sum = sum.wrapping_add(
                                    o2.successor().logical_position_of_handle(inserted).unwrap(),
                                );
                                black_box(o2);
                            } else {
                                let first =
                                    DeltaNormalForm::derive(&s, &d1, RevisionId::new(1)).unwrap();
                                let second =
                                    ComposedSecond::derive(&first, &d2, RevisionId::new(2))
                                        .unwrap();
                                sum = sum.wrapping_add(second.gamma_count(&key));
                                sum = sum.wrapping_add(second.rank(inserted).unwrap());
                                if arm == 2 {
                                    black_box(second.materialize_terminal().unwrap());
                                } else {
                                    black_box(second);
                                }
                            }
                        }
                        black_box(sum);
                        totals[arm] = sum;
                        eprintln!(
                            "CONT49_CUMULATIVE|case={label}|rows={n}|round={round}|arm={}|iterations=175|us={:.6}|sum={sum}",
                            ["oracle", "view", "terminal"][arm],
                            start.elapsed().as_secs_f64() * 1e6 / 175.0
                        );
                    }
                }
                assert_eq!(totals[0], totals[1]);
                assert_eq!(totals[0], totals[2]);
            }
        }
    }
    #[test]
    fn cont50_suffix_frozen_full_successor_matches_eager_and_cont49() {
        for (set, classes) in [(false, 1), (false, 64), (true, 20000)] {
            for n in [1000, 10000, 20000] {
                let (s, registry) = fixture(n, classes, set);
                let d1 = delta(&s, if set { 13 } else { 0 }, 99991);
                let d2 = delta(&s, if set { 14 } else { 0 }, 99992);
                let source_copy = s.clone();
                let first = DeltaNormalForm::derive(&s, &d1, RevisionId::new(1)).unwrap();
                let second = ComposedSecond::derive(&first, &d2, RevisionId::new(2)).unwrap();
                let full = second.materialize_terminal_with_suffix(true).unwrap();
                let reference = second.materialize_terminal().unwrap();
                let oracle = s
                    .advance(RevisionId::new(1), &d1, &registry)
                    .unwrap()
                    .advance(RevisionId::new(2), &d2, &registry)
                    .unwrap();
                assert_eq!(full, reference);
                assert_eq!(full, oracle);
                assert_eq!(s, source_copy);
            }
        }
    }

    #[test]
    #[ignore = "CONT50 full-prefix matched A/B: 22 interleaved rounds"]
    fn cont50_suffix_terminal_matched_benchmark() {
        for (label, set, classes) in [
            ("bag-one", false, 1),
            ("bag-many", false, 64),
            ("set", true, 20000),
        ] {
            for n in [1000usize, 10000, 20000] {
                let (s, _reg) = fixture(n, classes, set);
                let d1 = delta(&s, if set { 13 } else { 0 }, 99991);
                let d2 = delta(&s, if set { 14 } else { 0 }, 99992);
                let key = s.canonical_key(&d2.inserted[0]).unwrap();
                let inserted = StableRowHandle {
                    slot: n + 1,
                    generation: 0,
                };
                for round in 0..22 {
                    for arm in if round % 2 == 0 { [0, 1] } else { [1, 0] } {
                        let start = Instant::now();
                        let mut sum = 0usize;
                        for _ in 0..150 {
                            let first =
                                DeltaNormalForm::derive(&s, &d1, RevisionId::new(1)).unwrap();
                            let second =
                                ComposedSecond::derive(&first, &d2, RevisionId::new(2)).unwrap();
                            sum = sum.wrapping_add(second.gamma_count(&key));
                            sum = sum.wrapping_add(second.rank(inserted).unwrap());
                            let terminal =
                                second.materialize_terminal_with_suffix(arm == 1).unwrap();
                            sum = sum.wrapping_add(terminal.ordered_occurrences.len());
                            black_box(terminal);
                        }
                        black_box(sum);
                        eprintln!(
                            "CONT50_TERMINAL|case={label}|rows={n}|round={round}|arm={}|iterations=150|us={:.6}|sum={sum}",
                            ["CONT49", "CONT50"][arm],
                            start.elapsed().as_secs_f64() * 1e6 / 150.0
                        );
                    }
                }
            }
        }
    }

    #[test]
    #[ignore = "CONT49 same-scope old DNF and composed DNF matched A/B"]
    fn cont49_old_dnf_vs_composed_matched_benchmark() {
        for (label, set, classes) in [
            ("bag-one", false, 1),
            ("bag-many", false, 64),
            ("set", true, 20000),
        ] {
            for n in [1000usize, 10000, 20000] {
                let (s, _reg) = fixture(n, classes, set);
                let d1 = delta(&s, if set { 13 } else { 0 }, 99991);
                let d2 = delta(&s, if set { 14 } else { 0 }, 99992);
                let key = s.canonical_key(&d2.inserted[0]).unwrap();
                let inserted = StableRowHandle {
                    slot: n + 1,
                    generation: 0,
                };
                for round in 0..22 {
                    for arm in if round % 2 == 0 {
                        [0, 1, 2, 3]
                    } else {
                        [3, 2, 1, 0]
                    } {
                        let t = Instant::now();
                        let mut sum = 0usize;
                        for _ in 0..150 {
                            if arm < 2 {
                                let first = DeltaNormalForm::derive(&s, &d1, RevisionId::new(1))
                                    .unwrap()
                                    .materialize()
                                    .unwrap();
                                let second =
                                    DeltaNormalForm::derive(&first, &d2, RevisionId::new(2))
                                        .unwrap();
                                sum = sum.wrapping_add(second.gamma_count(&key));
                                sum = sum.wrapping_add(second.rank(inserted).unwrap());
                                if arm == 1 {
                                    black_box(second.materialize().unwrap());
                                } else {
                                    black_box(second);
                                }
                            } else {
                                let first =
                                    DeltaNormalForm::derive(&s, &d1, RevisionId::new(1)).unwrap();
                                let second =
                                    ComposedSecond::derive(&first, &d2, RevisionId::new(2))
                                        .unwrap();
                                sum = sum.wrapping_add(second.gamma_count(&key));
                                sum = sum.wrapping_add(second.rank(inserted).unwrap());
                                if arm == 3 {
                                    black_box(second.materialize_terminal().unwrap());
                                } else {
                                    black_box(second);
                                }
                            }
                        }
                        black_box(sum);
                        eprintln!(
                            "CONT49_EQUAL_SCOPE|case={label}|rows={n}|round={round}|arm={}|iterations=150|us={:.6}|sum={sum}",
                            ["old-view", "old-terminal", "new-view", "new-terminal"][arm],
                            t.elapsed().as_secs_f64() * 1e6 / 150.0
                        );
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod cont51_flat;
