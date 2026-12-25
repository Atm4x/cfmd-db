use super::transaction::{
    DurableCarrierPatch, DurableKeepsAlivePatch, DurableModelDelta, DurableRevisionChange,
    DurableTransactionIntent,
};
use kernel_model::CarrierOwner;
use kernel_semantics::CarrierMutation;
use kernel_types::{RevisionId, SemanticId, SemanticRevision};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableCascadeRelationOrigin {
    pub relation: SemanticId,
    pub removed_prefix: u32,
    pub inserted_prefix: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableCascadeSetOrigin {
    pub index: u32,
    pub original_target_present: bool,
    pub inserted: Vec<u32>,
    pub removed: Vec<u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DurableCascadeModelOrigin {
    pub carriers: Vec<DurableCascadeSetOrigin>,
    pub fields: Vec<u32>,
    pub lifecycle_entities_inserted: Vec<u32>,
    pub lifecycle_entities_removed: Vec<u32>,
    pub lifecycle_roots_inserted: Vec<u32>,
    pub lifecycle_roots_removed: Vec<u32>,
    pub lifecycle_keeps_alive: Vec<DurableCascadeSetOrigin>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableCascadeOrigin {
    pub source_revision: RevisionId,
    pub semantic_revision: SemanticRevision,
    pub relations: Vec<DurableCascadeRelationOrigin>,
    pub model: DurableCascadeModelOrigin,
}

fn project_indices<T: Clone>(normalized: &[T], selection: &[u32]) -> Option<Vec<T>> {
    let mut previous = None;
    let mut result = Vec::with_capacity(selection.len());
    for &index in selection {
        if previous.is_some_and(|prev| index <= prev) {
            return None;
        }
        result.push(normalized.get(usize::try_from(index).ok()?)?.clone());
        previous = Some(index);
    }
    Some(result)
}

impl DurableCascadeOrigin {
    pub fn project_original_model(
        &self,
        normalized: &DurableModelDelta,
    ) -> Option<DurableModelDelta> {
        let mut carriers = Vec::with_capacity(self.model.carriers.len());
        let mut previous = None;
        for origin in &self.model.carriers {
            if previous.is_some_and(|index| origin.index <= index) {
                return None;
            }
            let patch = normalized
                .carriers
                .get(usize::try_from(origin.index).ok()?)?;
            carriers.push(DurableCarrierPatch {
                carrier: patch.carrier,
                target_present: origin.original_target_present,
                inserted: (project_indices(&patch.inserted, &origin.inserted)?).into(),
                removed: (project_indices(&patch.removed, &origin.removed)?).into(),
            });
            previous = Some(origin.index);
        }
        let mut keeps_alive = Vec::with_capacity(self.model.lifecycle_keeps_alive.len());
        previous = None;
        for origin in &self.model.lifecycle_keeps_alive {
            if previous.is_some_and(|index| origin.index <= index) {
                return None;
            }
            let patch = normalized
                .lifecycle_keeps_alive
                .get(usize::try_from(origin.index).ok()?)?;
            keeps_alive.push(DurableKeepsAlivePatch {
                parent: patch.parent,
                target_present: origin.original_target_present,
                inserted: project_indices(&patch.inserted, &origin.inserted)?,
                removed: project_indices(&patch.removed, &origin.removed)?,
            });
            previous = Some(origin.index);
        }
        Some(DurableModelDelta::from_parts(
            crate::DurableModelDeltaFields {
                carriers,
                fields: project_indices(&normalized.fields, &self.model.fields)?,
                lifecycle_entities_inserted: (project_indices(
                    &normalized.lifecycle_entities_inserted,
                    &self.model.lifecycle_entities_inserted,
                )?)
                .into(),
                lifecycle_entities_removed: (project_indices(
                    &normalized.lifecycle_entities_removed,
                    &self.model.lifecycle_entities_removed,
                )?)
                .into(),
                lifecycle_roots_inserted: (project_indices(
                    &normalized.lifecycle_roots_inserted,
                    &self.model.lifecycle_roots_inserted,
                )?)
                .into(),
                lifecycle_roots_removed: (project_indices(
                    &normalized.lifecycle_roots_removed,
                    &self.model.lifecycle_roots_removed,
                )?)
                .into(),
                lifecycle_keeps_alive: keeps_alive,
            },
        ))
    }
    /// Validates the original request as a projection of the realized effect.
    /// Only source-issued and authenticated origins may be admitted; this is a
    /// semantic consistency check, not authorization to delete derived objects.
    pub fn validate_against(
        &self,
        source_revision: RevisionId,
        intent: &DurableTransactionIntent,
        realized: &DurableRevisionChange,
    ) -> Result<(), &'static str> {
        self.validate_shape()?;
        if self.source_revision != source_revision {
            return Err("cascade origin bound to another source revision");
        }
        let (raw_semantic, raw_rows, raw_model) = match intent {
            DurableTransactionIntent::MixedRevision {
                semantic_revision,
                relation_mutations,
                model_delta,
                ..
            } => (
                *semantic_revision,
                relation_mutations.as_slice(),
                model_delta,
            ),
            _ => return Err("cascade origin requires a mixed original intent"),
        };
        let (effect_semantic, effect_rows, effect_model, carrier_effect) = match realized {
            DurableRevisionChange::MixedRevision {
                semantic_revision,
                relation_mutations,
                model_delta,
                carrier_effect,
                ..
            } => (
                *semantic_revision,
                relation_mutations.as_slice(),
                model_delta,
                carrier_effect.as_ref(),
            ),
            _ => return Err("cascade origin requires a mixed realized change"),
        };
        if raw_semantic != self.semantic_revision
            || effect_semantic != self.semantic_revision
            || self.relations.len() != raw_rows.len()
        {
            return Err("cascade origin schema or relation membership mismatch");
        }
        if self.project_original_model(effect_model).as_ref() != Some(raw_model) {
            return Err("cascade origin model projection differs from original intent");
        }
        let carrier_rows = if let Some(effect) = carrier_effect {
            if !effect_rows.is_empty() || effect.source_revision() != source_revision {
                return Err(
                    "cascade Carrier authority is not the exclusive source-relative effect",
                );
            }
            let mut grouped = BTreeMap::<
                SemanticId,
                (Vec<&[kernel_model::Value]>, Vec<&[kernel_model::Value]>),
            >::new();
            let mut removed_handles = BTreeSet::new();
            let mut created_handles = BTreeSet::new();
            for mutation in effect.mutations() {
                let CarrierOwner::Relation(relation) = mutation.owner() else {
                    return Err("cascade Carrier mutation is not relation-bound");
                };
                match mutation {
                    CarrierMutation::Delete { source, old } => {
                        if source.revision != source_revision
                            || source.owner != old.owner()
                            || source.occurrence != old.occurrence()
                            || !removed_handles.insert((relation, source.occurrence))
                        {
                            return Err("cascade source occurrence handle is invalid or repeated");
                        }
                        grouped.entry(relation).or_default().0.push(
                            old.relation_row()
                                .ok_or("cascade source Carrier lacks a relation row")?,
                        );
                    }
                    CarrierMutation::Create { new } => {
                        if new.source_revision() != effect.target_revision()
                            || !created_handles.insert((relation, new.occurrence()))
                        {
                            return Err("cascade created occurrence handle is invalid or repeated");
                        }
                        grouped.entry(relation).or_default().1.push(
                            new.relation_row()
                                .ok_or("cascade target Carrier lacks a relation row")?,
                        );
                    }
                    CarrierMutation::Update { source, old, new } => {
                        if source.revision != source_revision
                            || source.owner != old.owner()
                            || source.occurrence != old.occurrence()
                            || new.owner() != old.owner()
                            || new.source_revision() != effect.target_revision()
                            || !removed_handles.insert((relation, source.occurrence))
                            || !created_handles.insert((relation, new.occurrence()))
                        {
                            return Err(
                                "cascade updated occurrence identity is invalid or repeated",
                            );
                        }
                        let rows = grouped.entry(relation).or_default();
                        rows.0.push(
                            old.relation_row()
                                .ok_or("cascade source Carrier lacks a relation row")?,
                        );
                        rows.1.push(
                            new.relation_row()
                                .ok_or("cascade replacement Carrier lacks a relation row")?,
                        );
                    }
                }
            }
            Some(grouped)
        } else {
            None
        };
        let mut previous = None;
        for (origin, raw) in self.relations.iter().zip(raw_rows) {
            if origin.relation != raw.relation
                || previous.is_some_and(|id| id >= raw.relation)
                || usize::try_from(origin.removed_prefix).ok() != Some(raw.removed.len())
                || usize::try_from(origin.inserted_prefix).ok() != Some(raw.inserted.len())
            {
                return Err("cascade original relation order or prefix length mismatch");
            }
            if let Some(grouped) = &carrier_rows {
                let (removed, inserted) = grouped
                    .get(&raw.relation)
                    .ok_or("cascade original relation missing from Carrier effect")?;
                if removed.get(..raw.removed.len()).is_none_or(|rows| {
                    !rows
                        .iter()
                        .zip(&raw.removed)
                        .all(|(a, b)| *a == b.as_slice())
                }) || inserted.get(..raw.inserted.len()).is_none_or(|rows| {
                    !rows
                        .iter()
                        .zip(&raw.inserted)
                        .all(|(a, b)| *a == b.as_slice())
                }) {
                    return Err("cascade original Bag prefix differs from Carrier authority");
                }
            } else {
                let actual = effect_rows
                    .iter()
                    .find(|m| m.relation == raw.relation)
                    .ok_or("cascade original relation missing from realized effect")?;
                if actual.removed.get(..origin.removed_prefix as usize)
                    != Some(raw.removed.as_slice())
                    || actual.inserted.get(..origin.inserted_prefix as usize)
                        != Some(raw.inserted.as_slice())
                    || actual.object_field_writes != raw.object_field_writes
                    || actual.authorization != raw.authorization
                {
                    return Err("cascade original relation not an exact realized prefix");
                }
            }
            previous = Some(raw.relation);
        }
        Ok(())
    }

    pub fn validate_shape(&self) -> Result<(), &'static str> {
        if !self
            .relations
            .windows(2)
            .all(|pair| pair[0].relation < pair[1].relation)
        {
            return Err("cascade relation origins are not strictly sorted");
        }
        fn ordered(items: &[u32]) -> bool {
            items.windows(2).all(|pair| pair[0] < pair[1])
        }
        fn ordered_sets(items: &[DurableCascadeSetOrigin]) -> bool {
            items.windows(2).all(|pair| pair[0].index < pair[1].index)
                && items
                    .iter()
                    .all(|item| ordered(&item.inserted) && ordered(&item.removed))
        }
        let model = &self.model;
        if !ordered_sets(&model.carriers)
            || !ordered_sets(&model.lifecycle_keeps_alive)
            || !ordered(&model.fields)
            || !ordered(&model.lifecycle_entities_inserted)
            || !ordered(&model.lifecycle_entities_removed)
            || !ordered(&model.lifecycle_roots_inserted)
            || !ordered(&model.lifecycle_roots_removed)
        {
            return Err("cascade model origins are not strictly sorted");
        }
        Ok(())
    }
}
