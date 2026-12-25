use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use kernel_identity::{DenseEntityIds, DenseEntitySet};
use kernel_lifecycle::LifecycleGraph;
use kernel_persistent::PersistentOrdSet;
use kernel_schema::ContextError;
use kernel_types::{EntityId, SemanticId};

use crate::{CowMap, CowValue, LiveRefSensitivityIndex, ModelFields, RelationStore};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FiniteModel {
    pub carriers: CowMap<SemanticId, PersistentOrdSet<EntityId>>,
    pub fields: ModelFields,
    pub relations: RelationStore,
}

impl FiniteModel {
    fn all_entities(&self) -> BTreeSet<EntityId> {
        self.carriers
            .values()
            .flat_map(|carrier| carrier.iter().copied())
            .collect()
    }

    fn restrict_to_live_indexed(
        &mut self,
        live: &PersistentOrdSet<EntityId>,
        ids: &DenseEntityIds,
        refs: &LiveRefSensitivityIndex,
    ) -> Result<bool, ModelError> {
        let carrier_entries_before = self
            .carriers
            .values()
            .map(kernel_persistent::PersistentOrdSet::len)
            .sum::<usize>();
        let fields_before = self.fields.len();
        // Normalization is an identity transition on an already-live carrier/field
        // domain. Do not detach the complete snapshot just to validate this fact.
        if self
            .carriers
            .values()
            .any(|carrier| !carrier.is_subset(live))
        {
            for carrier in self.carriers.values_mut() {
                carrier.retain(|entity| live.contains(entity));
            }
        }
        let retired_owners = self
            .fields
            .field_owners()
            .copied()
            .filter(|owner| !live.contains(owner))
            .collect::<BTreeSet<_>>();
        if !retired_owners.is_empty() {
            self.fields.remove_owners(&retired_owners);
        }

        let mut live_dense = DenseEntitySet::with_capacity(ids.len());
        for entity in live {
            if let Some(local) = ids.local(*entity) {
                live_dense.insert(local);
            }
        }

        let mut relation_rows_to_remove = BTreeMap::<SemanticId, BTreeSet<usize>>::new();
        for (&target, fields) in &refs.field_by_target {
            if live_dense.contains(target) {
                continue;
            }
            if fields.iter().any(|(_, owner)| live.contains(owner)) {
                let external = ids
                    .external(target)
                    .expect("sensitivity target comes from dense identity map");
                return Err(ModelError::DanglingLiveReference(external));
            }
        }
        for (&target, fields) in &refs.field_unresolved {
            if fields.iter().any(|(_, owner)| live.contains(owner)) {
                return Err(ModelError::DanglingLiveReference(target));
            }
        }
        for (&relation, sensitivity) in &refs.relations {
            for (&target, rows) in &sensitivity.by_target {
                if !live_dense.contains(target) {
                    relation_rows_to_remove
                        .entry(relation)
                        .or_default()
                        .extend(sensitivity.row_positions(rows));
                }
            }
            for rows in sensitivity.unresolved.values() {
                relation_rows_to_remove
                    .entry(relation)
                    .or_default()
                    .extend(sensitivity.row_positions(rows));
            }
        }

        let removed_relation_rows = relation_rows_to_remove
            .values()
            .map(BTreeSet::len)
            .sum::<usize>();
        for (relation, rows_to_remove) in relation_rows_to_remove {
            let positions = rows_to_remove.into_iter().collect::<Vec<_>>();
            if !self
                .relations
                .remove_positions_persistent(relation, &positions)
            {
                return Err(ModelError::InvalidRelationNormalization);
            }
        }
        Ok(carrier_entries_before
            != self
                .carriers
                .values()
                .map(kernel_persistent::PersistentOrdSet::len)
                .sum::<usize>()
            || fields_before != self.fields.len()
            || removed_relation_rows != 0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelError {
    EntityMissingFromLifecycle(EntityId),
    DanglingLiveReference(EntityId),
    DenseIdentityCapacityExceeded,
    InvalidRelationNormalization,
    InvalidSemanticContext(ContextError),
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DatabaseState {
    pub model: FiniteModel,
    pub lifecycle: CowValue<LifecycleGraph>,
}

/// A borrowed semantic state projection that cannot expose relation rows.
///
/// The finite relation catalog is deliberately absent from this ABI: model
/// deltas and lifecycle witnesses can be certified independently of the sole
/// physical relation owner. Borrowing never materializes any row payload.
#[derive(Debug, Clone, Copy)]
pub struct ModelNonRelationView<'a> {
    pub carriers: &'a CowMap<SemanticId, PersistentOrdSet<EntityId>>,
    pub fields: &'a ModelFields,
    pub lifecycle: &'a CowValue<LifecycleGraph>,
}

/// Consumed, non-relation semantic state. There is no relation catalog to
/// inspect or retain; its construction drops the previous row root.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ModelNonRelationState {
    carriers: CowMap<SemanticId, PersistentOrdSet<EntityId>>,
    fields: ModelFields,
    lifecycle: CowValue<LifecycleGraph>,
}

impl ModelNonRelationState {
    #[must_use]
    pub fn view(&self) -> ModelNonRelationView<'_> {
        ModelNonRelationView {
            carriers: &self.carriers,
            fields: &self.fields,
            lifecycle: &self.lifecycle,
        }
    }

    pub fn non_relation_mut(&mut self) -> ModelNonRelationMut<'_> {
        ModelNonRelationMut {
            carriers: &mut self.carriers,
            fields: &mut self.fields,
            lifecycle: &mut self.lifecycle,
        }
    }
}

/// Mutably borrows only non-relation model authority for replay.
/// A durability patch with this capability cannot change relation rows.
#[derive(Debug)]
pub struct ModelNonRelationMut<'a> {
    pub carriers: &'a mut CowMap<SemanticId, PersistentOrdSet<EntityId>>,
    pub fields: &'a mut ModelFields,
    pub lifecycle: &'a mut CowValue<LifecycleGraph>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalizedDatabaseState {
    pub state: DatabaseState,
    pub dense_entities: Arc<DenseEntityIds>,
    pub live_ref_sensitivity: LiveRefSensitivityIndex,
    pub source_monotone_certified: bool,
}

impl DatabaseState {
    /// A consuming boundary: relation storage is dropped, not converted to an
    /// empty compatibility model or copied into another row representation.
    #[must_use]
    pub fn into_non_relation_state(self) -> ModelNonRelationState {
        let Self {
            model:
                FiniteModel {
                    carriers,
                    fields,
                    relations: _,
                },
            lifecycle,
        } = self;
        ModelNonRelationState {
            carriers,
            fields,
            lifecycle,
        }
    }

    #[must_use]
    pub fn non_relation_view(&self) -> ModelNonRelationView<'_> {
        ModelNonRelationView {
            carriers: &self.model.carriers,
            fields: &self.model.fields,
            lifecycle: &self.lifecycle,
        }
    }

    /// Borrowed projection for checkpoint retirement. Clones only semantic
    /// carriers, scalar fields and lifecycle roots; `FiniteModel.relations`
    /// is neither traversed nor cloned. This is not a retained row authority.
    #[must_use]
    pub fn clone_non_relation_state(&self) -> ModelNonRelationState {
        ModelNonRelationState {
            carriers: self.model.carriers.clone(),
            fields: self.model.fields.clone(),
            lifecycle: self.lifecycle.clone(),
        }
    }

    pub fn non_relation_mut(&mut self) -> ModelNonRelationMut<'_> {
        ModelNonRelationMut {
            carriers: &mut self.model.carriers,
            fields: &mut self.model.fields,
            lifecycle: &mut self.lifecycle,
        }
    }

    #[must_use]
    pub fn shares_storage_with(&self, other: &Self) -> bool {
        self.model
            .carriers
            .shares_storage_with(&other.model.carriers)
            && self.model.fields.shares_storage_with(&other.model.fields)
            && self
                .model
                .relations
                .shares_storage_with(&other.model.relations)
            && self.lifecycle.shares_storage_with(&other.lifecycle)
    }

    pub fn detach_relation_materialized_projections(&mut self) {
        self.model.relations.detach_materialized_projections();
    }

    pub fn normalize(self) -> Result<Self, ModelError> {
        Ok(self.normalize_certified()?.state)
    }

    pub fn normalize_certified(self) -> Result<NormalizedDatabaseState, ModelError> {
        self.normalize_certified_from_source(None)
    }

    /// Source witness is supplied only by a previously kernel-validated Revision.
    pub fn normalize_certified_from_source(
        self,
        source: Option<(&DatabaseState, &DenseEntityIds, &LiveRefSensitivityIndex)>,
    ) -> Result<NormalizedDatabaseState, ModelError> {
        if let Some((source_state, source_ids, source_refs)) = source
            && self.lifecycle.shares_storage_with(&source_state.lifecycle)
            && self
                .model
                .carriers
                .shares_storage_with(&source_state.model.carriers)
        {
            let mut owners_valid = true;
            let mut replaces_existing_field = false;
            self.model.fields.visit_exact_changes(
                &source_state.model.fields,
                |&(_, owner), next, previous| {
                    if next.is_some() && !self.lifecycle.entities.contains(&owner) {
                        owners_valid = false;
                    }
                    if previous.is_some() {
                        replaces_existing_field = true;
                    }
                },
            );
            if owners_valid && replaces_existing_field {
                let refs = LiveRefSensitivityIndex::compile_with_source_frame(
                    &self.model,
                    source_ids,
                    &source_state.model,
                    source_ids,
                    source_refs,
                );
                if !refs.has_unresolved_targets() {
                    return Ok(NormalizedDatabaseState {
                        state: self,
                        dense_entities: Arc::new(source_ids.clone()),
                        live_ref_sensitivity: refs,
                        source_monotone_certified: false,
                    });
                }
            }
        }
        if let Some((source_state, source_ids, source_refs)) = source
            && let Some(next_ids) = source_ids
                .extend_monotone(&source_state.lifecycle.entities, &self.lifecycle.entities)
            && self.source_fields_are_append_only(source_state, source_ids)
            && self
                .lifecycle
                .keeps_alive
                .shares_root_with(&source_state.lifecycle.keeps_alive)
        {
            let mut certified = self.certify_source_monotone_membership(source_state);
            let mut refs = source_refs.clone();
            for (&relation, current) in &self.model.relations {
                let previous = source_state.model.relations.get_shared(&relation);
                if let Some(previous) = previous
                    && current.shares_storage_with(previous)
                {
                    continue;
                }
                let appended = match previous {
                    Some(previous) => current.certified_appended_suffix_from(previous),
                    None if current.is_empty() => Some(Vec::new()),
                    _ => None,
                };
                let Some(appended) = appended else {
                    certified = false;
                    break;
                };
                for row in &appended {
                    let mut targets = Vec::new();
                    for value in row {
                        value.collect_live_refs(&mut targets);
                    }
                    if targets
                        .iter()
                        .any(|entity| !self.lifecycle.entities.contains(entity))
                    {
                        certified = false;
                        break;
                    }
                }
                if !certified {
                    break;
                }
                if let Some(next) = refs.with_relation_delta(relation, &[], &appended, &next_ids) {
                    refs = next;
                } else {
                    certified = false;
                    break;
                }
            }
            if source_state
                .model
                .relations
                .iter()
                .any(|(relation, _)| self.model.relations.get_shared(relation).is_none())
            {
                certified = false;
            }
            if certified {
                return Ok(NormalizedDatabaseState {
                    state: self,
                    dense_entities: Arc::new(next_ids),
                    live_ref_sensitivity: refs,
                    source_monotone_certified: true,
                });
            }
        }
        self.normalize_non_monotone_from_source(source)
    }

    fn source_fields_are_append_only(
        &self,
        source_state: &DatabaseState,
        source_ids: &DenseEntityIds,
    ) -> bool {
        let mut fields_append_only = true;
        self.model.fields.visit_exact_changes(
            &source_state.model.fields,
            |&(_, owner), next, previous| {
                if previous.is_some()
                    || next.is_none()
                    || source_ids.local(owner).is_some()
                    || !self.lifecycle.entities.contains(&owner)
                {
                    fields_append_only = false;
                }
                if let Some(value) = next {
                    let mut targets = Vec::new();
                    value.collect_live_refs(&mut targets);
                    if !targets.is_empty() {
                        fields_append_only = false;
                    }
                }
            },
        );
        fields_append_only
    }

    fn certify_source_monotone_membership(&self, source_state: &DatabaseState) -> bool {
        let mut certified = true;
        let mut added_roots = std::collections::BTreeSet::new();
        self.lifecycle.roots.visit_exact_changes(
            &source_state.lifecycle.roots,
            |entity, next, previous| {
                if previous && !next {
                    certified = false;
                } else if next && !previous {
                    added_roots.insert(*entity);
                }
            },
        );
        self.lifecycle.entities.visit_exact_changes(
            &source_state.lifecycle.entities,
            |entity, next, previous| {
                if previous && !next || next && !previous && !added_roots.contains(entity) {
                    certified = false;
                }
            },
        );
        for (&kind, previous) in &source_state.model.carriers {
            if let Some(current) = self.model.carriers.get(&kind) {
                current.visit_exact_changes(previous, |entity, next, old| {
                    if old && !next || next && !old && !self.lifecycle.entities.contains(entity) {
                        certified = false;
                    }
                });
            } else {
                certified = false;
            }
        }
        for (&kind, current) in &self.model.carriers {
            if !source_state.model.carriers.contains_key(&kind)
                && current.iter().any(|entity| !added_roots.contains(entity))
            {
                certified = false;
            }
        }
        certified
    }

    fn normalize_non_monotone_from_source(
        mut self,
        source: Option<(&DatabaseState, &DenseEntityIds, &LiveRefSensitivityIndex)>,
    ) -> Result<NormalizedDatabaseState, ModelError> {
        for entity in self.model.all_entities() {
            if !self.lifecycle.entities.contains(&entity) {
                return Err(ModelError::EntityMissingFromLifecycle(entity));
            }
        }

        let source_entities = self.lifecycle.entities.clone();
        let ids = DenseEntityIds::compile_ordered(source_entities.iter())
            .map_err(|_| ModelError::DenseIdentityCapacityExceeded)?;
        let refs = match source {
            Some((source_state, source_ids, source_refs)) => {
                LiveRefSensitivityIndex::compile_with_source_frame(
                    &self.model,
                    &ids,
                    &source_state.model,
                    source_ids,
                    source_refs,
                )
            }
            None => LiveRefSensitivityIndex::compile(&self.model, &ids),
        };
        let normalized_lifecycle = self.lifecycle.normalize();
        if *self.lifecycle != normalized_lifecycle {
            self.lifecycle = normalized_lifecycle.into();
        }
        let model_changed =
            self.model
                .restrict_to_live_indexed(&self.lifecycle.entities, &ids, &refs)?;
        if self.lifecycle.entities == source_entities && !model_changed {
            return Ok(NormalizedDatabaseState {
                state: self,
                dense_entities: Arc::new(ids),
                live_ref_sensitivity: refs,
                source_monotone_certified: false,
            });
        }
        let final_ids = Arc::new(
            DenseEntityIds::compile_ordered(self.lifecycle.entities.iter())
                .map_err(|_| ModelError::DenseIdentityCapacityExceeded)?,
        );
        let final_refs = match source {
            Some((source_state, source_ids, source_refs)) => {
                LiveRefSensitivityIndex::compile_with_source_frame(
                    &self.model,
                    &final_ids,
                    &source_state.model,
                    source_ids,
                    source_refs,
                )
            }
            None => LiveRefSensitivityIndex::compile(&self.model, &final_ids),
        };
        Ok(NormalizedDatabaseState {
            state: self,
            dense_entities: final_ids,
            live_ref_sensitivity: final_refs,
            source_monotone_certified: false,
        })
    }
}

#[cfg(test)]
mod cont112_monotone_normalization_tests {
    use super::*;

    #[test]
    fn append_monotone_matches_full_normalization_and_rejects_unsupported_cases() {
        let kind = SemanticId::new(11);
        let relation = SemanticId::new(12);
        let mut original = DatabaseState::default();
        let mut members = PersistentOrdSet::default();
        for id in 1..=1000_u128 {
            let entity = EntityId::new(id);
            original.lifecycle.entities.insert(entity);
            original.lifecycle.roots.insert(entity);
            members.insert(entity);
        }
        original.model.carriers.insert(kind, members);
        original
            .model
            .relations
            .insert(relation, vec![vec![crate::Value::I64(1)]]);
        let normalized = original.normalize_certified().unwrap();
        let mut target = normalized.state.clone();
        let new_entity = EntityId::new(1001);
        target.lifecycle.entities.insert(new_entity);
        target.lifecycle.roots.insert(new_entity);
        target
            .model
            .carriers
            .get_mut(&kind)
            .unwrap()
            .insert(new_entity);
        target
            .model
            .relations
            .append_persistent(relation, vec![vec![crate::Value::I64(2)]]);
        let oracle = target.clone().normalize_certified().unwrap();
        let fast = target
            .clone()
            .normalize_certified_from_source(Some((
                &normalized.state,
                normalized.dense_entities.as_ref(),
                &normalized.live_ref_sensitivity,
            )))
            .unwrap();
        assert!(fast.source_monotone_certified);
        assert_eq!(fast.state, oracle.state);
        assert_eq!(fast.dense_entities, oracle.dense_entities);
        assert_eq!(
            fast.live_ref_sensitivity.consumers(
                kernel_identity::DenseEntityIds::compile_ordered([&EntityId::new(1)].into_iter())
                    .unwrap()
                    .local(EntityId::new(1))
                    .unwrap()
            ),
            oracle.live_ref_sensitivity.consumers(
                kernel_identity::DenseEntityIds::compile_ordered([&EntityId::new(1)].into_iter())
                    .unwrap()
                    .local(EntityId::new(1))
                    .unwrap()
            )
        );

        let mut deleted = target.clone();
        deleted.lifecycle.entities.remove(&EntityId::new(10));
        deleted.lifecycle.roots.remove(&EntityId::new(10));
        deleted
            .model
            .carriers
            .get_mut(&kind)
            .unwrap()
            .remove(&EntityId::new(10));
        let fallback = deleted
            .normalize_certified_from_source(Some((
                &normalized.state,
                normalized.dense_entities.as_ref(),
                &normalized.live_ref_sensitivity,
            )))
            .unwrap();
        assert!(!fallback.source_monotone_certified);

        let mut invalid = target;
        invalid.model.relations.append_persistent(
            relation,
            vec![vec![crate::Value::LiveEntityRef {
                entity_type: kind,
                id: EntityId::new(99999),
            }]],
        );
        let fallback = invalid.normalize_certified_from_source(Some((
            &normalized.state,
            normalized.dense_entities.as_ref(),
            &normalized.live_ref_sensitivity,
        )));
        assert!(fallback.is_ok_and(|result| !result.source_monotone_certified));
    }
}
