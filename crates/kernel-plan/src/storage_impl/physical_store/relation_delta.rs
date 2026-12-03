fn pass652_diag_physical_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("CFMD_PASS652_DIAG").is_some())
}

fn pass652_diag_physical_stage(
    stage: &str,
    start: impl Into<Option<std::time::Instant>>,
) {
    if pass652_diag_physical_enabled()
        && let Some(start) = start.into()
    {
        eprintln!(
            "CFMD_DIAG|layer=physical_store|stage={stage}|us={:.3}",
            start.elapsed().as_secs_f64() * 1e6
        );
    }
}

fn pass652_diag_persistent_snapshot() -> kernel_persistent::PersistentDiagnostics {
    if pass652_diag_physical_enabled() {
        kernel_persistent::persistent_diagnostics_snapshot()
    } else {
        kernel_persistent::PersistentDiagnostics::default()
    }
}

fn pass652_diag_persistent_delta(
    stage: &str,
    before: kernel_persistent::PersistentDiagnostics,
) {
    if !pass652_diag_physical_enabled() { return; }
    let after = kernel_persistent::persistent_diagnostics_snapshot();
    eprintln!(
        "CFMD_DIAG_STRUCT|stage={stage}|map_nodes={}|map_ins={}|map_rem={}|map_mut_cow={}|map_val_cow={}|vec_branch={}|vec_leaf={}|vec_root_cow={}|vec_child_cow={}",
        after.map_pages_allocated.saturating_sub(before.map_pages_allocated),
        after.map_insert_calls.saturating_sub(before.map_insert_calls),
        after.map_remove_calls.saturating_sub(before.map_remove_calls),
        after.map_page_cows.saturating_sub(before.map_page_cows),
        after.map_values_copied.saturating_sub(before.map_values_copied),
        after.vec_branch_nodes_allocated.saturating_sub(before.vec_branch_nodes_allocated),
        after.vec_leaf_nodes_allocated.saturating_sub(before.vec_leaf_nodes_allocated),
        after.vec_root_cows.saturating_sub(before.vec_root_cows),
        after.vec_child_cows.saturating_sub(before.vec_child_cows),
    );
}


#[derive(Clone, Copy)]
pub(crate) struct ExactRelationDeltaRequest<'a> {
    relation: SemanticId,
    layout: LayoutBinding,
    delta: &'a RelationDelta,
    removed_handles: &'a [PhysicalRowId],
}

impl<'a> ExactRelationDeltaRequest<'a> {
    pub(crate) fn new(
        relation: SemanticId,
        layout: LayoutBinding,
        delta: &'a RelationDelta,
        removed_handles: &'a [PhysicalRowId],
        ) -> Self {
        Self {
            relation,
            layout,
            delta,
            removed_handles,
        }
    }
}

impl PhysicalStore {
    fn validate_relation_semantic_context(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        for target in self.derived_artifact_targets(relation, layout) {
            let compatible = match target {
                DerivedArtifactTarget::Artifact(UnifiedArtifactId::SemanticFiber {
                    binding,
                    profile: SemanticFiberProfile::Quotient,
                }) => self
                    .semantic_quotient_factors
                    .get(binding)
                    .expect("derived quotient factor dependency points to missing artifact")
                    .compatible_with(context, registry)?,
                DerivedArtifactTarget::Artifact(UnifiedArtifactId::SemanticFiber { binding, profile: SemanticFiberProfile::Cardinality }) => {
                    self.semantic_statistics
                        .get(binding)
                        .expect("derived statistics dependency points to missing artifact")
                        .compatible_with(context, registry)?
                }
                DerivedArtifactTarget::Artifact(UnifiedArtifactId::SemanticFiber { binding, profile: SemanticFiberProfile::Observable }) => self
                    .observable_atom_states
                    .get(binding)
                    .expect("derived observable dependency points to missing artifact")
                    .compatible_with(context, registry)?,
                DerivedArtifactTarget::RowOccurrenceAtom(target_relation, target_layout) => self
                    .row_occurrence_atoms
                    .get(&(*target_relation, *target_layout))
                    .expect("derived row-occurrence dependency points to missing artifact")
                    .compatible_with(context, registry)?,
                DerivedArtifactTarget::Artifact(
                    UnifiedArtifactId::I64Index(_) | UnifiedArtifactId::SemanticQuotientSupport(_),
                ) => true,
            };
            if !compatible {
                return Err(PhysicalExecutionError::SemanticContextTransitionRequiresRebuild);
            }
        }
        Ok(())
    }

    fn validate_relation_derived_delta(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
        delta: &PhysicalRelationDelta,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        for target in self.derived_artifact_targets(relation, layout) {
            match target {
                DerivedArtifactTarget::Artifact(UnifiedArtifactId::I64Index(binding)) => self
                    .i64_indexes
                    .get(binding)
                    .expect("derived I64 index dependency points to missing artifact")
                    .validate_physical_delta(delta)?,
                DerivedArtifactTarget::Artifact(UnifiedArtifactId::SemanticFiber {
                    binding,
                    profile: SemanticFiberProfile::Quotient,
                }) => self
                    .semantic_quotient_factors
                    .get(binding)
                    .expect("derived quotient factor dependency points to missing artifact")
                    .validate_physical_delta(delta, context, registry)?,
                DerivedArtifactTarget::Artifact(UnifiedArtifactId::SemanticFiber { binding, profile: SemanticFiberProfile::Cardinality }) => {
                    self.semantic_statistics
                        .get(binding)
                        .expect("derived statistics dependency points to missing artifact")
                        .validate_physical_delta(delta)?;
                }
                DerivedArtifactTarget::Artifact(UnifiedArtifactId::SemanticFiber { binding, profile: SemanticFiberProfile::Observable }) => self
                    .observable_atom_states
                    .get(binding)
                    .expect("derived observable dependency points to missing artifact")
                    .validate_physical_delta(delta, context, registry)?,
                DerivedArtifactTarget::Artifact(UnifiedArtifactId::SemanticQuotientSupport(_)) => {
                    // QCN support validates/prepares its structural patch after authoritative
                    // relation mutation, when stable physical row identities are available.
                }
                DerivedArtifactTarget::RowOccurrenceAtom(target_relation, target_layout) => self
                    .row_occurrence_atoms
                    .get(&(*target_relation, *target_layout))
                    .expect("derived row-occurrence dependency points to missing artifact")
                    .validate_physical_delta(delta, context, registry)?,
            }
        }
        Ok(())
    }

    fn apply_relation_derived_delta(
        &mut self,
        relation: SemanticId,
        layout: LayoutBinding,
        delta: &PhysicalRelationDelta,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        let targets = self.derived_artifact_targets(relation, layout).to_vec();
        for target in targets {
            match target {
                DerivedArtifactTarget::Artifact(UnifiedArtifactId::I64Index(binding)) => {
                    let state = self
                        .i64_indexes
                        .get_mut(&binding)
                        .expect("derived I64 index dependency points to missing artifact");
                    Arc::make_mut(state).apply_physical_delta(delta)?;
                }
                DerivedArtifactTarget::Artifact(UnifiedArtifactId::SemanticFiber {
                    binding,
                    profile: SemanticFiberProfile::Quotient,
                }) => {
                    let state = self
                        .semantic_quotient_factors
                        .get_mut(&binding)
                        .expect("derived quotient factor dependency points to missing artifact");
                    Arc::make_mut(state).apply_physical_delta(delta, context, registry)?;
                }
                DerivedArtifactTarget::Artifact(UnifiedArtifactId::SemanticFiber { binding, profile: SemanticFiberProfile::Cardinality }) => {
                    let state = self
                        .semantic_statistics
                        .get_mut(&binding)
                        .expect("derived statistics dependency points to missing artifact");
                    Arc::make_mut(state).apply_physical_delta(delta)?;
                }
                DerivedArtifactTarget::Artifact(
                    UnifiedArtifactId::SemanticFiber {
                        profile: SemanticFiberProfile::Observable,
                        ..
                    }
                    | UnifiedArtifactId::SemanticQuotientSupport(_),
                )
                | DerivedArtifactTarget::RowOccurrenceAtom(_, _) => {
                    // These derived owners consume the resolved delta in their dedicated shared
                    // semantic-lane/fabric maintenance phases below rather than mutating here.
                }
            }
        }
        Ok(())
    }

    /// Atomically applies a semantic relation delta to the installed physical relation and to
    /// every persisted I64 index bound to that exact relation/layout. The complete mutation is
    /// planned and validated before any state is changed, so user-visible validation failures do
    /// not require cloning the relation or its materialized indexes.
    pub fn apply_relation_delta(
        &mut self,
        relation: SemanticId,
        layout: LayoutBinding,
        delta: &RelationDelta,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        self.apply_relation_delta_resolved(relation, layout, delta, context, registry)?;
        Ok(())
    }

    /// Applies a semantic delta to authoritative storage and returns the exact
    /// stable row identities selected/allocated by that transition. Maintained
    /// query plans can consume this receipt without resolving the same semantic
    /// rows a second time.
    pub fn apply_relation_delta_resolved(
        &mut self,
        relation: SemanticId,
        layout: LayoutBinding,
        delta: &RelationDelta,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<StorageResolvedRelationDelta, PhysicalExecutionError> {
        if self.revision.is_some() {
            return Err(PhysicalExecutionError::RevisionBoundMutationRequiresPreparedTransition);
        }
        let prepared =
            self.prepare_relation_delta_resolved(relation, layout, delta, context, registry)?;
        let (candidate, resolved) = prepared.into_candidate_if_current(self)?;
        *self = candidate;
        Ok(resolved)
    }

    fn prepare_relation_delta_resolved(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
        delta: &RelationDelta,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PreparedPhysicalStoreTransition, PhysicalExecutionError> {
        if self.revision.is_some() {
            return Err(PhysicalExecutionError::RevisionBoundMutationRequiresPreparedTransition);
        }
        let mut candidate = self.clone();
        let resolved_delta = candidate
            .apply_relation_delta_resolved_in_place(relation, layout, delta, context, registry)?;
        Ok(PreparedPhysicalStoreTransition {
            source_epoch: self.transition_epoch,
            source_revision: None,
            source_identity: Arc::clone(&self.state_identity),
            candidate: Box::new(candidate),
            resolved_delta,
        })
    }

    /// Binds an initialized physical snapshot to the logical revision it represents.
    /// Semantic mutation of a bound store is allowed only through the joint path.
    pub fn bind_revision(&mut self, revision: RevisionId) -> Result<(), PhysicalExecutionError> {
        match self.revision {
            Some(current) if current == revision => return Ok(()),
            Some(_) => return Err(PhysicalExecutionError::RevisionBindingMismatch),
            None => {}
        }
        let next_epoch = self
            .transition_epoch
            .checked_add(1)
            .ok_or(PhysicalExecutionError::TransitionEpochExhausted)?;
        self.revision = Some(revision);
        self.transition_epoch = next_epoch;
        self.state_identity = Arc::new(());
        Ok(())
    }

    #[must_use]
    pub const fn revision(&self) -> Option<RevisionId> {
        self.revision
    }

    pub(super) fn rebind_unpublished_candidate_revision(
        &mut self,
        source_revision: RevisionId,
        target_revision: RevisionId,
    ) -> Result<(), PhysicalExecutionError> {
        if self.revision != Some(source_revision) {
            return Err(PhysicalExecutionError::RevisionBindingMismatch);
        }
        self.revision = Some(target_revision);
        Ok(())
    }

    #[must_use]
    pub const fn transition_epoch(&self) -> u64 {
        self.transition_epoch
    }

    /// Number of Γ-QCN support transitions maintained through a local support
    /// derivative rather than the exact full-state rebuild fallback.
    #[must_use]
    pub const fn semantic_quotient_support_local_delta_updates(&self) -> u64 {
        self.semantic_quotient_support_local_delta_updates
    }

    #[must_use]
    fn can_commit_prepared(&self, prepared: &PreparedPhysicalStoreTransition) -> bool {
        Arc::ptr_eq(&self.state_identity, &prepared.source_identity)
            && self.transition_epoch == prepared.source_epoch
            && prepared
                .source_revision
                .is_none_or(|revision| self.revision == Some(revision))
    }

    fn apply_relation_delta_resolved_in_place(
        &mut self,
        relation: SemanticId,
        layout: LayoutBinding,
        delta: &RelationDelta,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<StorageResolvedRelationDelta, PhysicalExecutionError> {
        let (resolved, physical_delta) = self
            .apply_relation_delta_resolved_in_place_deferred_support(
                relation, layout, delta, context, registry,
            )?;
        self.maintain_semantic_quotient_supports_for_relation(
            relation,
            layout,
            &physical_delta,
            context,
            registry,
        )?;
        Ok(resolved)
    }

    pub(super) fn apply_relation_delta_resolved_in_place_deferred_support(
        &mut self,
        relation: SemanticId,
        layout: LayoutBinding,
        delta: &RelationDelta,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(StorageResolvedRelationDelta, PhysicalRelationDelta), PhysicalExecutionError> {
        let physical_delta = self.apply_relation_delta_in_place_deferred_support(
            relation, layout, delta, context, registry,
        )?;
        let resolved = Self::storage_resolved_relation_delta(
            relation,
            delta,
            &physical_delta,
            context,
            registry,
            None,
        )?;
        Ok((resolved, physical_delta))
    }

    pub(super) fn apply_relation_delta_in_place_deferred_support(
        &mut self,
        relation: SemanticId,
        layout: LayoutBinding,
        delta: &RelationDelta,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PhysicalRelationDelta, PhysicalExecutionError> {
        let key = (relation, layout.id);
        self.validate_relation_semantic_context(relation, layout, context, registry)?;
        let occurrence_binding = (!delta.removed.is_empty())
            .then(|| full_row_occurrence_binding(relation, layout, context))
            .transpose()?;
        if let Some(binding) = occurrence_binding.as_ref() {
            self.ensure_full_row_occurrence_atom(binding, context, registry)?;
        }
        let installed = self
            .relations
            .get(&key)
            .ok_or(PhysicalExecutionError::MissingPhysicalRelation {
                relation,
                layout: layout.id,
            })?;
        let candidate_index = self
            .i64_indexes
            .iter()
            .find(|(binding, _)| binding.relation == relation && binding.layout.id == layout.id)
            .map(|(_, state)| state.as_ref());
        let occurrence_atom = occurrence_binding
            .as_ref()
            .and_then(|binding| {
                self.row_occurrence_atoms
                    .get(&(binding.relation, binding.layout.id))
                    .or_else(|| self.observable_atom_states.get(binding))
            })
            .map(Arc::as_ref);
        let physical_delta = plan_installed_relation_delta(
            installed,
            candidate_index,
            occurrence_atom,
            relation,
            delta,
            context,
            registry,
        )?;
        self.apply_planned_relation_delta(relation, layout, physical_delta, context, registry)
    }

    /// RND-PROFILE deep physical trace: enable CFMD_PASS652_DIAG=1; stages
    /// exact.validate, exact.plan_delta_with_handles, exact.apply_planned_delta;
    /// latter separately measures semantic fabric / columns / Arc::make_mut.
    /// DO NOT interpret logged times as uninstrumented latency: persistent diagnostic
    /// counters/logging strongly perturb timings (see summary_detailed.csv).
    pub(super) fn apply_relation_delta_with_exact_handles_deferred_support(
        &mut self,
        request: ExactRelationDeltaRequest<'_>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PhysicalRelationDelta, PhysicalExecutionError> {
        let ExactRelationDeltaRequest {
            relation,
            layout,
            delta,
            removed_handles,
        } = request;
        let total_start = pass652_diag_physical_enabled().then(std::time::Instant::now);
        let key = (relation, layout.id);
        let stage_start = pass652_diag_physical_enabled().then(std::time::Instant::now);
        self.validate_relation_semantic_context(relation, layout, context, registry)?;
        pass652_diag_physical_stage("exact.validate_semantic_context", stage_start);
        let stage_start = pass652_diag_physical_enabled().then(std::time::Instant::now);
        let installed = self
            .relations
            .get(&key)
            .ok_or(PhysicalExecutionError::MissingPhysicalRelation {
                relation,
                layout: layout.id,
            })?;
        pass652_diag_physical_stage("exact.lookup_installed_relation", stage_start);
        let stage_start = pass652_diag_physical_enabled().then(std::time::Instant::now);
        let physical_delta = plan_installed_relation_delta_with_handles(
            installed,
            relation,
            delta,
            removed_handles,
            context,
            registry,
        )?;
        pass652_diag_physical_stage("exact.plan_delta_with_handles", stage_start);
        let stage_start = pass652_diag_physical_enabled().then(std::time::Instant::now);
        let physical_delta = self.apply_planned_relation_delta(
            relation, layout, physical_delta, context, registry,
        )?;
        pass652_diag_physical_stage("exact.apply_planned_delta", stage_start);
        pass652_diag_physical_stage("exact.total", total_start);
        Ok(physical_delta)
    }

    fn apply_planned_relation_delta(
        &mut self,
        relation: SemanticId,
        layout: LayoutBinding,
        physical_delta: PhysicalRelationDelta,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PhysicalRelationDelta, PhysicalExecutionError> {
        let total_start = pass652_diag_physical_enabled().then(std::time::Instant::now);
        let key = (relation, layout.id);
        let stage_start = pass652_diag_physical_enabled().then(std::time::Instant::now);
        self.validate_relation_derived_delta(relation, layout, &physical_delta, context, registry)?;
        pass652_diag_physical_stage("apply.validate_derived_delta", stage_start);
        let stage_start = pass652_diag_physical_enabled().then(std::time::Instant::now);
        let struct_before = pass652_diag_persistent_snapshot();
        self.remove_semantic_fabric_rows_for_relation(relation, layout, &physical_delta)?;
        pass652_diag_physical_stage("apply.remove_semantic_fabric", stage_start);
        pass652_diag_persistent_delta("apply.remove_semantic_fabric", struct_before);
        let next_epoch = self
            .transition_epoch
            .checked_add(1)
            .ok_or(PhysicalExecutionError::TransitionEpochExhausted)?;

        let stage_start = pass652_diag_physical_enabled().then(std::time::Instant::now);
        let struct_before = pass652_diag_persistent_snapshot();
        let installed = self.relations_mut_internal().get_mut(&key).ok_or(
            PhysicalExecutionError::MissingPhysicalRelation {
                relation,
                layout: layout.id,
            },
        )?;
        let arc_start = pass652_diag_physical_enabled().then(std::time::Instant::now);
        let installed = Arc::make_mut(installed);
        pass652_diag_physical_stage("apply.mutate_installed_relation.arc_make_mut", arc_start);
        let mutate_start = pass652_diag_physical_enabled().then(std::time::Instant::now);
        apply_planned_relation_delta(installed, &physical_delta)?;
        pass652_diag_physical_stage("apply.mutate_installed_relation.delta", mutate_start);
        pass652_diag_physical_stage("apply.mutate_installed_relation", stage_start);
        pass652_diag_persistent_delta("apply.mutate_installed_relation", struct_before);
        let stage_start = pass652_diag_physical_enabled().then(std::time::Instant::now);
        let struct_before = pass652_diag_persistent_snapshot();
        let deferred_semantic_releases = self
            .apply_revision_semantic_columns_delta_deferred_release(
                relation,
                layout,
                &physical_delta,
                context,
                registry,
            )?;
        pass652_diag_physical_stage("apply.semantic_columns_delta", stage_start);
        pass652_diag_persistent_delta("apply.semantic_columns_delta", struct_before);
        let stage_start = pass652_diag_physical_enabled().then(std::time::Instant::now);
        self.apply_relation_derived_delta(relation, layout, &physical_delta, context, registry)?;
        pass652_diag_physical_stage("apply.relation_derived_delta", stage_start);
        let stage_start = pass652_diag_physical_enabled().then(std::time::Instant::now);
        let struct_before = pass652_diag_persistent_snapshot();
        self.insert_semantic_fabric_rows_for_relation(relation, layout, &physical_delta)?;
        pass652_diag_physical_stage("apply.insert_semantic_fabric", stage_start);
        pass652_diag_persistent_delta("apply.insert_semantic_fabric", struct_before);
        let stage_start = pass652_diag_physical_enabled().then(std::time::Instant::now);
        let struct_before = pass652_diag_persistent_snapshot();
        self.finalize_revision_semantic_releases(deferred_semantic_releases)?;
        pass652_diag_physical_stage("apply.finalize_semantic_releases", stage_start);
        pass652_diag_persistent_delta("apply.finalize_semantic_releases", struct_before);
        self.transition_epoch = next_epoch;
        self.state_identity = Arc::new(());
        pass652_diag_physical_stage("apply.total", total_start);
        Ok(physical_delta)
    }

    pub(crate) fn storage_resolved_relation_delta(
        relation: SemanticId,
        delta: &RelationDelta,
        physical_delta: &PhysicalRelationDelta,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        source_binding: Option<&kernel_semantics::SchemaBinding>,
    ) -> Result<StorageResolvedRelationDelta, PhysicalExecutionError> {
        let resolved_delta = RelationDelta {
            inserted: physical_delta
                .inserted
                .iter()
                .map(|(_, row)| row.clone())
                .collect(),
            removed: physical_delta
                .removed
                .iter()
                .map(|(_, row)| row.clone())
                .collect(),
            result_type: delta.result_type.clone(),
        };
        Ok(StorageResolvedRelationDelta::from_parts_with_schema_binding(
            relation,
            resolved_delta,
            physical_delta.removed.iter().map(|(id, _)| id.storage_scan_handle()).collect(),
            physical_delta.inserted.iter().map(|(id, _)| id.storage_scan_handle()).collect(),
            context,
            registry,
            source_binding,
        )?)
    }

}
