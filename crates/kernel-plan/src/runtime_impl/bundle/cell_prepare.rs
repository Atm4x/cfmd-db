impl<R> RuntimeRevisionCell<R> {
    fn force_recovery_required(&self) -> Result<(), PhysicalExecutionError> {
        let mut state = self
            .root
            .write()
            .map_err(|_| PhysicalExecutionError::RuntimePublicationPoisoned)?;
        *state = RuntimeRevisionCellState::RecoveryRequired;
        Ok(())
    }
    #[must_use]
    pub fn new(root: RuntimeRevisionBundle<R>) -> Self {
        Self {
            root: RwLock::new(RuntimeRevisionCellState::Serving(Arc::new(root))),
        }
    }

    pub fn snapshot(&self) -> Result<RuntimeRevisionSnapshot<R>, PhysicalExecutionError> {
        let state = self
            .root
            .read()
            .map_err(|_| PhysicalExecutionError::RuntimePublicationPoisoned)?;
        let RuntimeRevisionCellState::Serving(root) = &*state else {
            return Err(PhysicalExecutionError::RuntimeRecoveryRequired);
        };
        Ok(RuntimeRevisionSnapshot {
            root: Arc::clone(root),
        })
    }
}

impl<R: Clone + kernel_revision::RevisionSemanticAuthority> RuntimeRevisionCell<R> {
    fn reset_historical_derived_to_current(&self) -> Result<(), PhysicalExecutionError> {
        let mut state = self
            .root
            .write()
            .map_err(|_| PhysicalExecutionError::RuntimePublicationPoisoned)?;
        let RuntimeRevisionCellState::Serving(live) = &*state else {
            return Err(PhysicalExecutionError::RuntimeRecoveryRequired);
        };
        let next_version = live
            .root_identity
            .version
            .0
            .checked_add(1)
            .ok_or(PhysicalExecutionError::RuntimeRootVersionExhausted)?;
        let candidate = RuntimeRevisionBundle {
            gamma_build_policy: live.gamma_build_policy,
            root_identity: RuntimeRootIdentity {
                root_id: live.root_identity.root_id,
                version: RuntimeRootVersion(next_version),
            },
            revision: live.revision.clone(),
            violation_state: live.violation_state.clone(),
            source_epoch_token403: SourceEpochRootToken403::issue(&(live.physical.clone())),
            physical: live.physical.clone(),
            relation_layouts: live.relation_layouts.clone(),
            historical: RuntimeHistoricalDerivedIndex::from_current(
                live.revision.id(),
                &live.physical.relation_roots(),
            ),
            materialization_specs: live.materialization_specs.clone(),
            materializations: live.materializations.clone(),
            materialization_dependencies: live.materialization_dependencies.clone(),
            materializations_by_relation: live.materializations_by_relation.clone(),
        };
        *state = RuntimeRevisionCellState::Serving(Arc::new(candidate));
        Ok(())
    }
}

impl RuntimeRevisionCell {
    fn release_retained_schema_epoch(
        &self,
        effect_id: u128,
    ) -> Result<bool, PhysicalExecutionError> {
        let mut state = self
            .root
            .write()
            .map_err(|_| PhysicalExecutionError::RuntimePublicationPoisoned)?;
        let RuntimeRevisionCellState::Serving(live) = &*state else {
            return Err(PhysicalExecutionError::RuntimeRecoveryRequired);
        };
        let source_revision =
            live.historical
                .retained_schema_epochs
                .iter()
                .find_map(|(source_revision, epoch)| {
                    (epoch.effect_id == effect_id).then_some(*source_revision)
                });
        let Some(source_revision) = source_revision else {
            return Ok(false);
        };
        let mut historical = live.historical.clone();
        historical.retained_schema_epochs.remove(&source_revision);
        historical.retained_epoch_authority = Arc::new(());
        let next_version = live
            .root_identity
            .version
            .0
            .checked_add(1)
            .ok_or(PhysicalExecutionError::RuntimeRootVersionExhausted)?;
        let candidate = RuntimeRevisionBundle {
            gamma_build_policy: live.gamma_build_policy,
            root_identity: RuntimeRootIdentity {
                root_id: live.root_identity.root_id,
                version: RuntimeRootVersion(next_version),
            },
            revision: live.revision.clone(),
            violation_state: live.violation_state.clone(),
            source_epoch_token403: SourceEpochRootToken403::issue(&(live.physical.clone())),
            physical: live.physical.clone(),
            relation_layouts: live.relation_layouts.clone(),
            historical,
            materialization_specs: live.materialization_specs.clone(),
            materializations: live.materializations.clone(),
            materialization_dependencies: live.materialization_dependencies.clone(),
            materializations_by_relation: live.materializations_by_relation.clone(),
        };
        *state = RuntimeRevisionCellState::Serving(Arc::new(candidate));
        Ok(true)
    }

    #[cfg(test)]
    pub(crate) fn prepare_revision(
        &self,
        request: &RevisionTransitionRequest<'_>,
    ) -> Result<PreparedRuntimeRevisionTransition, PhysicalExecutionError> {
        self.snapshot()?.prepare_revision(request)
    }

    pub fn prepare_rewrites<I>(
        &self,
        request: &RevisionRewriteTransitionRequest<'_, I>,
    ) -> Result<PreparedRuntimeRevisionTransition, PhysicalExecutionError> {
        self.snapshot()?.prepare_rewrites(request)
    }

    fn prepare_rewrites_derived<I>(
        &self,
        endpoint: &DerivedRelationEndpoint,
        rewrites: &[RevisionRelationRewrite<'_, I>],
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PreparedRuntimeRevisionTransition, PhysicalExecutionError> {
        self.snapshot()?
            .prepare_rewrites_derived(endpoint, rewrites, registry)
    }

    pub fn prepare_mixed_revision(
        &self,
        request: &MixedRevisionTransitionRequest<'_>,
    ) -> Result<PreparedRuntimeRevisionTransition, PhysicalExecutionError> {
        self.snapshot()?.prepare_mixed_revision(request)
    }

    pub fn prepare_full_revision(
        &self,
        request: &FullRevisionTransitionRequest<'_>,
    ) -> Result<PreparedRuntimeRevisionTransition, PhysicalExecutionError> {
        self.snapshot()?.prepare_full_revision(request)
    }

    pub fn prepare_revision_and_materializations(
        &self,
        request: &RevisionAndMaterializationsTransitionRequest<'_>,
    ) -> Result<PreparedRuntimeRevisionTransition, PhysicalExecutionError> {
        self.snapshot()?
            .prepare_revision_and_materializations(request)
    }

    fn prepare_materialization_configuration(
        &self,
        specs: &[RuntimeMaterializationSpec],
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PreparedMaterializationConfiguration, PhysicalExecutionError> {
        self.snapshot()?
            .prepare_materialization_configuration(specs, registry)
    }
}

impl RuntimeRevisionCell<kernel_revision::RowlessRevisionCandidate> {
    /// Consumes a full source-certified root into a physical-only Serving cell.
    /// This does not establish a durable COMMIT/ACK or enable write transitions.
    pub fn try_from_full_root(
        root: RuntimeRevisionBundle,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, PhysicalExecutionError> {
        Ok(Self::new(
            root.into_source_certified_rowless_root(registry)?,
        ))
    }
}

impl RuntimeRevisionCell<kernel_revision::Revision> {
    /// Consumes the sole published full root. A pinned reader prevents its
    /// destruction and therefore prevents rowless authority promotion.
    pub(crate) fn into_rowless_source_certified(
        self,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RuntimeRevisionCell<kernel_revision::RowlessRevisionCandidate>, PhysicalExecutionError> {
        let state = self.root.into_inner().map_err(|_| PhysicalExecutionError::RuntimePublicationPoisoned)?;
        let RuntimeRevisionCellState::Serving(root) = state else {
            return Err(PhysicalExecutionError::RuntimeRecoveryRequired);
        };
        let owned = Arc::try_unwrap(root)
            .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
        Ok(RuntimeRevisionCell::new(owned.into_source_certified_rowless_root(registry)?))
    }
}
