// Source-issued ownership measure certificate. The B1 source is the sole
// retained occurrence authority; relation deltas are borrowed, never copied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SourceOwnershipReceipt439 {
    pub(crate) affected_targets: u32,
    pub(crate) orphan_deletions: u32,
    pub(crate) digest: [u8; 32],
}

fn value_references_typed_entity444(
    value: &Value,
    entity_type: SemanticId,
    entity: kernel_types::EntityId,
) -> bool {
    let mut found = false;
    value.visit_typed_entity_references(&mut |ty, id| {
        found |= ty == entity_type && id == entity;
    });
    found
}

pub(crate) fn source_ownership_receipt439(
    schema: &kernel_schema::Schema,
    source: &crate::DirectRelationSetRoot,
    deltas: &[(SemanticId, &RelationDelta)],
) -> Result<SourceOwnershipReceipt439, PhysicalExecutionError> {
    use kernel_schema::OrphanPolicyDef;
    use kernel_types::EntityId;
    use sha2::{Digest as _, Sha256};
    use std::collections::HashMap;

    let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
    let mut by_relation = BTreeMap::<SemanticId, &RelationDelta>::new();
    for &(relation, delta) in deltas {
        if by_relation.insert(relation, delta).is_some() {
            return Err(invalid());
        }
    }

    let mut touched = BTreeSet::<(SemanticId, EntityId)>::new();
    let mut owned_changes = BTreeMap::<(SemanticId, EntityId), (usize, usize, bool)>::new();
    let target_id = |row: &[Value], column: usize, ty: SemanticId| -> Result<EntityId, PhysicalExecutionError> {
        match row.get(column) {
            Some(Value::HistoricalEntityId { entity_type, id }) if *entity_type == ty => Ok(*id),
            _ => Err(invalid()),
        }
    };

    for owned in schema.owned_relationships() {
        let Some(delta) = by_relation.get(&owned.relation) else {
            continue;
        };
        let (column, entity_type) = schema.owned_target_column_binding(owned).ok_or_else(invalid)?;
        for (rows, is_removal) in [(&delta.removed, true), (&delta.inserted, false)] {
            for row in rows {
                let entity = target_id(row, column, entity_type)?;
                let key = (owned.target_relation, entity);
                touched.insert(key);
                let entry = owned_changes.entry(key).or_insert((0, 0, false));
                if is_removal {
                    entry.0 = entry.0.checked_add(1).ok_or_else(invalid)?;
                    entry.2 |= owned.orphan_policy == OrphanPolicyDef::DeleteIfUnowned;
                } else {
                    entry.1 = entry.1.checked_add(1).ok_or_else(invalid)?;
                }
            }
        }
    }

    let owned_targets = schema
        .owned_relationships()
        .map(|owned| owned.target_relation)
        .collect::<BTreeSet<_>>();
    let mut object_changes = BTreeMap::<(SemanticId, EntityId), (usize, usize)>::new();
    for object in schema.objects() {
        if !owned_targets.contains(&object.relation) {
            continue;
        }
        let Some(delta) = by_relation.get(&object.relation) else {
            continue;
        };
        let column = schema
            .relation_column_ordinal(object.relation, object.identity_column)
            .ok_or_else(invalid)?;
        for (rows, is_removal) in [(&delta.removed, true), (&delta.inserted, false)] {
            for row in rows {
                let entity = match row.get(column) {
                    Some(Value::HistoricalEntityId { entity_type, id })
                        if *entity_type == object.entity_type =>
                    {
                        *id
                    }
                    _ => return Err(invalid()),
                };
                let key = (object.relation, entity);
                if is_removal {
                    touched.insert(key);
                }
                let entry = object_changes.entry(key).or_insert((0, 0));
                let count = if is_removal {
                    &mut entry.0
                } else {
                    &mut entry.1
                };
                *count = count.checked_add(1).ok_or_else(invalid)?;
            }
        }
    }

    let mut hash = Sha256::new();
    hash.update(b"CFMD/CONT439/OWNERSHIP/B1-P08-FIXED-POINT/V1");
    hash.update(source.revision().raw().to_le_bytes());
    hash.update(
        u64::try_from(touched.len())
            .map_err(|_| invalid())?
            .to_le_bytes(),
    );
    let mut orphan_deletions = 0u32;
    let mut deleted_objects = Vec::new();
    for &(target_relation, entity) in &touched {
        let object = schema.object(target_relation).ok_or_else(invalid)?;
        let identity_column = schema
            .relation_column_ordinal(target_relation, object.identity_column)
            .ok_or_else(invalid)?;
        let b1 = source
            .pin_relation_epoch307(target_relation)?
            .admitted_b1_source330()?;
        let old_object =
            b1.typed_entity_occurrence_count(identity_column, object.entity_type, entity);
        let (object_removed, object_inserted) = object_changes
            .get(&(target_relation, entity))
            .copied()
            .unwrap_or_default();
        let final_object = old_object
            .checked_sub(object_removed)
            .ok_or_else(invalid)?
            .checked_add(object_inserted)
            .ok_or_else(invalid)?;
        if old_object > 1 || final_object > 1 {
            return Err(invalid());
        }
        if old_object == 1 && final_object == 0 {
            deleted_objects.push((entity, object.entity_type));
        }

        let mut old_incoming = 0usize;
        for owned in schema
            .owned_relationships()
            .filter(|owned| owned.target_relation == target_relation)
        {
            let (column, entity_type) = schema.owned_target_column_binding(owned).ok_or_else(invalid)?;
            let source_count = source
                .pin_relation_epoch307(owned.relation)?
                .admitted_b1_source330()?
                .typed_entity_occurrence_count(column, entity_type, entity);
            old_incoming = old_incoming.checked_add(source_count).ok_or_else(invalid)?;
        }
        let (edge_removed, edge_inserted, orphan_policy) = owned_changes
            .get(&(target_relation, entity))
            .copied()
            .unwrap_or_default();
        let final_incoming = old_incoming
            .checked_sub(edge_removed)
            .ok_or_else(invalid)?
            .checked_add(edge_inserted)
            .ok_or_else(invalid)?;
        if final_incoming > 1 || (final_incoming > 0 && final_object == 0) {
            return Err(invalid());
        }
        if orphan_policy && final_incoming == 0 && old_object == 1 {
            if final_object != 0 {
                return Err(invalid());
            }
            orphan_deletions = orphan_deletions.checked_add(1).ok_or_else(invalid)?;
        }
        hash.update(target_relation.raw().to_le_bytes());
        hash.update(entity.raw().to_le_bytes());
        for measure in [old_object, final_object, old_incoming, final_incoming] {
            hash.update(u64::try_from(measure).map_err(|_| invalid())?.to_le_bytes());
        }
        hash.update([u8::from(orphan_policy)]);
    }

    if !deleted_objects.is_empty() {
        let deleted_identities = deleted_objects
            .iter()
            .copied()
            .map(|(entity, ty)| (ty, entity))
            .collect::<BTreeSet<_>>();
        for delta in by_relation.values() {
            for row in &delta.inserted {
                for value in row {
                    if value_references_any_deleted(value, &deleted_identities) {
                        return Err(invalid());
                    }
                }
            }
        }
    }

    // A borrowed transaction-local removal budget is shared across deleted
    // identities. Epoch stamps reset consumption without rebuilding row maps.
    let mut removal_budgets =
        BTreeMap::<SemanticId, HashMap<&[Value], (usize, usize, usize)>>::new();
    for (&relation, delta) in &by_relation {
        let mut budget = HashMap::new();
        for row in &delta.removed {
            let entry = budget
                .entry(row.as_slice())
                .or_insert((0usize, 0usize, 0usize));
            entry.0 = entry.0.checked_add(1).ok_or_else(invalid)?;
        }
        removal_budgets.insert(relation, budget);
    }

    for (ordinal, (entity, entity_type)) in deleted_objects.into_iter().enumerate() {
        let epoch = ordinal.checked_add(1).ok_or_else(invalid)?;
        for relation in schema.relations() {
            let Some(leaf) = source.relation(relation.id) else {
                return Err(invalid());
            };
            let pinned = source.pin_relation_epoch307(relation.id)?;
            let b1 = pinned.admitted_b1_source330()?;
            let mut incident = BTreeSet::new();
            for column in 0..relation.columns.len() {
                incident.extend(b1.typed_entity_positions(column, entity_type, entity));
            }
            if incident.is_empty() {
                continue;
            }
            let reader = source.read_relation_epoch320(relation.id, leaf.layout())?;
            let budget = removal_budgets.get_mut(&relation.id).ok_or_else(invalid)?;
            for position in incident {
                let handle = b1
                    .occurrence_handle_at_position(position)
                    .ok_or_else(invalid)?;
                let row = reader
                    .source_row_for_handle356(handle)
                    .ok_or_else(invalid)?;
                if !row
                    .iter()
                    .any(|value| value_references_typed_entity444(value, entity_type, entity))
                {
                    return Err(invalid());
                }
                let entry = budget.get_mut(row.as_slice()).ok_or_else(invalid)?;
                if entry.2 != epoch {
                    entry.1 = 0;
                    entry.2 = epoch;
                }
                if entry.1 >= entry.0 {
                    return Err(invalid());
                }
                entry.1 += 1;
                hash.update(relation.id.raw().to_le_bytes());
                hash.update(
                    u64::try_from(handle.slot)
                        .map_err(|_| invalid())?
                        .to_le_bytes(),
                );
                hash.update(handle.generation.to_le_bytes());
            }
        }
    }
    Ok(SourceOwnershipReceipt439 {
        affected_targets: u32::try_from(touched.len()).map_err(|_| invalid())?,
        orphan_deletions,
        digest: hash.finalize().into(),
    })
}

fn value_references_any_deleted(
    value: &Value,
    deleted: &BTreeSet<(SemanticId, kernel_types::EntityId)>,
) -> bool {
    let mut found = false;
    value.visit_typed_entity_references(&mut |ty, id| {
        found |= deleted.contains(&(ty, id));
    });
    found
}
