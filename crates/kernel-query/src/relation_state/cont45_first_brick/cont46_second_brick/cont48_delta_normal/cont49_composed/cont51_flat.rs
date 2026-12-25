//! CONT51: flat normal form for arbitrarily many occurrence transitions.
//! B1 untouched; this is a test-only independent algorithmic B2 research path.
use super::*;
use std::collections::VecDeque;

#[derive(Debug, Default)]
struct NetClass {
    drop_original: usize,
    appended: VecDeque<StableRowHandle>,
}
#[derive(Debug)]
struct Created {
    key: CanonicalRowKey,
    alive: bool,
}
#[derive(Debug)]
struct FlatChain<'a> {
    source: &'a RelationBaseWitness,
    revision: RevisionId,
    next_slot: usize,
    classes: BTreeMap<CanonicalRowKey, NetClass>,
    removed_root: BTreeSet<StableRowHandle>,
    removed_ranks: Vec<usize>,
    created: Vec<Created>,
    live_new: usize,
    historical: BTreeMap<(usize, EntityId), HistoricalPatch>,
    typed_historical: BTreeMap<(usize, kernel_types::SemanticId, EntityId), HistoricalPatch>,
}
impl<'a> FlatChain<'a> {
    fn from_accepted(p: AcceptedOccurrencePrefix<'a>) -> Self {
        let mut out = Self {
            source: p.source,
            revision: p.source.revision,
            next_slot: p.source.next_occurrence_slot,
            classes: BTreeMap::new(),
            removed_root: BTreeSet::new(),
            removed_ranks: vec![],
            created: vec![],
            live_new: 0,
            historical: BTreeMap::new(),
            typed_historical: BTreeMap::new(),
        };
        out.commit(
            p.delta,
            p.target,
            p.removed,
            p.inserted,
            p.touched,
            p.next_slot,
        );
        out
    }
    fn gamma_count(&self, key: &CanonicalRowKey) -> usize {
        let n = self
            .source
            .occurrences
            .get(key)
            .map_or(0, OccurrenceBucket::len);
        self.classes
            .get(key)
            .map_or(n, |c| n - c.drop_original + c.appended.len())
    }
    fn gamma_handles(&self, key: &CanonicalRowKey) -> impl Iterator<Item = StableRowHandle> + '_ {
        let drop = self.classes.get(key).map_or(0, |c| c.drop_original);
        self.source
            .occurrences
            .get(key)
            .into_iter()
            .flat_map(OccurrenceBucket::iter)
            .copied()
            .skip(drop)
            .chain(
                self.classes
                    .get(key)
                    .into_iter()
                    .flat_map(|c| c.appended.iter().copied()),
            )
    }
    fn created_index(&self, h: StableRowHandle) -> Option<usize> {
        if h.generation != 0 {
            return None;
        }
        let ix = h.slot.checked_sub(self.source.next_occurrence_slot)?;
        (ix < self.created.len()).then_some(ix)
    }
    fn rank(&self, h: StableRowHandle) -> Option<usize> {
        if let Some(ix) = self.created_index(h) {
            if !self.created[ix].alive {
                return None;
            }
            return Some(
                self.source.ordered_occurrences.len() - self.removed_root.len()
                    + self.created[..ix].iter().filter(|e| e.alive).count(),
            );
        }
        if self.removed_root.contains(&h) {
            return None;
        }
        let r = self.source.ordered_occurrences.rank_of(&h)?;
        Some(r - self.removed_ranks.partition_point(|x| *x < r))
    }
    // The newest stable handle has no created successors. For FIFO churn this
    // is the common case; its successor rank is determined by live cardinality,
    // without re-counting the complete created prefix.
    fn rank_latest_or_general(&self, h: StableRowHandle) -> Option<usize> {
        if let Some(ix) = self.created_index(h) {
            if self.created[ix].alive && ix.checked_add(1)? == self.created.len() {
                let retained_source = self
                    .source
                    .ordered_occurrences
                    .len()
                    .checked_sub(self.removed_root.len())?;
                return retained_source.checked_add(self.live_new.checked_sub(1)?);
            }
        }
        self.rank(h)
    }

    fn key(&self, h: StableRowHandle) -> Option<&CanonicalRowKey> {
        if let Some(ix) = self.created_index(h) {
            return self.created[ix].alive.then_some(&self.created[ix].key);
        }
        if self.removed_root.contains(&h) {
            return None;
        }
        self.source.ordered_occurrences.get(&h)
    }
    fn historical_positions(&self, column: usize, id: EntityId) -> Vec<usize> {
        let coord = (column, id);
        let patch = self.historical.get(&coord);
        self.source
            .entity_postings
            .handles(column, id)
            .into_iter()
            .filter(|h| patch.is_none_or(|p| !p.removed.contains(h)))
            .chain(patch.into_iter().flat_map(|p| p.inserted.iter().copied()))
            .filter_map(|h| self.rank(h))
            .collect()
    }
    // Exact source-addressed selection for the normalized FIFO frontier:
    // original surviving suffix ++ surviving appended suffix.
    fn fifo_handle_at(
        &self,
        key: &CanonicalRowKey,
        logical_offset: usize,
    ) -> Option<StableRowHandle> {
        let net = self.classes.get(key);
        let original = self.source.occurrences.get(key);
        let dropped = net.map_or(0, |c| c.drop_original);
        let survivors = original
            .map_or(0, OccurrenceBucket::len)
            .checked_sub(dropped)?;
        if logical_offset < survivors {
            let bucket = original?;
            return bucket.get(dropped.checked_add(logical_offset)?).copied();
        }
        net?.appended.get(logical_offset - survivors).copied()
    }

    // Proof obligation: all rejection cases are checked before modifying `self`.
    fn advance(
        &mut self,
        delta: &RelationDelta,
        target: RevisionId,
    ) -> Result<(Vec<RemovedOccurrence>, Vec<InsertedOccurrence>), RelQueryError> {
        self.advance_with_fifo_mode(delta, target, false)
    }

    fn advance_direct_fifo(
        &mut self,
        delta: &RelationDelta,
        target: RevisionId,
    ) -> Result<(Vec<RemovedOccurrence>, Vec<InsertedOccurrence>), RelQueryError> {
        self.advance_with_fifo_mode(delta, target, true)
    }

    fn advance_with_fifo_mode(
        &mut self,
        delta: &RelationDelta,
        target: RevisionId,
        direct_fifo: bool,
    ) -> Result<(Vec<RemovedOccurrence>, Vec<InsertedOccurrence>), RelQueryError> {
        if delta.result_type != self.source.result_type {
            return Err(RelQueryError::TypeMismatch);
        }
        let set = matches!(
            self.source.result_type.semantics,
            kernel_schema::RelationSemantics::Set { .. }
        );
        let mut touched = BTreeMap::<CanonicalRowKey, ClassFrontier>::new();
        let mut removed = Vec::with_capacity(delta.removed.len());
        let mut inserted = Vec::with_capacity(delta.inserted.len());
        for (ix, row) in delta.removed.iter().enumerate() {
            let key = self.source.canonical_key(row)?;
            let f = touched.entry(key.clone()).or_insert_with(|| ClassFrontier {
                removed: 0,
                inserted: vec![],
            });
            let h = if direct_fifo {
                self.fifo_handle_at(&key, f.removed)
            } else {
                self.gamma_handles(&key).nth(f.removed)
            }
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let p = (if direct_fifo {
                self.rank_latest_or_general(h)
            } else {
                self.rank(h)
            })
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            if self.key(h) != Some(&key) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            f.removed += 1;
            removed.push(RemovedOccurrence {
                handle: h,
                source_position: p,
                delta_row_index: ix,
            });
        }
        let mut next = self.next_slot;
        for (ix, row) in delta.inserted.iter().enumerate() {
            let key = self.source.canonical_key(row)?;
            let f = touched.entry(key.clone()).or_insert_with(|| ClassFrontier {
                removed: 0,
                inserted: vec![],
            });
            let rest = self
                .gamma_count(&key)
                .checked_sub(f.removed)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            if set && (rest != 0 || !f.inserted.is_empty()) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            let following = next
                .checked_add(1)
                .ok_or(RelQueryError::DerivedIdentityExhausted)?;
            f.inserted.push(StableRowHandle {
                slot: next,
                generation: 0,
            });
            inserted.push(InsertedOccurrence {
                handle: StableRowHandle {
                    slot: next,
                    generation: 0,
                },
                delta_row_index: ix,
            });
            next = following;
        }
        self.commit(
            delta,
            target,
            removed.clone(),
            inserted.clone(),
            touched,
            next,
        );
        Ok((removed, inserted))
    }
    fn commit(
        &mut self,
        delta: &RelationDelta,
        target: RevisionId,
        removed: Vec<RemovedOccurrence>,
        inserted: Vec<InsertedOccurrence>,
        touched: BTreeMap<CanonicalRowKey, ClassFrontier>,
        next: usize,
    ) {
        for (key, f) in &touched {
            let c = self.classes.entry(key.clone()).or_default();
            let source_n = self
                .source
                .occurrences
                .get(key)
                .map_or(0, OccurrenceBucket::len);
            for _ in 0..f.removed {
                if c.drop_original < source_n {
                    c.drop_original += 1;
                } else {
                    c.appended.pop_front().expect("admission checked FIFO");
                }
            }
            c.appended.extend(f.inserted.iter().copied());
        }
        for r in &removed {
            if let Some(ix) = self.created_index(r.handle) {
                self.created[ix].alive = false;
                self.live_new -= 1;
            } else {
                let p = self.source.ordered_occurrences.rank_of(&r.handle).unwrap();
                self.removed_root.insert(r.handle);
                let ix = self.removed_ranks.partition_point(|x| *x < p);
                self.removed_ranks.insert(ix, p);
            }
            for (col, v) in delta.removed[r.delta_row_index].iter().enumerate() {
                crate::relation_state::for_each_indexed_entity(v, |id| {
                    self.historical
                        .entry((col, id))
                        .or_default()
                        .removed
                        .insert(r.handle);
                });
                crate::relation_state::for_each_typed_indexed_entity(v, |ty, id| {
                    self.typed_historical
                        .entry((col, ty, id))
                        .or_default()
                        .removed
                        .insert(r.handle);
                });
            }
        }
        let mut fresh = BTreeMap::new();
        for (key, f) in &touched {
            for &h in &f.inserted {
                fresh.insert(h, key.clone());
            }
        }
        for r in &inserted {
            self.created.push(Created {
                key: fresh.remove(&r.handle).unwrap(),
                alive: true,
            });
            self.live_new += 1;
            for (col, v) in delta.inserted[r.delta_row_index].iter().enumerate() {
                crate::relation_state::for_each_indexed_entity(v, |id| {
                    self.historical
                        .entry((col, id))
                        .or_default()
                        .inserted
                        .push(r.handle);
                });
                crate::relation_state::for_each_typed_indexed_entity(v, |ty, id| {
                    self.typed_historical
                        .entry((col, ty, id))
                        .or_default()
                        .inserted
                        .push(r.handle);
                });
            }
        }
        self.next_slot = next;
        self.revision = target;
    }
    // A source-borrowed FIFO terminal root has the same extensional handle list as
    // a full collect, but retains source PersistentVec pages by Arc.  In particular,
    // the number of untouched handles does not affect construction cost.
    fn materialize(&self) -> Result<RelationBaseWitness, RelQueryError> {
        self.materialize_with_segmented_fifo(true)
    }

    fn materialize_with_ordered_batch(
        &self,
        batch: bool,
    ) -> Result<RelationBaseWitness, RelQueryError> {
        self.materialize_with_modes(true, batch)
    }

    fn materialize_with_segmented_fifo(
        &self,
        segmented: bool,
    ) -> Result<RelationBaseWitness, RelQueryError> {
        self.materialize_with_modes(segmented, false)
    }

    fn materialize_with_modes(
        &self,
        segmented: bool,
        ordered_batch: bool,
    ) -> Result<RelationBaseWitness, RelQueryError> {
        let mut occurrences = self.source.occurrences.clone();
        for key in self.classes.keys() {
            let net = &self.classes[key];
            let source = self.source.occurrences.get(key);
            let original_len = source.map_or(0, OccurrenceBucket::len);
            if net.drop_original > original_len {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            let survivors = original_len - net.drop_original;
            if survivors == 0 && net.appended.is_empty() {
                occurrences.remove(key);
            } else if segmented {
                let mut next = source.cloned().unwrap_or_else(OccurrenceBucket::empty);
                next.drop_prefix(net.drop_original);
                for &h in &net.appended {
                    next.push(h);
                }
                occurrences.insert(key.clone(), next);
            } else {
                // CONT51 reference algorithm, retained ONLY for matched testing.
                let handles: Vec<_> = self.gamma_handles(key).collect();
                occurrences.insert(key.clone(), OccurrenceBucket::from_vec(handles));
            }
        }
        let mut ordered = self.source.ordered_occurrences.clone();
        if ordered_batch {
            // B1/B2 certifies exact deleted handles. The source root is immutable,
            // and all created handles have slots beyond source.next_occurrence_slot.
            // First share paths for sorted removals, then append the monotone suffix.
            if self
                .removed_root
                .iter()
                .any(|h| !self.source.ordered_occurrences.contains_key(h))
            {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            let removals: Vec<_> = self
                .removed_root
                .iter()
                .copied()
                .map(|h| (h, None))
                .collect();
            if !ordered.patch_sorted_unique_owned(&removals) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            let suffix: Vec<_> = self
                .created
                .iter()
                .enumerate()
                .filter(|(_, c)| c.alive)
                .map(|(ix, c)| {
                    (
                        StableRowHandle {
                            slot: self.source.next_occurrence_slot + ix,
                            generation: 0,
                        },
                        c.key.clone(),
                    )
                })
                .collect();
            if !ordered.append_disjoint_sorted_suffix(suffix) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
        } else {
            for h in &self.removed_root {
                if ordered.remove(h).is_none() {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
            }
            for (ix, c) in self.created.iter().enumerate() {
                if c.alive {
                    let h = StableRowHandle {
                        slot: self.source.next_occurrence_slot + ix,
                        generation: 0,
                    };
                    if ordered.insert(h, c.key.clone()).is_some() {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                }
            }
        }
        let mut entity_postings = self.source.entity_postings.clone();
        for (&(column, ty, id), patch) in &self.typed_historical {
            let mut group = entity_postings
                .coordinates
                .get(&(column, id))
                .cloned()
                .unwrap_or_default();
            let mut missing = patch.removed.clone();
            let mut handles = Vec::new();
            for &handle in group
                .types
                .get(&ty)
                .into_iter()
                .flat_map(OccurrenceBucket::iter)
            {
                if !missing.remove(&handle) {
                    handles.push(handle);
                }
            }
            for &handle in &patch.inserted {
                if self.rank(handle).is_some() {
                    handles.push(handle);
                }
                missing.remove(&handle);
            }
            if !missing.is_empty() {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            if handles.is_empty() {
                group.types.remove(&ty);
            } else {
                group.types.insert(ty, OccurrenceBucket::from_vec(handles));
            }
            if group.types.is_empty() {
                entity_postings.coordinates.remove(&(column, id));
            } else {
                entity_postings.coordinates.insert((column, id), group);
            }
        }
        Ok(RelationBaseWitness {
            revision: self.revision,
            relation: self.source.relation,
            result_type: self.source.result_type.clone(),
            semantic_context: self.source.semantic_context.clone(),
            content: Arc::new(crate::relation_state::RelationBaseContent {
                canonicalizers: self.source.canonicalizers.clone(),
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
    pub(super) use super::super::super::tests::{delta, fixture};
    use super::*;
    use std::{hint::black_box, time::Instant};

    pub(super) fn extensionally_equal(a: &RelationBaseWitness, b: &RelationBaseWitness) {
        assert_eq!(a.revision, b.revision);
        assert_eq!(a.next_occurrence_slot, b.next_occurrence_slot);
        assert_eq!(a.ordered_occurrences, b.ordered_occurrences);
        assert_eq!(a.occurrences.len(), b.occurrences.len());
        for (k, value) in &a.occurrences {
            assert_eq!(
                value.iter().copied().collect::<Vec<_>>(),
                b.occurrences
                    .get(k)
                    .unwrap()
                    .iter()
                    .copied()
                    .collect::<Vec<_>>()
            );
        }
        assert_eq!(
            a.entity_postings.coordinates.len(),
            b.entity_postings.coordinates.len()
        );
        for (k, value) in a.historical_postings_snapshot() {
            assert_eq!(
                value.iter().copied().collect::<Vec<_>>(),
                b.historical_postings_snapshot()
                    .get(&k)
                    .unwrap()
                    .iter()
                    .copied()
                    .collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn cont51_96_transitions_bag_set_exact_b1_parity() {
        for (set, classes) in [(false, 1), (false, 64), (true, 512)] {
            for n in [512, 4096] {
                let (s, registry) = fixture(n, if set { n } else { classes }, set);
                let first = delta(&s, 0, 90_001);
                let mut chain = FlatChain::from_accepted(
                    derive_prefix(&s, &first, RevisionId::new(1)).unwrap(),
                );
                let mut eager = s.advance(RevisionId::new(1), &first, &registry).unwrap();
                for step in 2..=96_u64 {
                    let last = if step == 2 {
                        90_001
                    } else {
                        90_000 + step as i64 - 1
                    };
                    let new = 90_000 + step as i64;
                    let d = delta(&s, last, new);
                    let (removed, inserted) = chain.advance(&d, RevisionId::new(step)).unwrap();
                    let oracle_prefix = derive_prefix(&eager, &d, RevisionId::new(step)).unwrap();
                    assert_eq!(removed, oracle_prefix.removed);
                    assert_eq!(inserted, oracle_prefix.inserted);
                    eager = eager.advance(RevisionId::new(step), &d, &registry).unwrap();
                    let final_root = chain.materialize().unwrap();
                    extensionally_equal(&final_root, &eager);
                    for (&h, key) in &eager.ordered_occurrences {
                        assert_eq!(chain.rank(h), eager.logical_position_of_handle(h));
                        assert_eq!(chain.key(h), Some(key));
                    }
                    assert_eq!(chain.rank(removed[0].handle), None);
                }
            }
        }
    }

    #[test]
    fn cont51_rejection_is_atomic() {
        for set in [false, true] {
            let (s, _) = fixture(512, if set { 512 } else { 16 }, set);
            let d = delta(&s, 0, 88888);
            let mut c =
                FlatChain::from_accepted(derive_prefix(&s, &d, RevisionId::new(1)).unwrap());
            let before = c.materialize().unwrap();
            assert!(
                c.advance(&delta(&s, 99999, 42), RevisionId::new(2))
                    .is_err()
            );
            extensionally_equal(&c.materialize().unwrap(), &before);
            let wrong = RelationDelta {
                result_type: s.result_type.clone(),
                removed: vec![],
                inserted: vec![vec![]],
            };
            assert!(c.advance(&wrong, RevisionId::new(2)).is_err());
            extensionally_equal(&c.materialize().unwrap(), &before);
        }
    }

    #[test]
    fn cont51_historical_cancellation_multiple_steps() {
        use crate::{RelExpr, Value};
        use kernel_schema::{
            RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext,
            SemanticEnvironment, TypeExpr,
        };
        use kernel_semantics::{EquivalenceModule, SemanticRegistry};
        use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};
        let ty_id = SemanticId::new(95101);
        let relation = SemanticId::new(95102);
        let eq = SemanticId::new(95103);
        let mut registry = SemanticRegistry::default();
        let digest =
            registry.install_equivalence(EquivalenceModule::HistoricalEntityIdExact(ty_id));
        let mut env = SemanticEnvironment::new(SemanticEnvId::new(95104));
        env.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(95105));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(ty_id))],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment: env,
        };
        let row = |n| {
            vec![Value::HistoricalEntityId {
                entity_type: ty_id,
                id: EntityId::new(n),
            }]
        };
        let rows = (0..128).map(|n| row(n % 4)).collect::<Vec<_>>();
        let rt = RelExpr::Scan(relation)
            .typecheck(&context, &registry)
            .unwrap();
        let source = RelationBaseWitness::build(
            RevisionId::new(0),
            relation,
            &rows,
            rt.clone(),
            &context,
            &registry,
        )
        .unwrap();
        let make = |a, b| RelationDelta {
            removed: vec![row(a)],
            inserted: vec![row(b)],
            result_type: rt.clone(),
        };
        let d1 = make(0, 77);
        let mut chain =
            FlatChain::from_accepted(derive_prefix(&source, &d1, RevisionId::new(1)).unwrap());
        let mut eager = source.advance(RevisionId::new(1), &d1, &registry).unwrap();
        for (step, d) in [
            (2, make(77, 88)),
            (3, make(88, 77)),
            (4, make(77, 90)),
            (5, make(1, 0)),
            (6, make(0, 91)),
        ] {
            let p = derive_prefix(&eager, &d, RevisionId::new(step)).unwrap();
            let (r, i) = chain.advance(&d, RevisionId::new(step)).unwrap();
            assert_eq!(r, p.removed);
            assert_eq!(i, p.inserted);
            eager = eager.advance(RevisionId::new(step), &d, &registry).unwrap();
            extensionally_equal(&chain.materialize().unwrap(), &eager);
            for id in [0, 1, 2, 3, 77, 88, 90, 91] {
                assert_eq!(
                    chain.historical_positions(0, EntityId::new(id)),
                    eager.historical_entity_positions(0, EntityId::new(id))
                );
            }
        }
    }

    #[test]
    fn cont53_direct_fifo_historical_cancellation_multiple_steps() {
        use crate::{RelExpr, Value};
        use kernel_schema::{
            RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext,
            SemanticEnvironment, TypeExpr,
        };
        use kernel_semantics::{EquivalenceModule, SemanticRegistry};
        use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};
        let ty_id = SemanticId::new(95101);
        let relation = SemanticId::new(95102);
        let eq = SemanticId::new(95103);
        let mut registry = SemanticRegistry::default();
        let digest =
            registry.install_equivalence(EquivalenceModule::HistoricalEntityIdExact(ty_id));
        let mut env = SemanticEnvironment::new(SemanticEnvId::new(95104));
        env.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(95105));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(ty_id))],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment: env,
        };
        let row = |n| {
            vec![Value::HistoricalEntityId {
                entity_type: ty_id,
                id: EntityId::new(n),
            }]
        };
        let rows = (0..128).map(|n| row(n % 4)).collect::<Vec<_>>();
        let rt = RelExpr::Scan(relation)
            .typecheck(&context, &registry)
            .unwrap();
        let source = RelationBaseWitness::build(
            RevisionId::new(0),
            relation,
            &rows,
            rt.clone(),
            &context,
            &registry,
        )
        .unwrap();
        let make = |a, b| RelationDelta {
            removed: vec![row(a)],
            inserted: vec![row(b)],
            result_type: rt.clone(),
        };
        let d1 = make(0, 77);
        let mut chain =
            FlatChain::from_accepted(derive_prefix(&source, &d1, RevisionId::new(1)).unwrap());
        let mut eager = source.advance(RevisionId::new(1), &d1, &registry).unwrap();
        for (step, d) in [
            (2, make(77, 88)),
            (3, make(88, 77)),
            (4, make(77, 90)),
            (5, make(1, 0)),
            (6, make(0, 91)),
        ] {
            let p = derive_prefix(&eager, &d, RevisionId::new(step)).unwrap();
            let (r, i) = chain
                .advance_direct_fifo(&d, RevisionId::new(step))
                .unwrap();
            assert_eq!(r, p.removed);
            assert_eq!(i, p.inserted);
            eager = eager.advance(RevisionId::new(step), &d, &registry).unwrap();
            extensionally_equal(&chain.materialize().unwrap(), &eager);
            for id in [0, 1, 2, 3, 77, 88, 90, 91] {
                assert_eq!(
                    chain.historical_positions(0, EntityId::new(id)),
                    eager.historical_entity_positions(0, EntityId::new(id))
                );
            }
        }
    }

    #[test]
    fn cont53_ordered_batch_equivalence_and_source_snapshot() {
        for (set, classes) in [(false, 1), (false, 64), (true, 512)] {
            for n in [512, 4096] {
                let (source, registry) = fixture(n, if set { n } else { classes }, set);
                let first = delta(&source, 0, 700_001);
                let mut c = FlatChain::from_accepted(
                    derive_prefix(&source, &first, RevisionId::new(1)).unwrap(),
                );
                let mut eager = source
                    .advance(RevisionId::new(1), &first, &registry)
                    .unwrap();
                let original = source.ordered_occurrences.clone();
                for step in 2..=96_u64 {
                    let d = delta(&source, 700_000 + step as i64 - 1, 700_000 + step as i64);
                    c.advance(&d, RevisionId::new(step)).unwrap();
                    eager = eager.advance(RevisionId::new(step), &d, &registry).unwrap();
                    if step % 7 == 0 || step == 96 {
                        let sequential = c.materialize().unwrap();
                        let batch = c.materialize_with_ordered_batch(true).unwrap();
                        extensionally_equal(&batch, &sequential);
                        extensionally_equal(&batch, &eager);
                        assert_eq!(source.ordered_occurrences, original);
                    }
                }
            }
        }
    }

    #[test]
    fn cont53_direct_fifo_96_transitions_exact_parity() {
        for (set, classes) in [(false, 1), (false, 64), (true, 512)] {
            for n in [512, 4096] {
                let (source, _) = fixture(n, if set { n } else { classes }, set);
                let first = delta(&source, 0, 400_001);
                let accepted = derive_prefix(&source, &first, RevisionId::new(1)).unwrap();
                let mut original = FlatChain::from_accepted(accepted);
                let mut direct = FlatChain::from_accepted(
                    derive_prefix(&source, &first, RevisionId::new(1)).unwrap(),
                );
                for step in 2..=96_u64 {
                    let d = delta(&source, 400_000 + step as i64 - 1, 400_000 + step as i64);
                    assert_eq!(
                        original.advance(&d, RevisionId::new(step)).unwrap(),
                        direct
                            .advance_direct_fifo(&d, RevisionId::new(step))
                            .unwrap(),
                    );
                    if step % 7 == 0 || step == 96 {
                        extensionally_equal(
                            &original.materialize().unwrap(),
                            &direct.materialize().unwrap(),
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn cont53_direct_fifo_matched_benchmark() {
        if std::env::var_os("CFMD_CONT53_FIFO_BENCH").is_none() {
            return;
        }
        let pairs: usize = std::env::var("CFMD_CONT53_PAIRS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(22);
        for (name, classes, set) in [
            ("bag_one", 1, false),
            ("bag_many", 64, false),
            ("set", 20_000, true),
        ] {
            for n in [1000, 10000, 20000] {
                let (source, _) = fixture(n, classes, set);
                for depth in [2_usize, 8, 32] {
                    let deltas = (1..=depth)
                        .map(|i| {
                            let old = if i == 1 { 0 } else { 200_000 + i as i64 - 1 };
                            delta(&source, old, 200_000 + i as i64)
                        })
                        .collect::<Vec<_>>();
                    for trial in 0..pairs {
                        for variant in if trial % 2 == 0 { [0, 1] } else { [1, 0] } {
                            let start = Instant::now();
                            let mut c = FlatChain::from_accepted(
                                derive_prefix(&source, &deltas[0], RevisionId::new(1)).unwrap(),
                            );
                            for (i, d) in deltas.iter().enumerate().skip(1) {
                                let r = if variant == 0 {
                                    c.advance(d, RevisionId::new(i as u64 + 1))
                                } else {
                                    c.advance_direct_fifo(d, RevisionId::new(i as u64 + 1))
                                };
                                black_box(r.unwrap());
                            }
                            let root = c.materialize().unwrap();
                            let key = source
                                .canonical_key(&deltas.last().unwrap().inserted[0])
                                .unwrap();
                            black_box(root.occurrences.get(&key).map_or(0, OccurrenceBucket::len));
                            black_box(root.ordered_occurrences.len());
                            black_box(root.entity_postings.coordinates.len());
                            println!(
                                "CONT53_FIFO_CSV,{name},{n},{depth},{trial},{variant},{}",
                                start.elapsed().as_nanos()
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn cont53_terminal_ordered_matched_benchmark() {
        if std::env::var_os("CFMD_CONT53_BENCH").is_none() {
            return;
        }
        let pairs: usize = std::env::var("CFMD_CONT53_PAIRS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(22);
        for (name, classes, set) in [
            ("bag_one", 1, false),
            ("bag_many", 64, false),
            ("set", 20_000, true),
        ] {
            for n in [1000, 10000, 20000] {
                let (source, _) = fixture(n, classes, set);
                for depth in [2_usize, 8, 32] {
                    let deltas = (1..=depth)
                        .map(|i| {
                            let old = if i == 1 { 0 } else { 200_000 + i as i64 - 1 };
                            delta(&source, old, 200_000 + i as i64)
                        })
                        .collect::<Vec<_>>();
                    for trial in 0..pairs {
                        for variant in if trial % 2 == 0 { [0, 1] } else { [1, 0] } {
                            let start = Instant::now();
                            let mut c = FlatChain::from_accepted(
                                derive_prefix(&source, &deltas[0], RevisionId::new(1)).unwrap(),
                            );
                            for (i, d) in deltas.iter().enumerate().skip(1) {
                                black_box(c.advance(d, RevisionId::new(i as u64 + 1)).unwrap());
                            }
                            let root = c.materialize_with_ordered_batch(variant == 1).unwrap();
                            let key = source
                                .canonical_key(&deltas.last().unwrap().inserted[0])
                                .unwrap();
                            black_box(root.occurrences.get(&key).map_or(0, OccurrenceBucket::len));
                            black_box(root.ordered_occurrences.len());
                            black_box(root.entity_postings.coordinates.len());
                            println!(
                                "CONT53_CSV,{name},{n},{depth},{trial},{variant},{}",
                                start.elapsed().as_nanos()
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn cont52_segmented_terminal_preserves_fifo_and_untouched_pages() {
        for (set, classes) in [(false, 1), (false, 64), (true, 20_000)] {
            let (s, registry) = fixture(20_000, classes, set);
            let first = delta(&s, 0, 200_001);
            let mut c =
                FlatChain::from_accepted(derive_prefix(&s, &first, RevisionId::new(1)).unwrap());
            let mut eager = s.advance(RevisionId::new(1), &first, &registry).unwrap();
            for step in 2..=64_u64 {
                let d = delta(&s, 200_000 + step as i64 - 1, 200_000 + step as i64);
                c.advance(&d, RevisionId::new(step)).unwrap();
                eager = eager.advance(RevisionId::new(step), &d, &registry).unwrap();
            }
            let next = c.materialize().unwrap();
            let baseline = c.materialize_with_segmented_fifo(false).unwrap();
            extensionally_equal(&next, &baseline);
            extensionally_equal(&next, &eager);
            if classes == 1 {
                let key = s.canonical_key(&delta(&s, 0, 200_001).removed[0]).unwrap();
                let old = &s.occurrences[&key];
                let new = &next.occurrences[&key];
                assert_eq!(new.len() + 1, old.len());
                assert_eq!(new.iter().next(), old.iter().nth(1));
                let old_nodes = old.handles.structural_node_count();
                assert!(
                    new.handles.shared_structural_node_count_with(&old.handles)
                        >= old_nodes.saturating_sub(12)
                );
                assert!(
                    !baseline.occurrences[&key]
                        .handles
                        .shares_storage_with(&old.handles)
                );
            }
        }
    }

    #[test]
    fn cont52_geometric_compaction_preserves_fifo_and_bounds_retention() {
        let (s, registry) = fixture(512, 1, false);
        let first = delta(&s, 0, 300_001);
        let mut chain =
            FlatChain::from_accepted(derive_prefix(&s, &first, RevisionId::new(1)).unwrap());
        let mut eager = s.advance(RevisionId::new(1), &first, &registry).unwrap();
        for step in 2..=290_u64 {
            let d = delta(&s, 0, 300_000 + step as i64);
            chain.advance(&d, RevisionId::new(step)).unwrap();
            eager = eager.advance(RevisionId::new(step), &d, &registry).unwrap();
        }
        let next = chain.materialize().unwrap();
        extensionally_equal(&next, &eager);
        let key = s.canonical_key(&first.removed[0]).unwrap();
        let next_bucket = &next.occurrences[&key];
        assert_eq!(
            next_bucket.handles.len(),
            next_bucket.len(),
            "no retained tombstones"
        );
        assert_eq!(
            s.occurrences[&key].len(),
            512,
            "source snapshot is immutable"
        );
    }

    #[test]
    fn cont52_terminal_matched_cumulative_benchmark() {
        if std::env::var_os("CFMD_CONT52_BENCH").is_none() {
            return;
        }
        let pairs: usize = std::env::var("CFMD_CONT52_PAIRS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(22);
        for (name, classes, set) in [
            ("bag_one", 1, false),
            ("bag_many", 64, false),
            ("set", 20000, true),
        ] {
            for n in [1000, 10000, 20000] {
                let (s, _) = fixture(n, classes, set);
                for depth in [2_usize, 8, 32] {
                    let ds = (1..=depth)
                        .map(|i| {
                            let old = if i == 1 { 0 } else { 200_000 + i as i64 - 1 };
                            delta(&s, old, 200_000 + i as i64)
                        })
                        .collect::<Vec<_>>();
                    for trial in 0..pairs {
                        for variant in if trial % 2 == 0 { [0, 1] } else { [1, 0] } {
                            let start = Instant::now();
                            let mut c = FlatChain::from_accepted(
                                derive_prefix(&s, &ds[0], RevisionId::new(1)).unwrap(),
                            );
                            for (i, d) in ds.iter().enumerate().skip(1) {
                                black_box(c.advance(d, RevisionId::new(i as u64 + 1)).unwrap());
                            }
                            let result = c.materialize_with_segmented_fifo(variant == 1).unwrap();
                            let key = s.canonical_key(&ds.last().unwrap().inserted[0]).unwrap();
                            black_box(
                                result
                                    .occurrences
                                    .get(&key)
                                    .map_or(0, OccurrenceBucket::len),
                            );
                            black_box(result.ordered_occurrences.len());
                            println!(
                                "CONT52_CSV,{name},{n},{depth},{trial},{variant},{}",
                                start.elapsed().as_nanos()
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn cont51_matched_accumulated_benchmark() {
        if std::env::var_os("CFMD_CONT51_BENCH").is_none() {
            return;
        }
        let pairs: usize = std::env::var("CFMD_CONT51_PAIRS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(22);
        let full = std::env::var_os("CFMD_CONT51_FULL").is_some();
        for (name, classes, set) in [
            ("bag_one", 1, false),
            ("bag_many", 64, false),
            ("set", 20000, true),
        ] {
            for n in [1000, 10000, 20000] {
                let (s, registry) = fixture(n, classes, set);
                for depth in [2_usize, 8, 32] {
                    let ds = (1..=depth)
                        .map(|i| {
                            let old = if i == 1 { 0 } else { 200_000 + i as i64 - 1 };
                            delta(&s, old, 200_000 + i as i64)
                        })
                        .collect::<Vec<_>>();
                    for trial in 0..pairs {
                        for variant in if trial % 2 == 0 { [0, 1] } else { [1, 0] } {
                            let start = Instant::now();
                            if variant == 0 {
                                let mut w = s.clone();
                                for (i, d) in ds.iter().enumerate() {
                                    w = w
                                        .advance(RevisionId::new(i as u64 + 1), d, &registry)
                                        .unwrap();
                                }
                                let key = s.canonical_key(&ds.last().unwrap().inserted[0]).unwrap();
                                black_box(w.occurrences.get(&key).map_or(0, OccurrenceBucket::len));
                                black_box(w.ordered_occurrences.len());
                            } else {
                                let mut c = FlatChain::from_accepted(
                                    derive_prefix(&s, &ds[0], RevisionId::new(1)).unwrap(),
                                );
                                for (i, d) in ds.iter().enumerate().skip(1) {
                                    black_box(c.advance(d, RevisionId::new(i as u64 + 1)).unwrap());
                                }
                                let key = s.canonical_key(&ds.last().unwrap().inserted[0]).unwrap();
                                black_box(c.gamma_count(&key));
                                if full {
                                    let w = c.materialize().unwrap();
                                    black_box(w.ordered_occurrences.len());
                                } else {
                                    black_box(
                                        s.ordered_occurrences.len() - c.removed_root.len()
                                            + c.live_new,
                                    );
                                }
                            }
                            println!(
                                "CONT51_CSV,{name},{n},{depth},{trial},{variant},{}",
                                start.elapsed().as_nanos()
                            );
                        }
                    }
                }
            }
        }
    }
}

// CONT54: research-only source abstraction; accepted B1 remains unchanged.
#[cfg(test)]
mod cont54_unified_view;
