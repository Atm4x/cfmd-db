#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MaterializedSemanticQuotientFactorState {
    binding: SemanticIndexBinding,
    key_binding: kernel_semantic_index::SemanticIndexBinding,
    compiled: Vec<kernel_semantics::CompiledEquivalence>,
    retention: kernel_semantics::fiber_retention::DirectRowKeyMassRetention<
        PhysicalRowId,
        kernel_semantics::CanonicalEqKey,
    >,
}

impl MaterializedSemanticQuotientFactorState {
    pub(crate) fn build(
        binding: SemanticIndexBinding,
        source: &impl SemanticQuotientStoreView,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, PhysicalExecutionError> {
        if binding.key_parts.is_empty() {
            return Err(PhysicalExecutionError::PhysicalTypeMismatch);
        }
        let (_, dependencies) = resolve_semantic_key_binding(&binding, context, registry)?;
        let structural_definitions = semantic_key_structural_definitions_for_equivalences(
            binding.key_parts.iter().map(|part| part.equivalence),
            context,
            registry,
        )?;
        let key_binding =
            kernel_semantic_index::SemanticIndexBinding::new_with_structural_definitions(
                context,
                dependencies,
                structural_definitions,
            );
        let mut compiled = Vec::with_capacity(binding.key_parts.len());
        for part in &binding.key_parts {
            compiled.push(registry.compile_equivalence(context, part.equivalence)?);
        }
        let mut retention = kernel_semantics::fiber_retention::DirectRowKeyMassRetention::default();
        let columns = binding.key_parts.iter().map(|part| part.column).collect::<Vec<_>>();
        source.visit_semantic_quotient_columns(
            binding.relation,
            binding.layout,
            &columns,
            &mut |id, values| {
                if values.len() != compiled.len() {
                    return Err(PhysicalExecutionError::ColumnShapeMismatch);
                }
                let key = compiled.iter().zip(values).map(|(compiled, value)| {
                    compiled.canonical_key(value).map_err(PhysicalExecutionError::from)
                }).collect::<Result<Vec<_>, _>>()?;
                retention.insert(id, key).map_err(row_key_mass_retention_error_to_physical)
            },
        )?;
        Ok(Self {
            binding,
            key_binding,
            compiled,
            retention,
        })
    }

    pub(crate) fn durable_core_from_source583(
        &self,
        source_revision: kernel_types::RevisionId,
        source: &impl SemanticQuotientStoreView,
    ) -> Result<kernel_durability::DurableArtifactCore, PhysicalExecutionError> {
        let columns = self.binding.key_parts.iter().map(|part| part.column).collect::<Vec<_>>();
        let mut encoded_keys_by_ordinal = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        source.visit_semantic_quotient_columns(
            self.binding.relation, self.binding.layout, &columns,
            &mut |id, values| {
                if values.len() != self.compiled.len() || !seen.insert(id) {
                    return Err(PhysicalExecutionError::PhysicalTypeMismatch);
                }
                let keys = self.compiled.iter().zip(values).map(|(compiled, value)| {
                    compiled.canonical_key(value).map_err(PhysicalExecutionError::from)
                }).collect::<Result<Vec<_>, _>>()?;
                if self.full_key_for(id) != Some(keys.as_slice()) {
                    return Err(PhysicalExecutionError::PhysicalTypeMismatch);
                }
                encoded_keys_by_ordinal.push(kernel_semantics::encode_canonical_eq_key_tuple(&keys));
                Ok(())
            },
        )?;
        if encoded_keys_by_ordinal.len() != self.row_count() {
            return Err(PhysicalExecutionError::PhysicalTypeMismatch);
        }
        Ok(kernel_durability::DurableArtifactCore::SemanticQuotientFactor {
            source_revision,
            relation: self.binding.relation,
            key_parts: crate::recovery::durable_semantic_key_parts(&self.binding),
            encoded_keys_by_ordinal,
        })
    }

    pub(crate) fn build_from_durable_core583(
        binding: SemanticIndexBinding,
        source: &impl SemanticQuotientStoreView,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        encoded_keys_by_ordinal: &[Vec<u8>],
    ) -> Result<Self, PhysicalExecutionError> {
        if binding.key_parts.is_empty() {
            return Err(PhysicalExecutionError::PhysicalTypeMismatch);
        }
        let (_, dependencies) = resolve_semantic_key_binding(&binding, context, registry)?;
        let structural_definitions = semantic_key_structural_definitions_for_equivalences(
            binding.key_parts.iter().map(|part| part.equivalence), context, registry,
        )?;
        let key_binding = kernel_semantic_index::SemanticIndexBinding::new_with_structural_definitions(
            context, dependencies, structural_definitions,
        );
        let compiled = binding.key_parts.iter().map(|part| {
            registry.compile_equivalence(context, part.equivalence).map_err(PhysicalExecutionError::from)
        }).collect::<Result<Vec<_>, _>>()?;
        let columns = binding.key_parts.iter().map(|part| part.column).collect::<Vec<_>>();
        let mut retention = kernel_semantics::fiber_retention::DirectRowKeyMassRetention::default();
        let mut ordinal = 0_usize;
        source.visit_semantic_quotient_columns(
            binding.relation, binding.layout, &columns,
            &mut |id, values| {
                let bytes = encoded_keys_by_ordinal.get(ordinal)
                    .ok_or(PhysicalExecutionError::PhysicalTypeMismatch)?;
                ordinal += 1;
                let keys = kernel_semantics::decode_canonical_eq_key_tuple(bytes)
                    .map_err(|_| PhysicalExecutionError::PhysicalTypeMismatch)?;
                if keys.len() != compiled.len() || values.len() != compiled.len()
                    || kernel_semantics::encode_canonical_eq_key_tuple(&keys) != *bytes {
                    return Err(PhysicalExecutionError::PhysicalTypeMismatch);
                }
                for ((key, compiled), value) in keys.iter().zip(&compiled).zip(values) {
                    if *key != compiled.canonical_key(value)? {
                        return Err(PhysicalExecutionError::PhysicalTypeMismatch);
                    }
                }
                retention.insert(id, keys).map_err(row_key_mass_retention_error_to_physical)
            },
        )?;
        if ordinal != encoded_keys_by_ordinal.len() || retention.row_count() != ordinal {
            return Err(PhysicalExecutionError::PhysicalTypeMismatch);
        }
        Ok(Self { binding, key_binding, compiled, retention })
    }

    pub(crate) fn compatible_with(
        &self,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<bool, PhysicalExecutionError> {
        let (_, dependencies) = resolve_semantic_key_binding(&self.binding, context, registry)?;
        if !self.key_binding.is_valid_for(context, &dependencies)
            || self.binding.key_parts.len() != self.compiled.len()
        {
            return Ok(false);
        }
        for (part, compiled) in self.binding.key_parts.iter().zip(&self.compiled) {
            let actual = registry.compile_equivalence(context, part.equivalence)?;
            if actual != *compiled {
                return Ok(false);
            }
        }
        Ok(true)
    }

    #[must_use]
    pub(crate) fn row_count(&self) -> usize {
        self.retention.row_count()
    }

    #[must_use]
    pub(crate) fn statistics_snapshot(&self) -> SemanticKeyStatistics {
        SemanticKeyStatistics {
            row_count: self.row_count(),
            distinct_key_count: self.retention.distinct_joint_key_count(),
        }
    }

    pub(crate) fn visit_joint_masses(
        &self,
        visitor: &mut impl FnMut(&[kernel_semantics::CanonicalEqKey], usize),
    ) {
        for (key, mass) in self.retention.joint_masses() {
            visitor(key, mass);
        }
    }

    pub(crate) fn full_key_for(&self, row_id: PhysicalRowId) -> Option<&[kernel_semantics::CanonicalEqKey]> {
        self.retention.row_key(&row_id)
    }

    pub(crate) fn single_key_for(&self, row_id: PhysicalRowId) -> Option<&kernel_semantics::CanonicalEqKey> {
        if self.binding.key_parts.len() != 1 {
            return None;
        }
        self.retention.row_key(&row_id).and_then(|key| key.first())
    }

    fn row_key(
        &self,
        row: &kernel_query::Row,
    ) -> Result<Vec<kernel_semantics::CanonicalEqKey>, PhysicalExecutionError> {
        semantic_quotient_factor_row_key(&self.binding, &self.compiled, row)
    }

    pub(crate) fn validate_physical_delta(
        &self,
        delta: &PhysicalRelationDelta,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        if !self.compatible_with(context, registry)? {
            return Err(PhysicalExecutionError::SemanticContextTransitionRequiresRebuild);
        }
        for (row_id, row) in &delta.removed {
            let key = self.row_key(row)?;
            if self.retention.row_key(row_id) != Some(key.as_slice()) {
                return Err(RelQueryError::InconsistentIncrementalDelta.into());
            }
        }
        for (_, row) in &delta.inserted {
            let _ = self.row_key(row)?;
        }
        Ok(())
    }

    pub(crate) fn apply_physical_delta(
        &mut self,
        delta: &PhysicalRelationDelta,
        _context: &kernel_schema::SemanticContext,
        _registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        for (row_id, row) in &delta.removed {
            let key = self.row_key(row)?;
            self.retention
                .remove(row_id, &key)
                .map_err(row_key_mass_retention_error_to_physical)?;
        }
        for (row_id, row) in &delta.inserted {
            let key = self.row_key(row)?;
            self.retention
                .insert(*row_id, key)
                .map_err(row_key_mass_retention_error_to_physical)?;
        }
        Ok(())
    }
}

fn semantic_quotient_factor_row_key(
    binding: &SemanticIndexBinding,
    compiled: &[kernel_semantics::CompiledEquivalence],
    row: &kernel_query::Row,
) -> Result<Vec<kernel_semantics::CanonicalEqKey>, PhysicalExecutionError> {
    binding
        .key_parts
        .iter()
        .zip(compiled)
        .map(|(part, compiled)| {
            let value = row
                .get(part.column)
                .ok_or(RelQueryError::ColumnOutOfBounds)?;
            compiled.canonical_key(value).map_err(Into::into)
        })
        .collect()
}

fn row_key_mass_retention_error_to_physical(
    error: kernel_semantics::fiber_retention::RowKeyMassRetentionError,
) -> PhysicalExecutionError {
    match error {
        kernel_semantics::fiber_retention::RowKeyMassRetentionError::CountOverflow => {
            PhysicalExecutionError::StatisticsCountOverflow
        }
        kernel_semantics::fiber_retention::RowKeyMassRetentionError::DuplicateRow
        | kernel_semantics::fiber_retention::RowKeyMassRetentionError::MissingRow
        | kernel_semantics::fiber_retention::RowKeyMassRetentionError::InconsistentDelta => {
            RelQueryError::InconsistentIncrementalDelta.into()
        }
    }
}
