//! CONT48, candidate B2: source-bound delta normal form, NOT accepted.
//! B1 is unchanged. The view owns no duplicate occurrence/ordered/historical roots.
//! Full materialization is explicitly costed, never hidden outside a benchmark.
use super::*;

#[derive(Debug, Default)]
struct HistoricalPatch {
    removed: BTreeSet<StableRowHandle>,
    inserted: Vec<StableRowHandle>,
}

/// A single bounded view of an accepted B1 certificate over one immutable source.
/// No nested overlays, no self-advancement, no second authoritative row world.
#[derive(Debug)]
struct DeltaNormalForm<'a> {
    prefix: AcceptedOccurrencePrefix<'a>,
    removed_positions_sorted: Vec<usize>,
    historical_touched: BTreeMap<(usize, EntityId), HistoricalPatch>,
}

impl<'a> DeltaNormalForm<'a> {
    fn from_prefix(prefix: AcceptedOccurrencePrefix<'a>) -> Result<Self, RelQueryError> {
        let mut removed_positions_sorted = prefix
            .removed
            .iter()
            .map(|occ| occ.source_position)
            .collect::<Vec<_>>();
        removed_positions_sorted.sort_unstable();
        if removed_positions_sorted.windows(2).any(|p| p[0] == p[1]) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let mut historical_touched = BTreeMap::<(usize, EntityId), HistoricalPatch>::new();
        for removal in &prefix.removed {
            for (column, value) in prefix.delta.removed[removal.delta_row_index]
                .iter()
                .enumerate()
            {
                crate::relation_state::for_each_indexed_entity(value, |id| {
                    historical_touched
                        .entry((column, id))
                        .or_default()
                        .removed
                        .insert(removal.handle);
                });
            }
        }
        for insertion in &prefix.inserted {
            for (column, value) in prefix.delta.inserted[insertion.delta_row_index]
                .iter()
                .enumerate()
            {
                crate::relation_state::for_each_indexed_entity(value, |id| {
                    historical_touched
                        .entry((column, id))
                        .or_default()
                        .inserted
                        .push(insertion.handle);
                });
            }
        }
        Ok(Self {
            prefix,
            removed_positions_sorted,
            historical_touched,
        })
    }

    fn derive(
        source: &'a RelationBaseWitness,
        delta: &'a RelationDelta,
        target: RevisionId,
    ) -> Result<Self, RelQueryError> {
        Self::from_prefix(derive_prefix(source, delta, target)?)
    }

    fn certifies(
        &self,
        source: &RelationBaseWitness,
        target: RevisionId,
        delta: &RelationDelta,
    ) -> bool {
        self.prefix.certifies(source, target, delta)
    }

    /// Semantic class multiplicity: no Γ-root copy or second canonicalization.
    fn gamma_count(&self, key: &CanonicalRowKey) -> usize {
        let source = self
            .prefix
            .source
            .occurrences
            .get(key)
            .map_or(0, OccurrenceBucket::len);
        match self.prefix.touched.get(key) {
            Some(change) => source - change.removed + change.inserted.len(),
            None => source,
        }
    }

    /// Borrowed, lazy FIFO projection. No Vec of N source occurrences.
    fn gamma_handles(&self, key: &CanonicalRowKey) -> impl Iterator<Item = StableRowHandle> + '_ {
        let removed = self.prefix.touched.get(key).map_or(0, |c| c.removed);
        let source = self
            .prefix
            .source
            .occurrences
            .get(key)
            .into_iter()
            .flat_map(OccurrenceBucket::iter)
            .copied()
            .skip(removed);
        let inserted = self
            .prefix
            .touched
            .get(key)
            .into_iter()
            .flat_map(|c| c.inserted.iter().copied());
        source.chain(inserted)
    }

    /// A handle present only in B1's appended interval must have generation 0.
    fn is_new(&self, handle: StableRowHandle) -> bool {
        handle.generation == 0
            && handle.slot >= self.prefix.source.next_occurrence_slot
            && handle.slot < self.prefix.next_slot
    }

    /// Order rank in successor, without an eager ordered persistent index.
    fn rank(&self, handle: StableRowHandle) -> Option<usize> {
        if self.is_new(handle) {
            return Some(
                self.prefix.source.ordered_occurrences.len() - self.prefix.removed.len()
                    + (handle.slot - self.prefix.source.next_occurrence_slot),
            );
        }
        let source_rank = self.prefix.source.ordered_occurrences.rank_of(&handle)?;
        if self
            .removed_positions_sorted
            .binary_search(&source_rank)
            .is_ok()
        {
            return None;
        }
        let prior_removed = self
            .removed_positions_sorted
            .partition_point(|p| *p < source_rank);
        Some(source_rank - prior_removed)
    }

    /// Key membership. Returns only borrowed source or B1-class keys.
    fn key(&self, handle: StableRowHandle) -> Option<&CanonicalRowKey> {
        if self.is_new(handle) {
            return self
                .prefix
                .touched
                .iter()
                .find(|(_, frontier)| frontier.inserted.contains(&handle))
                .map(|(key, _)| key);
        }
        self.rank(handle)?;
        self.prefix.source.ordered_occurrences.get(&handle)
    }

    fn historical_count(&self, column: usize, id: EntityId) -> usize {
        let source = self
            .prefix
            .source
            .historical_entity_occurrence_count(column, id);
        match self.historical_touched.get(&(column, id)) {
            Some(p) => source - p.removed.len() + p.inserted.len(),
            None => source,
        }
    }

    fn historical_positions(&self, column: usize, id: EntityId) -> Vec<usize> {
        let patch = self.historical_touched.get(&(column, id));
        let old = self
            .prefix
            .source
            .entity_postings
            .handles(column, id)
            .into_iter();
        let new = patch.into_iter().flat_map(|p| p.inserted.iter().copied());
        old.filter(|h| patch.is_none_or(|p| !p.removed.contains(h)))
            .chain(new)
            .filter_map(|h| self.rank(h))
            .collect()
    }

    /// Deliberately explicit eager conversion for a future transition requiring
    /// concrete RelationBaseWitness. This is NOT free, and MUST be benchmarked.
    fn materialize(self) -> Result<RelationBaseWitness, RelQueryError> {
        let source = self.prefix.source;
        let mut occurrences = source.occurrences.clone();
        for (key, change) in &self.prefix.touched {
            let mut bucket = occurrences
                .get(key)
                .cloned()
                .unwrap_or_else(|| OccurrenceBucket::from_vec(Vec::new()));
            if change.removed > bucket.len() {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            bucket.drop_prefix(change.removed);
            for &h in &change.inserted {
                bucket.push(h);
            }
            if bucket.is_empty() {
                occurrences.remove(key);
            } else {
                occurrences.insert(key.clone(), bucket);
            }
        }
        let mut ordered = source.ordered_occurrences.clone();
        for removal in &self.prefix.removed {
            if ordered.remove(&removal.handle).is_none() {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
        }
        for (key, frontier) in &self.prefix.touched {
            for &id in &frontier.inserted {
                if ordered.insert(id, key.clone()).is_some() {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
            }
        }
        let entity_postings = source.advance_entity_postings(
            self.prefix.delta,
            &self
                .prefix
                .removed
                .iter()
                .map(|r| r.handle)
                .collect::<Vec<_>>(),
            &self
                .prefix
                .inserted
                .iter()
                .map(|r| r.handle)
                .collect::<Vec<_>>(),
        )?;
        Ok(RelationBaseWitness {
            revision: self.prefix.target,
            relation: source.relation,
            result_type: source.result_type.clone(),
            semantic_context: source.semantic_context.clone(),
            content: Arc::new(crate::relation_state::RelationBaseContent {
                canonicalizers: source.canonicalizers.clone(),
                occurrences,
                ordered_occurrences: ordered,
                entity_postings,
                next_occurrence_slot: self.prefix.next_slot,
            }),
            authority: Arc::new(()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{RelExpr, Row, Value};
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
        TypeExpr,
    };
    use kernel_semantics::{EquivalenceModule, SemanticRegistry};
    use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};
    use std::{hint::black_box, time::Instant};

    pub(super) fn fixture(
        n: usize,
        classes: usize,
        set: bool,
    ) -> (RelationBaseWitness, SemanticRegistry) {
        let eq = SemanticId::new(9480);
        let relation = SemanticId::new(9481);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut env = SemanticEnvironment::new(SemanticEnvId::new(9480));
        env.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(9480));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: if set {
                    RelationSemantics::Set {
                        column_equivalences: vec![eq],
                    }
                } else {
                    RelationSemantics::Bag {
                        column_equivalences: vec![eq],
                    }
                },
            })
            .unwrap();
        let ctx = SemanticContext {
            schema,
            environment: env,
        };
        let rows = (0..n)
            .map(|i| vec![Value::I64((i % classes) as i64)])
            .collect::<Vec<Row>>();
        let ty = RelExpr::Scan(relation).typecheck(&ctx, &registry).unwrap();
        (
            RelationBaseWitness::build(RevisionId::new(0), relation, &rows, ty, &ctx, &registry)
                .unwrap(),
            registry,
        )
    }

    pub(super) fn delta(s: &RelationBaseWitness, removed: i64, inserted: i64) -> RelationDelta {
        RelationDelta {
            removed: vec![vec![Value::I64(removed)]],
            inserted: vec![vec![Value::I64(inserted)]],
            result_type: s.result_type.clone(),
        }
    }

    fn validate_view(s: &RelationBaseWitness, d: &RelationDelta, reg: &SemanticRegistry) {
        let target = RevisionId::new(s.revision.raw() + 1);
        let v = DeltaNormalForm::derive(s, d, target).unwrap();
        let oracle = s.advance_with_source_positions(target, d, reg).unwrap();
        let o = oracle.successor();
        assert!(v.certifies(s, target, d));
        assert!(!v.certifies(s, RevisionId::new(target.raw() + 1), d));
        assert_eq!(v.prefix.next_slot, o.next_occurrence_slot);
        assert_eq!(
            v.prefix
                .removed
                .iter()
                .map(|r| r.handle)
                .collect::<Vec<_>>(),
            oracle.removed_handles()
        );
        for (key, ob) in &o.occurrences {
            assert_eq!(v.gamma_count(key), ob.len());
            assert_eq!(
                v.gamma_handles(key).collect::<Vec<_>>(),
                ob.iter().copied().collect::<Vec<_>>()
            );
        }
        for (key, _) in &s.occurrences {
            let count = o.occurrences.get(key).map_or(0, OccurrenceBucket::len);
            assert_eq!(v.gamma_count(key), count);
        }
        for (&id, key) in &o.ordered_occurrences {
            assert_eq!(v.rank(id), o.ordered_occurrences.rank_of(&id));
            assert_eq!(v.key(id), Some(key));
        }
        for r in &v.prefix.removed {
            assert_eq!(v.rank(r.handle), None);
            assert_eq!(v.key(r.handle), None);
        }
        let materialized = DeltaNormalForm::derive(s, d, target)
            .unwrap()
            .materialize()
            .unwrap();
        assert_eq!(materialized, *o);
        assert_eq!(
            materialized.historical_postings_snapshot(),
            o.historical_postings_snapshot()
        );
    }

    #[test]
    fn cont48_delta_normal_readers_source_bounded_and_continuation() {
        for (set, classes) in [(false, 1), (false, 64), (true, 2048)] {
            let (s, reg) = fixture(2048, classes, set);
            let d = delta(&s, if set { 19 } else { 0 }, 199991);
            validate_view(&s, &d, &reg);
            let next = DeltaNormalForm::derive(&s, &d, RevisionId::new(1))
                .unwrap()
                .materialize()
                .unwrap();
            let d2 = delta(&next, if set { 13 } else { 0 }, 199992);
            validate_view(&next, &d2, &reg);
            assert_eq!(s.revision, RevisionId::new(0));
        }
    }

    #[test]
    fn cont48_historical_projection_matches_oracle() {
        let entity_ty = SemanticId::new(9490);
        let rel = SemanticId::new(9491);
        let eq_num = SemanticId::new(9492);
        let eq_hist = SemanticId::new(9493);
        let mut registry = SemanticRegistry::default();
        let num_d = registry.install_equivalence(EquivalenceModule::I64Exact);
        let hist_d =
            registry.install_equivalence(EquivalenceModule::HistoricalEntityIdExact(entity_ty));
        let mut env = SemanticEnvironment::new(SemanticEnvId::new(9490));
        env.pin_module(eq_num, num_d);
        env.pin_module(eq_hist, hist_d);
        let mut schema = Schema::new(SchemaRevisionId::new(9490));
        schema
            .define_relation(RelationDef {
                id: rel,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::I64),
                    TypeExpr::Scalar(ScalarType::HistoricalEntityId(entity_ty)),
                ],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![eq_num, eq_hist],
                },
            })
            .unwrap();
        let ctx = SemanticContext {
            schema,
            environment: env,
        };
        let row = |n: i64, id: u128| {
            vec![
                Value::I64(n),
                Value::HistoricalEntityId {
                    entity_type: entity_ty,
                    id: EntityId::new(id),
                },
            ]
        };
        let rows = (0..256)
            .map(|i| row((i % 7) as i64, (i % 4) as u128))
            .collect::<Vec<_>>();
        let ty = RelExpr::Scan(rel).typecheck(&ctx, &registry).unwrap();
        let source =
            RelationBaseWitness::build(RevisionId::new(0), rel, &rows, ty, &ctx, &registry)
                .unwrap();
        let d = RelationDelta {
            removed: vec![row(0, 0), row(1, 1)],
            inserted: vec![row(90, 0), row(91, 9)],
            result_type: source.result_type.clone(),
        };
        let target = RevisionId::new(1);
        let view = DeltaNormalForm::derive(&source, &d, target).unwrap();
        let old = source
            .advance_with_source_positions(target, &d, &registry)
            .unwrap();
        for id in [0, 1, 2, 3, 9, 900] {
            let eid = EntityId::new(id);
            assert_eq!(
                view.historical_count(1, eid),
                old.successor().historical_entity_occurrence_count(1, eid)
            );
            assert_eq!(
                view.historical_positions(1, eid),
                old.successor().historical_entity_positions(1, eid)
            );
        }
        validate_view(&source, &d, &registry);
    }

    /// Three comparable terminal workloads: successor consumer, explicit eager freeze,
    /// and source + delta-normal + bounded observable reads. No hidden materialization.
    #[test]
    #[ignore = "CONT48 measured B1+B2+reader and B1+B2+materialization; --release --ignored"]
    fn cont48_cumulative_with_readers_bench() {
        for (label, set, classes) in [
            ("bag-one", false, 1),
            ("bag-many", false, 64),
            ("set", true, 20000),
        ] {
            for n in [1000usize, 10000, 20000] {
                let (source, reg) = fixture(n, classes, set);
                let d = delta(&source, if set { 13 } else { 0 }, 99991);
                let key_old = source.canonical_key(&d.removed[0]).unwrap();
                let key_new = source.canonical_key(&d.inserted[0]).unwrap();
                validate_view(&source, &d, &reg);
                let repeats = 350;
                for round in 0..11 {
                    for arm in if round % 2 == 0 {
                        ["view", "oracle", "freeze"]
                    } else {
                        ["freeze", "oracle", "view"]
                    } {
                        let timer = Instant::now();
                        let mut checksum = 0usize;
                        for _ in 0..repeats {
                            if arm == "oracle" {
                                let oracle = source
                                    .advance_with_source_positions(RevisionId::new(1), &d, &reg)
                                    .unwrap();
                                let o = oracle.successor();
                                checksum = checksum.wrapping_add(
                                    o.occurrences.get(&key_new).map_or(0, OccurrenceBucket::len),
                                );
                                checksum = checksum.wrapping_add(
                                    o.occurrences.get(&key_old).map_or(0, OccurrenceBucket::len),
                                );
                                checksum = checksum.wrapping_add(
                                    o.logical_position_of_handle(StableRowHandle {
                                        slot: n,
                                        generation: 0,
                                    })
                                    .unwrap(),
                                );
                                black_box(oracle);
                            } else if arm == "freeze" {
                                let v = DeltaNormalForm::derive(&source, &d, RevisionId::new(1))
                                    .unwrap();
                                checksum = checksum.wrapping_add(v.gamma_count(&key_old));
                                checksum = checksum.wrapping_add(v.gamma_count(&key_new));
                                checksum = checksum.wrapping_add(
                                    v.rank(StableRowHandle {
                                        slot: n,
                                        generation: 0,
                                    })
                                    .unwrap(),
                                );
                                black_box(v.materialize().unwrap());
                            } else {
                                let v = DeltaNormalForm::derive(&source, &d, RevisionId::new(1))
                                    .unwrap();
                                checksum = checksum.wrapping_add(v.gamma_count(&key_old));
                                checksum = checksum.wrapping_add(v.gamma_count(&key_new));
                                checksum = checksum.wrapping_add(
                                    v.rank(StableRowHandle {
                                        slot: n,
                                        generation: 0,
                                    })
                                    .unwrap(),
                                );
                                black_box(v);
                            }
                        }
                        black_box(checksum);
                        eprintln!(
                            "CONT48_CUMULATIVE|case={label}|rows={n}|round={round}|arm={arm}|iterations={repeats}|us={:.6}|sum={checksum}",
                            timer.elapsed().as_secs_f64() * 1e6 / repeats as f64
                        );
                    }
                }
            }
        }
    }
    /// A real two-transition gate: materializing the intermediate DNF source is mandatory,
    /// because the accepted B1 reads a concrete RelationBaseWitness.
    #[test]
    #[ignore = "CONT48 two-step cumulative continuation benchmark; --release --ignored"]
    fn cont48_two_step_continuation_bench() {
        for (label, set, classes) in [
            ("bag-one", false, 1),
            ("bag-many", false, 64),
            ("set", true, 20000),
        ] {
            for n in [1000usize, 10000, 20000] {
                let (source, registry) = fixture(n, classes, set);
                let first = delta(&source, if set { 13 } else { 0 }, 99991);
                let second = delta(&source, if set { 14 } else { 0 }, 99992);
                let new_key = source.canonical_key(&second.inserted[0]).unwrap();
                let target1 = RevisionId::new(1);
                let target2 = RevisionId::new(2);
                let c1 = DeltaNormalForm::derive(&source, &first, target1)
                    .unwrap()
                    .materialize()
                    .unwrap();
                let dnf2 = DeltaNormalForm::derive(&c1, &second, target2).unwrap();
                let legacy1 = source
                    .advance_with_source_positions(target1, &first, &registry)
                    .unwrap();
                let legacy2 = legacy1
                    .successor()
                    .advance_with_source_positions(target2, &second, &registry)
                    .unwrap();
                assert_eq!(
                    dnf2.gamma_count(&new_key),
                    legacy2
                        .successor()
                        .occurrences
                        .get(&new_key)
                        .map_or(0, OccurrenceBucket::len)
                );
                assert_eq!(
                    dnf2.rank(StableRowHandle {
                        slot: n + 1,
                        generation: 0
                    }),
                    legacy2
                        .successor()
                        .logical_position_of_handle(StableRowHandle {
                            slot: n + 1,
                            generation: 0
                        })
                );
                assert_eq!(dnf2.materialize().unwrap(), *legacy2.successor());
                let repeats = 275;
                for round in 0..11 {
                    for arm in if round % 2 == 0 {
                        ["two-view", "two-oracle", "two-freeze"]
                    } else {
                        ["two-freeze", "two-oracle", "two-view"]
                    } {
                        let timer = Instant::now();
                        let mut checksum = 0usize;
                        for _ in 0..repeats {
                            if arm == "two-oracle" {
                                let prior = source
                                    .advance_with_source_positions(target1, &first, &registry)
                                    .unwrap();
                                let terminal = prior
                                    .successor()
                                    .advance_with_source_positions(target2, &second, &registry)
                                    .unwrap();
                                checksum = checksum.wrapping_add(
                                    terminal
                                        .successor()
                                        .occurrences
                                        .get(&new_key)
                                        .map_or(0, OccurrenceBucket::len),
                                );
                                checksum = checksum.wrapping_add(
                                    terminal
                                        .successor()
                                        .logical_position_of_handle(StableRowHandle {
                                            slot: n + 1,
                                            generation: 0,
                                        })
                                        .unwrap(),
                                );
                                black_box(terminal);
                            } else {
                                let v1 = DeltaNormalForm::derive(&source, &first, target1).unwrap();
                                let next = v1.materialize().unwrap();
                                let v2 = DeltaNormalForm::derive(&next, &second, target2).unwrap();
                                checksum = checksum.wrapping_add(v2.gamma_count(&new_key));
                                checksum = checksum.wrapping_add(
                                    v2.rank(StableRowHandle {
                                        slot: n + 1,
                                        generation: 0,
                                    })
                                    .unwrap(),
                                );
                                if arm == "two-freeze" {
                                    black_box(v2.materialize().unwrap());
                                } else {
                                    black_box(v2);
                                }
                            }
                        }
                        black_box(checksum);
                        eprintln!(
                            "CONT48_CONTINUATION|case={label}|rows={n}|round={round}|arm={arm}|iterations={repeats}|us={:.6}|sum={checksum}",
                            timer.elapsed().as_secs_f64() * 1e6 / repeats as f64
                        );
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod cont49_composed;
