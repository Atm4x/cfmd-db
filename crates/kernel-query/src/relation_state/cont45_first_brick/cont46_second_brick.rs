//! CONT46: B2 is an incremental *consumer* of accepted B1 evidence.
//! Consumes accepted B1 handles without rebuilding Γ, reissuing FIFO identities
//! or allocating a second relation-row authority.
use super::*;
use crate::relation_state::{OccurrenceBucket, RelationBaseDeltaAdvance};
#[cfg(test)]
use kernel_types::EntityId;
#[cfg(test)]
use std::collections::BTreeSet;

#[derive(Debug)]
struct AcceptedPersistentOccurrencePrefix {
    successor: RelationBaseWitness,
    removed_handles: Vec<StableRowHandle>,
    removed_positions: Vec<usize>,
    inserted_handles: Vec<StableRowHandle>,
    exact_delta: RelationDelta,
    source_authority: Arc<()>,
    source_revision: RevisionId,
}

impl AcceptedPersistentOccurrencePrefix {
    fn certifies(
        &self,
        source: &RelationBaseWitness,
        target: RevisionId,
        delta: &RelationDelta,
    ) -> bool {
        self.source_revision == source.revision
            && Arc::ptr_eq(&self.source_authority, &source.authority)
            && self.successor.revision == target
            && self.exact_delta == *delta
    }
}

/// New B2: apply B1's resolved coordinates as a *single touched-key batch*.
/// Untouched Γ / order / grouped reference postings share source roots.
/// Sparse edits do not traverse unaffected relation rows.
fn freeze_successor(
    prefix: AcceptedOccurrencePrefix<'_>,
) -> Result<AcceptedPersistentOccurrencePrefix, RelQueryError> {
    let source = prefix.source;
    let delta = prefix.delta;
    let mut occurrences = source.occurrences.clone();
    let mut ordered = source.ordered_occurrences.clone();

    // B2/CONT47: formulate Γ and handle changes as *one ordered sparse edit*
    // per authority. The shared AVL ancestors are visited once regardless of
    // how many touched keys fall into the same subtree.
    let gamma_edits = prefix
        .touched
        .iter()
        .map(|(key, frontier)| (key.clone(), frontier))
        .collect::<Vec<_>>();
    occurrences.try_patch_sorted_by(&gamma_edits, |_, source_bucket, frontier| {
        let mut bucket = source_bucket
            .cloned()
            .unwrap_or_else(|| OccurrenceBucket::from_vec(Vec::new()));
        if frontier.removed > bucket.len() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        bucket.drop_prefix(frontier.removed);
        for &handle in &frontier.inserted {
            bucket.push(handle);
        }
        Ok((!bucket.is_empty()).then_some(bucket))
    })?;

    // B1 handles already express exact survivor set and tail appends.
    // Group all edits on ordered identity into one shared-path freeze.
    let mut ordered_edits = Vec::with_capacity(prefix.removed.len() + prefix.inserted.len());
    for occ in &prefix.removed {
        ordered_edits.push((occ.handle, None));
    }
    for (key, frontier) in &prefix.touched {
        for &id in &frontier.inserted {
            ordered_edits.push((id, Some(key.clone())));
        }
    }
    ordered_edits.sort_unstable_by_key(|(id, _)| *id);
    ordered.try_patch_sorted_by(&ordered_edits, |_, old_value, change| {
        match (old_value, change) {
            (Some(_), None) | (None, Some(_)) => Ok(change.clone()),
            _ => Err(RelQueryError::InconsistentIncrementalDelta),
        }
    })?;

    // One source-bound typed/untyped grouped posting root; every touched
    // coordinate is updated once using the B1-resolved stable handles.
    let entity_postings = source.advance_entity_postings(
        delta,
        &prefix.removed.iter().map(|r| r.handle).collect::<Vec<_>>(),
        &prefix.inserted.iter().map(|r| r.handle).collect::<Vec<_>>(),
    )?;

    let successor = RelationBaseWitness {
        revision: prefix.target,
        relation: source.relation,
        result_type: source.result_type.clone(),
        semantic_context: source.semantic_context.clone(),
        content: Arc::new(crate::relation_state::RelationBaseContent {
            canonicalizers: source.canonicalizers.clone(),
            occurrences,
            ordered_occurrences: ordered,
            entity_postings,
            next_occurrence_slot: prefix.next_slot,
        }),
        authority: Arc::new(()),
    };
    let mut removed_positions = prefix
        .removed
        .iter()
        .map(|occ| occ.source_position)
        .collect::<Vec<_>>();
    removed_positions.sort_unstable();
    if removed_positions.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(RelQueryError::InconsistentIncrementalDelta);
    }
    Ok(AcceptedPersistentOccurrencePrefix {
        successor,
        removed_handles: prefix.removed.iter().map(|occ| occ.handle).collect(),
        removed_positions,
        inserted_handles: prefix.inserted.iter().map(|occ| occ.handle).collect(),
        exact_delta: delta.clone(),
        source_authority: Arc::clone(&source.authority),
        source_revision: source.revision,
    })
}

fn derive_and_freeze<'a>(
    source: &'a RelationBaseWitness,
    delta: &'a RelationDelta,
    target: RevisionId,
) -> Result<AcceptedPersistentOccurrencePrefix, RelQueryError> {
    freeze_successor(derive_prefix(source, delta, target)?)
}

impl RelationBaseWitness {
    /// Source-certified receipt from the single normalized B1 frontier and its
    /// batched persistent B2 freeze. No second support advance is performed.
    pub fn advance_batched_source_native(
        &self,
        target: RevisionId,
        delta: &RelationDelta,
        _registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationBaseDeltaAdvance, RelQueryError> {
        let prefix = derive_and_freeze(self, delta, target)?;
        debug_assert!(prefix.certifies(self, target, delta));
        Ok(RelationBaseDeltaAdvance {
            source_revision: prefix.source_revision,
            source_authority: prefix.source_authority,
            exact_delta: prefix.exact_delta,
            removed_positions: prefix.removed_positions,
            removed_handles: prefix.removed_handles,
            inserted_handles: prefix.inserted_handles,
            successor: prefix.successor,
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

    fn fixture(n: usize, classes: usize, set: bool) -> (RelationBaseWitness, SemanticRegistry) {
        let eq = SemanticId::new(9460);
        let relation = SemanticId::new(9461);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut env = SemanticEnvironment::new(SemanticEnvId::new(9460));
        env.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(9460));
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
        let context = SemanticContext {
            schema,
            environment: env,
        };
        let rows = (0..n)
            .map(|i| vec![Value::I64((i % classes) as i64)])
            .collect::<Vec<Row>>();
        let ty = RelExpr::Scan(relation)
            .typecheck(&context, &registry)
            .unwrap();
        (
            RelationBaseWitness::build(
                RevisionId::new(0),
                relation,
                &rows,
                ty,
                &context,
                &registry,
            )
            .unwrap(),
            registry,
        )
    }

    fn delta(w: &RelationBaseWitness, removes: &[i64], inserts: &[i64]) -> RelationDelta {
        RelationDelta {
            removed: removes.iter().map(|&v| vec![Value::I64(v)]).collect(),
            inserted: inserts.iter().map(|&v| vec![Value::I64(v)]).collect(),
            result_type: w.result_type.clone(),
        }
    }

    #[test]
    fn owned_source_receipt_reuses_exact_row_storage_and_preserves_certification() {
        let (source, registry) = fixture(512, 16, false);
        let delta = delta(&source, &[1, 1], &[700, 701]);
        let original_row_buffer = delta.inserted[0].as_ptr();
        let target = RevisionId::new(source.revision.raw() + 1);
        let owned = source
            .advance_with_source_positions_owned(target, delta, &registry)
            .unwrap();
        assert_eq!(
            owned.exact_delta().inserted[0].as_ptr(),
            original_row_buffer
        );
        assert!(owned.certifies_transition(&source, target, owned.exact_delta()));
        assert!(owned.certifies_transition(&source.clone(), target, owned.exact_delta()));
        let (equal_but_independent_source, _) = fixture(512, 16, false);
        assert_equivalent(&source, &equal_but_independent_source);
        assert!(!owned.certifies_transition(
            &equal_but_independent_source,
            target,
            owned.exact_delta(),
        ));
        let mut tampered_delta = owned.exact_delta().clone();
        tampered_delta.inserted[0] = vec![Value::I64(702)];
        assert!(!owned.certifies_transition(&source, target, &tampered_delta));
        let borrowed = source
            .advance_with_source_positions(target, owned.exact_delta(), &registry)
            .unwrap();
        assert_eq!(owned.removed_handles(), borrowed.removed_handles());
        assert_eq!(owned.inserted_handles(), borrowed.inserted_handles());
        assert_eq!(owned.removed_positions(), borrowed.removed_positions());
        assert_equivalent(owned.successor(), borrowed.successor());
        assert!(!owned.certifies_transition(
            &source,
            RevisionId::new(target.raw() + 1),
            owned.exact_delta(),
        ));
    }

    fn assert_equivalent(candidate: &RelationBaseWitness, oracle: &RelationBaseWitness) {
        assert_eq!(candidate.revision, oracle.revision);
        assert_eq!(candidate.next_occurrence_slot, oracle.next_occurrence_slot);
        assert_eq!(candidate.ordered_occurrences, oracle.ordered_occurrences);
        assert_eq!(candidate.occurrences.len(), oracle.occurrences.len());
        for (key, bucket) in &oracle.occurrences {
            let actual = candidate.occurrences.get(key).unwrap();
            assert_eq!(
                actual.iter().copied().collect::<Vec<_>>(),
                bucket.iter().copied().collect::<Vec<_>>()
            );
        }
        assert_eq!(
            candidate.entity_postings.coordinates.len(),
            oracle.entity_postings.coordinates.len()
        );
        for (key, bucket) in oracle.historical_postings_snapshot() {
            let actual = candidate
                .historical_postings_snapshot()
                .get(&key)
                .cloned()
                .unwrap();
            assert_eq!(
                actual.iter().copied().collect::<Vec<_>>(),
                bucket.iter().copied().collect::<Vec<_>>()
            );
        }
    }

    fn parity(source: &RelationBaseWitness, d: &RelationDelta, registry: &SemanticRegistry) {
        let target = RevisionId::new(source.revision.raw() + 1);
        let candidate = derive_and_freeze(source, d, target);
        let oracle = source.advance_with_source_positions(target, d, registry);
        match (candidate, oracle) {
            (Ok(new), Ok(old)) => {
                assert_equivalent(&new.successor, old.successor());
                assert_eq!(new.removed_handles, old.removed_handles());
                assert_eq!(new.removed_positions, old.removed_positions());
                assert_eq!(new.inserted_handles, old.inserted_handles());
                assert!(new.certifies(source, target, d));
                assert!(new.certifies(&source.clone(), target, d));
                assert!(!new.certifies(source, RevisionId::new(target.raw() + 1), d));
            }
            (Err(a), Err(b)) => assert_eq!(a, b),
            (a, b) => panic!("B1+B2 vs oracle mismatch: {a:?} // {b:?}"),
        }
    }

    #[test]
    fn cont46_b1_b2_fifo_set_snapshots_and_successors() {
        for (set, classes) in [(false, 1), (false, 64), (true, 2048)] {
            let n = if set { 2048 } else { 1024 };
            let (source, registry) = fixture(n, classes, set);
            let saved = source.clone();
            let d = if set {
                delta(&source, &[100], &[90_000])
            } else {
                delta(&source, &[0, 0, 0], &[0, 91_000])
            };
            parity(&source, &d, &registry);
            let mut current = derive_and_freeze(&source, &d, RevisionId::new(1))
                .unwrap()
                .successor;
            let oracle = source.advance(RevisionId::new(1), &d, &registry).unwrap();
            assert_equivalent(&current, &oracle);
            assert_eq!(saved.ordered_occurrences, source.ordered_occurrences);
            for step in 0..150u64 {
                let oldest = current.ordered_occurrences.iter().next().unwrap().0;
                let old_key = current.ordered_occurrences.get(oldest).unwrap();
                let old_value = old_key[0].clone();
                let v = match old_value {
                    kernel_semantics::CanonicalEqKey::I64(value) => value,
                    _ => panic!("unexpected key"),
                };
                let new_v = if set { 100_000 + step as i64 } else { v };
                let d = delta(&current, &[v], &[new_v]);
                parity(&current, &d, &registry);
                current = derive_and_freeze(&current, &d, RevisionId::new(step + 2))
                    .unwrap()
                    .successor;
            }
            assert_eq!(saved.next_occurrence_slot, n);
        }
        let (set, registry) = fixture(50, 50, true);
        parity(&set, &delta(&set, &[], &[1]), &registry);
        parity(&set, &delta(&set, &[1], &[1]), &registry);
        let (bag, registry) = fixture(3, 1, false);
        parity(&bag, &delta(&bag, &[0, 0, 0, 0], &[]), &registry);
    }

    #[test]
    fn cont46_historical_entity_index_is_updated_from_b1_handles() {
        let entity_type = SemanticId::new(9462);
        let eq_int = SemanticId::new(9463);
        let eq_historical = SemanticId::new(9464);
        let relation = SemanticId::new(9465);
        let mut registry = SemanticRegistry::default();
        let i64_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let historical_digest =
            registry.install_equivalence(EquivalenceModule::HistoricalEntityIdExact(entity_type));
        let mut env = SemanticEnvironment::new(SemanticEnvId::new(9461));
        env.pin_module(eq_int, i64_digest);
        env.pin_module(eq_historical, historical_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(9461));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::I64),
                    TypeExpr::Scalar(ScalarType::HistoricalEntityId(entity_type)),
                ],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![eq_int, eq_historical],
                },
            })
            .unwrap();
        let ctx = SemanticContext {
            schema,
            environment: env,
        };
        let row = |key: i64, entity: u128| {
            vec![
                Value::I64(key),
                Value::HistoricalEntityId {
                    entity_type,
                    id: EntityId::new(entity),
                },
            ]
        };
        let rows = (0..512)
            .map(|i| row((i % 7) as i64, (i % 4) as u128))
            .collect::<Vec<Row>>();
        let ty = RelExpr::Scan(relation).typecheck(&ctx, &registry).unwrap();
        let source =
            RelationBaseWitness::build(RevisionId::new(0), relation, &rows, ty, &ctx, &registry)
                .unwrap();
        let d = RelationDelta {
            removed: vec![row(0, 0), row(0, 0), row(1, 1)],
            inserted: vec![row(7, 0), row(0, 2), row(8, 9)],
            result_type: source.result_type.clone(),
        };
        parity(&source, &d, &registry);
        let candidate = derive_and_freeze(&source, &d, RevisionId::new(1)).unwrap();
        let oracle = source
            .advance_with_source_positions(RevisionId::new(1), &d, &registry)
            .unwrap();
        for entity in [0_u128, 1, 2, 3, 9] {
            let id = EntityId::new(entity);
            assert_eq!(
                candidate
                    .successor
                    .historical_entity_occurrence_count(1, id),
                oracle.successor().historical_entity_occurrence_count(1, id)
            );
            assert_eq!(
                candidate.successor.historical_entity_positions(1, id),
                oracle.successor().historical_entity_positions(1, id)
            );
        }
        assert_eq!(
            source.historical_entity_occurrence_count(1, EntityId::new(9)),
            0
        );
    }

    #[test]
    #[ignore = "CONT46 B1+B2 cumulative matched benchmark; --release --ignored --nocapture"]
    fn cont46_cumulative_prefix_bench() {
        for (label, set, classes) in [
            ("bag-one", false, 1),
            ("bag-many", false, 64),
            ("set", true, 20000),
        ] {
            for n in [1000usize, 10000, 20000] {
                let (source, registry) = fixture(n, classes, set);
                let d = if set {
                    delta(&source, &[13], &[99991])
                } else {
                    delta(&source, &[0], &[99991])
                };
                parity(&source, &d, &registry);
                let repeats = 600;
                for round in 0..11 {
                    for arm in if round % 2 == 0 {
                        ["prefix", "oracle"]
                    } else {
                        ["oracle", "prefix"]
                    } {
                        let start = Instant::now();
                        for _ in 0..repeats {
                            if arm == "prefix" {
                                black_box(
                                    derive_and_freeze(
                                        black_box(&source),
                                        black_box(&d),
                                        RevisionId::new(1),
                                    )
                                    .unwrap(),
                                );
                            } else {
                                black_box(
                                    source
                                        .advance_with_source_positions(
                                            RevisionId::new(1),
                                            black_box(&d),
                                            &registry,
                                        )
                                        .unwrap(),
                                );
                            }
                        }
                        let us = start.elapsed().as_secs_f64() * 1e6 / repeats as f64;
                        eprintln!(
                            "CONT46_CUMULATIVE|case={label}|rows={n}|round={round}|arm={arm}|iterations={repeats}|us={us:.6}"
                        );
                    }
                }
            }
        }
    }
}

// CONT48 independent B2 representation experiment. No eager successor in this path.
#[cfg(test)]
mod cont48_delta_normal;
