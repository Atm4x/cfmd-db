use super::*;
use kernel_schema::{
    RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
    TypeExpr,
};
use kernel_semantics::{EquivalenceModule, SemanticRegistry};
use kernel_types::{EntityId, RevisionId, SchemaRevisionId, SemanticEnvId, SemanticId};

fn fixture(
    historical: bool,
    set: bool,
) -> (
    RelationBaseWitness,
    Vec<Row>,
    SemanticRegistry,
    SemanticContext,
) {
    let entity_type = SemanticId::new(910_004);
    let eq = SemanticId::new(910_001);
    let relation = SemanticId::new(910_002);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(if historical {
        EquivalenceModule::HistoricalEntityIdExact(entity_type)
    } else {
        EquivalenceModule::I64Exact
    });
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(910_003));
    environment.pin_module(eq, digest);
    let mut schema = Schema::new(SchemaRevisionId::new(910_005));
    schema
        .define_relation(RelationDef {
            id: relation,
            columns: vec![TypeExpr::Scalar(if historical {
                ScalarType::HistoricalEntityId(entity_type)
            } else {
                ScalarType::I64
            })],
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
    let rows = (0_i64..5_i64)
        .map(|i| {
            vec![if historical {
                Value::HistoricalEntityId {
                    entity_type,
                    id: EntityId::new((i % 3) as u128),
                }
            } else {
                Value::I64(if set { i } else { i % 3 })
            }]
        })
        .collect::<Vec<_>>();
    let ty = RelExpr::Scan(relation)
        .typecheck(&context, &registry)
        .unwrap();
    let witness = RelationBaseWitness::build(
        RevisionId::new(12),
        relation,
        &rows,
        ty,
        &context,
        &registry,
    )
    .unwrap();
    (witness, rows, registry, context)
}

#[test]
fn borrowed_revision_certificate_matches_independent_witness_and_rejects_corruptions() {
    for (historical, set) in [(false, false), (false, true), (true, false)] {
        let (witness, rows, registry, context) = fixture(historical, set);
        let check = |w: &RelationBaseWitness, r: &[Row]| {
            w.certify_borrowed_live_rows(r.iter(), w.result_type(), &context, &registry)
                .unwrap()
        };
        assert!(check(&witness, &rows));
        let rebuilt = RelationBaseWitness::build_with_occurrence_handles_and_schema_binding(
            witness.revision(),
            witness.relation(),
            &rows,
            &witness.occurrence_handles_in_logical_order(),
            witness.result_type().clone(),
            &context,
            &registry,
            Some(witness.schema_binding()),
        )
        .unwrap();
        assert!(witness.certifies_live_reconstruction(&rebuilt));
        assert!(!check(&witness, &rows[1..]));
        let mut extra = rows.clone();
        extra.push(rows[0].clone());
        assert!(!check(&witness, &extra));
        let mut wrong = rows.clone();
        wrong[0] = rows[1].clone();
        assert!(!check(&witness, &wrong));
        let mut corrupted = witness.clone();
        corrupted.next_occurrence_slot = 0;
        assert!(!check(&corrupted, &rows));
        corrupted = witness.clone();
        corrupted.occurrences = Default::default();
        assert!(!check(&corrupted, &rows));
        if historical {
            corrupted = witness.clone();
            corrupted.entity_postings = GroupedEntityPostings::default();
            assert!(!check(&corrupted, &rows));
        }
    }
}

#[test]
fn cont1054_scalar_posting_audit_rejects_missing_and_wrong_mass_without_rebuilding_index() {
    let (witness, rows, _, _) = fixture(true, false);
    let handles = witness.occurrence_handles_in_logical_order();
    assert!(witness.certifies_typed_scalar_posting_mass1054());
    assert!(
        handles
            .iter()
            .zip(&rows)
            .all(|(h, r)| witness.certifies_typed_scalar_postings_for_row1054(*h, r))
    );
    let mut corrupted = witness.clone();
    corrupted.entity_postings = GroupedEntityPostings::default();
    assert!(!corrupted.certifies_typed_scalar_posting_mass1054());
    assert!(!corrupted.certifies_typed_scalar_postings_for_row1054(handles[0], &rows[0]));
    let mut wrong = witness.clone();
    wrong.entity_postings =
        GroupedEntityPostings::from_rows(rows.iter().zip(handles.iter().copied().rev()));
    assert!(wrong.certifies_typed_scalar_posting_mass1054());
    assert!(
        handles
            .iter()
            .zip(&rows)
            .any(|(h, r)| !wrong.certifies_typed_scalar_postings_for_row1054(*h, r))
    );
}

#[test]
fn borrowed_certification_preserves_retired_high_watermark() {
    let (source, mut rows, registry, context) = fixture(false, true);
    let retired = rows.pop().unwrap();
    let delta = crate::RelationDelta {
        removed: vec![retired],
        inserted: Vec::new(),
        result_type: source.result_type().clone(),
    };
    let next = source
        .advance(RevisionId::new(13), &delta, &registry)
        .unwrap();
    assert!(next.next_occurrence_slot() > rows.len());
    assert!(
        next.certify_borrowed_live_rows(rows.iter(), next.result_type(), &context, &registry)
            .unwrap()
    );
    let oracle = RelationBaseWitness::build_with_occurrence_handles_and_schema_binding(
        next.revision(),
        next.relation(),
        &rows,
        &next.occurrence_handles_in_logical_order(),
        next.result_type().clone(),
        &context,
        &registry,
        Some(next.schema_binding()),
    )
    .unwrap();
    assert!(next.certifies_live_reconstruction(&oracle));
}

#[test]
fn monotone_disjoint_ingest_preserves_exact_bag_set_fifo_and_source_snapshot() {
    for set in [false, true] {
        let (source, original_rows, registry, context) = fixture(false, set);
        let additions = if set {
            (20_i64..220)
                .map(|n| vec![Value::I64(n)])
                .collect::<Vec<_>>()
        } else {
            (20_i64..220)
                .map(|n| vec![Value::I64(n / 2)])
                .collect::<Vec<_>>()
        };
        let mut expected = original_rows.clone();
        expected.extend(additions.iter().cloned());
        let effect = RelationDelta {
            inserted: additions,
            removed: Vec::new(),
            result_type: source.result_type().clone(),
        };
        let successor = source
            .advance(RevisionId::new(13), &effect, &registry)
            .unwrap();
        assert!(
            successor
                .certify_borrowed_live_rows(
                    expected.iter(),
                    successor.result_type(),
                    &context,
                    &registry
                )
                .unwrap()
        );
        assert!(
            source
                .certify_borrowed_live_rows(
                    original_rows.iter(),
                    source.result_type(),
                    &context,
                    &registry
                )
                .unwrap()
        );
        assert_eq!(
            successor.occurrence_handles_in_logical_order().len(),
            expected.len()
        );
    }
    let (set_source, _, registry, _) = fixture(false, true);
    let bad = RelationDelta {
        inserted: vec![vec![Value::I64(100)], vec![Value::I64(100)]],
        removed: Vec::new(),
        result_type: set_source.result_type().clone(),
    };
    assert!(
        set_source
            .advance(RevisionId::new(13), &bad, &registry)
            .is_err()
    );
}

#[test]
fn cont305_epoch_pins_share_immutable_gamma_content_without_sharing_authority() {
    for (historical, set) in [(false, false), (false, true), (true, false)] {
        let (source, rows, registry, context) = fixture(historical, set);
        let next = source
            .identity_lift_unchanged_revision(RevisionId::new(13), &context)
            .unwrap();
        assert!(Arc::ptr_eq(&source.content, &next.content));
        assert!(!Arc::ptr_eq(&source.authority, &next.authority));
        assert_eq!(source.revision(), RevisionId::new(12));
        assert_eq!(next.revision(), RevisionId::new(13));
        assert_eq!(
            source.occurrence_handles_in_logical_order(),
            next.occurrence_handles_in_logical_order()
        );
        assert!(
            next.certify_borrowed_live_rows(rows.iter(), next.result_type(), &context, &registry)
                .unwrap()
        );
        assert!(!source.certifies_same_base(&next));
        assert!(
            next.identity_lift_unchanged_revision(RevisionId::new(12), &context)
                .is_err()
        );
        let mut fork = next.clone();
        fork.next_occurrence_slot = 0;
        assert!(!Arc::ptr_eq(&source.content, &fork.content));
        assert_eq!(source.next_occurrence_slot(), rows.len());
        assert_eq!(next.next_occurrence_slot(), rows.len());
        assert_eq!(fork.next_occurrence_slot(), 0);
    }
}

#[test]
fn cont310_grouped_fifo_action_matches_chronological_bag_oracle() {
    let (mut source, mut rows, registry, context) = fixture(false, false);
    let mut seed = 0x91e2_450a_cdef_8891_u64;
    for epoch in 13..165 {
        let before_rows = rows.clone();
        let before_handles = source.occurrence_handles_in_logical_order();
        let mut expected_removed = Vec::new();
        let mut removed = Vec::new();
        let take = ((seed >> 7) as usize % (rows.len() + 1)).min(7);
        for _ in 0..take {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let key = (seed % 6) as i64;
            if let Some(position) = rows.iter().position(|row| row == &vec![Value::I64(key)]) {
                removed.push(vec![Value::I64(key)]);
                let old_position = before_rows
                    .iter()
                    .enumerate()
                    .filter(|(_, row)| *row == &vec![Value::I64(key)])
                    .nth(
                        removed
                            .iter()
                            .filter(|row| *row == &vec![Value::I64(key)])
                            .count()
                            - 1,
                    )
                    .map(|(index, _)| index)
                    .unwrap();
                expected_removed.push(before_handles[old_position]);
                rows.remove(position);
            }
        }
        let mut inserted = Vec::new();
        for _ in 0..((seed >> 3) as usize % 8) {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let row = vec![Value::I64((seed % 6) as i64)];
            rows.push(row.clone());
            inserted.push(row);
        }
        let delta = RelationDelta {
            inserted,
            removed,
            result_type: source.result_type().clone(),
        };
        let receipt = source
            .advance_with_source_positions(RevisionId::new(epoch), &delta, &registry)
            .unwrap();
        assert_eq!(receipt.removed_handles(), expected_removed);
        assert!(receipt.certifies_transition(&source, RevisionId::new(epoch), &delta));
        let next = receipt.into_successor();
        assert!(
            next.certify_borrowed_live_rows(rows.iter(), next.result_type(), &context, &registry)
                .unwrap()
        );
        assert!(
            source
                .certify_borrowed_live_rows(
                    before_rows.iter(),
                    source.result_type(),
                    &context,
                    &registry
                )
                .unwrap()
        );
        source = next;
    }
}

#[test]
fn cont310_grouped_fifo_action_rejects_partial_domain_and_set_duplicates() {
    let (bag, original, registry, context) = fixture(false, false);
    let invalid = RelationDelta {
        removed: vec![vec![Value::I64(1)]; 3],
        inserted: vec![vec![Value::I64(5)]],
        result_type: bag.result_type().clone(),
    };
    assert!(
        bag.advance(RevisionId::new(13), &invalid, &registry)
            .is_err()
    );
    assert!(
        bag.certify_borrowed_live_rows(original.iter(), bag.result_type(), &context, &registry)
            .unwrap()
    );

    let (set, original, registry, context) = fixture(false, true);
    let valid = RelationDelta {
        removed: vec![vec![Value::I64(1)]],
        inserted: vec![vec![Value::I64(1)]],
        result_type: set.result_type().clone(),
    };
    let next = set.advance(RevisionId::new(13), &valid, &registry).unwrap();
    assert!(
        next.certify_borrowed_live_rows(
            original
                .iter()
                .filter(|row| *row != &vec![Value::I64(1)])
                .chain(std::iter::once(&vec![Value::I64(1)])),
            next.result_type(),
            &context,
            &registry
        )
        .unwrap()
    );
    let invalid = RelationDelta {
        removed: valid.removed.clone(),
        inserted: vec![vec![Value::I64(1)], vec![Value::I64(1)]],
        result_type: set.result_type().clone(),
    };
    assert!(
        set.advance(RevisionId::new(13), &invalid, &registry)
            .is_err()
    );
    assert!(
        set.certify_borrowed_live_rows(original.iter(), set.result_type(), &context, &registry)
            .unwrap()
    );
}

#[test]
fn cont311_chronological_lifetime_partial_action_handles_fifo_exact_and_retention() {
    let handle = |slot, generation| OccurrenceHandle { slot, generation };
    let source_handles = (0..128)
        .map(|slot| handle(slot, (slot % 7) as u64 + 1))
        .collect::<Vec<_>>();
    let source = OccurrenceBucket::from_vec(source_handles.clone());
    let retained = source.clone();
    let mut action = ClassOccurrenceAction::default();
    for slot in [0, 31, 127, 7, 64] {
        action.delete_exact(source_handles[slot]).unwrap();
    }
    action.append.extend([handle(128, 8), handle(129, 3)]);
    let next = action.apply(Some(&source), false).unwrap().unwrap();
    let expected = source_handles
        .iter()
        .copied()
        .filter(|h| ![0, 31, 127, 7, 64].contains(&h.slot))
        .chain([handle(128, 8), handle(129, 3)])
        .collect::<Vec<_>>();
    assert_eq!(next.iter().copied().collect::<Vec<_>>(), expected);
    assert_eq!(retained.iter().copied().collect::<Vec<_>>(), source_handles);
    assert!(action.delete_exact(source_handles[31]).is_err());
    let mut stale = ClassOccurrenceAction::default();
    stale.delete_exact(handle(31, 77)).unwrap();
    assert!(stale.apply(Some(&source), false).is_err());
    let mut fifo = ClassOccurrenceAction::default();
    for _ in 0..17 {
        fifo.delete_fifo().unwrap();
    }
    fifo.append.push(handle(128, 8));
    assert_eq!(
        fifo.apply(Some(&source), false)
            .unwrap()
            .unwrap()
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        source_handles[17..]
            .iter()
            .copied()
            .chain([handle(128, 8)])
            .collect::<Vec<_>>()
    );
    assert!(fifo.delete_exact(handle(18, 5)).is_err());
    let mut invalid = ClassOccurrenceAction::default();
    for _ in 0..129 {
        invalid.delete_fifo().unwrap();
    }
    assert!(invalid.apply(Some(&source), false).is_err());
    let mut set = ClassOccurrenceAction::default();
    set.append.push(handle(130, 1));
    assert!(set.apply(Some(&source), true).is_err());
}

#[test]
fn cont311_historical_entity_support_uses_exact_lifetime_batch_without_touching_old_root() {
    let (source, rows, _registry, _context) = fixture(true, false);
    let original = source.historical_postings_snapshot();
    let handles = source.occurrence_handles_in_logical_order();
    let inserted_handle = OccurrenceHandle {
        slot: 5,
        generation: 0,
    };
    let delta = RelationDelta {
        removed: vec![rows[3].clone(), rows[0].clone()],
        inserted: vec![rows[0].clone()],
        result_type: source.result_type().clone(),
    };
    let updated = source
        .advance_entity_postings(&delta, &[handles[3], handles[0]], &[inserted_handle])
        .unwrap();
    let key = (0, EntityId::new(0));
    assert_eq!(
        updated
            .numeric_snapshot()
            .get(&key)
            .unwrap()
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        vec![inserted_handle]
    );
    assert_eq!(
        original
            .get(&key)
            .unwrap()
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        vec![handles[0], handles[3]]
    );
    assert_eq!(
        updated.numeric_snapshot().get(&(0, EntityId::new(1))),
        original.get(&(0, EntityId::new(1)))
    );
    let duplicate = source.advance_entity_postings(
        &RelationDelta {
            removed: vec![rows[0].clone(), rows[0].clone()],
            inserted: vec![],
            result_type: source.result_type().clone(),
        },
        &[handles[0], handles[0]],
        &[],
    );
    assert!(duplicate.is_err());
    let stale = source.advance_entity_postings(
        &RelationDelta {
            removed: vec![rows[3].clone()],
            inserted: vec![],
            result_type: source.result_type().clone(),
        },
        &[OccurrenceHandle {
            slot: handles[3].slot,
            generation: 88,
        }],
        &[],
    );
    assert!(stale.is_err());
}

#[test]
fn cont311_lifetime_batched_matches_sequential_oracle_for_384_changing_epochs() {
    let (mut witness, rows, _registry, _) = fixture(true, false);
    let handles = witness.occurrence_handles_in_logical_order();
    let mut live = rows.into_iter().zip(handles).collect::<Vec<_>>();
    let mut next_slot = live.len();
    let mut seed = 0xdac1_fef0_0731_5a1b_u64;
    for _epoch in 0..384 {
        let retained = witness.historical_postings_snapshot();
        let mut removed_rows = Vec::new();
        let mut removed_handles = Vec::new();
        let removals = (seed as usize % 7).min(live.len());
        for _ in 0..removals {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let pos = (seed as usize) % live.len();
            let (row, handle) = live.remove(pos);
            removed_rows.push(row);
            removed_handles.push(handle);
        }
        let mut inserted_rows = Vec::new();
        let mut inserted_handles = Vec::new();
        for _ in 0..(seed as usize % 6) {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let row = vec![Value::HistoricalEntityId {
                entity_type: SemanticId::new(910_004),
                id: EntityId::new((seed % 3) as u128),
            }];
            let handle = OccurrenceHandle {
                slot: next_slot,
                generation: 0,
            };
            next_slot += 1;
            live.push((row.clone(), handle));
            inserted_rows.push(row);
            inserted_handles.push(handle);
        }
        let delta = RelationDelta {
            removed: removed_rows,
            inserted: inserted_rows,
            result_type: witness.result_type().clone(),
        };
        let mut sequential = retained.clone();
        for (row, handle) in delta.removed.iter().zip(&removed_handles) {
            for (column, value) in row.iter().enumerate() {
                if let Value::HistoricalEntityId { id, .. } = value {
                    let key = (column, *id);
                    let mut bucket = sequential.get(&key).unwrap().clone();
                    assert!(bucket.remove_handle(*handle));
                    if bucket.is_empty() {
                        sequential.remove(&key);
                    } else {
                        sequential.insert(key, bucket);
                    }
                }
            }
        }
        for (row, handle) in delta.inserted.iter().zip(&inserted_handles) {
            for (column, value) in row.iter().enumerate() {
                if let Value::HistoricalEntityId { id, .. } = value {
                    let key = (column, *id);
                    let mut bucket = sequential
                        .get(&key)
                        .cloned()
                        .unwrap_or_else(|| OccurrenceBucket::from_vec(Vec::new()));
                    bucket.push(*handle);
                    sequential.insert(key, bucket);
                }
            }
        }
        let batched = witness
            .advance_entity_postings(&delta, &removed_handles, &inserted_handles)
            .unwrap();
        assert_eq!(batched.numeric_snapshot(), sequential);
        for (key, bucket) in &retained {
            assert_eq!(
                bucket.iter().copied().collect::<Vec<_>>(),
                witness
                    .historical_postings_snapshot()
                    .get(key)
                    .unwrap()
                    .iter()
                    .copied()
                    .collect::<Vec<_>>()
            );
        }
        witness.entity_postings = batched;
    }
}

#[test]
fn cont315_rank_support_fifo_whole_class_prunes_without_losing_source_or_chronology() {
    let handles = (0..4096)
        .map(|slot| OccurrenceHandle {
            slot,
            generation: (slot % 11) as u64,
        })
        .collect::<Vec<_>>();
    let original = OccurrenceBucket::from_vec(handles.clone());
    let retained = original.clone();
    for count in [0, 1, 31, 32, 63, 64, 255, 1024, 4095, 4096] {
        for append in [false, true] {
            let mut action = ClassOccurrenceAction::default();
            for _ in 0..count {
                action.delete_fifo().unwrap();
            }
            let newborn = OccurrenceHandle {
                slot: 4096,
                generation: 27,
            };
            if append {
                action.append.push(newborn);
            }
            let result = action.apply(Some(&original), false).unwrap();
            let expected = handles[count..]
                .iter()
                .copied()
                .chain(append.then_some(newborn))
                .collect::<Vec<_>>();
            assert_eq!(
                result
                    .as_ref()
                    .map(|b| b.iter().copied().collect::<Vec<_>>()),
                (!expected.is_empty()).then_some(expected)
            );
        }
    }
    assert_eq!(retained.iter().copied().collect::<Vec<_>>(), handles);
    let mut too_many = ClassOccurrenceAction::default();
    for _ in 0..4097 {
        too_many.delete_fifo().unwrap();
    }
    assert!(too_many.apply(Some(&original), false).is_err());
    let mut exact = ClassOccurrenceAction::default();
    exact.delete_exact(handles[1024]).unwrap();
    let result = exact.apply(Some(&original), false).unwrap().unwrap();
    assert_eq!(result.len(), 4095);
    assert!(!result.iter().any(|h| *h == handles[1024]));
}

#[test]
fn cont316_fused_ordinal_action_matches_sequential_oracle_across_pages_and_epochs() {
    let (mut source, mut rows, registry, context) = fixture(false, false);
    let original_source = source.clone();
    let seed_rows = (0..672)
        .map(|i| vec![Value::I64(i % 13)])
        .collect::<Vec<_>>();
    let seed = RelationDelta {
        removed: Vec::new(),
        inserted: seed_rows.clone(),
        result_type: source.result_type().clone(),
    };
    source = source
        .advance(RevisionId::new(13), &seed, &registry)
        .unwrap();
    rows.extend(seed_rows);
    let mut random = 0x62ee_9930_4521_3217_u64;
    for epoch in 14..142 {
        let retained = source.clone();
        let retained_rows = rows.clone();
        let mut removed = Vec::new();
        let mut resulting = rows.clone();
        for _ in 0..((epoch % 9) + 1) {
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            let value = (random % 13) as i64;
            if let Some(position) = resulting.iter().position(|r| *r == vec![Value::I64(value)]) {
                removed.push(resulting.remove(position));
            }
        }
        let mut inserted = Vec::new();
        for _ in 0..((epoch % 11) + 1) {
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            let row = vec![Value::I64((random % 13) as i64)];
            inserted.push(row.clone());
            resulting.push(row);
        }
        let delta = RelationDelta {
            removed,
            inserted,
            result_type: source.result_type().clone(),
        };
        let receipt = source
            .advance_with_source_positions(RevisionId::new(epoch), &delta, &registry)
            .unwrap();
        let mut sequential = source.ordered_occurrences.clone();
        for &handle in receipt.removed_handles() {
            assert!(sequential.remove(&handle).is_some());
        }
        for (&handle, row) in receipt.inserted_handles().iter().zip(&delta.inserted) {
            assert!(
                sequential
                    .insert(handle, source.canonical_key(row).unwrap())
                    .is_none()
            );
        }
        let next = receipt.into_successor();
        assert_eq!(next.ordered_occurrences, sequential);
        assert_eq!(
            next.occurrence_handles_in_logical_order(),
            sequential.iter().map(|(h, _)| *h).collect::<Vec<_>>()
        );
        assert!(
            next.certify_borrowed_live_rows(
                resulting.iter(),
                next.result_type(),
                &context,
                &registry
            )
            .unwrap()
        );
        assert!(
            retained
                .certify_borrowed_live_rows(
                    retained_rows.iter(),
                    retained.result_type(),
                    &context,
                    &registry
                )
                .unwrap()
        );
        rows = resulting;
        source = next;
    }
    assert_eq!(original_source.revision(), RevisionId::new(12));
}

#[test]
fn cont316_fused_action_uses_certified_ascii_ci_gamma_not_raw_value_equality() {
    let eq = SemanticId::new(916_100);
    let relation = SemanticId::new(916_101);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(916_102));
    environment.pin_module(eq, digest);
    let mut schema = Schema::new(SchemaRevisionId::new(916_103));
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
        environment,
    };
    let rows = vec![
        vec![Value::Text("ALPHA".into())],
        vec![Value::Text("other".into())],
        vec![Value::Text("alpha".into())],
        vec![Value::Text("Beta".into())],
    ];
    let ty = RelExpr::Scan(relation)
        .typecheck(&context, &registry)
        .unwrap();
    let source = RelationBaseWitness::build(
        RevisionId::new(19),
        relation,
        &rows,
        ty.clone(),
        &context,
        &registry,
    )
    .unwrap();
    let delta = RelationDelta {
        removed: vec![
            vec![Value::Text("AlPhA".into())],
            vec![Value::Text("bETA".into())],
        ],
        inserted: vec![
            vec![Value::Text("ALpha".into())],
            vec![Value::Text("NEW".into())],
        ],
        result_type: ty,
    };
    let receipt = source
        .advance_with_source_positions(RevisionId::new(20), &delta, &registry)
        .unwrap();
    assert_eq!(
        receipt.removed_handles(),
        &[
            OccurrenceHandle {
                slot: 0,
                generation: 0
            },
            OccurrenceHandle {
                slot: 3,
                generation: 0
            }
        ]
    );
    let mut sequential = source.ordered_occurrences.clone();
    for &handle in receipt.removed_handles() {
        sequential.remove(&handle).unwrap();
    }
    for (&handle, row) in receipt.inserted_handles().iter().zip(&delta.inserted) {
        assert!(
            sequential
                .insert(handle, source.canonical_key(row).unwrap())
                .is_none()
        );
    }
    let successor = receipt.into_successor();
    assert_eq!(successor.ordered_occurrences, sequential);
    assert_eq!(successor.occurrence_count(), rows.len());
    assert_eq!(
        source.occurrence_handles_in_logical_order().len(),
        rows.len()
    );
}

#[test]
fn cont343_borrowed_source_b1_matches_legacy_oracle_for_bag_set_and_historical() {
    for (historical, set) in [(false, false), (false, true), (true, false)] {
        let (source, rows, registry, context) = fixture(historical, set);
        let handles = (0..rows.len())
            .map(|rank| OccurrenceHandle {
                slot: rank * 11 + 5,
                generation: (rank % 3) as u64,
            })
            .collect::<Vec<_>>();
        let oracle = RelationBaseWitness::build_with_occurrence_handles_and_schema_binding(
            source.revision(),
            source.relation(),
            &rows,
            &handles,
            source.result_type().clone(),
            &context,
            &registry,
            Some(source.schema_binding()),
        )
        .unwrap();
        let borrowed = RelationBaseWitness::build_from_borrowed_rows_with_schema_binding(
            source.revision(),
            source.relation(),
            rows.iter(),
            |rank| handles.get(rank).copied(),
            source.result_type().clone(),
            &context,
            &registry,
            Some(source.schema_binding()),
        )
        .unwrap();
        assert_eq!(borrowed, oracle);
        assert_eq!(
            borrowed.next_occurrence_slot(),
            handles.last().unwrap().slot + 1
        );
        assert_eq!(borrowed.occurrence_handles_in_logical_order(), handles);
        assert!(
            borrowed
                .certify_borrowed_live_rows(rows.iter(), source.result_type(), &context, &registry,)
                .unwrap()
        );
        assert!(
            RelationBaseWitness::build_from_borrowed_rows_with_schema_binding(
                source.revision(),
                source.relation(),
                rows.iter(),
                |_| Some(handles[0]),
                source.result_type().clone(),
                &context,
                &registry,
                Some(source.schema_binding()),
            )
            .is_err()
        );
        assert!(
            RelationBaseWitness::build_from_borrowed_rows_with_schema_binding(
                source.revision(),
                source.relation(),
                rows.iter(),
                |rank| handles.get(rank).copied().filter(|_| rank != 2),
                source.result_type().clone(),
                &context,
                &registry,
                Some(source.schema_binding()),
            )
            .is_err()
        );
    }
}

#[test]
fn cont1071_streaming_checkpoint_witness_matches_owned_oracle() {
    for (historical, set) in [(false, false), (false, true), (true, false)] {
        let (source, rows, registry, context) = fixture(historical, set);
        let handles: Vec<_> = (0..rows.len())
            .rev()
            .map(|rank| OccurrenceHandle {
                slot: rank * 11 + 5,
                generation: (rank % 3) as u64,
            })
            .collect();
        let oracle = RelationBaseWitness::build_with_occurrence_handles_and_schema_binding(
            source.revision(),
            source.relation(),
            &rows,
            &handles,
            source.result_type().clone(),
            &context,
            &registry,
            Some(source.schema_binding()),
        )
        .unwrap();
        let build = |duplicate: bool, fail: bool| {
            RelationBaseWitness::build_from_row_visit1071::<RelQueryError>(
                source.revision(),
                source.relation(),
                source.result_type().clone(),
                &context,
                &registry,
                Some(source.schema_binding()),
                |consume| {
                    let mut scratch = Vec::new_in(cfmd_allocator::NativeAllocation);
                    for (i, row) in rows.iter().enumerate() {
                        scratch.clear();
                        scratch.extend(row.iter().cloned());
                        if fail && i == 1 {
                            return Err(RelQueryError::TypeMismatch);
                        }
                        consume(if duplicate { handles[0] } else { handles[i] }, &scratch)?;
                    }
                    Ok(())
                },
            )
        };
        assert_eq!(build(false, false).unwrap(), oracle);
        assert!(build(true, false).is_err());
        assert!(matches!(
            build(false, true),
            Err(RelQueryError::TypeMismatch)
        ));
    }
}

#[test]
fn cont442_recursive_b1_incidence_preserves_unique_handles_and_incremental_replay() {
    use kernel_schema::StructuralEquivalenceDef;
    let entity_type = SemanticId::new(944_001);
    let relation = SemanticId::new(944_002);
    let hist_eq = SemanticId::new(944_003);
    let live_eq = SemanticId::new(944_004);
    let optional_hist = SemanticId::new(944_005);
    let optional_live = SemanticId::new(944_006);
    let product_eq = SemanticId::new(944_007);
    let history_field = SemanticId::new(944_008);
    let live_field = SemanticId::new(944_009);
    let mut registry = SemanticRegistry::default();
    let historical_digest =
        registry.install_equivalence(EquivalenceModule::HistoricalEntityIdExact(entity_type));
    let live_digest =
        registry.install_equivalence(EquivalenceModule::LiveEntityIdExact(entity_type));
    let mut schema = Schema::new(SchemaRevisionId::new(944_010));
    schema
        .define_structural_equivalence(
            optional_hist,
            StructuralEquivalenceDef::Option { inner: hist_eq },
        )
        .unwrap();
    schema
        .define_structural_equivalence(
            optional_live,
            StructuralEquivalenceDef::Option { inner: live_eq },
        )
        .unwrap();
    schema
        .define_structural_equivalence(
            product_eq,
            StructuralEquivalenceDef::Product {
                fields: BTreeMap::from([
                    (history_field, optional_hist),
                    (live_field, optional_live),
                ]),
            },
        )
        .unwrap();
    schema
        .define_relation(RelationDef {
            id: relation,
            columns: vec![TypeExpr::Product(BTreeMap::from([
                (
                    history_field,
                    TypeExpr::Option(Box::new(TypeExpr::Scalar(ScalarType::HistoricalEntityId(
                        entity_type,
                    )))),
                ),
                (
                    live_field,
                    TypeExpr::Option(Box::new(TypeExpr::Scalar(ScalarType::LiveEntityRef(
                        entity_type,
                    )))),
                ),
            ]))],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![product_eq],
            },
        })
        .unwrap();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(944_011));
    environment.pin_module(hist_eq, historical_digest);
    environment.pin_module(live_eq, live_digest);
    let context = SemanticContext {
        schema,
        environment,
    };
    let row = |hist: Option<EntityId>, live: Option<EntityId>| {
        vec![Value::Product(
            BTreeMap::from([
                (
                    history_field,
                    Value::Option(hist.map(|id| {
                        kernel_model::PayloadBox::new(Value::HistoricalEntityId { entity_type, id })
                    })),
                ),
                (
                    live_field,
                    Value::Option(live.map(|id| {
                        kernel_model::PayloadBox::new(Value::LiveEntityRef { entity_type, id })
                    })),
                ),
            ])
            .into(),
        )]
    };
    let shared = EntityId::new(944_100);
    let other = EntityId::new(944_101);
    let next_id = EntityId::new(944_102);
    let old_row = row(Some(shared), Some(shared));
    let unaffected = row(None, Some(other));
    let insertion = row(Some(next_id), Some(next_id));
    let rows = vec![old_row.clone(), unaffected.clone()];
    let ty = RelExpr::Scan(relation)
        .typecheck(&context, &registry)
        .unwrap();
    let source = RelationBaseWitness::build(
        RevisionId::new(944_200),
        relation,
        &rows,
        ty,
        &context,
        &registry,
    )
    .unwrap();
    assert_eq!(source.entity_reference_occurrence_count(0, shared), 1);
    assert_eq!(
        source.typed_entity_occurrence_count(0, entity_type, shared),
        1
    );
    assert_eq!(
        source.typed_entity_positions(0, entity_type, shared),
        vec![0]
    );

    assert_eq!(source.entity_reference_occurrence_count(0, other), 1);
    assert!(
        source
            .certify_borrowed_live_rows(rows.iter(), source.result_type(), &context, &registry)
            .unwrap()
    );
    let delta = RelationDelta {
        removed: vec![old_row],
        inserted: vec![insertion.clone()],
        result_type: source.result_type().clone(),
    };
    let successor = source
        .advance(RevisionId::new(944_201), &delta, &registry)
        .unwrap();
    // The production B1→B2 freeze must preserve recursive typed postings,
    // not only top-level HistoricalEntityId coordinates.
    let fast = source
        .advance_batched_source_native(RevisionId::new(944_201), &delta, &registry)
        .unwrap();
    assert_eq!(
        fast.successor()
            .typed_entity_positions(0, entity_type, next_id),
        vec![1]
    );
    assert_eq!(
        fast.successor()
            .typed_entity_occurrence_count(0, entity_type, shared),
        0
    );
    assert_eq!(
        fast.successor().historical_entity_positions(0, next_id),
        vec![1]
    );

    assert_eq!(source.entity_reference_occurrence_count(0, shared), 1);
    assert_eq!(successor.entity_reference_occurrence_count(0, shared), 0);
    assert_eq!(successor.entity_reference_occurrence_count(0, other), 1);
    assert_eq!(successor.entity_reference_occurrence_count(0, next_id), 1);
    assert_eq!(
        successor.typed_entity_occurrence_count(0, entity_type, shared),
        0
    );
    assert_eq!(
        successor.typed_entity_occurrence_count(0, entity_type, next_id),
        1
    );
    assert_eq!(
        successor.typed_entity_positions(0, entity_type, next_id),
        vec![1]
    );
    assert_eq!(
        successor.typed_entity_occurrence_count(0, SemanticId::new(944_099), next_id),
        0
    );

    let final_rows = vec![unaffected, insertion];
    assert!(
        successor
            .certify_borrowed_live_rows(
                final_rows.iter(),
                successor.result_type(),
                &context,
                &registry
            )
            .unwrap()
    );
    let rebuilt = RelationBaseWitness::build_with_occurrence_handles_and_schema_binding(
        successor.revision(),
        relation,
        &final_rows,
        &successor.occurrence_handles_in_logical_order(),
        successor.result_type().clone(),
        &context,
        &registry,
        Some(successor.schema_binding()),
    )
    .unwrap();
    assert!(successor.certifies_live_reconstruction(&rebuilt));
}

#[test]
fn cont445_b1_typed_postings_separate_equal_numeric_ids_in_same_column() {
    use kernel_schema::StructuralEquivalenceDef;
    let relation = SemanticId::new(945_000);
    let ty_a = SemanticId::new(945_001);
    let ty_b = SemanticId::new(945_002);
    let eq_a = SemanticId::new(945_003);
    let eq_b = SemanticId::new(945_004);
    let eq_product = SemanticId::new(945_005);
    let field_a = SemanticId::new(945_006);
    let field_b = SemanticId::new(945_007);
    let mut registry = SemanticRegistry::default();
    let digest_a = registry.install_equivalence(EquivalenceModule::HistoricalEntityIdExact(ty_a));
    let digest_b = registry.install_equivalence(EquivalenceModule::HistoricalEntityIdExact(ty_b));
    let mut schema = Schema::new(SchemaRevisionId::new(945_008));
    schema
        .define_structural_equivalence(
            eq_product,
            StructuralEquivalenceDef::Product {
                fields: std::collections::BTreeMap::from([(field_a, eq_a), (field_b, eq_b)]),
            },
        )
        .unwrap();
    schema
        .define_relation(RelationDef {
            id: relation,
            columns: vec![TypeExpr::Product(std::collections::BTreeMap::from([
                (
                    field_a,
                    TypeExpr::Scalar(ScalarType::HistoricalEntityId(ty_a)),
                ),
                (
                    field_b,
                    TypeExpr::Scalar(ScalarType::HistoricalEntityId(ty_b)),
                ),
            ]))],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![eq_product],
            },
        })
        .unwrap();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(945_009));
    environment.pin_module(eq_a, digest_a);
    environment.pin_module(eq_b, digest_b);
    let context = SemanticContext {
        schema,
        environment,
    };
    let shared = EntityId::new(99);
    let other = EntityId::new(100);
    let row = |id_a, id_b| {
        vec![Value::Product(
            std::collections::BTreeMap::from([
                (
                    field_a,
                    Value::HistoricalEntityId {
                        entity_type: ty_a,
                        id: id_a,
                    },
                ),
                (
                    field_b,
                    Value::HistoricalEntityId {
                        entity_type: ty_b,
                        id: id_b,
                    },
                ),
            ])
            .into(),
        )]
    };
    let rows = vec![row(shared, shared), row(shared, other)];
    let ty = RelExpr::Scan(relation)
        .typecheck(&context, &registry)
        .unwrap();
    let source = RelationBaseWitness::build(
        RevisionId::new(945_010),
        relation,
        &rows,
        ty,
        &context,
        &registry,
    )
    .unwrap();
    assert_eq!(source.entity_reference_occurrence_count(0, shared), 2);
    assert_eq!(source.typed_entity_occurrence_count(0, ty_a, shared), 2);
    assert_eq!(source.typed_entity_occurrence_count(0, ty_b, shared), 1);
    assert_eq!(source.typed_entity_occurrence_count(0, ty_b, other), 1);
    assert_eq!(source.typed_entity_positions(0, ty_b, shared), vec![0]);
    assert!(
        source
            .certify_borrowed_live_rows(rows.iter(), source.result_type(), &context, &registry)
            .unwrap()
    );
    let delta = RelationDelta {
        removed: vec![rows[0].clone()],
        inserted: vec![row(other, shared)],
        result_type: source.result_type().clone(),
    };
    let fast = source
        .advance_batched_source_native(RevisionId::new(945_011), &delta, &registry)
        .unwrap();
    let final_rows = vec![rows[1].clone(), row(other, shared)];
    let successor = fast.successor();
    assert_eq!(successor.typed_entity_occurrence_count(0, ty_a, shared), 1);
    assert_eq!(successor.typed_entity_occurrence_count(0, ty_a, other), 1);
    assert_eq!(successor.typed_entity_occurrence_count(0, ty_b, shared), 1);
    assert_eq!(successor.typed_entity_occurrence_count(0, ty_b, other), 1);
    assert!(
        successor
            .certify_borrowed_live_rows(
                final_rows.iter(),
                successor.result_type(),
                &context,
                &registry
            )
            .unwrap()
    );
    let rebuilt = RelationBaseWitness::build_with_occurrence_handles_and_schema_binding(
        successor.revision(),
        relation,
        &final_rows,
        &successor.occurrence_handles_in_logical_order(),
        successor.result_type().clone(),
        &context,
        &registry,
        Some(successor.schema_binding()),
    )
    .unwrap();
    assert!(successor.certifies_live_reconstruction(&rebuilt));
    assert_eq!(source.typed_entity_occurrence_count(0, ty_a, shared), 2);
}

#[test]
fn cont446_grouped_postings_merge_shared_handles_across_three_types_and_sparse_epoch() {
    let id = EntityId::new(446_100);
    let types = [
        SemanticId::new(446_001),
        SemanticId::new(446_002),
        SemanticId::new(446_003),
    ];
    let mut source = GroupedEntityPostings::default();
    let mut expected = BTreeSet::new();
    for slot in 0..128 {
        let handle = OccurrenceHandle {
            slot,
            generation: 0,
        };
        for (index, ty) in types.iter().enumerate() {
            if slot % (index + 2) == 0 {
                source.insert(0, *ty, id, handle);
                expected.insert(handle);
            }
        }
    }
    let original = source.clone();
    assert_eq!(
        source.handles(0, id),
        expected.iter().copied().collect::<Vec<_>>()
    );
    assert_eq!(source.count(0, id), expected.len());
    assert_eq!(source.coordinates.len(), 1);
    assert_eq!(source.coordinates.get(&(0, id)).unwrap().types.len(), 3);
    for (index, ty) in types.iter().enumerate() {
        assert_eq!(
            source.typed(0, *ty, id).unwrap().len(),
            (0..128).filter(|slot| slot % (index + 2) == 0).count()
        );
    }
    let old_handle = OccurrenceHandle {
        slot: 0,
        generation: 0,
    };
    let new_handle = OccurrenceHandle {
        slot: 128,
        generation: 0,
    };
    let nested = || {
        Value::Product(
            BTreeMap::from([
                (
                    SemanticId::new(446_011),
                    Value::HistoricalEntityId {
                        entity_type: types[0],
                        id,
                    },
                ),
                (
                    SemanticId::new(446_012),
                    Value::LiveEntityRef {
                        entity_type: types[1],
                        id,
                    },
                ),
                (
                    SemanticId::new(446_013),
                    Value::HistoricalEntityId {
                        entity_type: types[2],
                        id,
                    },
                ),
            ])
            .into(),
        )
    };
    let (fixture, _, _, _) = fixture(false, false);
    let delta = RelationDelta {
        removed: vec![vec![nested()]],
        inserted: vec![vec![nested()]],
        result_type: fixture.result_type().clone(),
    };
    let next = source
        .advance(&delta, &[old_handle], &[new_handle])
        .unwrap();
    expected.remove(&old_handle);
    expected.insert(new_handle);
    assert_eq!(
        next.handles(0, id),
        expected.into_iter().collect::<Vec<_>>()
    );
    assert_eq!(original, source);
    assert_eq!(next.coordinates.len(), 1);
}

#[test]
fn cont446_grouped_postings_demote_to_inline_single_then_release_coordinate() {
    let id = EntityId::new(446_201);
    let types = [
        SemanticId::new(446_211),
        SemanticId::new(446_212),
        SemanticId::new(446_213),
    ];
    let mut source = GroupedEntityPostings::default();
    let rows = types
        .iter()
        .enumerate()
        .map(|(slot, &entity_type)| {
            let row = vec![Value::HistoricalEntityId { entity_type, id }];
            let handle = OccurrenceHandle {
                slot,
                generation: 0,
            };
            source.insert(0, entity_type, id, handle);
            (row, handle)
        })
        .collect::<Vec<_>>();
    let retained = source.clone();
    assert!(matches!(
        &source.coordinates.get(&(0, id)).unwrap().types,
        CompactTypeBuckets::Many(_)
    ));
    let (fixture, _, _, _) = fixture(false, false);
    for (step, (row, handle)) in rows.into_iter().enumerate() {
        let delta = RelationDelta {
            removed: vec![row],
            inserted: vec![],
            result_type: fixture.result_type().clone(),
        };
        source = source.advance(&delta, &[handle], &[]).unwrap();
        match step {
            0 => assert!(matches!(
                &source.coordinates.get(&(0, id)).unwrap().types,
                CompactTypeBuckets::Many(_)
            )),
            1 => assert!(matches!(
                &source.coordinates.get(&(0, id)).unwrap().types,
                CompactTypeBuckets::One(..)
            )),
            2 => assert!(source.coordinates.get(&(0, id)).is_none()),
            _ => unreachable!(),
        }
    }
    assert_eq!(retained.count(0, id), 3);
}

#[test]
fn cont446_grouped_postings_single_type_has_one_persistent_node_per_coordinate() {
    let ty = SemanticId::new(446_301);
    let mut source = GroupedEntityPostings::default();
    for slot in 0..4096usize {
        source.insert(
            0,
            ty,
            EntityId::new(slot as u128),
            OccurrenceHandle {
                slot,
                generation: 0,
            },
        );
    }
    assert_eq!(source.coordinates.len(), 4096);
    let pages = source.coordinates.structural_node_count();
    assert!(pages > 1 && pages < 4096);
    assert!(
        source
            .coordinates
            .values()
            .all(|group| matches!(group.types, CompactTypeBuckets::One(..)))
    );
    let retained = source.clone();
    source.insert(
        0,
        ty,
        EntityId::new(4095),
        OccurrenceHandle {
            slot: 4096,
            generation: 0,
        },
    );
    assert_eq!(source.coordinates.len(), 4096);
    assert_eq!(retained.count(0, EntityId::new(4095)), 1);
    assert_eq!(source.count(0, EntityId::new(4095)), 2);
    assert!(
        source
            .coordinates
            .shared_structural_node_count_with(&retained.coordinates)
            >= pages.saturating_sub(8)
    );
}

#[test]
fn cont641_exact_bag_handle_retirement_is_not_fifo_value_replay() {
    let (source, rows, registry, context) = fixture(false, false);
    let handles = source.occurrence_handles_in_logical_order();
    assert_eq!(rows[0], rows[3]);
    let delta = RelationDelta {
        removed: vec![rows[3].clone()],
        inserted: Vec::new(),
        result_type: source.result_type().clone(),
    };
    let exact = source
        .advance_exact_source_handles641(RevisionId::new(13), &delta, &[handles[3]], &registry)
        .unwrap();
    let fifo = source
        .advance_with_source_positions(RevisionId::new(13), &delta, &registry)
        .unwrap();
    assert_eq!(exact.removed_handles(), &[handles[3]]);
    assert_eq!(fifo.removed_handles(), &[handles[0]]);
    let after = exact.into_successor();
    let remaining = source
        .occurrence_handles_in_logical_order()
        .into_iter()
        .filter(|handle| *handle != handles[3])
        .collect::<Vec<_>>();
    assert_eq!(after.occurrence_handles_in_logical_order(), remaining);
    let expected = [
        rows[0].clone(),
        rows[1].clone(),
        rows[2].clone(),
        rows[4].clone(),
    ];
    assert!(
        after
            .certify_borrowed_live_rows(expected.iter(), after.result_type(), &context, &registry)
            .unwrap()
    );
    assert_eq!(source.occurrence_handles_in_logical_order(), handles);
    assert!(
        source
            .advance_exact_source_handles641(RevisionId::new(13), &delta, &[handles[1]], &registry,)
            .is_err()
    );
    assert!(
        source
            .advance_exact_source_handles641(RevisionId::new(13), &delta, &[], &registry,)
            .is_err()
    );
    assert!(
        after
            .advance_exact_source_handles641(RevisionId::new(14), &delta, &[handles[3]], &registry,)
            .is_err()
    );
}

#[test]
fn cont641_exact_bag_rejects_duplicate_and_forged_handles() {
    let (source, rows, registry, _) = fixture(false, false);
    let handles = source.occurrence_handles_in_logical_order();
    let delta = RelationDelta {
        removed: vec![rows[0].clone(), rows[3].clone()],
        inserted: vec![rows[0].clone()],
        result_type: source.result_type().clone(),
    };
    assert!(
        source
            .advance_exact_source_handles641(
                RevisionId::new(13),
                &delta,
                &[handles[3], handles[3]],
                &registry,
            )
            .is_err()
    );
    assert!(
        source
            .advance_exact_source_handles641(
                RevisionId::new(13),
                &delta,
                &[
                    handles[3],
                    kernel_types::StableRowHandle {
                        slot: 10000,
                        generation: 0
                    }
                ],
                &registry,
            )
            .is_err()
    );
    let issued = source
        .advance_exact_source_handles641(
            RevisionId::new(13),
            &delta,
            &[handles[3], handles[0]],
            &registry,
        )
        .unwrap();
    assert_eq!(issued.removed_handles(), &[handles[3], handles[0]]);
    assert_eq!(issued.inserted_handles().len(), 1);
    assert!(issued.inserted_handles()[0].slot > handles[4].slot);
    assert!(issued.certifies_transition(&source, RevisionId::new(13), &delta));
}

#[test]
fn cont644_b1_same_handle_update_reindexes_bag_fifo_without_new_slot() {
    let (source, rows, registry, context) = fixture(false, false);
    let handles = source.occurrence_handles_in_logical_order();
    let updates = vec![(handles[0], rows[0].clone(), rows[1].clone())];
    let receipt = source
        .advance_exact_source_updates644(RevisionId::new(13), &updates, &registry)
        .unwrap();
    assert!(receipt.certifies_transition(&source, RevisionId::new(13), &updates));
    assert!(!receipt.certifies_transition(&source, RevisionId::new(14), &updates));
    assert!(!receipt.certifies_transition(
        &receipt.successor().clone(),
        RevisionId::new(13),
        &updates
    ));
    let after = receipt.successor();
    assert_eq!(after.occurrence_handles_in_logical_order(), handles);
    assert_eq!(source.occurrence_handles_in_logical_order(), handles);
    assert_eq!(after.next_occurrence_slot, source.next_occurrence_slot);
    let mut expected = rows.clone();
    expected[0] = rows[1].clone();
    assert!(
        after
            .certify_borrowed_live_rows(expected.iter(), after.result_type(), &context, &registry)
            .unwrap()
    );
    let remove_one = RelationDelta {
        result_type: after.result_type().clone(),
        removed: vec![rows[1].clone()],
        inserted: Vec::new(),
    };
    let fifo = after
        .advance_with_source_positions(RevisionId::new(14), &remove_one, &registry)
        .unwrap();
    assert_eq!(fifo.removed_handles(), &[handles[0]]);
    let replacement = after
        .advance_exact_source_updates644(
            RevisionId::new(14),
            &[(handles[0], rows[1].clone(), rows[0].clone())],
            &registry,
        )
        .unwrap();
    assert_eq!(
        replacement
            .successor()
            .occurrence_handles_in_logical_order(),
        handles
    );
    assert!(
        replacement
            .successor()
            .certify_borrowed_live_rows(
                rows.iter(),
                replacement.successor().result_type(),
                &context,
                &registry
            )
            .unwrap()
    );
    assert!(
        source
            .advance_exact_source_updates644(
                RevisionId::new(13),
                &[(handles[0], rows[2].clone(), rows[1].clone())],
                &registry
            )
            .is_err()
    );
    assert!(
        source
            .advance_exact_source_updates644(
                RevisionId::new(13),
                &[
                    (handles[0], rows[0].clone(), rows[1].clone()),
                    (handles[0], rows[0].clone(), rows[2].clone()),
                ],
                &registry
            )
            .is_err()
    );
    assert!(
        source
            .advance_exact_source_updates644(RevisionId::new(12), &updates, &registry)
            .is_err()
    );
}

#[test]
fn cont644_b1_same_handle_update_set_constraint_and_entity_postings() {
    let (set, set_rows, registry, context) = fixture(false, true);
    let handles = set.occurrence_handles_in_logical_order();
    assert!(
        set.advance_exact_source_updates644(
            RevisionId::new(13),
            &[(handles[0], set_rows[0].clone(), set_rows[1].clone()),],
            &registry
        )
        .is_err()
    );
    let new_row = vec![Value::I64(99)];
    let successful = set
        .advance_exact_source_updates644(
            RevisionId::new(13),
            &[(handles[0], set_rows[0].clone(), new_row.clone())],
            &registry,
        )
        .unwrap();
    let mut expected = set_rows.clone();
    expected[0] = new_row;
    assert_eq!(
        successful.successor().occurrence_handles_in_logical_order(),
        handles
    );
    assert!(
        successful
            .successor()
            .certify_borrowed_live_rows(
                expected.iter(),
                successful.successor().result_type(),
                &context,
                &registry
            )
            .unwrap()
    );

    let (historical, history_rows, historical_registry, history_context) = fixture(true, false);
    let handles = historical.occurrence_handles_in_logical_order();
    let entity_type = SemanticId::new(910_004);
    let old_row = history_rows[0].clone();
    let new_entity = vec![Value::HistoricalEntityId {
        entity_type,
        id: EntityId::new(1),
    }];
    let advanced = historical
        .advance_exact_source_updates644(
            RevisionId::new(13),
            &[(handles[0], old_row, new_entity.clone())],
            &historical_registry,
        )
        .unwrap();
    let mut expected = history_rows.clone();
    expected[0] = new_entity;
    assert!(
        advanced
            .successor()
            .certify_borrowed_live_rows(
                expected.iter(),
                advanced.successor().result_type(),
                &history_context,
                &historical_registry
            )
            .unwrap()
    );
    assert_eq!(
        advanced
            .successor()
            .typed_entity_positions(0, entity_type, EntityId::new(1)),
        vec![0, 1, 4]
    );
    assert_eq!(
        advanced
            .successor()
            .typed_entity_positions(0, entity_type, EntityId::new(0)),
        vec![3]
    );
    assert_eq!(
        historical.typed_entity_positions(0, entity_type, EntityId::new(0)),
        vec![0, 3]
    );
}

#[test]
fn cont647_checkpoint_authority_requires_the_exact_b1_branch_at_genesis_too() {
    let (source, rows, registry, context) = fixture(false, false);
    for revision in [RevisionId::new(0), source.revision()] {
        let authoritative = RelationBaseWitness::build(
            revision,
            source.relation(),
            &rows,
            source.result_type().clone(),
            &context,
            &registry,
        )
        .unwrap();
        let shared = authoritative.clone();
        let independent = RelationBaseWitness::build(
            revision,
            source.relation(),
            &rows,
            source.result_type().clone(),
            &context,
            &registry,
        )
        .unwrap();
        assert!(authoritative.certifies_source_authority647(&shared));
        assert!(!authoritative.certifies_source_authority647(&independent));
    }
}

#[test]
fn cont652_one_source_mixed_bag_edit_keeps_survivors_and_issues_fresh_birth() {
    let (source, rows, registry, context) = fixture(false, false);
    let handles = source.occurrence_handles_in_logical_order();
    let removed = [(handles[4], rows[4].clone())];
    let updated = [(handles[3], rows[3].clone(), vec![Value::I64(8)])];
    let created = [vec![Value::I64(11)]];
    let receipt = source
        .advance_exact_source_mixed652(RevisionId::new(13), &removed, &updated, &created, &registry)
        .unwrap();
    assert!(receipt.certifies_transition(
        &source,
        RevisionId::new(13),
        &removed,
        &updated,
        &created
    ));
    assert!(!receipt.certifies_transition(
        &source,
        RevisionId::new(14),
        &removed,
        &updated,
        &created
    ));
    assert_eq!(receipt.created_handles().len(), 1);
    assert!(receipt.created_handles()[0].slot > handles[4].slot);
    let successor = receipt.successor();
    let after_handles = successor.occurrence_handles_in_logical_order();
    assert_eq!(
        after_handles,
        vec![
            handles[0],
            handles[1],
            handles[2],
            handles[3],
            receipt.created_handles()[0]
        ]
    );
    let expected = vec![
        rows[0].clone(),
        rows[1].clone(),
        rows[2].clone(),
        vec![Value::I64(8)],
        vec![Value::I64(11)],
    ];
    assert!(
        successor
            .certify_borrowed_live_rows(
                expected.iter(),
                successor.result_type(),
                &context,
                &registry
            )
            .unwrap()
    );
    assert!(
        source
            .advance_exact_source_mixed652(
                RevisionId::new(13),
                &[(handles[3], rows[3].clone())],
                &updated,
                &created,
                &registry
            )
            .is_err()
    );
    assert!(
        source
            .advance_exact_source_mixed652(
                RevisionId::new(13),
                &removed,
                &[(handles[3], rows[4].clone(), vec![Value::I64(8)])],
                &created,
                &registry
            )
            .is_err()
    );
    assert_eq!(source.occurrence_handles_in_logical_order(), handles);
}

#[test]
fn cont652_set_simultaneous_swap_and_postings_still_source_certified() {
    let (set, rows, registry, context) = fixture(false, true);
    let handles = set.occurrence_handles_in_logical_order();
    let swapped = [
        (handles[0], rows[0].clone(), rows[1].clone()),
        (handles[1], rows[1].clone(), rows[0].clone()),
    ];
    let receipt = set
        .advance_exact_source_mixed652(RevisionId::new(13), &[], &swapped, &[], &registry)
        .unwrap();
    let mut expected = rows.clone();
    expected.swap(0, 1);
    assert_eq!(
        receipt.successor().occurrence_handles_in_logical_order(),
        handles
    );
    assert!(
        receipt
            .successor()
            .certify_borrowed_live_rows(
                expected.iter(),
                receipt.successor().result_type(),
                &context,
                &registry
            )
            .unwrap()
    );
    assert!(
        set.advance_exact_source_mixed652(
            RevisionId::new(13),
            &[],
            &[swapped[0].clone()],
            &[],
            &registry
        )
        .is_err()
    );
    assert!(
        set.advance_exact_source_mixed652(
            RevisionId::new(13),
            &[(handles[0], rows[0].clone())],
            &[],
            &[rows[1].clone()],
            &registry
        )
        .is_err()
    );
    let (historical, old, historical_registry, historical_context) = fixture(true, false);
    let handles = historical.occurrence_handles_in_logical_order();
    let receipt = historical
        .advance_exact_source_mixed652(
            RevisionId::new(13),
            &[(handles[2], old[2].clone())],
            &[(handles[0], old[0].clone(), old[1].clone())],
            &[old[0].clone()],
            &historical_registry,
        )
        .unwrap();
    let successor = receipt.successor();
    let rows = [
        old[1].clone(),
        old[1].clone(),
        old[0].clone(),
        old[1].clone(),
        old[0].clone(),
    ];
    assert!(
        successor
            .certify_borrowed_live_rows(
                rows.iter(),
                successor.result_type(),
                &historical_context,
                &historical_registry
            )
            .unwrap()
    );
}

#[test]
fn cont1040_class_owner_is_shared_across_builders_and_deltas() {
    fn verify(w: &RelationBaseWitness) {
        let mut count = 0;
        for (key, bucket) in &w.occurrences {
            for handle in bucket.iter() {
                assert!(key.ptr_eq(w.ordered_occurrences.get(handle).unwrap()));
                count += 1;
            }
        }
        assert_eq!(count, w.occurrence_count());
    }
    let (source, rows, registry, context) = fixture(false, false);
    verify(&source);
    let handles = source.occurrence_handles_in_logical_order();
    let column = rows.iter().map(|r| r[0].clone()).collect::<Vec<_>>();
    let columnar = RelationBaseWitness::build_columnar(
        source.revision(),
        source.relation(),
        rows.len(),
        &[&column],
        source.result_type().clone(),
        &context,
        &registry,
    )
    .unwrap();
    verify(&columnar);
    let borrowed = RelationBaseWitness::build_from_borrowed_rows_with_schema_binding(
        source.revision(),
        source.relation(),
        rows.iter(),
        |i| handles.get(i).copied(),
        source.result_type().clone(),
        &context,
        &registry,
        Some(source.schema_binding()),
    )
    .unwrap();
    verify(&borrowed);
    let mut reversed_rows = rows.clone();
    reversed_rows.reverse();
    let mut reversed_handles = handles.clone();
    reversed_handles.reverse();
    let reversed = RelationBaseWitness::build_with_occurrence_handles_and_schema_binding(
        source.revision(),
        source.relation(),
        &reversed_rows,
        &reversed_handles,
        source.result_type().clone(),
        &context,
        &registry,
        Some(source.schema_binding()),
    )
    .unwrap();
    verify(&reversed);
    assert!(source.certifies_live_reconstruction(&reversed));
    let mut duplicate_handles = handles.clone();
    duplicate_handles[1] = duplicate_handles[0];
    assert!(
        RelationBaseWitness::build_with_occurrence_handles_and_schema_binding(
            source.revision(),
            source.relation(),
            &rows,
            &duplicate_handles,
            source.result_type().clone(),
            &context,
            &registry,
            Some(source.schema_binding())
        )
        .is_err()
    );
    let mut next = source.clone();
    for (i, (added, removed)) in [
        (vec![10, 10, 11], vec![]),
        (vec![8, 0, 7, 8], vec![]),
        (vec![12, 1, 0], vec![10, 0, 2]),
    ]
    .into_iter()
    .enumerate()
    {
        let delta = crate::RelationDelta {
            inserted: added.into_iter().map(|v| vec![Value::I64(v)]).collect(),
            removed: removed.into_iter().map(|v| vec![Value::I64(v)]).collect(),
            result_type: source.result_type().clone(),
        };
        next = next
            .advance(RevisionId::new(13 + i as u64), &delta, &registry)
            .unwrap();
        verify(&next);
        verify(&source);
    }
}

#[test]
fn cont1055_signed_gamma_set_mass_matches_full_endpoint_and_rejects_alias_collisions() {
    let (witness, rows, _, _) = fixture(false, true);
    let handles = witness.occurrence_handles_in_logical_order();
    let extra = OccurrenceHandle {
        slot: 77,
        generation: 0,
    };
    let candidate = [Value::I64(0), Value::I64(2), Value::I64(9)];
    let mut tested = 0;
    for code in 0..5usize.pow(handles.len() as u32 + 1) {
        let mut digits = code;
        let mut edits = Vec::new();
        let mut endpoint = Vec::new();
        for (index, handle) in handles.iter().copied().chain([extra]).enumerate() {
            let choice = digits % 5;
            digits /= 5;
            match choice {
                0 => {
                    if let Some(row) = rows.get(index) {
                        endpoint.push(row.clone());
                    }
                }
                1 => edits.push((handle, None)),
                choice => {
                    let row = vec![candidate[choice - 2].clone()];
                    endpoint.push(row.clone());
                    edits.push((handle, Some(row)));
                }
            }
        }
        let full = endpoint
            .iter()
            .map(|row| witness.canonical_key(row).unwrap())
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            == endpoint.len();
        let actual = witness
            .certify_historical_set_edits1055(edits.iter().map(|(h, r)| (*h, r.as_deref())))
            .unwrap();
        assert_eq!(actual, full, "case {code}");
        tested += 1;
    }
    assert_eq!(tested, 15625);
    assert!(
        !witness
            .certify_historical_set_edits1055([(handles[0], None), (handles[0], None)].into_iter())
            .unwrap()
    );
    let eq = SemanticId::new(1055_801);
    let relation = SemanticId::new(1055_802);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1055_803));
    environment.pin_module(eq, digest);
    let mut schema = Schema::new(SchemaRevisionId::new(1055_804));
    schema
        .define_relation(RelationDef {
            id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::Text)],
            semantics: RelationSemantics::Set {
                column_equivalences: vec![eq],
            },
        })
        .unwrap();
    let context = SemanticContext {
        schema,
        environment,
    };
    let original = vec![
        vec![Value::Text("Alpha".into())],
        vec![Value::Text("Beta".into())],
    ];
    let ty = RelExpr::Scan(relation)
        .typecheck(&context, &registry)
        .unwrap();
    let source = RelationBaseWitness::build(
        RevisionId::new(19),
        relation,
        &original,
        ty,
        &context,
        &registry,
    )
    .unwrap();
    let h = source.occurrence_handles_in_logical_order();
    let alias = [Value::Text("ALPHA".into())];
    assert!(
        source
            .certify_historical_set_edits1055([(h[0], Some(alias.as_slice()))].into_iter())
            .unwrap()
    );
    assert!(
        !source
            .certify_historical_set_edits1055([(h[1], Some(alias.as_slice()))].into_iter())
            .unwrap()
    );
    assert!(
        source
            .certify_historical_set_edits1055(
                [(h[0], None), (h[1], Some(alias.as_slice()))].into_iter()
            )
            .unwrap()
    );
}

#[test]
fn cont1056_frontier_mutation_cannot_issue_receipt_for_original_content() {
    let (witness, rows, registry, _) = fixture(false, false);
    let fork = witness
        .clone()
        .restore_checkpoint_frontier1048(witness.next_occurrence_slot() + 42)
        .unwrap();
    let target = RevisionId::new(witness.revision().raw() + 1);
    let delta = RelationDelta {
        removed: vec![],
        inserted: vec![rows[0].clone()],
        result_type: witness.result_type().clone(),
    };
    let receipt = fork
        .advance_with_source_positions(target, &delta, &registry)
        .unwrap();
    assert!(receipt.certifies_transition(&fork, target, &delta));
    assert!(!receipt.certifies_transition(&witness, target, &delta));
    assert!(!witness.certifies_source_authority647(&fork));
    let unchanged = witness
        .clone()
        .restore_checkpoint_frontier1048(witness.next_occurrence_slot())
        .unwrap();
    assert!(witness.certifies_source_authority647(&unchanged));
}

#[test]
fn cont1061_flat_posting_events_match_rebuild_for_mixed_recursive_types() {
    let (witness, _, _, _) = fixture(true, false);
    let ty_a = SemanticId::new(10001);
    let ty_b = SemanticId::new(10002);
    let row = |i: usize| -> Row {
        let a = Value::HistoricalEntityId {
            entity_type: ty_a,
            id: EntityId::new((i % 13) as u128),
        };
        let b = Value::LiveEntityRef {
            entity_type: ty_b,
            id: EntityId::new((i % 13) as u128),
        };
        vec![
            Value::Seq(vec![a.clone(), b, a].into()),
            Value::HistoricalEntityId {
                entity_type: ty_a,
                id: EntityId::new((100 + i % 17) as u128),
            },
        ]
    };
    let handle = |slot| OccurrenceHandle {
        slot,
        generation: 0,
    };
    let mut rows = (0..128)
        .map(|i| (handle(i), row(i)))
        .collect::<BTreeMap<_, _>>();
    let rebuild = |rows: &BTreeMap<OccurrenceHandle, Row>| {
        GroupedEntityPostings::from_rows(rows.iter().map(|(h, r)| (r, *h)))
    };
    let mut postings = rebuild(&rows);
    let mut slot = rows.len();
    for epoch in 0..256 {
        let old = rows.clone();
        let retained = postings.clone();
        let mut removed_handles = Vec::new();
        let mut removed = Vec::new();
        let mut inserted_handles = Vec::new();
        let mut inserted = Vec::new();
        let mut candidates = old.keys().copied().collect::<Vec<_>>();
        for j in 0..(epoch % 5) {
            let index = (epoch * 11 + j * 7) % candidates.len();
            let h = candidates.remove(index);
            removed_handles.push(h);
            removed.push(rows.remove(&h).unwrap());
            if (epoch + j) % 2 == 0 {
                let r = row(epoch + j + 19);
                inserted_handles.push(h);
                inserted.push(r.clone());
                rows.insert(h, r);
            }
        }
        for j in 0..(epoch % 3 + 2) {
            let h = handle(slot);
            slot += 1;
            let r = row(epoch * 3 + j);
            inserted_handles.push(h);
            inserted.push(r.clone());
            rows.insert(h, r);
        }
        let delta = RelationDelta {
            removed,
            inserted,
            result_type: witness.result_type().clone(),
        };
        postings = postings
            .advance_source_mixed652(&delta, &removed_handles, &inserted_handles)
            .unwrap();
        assert_eq!(postings, rebuild(&rows));
        assert_eq!(retained, rebuild(&old));
    }
    let (&h, r) = rows.iter().next().unwrap();
    let duplicate = RelationDelta {
        removed: vec![r.clone(), r.clone()],
        inserted: vec![],
        result_type: witness.result_type().clone(),
    };
    assert!(postings.advance(&duplicate, &[h, h], &[]).is_err());
    let stale = RelationDelta {
        removed: vec![r.clone()],
        inserted: vec![],
        result_type: witness.result_type().clone(),
    };
    assert!(
        postings
            .advance(&stale, &[OccurrenceHandle { generation: 1, ..h }], &[])
            .is_err()
    );
    assert_eq!(postings, rebuild(&rows));
}

#[test]
fn cont1061_posting_disjoint_suffix_and_exact_singleton_fold() {
    let (witness, _, _, _) = fixture(true, false);
    let ty = SemanticId::new(10003);
    let mut source = GroupedEntityPostings::default();
    let mut rows = Vec::new();
    let handle = |slot| OccurrenceHandle {
        slot,
        generation: 0,
    };
    for batch in 0..16 {
        let inserted = (0..128)
            .map(|i| {
                vec![Value::HistoricalEntityId {
                    entity_type: ty,
                    id: EntityId::new((batch * 128 + i) as u128),
                }]
            })
            .collect::<Vec<_>>();
        let handles = (batch * 128..(batch + 1) * 128)
            .map(handle)
            .collect::<Vec<_>>();
        let retained = source.clone();
        assert_eq!(
            retained,
            GroupedEntityPostings::from_rows(rows.iter().enumerate().map(|(i, r)| (r, handle(i))))
        );
        let delta = RelationDelta {
            removed: vec![],
            inserted: inserted.clone(),
            result_type: witness.result_type().clone(),
        };
        source = source.advance(&delta, &[], &handles).unwrap();
        rows.extend(inserted);
        assert_eq!(
            source,
            GroupedEntityPostings::from_rows(rows.iter().enumerate().map(|(i, r)| (r, handle(i))))
        );
    }
    let mut action = ClassOccurrenceAction::default();
    action.delete_exact(handle(1)).unwrap();
    assert!(action.delete_exact(handle(1)).is_err());
    assert!(
        action
            .apply(
                Some(&OccurrenceBucket::from_positional1103(
                    [handle(1), handle(1)].into_iter()
                )),
                false
            )
            .is_err()
    );
    assert!(
        action
            .apply(Some(&OccurrenceBucket::single(handle(2))), false)
            .is_err()
    );
    assert_eq!(
        action
            .apply(Some(&OccurrenceBucket::single(handle(1))), false)
            .unwrap(),
        None
    );
}

#[test]
fn cont1065_adaptive_posting_publication_and_order() {
    let (witness, _, _, _) = fixture(true, false);
    let ty = SemanticId::new(106501);
    let handle = |slot| OccurrenceHandle {
        slot,
        generation: 0,
    };
    let row = |id: usize| {
        vec![Value::HistoricalEntityId {
            entity_type: ty,
            id: EntityId::new(id as u128),
        }]
    };
    let mut rows = (0..2048)
        .map(|i| (handle(i), row(i)))
        .collect::<BTreeMap<_, _>>();
    let rebuild = |rows: &BTreeMap<OccurrenceHandle, Row>| {
        GroupedEntityPostings::from_rows(rows.iter().map(|(h, r)| (r, *h)))
    };
    let mut source = rebuild(&rows);
    for ids in [
        (100..228).collect::<Vec<_>>(),
        (0..2048).step_by(31).collect(),
        vec![1, 7, 1980],
    ] {
        let before = rows.clone();
        let pinned = source.clone();
        let mut removed = Vec::new();
        let mut inserted = Vec::new();
        let handles = ids.iter().copied().map(handle).collect::<Vec<_>>();
        // Reorder the handles assigned to existing coordinates, without
        // deleting any coordinate. Force same-handle mixed publication.
        for (i, h) in handles.iter().enumerate() {
            removed.push(rows.remove(h).unwrap());
            let v = row(ids[(i + 1) % ids.len()]);
            inserted.push(v.clone());
            rows.insert(*h, v);
        }
        let delta = RelationDelta {
            removed,
            inserted,
            result_type: witness.result_type().clone(),
        };
        source = source
            .advance_source_mixed652(&delta, &handles, &handles)
            .unwrap();
        assert_eq!(source, rebuild(&rows));
        assert_eq!(pinned, rebuild(&before));
    }
    // Nonadjacent duplicate handles in a touched bucket must be rejected
    // after sorting. A failed update cannot affect the pinned source.
    let h = handle(0);
    let bad = RelationDelta {
        removed: vec![],
        inserted: vec![row(0), row(0), row(0)],
        result_type: witness.result_type().clone(),
    };
    assert!(
        source
            .advance_source_mixed652(&bad, &[], &[h, handle(2048), h])
            .is_err()
    );
    assert_eq!(source, rebuild(&rows));
    let ids = [2, 100, 200];
    let handles = ids.map(handle);
    let delta = RelationDelta {
        removed: handles.iter().map(|h| rows.remove(h).unwrap()).collect(),
        inserted: vec![],
        result_type: witness.result_type().clone(),
    };
    source = source
        .advance_source_mixed652(&delta, &handles, &[])
        .unwrap();
    assert_eq!(source, rebuild(&rows));
}

#[test]
fn cont1065_exact_cancellation_retains_posting_root_and_rejects_missing_handle() {
    let (witness, _, _, _) = fixture(true, false);
    let ty = SemanticId::new(106511);
    let row = |i: usize| {
        vec![Value::HistoricalEntityId {
            entity_type: ty,
            id: EntityId::new((i % 7) as u128),
        }]
    };
    let handle = |slot| OccurrenceHandle {
        slot,
        generation: 0,
    };
    let rows = (0..1024).map(row).collect::<Vec<_>>();
    let source =
        GroupedEntityPostings::from_rows(rows.iter().enumerate().map(|(i, r)| (r, handle(i))));
    let handles = (0..128).map(handle).collect::<Vec<_>>();
    let mut reversed = handles.clone();
    reversed.reverse();
    let delta = RelationDelta {
        removed: rows[..128].to_vec(),
        inserted: rows[..128].iter().rev().cloned().collect(),
        result_type: witness.result_type().clone(),
    };
    let next = source
        .advance_source_mixed652(&delta, &handles, &reversed)
        .unwrap();
    assert_eq!(next, source);
    assert!(next.coordinates.shares_root_with(&source.coordinates));
    let bad = RelationDelta {
        removed: vec![row(0)],
        inserted: vec![row(0)],
        result_type: witness.result_type().clone(),
    };
    assert!(
        source
            .advance_source_mixed652(&bad, &[handle(9999)], &[handle(9999)])
            .is_err()
    );
    let duplicate = RelationDelta {
        removed: vec![row(0), row(0)],
        inserted: vec![row(0), row(0)],
        result_type: witness.result_type().clone(),
    };
    assert!(
        source
            .advance_source_mixed652(&duplicate, &[handle(0), handle(0)], &[handle(0), handle(0)])
            .is_err()
    );
    assert!(
        source
            .advance_source_mixed652(&bad, &[handle(0)], &[handle(7)])
            .is_err()
    );
}

#[test]
fn cont1078_historical_class_coordinates_handle_aliases_wide_tuples_and_absent_classes() {
    let eq = SemanticId::new(1078_801);
    let relation = SemanticId::new(1078_802);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1078_803));
    environment.pin_module(eq, digest);
    let mut schema = Schema::new(SchemaRevisionId::new(1078_804));
    schema
        .define_relation(RelationDef {
            id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::Text); 5],
            semantics: RelationSemantics::Set {
                column_equivalences: vec![eq; 5],
            },
        })
        .unwrap();
    let context = SemanticContext {
        schema,
        environment,
    };
    let row = |s: &str| vec![Value::Text(s.into()); 5];
    let rows = vec![row("Alpha"), row("Beta"), row("Gamma")];
    let ty = RelExpr::Scan(relation)
        .typecheck(&context, &registry)
        .unwrap();
    let source = RelationBaseWitness::build(
        RevisionId::new(19),
        relation,
        &rows,
        ty,
        &context,
        &registry,
    )
    .unwrap();
    let handles = source.occurrence_handles_in_logical_order();
    let extra = OccurrenceHandle {
        slot: 99,
        generation: 0,
    };
    let choices = [
        row("ALPHA"),
        row("BETA"),
        row("GAMMA"),
        row("NEW"),
        row("new"),
        row("different"),
    ];
    // Includes same-class updates, occupied-class swaps, collisions with
    // surviving classes and duplicate absent aliases at independently edited handles.
    for code in 0..8usize.pow(4) {
        let mut digits = code;
        let mut edits = Vec::new();
        let mut endpoint = Vec::new();
        for (index, handle) in handles.iter().copied().chain([extra]).enumerate() {
            let choice = digits % 8;
            digits /= 8;
            match choice {
                0 => {
                    if let Some(value) = rows.get(index) {
                        endpoint.push(value.clone());
                    }
                }
                1 => edits.push((handle, None)),
                i => {
                    let value = choices[i - 2].clone();
                    endpoint.push(value.clone());
                    edits.push((handle, Some(value)));
                }
            }
        }
        let full = endpoint
            .iter()
            .map(|value| source.canonical_key(value).unwrap())
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            == endpoint.len();
        assert_eq!(
            source
                .certify_historical_set_edits1055(edits.iter().map(|(h, r)| (*h, r.as_deref())))
                .unwrap(),
            full,
            "case {code}"
        );
    }
    assert!(
        !source
            .certify_historical_set_edits1055([(handles[1], None), (handles[0], None)].into_iter())
            .unwrap()
    );
    assert!(
        !source
            .certify_historical_set_edits1055(
                [(
                    OccurrenceHandle {
                        slot: 0,
                        generation: 1
                    },
                    None
                )]
                .into_iter()
            )
            .unwrap()
    );
    assert!(
        source
            .certify_historical_set_edits1055([(handles[0], Some(&rows[0][..4]))].into_iter())
            .is_err()
    );
}

#[test]
fn cont1103_hot_duplicate_class_posting_fixed_suffix() {
    use cfmd_allocator::{MetadataAllocation, PersistentAllocation, ValueAllocation};
    let (fixture, _, registry, context) = fixture(true, false);
    let entity_type = SemanticId::new(910_004);
    let row = |id| {
        vec![Value::HistoricalEntityId {
            entity_type,
            id: EntityId::new(id),
        }]
    };
    for n in [4096, 32768] {
        let handles = (0..n)
            .map(|i| OccurrenceHandle {
                slot: 3 * i + 7,
                generation: (i % 7) as u64 + 1,
            })
            .collect::<Vec<_>>();
        let rows = (0..n).map(|i| row((i % 2) as u128)).collect::<Vec<_>>();
        let start = std::time::Instant::now();
        let before_seed = PersistentAllocation::snapshot();
        let source = RelationBaseWitness::build_with_occurrence_handles(
            RevisionId::new(100),
            fixture.relation(),
            &rows,
            &handles,
            fixture.result_type().clone(),
            &context,
            &registry,
        )
        .unwrap();
        let seed_elapsed = start.elapsed().as_nanos();
        let seed_bytes =
            PersistentAllocation::snapshot().requested_bytes - before_seed.requested_bytes;
        let del = [(handles[n / 2], rows[n / 2].clone())];
        let upd = [(handles[0], rows[0].clone(), row(1))];
        let add = [row(1)];
        let mut expected = handles
            .iter()
            .copied()
            .zip(rows.iter().cloned())
            .collect::<BTreeMap<_, _>>();
        expected.remove(&del[0].0);
        expected.insert(upd[0].0, upd[0].2.clone());
        let born = OccurrenceHandle {
            slot: source.next_occurrence_slot(),
            generation: 0,
        };
        expected.insert(born, add[0].clone());
        let expected_rows = expected.values().cloned().collect::<Vec<_>>();
        let expected_handles = expected.keys().copied().collect::<Vec<_>>();
        let independent = RelationBaseWitness::build_with_occurrence_handles(
            RevisionId::new(101),
            fixture.relation(),
            &expected_rows,
            &expected_handles,
            fixture.result_type().clone(),
            &context,
            &registry,
        )
        .unwrap();
        for trial in 0..7 {
            let before = PersistentAllocation::snapshot();
            let meta = MetadataAllocation::snapshot();
            let value = ValueAllocation::snapshot();
            let start = std::time::Instant::now();
            let receipt = source
                .advance_exact_source_mixed652(RevisionId::new(101), &del, &upd, &add, &registry)
                .unwrap();
            let elapsed = start.elapsed().as_nanos();
            let after = PersistentAllocation::snapshot();
            let after_meta = MetadataAllocation::snapshot();
            let after_value = ValueAllocation::snapshot();
            let next = receipt.successor();
            assert!(receipt.certifies_transition(&source, RevisionId::new(101), &del, &upd, &add));
            assert_eq!(receipt.created_handles(), &[born]);
            assert_eq!(next.occurrence_handles_in_logical_order(), expected_handles);
            assert!(next.certifies_live_reconstruction(&independent));
            assert!(
                next.certify_borrowed_live_rows(
                    expected_rows.iter(),
                    next.result_type(),
                    &context,
                    &registry
                )
                .unwrap()
            );
            assert!(
                source
                    .certify_borrowed_live_rows(
                        rows.iter(),
                        source.result_type(),
                        &context,
                        &registry
                    )
                    .unwrap()
            );
            assert!(next.logical_position_of_handle(del[0].0).is_none());
            assert!(
                next.logical_position_of_handle(OccurrenceHandle {
                    generation: del[0].0.generation + 1,
                    ..del[0].0
                })
                .is_none()
            );
            assert_eq!(
                next.live_gamma_class_handles(&row(1)).unwrap().next(),
                Some(handles[0])
            );
            println!(
                "CONT1103_HOT,{n},{trial},{elapsed},{},{},{},{},{seed_elapsed},{seed_bytes},PASS",
                after.requested_bytes - before.requested_bytes,
                after.allocations - before.allocations,
                after_meta.requested_bytes - meta.requested_bytes,
                after_value.requested_bytes - value.requested_bytes
            );
            let before = PersistentAllocation::snapshot();
            let start = std::time::Instant::now();
            let noop = source
                .advance_exact_source_updates644(
                    RevisionId::new(101),
                    &[(handles[n / 2], rows[n / 2].clone(), rows[n / 2].clone())],
                    &registry,
                )
                .unwrap();
            let elapsed = start.elapsed().as_nanos();
            assert!(
                noop.successor()
                    .entity_postings
                    .coordinates
                    .shares_root_with(&source.entity_postings.coordinates)
            );
            println!(
                "CONT1103_CANCEL,{n},{trial},{elapsed},{},PASS",
                PersistentAllocation::snapshot().requested_bytes - before.requested_bytes
            );
        }
        let stale = [(
            OccurrenceHandle {
                generation: del[0].0.generation + 1,
                ..del[0].0
            },
            del[0].1.clone(),
        )];
        assert!(
            source
                .advance_exact_source_mixed652(RevisionId::new(101), &stale, &[], &[], &registry)
                .is_err()
        );
        let duplicate = [del[0].clone(), del[0].clone()];
        assert!(
            source
                .advance_exact_source_mixed652(
                    RevisionId::new(101),
                    &duplicate,
                    &[],
                    &[],
                    &registry
                )
                .is_err()
        );
    }
}
