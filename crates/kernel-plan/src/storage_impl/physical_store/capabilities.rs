enum SemanticJointMassCapability<'a> {
    Fiber(SemanticFiberCapability<'a>),
    Quotient(&'a MaterializedSemanticQuotientFactorState),
}

impl SemanticJointMassCapability<'_> {
    fn visit(
        &self,
        scratch: &mut Vec<kernel_semantics::CanonicalEqKey>,
        visitor: &mut impl FnMut(&[kernel_semantics::CanonicalEqKey], usize),
    ) -> Result<(), PhysicalExecutionError> {
        match self {
            Self::Fiber(capability) => capability.0.visit_joint_masses(scratch, visitor),
            Self::Quotient(state) => {
                state.visit_joint_masses(visitor);
                Ok(())
            }
        }
    }
}

impl PhysicalStore {
    /// Fail closed when a live native artifact family cannot yet be represented
    /// by DirectRelationSetRoot. Derived dependency maps are rebuildable caches,
    /// but semantic catalogs/observable fabrics/encoded columns are live
    /// authoritative native state and cannot be silently discarded.
    pub(crate) fn direct_admission_inventory168(
        &self,
    ) -> Result<PersistentOrdSet<UnifiedArtifactId>, PhysicalExecutionError> {
        for item in &self.advisor_managed_artifacts {
            let installed = match item {
                UnifiedArtifactId::I64Index(binding) => self.i64_indexes.contains_key(binding),
                UnifiedArtifactId::SemanticFiber { binding, profile } => match profile {
                    SemanticFiberProfile::Cardinality => self.semantic_statistics.contains_key(binding),
                    SemanticFiberProfile::Quotient => self.semantic_quotient_factors.contains_key(binding),
                    SemanticFiberProfile::Observable => self.observable_atom_states.contains_key(binding),
                },
                UnifiedArtifactId::SemanticQuotientSupport(binding) => self.semantic_quotient_supports.contains_key(binding),
            };
            if !installed {
                return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
            }
        }
        Ok(self.advisor_managed_artifacts.clone())
    }

    #[cfg(test)]
    pub(crate) fn cont168_mark_native_managed_for_test(
        &mut self,
        artifact: UnifiedArtifactId,
    ) {
        self.advisor_managed_artifacts.insert(artifact);
    }

    #[cfg(test)]
    pub(crate) fn cont172_install_native_qcn_for_test(
        &mut self,
        binding: SemanticQuotientSupportBinding,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<bool, PhysicalExecutionError> {
        self.materialize_semantic_quotient_support(&std::collections::BTreeSet::new(),
            binding, context, registry)
    }

    /// Native QCN source bindings and exact semantic fixed-point parity.
    pub(crate) fn direct_quotient_support_bindings172(&self) -> Vec<SemanticQuotientSupportBinding> {
        self.semantic_quotient_supports.keys().cloned().collect()
    }

    pub(crate) fn certify_direct_quotient_support172(
        &self, binding: &SemanticQuotientSupportBinding,
        direct: &crate::DirectRelationSetRoot,
    ) -> Result<(), PhysicalExecutionError> {
        let native = self.semantic_quotient_supports.get(binding)
            .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
        let imported = direct.quotient_support_state172(binding)
            .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
        if native.as_ref() != imported {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        }
        Ok(())
    }

    /// Internal row-occurrence SAMF is not advisor managed but is a real
    /// physical dependency. Transfer it without collapsing it into the public
    /// observable bindings.
    pub(crate) fn direct_row_occurrence_bindings171(&self) -> Vec<SemanticIndexBinding> {
        self.row_occurrence_atoms.values().map(|state| state.binding.clone()).collect()
    }

    pub(crate) fn certify_direct_row_occurrence171(
        &self, binding: &SemanticIndexBinding,
        direct: &crate::DirectRelationSetRoot,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        let native = self.row_occurrence_atoms.get(&(binding.relation, binding.layout.id))
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        let candidate = direct.row_occurrence_state171(binding.relation, binding.layout.id)
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        if native.binding != *binding || candidate.binding != *binding
            || !native.compatible_with(context, registry)?
            || !candidate.compatible_with(context, registry)?
            || !native.semantically_equal170(candidate,
                direct.read_relation_epoch320(binding.relation, binding.layout)?
                    .ordered()?.into_iter().map(|(id, _)| id),
            ) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        Ok(())
    }

    /// SAMF bindings of the sole native source; transferred into the SAME direct
    /// semantic-class catalog, never rebuilt with a new EqClassId namespace.
    pub(crate) fn direct_observable_bindings170(&self) -> Vec<SemanticIndexBinding> {
        self.observable_atom_states.keys().cloned().collect()
    }

    /// Certify complete native/direct atom identity and physical row mapping.
    pub(crate) fn certify_direct_observable170(
        &self,
        binding: &SemanticIndexBinding,
        direct: &crate::DirectRelationSetRoot,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        let native = self.observable_atom_states.get(binding)
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        let candidate = direct.observable_state170(binding)
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        if !native.compatible_with(context, registry)?
            || !candidate.compatible_with(context, registry)?
            || !native.semantically_equal170(
                candidate,
                direct.read_relation_epoch320(binding.relation, binding.layout)?
                    .ordered()?.into_iter().map(|(id, _)| id),
            )
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        Ok(())
    }

    /// Exact set of installed native I64 index identities required when moving
    /// a physical owner to direct, rather than silently discarding indexes.
    pub(crate) fn direct_i64_index_bindings165(&self) -> Vec<I64IndexBinding> {
        self.i64_indexes.keys().copied().collect()
    }

    #[cfg(test)]
    pub(crate) fn cont166_install_native_quotient_for_test(
        &mut self, binding: SemanticIndexBinding,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        let state = MaterializedSemanticQuotientFactorState::build(
            binding.clone(), self, context, registry,
        )?;
        self.semantic_quotient_factors_mut().insert(binding, Arc::new(state));
        Ok(())
    }

    /// Installed quotient-factor bindings transferred to the exclusive direct owner.
    pub(crate) fn direct_quotient_factor_bindings166(&self) -> Vec<SemanticIndexBinding> {
        self.semantic_quotient_factors.keys().cloned().collect()
    }

    /// Exact list of independently retained cardinality-only authorities.
    pub(crate) fn direct_semantic_statistics_bindings167(&self) -> Vec<SemanticIndexBinding> {
        self.semantic_statistics.keys().cloned().collect()
    }

    /// Source-native full Γ multiplicity parity; aggregate counts alone are not
    /// sufficient to certify transfer of a semantic statistics owner.
    pub(crate) fn certify_direct_statistics167(
        &self,
        binding: &SemanticIndexBinding,
        direct: &crate::DirectRelationSetRoot,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        let native = self.semantic_statistics.get(binding)
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        if !native.compatible_with(context, registry)?
            || direct.semantic_statistics167(binding, registry)? != native.snapshot()
            || direct.statistics_masses167(binding, registry)? != native.canonical_masses167()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        Ok(())
    }

    /// Verify the complete retained quotient-factor cardinality and canonical
    /// key for every live physical ID, independently of direct construction.
    pub(crate) fn certify_direct_quotient_factor166(
        &self,
        binding: &SemanticIndexBinding,
        direct: &crate::DirectRelationSetRoot,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        let native = self.semantic_quotient_factors.get(binding)
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        let direct_root = direct.read_relation_epoch320(binding.relation, binding.layout)?;
        if !native.compatible_with(context, registry)? {
            return Err(PhysicalExecutionError::SemanticContextTransitionRequiresRebuild);
        }
        let physical = direct_root.ordered()?;
        let expected = native.statistics_snapshot();
        if direct.quotient_statistics166(binding, registry)? != expected
            || physical.len() != native.row_count()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        // Verify all key tuples (including multi-column), not only single-key
        // probes or aggregated counts which can mask row-to-ID permutations.
        let mut native_keys = std::collections::BTreeMap::new();
        native.visit_joint_masses(&mut |key, mass| {
            native_keys.insert(key.to_vec(), mass);
        });
        let mut direct_keys = std::collections::BTreeMap::new();
        direct.visit_quotient_masses166(binding, registry, &mut |key, mass| {
            direct_keys.insert(key.to_vec(), mass);
        })?;
        if native_keys != direct_keys {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        for (id, row) in physical {
            // A direct physical row must be canonicalized by the same compiled
            // source equivalences as its native retained per-row key.
            if direct.quotient_row_key166(binding, id, registry)?.as_deref()
                != native.full_key_for(id)
            {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
            let _ = row;
        }
        Ok(())
    }

    /// Independent key/probe equality gate for one imported direct index.
    /// The backing `InstalledRelation` is not retained by the direct owner.
    pub(crate) fn certify_direct_i64_index165(
        &self,
        binding: I64IndexBinding,
        direct: &crate::DirectRelationSetRoot,
    ) -> Result<(), PhysicalExecutionError> {
        let state = self.i64_indexes.get(&binding).ok_or(
            PhysicalExecutionError::InvalidRevisionTransition,
        )?;
        if direct.relation(binding.relation).is_none()
            || direct.read_relation_epoch320(binding.relation, binding.layout).is_err()
            || state.row_count() != direct.relation(binding.relation).unwrap().ordered()?.len()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        for (key, bucket) in &state.buckets {
            let expected = bucket.into_iter().copied().collect::<Vec<_>>();
            if direct.probe_i64(binding, *key)? != expected {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
        }
        Ok(())
    }
    /// Ephemeral exact sparse physical snapshot for exclusive direct cut-over.
    /// No mirror is retained in PhysicalStore or the published RuntimeRevisionBundle.
    pub(crate) fn direct_physical_image160(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
    ) -> Result<crate::rnd_cont62_chunk_authority::ChunkAuthority62, PhysicalExecutionError> {
        crate::rnd_cont62_chunk_authority::ChunkAuthority62::from_installed_relation160(
            self.installed(relation, layout)?
        )
    }

    /// Returns exact `(handle, row)` bindings in authoritative logical scan order.
    /// This is the bootstrap contract consumed by maintained `Scan` leaves.
    pub fn logical_rows_with_handles(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
    ) -> Result<Vec<(PhysicalRowId, kernel_query::Row)>, PhysicalExecutionError> {
        let installed = self.installed(relation, layout)?;
        installed
            .ordered_rows_with_positions()
            .map(|binding| {
                let (id, position) = binding?;
                Ok((id, materialize_native_row(&installed.data, position)?))
            })
            .collect()
    }

    /// Returns live row handles in the relation's logical scan order.
    pub fn logical_row_handles(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
    ) -> Result<Vec<PhysicalRowId>, PhysicalExecutionError> {
        let installed = self.installed(relation, layout)?;
        // CONT28: API publishes physical IDs; avoid requiring a dense
        // position-map in the underlying authoritative layout.
        installed.ordered_physical_ids().collect()
    }

    fn i64_index(&self, index: I64IndexBinding) -> Option<&MaterializedI64IndexState> {
        self.i64_indexes.get(&index).map(Arc::as_ref)
    }

    pub(super) fn i64_index_capability(
        &self,
        index: I64IndexBinding,
    ) -> Option<I64IndexCapability<'_>> {
        self.i64_index(index).map(I64IndexCapability::new)
    }

    pub(super) fn semantic_fiber_capability(
        &self,
        binding: &SemanticIndexBinding,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Option<SemanticFiberCapability<'_>>, PhysicalExecutionError> {
        let relation = self.installed(binding.relation, binding.layout)?;
        let expected_rows = native_row_count(&relation.data);
        if let Some(state) = self.observable_atom_states.get(binding)
            && state.compatible_with(context, registry)?
            && state.row_count() == expected_rows
        {
            return Ok(Some(SemanticFiberCapability::new(state)));
        }
        Ok(None)
    }

    fn semantic_joint_mass_capability(
        &self,
        binding: &SemanticIndexBinding,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Option<SemanticJointMassCapability<'_>>, PhysicalExecutionError> {
        if let Some(capability) = self.semantic_fiber_capability(binding, context, registry)? {
            return Ok(Some(SemanticJointMassCapability::Fiber(capability)));
        }
        let relation = self.installed(binding.relation, binding.layout)?;
        let expected_rows = native_row_count(&relation.data);
        let Some(state) = self.semantic_quotient_factors.get(binding) else {
            return Ok(None);
        };
        if !state.compatible_with(context, registry)? || state.row_count() != expected_rows {
            return Ok(None);
        }
        Ok(Some(SemanticJointMassCapability::Quotient(state)))
    }

    /// Visits exact retained Γ-class masses for one semantic quotient binding.
    ///
    /// This capability intentionally hides whether the masses are supplied by the
    /// catalog-free semantic-fiber fabric or by the direct quotient-factor engine.
    /// Consumers depend only on canonical Γ keys and exact live multiplicities.
    pub fn visit_semantic_joint_masses(
        &self,
        binding: &SemanticIndexBinding,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        mut visitor: impl FnMut(&[kernel_semantics::CanonicalEqKey], usize),
    ) -> Result<bool, PhysicalExecutionError> {
        let Some(capability) =
            self.semantic_joint_mass_capability(binding, context, registry)?
        else {
            return Ok(false);
        };
        let mut scratch = Vec::new();
        capability.visit(&mut scratch, &mut visitor)?;
        Ok(true)
    }

    pub(super) fn semantic_quotient_single_key(
        &self,
        binding: &SemanticIndexBinding,
        row_id: PhysicalRowId,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Option<kernel_semantics::CanonicalEqKey>, PhysicalExecutionError> {
        if binding.key_parts.len() != 1 {
            return Ok(None);
        }
        if let Some(state) = self.semantic_fiber_capability(binding, context, registry)?
            && let Some(key) = state.single_key_for(row_id)
        {
            return Ok(Some(key));
        }
        let Some(state) = self.semantic_quotient_factors.get(binding) else {
            return Ok(None);
        };
        let expected_rows =
            native_row_count(&self.installed(binding.relation, binding.layout)?.data);
        if !state.compatible_with(context, registry)? || state.row_count() != expected_rows {
            return Ok(None);
        }
        Ok(state.single_key_for(row_id).cloned())
    }

    pub(super) fn has_semantic_quotient_capability(
        &self,
        binding: &SemanticIndexBinding,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<bool, PhysicalExecutionError> {
        Ok(self
            .semantic_joint_mass_capability(binding, context, registry)?
            .is_some())
    }

    pub(super) fn semantic_quotient_support(
        &self,
        binding: &SemanticQuotientSupportBinding,
    ) -> Option<&MaterializedSemanticQuotientSupportState> {
        self.semantic_quotient_supports
            .get(binding)
            .map(Arc::as_ref)
    }

    fn maintain_semantic_quotient_supports_for_relation(
        &mut self,
        relation: SemanticId,
        layout: LayoutBinding,
        delta: &PhysicalRelationDelta,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        self.maintain_semantic_quotient_supports_for_changes(
            &[(relation, layout, delta)],
            context,
            registry,
        )
    }

    pub(super) fn maintain_semantic_quotient_supports_for_changes(
        &mut self,
        changes: &[(SemanticId, LayoutBinding, &PhysicalRelationDelta)],
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        let mut bindings = BTreeSet::new();
        let mut changes_by_relation_layout = BTreeMap::new();
        for (relation, layout, delta) in changes {
            changes_by_relation_layout
                .entry((*relation, layout.id))
                .or_insert(*delta);
            for target in self.derived_artifact_targets(*relation, *layout) {
                if let DerivedArtifactTarget::Artifact(
                    UnifiedArtifactId::SemanticQuotientSupport(binding),
                ) = target
                {
                    bindings.insert(binding.clone());
                }
            }
        }
        for binding in bindings {
            let leaf_updates = binding
                .leaves
                .iter()
                .enumerate()
                .filter_map(|(leaf, binding_leaf)| {
                    changes_by_relation_layout
                        .get(&(binding_leaf.relation, binding_leaf.layout.id))
                        .map(|delta| (leaf, *delta))
                })
                .collect::<Vec<_>>();
            let structural_refresh =
                if let Some(state) = self.semantic_quotient_supports.get(&binding) {
                    prepare_semantic_quotient_component_refresh(
                        state,
                        &leaf_updates,
                        self,
                        context,
                        registry,
                    )?
                } else {
                    None
                };
            let locally_maintained = structural_refresh.is_some_and(|refresh| {
                self.semantic_quotient_supports
                    .get_mut(&binding)
                    .is_some_and(|state| refresh(Arc::make_mut(state)))
            });
            if locally_maintained {
                self.semantic_quotient_support_local_delta_updates = self
                    .semantic_quotient_support_local_delta_updates
                    .saturating_add(1);
                continue;
            }
            let state =
                build_semantic_quotient_support_state(binding.clone(), self, context, registry)?
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            self.semantic_quotient_supports
                .insert(binding, Arc::new(state));
        }
        Ok(())
    }

    // HOSTILE[P186][ACTIVE][CLEAN]: preparation supplies only semantic quotient bindings.
    // Storage owns staging, representation compatibility, advisor-ownership release, and the
    // single reconstructible-artifact commit boundary.
    pub(super) fn materialize_semantic_quotient_factors(
        &mut self,
        bindings: &BTreeSet<SemanticIndexBinding>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<usize, PhysicalExecutionError> {
        let (created, _) =
            self.materialize_semantic_quotient_artifacts(bindings, None, context, registry)?;
        Ok(created)
    }

    pub(super) fn materialize_semantic_quotient_support(
        &mut self,
        factor_bindings: &BTreeSet<SemanticIndexBinding>,
        support_binding: SemanticQuotientSupportBinding,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<bool, PhysicalExecutionError> {
        let (_, support_changed) = self.materialize_semantic_quotient_artifacts(
            factor_bindings,
            Some(support_binding),
            context,
            registry,
        )?;
        Ok(support_changed)
    }

    fn materialize_semantic_quotient_artifacts(
        &mut self,
        factor_bindings: &BTreeSet<SemanticIndexBinding>,
        support_binding: Option<SemanticQuotientSupportBinding>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(usize, bool), PhysicalExecutionError> {
        let mut prepared_factors = Vec::new();
        for binding in factor_bindings {
            let compatible = match self.semantic_quotient_factors.get(binding) {
                Some(state) => state.compatible_with(context, registry)?,
                None => false,
            };
            if compatible {
                continue;
            }
            prepared_factors.push((
                binding.clone(),
                Arc::new(MaterializedSemanticQuotientFactorState::build(
                    binding.clone(),
                    self,
                    context,
                    registry,
                )?),
            ));
        }

        let releases_advisor_ownership = factor_bindings.iter().any(|binding| {
            self.advisor_managed_artifacts
                .contains(&UnifiedArtifactId::semantic_quotient(binding.clone()))
        });

        let prepared_support = if let Some(binding) = support_binding {
            // Support construction may consume freshly built quotient factors. Stage those factors
            // on a persistent clone so a failure cannot partially mutate the authoritative store.
            let mut staged = self.clone();
            if !prepared_factors.is_empty() {
                staged.invalidate_derived_artifact_dependencies();
            }
            for (factor_binding, state) in &prepared_factors {
                staged
                    .semantic_quotient_factors
                    .insert(factor_binding.clone(), Arc::clone(state));
            }
            let state =
                build_semantic_quotient_support_state(binding.clone(), &staged, context, registry)?
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let changed = self
                .semantic_quotient_supports
                .get(&binding)
                .is_none_or(|existing| existing.as_ref() != &state);
            Some((binding, Arc::new(state), changed))
        } else {
            None
        };

        let support_changed = prepared_support
            .as_ref()
            .is_some_and(|(_, _, changed)| *changed);
        if prepared_factors.is_empty() && !releases_advisor_ownership && !support_changed {
            return Ok((0, false));
        }
        let next_epoch = self
            .transition_epoch
            .checked_add(1)
            .ok_or(PhysicalExecutionError::TransitionEpochExhausted)?;

        let created = prepared_factors.len();
        if created != 0 || support_changed {
            self.invalidate_derived_artifact_dependencies();
        }
        for (binding, state) in prepared_factors {
            self.semantic_quotient_factors.insert(binding, state);
        }
        for binding in factor_bindings {
            self.advisor_managed_artifacts
                .remove(&UnifiedArtifactId::semantic_quotient(binding.clone()));
        }
        if let Some((binding, state, true)) = prepared_support {
            self.semantic_quotient_supports.insert(binding, state);
        }
        self.transition_epoch = next_epoch;
        self.state_identity = Arc::new(());
        Ok((created, support_changed))
    }

    pub(super) fn installed(
        &self,
        relation: SemanticId,
        binding: LayoutBinding,
    ) -> Result<&InstalledRelation, PhysicalExecutionError> {
        self.relations
            .get(&(relation, binding.id))
            .map(Arc::as_ref)
            .ok_or(PhysicalExecutionError::MissingPhysicalRelation {
                relation,
                layout: binding.id,
            })
    }

    pub(crate) fn native_relation_at(
        &self,
        relation: SemanticId,
        binding: LayoutBinding,
    ) -> Result<&NativeRelation, PhysicalExecutionError> {
        Ok(&self.installed(relation, binding)?.data)
    }
}

impl SemanticQuotientStoreView for PhysicalStore {
    fn semantic_quotient_logical_row_handles(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
    ) -> Result<Vec<PhysicalRowId>, PhysicalExecutionError> {
        self.logical_row_handles(relation, layout)
    }

    fn semantic_quotient_row(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
        row_id: PhysicalRowId,
    ) -> Result<kernel_query::Row, PhysicalExecutionError> {
        let installed = self.installed(relation, layout)?;
        let position = installed
            .position(row_id)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        materialize_native_row(&installed.data, position)
    }

    fn semantic_quotient_value(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
        row_id: PhysicalRowId,
        column: usize,
    ) -> Result<Value, PhysicalExecutionError> {
        let installed = self.installed(relation, layout)?;
        let position = installed
            .position(row_id)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        match &installed.data {
            NativeRelation::RowStore { rows, .. } => rows
                .get(position)
                .and_then(|row| row.get(column))
                .cloned()
                .ok_or(RelQueryError::ColumnOutOfBounds.into()),
            NativeRelation::Columnar { columns, row_count } => {
                if position >= *row_count {
                    return Err(PhysicalExecutionError::ColumnShapeMismatch);
                }
                columns
                    .get(column)
                    .and_then(|values| values.get(position))
                    .cloned()
                    .ok_or(RelQueryError::ColumnOutOfBounds.into())
            }
            NativeRelation::I64Columnar { columns, row_count } => {
                if position >= *row_count {
                    return Err(PhysicalExecutionError::ColumnShapeMismatch);
                }
                columns
                    .get(column)
                    .and_then(|values| values.get(position))
                    .copied()
                    .map(Value::I64)
                    .ok_or(RelQueryError::ColumnOutOfBounds.into())
            }
            NativeRelation::TypedColumnar { columns, row_count } => {
                if position >= *row_count {
                    return Err(PhysicalExecutionError::ColumnShapeMismatch);
                }
                columns
                    .get(column)
                    .map(|column| column.value_at(position))
                    .ok_or(RelQueryError::ColumnOutOfBounds.into())
            }
        }
    }

    fn visit_semantic_quotient_columns(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
        columns: &[usize],
        visitor: &mut dyn FnMut(PhysicalRowId, &[Value]) -> Result<(), PhysicalExecutionError>,
    ) -> Result<(), PhysicalExecutionError> {
        let installed = self.installed(relation, layout)?;
        let mut scratch = Vec::with_capacity(columns.len());
        for binding in installed.ordered_rows_with_positions() {
            let (id, position) = binding?;
            scratch.clear();
            for &column in columns {
                scratch.push(native_value_at(&installed.data, column, position)?);
            }
            visitor(id, &scratch)?;
        }
        Ok(())
    }

    fn semantic_quotient_single_key(
        &self,
        binding: &SemanticIndexBinding,
        row_id: PhysicalRowId,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Option<kernel_semantics::CanonicalEqKey>, PhysicalExecutionError> {
        PhysicalStore::semantic_quotient_single_key(self, binding, row_id, context, registry)
    }

    fn has_semantic_quotient_capability(
        &self,
        binding: &SemanticIndexBinding,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<bool, PhysicalExecutionError> {
        PhysicalStore::has_semantic_quotient_capability(self, binding, context, registry)
    }
}

#[cfg(test)]
impl PhysicalStore {
    pub(crate) fn cont62_physical_source_identity_for_test(&self) -> Arc<()> {
        Arc::clone(&self.state_identity)
    }
}
