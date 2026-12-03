#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SemanticKeyStatistics {
    pub row_count: usize,
    pub distinct_key_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MaterializedSemanticStatisticsState {
    binding: SemanticIndexBinding,
    resolved: Vec<kernel_semantics::ResolvedPrimitiveEquivalence>,
    key_binding: kernel_semantic_index::SemanticIndexBinding,
    counts: PersistentOrdMap<Vec<kernel_semantics::CanonicalEqKey>, usize>,
    row_count: usize,
}

impl MaterializedSemanticStatisticsState {
    fn build(
        binding: SemanticIndexBinding,
        relation: &InstalledRelation,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, PhysicalExecutionError> {
        let (resolved, dependencies) =
            resolve_primitive_semantic_index_binding(&binding, context, registry)?;
        let key_binding = kernel_semantic_index::SemanticIndexBinding::new(context, dependencies);
        let mut counts = PersistentOrdMap::default();
        for row_index in relation.scan_positions() {
            let key = semantic_index_position_key(&binding, &resolved, &relation.data, row_index)?;
            let count: usize = counts.get(&key).copied().unwrap_or(0);
            let count = count
                .checked_add(1)
                .ok_or(PhysicalExecutionError::StatisticsCountOverflow)?;
            counts.insert(key, count);
        }
        Ok(Self {
            binding,
            resolved,
            key_binding,
            counts,
            row_count: native_row_count(&relation.data),
        })
    }

    /// Reuse the native cardinality state with direct-owned physical rows.
    /// No InstalledRelation is constructed or retained.
    pub(crate) fn build_direct167(
        binding: SemanticIndexBinding,
        direct: &crate::DirectRelationSetRoot,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, PhysicalExecutionError> {
        let (resolved, dependencies) =
            resolve_primitive_semantic_index_binding(&binding, context, registry)?;
        let key_binding = kernel_semantic_index::SemanticIndexBinding::new(context, dependencies);
        let physical = direct.read_relation_epoch320(binding.relation, binding.layout)?;
        let mut result = Self {
            binding,
            resolved,
            key_binding,
            counts: PersistentOrdMap::default(),
            row_count: 0,
        };
        for (_id, row) in physical.ordered()? {
            let key = result.row_key(&row)?;
            let next = result.counts.get(&key).copied().unwrap_or(0_usize)
                .checked_add(1)
                .ok_or(PhysicalExecutionError::StatisticsCountOverflow)?;
            result.counts.insert(key, next);
            result.row_count = result.row_count.checked_add(1)
                .ok_or(PhysicalExecutionError::StatisticsCountOverflow)?;
        }
        Ok(result)
    }

    pub(crate) fn durable_core_direct582(
        &self,
        source_revision: kernel_types::RevisionId,
        source: &crate::direct_relation_root::RootRelativeRelationRead313<'_>,
    ) -> Result<kernel_durability::DurableArtifactCore, PhysicalExecutionError> {
        let mut encoded_keys_by_ordinal = Vec::new();
        let mut masses = BTreeMap::<Vec<kernel_semantics::CanonicalEqKey>, usize>::new();
        for (_, row) in source.ordered()? {
            let key = self.row_key(&row)?;
            *masses.entry(key.clone()).or_default() += 1;
            encoded_keys_by_ordinal.push(kernel_semantics::encode_canonical_eq_key_tuple(&key));
        }
        if encoded_keys_by_ordinal.len() != self.row_count
            || masses.len() != self.counts.len()
            || masses.iter().any(|(key, count)| self.counts.get(key) != Some(count))
        {
            return Err(PhysicalExecutionError::PhysicalTypeMismatch);
        }
        Ok(kernel_durability::DurableArtifactCore::SemanticStatistics {
            source_revision,
            relation: self.binding.relation,
            key_parts: crate::recovery::durable_semantic_key_parts(&self.binding),
            encoded_keys_by_ordinal,
        })
    }

    pub(crate) fn durable_core_native582(
        &self,
        source_revision: kernel_types::RevisionId,
        source: &InstalledRelation,
    ) -> Result<kernel_durability::DurableArtifactCore, PhysicalExecutionError> {
        let mut encoded_keys_by_ordinal = Vec::new();
        let mut masses = BTreeMap::<Vec<kernel_semantics::CanonicalEqKey>, usize>::new();
        for item in source.ordered_rows_with_positions() {
            let (_, position) = item?;
            let key = semantic_index_position_key(&self.binding, &self.resolved, &source.data, position)?;
            *masses.entry(key.clone()).or_default() += 1;
            encoded_keys_by_ordinal.push(kernel_semantics::encode_canonical_eq_key_tuple(&key));
        }
        if encoded_keys_by_ordinal.len() != self.row_count
            || masses.len() != self.counts.len()
            || masses.iter().any(|(key, count)| self.counts.get(key) != Some(count))
        {
            return Err(PhysicalExecutionError::PhysicalTypeMismatch);
        }
        Ok(kernel_durability::DurableArtifactCore::SemanticStatistics {
            source_revision,
            relation: self.binding.relation,
            key_parts: crate::recovery::durable_semantic_key_parts(&self.binding),
            encoded_keys_by_ordinal,
        })
    }

    pub(crate) fn build_from_durable_core582(
        binding: SemanticIndexBinding,
        source: &crate::direct_relation_root::RootRelativeRelationRead313<'_>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        encoded_keys_by_ordinal: &[Vec<u8>],
    ) -> Result<Self, PhysicalExecutionError> {
        if binding.key_parts.is_empty() { return Err(PhysicalExecutionError::PhysicalTypeMismatch); }
        let (resolved, dependencies) = resolve_primitive_semantic_index_binding(&binding, context, registry)?;
        let key_binding = kernel_semantic_index::SemanticIndexBinding::new(context, dependencies);
        let ordered = source.ordered()?;
        if ordered.len() != encoded_keys_by_ordinal.len() {
            return Err(PhysicalExecutionError::PhysicalTypeMismatch);
        }
        let mut state = Self {
            binding, resolved, key_binding,
            counts: PersistentOrdMap::default(), row_count: 0,
        };
        for ((_, row), bytes) in ordered.iter().zip(encoded_keys_by_ordinal) {
            let keys = kernel_semantics::decode_canonical_eq_key_tuple(bytes)
                .map_err(|_| PhysicalExecutionError::PhysicalTypeMismatch)?;
            if keys.len() != state.binding.key_parts.len()
                || kernel_semantics::encode_canonical_eq_key_tuple(&keys) != *bytes
                || keys != state.row_key(row)?
            {
                return Err(PhysicalExecutionError::PhysicalTypeMismatch);
            }
            let next = state.counts.get(&keys).copied().unwrap_or(0_usize)
                .checked_add(1).ok_or(PhysicalExecutionError::StatisticsCountOverflow)?;
            state.counts.insert(keys, next);
            state.row_count += 1;
        }
        Ok(state)
    }

    /// Exact Γ-mass enumeration, including every distinct canonical tuple.
    pub(crate) fn canonical_masses167(&self) -> Vec<(Vec<kernel_semantics::CanonicalEqKey>, usize)> {
        self.counts.iter().map(|(key, count)| (key.clone(), *count)).collect()
    }

    pub(crate) fn compatible_with(
        &self,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<bool, PhysicalExecutionError> {
        let (resolved, dependencies) =
            resolve_primitive_semantic_index_binding(&self.binding, context, registry)?;
        Ok(resolved == self.resolved && self.key_binding.is_valid_for(context, &dependencies))
    }

    fn row_key(
        &self,
        row: &kernel_query::Row,
    ) -> Result<Vec<kernel_semantics::CanonicalEqKey>, PhysicalExecutionError> {
        semantic_index_row_key(&self.binding, &self.resolved, row)
    }

    pub(crate) fn validate_physical_delta(
        &self,
        delta: &PhysicalRelationDelta,
    ) -> Result<(), PhysicalExecutionError> {
        let mut removals = BTreeMap::<Vec<kernel_semantics::CanonicalEqKey>, usize>::new();
        for (_, row) in &delta.removed {
            let key = self.row_key(row)?;
            let count = removals.entry(key.clone()).or_insert(0_usize);
            *count = count
                .checked_add(1)
                .ok_or(PhysicalExecutionError::StatisticsCountOverflow)?;
            if *count > self.counts.get(&key).copied().unwrap_or(0) {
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
    ) -> Result<(), PhysicalExecutionError> {
        for (_, row) in &delta.removed {
            let key = self.row_key(row)?;
            let count = self
                .counts
                .get(&key)
                .copied()
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let count = count
                .checked_sub(1)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            if count == 0 {
                self.counts.remove(&key);
            } else {
                self.counts.insert(key, count);
            }
            self.row_count = self
                .row_count
                .checked_sub(1)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        }
        for (_, row) in &delta.inserted {
            let key = self.row_key(row)?;
            let count = self.counts.get(&key).copied().unwrap_or(0);
            let count = count
                .checked_add(1)
                .ok_or(PhysicalExecutionError::StatisticsCountOverflow)?;
            self.counts.insert(key, count);
            self.row_count = self
                .row_count
                .checked_add(1)
                .ok_or(PhysicalExecutionError::StatisticsCountOverflow)?;
        }
        Ok(())
    }

    pub(crate) fn snapshot(&self) -> SemanticKeyStatistics {
        SemanticKeyStatistics {
            row_count: self.row_count,
            distinct_key_count: self.counts.len(),
        }
    }
}

fn semantic_index_row_key(
    binding: &SemanticIndexBinding,
    resolved: &[kernel_semantics::ResolvedPrimitiveEquivalence],
    row: &kernel_query::Row,
) -> Result<Vec<kernel_semantics::CanonicalEqKey>, PhysicalExecutionError> {
    binding
        .key_parts
        .iter()
        .zip(resolved)
        .map(|(part, module)| {
            let value = row
                .get(part.column)
                .ok_or(RelQueryError::ColumnOutOfBounds)?;
            module.canonical_key(value).map_err(Into::into)
        })
        .collect()
}


fn semantic_index_position_key(
    binding: &SemanticIndexBinding,
    resolved: &[kernel_semantics::ResolvedPrimitiveEquivalence],
    data: &NativeRelation,
    position: usize,
) -> Result<Vec<kernel_semantics::CanonicalEqKey>, PhysicalExecutionError> {
    binding
        .key_parts
        .iter()
        .zip(resolved)
        .map(|(part, resolved)| {
            let value = native_value_at(data, part.column, position)?;
            resolved.canonical_key(&value).map_err(Into::into)
        })
        .collect()
}
