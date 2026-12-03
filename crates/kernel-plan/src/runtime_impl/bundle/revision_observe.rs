impl RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate> {
    #[must_use]
    pub fn rowless_revision(&self) -> &kernel_revision::RowlessRevisionCandidate {
        &self.revision
    }

    #[must_use]
    pub fn physical_direct_root(&self) -> &crate::DirectRelationSetRoot {
        self.physical.as_ref()
    }

    #[must_use]
    pub fn root_version(&self) -> RuntimeRootVersion {
        self.root_identity.version
    }

    #[must_use]
    pub fn revision_id(&self) -> RevisionId {
        self.revision.id()
    }

    #[must_use]
    pub fn violation_state(&self) -> &RuntimeViolationState {
        &self.violation_state
    }


}

impl RuntimeRevisionBundle {
    /// Consumes the certified bundle without copying any base rows or derived
    /// state. The physical source is independently compared against the full
    /// semantic predecessor before its row payload is destroyed. This is NOT
    /// a durable publication/ACK operation.
    pub(crate) fn into_source_certified_rowless_root(
        self,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<
        RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
        PhysicalExecutionError,
    > {
        if self.physical.revision() != self.revision.id()
            || self.physical.semantic_context() != self.revision.semantic_context()
            || self.violation_state.revision != self.revision.id()
            || self.violation_state.semantic_revision != self.revision.semantic_revision()
            || self.violation_state.model_rule_witnesses != *self.revision.model_rule_witnesses()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        self.violation_state.require_zero()?;
        if self.materializations.iter().any(|(_, state)| {
            matches!(state, RuntimeMaterializationState::Maintained(_))
        }) {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        }
        self.certify_relation_layout_registry()?;
        self.physical.certify_revision(&self.revision, registry)?;
        let Self {
            root_identity,
            gamma_build_policy,
            revision,
            violation_state,
            physical,
            source_epoch_token403: _,
            relation_layouts,
            historical,
            materialization_specs,
            materializations,
            materialization_dependencies,
            materializations_by_relation,
        } = self;
        let mut revision = revision.into_rowless_candidate();
        let reader = PinnedDirectRelationRead::bind(physical.as_ref(), revision.id())?;
        revision.bind_native_reference_orders1117(&reader).map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
        Ok(RuntimeRevisionBundle {
            root_identity,
            gamma_build_policy,
            revision,
            violation_state,
            source_epoch_token403: SourceEpochRootToken403::issue(&(physical)),
            physical,
            relation_layouts,
            historical,
            materialization_specs,
            materializations,
            materialization_dependencies,
            materializations_by_relation,
        })
    }

    #[cfg(test)]
    pub(crate) fn cont165_install_native_i64_for_test(
        &mut self,
        binding: crate::I64IndexBinding,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        self.physical = self.physical.with_i64_index(binding, registry)?;
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn cont166_install_native_quotient_for_test(
        &mut self,
        binding: crate::SemanticIndexBinding,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        self.physical = self.physical.with_quotient_factor(binding, registry)?;
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn cont167_install_native_statistics_for_test(
        &mut self,
        binding: crate::SemanticIndexBinding,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        self.physical = self
            .physical
            .with_semantic_statistics167(binding, registry)?;
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn cont168_mark_managed_for_test(&mut self, item: crate::UnifiedArtifactId) {
        let mut managed = self.physical.advisor_provenance168().clone();
        managed.insert(item);
        self.physical = self
            .physical
            .with_advisor_provenance168(managed)
            .expect("test artifact must already exist in the direct owner");
    }

    #[cfg(test)]
    pub(crate) fn cont168_install_native_observable_for_test(
        &mut self,
        binding: crate::SemanticIndexBinding,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        self.physical = self.physical.with_observable170(binding, registry)?;
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn cont171_install_native_row_occurrence_for_test(
        &mut self,
        binding: crate::SemanticIndexBinding,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        self.physical = self.physical.with_row_occurrence171(binding, registry)?;
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn cont172_install_native_qcn_for_test(
        &mut self,
        binding: crate::semantic_quotient_physical::SemanticQuotientSupportBinding,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<bool, PhysicalExecutionError> {
        self.physical = self.physical.with_quotient_support172(binding, registry)?;
        Ok(true)
    }

    #[must_use]
    pub const fn revision(&self) -> &kernel_revision::Revision {
        &self.revision
    }

    #[must_use]
    pub const fn violation_state(&self) -> &RuntimeViolationState {
        &self.violation_state
    }

    #[must_use]
    pub const fn revision_id(&self) -> RevisionId {
        self.revision.id()
    }

    #[must_use]
    pub const fn root_version(&self) -> RuntimeRootVersion {
        self.root_identity.version
    }

    #[must_use]
    pub fn physical_direct_root(&self) -> &crate::DirectRelationSetRoot {
        self.physical.as_ref()
    }

    pub(crate) fn physical_direct_root_arc_for_checkpoint372(
        &self,
    ) -> std::sync::Arc<crate::DirectRelationSetRoot> {
        std::sync::Arc::clone(&self.physical)
    }

    #[cfg(test)]
    pub(crate) fn physical_direct_root_arc_for_test326(
        &self,
    ) -> std::sync::Arc<crate::DirectRelationSetRoot> {
        std::sync::Arc::clone(&self.physical)
    }

    pub(crate) fn durable_physical_checkpoint188(
        &self,
    ) -> Result<kernel_durability::DurablePhysicalCheckpointImage, PhysicalExecutionError> {
        if self.physical.revision() != self.revision.id()
            || self.physical.semantic_context() != self.revision.semantic_context()
            || self.physical.relation_count()
                != self.revision.semantic_context().schema.relations().count()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        self.certify_relation_layout_registry()?;
        let relations = self.physical.durable_physical_images324()?;
        Ok(kernel_durability::DurablePhysicalCheckpointImage {
            revision: self.revision.id(),
            schema_revision: self.revision.semantic_context().schema.revision,
            relations,
        })
    }

    #[cfg(test)]
    pub(crate) fn cont334_replace_physical_for_test(
        &mut self,
        physical: Arc<crate::DirectRelationSetRoot>,
    ) {
        self.physical = physical;
    }

    /// Prepare an *exclusive* direct physical cut-over candidate from this
    /// authoritative runtime revision. This method never retains the candidate
    /// in the existing bundle: callers must replace the physical owner under
    /// the one RuntimeRevisionCell CAS, never publish it as a second cell.
    ///
    /// Import sparse physical slots, generations, free-list and FIFO exactly
    /// from the source; a logical-only bootstrap is not sufficient after reuse.
    /// The returned candidate is transient until exclusive global CAS adoption.
    pub fn prepare_exclusive_direct_cutover(
        &self,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Arc<crate::DirectRelationSetRoot>, PhysicalExecutionError> {
        self.physical.certify_revision(&self.revision, registry)?;
        // `certify_revision` above independently checks semantic rows against
        // the physical FIFO, B1 occurrences and exact generational locators.
        // No duplicate locator map exists to cross-compare in this layer.
        self.certify_relation_layout_registry()?;
        Ok(Arc::clone(&self.physical))
    }

    fn import_native_physical_for_exclusive_bootstrap182(
        revision: &kernel_revision::Revision,
        physical: &PhysicalStore,
        relation_layouts: &PersistentOrdMap<SemanticId, LayoutBinding>,
        relation_authorities: &PersistentOrdMap<SemanticId, Arc<BootstrapRelationAuthority>>,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Arc<crate::DirectRelationSetRoot>, PhysicalExecutionError> {
        if relation_authorities.len() != relation_layouts.len()
            || relation_authorities.len() != revision.semantic_context().schema.relations().count()
            || physical.revision() != Some(revision.id())
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        // An exclusive candidate must not lose unsupported native authority.
        // This is a source-closed admission guard, not a permanent shadow.
        let provenance = physical.direct_admission_inventory168()?;
        let mut exact_roots = Vec::with_capacity(relation_authorities.len());
        for definition in revision.semantic_context().schema.relations() {
            let id = definition.id;
            let authority = relation_authorities
                .get(&id)
                .ok_or(PhysicalExecutionError::MissingRuntimeRelationBinding(id))?;
            if authority.base.revision() != revision.id()
                || authority.base.relation() != id
                || authority.base.semantic_context() != revision.semantic_context()
                || authority.base.schema_binding() != revision.schema_binding()
                || authority.base.result_type()
                    != &RelExpr::Scan(id).typecheck(revision.semantic_context(), registry)?
            {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(id));
            }
            let layout = *relation_layouts
                .get(&id)
                .ok_or(PhysicalExecutionError::MissingRuntimeRelationBinding(id))?;
            let image = physical.direct_physical_image160(id, layout)?;
            let native = physical.installed(id, layout)?;
            let layout_kind = match &native.data {
                NativeRelation::RowStore { .. } => {
                    kernel_durability::DurableRelationLayoutKind::RowStore
                }
                NativeRelation::Columnar { .. } => {
                    kernel_durability::DurableRelationLayoutKind::ValueColumnar
                }
                NativeRelation::I64Columnar { .. } => {
                    kernel_durability::DurableRelationLayoutKind::I64Columnar
                }
                NativeRelation::TypedColumnar { .. } => {
                    kernel_durability::DurableRelationLayoutKind::TypedColumnar
                }
            };
            let imported = crate::DirectRelationRoot::import_runtime_source160(
                &authority.base,
                layout,
                layout_kind,
                image,
            )?;
            let physical = physical.logical_rows_with_handles(id, layout)?;
            let handles = authority.base.occurrence_handles_in_logical_order();
            let shared = revision.state().model.relations.get_shared(&id);
            let logical_rows = shared
                .map(kernel_model::SharedRelationRows::materialize_owned)
                .unwrap_or_default();
            if physical.len() != handles.len() || logical_rows.len() != handles.len() {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(id));
            }
            for (position, (&handle, (physical_id, row))) in
                handles.iter().zip(&physical).enumerate()
            {
                if authority.locations.get(&handle) != Some(physical_id)
                    || imported.physical_id(handle) != Some(*physical_id)
                    || imported.row(handle).as_ref() != Some(row)
                    || logical_rows.get(position) != Some(row)
                    || shared
                        .filter(|rows| rows.is_carrier_owned())
                        .is_some_and(|carriers| {
                            carriers
                                .carrier_at(position)
                                .map(|carrier| carrier.occurrence())
                                != Some(handle)
                        })
                {
                    return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(id));
                }
            }
            // CONT177: admit the exact *byte* physical roundtrip in addition
            // to the source-native in-memory physical/B1 reconstruction.
            // This is transient cut-over certification, not a retained shadow
            // and not the public WAL/recovery publication path.
            let physical_bytes = imported.checkpoint_physical_image1032()?;
            let recovered = imported.restore_durable_physical187(&physical_bytes, registry)?;
            if recovered.ordered()? != imported.ordered()? {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(id));
            }
            exact_roots.push(imported);
        }
        let mut direct = if exact_roots.is_empty() {
            crate::DirectRelationSetRoot::empty_runtime_catalog182(
                revision.id(),
                revision.semantic_context(),
            )
        } else {
            crate::DirectRelationSetRoot::assemble(exact_roots)?
        };
        // Transfer installed native I64 index authority into the SAME direct
        // physical catalog. This is a transient migration candidate only;
        // the RuntimeRevisionBundle continues publishing PhysicalStore until
        // every other artifact family and WAL consumer is ported.
        for binding in physical.direct_i64_index_bindings165() {
            direct = direct.with_i64_index(binding, registry)?;
            physical.certify_direct_i64_index165(binding, &direct)?;
        }
        for binding in physical.direct_quotient_factor_bindings166() {
            direct = direct.with_quotient_factor(binding.clone(), registry)?;
            physical.certify_direct_quotient_factor166(
                &binding,
                &direct,
                revision.semantic_context(),
                registry,
            )?;
        }
        for binding in physical.direct_semantic_statistics_bindings167() {
            direct = direct.with_semantic_statistics167(binding.clone(), registry)?;
            physical.certify_direct_statistics167(
                &binding,
                &direct,
                revision.semantic_context(),
                registry,
            )?;
        }
        let encoded = crate::storage_impl::DirectSemanticEncodedAuthority169::import(
            &physical,
            &direct,
            revision.semantic_context(),
            registry,
        )?;
        direct = direct.with_semantic_encoding169(encoded)?;
        for binding in physical.direct_observable_bindings170() {
            direct = direct.with_observable170(binding.clone(), registry)?;
            physical.certify_direct_observable170(
                &binding,
                &direct,
                revision.semantic_context(),
                registry,
            )?;
        }
        for binding in physical.direct_row_occurrence_bindings171() {
            direct = direct.with_row_occurrence171(binding.clone(), registry)?;
            physical.certify_direct_row_occurrence171(
                &binding,
                &direct,
                revision.semantic_context(),
                registry,
            )?;
        }
        for binding in physical.direct_quotient_support_bindings172() {
            direct = direct.with_quotient_support172(binding.clone(), registry)?;
            physical.certify_direct_quotient_support172(&binding, &direct)?;
        }
        direct = direct.with_advisor_provenance168(provenance)?;
        // Durable metadata is a real read consumer of the native owner.
        // Certify exact recipe and encoded SAMF-core parity before accepting
        // the direct aggregate as a possible exclusive replacement.
        let mut expected_specs = physical.durable_physical_artifact_specs();
        for (&relation, &layout) in relation_layouts {
            let installed = physical.installed(relation, layout)?;
            let kind = match &installed.data {
                NativeRelation::RowStore { .. } => DurableRelationLayoutKind::RowStore,
                NativeRelation::Columnar { .. } => DurableRelationLayoutKind::ValueColumnar,
                NativeRelation::I64Columnar { .. } => DurableRelationLayoutKind::I64Columnar,
                NativeRelation::TypedColumnar { .. } => DurableRelationLayoutKind::TypedColumnar,
            };
            expected_specs.push(DurablePhysicalArtifactSpec::RelationLayout {
                relation,
                layout_id: layout.id.0,
                kind,
            });
        }
        expected_specs.sort();
        expected_specs.dedup();
        if direct.durable_physical_artifact_specs176() != expected_specs
            || direct.durable_artifact_cores176()?
                != physical.durable_artifact_cores(revision.id())?
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        if direct.revision() != revision.id()
            || direct.semantic_context() != revision.semantic_context()
            || direct.relation_count() != relation_authorities.len()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        Ok(direct)
    }

    #[cfg(test)]
    pub(crate) fn cont169_install_native_encoded_for_test(
        &mut self,
        binding: &crate::SemanticIndexBinding,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        self.physical = self
            .physical
            .with_observable170(binding.clone(), registry)?;
        Ok(())
    }

    #[must_use]
    pub fn relation_base_witness(&self, relation: SemanticId) -> Option<&RelationBaseWitness> {
        self.relation_base(relation)
    }


    fn prepare_repair_candidate(
        &self,
        candidate: RuntimeRepairCandidate,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> (
        Result<PreparedRuntimeRevisionTransition, PhysicalExecutionError>,
        Option<Box<RuntimeRepairObservationTransport>>,
    ) {
        match candidate {
            RuntimeRepairCandidate::RelationData {
                target_revision,
                mutations,
            } => {
                let mutation_refs = mutations
                    .iter()
                    .map(|mutation| RevisionRelationMutation {
                        relation: mutation.relation,
                        delta: &mutation.delta,
                        object_field_writes: &[],
                        authorization: kernel_durability::DurableRelationAuthorization::default(),
                    })
                    .collect::<Vec<_>>();
                (
                    self.prepare_revision(&RevisionTransitionRequest {
                        target_revision: &target_revision,
                        mutations: &mutation_refs,
                        registry,
                    }),
                    None,
                )
            }
            RuntimeRepairCandidate::FullRevision { target_revision } => (
                self.prepare_full_revision(&FullRevisionTransitionRequest {
                    target_revision: &target_revision,
                    registry,
                }),
                None,
            ),
            RuntimeRepairCandidate::TransportedFullRevision {
                target_revision,
                observation_transport,
            } => (
                self.prepare_full_revision(&FullRevisionTransitionRequest {
                    target_revision: &target_revision,
                    registry,
                }),
                Some(observation_transport),
            ),
        }
    }

    /// Searches a finite provider frontier for an exact observation-preserving
    /// repair. Provider generation is bounded policy; every candidate is
    /// checked by the ordinary transition path, VMF and OFC before selection.
    pub fn prepare_bounded_repair<P: RepairCandidateProvider>(
        &self,
        guard: &RuntimeObservationGuard,
        provider: &P,
        policy: RepairSearchPolicy,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RepairSearchOutcome, PhysicalExecutionError> {
        let candidates = provider.candidates(self, policy.max_candidates.saturating_add(1))?;
        if candidates.len() > policy.max_candidates {
            return Ok(RepairSearchOutcome::BudgetExceeded {
                supplied: candidates.len(),
                maximum: policy.max_candidates,
            });
        }

        let mut report = RepairSearchReport {
            supplied: candidates.len(),
            ..RepairSearchReport::default()
        };
        let mut accepted = Vec::new();
        for candidate in candidates {
            report.examined = report.examined.saturating_add(1);
            let (prepared, observation_transport) =
                self.prepare_repair_candidate(candidate, registry);
            let prepared = match prepared {
                Ok(prepared) => prepared,
                Err(
                    PhysicalExecutionError::CandidateViolationStateNonZero
                    | PhysicalExecutionError::LogicalRevisionMutationMismatch
                    | PhysicalExecutionError::Validation(_),
                ) => {
                    report.rejected_invalid = report.rejected_invalid.saturating_add(1);
                    continue;
                }
                Err(PhysicalExecutionError::SemanticContextTransitionRequiresRebuild) => {
                    report.rejected_transport = report.rejected_transport.saturating_add(1);
                    continue;
                }
                Err(error) => return Err(error),
            };

            let impact = match observation_transport.as_ref() {
                Some(transport) => {
                    guard.impact_prepared_transported(self, &prepared, transport, registry)
                }
                None => guard.impact_prepared(self, &prepared, registry),
            };
            let impact = match impact {
                Ok(impact) => impact,
                Err(
                    PhysicalExecutionError::SemanticContextTransitionRequiresRebuild
                    | PhysicalExecutionError::RepairObservationTransportMismatch
                    | PhysicalExecutionError::RepairTransport(_),
                ) => {
                    report.rejected_transport = report.rejected_transport.saturating_add(1);
                    continue;
                }
                Err(error) => return Err(error),
            };
            match impact {
                Impact::Unaffected => {
                    report.accepted = report.accepted.saturating_add(1);
                    accepted.push(prepared);
                }
                Impact::Changed | Impact::Unknown => {
                    report.rejected_observation_change =
                        report.rejected_observation_change.saturating_add(1);
                }
            }
        }

        Ok(match accepted.len() {
            0 => RepairSearchOutcome::NoRepair(report),
            1 => RepairSearchOutcome::Prepared {
                transition: accepted.pop().expect("length checked"),
                report,
            },
            valid_candidates => RepairSearchOutcome::Ambiguous {
                valid_candidates,
                report,
            },
        })
    }


}

impl<R> RuntimeRevisionBundle<R> {
    #[must_use]
    pub fn materialization(
        &self,
        id: kernel_types::MaterializationId,
    ) -> Option<&RuntimeMaterializationState> {
        self.materializations.get(&id)
    }

    #[must_use]
    pub const fn materializations(
        &self,
    ) -> &PersistentOrdMap<kernel_types::MaterializationId, RuntimeMaterializationState> {
        &self.materializations
    }

    #[must_use]
    pub fn durable_materialization_specs(&self) -> Vec<DurableMaterializationSpec> {
        self.materialization_specs
            .iter()
            .map(|(&id, query)| DurableMaterializationSpec {
                id,
                query: query.clone(),
            })
            .collect()
    }
}

// Every authoritative revision kind uses exactly one physical-backed observation
// and snapshot reader contract. Neither a full-model row iterator nor a special
// rowless observation implementation is allowed on the reader path.
impl<R: kernel_revision::RevisionSemanticAuthority> RuntimeRevisionBundle<R> {
    #[must_use]
    pub fn relation_layout(&self, relation: SemanticId) -> Option<LayoutBinding> {
        self.relation_layouts.get(&relation).copied()
    }

    /// Reader-visible revision for a runtime-owned maintained materialization.
    ///
    /// The bundle owns the globally published revision. A maintained plan's
    /// internal revision is only its dependency-frontier transition anchor, so
    /// an unrelated relation may advance the bundle without path-copying that
    /// plan merely to rewrite an otherwise irrelevant revision tag.
    #[must_use]
    pub fn materialization_revision(
        &self,
        id: kernel_types::MaterializationId,
    ) -> Option<RevisionId> {
        self.materializations
            .contains_key(&id)
            .then_some(self.revision.id())
    }

    #[must_use]
    pub fn durable_physical_artifact_specs(&self) -> Vec<DurablePhysicalArtifactSpec> {
        self.physical.durable_physical_artifact_specs176()
    }
    /// Issues an ephemeral B1 source for the current catalog epoch. An inherited
    /// immutable leaf retains its original stamp and Arc; only the parent root
    /// may admit that source into a newer published revision.
    pub fn root_issued_relation_source(
        &self,
        relation: SemanticId,
    ) -> Result<RelationBaseWitness, PhysicalExecutionError> {
        if !self.source_epoch_token403.certifies(&self.physical) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        self.physical
            .pin_relation_epoch307(relation)?
            .admitted_b1_source330()
    }

    pub fn relation_scan_occurrence_seed(
        &self,
        relation: SemanticId,
    ) -> Result<Option<kernel_query::RelationScanOccurrenceSeed>, PhysicalExecutionError> {
        if self.physical.relation(relation).is_none() {
            return Ok(None);
        }
        let admitted = self.root_issued_relation_source(relation)?;
        Ok(Some(admitted.logical_scan_occurrence_seed()?))
    }


    /// The runtime-level relation observation admission: one physical source,
    /// one exact source-epoch allocation token, and matching schema layouts.
    /// This borrows the unique physical owner; it does not create a row catalog
    /// or admit any independently reconstructed/equal-payload root. Writers
    /// separately obtain the B1/P08 receipt once from this same pinned root.
    pub(crate) fn admitted_relation_reader409(
        &self,
        relations: impl IntoIterator<Item = SemanticId>,
    ) -> Result<PinnedDirectRelationRead<'_>, PhysicalExecutionError> {
        let reader = PinnedDirectRelationRead::bind_with_expected_layouts(
            self.physical.as_ref(),
            &self.revision,
            relations,
            |relation| self.relation_layouts.get(&relation).copied(),
        )?;
        if !self.source_epoch_token403.certifies(&self.physical) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        Ok(reader)
    }

    /// Captures one exact OFC observation fiber against this immutable runtime
    /// root. The returned guard is root/revision bound and can later classify
    /// prepared transitions without trusting caller-provided dependency sets.
    pub fn observe_query(
        &self,
        query: &RelExpr,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RuntimeObservationGuard, PhysicalExecutionError> {
        let physical_view = self.admitted_relation_reader409(query.scan_relations())
            .map_err(|error| match error {
                PhysicalExecutionError::InvalidRevisionTransition => PhysicalExecutionError::Query(
                    kernel_query::RelQueryError::InvalidRevisionTransition,
                ),
                other => other,
            })?;
        Ok(RuntimeObservationGuard {
            source_identity: self.root_identity,
            source_revision: self.revision.id(),
            guard: RelObservationGuard::observe_bound(
                query,
                &physical_view,
                self.revision.semantic_context(),
                registry,
                Some(self.revision.schema_binding()),
            )?,
        })
    }

}

impl<R: kernel_revision::RevisionSemanticAuthority> RuntimeRevisionSnapshot<R> {
    /// Issues one coherent source binding for a query or transaction read set.
    /// Admission checks the exact immutable Physical root, source revision,
    /// semantic context and layouts for all supplied relation identities.
    pub fn bind_source_epoch(
        &self,
        relations: impl IntoIterator<Item = SemanticId>,
    ) -> Result<SourceEpochBinding<'_>, PhysicalExecutionError> {
        let reader = self.root.admitted_relation_reader409(relations)?;
        Ok(SourceEpochBinding {
            reader,
            schema_binding: self.root.revision.schema_binding(),
            root_version: self.root.root_identity.version,
        })
    }

    pub fn observe_query(
        &self,
        query: &RelExpr,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RuntimeObservationGuard, PhysicalExecutionError> {
        self.root.observe_query(query, registry)
    }

    pub fn pinned_relation_reader(
        &self,
    ) -> Result<PinnedDirectRelationRead<'_>, kernel_query::RelQueryError> {
        if !self.certifies_source_epoch593() {
            return Err(kernel_query::RelQueryError::InvalidRevisionTransition);
        }
        PinnedDirectRelationRead::bind(self.root.physical.as_ref(), self.root.revision.id())
    }
}
