#[derive(Debug, Clone, PartialEq, Eq)]
struct RevisionSemanticEncodedColumn {
    relation: SemanticId,
    layout: LayoutBinding,
    column: usize,
    equivalence: SemanticId,
    compiled: kernel_semantics::CompiledEquivalence,
    row_classes: PersistentOrdMap<PhysicalRowId, kernel_types::EqClassId>,
    postings: PersistentOrdMap<kernel_types::EqClassId, PersistentOrdSet<PhysicalRowId>>,
    canonicalization_count: usize,
}

fn semantic_class_catalog_error_to_physical(
    error: kernel_semantics::semantic_class_catalog::SemanticClassCatalogError,
) -> PhysicalExecutionError {
    use kernel_semantics::semantic_class_catalog::SemanticClassCatalogError;
    match error {
        SemanticClassCatalogError::Semantic(error) => error.into(),
        SemanticClassCatalogError::RevisionMismatch { .. } => {
            PhysicalExecutionError::SemanticContextTransitionRequiresRebuild
        }
        _ => PhysicalExecutionError::PhysicalTypeMismatch,
    }
}

#[cfg(test)]
thread_local! {
    static CONT891_FORCE_LEGACY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

impl RevisionSemanticEncodedColumn {
    #[allow(clippy::too_many_arguments)]
    fn build(
        relation_id: SemanticId,
        layout: LayoutBinding,
        column: usize,
        equivalence: SemanticId,
        relation: &InstalledRelation,
        catalog: &mut kernel_semantics::semantic_class_catalog::RevisionSemanticClassCatalog,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, PhysicalExecutionError> {
        let compiled = registry.compile_equivalence(context, equivalence)?;
        // Retain semantic classes in encounter order: class identity belongs to
        // the catalog, not to the physical order of the persistent map.
        // Freeze the fully known row/class graphs once, instead of doing
        // persistent path-copy mutations for every recovered row.
        let mut row_classes = Vec::new();
        let mut canonicalization_count = 0usize;
        let physical = crate::PhysicalNativeRead::from_installed(relation);
        let typed = physical.visit_i64_dense_spans(column, |ids, values| {
            for (&row, &value) in ids.iter().zip(values) {
                let class = catalog
                    .retain_value(registry, context, equivalence, &Value::I64(value))
                    .map_err(semantic_class_catalog_error_to_physical)?;
                canonicalization_count = canonicalization_count
                    .checked_add(1)
                    .ok_or(PhysicalExecutionError::StatisticsCountOverflow)?;
                row_classes.push((row, class));
            }
            Ok(())
        })?;
        if !typed {
            for binding in physical.ordered_rows_with_positions() {
                let (row, position) = binding?;
                let value = physical.value_at(column, position)?;
                let class = catalog
                    .retain_value(registry, context, equivalence, &value)
                    .map_err(semantic_class_catalog_error_to_physical)?;
                canonicalization_count = canonicalization_count
                    .checked_add(1)
                    .ok_or(PhysicalExecutionError::StatisticsCountOverflow)?;
                row_classes.push((row, class));
            }
        }
        row_classes.sort_unstable_by_key(|(row, _)| *row);
        if row_classes
            .windows(2)
            .any(|window| window[0].0 == window[1].0)
        {
            return Err(RelQueryError::InconsistentIncrementalDelta.into());
        }
        let mut transient_postings = BTreeMap::<kernel_types::EqClassId, Vec<PhysicalRowId>>::new();
        for (row, class) in &row_classes {
            transient_postings.entry(*class).or_default().push(*row);
        }
        let postings = PersistentOrdMap::from_sorted_unique_owned(
            transient_postings
                .into_iter()
                .map(|(class, rows)| {
                    let rows = PersistentOrdSet::from_sorted_unique(rows)
                        .expect("row IDs were sorted and unique before class partition");
                    (class, rows)
                })
                .collect(),
        )
        .expect("BTreeMap iteration emits unique ordered class IDs");
        let row_classes = PersistentOrdMap::from_sorted_unique_owned(row_classes)
            .expect("duplicate row IDs were rejected before freeze");
        Ok(Self {
            relation: relation_id,
            layout,
            column,
            equivalence,
            compiled,
            row_classes,
            postings,
            canonicalization_count,
        })
    }

    fn remove_rows_deferred_release(
        &mut self,
        delta: &PhysicalRelationDelta,
        releases: &mut Vec<kernel_types::EqClassId>,
    ) -> Result<(), PhysicalExecutionError> {
        if delta.removed.len() >= 128
            && !({
                #[cfg(test)]
                { CONT891_FORCE_LEGACY.with(std::cell::Cell::get) }
                #[cfg(not(test))]
                { false }
            })
        {
            let mut by_row = Vec::with_capacity(delta.removed.len());
            for (row, _) in &delta.removed {
                let class = *self.row_classes.get(row)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                by_row.push((*row, class));
            }
            by_row.sort_unstable_by_key(|(row, _)| *row);
            if by_row.windows(2).any(|w| w[0].0 == w[1].0) {
                return Err(RelQueryError::InconsistentIncrementalDelta.into());
            }
            let mut by_class = by_row.iter().map(|(row, class)| (*class, *row)).collect::<Vec<_>>();
            by_class.sort_unstable();
            let mut groups = Vec::<(kernel_types::EqClassId, Vec<PhysicalRowId>)>::new();
            for (class, row) in by_class {
                if let Some((last_class, rows)) = groups.last_mut() {
                    if *last_class == class {
                        rows.push(row);
                        continue;
                    }
                }
                groups.push((class, vec![row]));
            }
            let changes = by_row.iter().map(|(row, _)| (*row, None)).collect::<Vec<_>>();
            let mut next_rows = self.row_classes.clone();
            if !next_rows.patch_sorted_unique_owned(&changes) {
                return Err(RelQueryError::InconsistentIncrementalDelta.into());
            }
            let mut next_postings = self.postings.clone();
            let valid = next_postings.try_patch_sorted_by(&groups, |_, current, removed| {
                let mut rows = current.cloned()
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                if !rows.remove_sorted_unique(removed) {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
                Ok(if rows.is_empty() { None } else { Some(rows) })
            })?;
            if !valid {
                return Err(RelQueryError::InconsistentIncrementalDelta.into());
            }
            self.row_classes = next_rows;
            self.postings = next_postings;
            releases.extend(by_row.into_iter().map(|(_, class)| class));
            return Ok(());
        }
        for (row, _) in &delta.removed {
            let class = self
                .row_classes
                .remove(row)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let remove_bucket = {
                let rows = self
                    .postings
                    .get_mut(&class)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                if !rows.remove(row) {
                    return Err(RelQueryError::InconsistentIncrementalDelta.into());
                }
                rows.is_empty()
            };
            if remove_bucket {
                self.postings.remove(&class);
            }
            releases.push(class);
        }
        Ok(())
    }

    fn insert_rows(
        &mut self,
        delta: &PhysicalRelationDelta,
        catalog: &mut kernel_semantics::semantic_class_catalog::RevisionSemanticClassCatalog,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        for (row, values) in &delta.inserted {
            let value = values
                .get(self.column)
                .ok_or(RelQueryError::ColumnOutOfBounds)?;
            let class = catalog
                .retain_value(registry, context, self.equivalence, value)
                .map_err(semantic_class_catalog_error_to_physical)?;
            self.canonicalization_count = self
                .canonicalization_count
                .checked_add(1)
                .ok_or(PhysicalExecutionError::StatisticsCountOverflow)?;
            if self.row_classes.insert(*row, class).is_some() {
                return Err(RelQueryError::InconsistentIncrementalDelta.into());
            }
            if let Some(rows) = self.postings.get_mut(&class) {
                rows.insert(*row);
            } else {
                let mut rows = PersistentOrdSet::default();
                rows.insert(*row);
                self.postings.insert(class, rows);
            }
        }
        Ok(())
    }
}

impl PhysicalStore {
    fn semantic_catalog_snapshot(
        &self,
        context: &kernel_schema::SemanticContext,
    ) -> Result<
        kernel_semantics::semantic_class_catalog::RevisionSemanticClassCatalog,
        PhysicalExecutionError,
    > {
        match &self.revision_semantic_catalog {
            Some(catalog) if catalog.revision() == context.revision() => Ok((**catalog).clone()),
            Some(_) => Err(PhysicalExecutionError::SemanticContextTransitionRequiresRebuild),
            None => {
                kernel_semantics::semantic_class_catalog::RevisionSemanticClassCatalog::new(context)
                    .map_err(semantic_class_catalog_error_to_physical)
            }
        }
    }

    fn ensure_revision_semantic_columns_for_binding(
        &mut self,
        binding: &SemanticIndexBinding,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<bool, PhysicalExecutionError> {
        if binding.key_parts.is_empty() {
            return Err(PhysicalExecutionError::PhysicalTypeMismatch);
        }
        let installed = self.installed(binding.relation, binding.layout)?.clone();
        let mut missing = Vec::new();
        for part in &binding.key_parts {
            let key = (
                binding.relation,
                binding.layout.id,
                part.column,
                part.equivalence,
            );
            if !self.revision_semantic_columns.contains_key(&key) {
                missing.push((key, part.column, part.equivalence));
            }
        }
        if missing.is_empty() {
            return Ok(false);
        }
        let mut catalog = self.semantic_catalog_snapshot(context)?;
        let mut columns = self.revision_semantic_columns.clone();
        for (key, column, equivalence) in missing {
            let state = RevisionSemanticEncodedColumn::build(
                binding.relation,
                binding.layout,
                column,
                equivalence,
                &installed,
                &mut catalog,
                context,
                registry,
            )?;
            columns.insert(key, Arc::new(state));
        }
        let catalog = Arc::new(catalog);
        self.revision_semantic_catalog = Some(Arc::clone(&catalog));
        self.revision_semantic_columns = columns;
        self.refresh_semantic_catalog_handles(&catalog);
        Ok(true)
    }

    fn semantic_columns_for_binding(
        &self,
        binding: &SemanticIndexBinding,
    ) -> Option<Vec<Arc<RevisionSemanticEncodedColumn>>> {
        binding
            .key_parts
            .iter()
            .map(|part| {
                self.revision_semantic_columns
                    .get(&(
                        binding.relation,
                        binding.layout.id,
                        part.column,
                        part.equivalence,
                    ))
                    .cloned()
            })
            .collect()
    }

    pub(super) fn revision_semantic_column_distinct(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
        column: usize,
        equivalence: SemanticId,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Option<usize> {
        if self.revision_semantic_catalog.as_ref()?.revision() != context.revision() {
            return None;
        }
        let state =
            self.revision_semantic_columns
                .get(&(relation, layout.id, column, equivalence))?;
        if registry.compile_equivalence(context, equivalence).ok()? != state.compiled {
            return None;
        }
        Some(state.postings.len())
    }

    pub(super) fn revision_semantic_columns_share_authority(
        &self,
        left: (SemanticId, LayoutBinding, usize),
        right: (SemanticId, LayoutBinding, usize),
        equivalence: SemanticId,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> bool {
        if self
            .revision_semantic_catalog
            .as_ref()
            .is_none_or(|catalog| catalog.revision() != context.revision())
        {
            return false;
        }
        let Some(left) =
            self.revision_semantic_columns
                .get(&(left.0, left.1.id, left.2, equivalence))
        else {
            return false;
        };
        let Some(right) =
            self.revision_semantic_columns
                .get(&(right.0, right.1.id, right.2, equivalence))
        else {
            return false;
        };
        let Ok(compiled) = registry.compile_equivalence(context, equivalence) else {
            return false;
        };
        left.equivalence == equivalence
            && right.equivalence == equivalence
            && left.compiled == compiled
            && right.compiled == compiled
    }

    pub(super) fn revision_semantic_class_for_row(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
        column: usize,
        equivalence: SemanticId,
        row: PhysicalRowId,
    ) -> Option<kernel_types::EqClassId> {
        self.revision_semantic_columns
            .get(&(relation, layout.id, column, equivalence))?
            .row_classes
            .get(&row)
            .copied()
    }

    pub(super) fn revision_semantic_rows_for_class(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
        column: usize,
        equivalence: SemanticId,
        class: kernel_types::EqClassId,
    ) -> Option<&PersistentOrdSet<PhysicalRowId>> {
        self.revision_semantic_columns
            .get(&(relation, layout.id, column, equivalence))?
            .postings
            .get(&class)
    }

    pub(super) fn revision_semantic_probe_value(
        &self,
        coordinate: (SemanticId, LayoutBinding, usize),
        equivalence: SemanticId,
        value: &Value,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Option<PersistentOrdSet<PhysicalRowId>>, PhysicalExecutionError> {
        let (relation, layout, column) = coordinate;
        let Some(state) =
            self.revision_semantic_columns
                .get(&(relation, layout.id, column, equivalence))
        else {
            return Ok(None);
        };
        let catalog = self
            .revision_semantic_catalog
            .as_ref()
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        if catalog.revision() != context.revision()
            || state.compiled != registry.compile_equivalence(context, equivalence)?
        {
            return Ok(None);
        }
        let class = catalog
            .lookup_value(registry, context, equivalence, value)
            .map_err(semantic_class_catalog_error_to_physical)?;
        Ok(Some(
            class
                .and_then(|class| state.postings.get(&class).cloned())
                .unwrap_or_default(),
        ))
    }

    fn apply_revision_semantic_columns_delta_deferred_release(
        &mut self,
        relation: SemanticId,
        layout: LayoutBinding,
        delta: &PhysicalRelationDelta,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Vec<kernel_types::EqClassId>, PhysicalExecutionError> {
        let keys = self
            .revision_semantic_columns
            .keys()
            .filter(|(candidate_relation, candidate_layout, _, _)| {
                *candidate_relation == relation && *candidate_layout == layout.id
            })
            .copied()
            .collect::<Vec<_>>();
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        let mut catalog = self.semantic_catalog_snapshot(context)?;
        let mut columns = self.revision_semantic_columns.clone();
        let mut releases = Vec::new();
        for key in keys {
            let state = columns
                .get_mut(&key)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let state = Arc::make_mut(state);
            state.remove_rows_deferred_release(delta, &mut releases)?;
            state.insert_rows(delta, &mut catalog, context, registry)?;
        }
        self.revision_semantic_columns = columns;
        self.revision_semantic_catalog = Some(Arc::new(catalog));
        Ok(releases)
    }

    fn finalize_revision_semantic_releases(
        &mut self,
        releases: Vec<kernel_types::EqClassId>,
    ) -> Result<(), PhysicalExecutionError> {
        let Some(current) = self.revision_semantic_catalog.as_ref() else {
            return if releases.is_empty() {
                Ok(())
            } else {
                Err(RelQueryError::InconsistentIncrementalDelta.into())
            };
        };
        let mut catalog = current.as_ref().clone();
        for class in releases {
            catalog
                .release(class)
                .map_err(semantic_class_catalog_error_to_physical)?;
        }
        let catalog = Arc::new(catalog);
        self.revision_semantic_catalog = Some(Arc::clone(&catalog));
        self.refresh_semantic_catalog_handles(&catalog);
        Ok(())
    }
}

impl PhysicalStore {
    fn refresh_semantic_catalog_handles(
        &mut self,
        catalog: &Arc<kernel_semantics::semantic_class_catalog::RevisionSemanticClassCatalog>,
    ) {
        let observable_bindings = self
            .observable_atom_states
            .keys()
            .cloned()
            .collect::<Vec<_>>();
        for binding in observable_bindings {
            if let Some(state) = self.observable_atom_states.get_mut(&binding) {
                Arc::make_mut(state).refresh_semantic_catalog(Arc::clone(catalog));
            }
        }
        let occurrence_keys = self
            .row_occurrence_atoms
            .keys()
            .copied()
            .collect::<Vec<_>>();
        for key in occurrence_keys {
            if let Some(state) = self.row_occurrence_atoms.get_mut(&key) {
                Arc::make_mut(state).refresh_semantic_catalog(Arc::clone(catalog));
            }
        }
    }

    fn build_catalog_free_observable_atom_state(
        &mut self,
        binding: SemanticIndexBinding,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<MaterializedObservableAtomState, PhysicalExecutionError> {
        self.ensure_revision_semantic_columns_for_binding(&binding, context, registry)?;
        let catalog = self
            .revision_semantic_catalog
            .clone()
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let columns = self
            .semantic_columns_for_binding(&binding)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let relation = self.installed(binding.relation, binding.layout)?;
        MaterializedObservableAtomState::build_from_semantic_columns(
            binding, relation, catalog, &columns, context, registry,
        )
    }

    fn build_catalog_free_observable_atom_state_from_durable(
        &mut self,
        binding: SemanticIndexBinding,
        encoded_keys_by_ordinal: &[Vec<u8>],
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<MaterializedObservableAtomState, PhysicalExecutionError> {
        self.ensure_revision_semantic_columns_for_binding(&binding, context, registry)?;
        let catalog = self
            .revision_semantic_catalog
            .clone()
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let columns = self
            .semantic_columns_for_binding(&binding)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let relation = self.installed(binding.relation, binding.layout)?;
        MaterializedObservableAtomState::build_from_durable_core(
            binding,
            relation,
            encoded_keys_by_ordinal,
            catalog,
            &columns,
            context,
            registry,
        )
    }

    fn remove_semantic_fabric_rows_for_relation(
        &mut self,
        relation: SemanticId,
        layout: LayoutBinding,
        delta: &PhysicalRelationDelta,
    ) -> Result<(), PhysicalExecutionError> {
        let observable_bindings = self
            .observable_atom_states
            .keys()
            .filter(|binding| binding.relation == relation && binding.layout.id == layout.id)
            .cloned()
            .collect::<Vec<_>>();
        for binding in observable_bindings {
            let state = self
                .observable_atom_states
                .get_mut(&binding)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            Arc::make_mut(state).remove_delta_rows(delta)?;
        }
        if let Some(state) = self.row_occurrence_atoms.get_mut(&(relation, layout.id)) {
            Arc::make_mut(state).remove_delta_rows(delta)?;
        }
        Ok(())
    }

    fn insert_semantic_fabric_rows_for_relation(
        &mut self,
        relation: SemanticId,
        layout: LayoutBinding,
        delta: &PhysicalRelationDelta,
    ) -> Result<(), PhysicalExecutionError> {
        let observable_bindings = self
            .observable_atom_states
            .keys()
            .filter(|binding| binding.relation == relation && binding.layout.id == layout.id)
            .cloned()
            .collect::<Vec<_>>();
        for binding in observable_bindings {
            let columns = self
                .semantic_columns_for_binding(&binding)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let state = self
                .observable_atom_states
                .get_mut(&binding)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            Arc::make_mut(state).insert_delta_rows_from_columns(delta, &columns)?;
        }
        if let Some(binding) = self
            .row_occurrence_atoms
            .get(&(relation, layout.id))
            .map(|state| state.binding.clone())
        {
            let columns = self
                .semantic_columns_for_binding(&binding)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let state = self
                .row_occurrence_atoms
                .get_mut(&(relation, layout.id))
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            Arc::make_mut(state).insert_delta_rows_from_columns(delta, &columns)?;
        }
        Ok(())
    }
}


/// Source-native class/encoded-column authority for a future exclusive direct
/// physical root. Imported COW from the authoritative runtime snapshot: no
/// `InstalledRelation`, no second physical payload, and no regenerating IDs.
#[derive(Debug, Clone)]
pub(crate) struct DirectSemanticEncodedAuthority169 {
    catalog: Arc<kernel_semantics::semantic_class_catalog::RevisionSemanticClassCatalog>,
    columns: PersistentOrdMap<
        (SemanticId, LayoutId, usize, SemanticId),
        Arc<RevisionSemanticEncodedColumn>,
    >,
}

impl DirectSemanticEncodedAuthority169 {
    /// Restore encoded class columns from committed canonical keys, without
    /// deriving those keys from every physical row again. Certification below
    /// independently checks every restored key against the direct physical
    /// source before this authority can be published.
    pub(crate) fn from_durable_core193(
        previous: Option<&Self>,
        direct: &crate::DirectRelationSetRoot,
        binding: &SemanticIndexBinding,
        encoded_keys_by_ordinal: &[Vec<u8>],
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, PhysicalExecutionError> {
        let context = direct.semantic_context();
        if binding.key_parts.is_empty() {
            return Err(PhysicalExecutionError::PhysicalTypeMismatch);
        }
        let mut catalog = match previous {
            Some(previous) if previous.catalog.revision() == context.revision() =>
                previous.catalog.as_ref().clone(),
            Some(_) => return Err(PhysicalExecutionError::SemanticContextTransitionRequiresRebuild),
            None => kernel_semantics::semantic_class_catalog::RevisionSemanticClassCatalog::new(context)
                .map_err(semantic_class_catalog_error_to_physical)?,
        };
        let mut columns = previous.map_or_else(PersistentOrdMap::default, |state| state.columns.clone());
        let relation = direct.read_relation_epoch320(binding.relation, binding.layout)?;
        let ids = crate::OrderedPhysicalIdSource::ordered_physical_ids(&relation)
            .collect::<Result<Vec<_>, _>>()?;
        if ids.len() != encoded_keys_by_ordinal.len() {
            return Err(PhysicalExecutionError::PhysicalTypeMismatch);
        }
        let tuples = encoded_keys_by_ordinal.iter().map(|bytes| {
            let keys = kernel_semantics::decode_canonical_eq_key_tuple(bytes)
                .map_err(|_| PhysicalExecutionError::PhysicalTypeMismatch)?;
            if keys.len() != binding.key_parts.len() {
                return Err(PhysicalExecutionError::PhysicalTypeMismatch);
            }
            Ok(keys)
        }).collect::<Result<Vec<_>, PhysicalExecutionError>>()?;
        for (part_index, part) in binding.key_parts.iter().enumerate() {
            let key = (binding.relation, binding.layout.id, part.column, part.equivalence);
            if let Some(existing) = columns.get(&key) {
                for (&id, tuple) in ids.iter().zip(&tuples) {
                    let class = existing.row_classes.get(&id)
                        .ok_or(PhysicalExecutionError::PhysicalTypeMismatch)?;
                    if catalog.class_key(*class) != Some(&tuple[part_index]) {
                        return Err(PhysicalExecutionError::PhysicalTypeMismatch);
                    }
                }
                continue;
            }
            let compiled = registry.compile_equivalence(context, part.equivalence)?;
            let mut row_classes = Vec::with_capacity(ids.len());
            let mut postings = BTreeMap::<kernel_types::EqClassId, Vec<PhysicalRowId>>::new();
            for (&id, tuple) in ids.iter().zip(&tuples) {
                let class = catalog.retain_canonical_key(
                    context, part.equivalence, tuple[part_index].clone(),
                ).map_err(semantic_class_catalog_error_to_physical)?;
                row_classes.push((id, class));
                postings.entry(class).or_default().push(id);
            }
            row_classes.sort_unstable_by_key(|(id, _)| *id);
            let row_classes = PersistentOrdMap::from_sorted_unique_owned(row_classes)
                .ok_or(PhysicalExecutionError::PhysicalTypeMismatch)?;
            let postings = PersistentOrdMap::from_sorted_unique_owned(
                postings.into_iter().map(|(class, mut ids)| {
                    ids.sort_unstable();
                    let ids = PersistentOrdSet::from_sorted_unique(ids)
                        .ok_or(PhysicalExecutionError::PhysicalTypeMismatch)?;
                    Ok((class, ids))
                }).collect::<Result<Vec<_>, PhysicalExecutionError>>()?,
            ).ok_or(PhysicalExecutionError::PhysicalTypeMismatch)?;
            columns.insert(key, Arc::new(RevisionSemanticEncodedColumn {
                relation: binding.relation,
                layout: binding.layout,
                column: part.column,
                equivalence: part.equivalence,
                compiled,
                row_classes,
                postings,
                canonicalization_count: 0,
            }));
        }
        let authority = Self { catalog: Arc::new(catalog), columns };
        authority.certify_direct(direct, context, registry)?;
        Ok(authority)
    }

    /// Create missing encoded columns from the sole direct physical source.
    /// Existing EqClassIds and their reference counts remain authoritative;
    /// no native InstalledRelation or second semantic catalog is constructed.
    pub(crate) fn extend_direct185(
        previous: Option<&Self>,
        direct: &crate::DirectRelationSetRoot,
        binding: &SemanticIndexBinding,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, PhysicalExecutionError> {
        let context = direct.semantic_context();
        let mut catalog = match previous {
            Some(previous) if previous.catalog.revision() == context.revision() =>
                previous.catalog.as_ref().clone(),
            Some(_) => return Err(PhysicalExecutionError::SemanticContextTransitionRequiresRebuild),
            None => kernel_semantics::semantic_class_catalog::RevisionSemanticClassCatalog::new(context)
                .map_err(semantic_class_catalog_error_to_physical)?,
        };
        let mut columns = previous.map_or_else(PersistentOrdMap::default, |state| state.columns.clone());
        let relation = direct.read_relation_epoch320(binding.relation, binding.layout)?;
        for part in &binding.key_parts {
            let key = (binding.relation, binding.layout.id, part.column, part.equivalence);
            if columns.contains_key(&key) { continue; }
            let compiled = registry.compile_equivalence(context, part.equivalence)?;
            let mut row_classes = Vec::new();
            let mut postings = BTreeMap::<kernel_types::EqClassId, Vec<PhysicalRowId>>::new();
            for (id, row) in relation.ordered()? {
                let value = row.get(part.column).ok_or(RelQueryError::ColumnOutOfBounds)?;
                let class = catalog.retain_value(registry, context, part.equivalence, value)
                    .map_err(semantic_class_catalog_error_to_physical)?;
                row_classes.push((id, class));
                postings.entry(class).or_default().push(id);
            }
            row_classes.sort_unstable_by_key(|(id, _)| *id);
            let mut posting_entries = Vec::with_capacity(postings.len());
            for (class, mut ids) in postings {
                ids.sort_unstable();
                let ids = PersistentOrdSet::from_sorted_unique(ids)
                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                posting_entries.push((class, ids));
            }
            let canonicalization_count = row_classes.len();
            let state = RevisionSemanticEncodedColumn {
                relation: binding.relation,
                layout: binding.layout,
                column: part.column,
                equivalence: part.equivalence,
                compiled,
                row_classes: PersistentOrdMap::from_sorted_unique_owned(row_classes)
                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?,
                postings: PersistentOrdMap::from_sorted_unique_owned(posting_entries)
                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?,
                canonicalization_count,
            };
            columns.insert(key, Arc::new(state));
        }
        let result = Self { catalog: Arc::new(catalog), columns };
        result.certify_direct(direct, context, registry)?;
        Ok(result)
    }

    pub(crate) fn import(
        native: &PhysicalStore,
        direct: &crate::DirectRelationSetRoot,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Option<Self>, PhysicalExecutionError> {
        let Some(catalog) = &native.revision_semantic_catalog else {
            return if native.revision_semantic_columns.is_empty() {
                Ok(None)
            } else {
                Err(PhysicalExecutionError::InvalidRevisionTransition)
            };
        };
        let imported = Self {
            catalog: Arc::clone(catalog),
            columns: native.revision_semantic_columns.clone(),
        };
        imported.certify_direct(direct, context, registry)?;
        Ok(Some(imported))
    }

    pub(crate) fn certify_direct(
        &self,
        direct: &crate::DirectRelationSetRoot,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        if self.catalog.revision() != context.revision() || direct.semantic_context() != context {
            return Err(PhysicalExecutionError::SemanticContextTransitionRequiresRebuild);
        }
        for (&(relation, layout, column, equivalence), encoded) in &self.columns {
            if encoded.relation != relation || encoded.layout.id != layout
                || encoded.column != column || encoded.equivalence != equivalence
                || encoded.compiled != registry.compile_equivalence(context, equivalence)?
            {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
            let physical = direct.read_relation_epoch320(relation, encoded.layout)?;
            let ordered = physical.ordered()?;
            if ordered.len() != encoded.row_classes.len() {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
            let mut expected_postings = BTreeMap::<kernel_types::EqClassId, PersistentOrdSet<PhysicalRowId>>::new();
            for (id, row) in ordered {
                let class = *encoded.row_classes.get(&id)
                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                let key = encoded.compiled.canonical_key(
                    row.get(column).ok_or(RelQueryError::ColumnOutOfBounds)?,
                )?;
                if self.catalog.class_key(class) != Some(&key) {
                    return Err(PhysicalExecutionError::InvalidRevisionTransition);
                }
                expected_postings.entry(class).or_default().insert(id);
            }
            if expected_postings.len() != encoded.postings.len() || expected_postings.iter()
                .any(|(class, ids)| encoded.postings.get(class) != Some(ids))
            {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
        }
        Ok(())
    }

    /// Apply source-certified generational physical deltas to the *same* class
    /// catalog and encoded-column identity; all class releases are deferred
    /// until every inserted value has retained its successor class ID.
    pub(crate) fn advance(
        &self,
        changes: &BTreeMap<SemanticId, PhysicalRelationDelta>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, PhysicalExecutionError> {
        let mut catalog = self.catalog.as_ref().clone();
        if catalog.revision() != context.revision() {
            return Err(PhysicalExecutionError::SemanticContextTransitionRequiresRebuild);
        }
        let mut columns = self.columns.clone();
        let mut releases = Vec::new();
        for (key, _state) in &self.columns {
            let Some(delta) = changes.get(&key.0) else { continue; };
            if delta.removed.is_empty() && delta.inserted.is_empty() { continue; }
            let state = Arc::make_mut(columns.get_mut(key)
                .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?);
            state.remove_rows_deferred_release(delta, &mut releases)?;
            state.insert_rows(delta, &mut catalog, context, registry)?;
        }
        for class in releases {
            catalog.release(class).map_err(semantic_class_catalog_error_to_physical)?;
        }
        Ok(Self { catalog: Arc::new(catalog), columns })
    }

    pub(crate) fn class_for_row(
        &self,
        relation: SemanticId, layout: LayoutBinding, column: usize,
        equivalence: SemanticId, row: PhysicalRowId,
    ) -> Option<kernel_types::EqClassId> {
        self.columns.get(&(relation, layout.id, column, equivalence))?
            .row_classes.get(&row).copied()
    }

    /// Construct the existing native SAMF fabric from the accepted encoded
    /// EqClassId columns and the direct physical order; no parallel catalog.
    pub(crate) fn observable_state170(
        &self,
        binding: SemanticIndexBinding,
        relation: &crate::direct_relation_root::RootRelativeRelationRead313<'_>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<MaterializedObservableAtomState, PhysicalExecutionError> {
        relation.admit_binding(binding.relation, binding.layout)?;
        let columns = binding.key_parts.iter().map(|part| {
            self.columns.get(&(binding.relation, binding.layout.id, part.column, part.equivalence))
                .cloned().ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)
        }).collect::<Result<Vec<_>, _>>()?;
        MaterializedObservableAtomState::build_from_semantic_columns(
            binding, relation, Arc::clone(&self.catalog), &columns, context, registry,
        )
    }

    fn observable_columns170(
        &self,
        binding: &SemanticIndexBinding,
    ) -> Result<Vec<Arc<RevisionSemanticEncodedColumn>>, PhysicalExecutionError> {
        binding.key_parts.iter().map(|part| {
            self.columns.get(&(binding.relation, binding.layout.id, part.column, part.equivalence))
                .cloned().ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)
        }).collect()
    }

    fn catalog170(&self) -> &Arc<kernel_semantics::semantic_class_catalog::RevisionSemanticClassCatalog> {
        &self.catalog
    }

    pub(crate) fn columns_len(&self) -> usize { self.columns.len() }
    pub(crate) fn has_relation(&self, relation: SemanticId) -> bool {
        self.columns.keys().any(|key| key.0 == relation)
    }
}

impl PhysicalStore {
    #[cfg(test)]
    pub(crate) fn cont169_install_native_encoded_for_test(
        &mut self, binding: &SemanticIndexBinding,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        self.ensure_revision_semantic_columns_for_binding(binding, context, registry)?;
        Ok(())
    }
}

#[cfg(test)]
mod cont890_semantic_batch_tests {
    use super::*;
    use kernel_schema::{Schema, SemanticContext, SemanticEnvironment};
    use kernel_semantics::EquivalenceModule;
    use kernel_types::{SchemaRevisionId, SemanticEnvId};

    #[test]
    fn batch_removal_matches_independent_legacy_with_bag_and_aba() {
        let relation = SemanticId::new(89_000);
        let equivalence = SemanticId::new(89_001);
        let mut registry = kernel_semantics::SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(89_002));
        environment.pin_module(equivalence, digest);
        let context = SemanticContext {
            schema: Schema::new(SchemaRevisionId::new(89_002)),
            environment,
        };
        let compiled = registry.compile_equivalence(&context, equivalence).unwrap();
        for distinct in [32_u128, 8192_u128] {
            let rows = (0..8192_usize)
                .map(|slot| {
                    (PhysicalRowId { slot, generation: (slot % 3) as u64 },
                     kernel_types::EqClassId::new((slot as u128 % distinct) + 1))
                })
                .collect::<Vec<_>>();
            let mut groups = BTreeMap::<kernel_types::EqClassId, Vec<PhysicalRowId>>::new();
            for &(id, class) in &rows {
                groups.entry(class).or_default().push(id);
            }
            let state = RevisionSemanticEncodedColumn {
                relation,
                layout: LayoutBinding::RECOVERY_ROW_STORE,
                column: 0,
                equivalence,
                compiled: compiled.clone(),
                row_classes: PersistentOrdMap::from_sorted_unique_owned(rows.clone()).unwrap(),
                postings: PersistentOrdMap::from_sorted_unique_owned(
                    groups.into_iter().map(|(class, members)| {
                        (class, PersistentOrdSet::from_sorted_unique(members).unwrap())
                    }).collect(),
                ).unwrap(),
                canonicalization_count: rows.len(),
            };
            let pinned = state.clone();
            let removed = (0..1024_usize)
                .map(|i| (rows[(i * 4093 + 17) % rows.len()].0, vec![Value::I64(0)]))
                .collect::<Vec<_>>();
            let delta = PhysicalRelationDelta { removed, inserted: Vec::new() };
            let mut actual = state.clone();
            let mut releases = Vec::new();
            actual.remove_rows_deferred_release(&delta, &mut releases).unwrap();
            let mut expected = state.clone();
            let mut old_releases = Vec::new();
            for (id, _) in &delta.removed {
                let class = expected.row_classes.remove(id).unwrap();
                let members = expected.postings.get_mut(&class).unwrap();
                assert!(members.remove(id));
                if members.is_empty() { expected.postings.remove(&class); }
                old_releases.push(class);
            }
            assert_eq!(actual, expected);
            assert_eq!(releases.len(), old_releases.len());
            releases.sort_unstable();
            old_releases.sort_unstable();
            assert_eq!(releases, old_releases);
            assert_eq!(state, pinned);

            let mut bad = delta.clone();
            bad.removed[0].0.generation += 100;
            let mut invalid = state.clone();
            let mut invalid_releases = Vec::new();
            assert!(invalid.remove_rows_deferred_release(&bad, &mut invalid_releases).is_err());
            assert_eq!(invalid, state);
            assert!(invalid_releases.is_empty());

            let mut duplicate = delta.clone();
            duplicate.removed[1] = duplicate.removed[0].clone();
            let mut invalid = state.clone();
            let mut invalid_releases = Vec::new();
            assert!(invalid.remove_rows_deferred_release(&duplicate, &mut invalid_releases).is_err());
            if distinct == 32 {
                assert_eq!(invalid, state);
                assert!(invalid_releases.is_empty());
            }
        }
    }
}

#[cfg(test)]
mod cont891_public_store_comparison {
    use super::*;
    use kernel_schema::{RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment, TypeExpr};
    use kernel_semantics::{EquivalenceModule, SemanticRegistry};
    use kernel_types::{SchemaRevisionId, SemanticEnvId};

    fn setup(rows: usize, classes: usize, warm: bool) -> (PhysicalStore, SemanticContext, SemanticRegistry, SemanticId, LayoutBinding, RelationDelta) {
        let relation = SemanticId::new(891_001);
        let equivalence = SemanticId::new(891_002);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(891_003));
        environment.pin_module(equivalence, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(891_003));
        schema.define_relation(RelationDef {
            id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::I64)],
            semantics: RelationSemantics::Bag { column_equivalences: vec![equivalence] },
        }).unwrap();
        let context = SemanticContext { schema, environment };
        let layout = LayoutBinding { id: crate::LayoutId(891_004), family: crate::LayoutFamily::Columnar };
        let mut store = PhysicalStore::default();
        let values = (0..rows).map(|i| (i % classes) as i64).collect::<Vec<_>>();
        store.install(relation, layout, crate::NativeRelation::typed_columnar(vec![crate::NativeColumn::I64(values.into())]).unwrap()).unwrap();
        let binding = crate::SemanticIndexBinding::single(relation, layout, 0, equivalence);
        store.cont169_install_native_encoded_for_test(&binding, &context, &registry).unwrap();
        let result_type = crate::RelExpr::Scan(relation).typecheck(&context, &registry).unwrap();
        if warm {
            let warm_delta = RelationDelta {
                removed: vec![vec![Value::I64(0)]],
                inserted: vec![vec![Value::I64(0)]],
                result_type: result_type.clone(),
            };
            store.apply_relation_delta(relation, layout, &warm_delta, &context, &registry).unwrap();
        }
        let removed = (0..(rows / 8)).map(|i| vec![Value::I64((i % classes) as i64)]).collect();
        let delta = RelationDelta { removed, inserted: Vec::new(), result_type };
        (store, context, registry, relation, layout, delta)
    }

    #[test]
    fn public_physical_store_batch_matches_original_full_transition() {
        for classes in [32_usize, 8192] {
            for warm in [false, true] {
                let (original, context, registry, relation, layout, delta) = setup(8192, classes, warm);
                let pinned = original.clone();
                let mut legacy = original.clone();
                CONT891_FORCE_LEGACY.with(|x| x.set(true));
                let old_result = legacy.apply_relation_delta(relation, layout, &delta, &context, &registry);
                CONT891_FORCE_LEGACY.with(|x| x.set(false));
                old_result.unwrap();
                let mut optimized = original.clone();
                optimized.apply_relation_delta(relation, layout, &delta, &context, &registry).unwrap();
                assert_eq!(optimized, legacy, "classes={classes} warm={warm}");
                assert_eq!(original, pinned);
                let remaining = optimized.installed(relation, layout).unwrap();
                assert_eq!(remaining.row_ids.len(), 8192 - 1024);
            }
        }
    }

    #[test]
    fn cont895_reinstall_compatible_registered_observable_preserves_fabric() {
        for classes in [32_usize, 2048_usize] {
            let (mut source, context, registry, relation, layout, delta) =
                setup(2048, classes, true);
            let binding = crate::SemanticIndexBinding::single(
                relation, layout, 0, SemanticId::new(891_002),
            );
            source.install_observable_atom_state(binding.clone(), &context, &registry).unwrap();
            let old = Arc::clone(source.observable_atom_states.get(&binding).unwrap());
            let pinned = source.clone();
            let epoch = source.transition_epoch;
            source.install_observable_atom_state(binding.clone(), &context, &registry).unwrap();
            assert!(Arc::ptr_eq(source.observable_atom_states.get(&binding).unwrap(), &old));
            assert_eq!(source.transition_epoch, epoch + 1);
            assert_eq!(source.observable_atom_state(&binding), pinned.observable_atom_state(&binding));
            assert_eq!(source.installed(relation, layout).unwrap(), pinned.installed(relation, layout).unwrap());
            assert_eq!(source.revision_semantic_catalog, pinned.revision_semantic_catalog);
            assert_eq!(source.revision_semantic_columns, pinned.revision_semantic_columns);
            let mut after = source.clone();
            after.apply_relation_delta(relation, layout, &delta, &context, &registry).unwrap();
            assert_eq!(after.installed(relation, layout).unwrap().row_ids.len(), 2048 - 256);
            assert_eq!(source.observable_atom_state(&binding), pinned.observable_atom_state(&binding));
            let mut invalid = after.clone();
            let mut bad = delta.clone();
            bad.removed[0] = vec![Value::I64(-42)];
            assert!(invalid.apply_relation_delta(relation, layout, &bad, &context, &registry).is_err());
            assert_eq!(invalid, after);
        }
    }

    #[test]
    fn cont895_registered_reinstall_does_not_promote_private_directory() {
        let (mut source, context, registry, relation, layout, _) = setup(2048, 32, true);
        let binding = crate::SemanticIndexBinding::single(relation, layout, 0, SemanticId::new(891_002));
        let private = Arc::clone(source.row_occurrence_atoms.get(&(relation, layout.id)).unwrap());
        source.install_observable_atom_state(binding.clone(), &context, &registry).unwrap();
        assert!(!Arc::ptr_eq(source.observable_atom_states.get(&binding).unwrap(), &private));
        assert!(source.row_occurrence_atoms.contains_key(&(relation, layout.id)));
        let old_public = Arc::clone(source.observable_atom_states.get(&binding).unwrap());
        source.install_observable_atom_state(binding.clone(), &context, &registry).unwrap();
        assert!(Arc::ptr_eq(source.observable_atom_states.get(&binding).unwrap(), &old_public));
        assert!(source.row_occurrence_atoms.contains_key(&(relation, layout.id)));
    }

    #[test]
    #[ignore = "CONT895 isolated registered observable re-install A/B; CFMD_CONT895_ROWS/CLASSES/REPS/VARIANT"]
    fn bench_cont895_registered_reinstallation() {
        let rows: usize = std::env::var("CFMD_CONT895_ROWS").unwrap_or_else(|_| "8192".into()).parse().unwrap();
        let classes: usize = std::env::var("CFMD_CONT895_CLASSES").unwrap_or_else(|_| "32".into()).parse().unwrap();
        let reps: usize = std::env::var("CFMD_CONT895_REPS").unwrap_or_else(|_| "9".into()).parse().unwrap();
        let variant = std::env::var("CFMD_CONT895_VARIANT").unwrap_or_else(|_| "reused".into());
        assert!(variant == "reused" || variant == "legacy");
        let (mut source, context, registry, relation, layout, delta) = setup(rows, classes, true);
        let binding = crate::SemanticIndexBinding::single(relation, layout, 0, SemanticId::new(891_002));
        source.install_observable_atom_state(binding.clone(), &context, &registry).unwrap();
        let pinned = source.clone();
        let mut register_ns = Vec::new();
        let mut delta_ns = Vec::new();
        for i in 0..reps + 2 {
            let mut candidate = source.clone();
            let start = std::time::Instant::now();
            if variant == "legacy" {
                let state = candidate.build_catalog_free_observable_atom_state(binding.clone(), &context, &registry).unwrap();
                let next_epoch = candidate.transition_epoch.checked_add(1).unwrap();
                candidate.advisor_managed_artifacts_mut().remove(&UnifiedArtifactId::semantic_observable(binding.clone()));
                candidate.observable_atom_states_mut_internal().insert(binding.clone(), Arc::new(state));
                candidate.transition_epoch = next_epoch;
                candidate.state_identity = Arc::new(());
            } else {
                candidate.install_observable_atom_state(binding.clone(), &context, &registry).unwrap();
            }
            let register_time = start.elapsed().as_nanos();
            let start_delta = std::time::Instant::now();
            candidate.apply_relation_delta(relation, layout, &delta, &context, &registry).unwrap();
            let delta_time = start_delta.elapsed().as_nanos();
            assert_eq!(candidate.installed(relation, layout).unwrap().row_ids.len(), rows - rows / 8);
            assert_eq!(source, pinned);
            if i >= 2 { register_ns.push(register_time); delta_ns.push(delta_time); }
        }
        println!("CONT895_BENCH variant={variant} rows={rows} classes={classes} register_ns={register_ns:?} delta_ns={delta_ns:?}");
    }

    #[test]
    fn cont894_exact_full_row_observable_reuses_existing_occurrence_fabric() {
        for classes in [32_usize, 2048_usize] {
            let (mut source, context, registry, relation, layout, delta) =
                setup(2048, classes, false);
            let binding = crate::SemanticIndexBinding::single(
                relation, layout, 0, SemanticId::new(891_002),
            );
            source.install_observable_atom_state(binding.clone(), &context, &registry).unwrap();
            assert!(!source.row_occurrence_atoms.contains_key(&(relation, layout.id)));
            let pinned = source.clone();
            let mut reference = source.clone();
            let state = reference.build_catalog_free_observable_atom_state(
                binding.clone(), &context, &registry,
            ).unwrap();
            reference.row_occurrence_atoms_mut().insert((relation, layout.id), Arc::new(state));
            reference.apply_relation_delta(relation, layout, &delta, &context, &registry).unwrap();
            let mut reused = source.clone();
            reused.apply_relation_delta(relation, layout, &delta, &context, &registry).unwrap();
            assert_eq!(source, pinned);
            assert!(!reused.row_occurrence_atoms.contains_key(&(relation, layout.id)));
            assert_eq!(reused.installed(relation, layout).unwrap(), reference.installed(relation, layout).unwrap());
            assert_eq!(reused.observable_atom_state(&binding), reference.observable_atom_state(&binding));
            assert_eq!(reused.revision_semantic_catalog, reference.revision_semantic_catalog);
            assert_eq!(reused.revision_semantic_columns, reference.revision_semantic_columns);
            let mut invalid = reused.clone();
            let mut invalid_delta = delta.clone();
            invalid_delta.removed[0] = vec![Value::I64(-1)];
            assert!(invalid.apply_relation_delta(relation, layout, &invalid_delta, &context, &registry).is_err());
            assert_eq!(invalid, reused);
        }
    }

    #[test]
    fn cont894_partial_registered_projection_keeps_full_occurrence_directory() {
        let relation = SemanticId::new(894_001);
        let equivalence = SemanticId::new(894_002);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(894_003));
        environment.pin_module(equivalence, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(894_003));
        schema.define_relation(RelationDef {
            id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::I64); 2],
            semantics: RelationSemantics::Bag { column_equivalences: vec![equivalence; 2] },
        }).unwrap();
        let context = SemanticContext { schema, environment };
        let layout = LayoutBinding { id: crate::LayoutId(894_004), family: crate::LayoutFamily::Columnar };
        let mut store = PhysicalStore::default();
        store.install(relation, layout, crate::NativeRelation::typed_columnar(vec![
            crate::NativeColumn::I64((0..512).map(|i| (i%16) as i64).collect::<Vec<_>>().into()),
            crate::NativeColumn::I64((0..512).map(|i| (i%23) as i64).collect::<Vec<_>>().into()),
        ]).unwrap()).unwrap();
        let partial = crate::SemanticIndexBinding::single(relation, layout, 0, equivalence);
        store.install_observable_atom_state(partial.clone(), &context, &registry).unwrap();
        let pinned = store.clone();
        let result_type = crate::RelExpr::Scan(relation).typecheck(&context, &registry).unwrap();
        let delta = RelationDelta {
            removed: (0..64).map(|i| vec![Value::I64((i%16) as i64), Value::I64((i%23) as i64)]).collect(),
            inserted: Vec::new(), result_type,
        };
        store.apply_relation_delta(relation, layout, &delta, &context, &registry).unwrap();
        assert_eq!(store.installed(relation, layout).unwrap().row_ids.len(), 448);
        assert_eq!(store.row_occurrence_atoms.get(&(relation, layout.id)).unwrap().row_count(), 448);
        assert_eq!(store.observable_atom_state(&partial).unwrap().row_count(), 448);
        assert_eq!(pinned.installed(relation, layout).unwrap().row_ids.len(), 512);
    }

    #[test]
    #[ignore = "CONT894 measured full PhysicalStore A/B; CFMD_CONT894_ROWS/CLASSES/REPS"]
    fn bench_cont894_registered_full_row_occurrence_reuse() {
        let rows: usize = std::env::var("CFMD_CONT894_ROWS").unwrap_or_else(|_| "8192".into()).parse().unwrap();
        let classes: usize = std::env::var("CFMD_CONT894_CLASSES").unwrap_or_else(|_| "32".into()).parse().unwrap();
        let reps: usize = std::env::var("CFMD_CONT894_REPS").unwrap_or_else(|_| "11".into()).parse().unwrap();
        let (mut original, context, registry, relation, layout, delta) = setup(rows, classes, false);
        let binding = crate::SemanticIndexBinding::single(relation, layout, 0, SemanticId::new(891_002));
        original.install_observable_atom_state(binding.clone(), &context, &registry).unwrap();
        let pinned = original.clone();
        let mut results = Vec::new();
        for i in 0..reps+2 {
            let mut candidate = original.clone();
            let started = std::time::Instant::now();
            candidate.apply_relation_delta(relation, layout, &delta, &context, &registry).unwrap();
            let ns = started.elapsed().as_nanos();
            assert_eq!(candidate.installed(relation, layout).unwrap().row_ids.len(), rows - rows/8);
            assert_eq!(original, pinned);
            if i>=2 { results.push(ns); }
        }
        println!("CONT894_BENCH rows={rows} classes={classes} ns={results:?}");
    }

    #[test]
    #[ignore = "explicit isolated release A/B; CFMD_CONT891_VARIANT=legacy|batch; CFMD_CONT891_ROWS and CFMD_CONT891_CLASSES"]
    fn bench_cont891_public_physical_store_real_delta() {
        let variant = std::env::var("CFMD_CONT891_VARIANT").unwrap_or_else(|_| "batch".to_string());
        assert!(variant == "batch" || variant == "legacy");
        let classes: usize = std::env::var("CFMD_CONT891_CLASSES").unwrap_or_else(|_| "32".to_string()).parse().unwrap();
        let rows: usize = std::env::var("CFMD_CONT891_ROWS").unwrap_or_else(|_| "8192".to_string()).parse().unwrap();
        let warm = std::env::var("CFMD_CONT891_WARM").unwrap_or_else(|_| "1".to_string()) == "1";
        let reps: usize = std::env::var("CFMD_CONT891_REPS").unwrap_or_else(|_| "6".to_string()).parse().unwrap();
        let (original, context, registry, relation, layout, delta) = setup(rows, classes, warm);
        let pinned = original.clone();
        let mut timings = Vec::new();
        for i in 0..reps+2 {
            let mut candidate = original.clone();
            CONT891_FORCE_LEGACY.with(|x| x.set(variant == "legacy"));
            let start = std::time::Instant::now();
            let result = candidate.apply_relation_delta(relation, layout, &delta, &context, &registry);
            let elapsed = start.elapsed();
            CONT891_FORCE_LEGACY.with(|x| x.set(false));
            result.unwrap();
            assert_eq!(candidate.installed(relation, layout).unwrap().row_ids.len(), rows - rows/8);
            assert_eq!(original, pinned);
            if i>=2 { timings.push(elapsed.as_nanos()); }
        }
        println!("CONT891_BENCH variant={variant} rows={rows} classes={classes} warm={warm} ns={timings:?}");
    }
}
