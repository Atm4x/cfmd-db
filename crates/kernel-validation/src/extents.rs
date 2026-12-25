use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use kernel_identity::{DenseEntityIds, DenseEntitySet, DenseIdentityError};
use kernel_model::FiniteModel;
use kernel_types::{EntityId, SemanticId};
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DenseTypeExtents {
    ids: Arc<DenseEntityIds>,
    extents: BTreeMap<SemanticId, DenseEntitySet>,
}

impl DenseTypeExtents {
    pub fn compile(
        model: &FiniteModel,
        schema: &kernel_schema::Schema,
    ) -> Result<Self, DenseIdentityError> {
        let entities = model
            .carriers
            .values()
            .flat_map(|carrier| carrier.iter().copied())
            .collect::<BTreeSet<_>>();
        let ids = DenseEntityIds::compile(&entities)?;
        Ok(Self::compile_with_ids(model, schema, &ids))
    }

    #[must_use]
    pub fn compile_with_ids(
        model: &FiniteModel,
        schema: &kernel_schema::Schema,
        ids: &DenseEntityIds,
    ) -> Self {
        Self::compile_from_carrier_rows(
            model
                .carriers
                .iter()
                .map(|(&kind, rows)| (kind, rows.iter().copied())),
            schema,
            ids,
        )
    }

    /// Source-native extent compilation. No FiniteModel is constructed: one
    /// borrowed carrier iterator is enough to recover exact dense type extents.
    #[must_use]
    pub fn compile_from_carrier_rows<I, R>(
        carriers: I,
        schema: &kernel_schema::Schema,
        ids: &DenseEntityIds,
    ) -> Self
    where
        I: Iterator<Item = (SemanticId, R)> + Clone,
        R: Iterator<Item = EntityId>,
    {
        let mut targets = carriers
            .clone()
            .map(|(kind, _)| kind)
            .collect::<BTreeSet<_>>();
        targets.extend(schema.type_definitions().map(|(id, _)| id));
        targets.extend(schema.capabilities().map(|capability| capability.id));
        for (subtype, supertype) in schema.inclusions() {
            targets.insert(subtype);
            targets.insert(supertype);
        }

        let mut extents = targets
            .iter()
            .copied()
            .map(|target| (target, DenseEntitySet::with_capacity(ids.len())))
            .collect::<BTreeMap<_, _>>();

        for (actual, carrier) in carriers {
            let matching_targets = schema
                .subtype_closure()
                .ancestors(actual)
                .filter(|target| targets.contains(target))
                .collect::<Vec<_>>();
            for entity in carrier {
                let Some(local) = ids.local(entity) else {
                    continue;
                };
                for target in &matching_targets {
                    extents
                        .get_mut(target)
                        .expect("target extent was initialized")
                        .insert(local);
                }
            }
        }

        Self {
            ids: Arc::new(ids.clone()),
            extents,
        }
    }

    #[must_use]
    pub fn with_shared_ids(
        model: &FiniteModel,
        schema: &kernel_schema::Schema,
        ids: Arc<DenseEntityIds>,
    ) -> Self {
        let mut compiled = Self::compile_with_ids(model, schema, ids.as_ref());
        compiled.ids = ids;
        compiled
    }

    pub fn remove_entity_membership(
        &mut self,
        actual: SemanticId,
        entity: EntityId,
        schema: &kernel_schema::Schema,
    ) -> bool {
        let Some(local) = self.ids.local(entity) else {
            return false;
        };
        let mut removed = false;
        for target in schema.subtype_closure().ancestors(actual) {
            if let Some(extent) = self.extents.get_mut(&target) {
                removed |= extent.remove(local);
            }
        }
        removed
    }

    /// Append-only source-certified extent transition. Existing memberships
    /// must remain unchanged; additions to an old entity require full validation.
    pub fn extend_monotone(
        &self,
        previous: &FiniteModel,
        target: &FiniteModel,
        schema: &kernel_schema::Schema,
        ids: Arc<DenseEntityIds>,
    ) -> Option<Self> {
        let mut result = self.clone();
        result.ids = Arc::clone(&ids);
        for (&kind, old) in &previous.carriers {
            let new = target.carriers.get(&kind)?;
            let mut valid = true;
            new.visit_exact_changes(old, |entity, current, before| {
                if before && !current || current && !before && self.ids.local(*entity).is_some() {
                    valid = false;
                }
                if current && !before {
                    for ancestor in schema.subtype_closure().ancestors(kind) {
                        if let Some(extent) = result.extents.get_mut(&ancestor) {
                            if let Some(local) = ids.local(*entity) {
                                extent.insert(local);
                            } else {
                                valid = false;
                            }
                        }
                    }
                }
            });
            if !valid {
                return None;
            }
        }
        if target
            .carriers
            .keys()
            .any(|kind| !previous.carriers.contains_key(kind))
        {
            return None;
        }
        Some(result)
    }

    /// Recompute only touched (ancestor, entity) coordinates from the target
    /// carrier union. A removed subtype is not necessarily a removed ancestor.
    pub fn with_carrier_changes1057<A: std::alloc::Allocator + Copy>(
        &self,
        schema: &kernel_schema::Schema,
        ids: Arc<DenseEntityIds>,
        target: kernel_model::ModelNonRelationView<'_>,
        changes: &[(SemanticId, EntityId)],
        catalog_changes: &[(SemanticId, bool)],
        allocator: A,
        losses: &mut Vec<EntityId, A>,
    ) -> Option<Self> {
        let mut result = self.clone();
        result.ids = ids;
        // Schema-owned extents are independent of direct carrier presence.
        // A newly present, otherwise unknown key starts with a sparse empty
        // extent; a key-only change need not allocate dense words.
        for &(kind, present) in catalog_changes {
            if target.carriers.contains_key(&kind) != present {
                return None;
            }
            if present {
                result.extents.entry(kind).or_default();
            }
        }
        let mut touched = Vec::new_in(allocator);
        for &(kind, entity) in changes {
            for ancestor in schema.subtype_closure().ancestors(kind) {
                if result.extents.contains_key(&ancestor) {
                    touched.push((ancestor, entity));
                }
            }
        }
        touched.sort_unstable();
        touched.dedup();
        let mut words = Vec::new_in(allocator);
        for group in touched.chunk_by(|a, b| a.0 == b.0) {
            let ancestor = group[0].0;
            let extent = result.extents.get_mut(&ancestor)?;
            words.clear();
            for &(_, entity) in group {
                let local = result.ids.local(entity)?;
                let wanted = target.lifecycle.entities.contains(&entity)
                    && schema.subtype_closure().descendants(ancestor).any(|kind| {
                        target
                            .carriers
                            .get(&kind)
                            .is_some_and(|members| members.contains(&entity))
                    });
                if extent.contains(local) != wanted {
                    if !wanted {
                        losses.push(entity);
                    }
                    words.push((local, wanted));
                }
            }
            extent.apply_distinct_changes1058(&mut words)?;
        }
        // Record membership losses before dropping a catalog-owned extent.
        for &(kind, present) in catalog_changes {
            if !present
                && schema.type_definition(kind).is_none()
                && schema.capability(kind).is_none()
                && !schema
                    .inclusions()
                    .any(|(sub, sup)| sub == kind || sup == kind)
            {
                if result
                    .extents
                    .get(&kind)
                    .is_some_and(|extent| extent.len() != 0)
                {
                    return None;
                }
                result.extents.remove(&kind);
            }
        }
        Some(result)
    }

    /// Number of logical extent roots, including schema-owned empty extents.
    pub fn extent_catalog_len_i0011(&self) -> usize {
        self.extents.len()
    }

    /// Independent audit compares external memberships, never local ordinals.
    pub fn equivalent_memberships1052(&self, other: &Self) -> bool {
        self.extents.keys().eq(other.extents.keys())
            && self.extents.iter().all(|(kind, extent)| {
                extent.len() == other.extents[kind].len()
                    && extent.iter().all(|local| {
                        self.ids
                            .external(local)
                            .is_some_and(|entity| other.contains(entity, *kind))
                    })
            })
    }

    #[must_use]
    pub fn contains(&self, entity: EntityId, expected: SemanticId) -> bool {
        self.ids.local(entity).is_some_and(|local| {
            self.extents
                .get(&expected)
                .is_some_and(|extent| extent.contains(local))
        })
    }

    pub fn entities(&self, expected: SemanticId) -> impl Iterator<Item = EntityId> + '_ {
        self.extents
            .get(&expected)
            .into_iter()
            .flat_map(DenseEntitySet::iter)
            .filter_map(|local| self.ids.external(local))
    }

    #[must_use]
    pub fn entity_count(&self) -> usize {
        self.ids.len()
    }
}
