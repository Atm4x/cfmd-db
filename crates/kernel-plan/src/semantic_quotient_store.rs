use crate::{
    LayoutBinding, PhysicalExecutionError, PhysicalRowId, SemanticId, SemanticIndexBinding, Value,
};

// HOSTILE[P190][ACTIVE][CLEAN]: semantic-quotient construction/maintenance consumes a narrow
// read capability instead of PhysicalStore representation. Storage implements this view; the QCN
// domain can therefore be moved independently without acquiring storage internals.
pub(super) trait SemanticQuotientStoreView {
    fn semantic_quotient_logical_row_handles(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
    ) -> Result<Vec<PhysicalRowId>, PhysicalExecutionError>;

    fn semantic_quotient_row(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
        row_id: PhysicalRowId,
    ) -> Result<kernel_query::Row, PhysicalExecutionError>;

    fn semantic_quotient_value(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
        row_id: PhysicalRowId,
        column: usize,
    ) -> Result<Value, PhysicalExecutionError>;

    /// Visit a stable logical FIFO stream of exact physical IDs with only the
    /// requested columns. Implementations reuse scratch storage per row;
    /// the callback cannot retain borrowed scratch beyond its invocation.
    fn visit_semantic_quotient_columns(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
        columns: &[usize],
        visitor: &mut dyn FnMut(PhysicalRowId, &[Value]) -> Result<(), PhysicalExecutionError>,
    ) -> Result<(), PhysicalExecutionError>;

    fn semantic_quotient_single_key(
        &self,
        binding: &SemanticIndexBinding,
        row_id: PhysicalRowId,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Option<kernel_semantics::CanonicalEqKey>, PhysicalExecutionError>;

    fn has_semantic_quotient_capability(
        &self,
        binding: &SemanticIndexBinding,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<bool, PhysicalExecutionError>;
}

/// Exact Γ-class masses consumed by recovered factor-program seeds. This is
/// deliberately an interface over one immutable physical authority, not an
/// additional retained index or a long-lived materialized row mirror.
pub(super) trait SemanticJointMassStoreView {
    fn visit_semantic_joint_masses_view(
        &self,
        binding: &SemanticIndexBinding,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        visitor: &mut dyn FnMut(&[kernel_semantics::CanonicalEqKey], usize),
    ) -> Result<bool, PhysicalExecutionError>;
}

impl SemanticJointMassStoreView for crate::PhysicalStore {
    fn visit_semantic_joint_masses_view(
        &self,
        binding: &SemanticIndexBinding,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        visitor: &mut dyn FnMut(&[kernel_semantics::CanonicalEqKey], usize),
    ) -> Result<bool, PhysicalExecutionError> {
        self.visit_semantic_joint_masses(binding, context, registry, visitor)
    }
}

impl SemanticJointMassStoreView for crate::DirectRelationSetRoot {
    fn visit_semantic_joint_masses_view(
        &self,
        binding: &SemanticIndexBinding,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        visitor: &mut dyn FnMut(&[kernel_semantics::CanonicalEqKey], usize),
    ) -> Result<bool, PhysicalExecutionError> {
        use std::collections::BTreeMap;
        if self.semantic_context() != context {
            return Err(PhysicalExecutionError::SemanticContextTransitionRequiresRebuild);
        }
        if binding.key_parts.is_empty() {
            return Ok(false);
        }
        if self.has_quotient_factor166(binding) {
            self.visit_quotient_masses166(binding, registry, visitor)?;
            return Ok(true);
        }
        // Every value comes from the direct physical root. Compile the same
        // source-bound equivalences as the installed quotient-factor builder;
        // compute temporary class masses without retaining a secondary owner.
        let compiled = binding
            .key_parts
            .iter()
            .map(|part| registry.compile_equivalence(context, part.equivalence))
            .collect::<Result<Vec<_>, _>>()?;
        let columns = binding
            .key_parts
            .iter()
            .map(|part| part.column)
            .collect::<Vec<_>>();
        let mut masses = BTreeMap::<Vec<kernel_semantics::CanonicalEqKey>, usize>::new();
        self.visit_semantic_quotient_columns(
            binding.relation,
            binding.layout,
            &columns,
            &mut |_row_id, values| {
                if values.len() != compiled.len() {
                    return Err(PhysicalExecutionError::ColumnShapeMismatch);
                }
                let key = compiled
                    .iter()
                    .zip(values)
                    .map(|(equivalence, value)| {
                        equivalence
                            .canonical_key(value)
                            .map_err(PhysicalExecutionError::from)
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                let mass = masses.entry(key).or_default();
                *mass = mass
                    .checked_add(1)
                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                Ok(())
            },
        )?;
        for (key, mass) in &masses {
            visitor(key, *mass);
        }
        Ok(true)
    }
}
