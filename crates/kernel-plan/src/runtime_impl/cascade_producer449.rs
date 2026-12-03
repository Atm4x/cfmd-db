use kernel_types::EntityId;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct SourceCascadeClosure449 {
    pub(crate) appended_removals: BTreeMap<SemanticId, Vec<Vec<Value>>>,
    pub(crate) deleted_objects: BTreeSet<(SemanticId, EntityId)>,
}

struct CascadeFrontier449<'a> {
    schema: &'a kernel_schema::Schema,
    source: &'a crate::DirectRelationSetRoot,
    edge_changes: BTreeMap<(SemanticId, EntityId), (usize, usize, bool)>,
    object_changes: BTreeMap<(SemanticId, EntityId), (usize, usize)>,
    removal_counts: BTreeMap<SemanticId, HashMap<Vec<Value>, usize>>,
    pending: BTreeSet<(SemanticId, EntityId)>,
    closure: SourceCascadeClosure449,
}

impl CascadeFrontier449<'_> {
    fn changed_row(
        &mut self,
        relation: SemanticId,
        row: &[Value],
        removal: bool,
    ) -> Result<(), PhysicalExecutionError> {
        let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
        if let Some(owned) = self.schema.owned_relationship(relation) {
            let (column, entity_type) = self.schema
                .owned_target_column_binding(owned).ok_or_else(invalid)?;
            let entity = match row.get(column) {
                Some(Value::HistoricalEntityId { entity_type: ty, id }) if *ty == entity_type => *id,
                _ => return Err(invalid()),
            };
            let key = (owned.target_relation, entity);
            let entry = self.edge_changes.entry(key).or_default();
            if removal {
                entry.0 = entry.0.checked_add(1).ok_or_else(invalid)?;
                entry.2 |= owned.orphan_policy == kernel_schema::OrphanPolicyDef::DeleteIfUnowned;
            } else {
                entry.1 = entry.1.checked_add(1).ok_or_else(invalid)?;
            }
            self.pending.insert(key);
        }
        if let Some(object) = self.schema.object(relation) {
            let column = self.schema.relation_column_ordinal(relation, object.identity_column)
                .ok_or_else(invalid)?;
            let entity = match row.get(column) {
                Some(Value::HistoricalEntityId { entity_type, id })
                    if *entity_type == object.entity_type => *id,
                _ => return Err(invalid()),
            };
            let key = (relation, entity);
            let entry = self.object_changes.entry(key).or_default();
            if removal {
                entry.0 = entry.0.checked_add(1).ok_or_else(invalid)?;
            } else {
                entry.1 = entry.1.checked_add(1).ok_or_else(invalid)?;
            }
            self.pending.insert(key);
        }
        Ok(())
    }

    fn add_removed_occurrences(
        &mut self,
        relation: SemanticId,
        required_rows: Vec<(Vec<Value>, usize)>,
    ) -> Result<(), PhysicalExecutionError> {
        let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
        for (row, required) in required_rows {
            let existing = self.removal_counts.entry(relation).or_default()
                .get(&row).copied().unwrap_or(0);
            for _ in existing..required {
                self.changed_row(relation, &row, true)?;
                let count = self.removal_counts.entry(relation).or_default()
                    .entry(row.clone()).or_default();
                *count = count.checked_add(1).ok_or_else(invalid)?;
                self.closure.appended_removals.entry(relation).or_default().push(row.clone());
            }
        }
        Ok(())
    }

    fn old_object_and_incoming(
        &self,
        relation: SemanticId,
        entity: EntityId,
    ) -> Result<(usize, usize), PhysicalExecutionError> {
        let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
        let object = self.schema.object(relation).ok_or_else(invalid)?;
        let column = self.schema.relation_column_ordinal(relation, object.identity_column)
            .ok_or_else(invalid)?;
        let old_object = self.source.pin_relation_epoch307(relation)?
            .admitted_b1_source330()?
            .typed_entity_occurrence_count(column, object.entity_type, entity);
        let mut old_incoming = 0usize;
        for owned in self.schema.owned_relationships()
            .filter(|owned| owned.target_relation == relation)
        {
            let (column, kind) = self.schema.owned_target_column_binding(owned)
                .ok_or_else(invalid)?;
            let count = self.source.pin_relation_epoch307(owned.relation)?
                .admitted_b1_source330()?
                .typed_entity_occurrence_count(column, kind, entity);
            old_incoming = old_incoming.checked_add(count).ok_or_else(invalid)?;
        }
        Ok((old_object, old_incoming))
    }

    fn required_identity_rows(
        &self,
        relation: SemanticId,
        entity_type: SemanticId,
        entity: EntityId,
    ) -> Result<Vec<(Vec<Value>, usize)>, PhysicalExecutionError> {
        let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
        let definition = self.schema.relation(relation).ok_or_else(invalid)?;
        let leaf = self.source.relation(relation).ok_or_else(invalid)?;
        let b1 = self.source.pin_relation_epoch307(relation)?.admitted_b1_source330()?;
        let reader = self.source.read_relation_epoch320(relation, leaf.layout())?;
        let mut positions = BTreeSet::new();
        for column in 0..definition.columns.len() {
            positions.extend(b1.typed_entity_positions(column, entity_type, entity));
        }
        let mut required = Vec::<(Vec<Value>, usize)>::new();
        let mut offsets = HashMap::<Vec<Value>, usize>::new();
        for position in positions {
            let handle = b1.occurrence_handle_at_position(position).ok_or_else(invalid)?;
            let row = reader.source_row_for_handle356(handle).ok_or_else(invalid)?;
            if !row.iter().any(|value| value_references_typed_entity444(value, entity_type, entity)) {
                return Err(invalid());
            }
            if let Some(&index) = offsets.get(&row) {
                let count = &mut required[index].1;
                *count = count.checked_add(1).ok_or_else(invalid)?;
            } else {
                offsets.insert(row.clone(), required.len());
                required.push((row, 1));
            }
        }
        Ok(required)
    }

    fn finish(mut self) -> Result<SourceCascadeClosure449, PhysicalExecutionError> {
        let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
        let mut source_measures = BTreeMap::<(SemanticId, EntityId), (usize, usize)>::new();
        while let Some(key @ (relation, entity)) = self.pending.pop_first() {
            let (old_object, old_incoming) = if let Some(measures) = source_measures.get(&key) {
                *measures
            } else {
                let measures = self.old_object_and_incoming(relation, entity)?;
                source_measures.insert(key, measures);
                measures
            };
            let (object_removed, object_inserted) = self.object_changes.get(&key).copied().unwrap_or_default();
            let (edge_removed, edge_inserted, cascade_policy) = self.edge_changes.get(&key).copied().unwrap_or_default();
            let final_object = old_object.checked_sub(object_removed).ok_or_else(invalid)?
                .checked_add(object_inserted).ok_or_else(invalid)?;
            let final_incoming = old_incoming.checked_sub(edge_removed).ok_or_else(invalid)?
                .checked_add(edge_inserted).ok_or_else(invalid)?;
            if old_object > 1 || final_object > 1 {
                return Err(invalid());
            }
            if cascade_policy && old_object == 1 && final_incoming == 0 && final_object == 1 {
                let object = self.schema.object(relation).ok_or_else(invalid)?;
                let identity_column = self.schema.relation_column_ordinal(relation, object.identity_column)
                    .ok_or_else(invalid)?;
                let b1 = self.source.pin_relation_epoch307(relation)?.admitted_b1_source330()?;
                let position = b1.unique_typed_entity_position(identity_column, object.entity_type, entity)
                    .ok_or_else(invalid)?;
                let handle = b1.occurrence_handle_at_position(position).ok_or_else(invalid)?;
                let leaf = self.source.relation(relation).ok_or_else(invalid)?;
                let row = self.source.read_relation_epoch320(relation, leaf.layout())?
                    .source_row_for_handle356(handle).ok_or_else(invalid)?;
                self.add_removed_occurrences(relation, vec![(row, 1)])?;
                continue;
            }
            if old_object == 1 && final_object == 0 && self.closure.deleted_objects.insert(key) {
                let entity_type = self.schema.object(relation).ok_or_else(invalid)?.entity_type;
                let relations = self.schema.relations().map(|definition| definition.id).collect::<Vec<_>>();
                for incident_relation in relations {
                    let required = self.required_identity_rows(incident_relation, entity_type, entity)?;
                    self.add_removed_occurrences(incident_relation, required)?;
                }
            }
        }
        let keys = self.edge_changes.keys().chain(self.object_changes.keys())
            .copied().collect::<BTreeSet<_>>();
        for (relation, entity) in keys {
            let (old_object, old_incoming) = if let Some(measures) = source_measures.get(&(relation, entity)) {
                *measures
            } else {
                self.old_object_and_incoming(relation, entity)?
            };
            let (removed_object, inserted_object) = self.object_changes
                .get(&(relation, entity)).copied().unwrap_or_default();
            let (removed_edges, inserted_edges, _) = self.edge_changes
                .get(&(relation, entity)).copied().unwrap_or_default();
            let final_object = old_object.checked_sub(removed_object).ok_or_else(invalid)?
                .checked_add(inserted_object).ok_or_else(invalid)?;
            let final_incoming = old_incoming.checked_sub(removed_edges).ok_or_else(invalid)?
                .checked_add(inserted_edges).ok_or_else(invalid)?;
            if final_object > 1 || final_incoming > 1
                || (final_incoming > 0 && final_object == 0) {
                return Err(invalid());
            }
        }
        Ok(self.closure)
    }
}

pub(crate) fn source_cascade_closure449(
    schema: &kernel_schema::Schema,
    source: &crate::DirectRelationSetRoot,
    deltas: &[(SemanticId, &RelationDelta)],
) -> Result<SourceCascadeClosure449, PhysicalExecutionError> {
    let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
    let mut frontier = CascadeFrontier449 {
        schema, source, edge_changes: BTreeMap::new(), object_changes: BTreeMap::new(),
        removal_counts: BTreeMap::new(), pending: BTreeSet::new(),
        closure: SourceCascadeClosure449::default(),
    };
    let mut seen = BTreeSet::new();
    for &(relation, delta) in deltas {
        if !seen.insert(relation) || schema.relation(relation).is_none() {
            return Err(invalid());
        }
        for row in &delta.removed {
            frontier.changed_row(relation, row, true)?;
            let count = frontier.removal_counts.entry(relation).or_default()
                .entry(row.clone()).or_default();
            *count = count.checked_add(1).ok_or_else(invalid)?;
        }
        for row in &delta.inserted {
            frontier.changed_row(relation, row, false)?;
        }
    }
    frontier.finish()
}

#[derive(Debug, Clone)]
pub(crate) struct SourceIssuedCascadePlan449 {
    pub(crate) mutations: Vec<(SemanticId, RelationDelta)>,
    pub(crate) deleted_objects: BTreeSet<(SemanticId, EntityId)>,
    pub(crate) ownership: SourceOwnershipReceipt439,
}

pub(crate) fn source_issued_cascade_plan449(
    context: &kernel_schema::SemanticContext,
    source: &crate::DirectRelationSetRoot,
    deltas: &[(SemanticId, &RelationDelta)],
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<SourceIssuedCascadePlan449, PhysicalExecutionError> {
    let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
    let closure = source_cascade_closure449(&context.schema, source, deltas)?;
    let mut mutations = BTreeMap::<SemanticId, RelationDelta>::new();
    for &(relation, delta) in deltas {
        if mutations.insert(relation, delta.clone()).is_some() {
            return Err(invalid());
        }
    }
    for (relation, mut appended) in closure.appended_removals {
        if let Some(delta) = mutations.get_mut(&relation) {
            delta.removed.append(&mut appended);
        } else {
            let result_type = RelExpr::Scan(relation)
                .typecheck(context, registry).map_err(|_| invalid())?;
            mutations.insert(relation, RelationDelta {
                removed: appended, inserted: Vec::new(), result_type,
            });
        }
    }
    let normalized = mutations.into_iter().collect::<Vec<_>>();
    let borrowed = normalized.iter().map(|(relation, delta)| (*relation, delta))
        .collect::<Vec<_>>();
    let ownership = source_ownership_receipt439(&context.schema, source, &borrowed)?;
    Ok(SourceIssuedCascadePlan449 {
        mutations: normalized,
        deleted_objects: closure.deleted_objects,
        ownership,
    })
}
