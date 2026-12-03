use super::PhysicalRowId;

// HOSTILE[P186][ACTIVE][CLEAN]: relation-delta maintenance is shared by storage indexes and
// multiway quotient maintenance; the change vocabulary is neutral and owns no storage state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PhysicalRelationDelta {
    pub(crate) removed: Vec<(PhysicalRowId, kernel_query::Row)>,
    pub(crate) inserted: Vec<(PhysicalRowId, kernel_query::Row)>,
}

impl PhysicalRelationDelta {
    /// Source-bound producer bridge shared by native and direct physical roots.
    /// A storage-local query handle is never substituted for a semantic B1 handle:
    /// each removed physical generation must match the caller's exact source
    /// mapping, and the target occurrence advance must certify that source.
    pub(crate) fn resolved_with_source163(
        &self,
        relation: kernel_types::SemanticId,
        delta: &kernel_query::RelationDelta,
        source: &kernel_query::RelationBaseWitness,
        advance: &kernel_query::RelationBaseDeltaAdvance,
        removed_physical: &[PhysicalRowId],
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        binding: &kernel_semantics::SchemaBinding,
    ) -> Result<kernel_query::StorageResolvedRelationDelta, crate::PhysicalExecutionError> {
        if source.relation() != relation
            || source.semantic_context() != context
            || !advance.certifies_transition(source, advance.successor().revision(), delta)
            || self.removed.len() != removed_physical.len()
            || self.removed.len() != advance.removed_handles().len()
            || self.inserted.len() != advance.inserted_handles().len()
            || self
                .removed
                .iter()
                .zip(removed_physical)
                .any(|((actual, _), expected)| actual != expected)
        {
            return Err(crate::PhysicalExecutionError::LogicalPhysicalStateMismatch(
                relation,
            ));
        }
        let resolved_delta = kernel_query::RelationDelta {
            removed: self.removed.iter().map(|(_, row)| row.clone()).collect(),
            inserted: self.inserted.iter().map(|(_, row)| row.clone()).collect(),
            result_type: delta.result_type.clone(),
        };
        Ok(
            kernel_query::StorageResolvedRelationDelta::from_parts_with_schema_binding(
                relation,
                resolved_delta,
                self.removed
                    .iter()
                    .map(|(id, _)| id.storage_scan_handle())
                    .collect(),
                self.inserted
                    .iter()
                    .map(|(id, _)| id.storage_scan_handle())
                    .collect(),
                context,
                registry,
                Some(binding),
            )?,
        )
    }
}
