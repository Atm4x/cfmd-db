fn pass653_profile_derive_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("CFMD_PASS653_PROFILE").is_some())
}

impl<R> RuntimeRevisionSnapshot<R> {
    #[must_use]
    pub fn root(&self) -> &RuntimeRevisionBundle<R> {
        self.root.as_ref()
    }

    #[cfg(test)]
    pub(crate) fn physical_root_for_test588(&self) -> std::sync::Arc<crate::DirectRelationSetRoot> {
        std::sync::Arc::clone(&self.root.physical)
    }

    #[must_use]
    pub fn root_version(&self) -> RuntimeRootVersion {
        self.root.root_identity.version
    }

}

/// A source-relative, rank-addressed Physical/B1 read for plan formation.
/// No lookup touches Revision.state().model.relations. The position is resolved
/// through the same immutable occurrence certificate as the stable handle.
impl<R: kernel_revision::RevisionSemanticAuthority> RuntimeRevisionSnapshot<R> {
    /// One source-epoch predicate for every source-issued snapshot projection.
    /// Matching revision IDs and equal data cannot replace the root token.
    fn certifies_source_epoch593(&self) -> bool {
        self.root.physical.revision() == self.root.revision.id()
            && self.root.physical.semantic_context() == self.root.revision.semantic_context()
            && self.root.source_epoch_token403.certifies(&self.root.physical)
    }

    /// Equality of issued Physical/B1 authority, including both semantic
    /// bindings. An equal Arc without a valid revision/context is not a lease.
    pub fn same_pinned_physical486(&self, other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.root.physical, &other.root.physical)
            && self.certifies_source_epoch593()
            && other.certifies_source_epoch593()
    }

    /// A coherent pinned Physical/B1 witness, also available for rowless roots.
    /// Neither full Revision nor a retained second relation world is needed.
    #[must_use]
    pub fn source_relation_b1_witness475(
        &self, relation: SemanticId,
    ) -> Option<&kernel_query::RelationBaseWitness> {
        if !self.certifies_source_epoch593() {
            return None;
        }
        self.root.physical.relation_roots()
            .get(&relation).map(|authority| authority.occurrence())
    }

    /// Semantic/schema projection on the same pinned root as the B1 reader.
    /// Independent of the concrete full/rowless revision representation.
    #[must_use]
    pub fn source_semantic_context460(&self) -> &kernel_schema::SemanticContext {
        self.root.revision.semantic_context()
    }

    #[must_use]
    pub fn source_revision_id460(&self) -> RevisionId {
        self.root.revision.id()
    }

    #[must_use]
    pub fn source_row_by_b1_rank459(
        &self,
        relation: SemanticId,
        rank: usize,
    ) -> Option<Vec<Value>> {
        if !self.certifies_source_epoch593() {
            return None;
        }
        let physical = self.root.physical.relation(relation)?;
        let handle = physical.occurrence().occurrence_handle_at_position(rank)?;
        physical.row(handle)
    }
}

/// A pinned semantic non-relation projection usable with full or rowless
/// runtime roots. Epoch/schema disagreement rejects rather than routing to
/// another retained relation authority.
impl<R: kernel_revision::RevisionNonRelationAuthority> RuntimeRevisionSnapshot<R> {
    #[must_use]
    pub fn source_non_relation_view462(&self) -> Option<kernel_model::ModelNonRelationView<'_>> {
        if !self.certifies_source_epoch593() {
            return None;
        }
        Some(self.root.revision.source_non_relation_view())
    }

    #[must_use]
    pub fn source_non_relation_state462(&self) -> Option<kernel_model::ModelNonRelationState> {
        if !self.certifies_source_epoch593() {
            return None;
        }
        Some(self.root.revision.clone_source_non_relation_state())
    }

    #[must_use]
    pub fn source_schema_binding462(&self) -> &kernel_semantics::SchemaBinding {
        self.root.revision.schema_binding()
    }
}

/// Issued from one immutable Physical + semantic root. There is no new row
/// authority: only the non-relation state and already-certified Γ/M witnesses
/// are copied/shared, and a mismatched pinned epoch fails closed.
impl<R: kernel_revision::RevisionRowlessProjectionAuthority> RuntimeRevisionSnapshot<R> {
    #[must_use]
    pub fn source_issued_rowless_projection464(&self) -> Option<kernel_revision::RowlessRevisionCandidate> {
        if !self.certifies_source_epoch593() {
            return None;
        }
        let projection = self.root.revision.clone_source_rowless_projection464();
        if projection.id() != self.root.physical.revision()
            || projection.semantic_context() != self.root.physical.semantic_context()
            || projection.schema_binding() != self.root.revision.schema_binding()
        {
            return None;
        }
        Some(projection)
    }
}

impl<R> std::ops::Deref for RuntimeRevisionSnapshot<R> {
    type Target = RuntimeRevisionBundle<R>;

    fn deref(&self) -> &Self::Target {
        self.root.as_ref()
    }
}

impl RuntimeRevisionSnapshot<kernel_revision::Revision> {
    /// Pin only one rowless semantic projection and the *same* immutable
    /// Physical/B1 source. Unlike an ordinary full snapshot clone this does
    /// not retain a second full Revision world in a long-lived Plan.
    pub fn pinned_rowless_source486(
        &self,
    ) -> Option<RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>> {
        let revision = self.source_issued_rowless_projection464()?;
        let full = self.root.as_ref();
        let rowless = RuntimeRevisionBundle {
            root_identity: full.root_identity,
            gamma_build_policy: full.gamma_build_policy,
            revision,
            violation_state: full.violation_state.clone(),
            physical: std::sync::Arc::clone(&full.physical),
            source_epoch_token403: full.source_epoch_token403.clone(),
            relation_layouts: full.relation_layouts.clone(),
            historical: full.historical.clone(),
            materialization_specs: full.materialization_specs.clone(),
            materializations: full.materializations.clone(),
            materialization_dependencies: full.materialization_dependencies.clone(),
            materializations_by_relation: full.materializations_by_relation.clone(),
        };
        Some(RuntimeRevisionSnapshot { root: std::sync::Arc::new(rowless) })
    }

    /// Compatibility-only weak lease: full revision consumers may use the
    /// live source while it exists, but a Plan never pins that full owner.
    pub fn weak_full_source486(&self) -> std::sync::Weak<RuntimeRevisionBundle> {
        std::sync::Arc::downgrade(&self.root)
    }

    pub fn upgrade_full_source486(
        weak: &std::sync::Weak<RuntimeRevisionBundle>,
    ) -> Option<Self> {
        weak.upgrade().map(|root| Self { root })
    }
}

impl RuntimeRevisionSnapshot {
    /// RND-PROFILE 2026-10-11 / singleton 20k, CFMD_PASS653_PROFILE=1 (us medians):
    /// total ~13.49; setup ~0.14; patch ~12.02; final build ~1.13.
    /// Source: RND profile_on.log/summary_on.csv; per-step metrics, not universal timings.
    fn derive_relation_transition_artifact(
        &self,
        target_revision: RevisionId,
        mutations: &[RevisionRelationMutation<'_>],
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<DerivedRelationEndpoint, RuntimeRevisionDerivationError> {
        let (revision, evidence) = self.derive_rooted_relation_transition_core(
            target_revision,
            mutations,
            registry,
            |mut candidate, id, registry, reader| {
                if !mutations.is_empty() {
                    candidate.certify_pending_rooted_rules_from_source(id, registry, reader)?;
                }
                candidate.build_with_carrier_effect_from_source(id, registry, reader)
            },
        )?;
        Ok(DerivedRelationEndpoint {
            revision,
            evidence: DerivedRelationEvidence::SourceCertified(evidence),
        })
    }

    pub(crate) fn derive_rooted_rowless_relation_transition(
        &self,
        target_revision: RevisionId,
        mutations: &[RevisionRelationMutation<'_>],
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RootedRowlessRelationEndpoint, RuntimeRevisionDerivationError> {
        let (revision, evidence) = self.derive_rooted_relation_transition_core(
            target_revision,
            mutations,
            registry,
            |candidate, id, registry, reader| {
                candidate.build_rowless_with_carrier_effect_from_source(id, registry, reader)
            },
        )?;
        Ok(RootedRowlessRelationEndpoint { revision, evidence })
    }

    fn derive_rooted_relation_transition_core<T>(
        &self,
        target_revision: RevisionId,
        mutations: &[RevisionRelationMutation<'_>],
        registry: &kernel_semantics::SemanticRegistry,
        finalize: impl FnOnce(
            kernel_revision::RelationUpdateCandidate<'_>,
            RevisionId,
            &kernel_semantics::SemanticRegistry,
            &PinnedDirectRelationRead<'_>,
        ) -> Result<
            (T, Option<kernel_semantics::CarrierCommitEffect>),
            kernel_revision::RevisionError,
        >,
    ) -> Result<(T, SourceCertifiedRelationTransitionBatch), RuntimeRevisionDerivationError> {
        let profile = pass653_profile_derive_enabled();
        let total_started = profile.then(std::time::Instant::now);
        let setup_started = profile.then(std::time::Instant::now);
        let source = self.revision();
        let mut seen = BTreeSet::new();
        for mutation in mutations {
            if !seen.insert(mutation.relation) {
                return Err(
                    PhysicalExecutionError::DuplicateRelationMutation(mutation.relation).into(),
                );
            }
        }

        let rooted_cursor = self.root.admitted_relation_reader409(seen.iter().copied())?;
        let mut candidate = source.relation_update_candidate();
        let live = &source.state().lifecycle.entities;
        let setup_us = setup_started.map_or(0.0, |start| start.elapsed().as_secs_f64() * 1e6);
        let patch_started = profile.then(std::time::Instant::now);
        let mut transitions = BTreeMap::new();
        for mutation in mutations {
            if mutation.delta.inserted.iter().any(|row| {
                row.iter()
                    .any(|value| value.first_dangling_live_ref(live).is_some())
            }) {
                return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch.into());
            }
            let base = self.root.root_issued_relation_source(mutation.relation)?;
            let advance = candidate
                // CONT24 BLOCK-DECISION: logical derive.patch is ~12.02 us
                // in CONT23 20k low-overhead profile. Necessary effect:
                // one source-bound typed exact successor; this current call
                // chain is not a mathematically mandatory architecture.
                .patch_relation_delta_from_source(
                    mutation.relation,
                    target_revision,
                    mutation.delta,
                    &base,
                    mutation.validation_footprint(),
                    registry,
                    &rooted_cursor,
                )
                .map_err(RuntimeRevisionDerivationError::from)?;
            // Source-certified bridge from semantic occurrence identity into
            // the physical ID domain. No semantic key controls layout. The
            // physical allocator will independently verify generation/contents.
            let authority = self
                .root
                .physical
                .relation_roots()
                .get(&mutation.relation)
                .ok_or(PhysicalExecutionError::MissingRuntimeRelationBinding(
                    mutation.relation,
                ))?;
            let ids = advance
                .removed_handles()
                .iter()
                .map(|handle| {
                    authority.locations_map().get(handle).copied().ok_or(
                        PhysicalExecutionError::LogicalPhysicalStateMismatch(mutation.relation),
                    )
                })
                .collect::<Result<Vec<_>, _>>()?;
            transitions.insert(
                mutation.relation,
                SourceBoundOccurrenceIntent {
                    advance,
                    removed_physical: ids,
                },
            );
        }
        let patch_us = patch_started.map_or(0.0, |start| start.elapsed().as_secs_f64() * 1e6);
        let build_started = profile.then(std::time::Instant::now);
        let (revision, carrier_effect) =
            finalize(candidate, target_revision, registry, &rooted_cursor)
                .map_err(RuntimeRevisionDerivationError::from)?;
        let build_us = build_started.map_or(0.0, |start| start.elapsed().as_secs_f64() * 1e6);
        if profile {
            eprintln!(
                "PASS653_DERIVE_PROFILE|setup_us={setup_us:.3}|patch_us={patch_us:.3}|build_us={build_us:.3}|total_us={:.3}",
                total_started
                    .expect("profile timer enabled")
                    .elapsed()
                    .as_secs_f64()
                    * 1e6
            );
        }
        Ok((
            revision,
            SourceCertifiedRelationTransitionBatch {
                source_root: self.root.root_identity,
                transitions,
                carrier_effect,
            },
        ))
    }

    /// Derives the exact logical target produced by applying normalized relation deltas to this
    /// immutable source snapshot. This is read-only authority shared by product preview and the
    /// durable derived-relation commit path, so preview and publication cannot disagree about the
    /// logical endpoint.
    pub fn derive_relation_target_revision(
        &self,
        target_revision: RevisionId,
        mutations: &[RevisionRelationMutation<'_>],
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<kernel_revision::Revision, RuntimeRevisionDerivationError> {
        self.derive_relation_transition_artifact(target_revision, mutations, registry)
            .map(|artifact| artifact.revision)
    }
}

impl kernel_revision::RelationMutationSource for PinnedDirectRelationRead<'_> {
    fn source_revision(&self) -> RevisionId {
        self.revision()
    }

    fn row_at_handle(
        &self,
        relation: SemanticId,
        handle: kernel_types::StableRowHandle,
    ) -> Option<Vec<Value>> {
        // The admission is from the current catalog, including sparse epochs.
        self.relation(relation)
            .ok()?
            .source_row_for_handle356(handle)
    }
}

impl kernel_query::RelationReadSource for PinnedDirectRelationRead<'_> {
    fn visit_rows(
        &self,
        relation: SemanticId,
        visitor: &mut dyn FnMut(&[Value]) -> Result<(), kernel_query::RelQueryError>,
    ) -> Result<(), kernel_query::RelQueryError> {
        self.relation(relation)?.visit_logical_rows(visitor)
    }

    fn row_count(&self, relation: SemanticId) -> Result<usize, kernel_query::RelQueryError> {
        Ok(self.relation(relation)?.logical_row_count())
    }

    fn filter_equal(
        &self,
        relation: SemanticId,
        column: usize,
        value: &Value,
        equivalence: SemanticId,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Vec<kernel_query::Row>, kernel_query::RelQueryError> {
        self.relation(relation)?
            .filter_equal_rows(column, value, equivalence, context, registry)
    }
}

impl<R: kernel_revision::RevisionSemanticAuthority> kernel_query::RelationReadSource for RuntimeRevisionSnapshot<R> {
    fn visit_rows(
        &self,
        relation: SemanticId,
        visitor: &mut dyn FnMut(&[Value]) -> Result<(), kernel_query::RelQueryError>,
    ) -> Result<(), kernel_query::RelQueryError> {
        kernel_query::RelationReadSource::visit_rows(
            &self.pinned_relation_reader()?,
            relation,
            visitor,
        )
    }

    fn row_count(&self, relation: SemanticId) -> Result<usize, kernel_query::RelQueryError> {
        kernel_query::RelationReadSource::row_count(&self.pinned_relation_reader()?, relation)
    }

    fn filter_equal(
        &self,
        relation: SemanticId,
        column: usize,
        value: &Value,
        equivalence: SemanticId,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Vec<kernel_query::Row>, kernel_query::RelQueryError> {
        kernel_query::RelationReadSource::filter_equal(
            &self.pinned_relation_reader()?,
            relation,
            column,
            value,
            equivalence,
            context,
            registry,
        )
    }
}

// CONT355: model-rule compilation consumes exactly the same pinned physical
// relation cursor used by Factor, Γ and relational observations. The trait
// sits in kernel-validation (below kernel-revision): no plan -> revision cycle.
impl kernel_validation::RelationRuleSource for PinnedDirectRelationRead<'_> {
    fn pin_native_order1117(&self, relation: SemanticId) -> Option<kernel_model::PinnedRelationOrder1117> {
        Some(self.relation(relation).ok()?.pin_native_order1117())
    }

    fn visit_rule_rows(
        &self,
        relation: SemanticId,
        visitor: &mut dyn FnMut(&[Value]) -> Result<(), kernel_validation::RuleEvaluationError>,
    ) -> Result<(), kernel_validation::RuleEvaluationError> {
        use kernel_query::RelationReadSource;
        let mut evaluation_error = None;
        let result = self.visit_rows(relation, &mut |row| match visitor(row) {
            Ok(()) => Ok(()),
            Err(error) => {
                evaluation_error = Some(error);
                Err(kernel_query::RelQueryError::TypeMismatch)
            }
        });
        if let Some(error) = evaluation_error {
            return Err(error);
        }
        result.map_err(|_| kernel_validation::RuleEvaluationError::Semantic)
    }

    fn visit_rule_ranks1058(
        &self, relation: SemanticId, ranks: &mut dyn Iterator<Item = usize>,
        visitor: &mut dyn FnMut(usize, &[Value]) -> Result<(), kernel_validation::RuleEvaluationError>,
    ) -> Result<(), kernel_validation::RuleEvaluationError> {
        self.relation(relation).map_err(|_| kernel_validation::RuleEvaluationError::Semantic)?
            .visit_rule_ranks1058(ranks, visitor)
    }

}
