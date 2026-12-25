//! CONT45 NEW CHAIN, BRICK 1 ONLY: one touched-class semantic occurrence frontier.
//! This path MUST NOT call `RelationBaseWitness::advance*`, `apply_delta_support*`,
//! `prepare_revision_inner`, or materialize a complete successor root.
//! Production witness advance is used solely by differential tests / benchmark oracle.
use super::{Arc, BTreeMap, CanonicalRowKey, RelQueryError, RelationBaseWitness, RelationDelta};
use kernel_types::{RevisionId, StableRowHandle};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct RemovedOccurrence {
    pub(super) handle: StableRowHandle,
    pub(super) source_position: usize,
    pub(super) delta_row_index: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct InsertedOccurrence {
    pub(super) handle: StableRowHandle,
    pub(super) delta_row_index: usize,
}

/// The next brick receives these net frontier coordinates, not a replay of Δ.
/// `removed` counts consumed *source* FIFO handles; appended handles are fresh.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ClassFrontier {
    pub(super) removed: usize,
    pub(super) inserted: Vec<StableRowHandle>,
}

/// Borrowed, sealed source binding. No second physical owner and no successor.
/// Invariant: all handles are source-relative, `next_slot` monotone, and every
/// class frontier references exactly one source Γ class or an inserted class.
#[derive(Debug)]
pub(super) struct AcceptedOccurrencePrefix<'a> {
    source: &'a RelationBaseWitness,
    delta: &'a RelationDelta,
    target: RevisionId,
    pub(super) removed: Vec<RemovedOccurrence>,
    pub(super) inserted: Vec<InsertedOccurrence>,
    pub(super) touched: BTreeMap<CanonicalRowKey, ClassFrontier>,
    pub(super) next_slot: usize,
}

impl AcceptedOccurrencePrefix<'_> {
    pub(super) fn certifies(
        &self,
        source: &RelationBaseWitness,
        target: RevisionId,
        delta: &RelationDelta,
    ) -> bool {
        self.source.revision == source.revision
            && Arc::ptr_eq(&self.source.authority, &source.authority)
            && self.target == target
            && self.delta == delta
    }

    pub(super) fn emitted_order(&self) -> impl Iterator<Item = StableRowHandle> + '_ {
        self.inserted.iter().map(|occ| occ.handle)
    }
}

/// First NEW algorithm. Reads only authoritative immutable Γ/source order.
/// Cost O((r+i) * (canonicalization + log classes + log source rows)) for sparse
/// Δ, plus inserted class bookkeeping; no scan/clone of all N rows.
/// `delta.removed` is applied before `delta.inserted`, matching Bag FIFO law.
pub(super) fn derive_prefix<'a>(
    source: &'a RelationBaseWitness,
    delta: &'a RelationDelta,
    target: RevisionId,
) -> Result<AcceptedOccurrencePrefix<'a>, RelQueryError> {
    if delta.result_type != source.result_type {
        return Err(RelQueryError::TypeMismatch);
    }
    let set_semantics = matches!(
        source.result_type.semantics,
        kernel_schema::RelationSemantics::Set { .. }
    );
    let mut touched = BTreeMap::<CanonicalRowKey, ClassFrontier>::new();
    let mut removed = Vec::with_capacity(delta.removed.len());
    let mut inserted = Vec::with_capacity(delta.inserted.len());

    for (delta_row_index, row) in delta.removed.iter().enumerate() {
        // Shared compiled Γ primitive is permitted; the OLD witness advance is not.
        let key = source.canonical_key(row)?;
        let frontier = touched.entry(key.clone()).or_insert_with(|| ClassFrontier {
            removed: 0,
            inserted: Vec::new(),
        });
        let bucket = source
            .occurrences
            .get(&key)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let handle = *bucket
            .get(frontier.removed)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        // Position belongs to the exact source root, never the successor order.
        let source_position = source
            .ordered_occurrences
            .rank_of(&handle)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        if source.ordered_occurrences.get(&handle) != Some(&key) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        frontier.removed += 1;
        removed.push(RemovedOccurrence {
            handle,
            source_position,
            delta_row_index,
        });
    }

    let mut next_slot = source.next_occurrence_slot;
    for (delta_row_index, row) in delta.inserted.iter().enumerate() {
        let key = source.canonical_key(row)?;
        let frontier = touched.entry(key.clone()).or_insert_with(|| ClassFrontier {
            removed: 0,
            inserted: Vec::new(),
        });
        let live_source = source
            .occurrences
            .get(&key)
            .map_or(0, |bucket| bucket.len());
        let remaining = live_source
            .checked_sub(frontier.removed)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        if set_semantics && (remaining > 0 || !frontier.inserted.is_empty()) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let successor_slot = next_slot
            .checked_add(1)
            .ok_or(RelQueryError::DerivedIdentityExhausted)?;
        let handle = StableRowHandle {
            slot: next_slot,
            generation: 0,
        };
        next_slot = successor_slot;
        frontier.inserted.push(handle);
        inserted.push(InsertedOccurrence {
            handle,
            delta_row_index,
        });
    }

    Ok(AcceptedOccurrencePrefix {
        source,
        delta,
        target,
        removed,
        inserted,
        touched,
        next_slot,
    })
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
    use std::hint::black_box;
    use std::time::Instant;

    fn fixture(
        n: usize,
        classes: usize,
        set: bool,
    ) -> (RelationBaseWitness, SemanticRegistry, Vec<Row>) {
        let eq = SemanticId::new(91_450);
        let relation = SemanticId::new(91_451);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1_450));
        environment.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(1_450));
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
            environment,
        };
        let rows = (0..n)
            .map(|i| vec![Value::I64((i % classes) as i64)])
            .collect::<Vec<_>>();
        let ty = RelExpr::Scan(relation)
            .typecheck(&context, &registry)
            .unwrap();
        let witness = RelationBaseWitness::build(
            RevisionId::new(0),
            relation,
            &rows,
            ty,
            &context,
            &registry,
        )
        .unwrap();
        (witness, registry, rows)
    }

    fn delta(witness: &RelationBaseWitness, removed: &[i64], inserted: &[i64]) -> RelationDelta {
        RelationDelta {
            removed: removed.iter().map(|v| vec![Value::I64(*v)]).collect(),
            inserted: inserted.iter().map(|v| vec![Value::I64(*v)]).collect(),
            result_type: witness.result_type.clone(),
        }
    }

    fn oracle_parity(source: &RelationBaseWitness, d: &RelationDelta, registry: &SemanticRegistry) {
        let target = RevisionId::new(source.revision.raw() + 1);
        let prefix = derive_prefix(source, d, target);
        let oracle = source.advance_with_source_positions(target, d, registry);
        match (prefix, oracle) {
            (Ok(prefix), Ok(oracle)) => {
                assert_eq!(
                    prefix.removed.iter().map(|r| r.handle).collect::<Vec<_>>(),
                    oracle.removed_handles()
                );
                let mut positions = prefix
                    .removed
                    .iter()
                    .map(|r| r.source_position)
                    .collect::<Vec<_>>();
                positions.sort_unstable();
                assert_eq!(positions, oracle.removed_positions());
                assert_eq!(
                    prefix.emitted_order().collect::<Vec<_>>(),
                    oracle.inserted_handles()
                );
                assert!(prefix.certifies(source, target, d));
                assert!(prefix.certifies(&source.clone(), target, d));
                assert!(!prefix.certifies(source, RevisionId::new(999), d));
                let mut forged = d.clone();
                forged.inserted.push(vec![Value::I64(9999)]);
                assert!(!prefix.certifies(source, target, &forged));
                assert_eq!(prefix.next_slot, oracle.successor().next_occurrence_slot);
                // The next brick can freeze exactly the touched class frontiers;
                // compare that mathematical successor without using the old algorithm.
                for (key, frontier) in &prefix.touched {
                    let mut projected = source
                        .occurrences
                        .get(key)
                        .map(|bucket| {
                            bucket
                                .iter()
                                .skip(frontier.removed)
                                .copied()
                                .collect::<Vec<_>>()
                        })
                        .unwrap_or_default();
                    projected.extend(frontier.inserted.iter().copied());
                    let oracle_class = oracle
                        .successor()
                        .occurrences
                        .get(key)
                        .map(|bucket| bucket.iter().copied().collect::<Vec<_>>())
                        .unwrap_or_default();
                    assert_eq!(
                        projected, oracle_class,
                        "source-local class frontier must be exact"
                    );
                }
                for (key, bucket) in &source.occurrences {
                    if !prefix.touched.contains_key(key) {
                        assert_eq!(
                            oracle.successor().occurrences.get(key),
                            Some(bucket),
                            "untouched class must retain original state"
                        );
                    }
                }
                // Precise per-class frontier must account for all delta occurrences.
                assert_eq!(
                    prefix.touched.values().map(|f| f.removed).sum::<usize>(),
                    d.removed.len()
                );
                assert_eq!(
                    prefix
                        .touched
                        .values()
                        .map(|f| f.inserted.len())
                        .sum::<usize>(),
                    d.inserted.len()
                );
            }
            (Err(a), Err(b)) => assert_eq!(a, b),
            (left, right) => {
                panic!("independent first brick differs from oracle: {left:?}, {right:?}")
            }
        }
    }

    #[test]
    fn cont45_bag_fifo_set_replacement_and_invalid_transitions() {
        let (bag, registry, _) = fixture(513, 7, false);
        for count in [0, 1, 2, 8, 70] {
            oracle_parity(&bag, &delta(&bag, &vec![0; count], &[0, 0, 99]), &registry);
        }
        oracle_parity(&bag, &delta(&bag, &[7], &[]), &registry);
        oracle_parity(&bag, &delta(&bag, &[0, 0], &[1, 3]), &registry);
        let (set, registry, _) = fixture(64, 64, true);
        oracle_parity(&set, &delta(&set, &[1], &[1]), &registry);
        oracle_parity(&set, &delta(&set, &[], &[1]), &registry);
        oracle_parity(&set, &delta(&set, &[], &[70, 70]), &registry);
        oracle_parity(&set, &delta(&set, &[61], &[70]), &registry);
        // Source-relative proof must reject a different source authority.
        let independent = fixture(64, 64, true).0;
        let d = delta(&set, &[1], &[80]);
        let receipt = derive_prefix(&set, &d, RevisionId::new(1)).unwrap();
        assert!(!receipt.certifies(&independent, RevisionId::new(1), &d));
    }

    #[test]
    fn cont45_multistep_fifo_alternating_sources_hostile() {
        let (mut source, registry, _) = fixture(2_113, 11, false);
        for step in 0..128_usize {
            let key = (step % 11) as i64;
            let d = delta(&source, &[key], &[key, 99 + step as i64]);
            oracle_parity(&source, &d, &registry);
            let old = source.clone();
            source = source
                .advance(RevisionId::new((step + 1) as u64), &d, &registry)
                .unwrap();
            assert_eq!(old.occurrence_count() + 1, source.occurrence_count());
            assert_ne!(source.revision(), old.revision());
        }
    }

    #[test]
    fn cont45_compiled_text_equivalence_is_not_raw_value_identity() {
        let eq = SemanticId::new(91_452);
        let relation = SemanticId::new(91_453);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let mut env = SemanticEnvironment::new(SemanticEnvId::new(1_452));
        env.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(1_452));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::Text)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment: env,
        };
        let rows = vec![
            vec![Value::Text("ALPHA".into())],
            vec![Value::Text("beta".into())],
            vec![Value::Text("Alpha".into())],
        ];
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
        let d = RelationDelta {
            removed: vec![vec![Value::Text("aLpHa".into())]],
            inserted: vec![vec![Value::Text("alpha".into())]],
            result_type: ty,
        };
        oracle_parity(&source, &d, &registry);
        let candidate = derive_prefix(&source, &d, RevisionId::new(1)).unwrap();
        assert_eq!(candidate.removed[0].source_position, 0);
        assert_eq!(candidate.removed[0].handle.slot, 0);
    }

    #[test]
    fn cont45_overflow_and_malformed_delta_fail_closed() {
        let (mut source, _registry, _) = fixture(8, 2, false);
        source.next_occurrence_slot = usize::MAX;
        let d = delta(&source, &[], &[7]);
        assert_eq!(
            derive_prefix(&source, &d, RevisionId::new(1)).unwrap_err(),
            RelQueryError::DerivedIdentityExhausted
        );
        let (source, registry, _) = fixture(8, 2, false);
        let bad = RelationDelta {
            removed: vec![vec![Value::I64(2), Value::I64(4)]],
            inserted: vec![],
            result_type: source.result_type.clone(),
        };
        oracle_parity(&source, &bad, &registry);
        black_box(registry);
    }

    #[test]
    #[ignore = "CONT45 controlled prefix benchmark; run --release --ignored --nocapture"]
    fn cont45_exact_occurrence_prefix_bench() {
        for (label, set, classes) in [
            ("bag-one", false, 1),
            ("bag-many", false, 64),
            ("set", true, 20_000),
        ] {
            for n in [1_000_usize, 10_000, 20_000] {
                let (source, registry, _) = fixture(n, classes, set);
                let d = if set {
                    delta(&source, &[13], &[99_991])
                } else {
                    delta(&source, &[0], &[99_991])
                };
                oracle_parity(&source, &d, &registry);
                let repeats = 1000;
                for round in 0..11_usize {
                    for arm in if round % 2 == 0 {
                        ["prefix", "oracle"]
                    } else {
                        ["oracle", "prefix"]
                    } {
                        let start = Instant::now();
                        for _ in 0..repeats {
                            if arm == "prefix" {
                                black_box(
                                    derive_prefix(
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
                        let us = start.elapsed().as_secs_f64() * 1e6 / f64::from(repeats);
                        eprintln!(
                            "CONT45_PREFIX_TIMING|case={label}|rows={n}|round={round}|arm={arm}|iterations={repeats}|us={us:.6}"
                        );
                    }
                }
            }
        }
    }
}

mod cont46_second_brick;
