mod carrier;
mod live_refs;
mod state;
mod storage;
mod value;

pub use carrier::{Carrier, CarrierOwner, CarrierPayload, CarrierSemanticCoordinate};
pub use live_refs::{
    LiveRefConsumers, LiveRefSensitivityIndex, NativeRelationOrder1117, PinnedRelationOrder1117,
};
pub use state::{
    DatabaseState, FiniteModel, ModelError, ModelNonRelationMut, ModelNonRelationState,
    ModelNonRelationView, NormalizedDatabaseState,
};
pub use storage::{CowMap, CowValue, ModelFields, RelationStore, SharedRelationRows};
pub use value::{
    PayloadBox, PayloadText, PayloadVec, RawValueCompare1262, Value, ValueProduct,
    try_raw_text_equal1262,
};

#[cfg(test)]
mod tests {
    use std::{
        collections::{BTreeMap, BTreeSet},
        sync::Arc,
    };

    use kernel_identity::DenseEntityIds;
    use kernel_types::{EntityId, RevisionId, SemanticId, StableRowHandle};

    use super::*;
    use crate::storage::SharedRelationRowsRepr;

    #[test]
    fn cont364_consuming_nonrelation_state_releases_carrier_owned_row_payload() {
        let relation = SemanticId::new(364_001);
        let carrier = Arc::new(Carrier::new_relation_occurrence(
            relation,
            Arc::new(vec![Value::I64(364)]),
            RevisionId::new(364),
            StableRowHandle {
                slot: 0,
                generation: 0,
            },
            Arc::<[CarrierSemanticCoordinate]>::from([]),
        ));
        let mut state = DatabaseState::default();
        assert!(
            state
                .model
                .relations
                .insert_carriers(relation, vec![Arc::clone(&carrier)])
        );
        assert_eq!(Arc::strong_count(&carrier), 2);
        let rowless = state.into_non_relation_state();
        assert_eq!(Arc::strong_count(&carrier), 1);
        assert!(rowless.view().carriers.is_empty());
        assert!(rowless.view().fields.is_empty());
    }

    #[test]
    fn carrier_owned_relation_root_is_single_authority_and_persistent() {
        let relation = SemanticId::new(700_001);
        let revision = RevisionId::new(11);
        let carrier = |slot: usize, value: i64| {
            Arc::new(Carrier::new_relation_occurrence(
                relation,
                Arc::new(vec![Value::I64(value)]),
                revision,
                StableRowHandle {
                    slot,
                    generation: 0,
                },
                Arc::<[CarrierSemanticCoordinate]>::from([]),
            ))
        };
        let first = carrier(1, 10);
        let second = carrier(2, 20);
        let mut store = RelationStore::default();
        assert!(store.insert_carriers(relation, vec![Arc::clone(&first), Arc::clone(&second)]));

        let root = store.get(&relation).expect("carrier relation root");
        assert!(root.is_carrier_owned());
        assert!(Arc::ptr_eq(root.carrier_at(0).unwrap(), &first));
        assert_eq!(
            root.materialize_owned(),
            vec![vec![Value::I64(10)], vec![Value::I64(20)]]
        );

        let snapshot = root.clone();
        let replacement = carrier(3, 30);
        assert!(store.patch_carriers_persistent(relation, &[0], vec![Arc::clone(&replacement)],));
        let next = store.get(&relation).expect("next carrier relation root");
        assert!(next.is_carrier_owned());
        assert_eq!(
            next.materialize_owned(),
            vec![vec![Value::I64(20)], vec![Value::I64(30)]]
        );
        assert!(Arc::ptr_eq(next.carrier_at(1).unwrap(), &replacement));

        assert_eq!(
            snapshot.materialize_owned(),
            vec![vec![Value::I64(10)], vec![Value::I64(20)]]
        );
        assert!(Arc::ptr_eq(snapshot.carrier_at(0).unwrap(), &first));
        assert!(
            snapshot
                .patch_persistent(&[], vec![vec![Value::I64(99)]])
                .is_none()
        );
    }

    #[test]
    fn cont842_carrier_base_replacement_overlay_is_accounted_and_reclaimed() {
        let relation = SemanticId::new(842_001);
        let carrier = |slot: usize, value: i64| {
            Arc::new(Carrier::new_relation_occurrence(
                relation,
                Arc::new(vec![Value::I64(value)]),
                RevisionId::new(842),
                StableRowHandle {
                    slot,
                    generation: 0,
                },
                Arc::<[CarrierSemanticCoordinate]>::from([]),
            ))
        };
        let base = SharedRelationRows::from_relation_carriers(
            relation,
            (0..16).map(|slot| carrier(slot, slot as i64)).collect(),
        )
        .unwrap();
        let first = base
            .patch_carriers_native(relation, &[], &[(4, carrier(4, 404))], vec![])
            .unwrap();
        let empty = base
            .patch_carriers_native(relation, &[], &[], vec![])
            .unwrap();
        assert_eq!(first.owned_delta_row_count(), 1);
        assert_eq!(
            first.persistent_delta_structural_nodes(),
            empty.persistent_delta_structural_nodes() + 1
        );
        assert!(first.persistent_delta_nodes_new_since(&empty) >= 1);
        assert!(
            first.persistent_delta_nodes_new_since(&empty)
                <= first.persistent_delta_structural_nodes()
        );
        assert_eq!(first.carrier_at(4).unwrap().occurrence().slot, 4);
        assert_eq!(first.get(4), Some(&vec![Value::I64(404)]));
        assert_eq!(base.get(4), Some(&vec![Value::I64(4)]));

        let second = first
            .patch_carriers_native(
                relation,
                &[],
                &[(4, carrier(4, 405)), (12, carrier(12, 1205))],
                vec![],
            )
            .unwrap();
        assert_eq!(second.owned_delta_row_count(), 2);
        assert!(second.persistent_delta_structural_nodes() >= 2);
        assert!(second.persistent_delta_nodes_new_since(&first) > 0);
        assert!(
            second.persistent_delta_nodes_new_since(&first)
                <= second.persistent_delta_structural_nodes()
        );
        assert_eq!(second.get(4), Some(&vec![Value::I64(405)]));
        assert_eq!(first.get(4), Some(&vec![Value::I64(404)]));
        let first_only = first.unique_delta_storage_probe_against(&second);
        assert!(first_only.total_nodes() > 0);
        assert!(!first_only.is_fully_reclaimed());
        drop(first);
        assert!(first_only.is_fully_reclaimed());

        let third = second
            .patch_carriers_persistent(relation, &[4], vec![carrier(100, 1000)])
            .unwrap();
        assert_eq!(third.owned_delta_row_count(), 2);
        assert_eq!(third.len(), 16);
        assert_eq!(third.get(4), Some(&vec![Value::I64(5)]));
        assert_eq!(third.get(15), Some(&vec![Value::I64(1000)]));
        assert_eq!(third.carrier_at(15).unwrap().occurrence().slot, 100);
        let third_update = third
            .patch_carriers_native(relation, &[], &[(15, carrier(100, 1001))], vec![])
            .unwrap();
        assert_eq!(third_update.owned_delta_row_count(), 2);
        assert!(third_update.persistent_delta_nodes_new_since(&third) > 0);
        assert_eq!(third_update.get(15), Some(&vec![Value::I64(1001)]));
        assert_eq!(third.get(15), Some(&vec![Value::I64(1000)]));
    }

    #[test]
    fn cont842_sorted_batch_replacements_preserve_branching_snapshots_and_exact_handles() {
        let relation = SemanticId::new(842_002);
        let carrier = |slot: usize, value: i64| {
            Arc::new(Carrier::new_relation_occurrence(
                relation,
                Arc::new(vec![Value::I64(value)]),
                RevisionId::new(842),
                StableRowHandle {
                    slot,
                    generation: 0,
                },
                Arc::<[CarrierSemanticCoordinate]>::from([]),
            ))
        };
        let source = SharedRelationRows::from_relation_carriers(
            relation,
            (0..256).map(|slot| carrier(slot, slot as i64)).collect(),
        )
        .unwrap();
        let even_updates = (0..128)
            .map(|offset| (offset * 2, carrier(offset * 2, 1000 + offset as i64)))
            .collect::<Vec<_>>();
        let odd_updates = (0..128)
            .map(|offset| {
                (
                    offset * 2 + 1,
                    carrier(offset * 2 + 1, 2000 + offset as i64),
                )
            })
            .collect::<Vec<_>>();
        let left = source
            .patch_carriers_native(relation, &[], &even_updates, vec![])
            .unwrap();
        let right = source
            .patch_carriers_native(relation, &[], &odd_updates, vec![])
            .unwrap();
        assert_eq!(left.owned_delta_row_count(), 128);
        assert_eq!(right.owned_delta_row_count(), 128);
        assert!(left.persistent_delta_structural_nodes() < 256);
        assert!(right.persistent_delta_structural_nodes() < 256);
        for slot in 0..256 {
            let expected_left = if slot % 2 == 0 {
                1000 + (slot / 2) as i64
            } else {
                slot as i64
            };
            let expected_right = if slot % 2 != 0 {
                2000 + (slot / 2) as i64
            } else {
                slot as i64
            };
            assert_eq!(source.get(slot), Some(&vec![Value::I64(slot as i64)]));
            assert_eq!(left.get(slot), Some(&vec![Value::I64(expected_left)]));
            assert_eq!(right.get(slot), Some(&vec![Value::I64(expected_right)]));
            assert_eq!(left.carrier_at(slot).unwrap().occurrence().slot, slot);
            assert_eq!(right.carrier_at(slot).unwrap().occurrence().slot, slot);
        }
        let invalid = left.patch_carriers_native(
            relation,
            &[],
            &[(5, carrier(5, 10)), (4, carrier(4, 11))],
            vec![],
        );
        assert!(invalid.is_none());
        assert!(
            left.patch_carriers_native(relation, &[], &[(4, carrier(999, 42))], vec![],)
                .is_none()
        );
        let left_unique = left.unique_delta_storage_probe_against(&right);
        assert!(left_unique.total_nodes() > 0);
        assert!(!left_unique.is_fully_reclaimed());
        drop(left);
        assert!(left_unique.is_fully_reclaimed());
        assert_eq!(
            right.carrier_rank_in_order(StableRowHandle {
                slot: 255,
                generation: 0
            }),
            Some(255)
        );
    }

    #[test]
    fn carrier_rank_select_uses_one_immutable_row_authority_across_4096_transitions() {
        let relation = SemanticId::new(700_109);
        let make = |slot: usize, generation: u64| {
            Arc::new(Carrier::new_relation_occurrence(
                relation,
                Arc::new(vec![Value::I64((slot % 5) as i64)]),
                RevisionId::new(101),
                StableRowHandle { slot, generation },
                Arc::<[CarrierSemanticCoordinate]>::from([]),
            ))
        };
        let initial = (0..256).map(|slot| make(slot, 0)).collect();
        let mut root = SharedRelationRows::from_relation_carriers(relation, initial).unwrap();
        let mut handles = (0..256)
            .map(|slot| StableRowHandle {
                slot,
                generation: 0,
            })
            .collect::<Vec<_>>();
        let mut state = 0x123456789abcdef_u64;
        for step in 0..4096usize {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let removed_position = (state as usize) % handles.len();
            let deleted = handles.remove(removed_position);
            let snapshot = root.clone();
            let appended = StableRowHandle {
                slot: 256 + step,
                generation: if step % 7 == 0 { 3 } else { 0 },
            };
            root = root
                .patch_carriers_persistent(
                    relation,
                    &[removed_position],
                    vec![make(appended.slot, appended.generation)],
                )
                .unwrap();
            handles.push(appended);
            assert_eq!(root.carrier_rank_in_order(deleted), None);
            assert_eq!(
                snapshot.carrier_rank_in_order(deleted),
                Some(removed_position)
            );
            for (position, handle) in handles.iter().enumerate() {
                assert_eq!(root.carrier_rank_in_order(*handle), Some(position));
                assert_eq!(root.carrier_at(position).unwrap().occurrence(), *handle);
            }
        }
    }

    #[test]
    fn unchanged_relation_root_is_an_exact_ordered_occurrence_frame() {
        let original = SharedRelationRows::from(vec![
            vec![Value::Text("Ab".into())],
            vec![Value::Text("aB".into())],
            vec![Value::Text("Ab".into())],
        ]);
        let snapshot = original.clone();
        assert!(original.shares_storage_with(&snapshot));
        assert_eq!(
            original.iter().collect::<Vec<_>>(),
            snapshot.iter().collect::<Vec<_>>()
        );

        let appended = snapshot.append_persistent(vec![vec![Value::Text("c".into())]]);
        assert!(!original.shares_storage_with(&appended));
        let copied = appended.clone();
        assert!(appended.shares_storage_with(&copied));
        let removed = appended.patch_persistent(&[0], Vec::new()).unwrap();
        assert!(!appended.shares_storage_with(&removed));
        assert_eq!(removed[0], vec![Value::Text("aB".into())]);
        assert_eq!(original[0], vec![Value::Text("Ab".into())]);

        let rebuilt = SharedRelationRows::from(original.materialize_owned());
        assert_eq!(rebuilt, original);
        assert!(!rebuilt.shares_storage_with(&original));
    }

    #[test]
    fn structural_values_are_identity_free_until_reference_is_explicit() {
        let left = Value::Product(
            BTreeMap::from([
                (SemanticId::new(1), Value::I64(1)),
                (SemanticId::new(2), Value::Text("x".into())),
            ])
            .into(),
        );
        let right = left.clone();
        assert_eq!(left, right);
    }

    #[test]
    fn set_and_map_equality_are_explicit_semantic_inputs() {
        let text_equivalence = SemanticId::new(900);
        let set = Value::Set {
            equivalence: text_equivalence,
            elements: vec![Value::Text("A".into()), Value::Text("a".into())].into(),
        };
        let map = Value::Map {
            key_equivalence: text_equivalence,
            entries: vec![(Value::Text("A".into()), Value::I64(1))].into(),
        };
        assert!(matches!(
            set,
            Value::Set {
                equivalence,
                ..
            } if equivalence == text_equivalence
        ));
        assert!(matches!(
            map,
            Value::Map {
                key_equivalence,
                ..
            } if key_equivalence == text_equivalence
        ));
    }

    #[test]
    fn persistent_model_fields_exactly_match_ordered_reference_across_snapshots() {
        let field = SemanticId::new(77);
        let mut expected = BTreeMap::new();
        for i in 0..4096_u128 {
            expected.insert(
                (field, EntityId::new(i)),
                Value::I64(i64::try_from(i).expect("bounded fixture")),
            );
        }
        let original = ModelFields::from(expected.clone());
        let mut next = original.clone();
        assert!(original.shares_storage_with(&next));
        next.insert((field, EntityId::new(2048)), Value::I64(-9));
        expected.insert((field, EntityId::new(2048)), Value::I64(-9));
        assert!(original.shares_base_with(&next));
        assert_eq!(next.changed_coordinate_count(), 1);
        assert_eq!(
            original.get(&(field, EntityId::new(2048))),
            Some(&Value::I64(2048))
        );
        assert_eq!(
            next.get(&(field, EntityId::new(2048))),
            Some(&Value::I64(-9))
        );
        assert!(!original.shares_storage_with(&next));
        let retained = next.clone();
        let mut pseudo = 0x00C0_FFEE_u64;
        for _ in 0..512 {
            pseudo = pseudo
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            let index = u128::from(pseudo % 5000);
            let key = (field, EntityId::new(index));
            if pseudo & 256 != 0 {
                assert_eq!(next.remove(&key), expected.remove(&key));
            } else {
                let value = Value::I64(-i64::try_from(pseudo >> 8).expect("bounded fixture"));
                assert_eq!(next.insert(key, value.clone()), expected.insert(key, value));
            }
        }
        assert_eq!(next.len(), expected.len());
        assert!(next.iter().eq(expected.iter()));
        assert!(!retained.shares_storage_with(&next));
        assert_eq!(
            retained.get(&(field, EntityId::new(2048))),
            Some(&Value::I64(-9))
        );
        assert!(
            ModelFields::from_sorted_unique(vec![
                ((field, EntityId::new(1)), Value::I64(1)),
                ((field, EntityId::new(1)), Value::I64(2))
            ])
            .is_none()
        );
    }

    #[test]
    fn normalization_of_live_snapshot_keeps_all_three_shared_roots() {
        let entity = EntityId::new(1);
        let entity_type = SemanticId::new(10);
        let field = SemanticId::new(11);
        let mut original = DatabaseState::default();
        original.lifecycle.entities.insert(entity);
        original.lifecycle.roots.insert(entity);
        original
            .model
            .carriers
            .insert(entity_type, [entity].into_iter().collect());
        original
            .model
            .fields
            .insert((field, entity), Value::I64(17));
        let retained = original.clone();
        let normalized = original.normalize_certified().unwrap();
        assert!(
            normalized
                .state
                .model
                .fields
                .shares_storage_with(&retained.model.fields)
        );
        assert!(
            normalized
                .state
                .model
                .carriers
                .shares_storage_with(&retained.model.carriers)
        );
        assert!(
            normalized
                .state
                .lifecycle
                .shares_storage_with(&retained.lifecycle)
        );
        assert_eq!(normalized.state, retained);
    }

    #[test]
    fn normalization_of_dead_field_detaches_only_affected_map() {
        let live = EntityId::new(1);
        let dead = EntityId::new(2);
        let mut original = DatabaseState::default();
        original.lifecycle.entities.insert(live);
        original.lifecycle.roots.insert(live);
        original
            .model
            .carriers
            .insert(SemanticId::new(10), [live].into_iter().collect());
        original
            .model
            .fields
            .insert((SemanticId::new(11), dead), Value::I64(3));
        let retained = original.clone();
        let normalized = original.normalize_certified().unwrap();
        assert!(
            !normalized
                .state
                .model
                .fields
                .shares_storage_with(&retained.model.fields)
        );
        assert!(
            normalized
                .state
                .model
                .carriers
                .shares_storage_with(&retained.model.carriers)
        );
        assert!(
            normalized
                .state
                .lifecycle
                .shares_storage_with(&retained.lifecycle)
        );
        assert!(normalized.state.model.fields.is_empty());
        assert!(
            retained
                .model
                .fields
                .contains_key(&(SemanticId::new(11), dead))
        );
    }

    #[test]
    fn normalization_removes_dead_entities_from_carriers_and_owned_fields() {
        let live = EntityId::new(1);
        let dead = EntityId::new(2);
        let entity_type = SemanticId::new(10);
        let field = SemanticId::new(11);
        let mut state = DatabaseState::default();
        state.lifecycle.entities.extend([live, dead]);
        state.lifecycle.roots.insert(live);
        state
            .model
            .carriers
            .insert(entity_type, [live, dead].into_iter().collect());
        state.model.fields.insert((field, dead), Value::I64(7));

        let normalized = state.normalize().unwrap();
        assert_eq!(
            normalized.model.carriers[&entity_type],
            [live].into_iter().collect()
        );
        assert!(!normalized.model.fields.contains_key(&(field, dead)));
    }

    #[test]
    fn surviving_entity_cannot_keep_dangling_live_reference() {
        let live = EntityId::new(1);
        let dead = EntityId::new(2);
        let entity_type = SemanticId::new(10);
        let field = SemanticId::new(11);
        let mut state = DatabaseState::default();
        state.lifecycle.entities.extend([live, dead]);
        state.lifecycle.roots.insert(live);
        state
            .model
            .carriers
            .insert(entity_type, [live, dead].into_iter().collect());
        state.model.fields.insert(
            (field, live),
            Value::LiveEntityRef {
                entity_type,
                id: dead,
            },
        );

        assert_eq!(
            state.normalize(),
            Err(ModelError::DanglingLiveReference(dead))
        );
    }

    #[test]
    fn historical_identity_may_outlive_entity() {
        let live = EntityId::new(1);
        let dead = EntityId::new(2);
        let entity_type = SemanticId::new(10);
        let field = SemanticId::new(11);
        let mut state = DatabaseState::default();
        state.lifecycle.entities.extend([live, dead]);
        state.lifecycle.roots.insert(live);
        state
            .model
            .carriers
            .insert(entity_type, [live, dead].into_iter().collect());
        state.model.fields.insert(
            (field, live),
            Value::HistoricalEntityId {
                entity_type,
                id: dead,
            },
        );

        let normalized = state.normalize().unwrap();
        assert_eq!(
            normalized.model.fields[&(field, live)],
            Value::HistoricalEntityId {
                entity_type,
                id: dead
            }
        );
    }

    #[test]
    fn reverse_live_ref_sensitivity_indexes_nested_fields_and_relation_rows() {
        let owner = EntityId::new(1);
        let target = EntityId::new(2);
        let entity_type = SemanticId::new(10);
        let field = SemanticId::new(11);
        let relation = SemanticId::new(12);
        let ids = DenseEntityIds::compile(&BTreeSet::from([owner, target])).unwrap();
        let mut model = FiniteModel::default();
        model.fields.insert(
            (field, owner),
            Value::Product(
                BTreeMap::from([(
                    SemanticId::new(99),
                    Value::Option(Some(PayloadBox::new(Value::LiveEntityRef {
                        entity_type,
                        id: target,
                    }))),
                )])
                .into(),
            ),
        );
        model.relations.insert(
            relation,
            vec![
                vec![Value::I64(1)],
                vec![Value::LiveEntityRef {
                    entity_type,
                    id: target,
                }],
            ],
        );

        let sensitivity = LiveRefSensitivityIndex::compile(&model, &ids);
        let consumers = sensitivity.consumers(ids.local(target).unwrap()).unwrap();
        assert!(consumers.fields().contains(&(field, owner)));
        assert_eq!(
            consumers.relation_rows().get(&relation),
            Some(&BTreeSet::from([1]))
        );
    }

    #[test]
    fn relation_sensitivity_recompile_shares_unaffected_partitions() {
        let target = EntityId::new(2);
        let entity_type = SemanticId::new(10);
        let changed_relation = SemanticId::new(12);
        let stable_relation = SemanticId::new(13);
        let ids = DenseEntityIds::compile(&BTreeSet::from([target])).unwrap();
        let mut model = FiniteModel::default();
        model.relations.insert(
            changed_relation,
            vec![vec![Value::LiveEntityRef {
                entity_type,
                id: target,
            }]],
        );
        model.relations.insert(
            stable_relation,
            vec![vec![Value::LiveEntityRef {
                entity_type,
                id: target,
            }]],
        );

        let original = LiveRefSensitivityIndex::compile(&model, &ids);
        let original_stable = Arc::clone(&original.relations[&stable_relation]);
        let original_changed = Arc::clone(&original.relations[&changed_relation]);
        model
            .relations
            .insert(changed_relation, vec![vec![Value::I64(7)]]);
        let updated =
            original.with_relations_recompiled(&model, &ids, &BTreeSet::from([changed_relation]));

        assert!(
            original
                .field_by_target
                .shares_root_with(&updated.field_by_target)
        );
        assert!(
            original
                .field_unresolved
                .shares_root_with(&updated.field_unresolved)
        );
        assert!(Arc::ptr_eq(
            &original_stable,
            &updated.relations[&stable_relation]
        ));
        assert!(!Arc::ptr_eq(
            &original_changed,
            &updated.relations[&changed_relation]
        ));
        assert!(
            updated
                .consumers(ids.local(target).unwrap())
                .unwrap()
                .relation_rows()
                .get(&changed_relation)
                .is_none()
        );
    }

    #[test]
    fn relation_sensitivity_delta_maintains_stable_tokens_and_current_ranks() {
        let target = EntityId::new(2);
        let entity_type = SemanticId::new(10);
        let relation = SemanticId::new(12);
        let ids = DenseEntityIds::compile(&BTreeSet::from([target])).unwrap();
        let live_ref = || Value::LiveEntityRef {
            entity_type,
            id: target,
        };
        let mut model = FiniteModel::default();
        model.relations.insert(
            relation,
            vec![vec![live_ref()], vec![Value::I64(7)], vec![live_ref()]],
        );

        let original = LiveRefSensitivityIndex::compile(&model, &ids);
        let updated = original
            .with_relation_delta(relation, &[0], &[vec![live_ref()]], &ids)
            .unwrap();

        assert_eq!(
            original
                .consumers(ids.local(target).unwrap())
                .unwrap()
                .relation_rows()
                .get(&relation),
            Some(&BTreeSet::from([0, 2]))
        );
        assert_eq!(
            updated
                .consumers(ids.local(target).unwrap())
                .unwrap()
                .relation_rows()
                .get(&relation),
            Some(&BTreeSet::from([1, 2]))
        );
    }

    #[test]
    fn cont1055_borrowed_consumer_positions_match_full_index_after_replacement_and_retirement() {
        let a = EntityId::new(1);
        let b = EntityId::new(2);
        let kind = SemanticId::new(1055_901);
        let relation = SemanticId::new(1055_902);
        let ids = DenseEntityIds::compile(&BTreeSet::from([a, b])).unwrap();
        let row = |id| {
            vec![Value::LiveEntityRef {
                entity_type: kind,
                id,
            }]
        };
        let mut model = FiniteModel::default();
        model
            .relations
            .insert(relation, vec![row(a), row(b), row(a), row(b)]);
        let old = LiveRefSensitivityIndex::compile(&model, &ids);
        let new = old
            .with_relation_finite_delta1052(relation, &[0, 2], &[row(b), row(a)], &[(2, 0)], &ids)
            .unwrap();
        model
            .relations
            .insert(relation, vec![row(b), row(b), row(b), row(a)]);
        let oracle = LiveRefSensitivityIndex::compile(&model, &ids);
        for entity in [a, b] {
            let local = ids.local(entity).unwrap();
            let mut actual = BTreeSet::new();
            new.visit_relation_consumer_positions1055(local, |r, p| {
                actual.insert((r, p));
            })
            .unwrap();
            let expected = oracle
                .consumers(local)
                .unwrap()
                .relation_rows()
                .iter()
                .flat_map(|(&r, ps)| ps.iter().map(move |&p| (r, p)))
                .collect::<BTreeSet<_>>();
            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn database_state_clone_path_copies_only_the_mutated_relation() {
        let stable_relation = SemanticId::new(700);
        let changed_relation = SemanticId::new(701);
        let entity_type = SemanticId::new(702);
        let field = SemanticId::new(703);
        let entity = EntityId::new(1);
        let mut original = DatabaseState::default();
        original
            .model
            .carriers
            .insert(entity_type, [entity].into_iter().collect());
        original.model.fields.insert((field, entity), Value::I64(9));
        original
            .model
            .relations
            .insert(stable_relation, vec![vec![Value::I64(1)]]);
        original
            .model
            .relations
            .insert(changed_relation, vec![vec![Value::I64(2)]]);
        original.lifecycle.entities.insert(entity);

        let mut candidate = original.clone();
        assert!(Arc::ptr_eq(
            &original.model.carriers.0,
            &candidate.model.carriers.0
        ));
        assert!(
            original
                .model
                .fields
                .shares_storage_with(&candidate.model.fields)
        );
        assert!(Arc::ptr_eq(&original.lifecycle.0, &candidate.lifecycle.0));
        assert!(Arc::ptr_eq(
            &original.model.relations.0.0,
            &candidate.model.relations.0.0
        ));

        candidate
            .model
            .relations
            .get_mut(&changed_relation)
            .unwrap()
            .push(vec![Value::I64(3)]);

        assert!(Arc::ptr_eq(
            &original.model.carriers.0,
            &candidate.model.carriers.0
        ));
        assert!(
            original
                .model
                .fields
                .shares_storage_with(&candidate.model.fields)
        );
        assert!(Arc::ptr_eq(&original.lifecycle.0, &candidate.lifecycle.0));
        assert!(!Arc::ptr_eq(
            &original.model.relations.0.0,
            &candidate.model.relations.0.0
        ));
        let original_stable = match &original.model.relations.0[&stable_relation].0 {
            SharedRelationRowsRepr::Materialized(rows) => rows,
            SharedRelationRowsRepr::DeltaRoot(_) => panic!("unexpected patch"),
            SharedRelationRowsRepr::CarrierMaterialized(_)
            | SharedRelationRowsRepr::CarrierDeltaRoot(_) => {
                panic!("unexpected Carrier authority in legacy storage test")
            }
        };
        let candidate_stable = match &candidate.model.relations.0[&stable_relation].0 {
            SharedRelationRowsRepr::Materialized(rows) => rows,
            SharedRelationRowsRepr::DeltaRoot(_) => panic!("unexpected patch"),
            SharedRelationRowsRepr::CarrierMaterialized(_)
            | SharedRelationRowsRepr::CarrierDeltaRoot(_) => {
                panic!("unexpected Carrier authority in legacy storage test")
            }
        };
        let original_changed = match &original.model.relations.0[&changed_relation].0 {
            SharedRelationRowsRepr::Materialized(rows) => rows,
            SharedRelationRowsRepr::DeltaRoot(_) => panic!("unexpected patch"),
            SharedRelationRowsRepr::CarrierMaterialized(_)
            | SharedRelationRowsRepr::CarrierDeltaRoot(_) => {
                panic!("unexpected Carrier authority in legacy storage test")
            }
        };
        let candidate_changed = match &candidate.model.relations.0[&changed_relation].0 {
            SharedRelationRowsRepr::Materialized(rows) => rows,
            SharedRelationRowsRepr::DeltaRoot(_) => panic!("unexpected patch"),
            SharedRelationRowsRepr::CarrierMaterialized(_)
            | SharedRelationRowsRepr::CarrierDeltaRoot(_) => {
                panic!("unexpected Carrier authority in legacy storage test")
            }
        };
        assert!(Arc::ptr_eq(original_stable, candidate_stable));
        assert!(!Arc::ptr_eq(original_changed, candidate_changed));
        assert_eq!(original.model.relations[&changed_relation].len(), 1);
        assert_eq!(candidate.model.relations[&changed_relation].len(), 2);
    }

    #[test]
    fn persistent_relation_append_defers_materialization_and_preserves_source() {
        let base = SharedRelationRows::from(vec![vec![Value::I64(1)], vec![Value::I64(2)]]);
        let appended = base.append_persistent(vec![vec![Value::I64(3)]]);

        let SharedRelationRowsRepr::DeltaRoot(_) = &appended.0 else {
            panic!("append must create a persistent delta root");
        };
        assert!(!appended.has_materialized_projection());
        assert_eq!(
            base.to_vec(),
            vec![vec![Value::I64(1)], vec![Value::I64(2)]]
        );
        assert_eq!(
            appended.to_vec(),
            vec![
                vec![Value::I64(1)],
                vec![Value::I64(2)],
                vec![Value::I64(3)]
            ]
        );
        assert!(!appended.has_materialized_projection());
    }

    #[test]
    fn relation_sensitivity_dense_delta_preserves_snapshot_and_exact_consumer_positions() {
        let target = EntityId::new(2);
        let entity_type = SemanticId::new(10);
        let relation = SemanticId::new(12);
        let ids = DenseEntityIds::compile(&BTreeSet::from([target])).unwrap();
        let live_ref = || Value::LiveEntityRef {
            entity_type,
            id: target,
        };
        let mut model = FiniteModel::default();
        model
            .relations
            .insert(relation, (0..4_096).map(|_| vec![live_ref()]).collect());

        let original = LiveRefSensitivityIndex::compile(&model, &ids);
        let updated = original
            .with_relation_delta(
                relation,
                &[0, 2_048, 4_095],
                &[vec![live_ref()], vec![Value::I64(7)], vec![live_ref()]],
                &ids,
            )
            .unwrap();

        let original_rows = original
            .consumers(ids.local(target).unwrap())
            .unwrap()
            .relation_rows()[&relation]
            .clone();
        let updated_rows = updated
            .consumers(ids.local(target).unwrap())
            .unwrap()
            .relation_rows()[&relation]
            .clone();

        assert_eq!(original_rows.len(), 4_096);
        assert_eq!(original_rows.first().copied(), Some(0));
        assert_eq!(original_rows.last().copied(), Some(4_095));
        assert_eq!(updated_rows.len(), 4_095);
        assert_eq!(updated_rows.first().copied(), Some(0));
        assert_eq!(updated_rows.last().copied(), Some(4_095));
        assert!(updated_rows.contains(&4_093));
        assert!(!updated_rows.contains(&4_094));
        assert!(updated_rows.contains(&4_095));
    }

    #[test]
    #[ignore = "diagnostic release benchmark"]
    #[allow(
        clippy::cast_precision_loss,
        reason = "This operation explicitly requests IEEE-754 rounding or a diagnostic ratio."
    )]
    fn benchmark_live_ref_sensitivity_sparse_dense_exact_delta_scaling() {
        use std::{hint::black_box, time::Instant};

        let target = EntityId::new(2);
        let entity_type = SemanticId::new(10);
        let relation = SemanticId::new(12);
        let ids = DenseEntityIds::compile(&BTreeSet::from([target])).unwrap();
        let target_local = ids.local(target).unwrap();

        for (label, row_count, stride) in [
            ("sparse-100k", 100_000usize, 1_000usize),
            ("sparse-500k", 500_000usize, 1_000usize),
            ("dense-100k", 100_000usize, 1usize),
            ("dense-500k", 500_000usize, 1usize),
        ] {
            let rows = (0..row_count)
                .map(|position| {
                    if position % stride == 0 {
                        vec![Value::LiveEntityRef {
                            entity_type,
                            id: target,
                        }]
                    } else {
                        vec![Value::I64(
                            i64::try_from(position & 1).expect("fixture value fits i64"),
                        )]
                    }
                })
                .collect::<Vec<_>>();
            let expected_consumers = row_count.div_ceil(stride);
            let mut model = FiniteModel::default();
            model.relations.insert(relation, rows);
            let sensitivity = LiveRefSensitivityIndex::compile(&model, &ids);

            let removed = if stride == 1 { row_count / 2 } else { 0 };
            let inserted = [vec![Value::LiveEntityRef {
                entity_type,
                id: target,
            }]];
            let warm_delta = sensitivity
                .with_relation_delta(relation, &[removed], &inserted, &ids)
                .unwrap();
            black_box(warm_delta);
            let warm_consumers = sensitivity.consumers(target_local).unwrap();
            black_box(warm_consumers);

            let iterations = 128usize;
            let delta_started = Instant::now();
            for _ in 0..iterations {
                let next = black_box(&sensitivity)
                    .with_relation_delta(relation, &[removed], black_box(&inserted), &ids)
                    .unwrap();
                black_box(next);
            }
            let delta_elapsed = delta_started.elapsed();
            let delta_us = delta_elapsed.as_secs_f64() * 1_000_000.0 / iterations as f64;

            let consumer_iterations = 8usize;
            let consumer_started = Instant::now();
            for _ in 0..consumer_iterations {
                let consumers = black_box(&sensitivity).consumers(target_local).unwrap();
                let rows = consumers.relation_rows().get(&relation).unwrap();
                assert_eq!(rows.len(), expected_consumers);
                black_box(consumers);
            }
            let consumer_elapsed = consumer_started.elapsed();
            let consumer_us =
                consumer_elapsed.as_secs_f64() * 1_000_000.0 / consumer_iterations as f64;

            eprintln!(
                "P455_LIVE_REF_SCALING case={label} rows={row_count} refs={expected_consumers} delta_us={delta_us:.3} consumers_us={consumer_us:.3}",
            );
        }
    }

    #[test]
    fn exact_normalization_storage_certificate_is_conservative() {
        let empty = DatabaseState::default();
        let unchanged = empty.clone().normalize_certified().unwrap();
        assert!(empty.shares_storage_with(&unchanged.state));
        let live = EntityId::new(63_601);
        let dead = EntityId::new(63_602);
        let entity_type = SemanticId::new(63_603);
        let relation = SemanticId::new(63_604);
        let mut candidate = DatabaseState::default();
        candidate.lifecycle.entities.extend([live, dead]);
        candidate.lifecycle.roots.insert(live);
        candidate
            .model
            .carriers
            .insert(entity_type, [live, dead].into_iter().collect());
        candidate.model.relations.insert(
            relation,
            vec![vec![Value::LiveEntityRef {
                entity_type,
                id: dead,
            }]],
        );
        let before = candidate.clone();
        let normalized = candidate.normalize_certified().unwrap();
        assert!(!before.shares_storage_with(&normalized.state));
        assert!(normalized.state.model.relations[&relation].is_empty());
        let mut changed = empty.clone();
        changed
            .model
            .fields
            .insert((entity_type, live), Value::I64(5));
        assert!(!empty.shares_storage_with(&changed));
    }

    #[test]
    fn indexed_lifecycle_restriction_preserves_previous_dangling_reference_semantics() {
        let live = EntityId::new(1);
        let dead = EntityId::new(2);
        let entity_type = SemanticId::new(10);
        let relation = SemanticId::new(12);
        let mut state = DatabaseState::default();
        state.lifecycle.entities.extend([live, dead]);
        state.lifecycle.roots.insert(live);
        state
            .model
            .carriers
            .insert(entity_type, [live, dead].into_iter().collect());
        state.model.relations.insert(
            relation,
            vec![
                vec![Value::I64(7)],
                vec![Value::LiveEntityRef {
                    entity_type,
                    id: dead,
                }],
            ],
        );

        let normalized = state.normalize().unwrap();
        assert_eq!(
            normalized.model.relations[&relation],
            vec![vec![Value::I64(7)]]
        );
    }
}

#[cfg(test)]
mod cont375_unique_decoder_tests {
    use super::*;

    #[test]
    fn consuming_unique_legacy_buffer_does_not_clone_row_values() {
        let payload = crate::PayloadText::from("one authoritative checkpoint row");
        let pointer = payload.as_ptr();
        let image = SharedRelationRows::from(vec![vec![Value::Text(payload)]]);
        let moved = image.into_unique_materialized_rows().unwrap();
        match &moved[0][0] {
            Value::Text(text) => assert_eq!(text.as_ptr(), pointer),
            _ => panic!("checkpoint text changed type"),
        }

        let shared = SharedRelationRows::from(vec![vec![Value::I64(375)]]);
        let retained = shared.clone();
        assert!(shared.into_unique_materialized_rows().is_err());
        assert_eq!(retained.materialize_owned(), vec![vec![Value::I64(375)]]);
    }
}
