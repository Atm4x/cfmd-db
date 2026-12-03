use kernel_durability::{
    DurableCascadeModelOrigin as SourceCascadeModelOrigin452,
    DurableCascadeOrigin,
    DurableCascadeRelationOrigin as SourceCascadeRelationOrigin452,
    DurableCascadeSetOrigin as SourceCascadeSetOrigin452,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SourceCascadeProvenance452(pub(crate) DurableCascadeOrigin);

impl std::ops::Deref for SourceCascadeProvenance452 {
    type Target = DurableCascadeOrigin;

    fn deref(&self) -> &Self::Target { &self.0 }
}

impl std::ops::DerefMut for SourceCascadeProvenance452 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.0 }
}

fn cascade_subsequence452<T: PartialEq>(
    normalized: &[T],
    original: &[T],
) -> Result<Vec<u32>, PhysicalExecutionError> {
    let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
    let mut cursor = 0;
    let mut selected = Vec::with_capacity(original.len());
    for item in original {
        while cursor < normalized.len() && normalized[cursor] != *item {
            cursor += 1;
        }
        if cursor == normalized.len() {
            return Err(invalid());
        }
        selected.push(u32::try_from(cursor).map_err(|_| invalid())?);
        cursor += 1;
    }
    Ok(selected)
}

impl SourceCascadeProvenance452 {
    pub(crate) fn issue(
        source_revision: RevisionId,
        semantic_revision: kernel_types::SemanticRevision,
        normalized: &SourceIssuedCascadePlan449,
        normalized_model: &DurableModelDelta,
        original: &[(SemanticId, &RelationDelta)],
        original_model: &DurableModelDelta,
    ) -> Result<Self, PhysicalExecutionError> {
        let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
        let mut relations = Vec::with_capacity(original.len());
        let mut seen = BTreeSet::new();
        for &(relation, delta) in original {
            if !seen.insert(relation) {
                return Err(invalid());
            }
            let (_, realized) = normalized
                .mutations
                .iter()
                .find(|(id, _)| *id == relation)
                .ok_or_else(invalid)?;
            if !realized.removed.starts_with(&delta.removed)
                || !realized.inserted.starts_with(&delta.inserted)
                || realized.result_type != delta.result_type
            {
                return Err(invalid());
            }
            relations.push(SourceCascadeRelationOrigin452 {
                relation,
                removed_prefix: u32::try_from(delta.removed.len()).map_err(|_| invalid())?,
                inserted_prefix: u32::try_from(delta.inserted.len()).map_err(|_| invalid())?,
            });
        }
        relations.sort_by_key(|origin| origin.relation);
        let mut carriers = Vec::with_capacity(original_model.carriers.len());
        for requested in &original_model.carriers {
            let index = normalized_model
                .carriers
                .binary_search_by_key(&requested.carrier, |patch| patch.carrier)
                .map_err(|_| invalid())?;
            let actual = &normalized_model.carriers[index];
            carriers.push(SourceCascadeSetOrigin452 {
                index: u32::try_from(index).map_err(|_| invalid())?,
                original_target_present: requested.target_present,
                inserted: cascade_subsequence452(&actual.inserted, &requested.inserted)?,
                removed: cascade_subsequence452(&actual.removed, &requested.removed)?,
            });
        }
        let mut keeps_alive = Vec::with_capacity(original_model.lifecycle_keeps_alive.len());
        for requested in &original_model.lifecycle_keeps_alive {
            let index = normalized_model
                .lifecycle_keeps_alive
                .binary_search_by_key(&requested.parent, |patch| patch.parent)
                .map_err(|_| invalid())?;
            let actual = &normalized_model.lifecycle_keeps_alive[index];
            keeps_alive.push(SourceCascadeSetOrigin452 {
                index: u32::try_from(index).map_err(|_| invalid())?,
                original_target_present: requested.target_present,
                inserted: cascade_subsequence452(&actual.inserted, &requested.inserted)?,
                removed: cascade_subsequence452(&actual.removed, &requested.removed)?,
            });
        }
        let model = SourceCascadeModelOrigin452 {
            carriers,
            fields: cascade_subsequence452(&normalized_model.fields, &original_model.fields)?,
            lifecycle_entities_inserted: cascade_subsequence452(
                &normalized_model.lifecycle_entities_inserted,
                &original_model.lifecycle_entities_inserted,
            )?,
            lifecycle_entities_removed: cascade_subsequence452(
                &normalized_model.lifecycle_entities_removed,
                &original_model.lifecycle_entities_removed,
            )?,
            lifecycle_roots_inserted: cascade_subsequence452(
                &normalized_model.lifecycle_roots_inserted,
                &original_model.lifecycle_roots_inserted,
            )?,
            lifecycle_roots_removed: cascade_subsequence452(
                &normalized_model.lifecycle_roots_removed,
                &original_model.lifecycle_roots_removed,
            )?,
            lifecycle_keeps_alive: keeps_alive,
        };
        let provenance = Self(DurableCascadeOrigin {
            source_revision,
            semantic_revision,
            relations,
            model,
        });
        if provenance.project_original_model(normalized_model).as_ref() != Some(original_model) {
            return Err(invalid());
        }
        Ok(provenance)
    }

    pub(crate) fn raw_relation_view<'a>(
        &self,
        normalized: &'a SourceIssuedCascadePlan449,
    ) -> Option<Vec<(SemanticId, &'a [Vec<Value>], &'a [Vec<Value>])>> {
        let mut result = Vec::with_capacity(self.relations.len());
        let mut previous = None;
        for origin in &self.relations {
            if previous.is_some_and(|id| id >= origin.relation) {
                return None;
            }
            let (_, delta) = normalized
                .mutations
                .iter()
                .find(|(id, _)| *id == origin.relation)?;
            result.push((
                origin.relation,
                delta
                    .removed
                    .get(..usize::try_from(origin.removed_prefix).ok()?)?,
                delta
                    .inserted
                    .get(..usize::try_from(origin.inserted_prefix).ok()?)?,
            ));
            previous = Some(origin.relation);
        }
        Some(result)
    }

    pub(crate) fn matches_original(
        &self,
        source_revision: RevisionId,
        semantic_revision: kernel_types::SemanticRevision,
        normalized: &SourceIssuedCascadePlan449,
        normalized_model: &DurableModelDelta,
        requested: &[(SemanticId, &RelationDelta)],
        requested_model: &DurableModelDelta,
    ) -> bool {
        if self.source_revision != source_revision
            || self.semantic_revision != semantic_revision
            || self.relations.len() != requested.len()
        {
            return false;
        }
        let Some(original) = self.raw_relation_view(normalized) else {
            return false;
        };
        let mut requested = requested.to_vec();
        requested.sort_by_key(|(relation, _)| *relation);
        if requested.iter().zip(&original).any(
            |(&(relation, delta), &(stored_relation, removed, inserted))| {
                relation != stored_relation
                    || delta.removed != removed
                    || delta.inserted != inserted
            },
        ) {
            return false;
        }
        self.project_original_model(normalized_model).as_ref() == Some(requested_model)
    }


}
