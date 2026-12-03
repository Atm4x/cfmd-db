fn pass652_diag_prepare_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("CFMD_PASS652_DIAG").is_some())
}

fn pass652_diag_prepare_stage(stage: &str, start: impl Into<Option<std::time::Instant>>) {
    if pass652_diag_prepare_enabled()
        && let Some(start) = start.into()
    {
        eprintln!(
            "CFMD_DIAG|layer=kernel_plan_prepare|stage={stage}|us={:.3}",
            start.elapsed().as_secs_f64() * 1e6
        );
    }
}

fn pass653_profile_prepare_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("CFMD_PASS653_PROFILE").is_some())
}

type CandidateMaterializationMap =
    PersistentOrdMap<kernel_types::MaterializationId, RuntimeMaterializationState>;



/// Physical-neutral output of the *active* source-certified B1 planner.
/// The precise source witness and its generational removal locators are
/// established before invoking any physical successor producer.
struct SourcePhysicalHandoff<'delta, 'proof> {
    relation: SemanticId,
    layout: LayoutBinding,
    delta: &'delta RelationDelta,
    advance: std::borrow::Cow<'proof, kernel_query::RelationBaseDeltaAdvance>,
    removed_physical: std::borrow::Cow<'proof, [PhysicalRowId]>,
}

/// Reuses the existing handoff vector as the ordered certificate set. No
/// second map, cloned row delta or duplicated removal-position array.
struct SourceAdvances1080<'delta, 'proof> {
    handoffs: Vec<SourcePhysicalHandoff<'delta, 'proof>, cfmd_allocator::NativeAllocation>,
}
impl<'delta, 'proof> SourceAdvances1080<'delta, 'proof> {
    fn from_handoffs(mut handoffs: Vec<SourcePhysicalHandoff<'delta, 'proof>, cfmd_allocator::NativeAllocation>) -> Self {
        for handoff in &mut handoffs { handoff.removed_physical = std::borrow::Cow::Borrowed(&[]); }
        handoffs.sort_unstable_by_key(|handoff| handoff.relation);
        Self { handoffs }
    }
    fn empty() -> Self { Self { handoffs: Vec::new_in(cfmd_allocator::NativeAllocation) } }
    fn len(&self) -> usize { self.handoffs.len() }
    fn get(&self, relation: &SemanticId) -> Option<&kernel_query::RelationBaseDeltaAdvance> {
        let index = self.handoffs.binary_search_by_key(relation, |handoff| handoff.relation).ok()?;
        Some(self.handoffs[index].advance.as_ref())
    }
    fn contains_key(&self, relation: &SemanticId) -> bool { self.get(relation).is_some() }
    fn removed_logical_for_full_endpoint(&self) -> BTreeMap<SemanticId, Vec<usize>> {
        self.handoffs.iter().map(|h| (h.relation, h.advance.removed_positions().to_vec())).collect()
    }
}

struct PreparedRelationTransitionEdge<'delta, 'proof> {
    source_advances405: SourceAdvances1080<'delta, 'proof>,
    physical_receipts196: Vec<PhysicalTransitionReceipt196>,
    p09_admission338: crate::direct_relation_root::RootIssuedP16Admission338,
    physical: Arc<crate::DirectRelationSetRoot>,
    resolved: BTreeMap<SemanticId, StorageResolvedRelationDelta>,
    carrier_effect: kernel_semantics::CarrierCommitEffect,
}

// CONT55: test-only, effect-driven physical mutation.  Importantly, this path
// does NOT construct RelationBaseWitness successor or publication authority.
// It is not yet a durable prepared transition.
#[cfg(test)]
#[derive(Debug)]
pub(crate) struct Cont55EffectOnlyEdge {
    pub(crate) physical: Arc<crate::DirectRelationSetRoot>,
    pub(crate) locations: crate::direct_relation_root::NativePhysicalLocations1655,
    pub(crate) carrier: kernel_semantics::CarrierCommitEffect,
    pub(crate) resolved: Option<StorageResolvedRelationDelta>,
    pub(crate) deferred: kernel_query::DeferredOccurrenceAuthority,
}

impl RuntimeRevisionBundle {
    /// New chain: exact B1 receipt -> independent PhysicalStore -> Carrier.
    /// No Γ/ordered/historical successor is formed here. The caller must NOT
    /// mistake this effect-only result for publishable crate::DirectRelationRoot.
    #[cfg(test)]
    pub(crate) fn cont55_prepare_effect_only_for_test(
        &self,
        relation: SemanticId,
        delta: &RelationDelta,
        target_revision: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Cont55EffectOnlyEdge, PhysicalExecutionError> {
        let authority = self.physical.relation_roots().get(&relation).ok_or(
            PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
        )?;
        let layout = *self.relation_layouts.get(&relation).ok_or(
            PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
        )?;
        let effect = authority.occurrence().derive_exact_occurrence_effect(target_revision, delta)?;
        if !effect.certifies(&authority.occurrence(), target_revision, delta) {
            return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
        }
        let removed_physical = effect.removed_handles().iter().map(|handle| {
            authority.locations_map().get(handle).copied().ok_or(
                PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
            )
        }).collect::<Result<Vec<_>, _>>()?;
        let deferred = effect.to_deferred_authority();
        let mutations = [RevisionRelationMutation {
                relation,
                delta,
                object_field_writes: &[],
                authorization: kernel_durability::DurableRelationAuthorization::default(),
            }];
        let handoffs = self.prepare_source_physical_handoffs180(
            &mutations, target_revision, registry, None,
        )?;
        let handoff = &handoffs[0];
        if handoff.removed_physical.as_ref() != removed_physical.as_slice()
            || handoff.layout != layout
        {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(relation));
        }
        let receipts = [(relation, delta, handoff.advance.as_ref())];
        let prepared = self.physical.prepare_from_receipts(target_revision, &receipts, registry)?;
        let physical_delta = prepared.physical_changes181(&receipts)?
            .remove(&relation)
            .ok_or(PhysicalExecutionError::LogicalPhysicalStateMismatch(relation))?;
        let physical = Arc::clone(prepared.successor());
        let resolved = if self.storage_resolved_relations_for_touched(
            &BTreeSet::from([relation]),
        ).contains(&relation) {
            Some(PhysicalStore::storage_resolved_relation_delta(
                relation, delta, &physical_delta,
                self.revision.semantic_context(), registry, Some(self.revision.schema_binding()),
            )?)
        } else {
            None
        };
        let mut locations = authority.locations_map().clone();
        for handle in effect.removed_handles() { locations.remove(handle); }
        if effect.inserted_handles().len() != physical_delta.inserted.len() {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(relation));
        }
        for (&handle, (id, _)) in effect.inserted_handles().iter().zip(&physical_delta.inserted) {
            locations.insert(handle, *id);
        }
        let mut mutations = Vec::new();
        Self::append_relation_carrier_mutations(
            self.revision.id(), target_revision, relation, &physical_delta,
            effect.removed_handles(), effect.inserted_handles(), &mut mutations,
        );
        Ok(Cont55EffectOnlyEdge {
            physical,
            locations,
            carrier: kernel_semantics::CarrierCommitEffect::new(
                self.revision.id(), target_revision, mutations,
            ),
            resolved,
            deferred,
        })
    }

    /// Timing control with the identical physical/Carrier work plus old eager witness.
    #[cfg(test)]
    pub(crate) fn cont55_old_eager_edge_for_test(
        &self,
        relation: SemanticId,
        delta: &RelationDelta,
        target: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        let mutations = [RevisionRelationMutation {
            relation, delta, object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }];
        let eager = self.prepare_relation_transition_edge(&mutations, target, registry, None, None, false, false)?;
        std::hint::black_box(eager);
        Ok(())
    }

    /// Check the exact physical/Carrier/evidence equality before accepting
    /// an effect-only B1->physical handoff. Only the eager successor differs.
    #[cfg(test)]
    pub(crate) fn cont55_verify_effect_parity_for_test(
        &self,
        relation: SemanticId,
        delta: &RelationDelta,
        target: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        let mutations = [RevisionRelationMutation {
            relation,
            delta,
            object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }];
        let original = self.prepare_relation_transition_edge(&mutations, target, registry, None, None, false, false)?;
        assert!(original.physical_receipts196.is_empty());
        let retained = self.prepare_relation_transition_edge(
            &mutations, target, registry, None, None, false, true,
        )?;
        assert_eq!(retained.physical, original.physical);
        assert_eq!(retained.resolved, original.resolved);
        assert_eq!(retained.carrier_effect, original.carrier_effect);
        assert_eq!(retained.physical_receipts196.len(), 1);
        let encoded = retained.physical_receipts196[0].encode()?;
        let decoded = PhysicalTransitionReceipt196::decode(relation, &encoded)
            .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
        assert_eq!(decoded, retained.physical_receipts196[0]);
        let short = self.cont55_prepare_effect_only_for_test(relation, delta, target, registry)?;
        assert_eq!(short.physical, original.physical, "physical successor");
        assert_eq!(short.carrier, original.carrier_effect, "Carrier effect");
        assert_eq!(short.resolved.as_ref(), original.resolved.get(&relation), "resolved delta");
        let frozen = short.deferred.materialize(registry)?;
        let old_witness = &original.physical.relation_roots().get(&relation).expect("successor").occurrence();
        assert_eq!(short.deferred.occurrence_count(), old_witness.occurrence_count());
        assert_eq!(short.deferred.handles_in_logical_order(), old_witness.occurrence_handles_in_logical_order());
        assert_eq!(frozen.occurrence_handles_in_logical_order(), old_witness.occurrence_handles_in_logical_order());
        for (rank, handle) in old_witness.occurrence_handles_in_logical_order().iter().enumerate() {
            assert_eq!(short.deferred.logical_position_of_handle(*handle), Some(rank));
        }
        for handle in self.physical.relation_roots().get(&relation).expect("source").occurrence().occurrence_handles_in_logical_order() {
            assert_eq!(short.deferred.logical_position_of_handle(handle), old_witness.logical_position_of_handle(handle));
        }
        let independent = self.physical.relation_roots().get(&relation).expect("source")
            .occurrence().derive_exact_occurrence_effect(target, delta)?.to_deferred_authority();
        assert!(!short.deferred.same_branch(&independent), "sibling branch cannot share authority");
        assert!(short.deferred.same_branch(&short.deferred.clone()), "snapshot must retain branch authority");
        assert_eq!(
            &short.locations,
            original.physical.relation_roots().get(&relation).expect("successor").locations_map(),
            "semantic->physical locations",
        );
        // CONT57: real B1->PhysicalStore->Carrier receipt is sufficient to
        // advance the Gamma authoritative Carrier reader without an eager
        // successor witness. The old eager witness is used solely as oracle.
        if let Some(rows) = self.revision.state().model.relations.get_shared(&relation)
            && rows.is_carrier_owned()
        {
            use kernel_semantics::CarrierMutation;
            let source = &self.physical.relation_roots().get(&relation).expect("source").occurrence();
            let receipt = source.derive_exact_occurrence_effect(target, delta)?;
            let inserted_carriers = short.carrier.mutations().iter().filter_map(|mutation| {
                match mutation {
                    CarrierMutation::Create { new }
                        if new.owner() == kernel_model::CarrierOwner::Relation(relation) =>
                    {
                        Some(std::sync::Arc::clone(new))
                    }
                    _ => None,
                }
            }).collect::<Vec<_>>();
            let target_rows = rows.patch_carriers_persistent(
                relation, receipt.removed_positions(), inserted_carriers,
            ).ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            let current = kernel_query::gamma_primary_cfmd::GammaAuthoritativeRowView::bind(
                source, rows,
            )?;
            let eager_view = current.successor_from_revision_rows(
                relation, source, old_witness, &target_rows, &short.carrier,
            )?;
            let deferred_view = current.successor_from_deferred_revision_rows(
                relation, source, &short.deferred, &target_rows, &short.carrier,
            )?;
            assert_eq!(deferred_view, eager_view, "Gamma authoritative Carrier parity");
        }
        Ok(())
    }



    /// Certify one immutable source transition before preparing physical mutations.


    /// Exercise the same authoritative B1/physical-ID handoff which feeds
    /// production prepare, with the direct successor as the only physical
    /// producer in this test. The native owner is not retained in the result.
    #[cfg(test)]
    pub(crate) fn cont180_prepare_from_active_source_on_direct_for_test(
        &self,
        source: &Arc<crate::DirectRelationSetRoot>,
        mutations: &[RevisionRelationMutation<'_>],
        target_revision: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<crate::DirectRelationSetCandidate, PhysicalExecutionError> {
        if source.revision() != self.revision.id()
            || source.semantic_context() != self.revision.semantic_context()
        {
            return Err(PhysicalExecutionError::RevisionBindingMismatch);
        }
        let handoffs = self.prepare_source_physical_handoffs180(
            mutations, target_revision, registry, None,
        )?;
        for handoff in &handoffs {
            let direct = source.relation(handoff.relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(handoff.relation),
            )?;
            let authority = self.physical.relation_roots().get(&handoff.relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(handoff.relation),
            )?;
            if direct.layout() != handoff.layout
                || direct.occurrence() != authority.occurrence()
                || handoff.advance.removed_handles().len() != handoff.removed_physical.len()
                || handoff.advance.removed_handles().iter()
                    .zip(handoff.removed_physical.iter())
                    .any(|(&handle, &id)| direct.physical_id(handle) != Some(id))
            {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(handoff.relation));
            }
        }
        let changes = handoffs.iter().map(|handoff| (
            handoff.relation, handoff.delta, handoff.advance.as_ref(),
        )).collect::<Vec<_>>();
        source.prepare_from_receipts(target_revision, &changes, registry)
    }

    /// Source B1/ID plan -> one physical producer -> authoritative derived effects.


    /// The ACTIVE Carrier, locator and maintained-query transition. The only
    /// physical input is a source-certified effect from exactly one producer.
    /// Direct and native owners share this code; neither builds a second B1.


    #[cfg(test)]
    pub(crate) fn cont181_certify_direct_write_effects_from_active_source(
        &self,
        direct: &Arc<crate::DirectRelationSetRoot>,
        mutations: &[RevisionRelationMutation<'_>],
        target_revision: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        if direct.revision() != self.revision.id()
            || direct.semantic_context() != self.revision.semantic_context()
        {
            return Err(PhysicalExecutionError::RevisionBindingMismatch);
        }
        let handoffs = self.prepare_source_physical_handoffs180(
            mutations, target_revision, registry, None,
        )?;
        for handoff in &handoffs {
            let source = direct.relation(handoff.relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(handoff.relation),
            )?;
            if source.layout() != handoff.layout
                || source.occurrence() != self.physical.relation_roots().get(&handoff.relation)
                    .ok_or(PhysicalExecutionError::MissingRuntimeRelationBinding(handoff.relation))?.occurrence()
                || handoff.advance.removed_handles().iter()
                    .zip(handoff.removed_physical.iter())
                    .any(|(&handle, &id)| source.physical_id(handle) != Some(id))
            {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(handoff.relation));
            }
        }
        let receipts = handoffs.iter().map(|h| (
            h.relation, h.delta, h.advance.as_ref(),
        )).collect::<Vec<_>>();
        let candidate = direct.prepare_from_receipts(target_revision, &receipts, registry)?;
        let direct_effects = candidate.physical_changes181(&receipts)?;
        let changes = handoffs.iter().map(|h| Ok((
            h.relation, h.layout,
            direct_effects.get(&h.relation).ok_or(
                PhysicalExecutionError::LogicalPhysicalStateMismatch(h.relation),
            )?.clone(),
        ))).collect::<Result<Vec<_>, PhysicalExecutionError>>()?;
        let touched = handoffs.iter().map(|h| h.relation).collect::<BTreeSet<_>>();
        let (direct_resolved, direct_carrier) =
            self.assemble_source_physical_effects181(
                &handoffs, &changes, target_revision, registry,
                &candidate, &touched, None,
            )?;
        let native = self.prepare_relation_transition_edge(
            mutations, target_revision, registry, None, None, true, false,
        )?;
        if direct_resolved != native.resolved
            || candidate.successor().relation_roots() != native.physical.relation_roots()
            || direct_carrier != native.carrier_effect
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        Ok(())
    }



    fn durable_artifact_cores(&self) -> Result<Vec<DurableArtifactCore>, PhysicalExecutionError> {
        self.physical.durable_artifact_cores176()
    }

    // CONT164: relation-only and mixed/object commits now enter the same
    // source-certified B1 -> physical -> semantic support producer above.
    // Previously `candidate_physical_store_for_mutations` duplicated the
    // whole physical allocator and mixed separately re-patched B1 locations.
    // The native row allocator remains the sole ACTIVE physical owner until
    // the direct-backed index/WAL consumers can be replaced exclusively.

    /// RND-PROFILE 20k singleton: both Gamma-primary views together ~7.98 us
    /// (materialization_us median in prepare, instrumentation-enabled).
    /// Included: authority checks, view construction, shared Gamma transition,
    /// exact AntiJoin/Gamma RelationDelta projections, candidate view publication.
    /// RND-PROFILE 20k deeply instrumented: bind target views 0.34 us,
    /// advance Gamma 4.21 us, project exact deltas 2.33 us,
    /// install both successor views 3.09 us (median, logging perturbs).
    fn prepare_revision(
        &self,
        request: &RevisionTransitionRequest<'_>,
    ) -> Result<PreparedRuntimeRevisionTransition, PhysicalExecutionError> {
        self.prepare_revision_inner(
            request,
            RelationEndpointValidation::ReplayClaimedDelta,
            None,
        )
    }

    /// Prepares a target that was derived by this runtime from this exact
    /// immutable source bundle plus the same normalized relation deltas.
    ///
    /// The ordinary arbitrary-target path must re-evaluate the logical endpoint.
    /// The derived path already established that endpoint by construction, so
    /// repeating it would clone/materialize every touched relation a second time.
    /// This method is intentionally private and must only be invoked on the same
    /// retained source snapshot that was used to derive `target_revision`.
    /// RND-PROFILE derived dispatch: endpoint cert + exact-derived logical proof;
    /// RND-PROFILE 20k instrumented: preflight median 0.253 us, excluding inner prepare.
    /// See RND_DERIVED_DISPATCH marker; nested core is timed separately.
    fn prepare_revision_derived(
        &self,
        endpoint: &DerivedRelationEndpoint,
        mutations: &[RevisionRelationMutation<'_>],
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PreparedRuntimeRevisionTransition, PhysicalExecutionError> {
        let rnd_dispatch_started = pass653_profile_prepare_enabled().then(std::time::Instant::now);
        if !endpoint.certifies_mutations(mutations)
            || endpoint.source_root().is_some_and(|id| id != self.root_identity)
        {
            return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
        }
        let touched_relations = mutations
            .iter()
            .map(|mutation| mutation.relation)
            .collect::<BTreeSet<_>>();
        if !endpoint
            .revision()
            .certifies_relation_only_from(&self.revision, &touched_relations)
        {
            return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
        }
        let request = RevisionTransitionRequest {
            target_revision: endpoint.revision(),
            mutations,
            registry,
        };
        let rnd_preflight_us =
            rnd_dispatch_started.map_or(0.0, |start| start.elapsed().as_secs_f64() * 1e6);
        if pass653_profile_prepare_enabled() {
            eprintln!("RND_DERIVED_DISPATCH|preflight_us={rnd_preflight_us:.3}");
        }
        self.prepare_revision_inner(
            &request,
            RelationEndpointValidation::ExactDerived,
            Some(endpoint),
        )
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    /// RND-PROFILE 20k singleton, `prepare` ~31.89 us median; setup .39,
    /// edge+rebind ~19.95, materializations ~7.98, violation/history/root ~1.57,
    /// descriptor ~1.50 (us); profiling-on CONT22, see summary_on.csv.
    fn prepare_revision_inner(
        &self,
        request: &RevisionTransitionRequest<'_>,
        endpoint_validation: RelationEndpointValidation,
        derived_endpoint: Option<&DerivedRelationEndpoint>,
    ) -> Result<PreparedRuntimeRevisionTransition, PhysicalExecutionError> {
        let pass653_profile = pass653_profile_prepare_enabled();
        let pass653_total_started = pass653_profile.then(std::time::Instant::now);
        let pass653_setup_started = pass653_profile.then(std::time::Instant::now);
        let replay_claimed_delta = matches!(
            endpoint_validation,
            RelationEndpointValidation::ReplayClaimedDelta
        );
        let source_revision = self.revision.id();
        let target_revision = request.target_revision.id();
        if target_revision == source_revision {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        if request.target_revision.semantic_context() != self.revision.semantic_context() {
            return Err(PhysicalExecutionError::SemanticContextTransitionRequiresRebuild);
        }
        let candidate_version = self
            .root_identity
            .version
            .0
            .checked_add(1)
            .ok_or(PhysicalExecutionError::RuntimeRootVersionExhausted)?;

        let mut seen_relations = BTreeSet::new();
        let mut relation_deltas = BTreeMap::new();
        for mutation in request.mutations {
            if !seen_relations.insert(mutation.relation) {
                return Err(PhysicalExecutionError::DuplicateRelationMutation(
                    mutation.relation,
                ));
            }
            if !self.relation_layouts.contains_key(&mutation.relation) {
                return Err(PhysicalExecutionError::MissingRuntimeRelationBinding(
                    mutation.relation,
                ));
            }
            relation_deltas.insert(mutation.relation, mutation.delta.clone());
        }

        if self.physical.revision() != source_revision {
            return Err(PhysicalExecutionError::RevisionBindingMismatch);
        }

        let pass653_setup_us =
            pass653_setup_started.map_or(0.0, |start| start.elapsed().as_secs_f64() * 1e6);

        let pass653_physical_started = pass653_profile.then(std::time::Instant::now);
        let PreparedRelationTransitionEdge {
            physical_receipts196: _,
            p09_admission338,
            physical: mut candidate_store,
            resolved,
            carrier_effect,
            source_advances405,
            ..
        } = self.prepare_relation_transition_edge(
            request.mutations,
            target_revision,
            request.registry,
            derived_endpoint
                .filter(|endpoint| endpoint.source_root() == Some(self.root_identity))
                .and_then(DerivedRelationEndpoint::transitions),
            derived_endpoint
                .filter(|endpoint| endpoint.source_root() == Some(self.root_identity))
                .and_then(DerivedRelationEndpoint::carrier_effect),
            false,
            false,
        )?;
        let p09_admission338 = p09_admission338
            .bind_semantic_target345(request.target_revision.schema_binding())?;
        if candidate_store.revision() != target_revision {
            return Err(PhysicalExecutionError::RevisionBindingMismatch);
        }
        if replay_claimed_delta {
            self.validate_target_from_certified_successor409(
                request.target_revision,
                request.mutations,
                candidate_store.as_ref(),
                &source_advances405,
                false,
            )?;
        }
        let pass653_physical_us =
            pass653_physical_started.map_or(0.0, |start| start.elapsed().as_secs_f64() * 1e6);

        let pass653_materialization_started = pass653_profile.then(std::time::Instant::now);
        let (candidate_materializations, output_deltas) = self
            .candidate_materializations_for_revision_transition(
                &resolved,
                &carrier_effect,
                request.target_revision,
                Some(request.target_revision),
                candidate_store.relation_roots(),
                &source_advances405,
                request.registry,
            )?;
        let pass653_materialization_us = pass653_materialization_started
            .map_or(0.0, |start| start.elapsed().as_secs_f64() * 1e6);

        let pass653_post_started = pass653_profile.then(std::time::Instant::now);
        let violation_state =
            self.candidate_violation_state_for_relation_transition(request, replay_claimed_delta)?;
        violation_state.require_zero()?;
        let mut historical = self.historical.clone();
        Self::index_support_successors(
            &mut historical,
            target_revision,
            candidate_store.relation_roots(),
            request.mutations.iter().map(|mutation| mutation.relation),
        );
        let mut candidate_revision = request.target_revision.clone();
        candidate_revision
            .inherit_unchanged_relation_carriers_from_source(&self.revision, &seen_relations)
            .map_err(|_| PhysicalExecutionError::LogicalRevisionMutationMismatch)?;
        candidate_revision
            .inherit_touched_relation_carriers_from_source(
                &self.revision, &source_advances405.removed_logical_for_full_endpoint(), &carrier_effect,
            )
            .map_err(|_| PhysicalExecutionError::LogicalRevisionMutationMismatch)?;
        candidate_revision.detach_relation_materialized_projections();
        let candidate = RuntimeRevisionBundle {
            gamma_build_policy: self.gamma_build_policy,
            root_identity: RuntimeRootIdentity {
                root_id: self.root_identity.root_id,
                version: RuntimeRootVersion(candidate_version),
            },
            revision: candidate_revision,
            violation_state,
            source_epoch_token403: SourceEpochRootToken403::issue(&(candidate_store)),
            physical: candidate_store,
            relation_layouts: self.relation_layouts.clone(),
            historical,
            materialization_specs: self.materialization_specs.clone(),
            materializations: candidate_materializations,
            materialization_dependencies: self.materialization_dependencies.clone(),
            materializations_by_relation: self.materializations_by_relation.clone(),
        };
        let pass653_post_us =
            pass653_post_started.map_or(0.0, |start| start.elapsed().as_secs_f64() * 1e6);
        let pass653_descriptor_started = pass653_profile.then(std::time::Instant::now);
        let descriptor = RevisionCommitDescriptor {
            source_revision,
            target: candidate.revision.semantic_head(),
            full_revision_wire_source: None,
            change: RevisionCommitChange::RelationData {
                semantic_revision: self.revision.semantic_revision(),
                relation_deltas,
            },
            carrier_effect: Some(carrier_effect),
            rewrite_intents: BTreeMap::new(),
            object_field_writes: request
                .mutations
                .iter()
                .filter(|mutation| !mutation.object_field_writes.is_empty())
                .map(|mutation| (mutation.relation, mutation.object_field_writes.to_vec()))
                .collect(),
            relation_authorizations: request
                .mutations
                .iter()
                .filter(|mutation| {
                    mutation.authorization
                        != kernel_durability::DurableRelationAuthorization::default()
                })
                .map(|mutation| (mutation.relation, mutation.authorization))
                .collect(),
            causal_observations: Vec::new(),
            causal_observation_values: BTreeMap::new(),
            causal_observation_predicates: BTreeMap::new(),
            causal_observation_groups: Vec::new(),
            relational_causal_observations: Vec::new(),
        };
        let prepared = PreparedRuntimeRevisionTransition {
            descriptor,
            source_identity: self.root_identity,
            source_context: self.revision.semantic_context().clone(),
            source_nonrelation: self.revision.state().clone_non_relation_state(),
            source_historical: self.historical.clone(),
            candidate: Box::new(candidate),
            output_deltas,
            physical_receipts196: Vec::new(),
            p09_admission338: Some(p09_admission338),
        };
        let pass653_descriptor_us =
            pass653_descriptor_started.map_or(0.0, |start| start.elapsed().as_secs_f64() * 1e6);
        if pass653_profile {
            eprintln!(
                "PASS653_PREPARE_PROFILE|setup_us={pass653_setup_us:.3}|physical_us={pass653_physical_us:.3}|materialization_us={pass653_materialization_us:.3}|post_us={pass653_post_us:.3}|descriptor_us={pass653_descriptor_us:.3}|total_us={:.3}",
                pass653_total_started
                    .expect("profile timer enabled")
                    .elapsed()
                    .as_secs_f64()
                    * 1e6
            );
        }
        Ok(prepared)
    }

    fn prepare_rewrites<I>(
        &self,
        request: &RevisionRewriteTransitionRequest<'_, I>,
    ) -> Result<PreparedRuntimeRevisionTransition, PhysicalExecutionError> {
        self.prepare_rewrites_inner(request, None)
    }

    fn prepare_rewrites_derived<I>(
        &self,
        endpoint: &DerivedRelationEndpoint,
        rewrites: &[RevisionRelationRewrite<'_, I>],
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PreparedRuntimeRevisionTransition, PhysicalExecutionError> {
        let request = RevisionRewriteTransitionRequest {
            target_revision: endpoint.revision(),
            rewrites,
            registry,
        };
        self.prepare_rewrites_inner(&request, Some(endpoint))
    }

    fn prepare_rewrites_inner<I>(
        &self,
        request: &RevisionRewriteTransitionRequest<'_, I>,
        derived_endpoint: Option<&DerivedRelationEndpoint>,
    ) -> Result<PreparedRuntimeRevisionTransition, PhysicalExecutionError> {
        let mut seen = BTreeSet::new();
        let mut mutations = Vec::with_capacity(request.rewrites.len());
        let mut rewrite_intents = BTreeMap::new();

        for relation_rewrite in request.rewrites {
            if !seen.insert(relation_rewrite.relation) {
                return Err(PhysicalExecutionError::DuplicateRelationMutation(
                    relation_rewrite.relation,
                ));
            }
            mutations.push(RevisionRelationMutation {
                relation: relation_rewrite.relation,
                delta: relation_rewrite.rewrite.delta(),
                object_field_writes: &[],
                authorization: kernel_durability::DurableRelationAuthorization::default(),
            });
            rewrite_intents.insert(
                relation_rewrite.relation,
                RuntimeRewriteIntent {
                    spec: relation_rewrite.rewrite.rewrite().spec(),
                    law_set: relation_rewrite.rewrite.rewrite().law_set(),
                },
            );
        }

        for relation_rewrite in request.rewrites {
            let base = self.relation_base(relation_rewrite.relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(relation_rewrite.relation),
            )?;
            let effect = relation_rewrite.rewrite.rewrite().effect();
            if !effect.certifies_base_witness(base) {
                return Err(PhysicalExecutionError::RewriteEffectMismatch(
                    relation_rewrite.relation,
                ));
            }
        }

        if derived_endpoint.is_some_and(|endpoint| !endpoint.certifies_mutations(&mutations)) {
            return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
        }

        let mut prepared = match derived_endpoint {
            Some(endpoint) => {
                self.prepare_revision_derived(endpoint, &mutations, request.registry)?
            }
            None => self.prepare_revision(&RevisionTransitionRequest {
                target_revision: request.target_revision,
                mutations: &mutations,
                registry: request.registry,
            })?,
        };
        prepared.descriptor.rewrite_intents = rewrite_intents;
        Ok(prepared)
    }

    #[allow(clippy::too_many_lines)]
    fn prepare_mixed_revision(
        &self,
        request: &MixedRevisionTransitionRequest<'_>,
    ) -> Result<PreparedRuntimeRevisionTransition, PhysicalExecutionError> {
        self.prepare_mixed_revision_with_schema_receipts410(request, None)
    }

    #[cfg(test)]
    pub(crate) fn cont410_prepare_schema_receipt_source_for_test(
        &self,
        request: &MixedRevisionTransitionRequest<'_>,
        source_root: Arc<crate::DirectRelationSetRoot>,
    ) -> Result<(), PhysicalExecutionError> {
        let receipts = SourceIssuedSchemaReceipts410 {
            source_root,
            source_identity: self.root_identity,
            transitions: BTreeMap::new(),
        };
        self.prepare_mixed_revision_with_schema_receipts410(request, Some(&receipts))
            .map(|_| ())
    }

    pub(crate) fn prepare_mixed_revision_with_schema_receipts410(
        &self,
        request: &MixedRevisionTransitionRequest<'_>,
        schema_receipts: Option<&SourceIssuedSchemaReceipts410>,
    ) -> Result<PreparedRuntimeRevisionTransition, PhysicalExecutionError> {
        if let Some(receipts) = schema_receipts {
            if request.certified_transition.is_some()
                || self.root_identity != receipts.source_identity
                || !Arc::ptr_eq(&self.physical, &receipts.source_root)
                || !self.source_epoch_token403.certifies(&receipts.source_root)
            {
                return Err(PhysicalExecutionError::StalePreparedTransition);
            }
        }
        let total_start = std::time::Instant::now();
        let source_revision = self.revision.id();
        if request.source_revision != source_revision {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let target_revision = request.target_revision.id();
        if target_revision == source_revision {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        if request.target_revision.semantic_context() != self.revision.semantic_context() {
            return Err(PhysicalExecutionError::SemanticContextTransitionRequiresRebuild);
        }
        if self.physical.revision() != source_revision {
            return Err(PhysicalExecutionError::RevisionBindingMismatch);
        }

        let stage_start = std::time::Instant::now();
        let mut seen_relations = BTreeSet::new();
        let mut relation_deltas = BTreeMap::new();
        for mutation in request.mutations {
            if !seen_relations.insert(mutation.relation) {
                return Err(PhysicalExecutionError::DuplicateRelationMutation(
                    mutation.relation,
                ));
            }
            if !self.relation_layouts.contains_key(&mutation.relation) {
                return Err(PhysicalExecutionError::MissingRuntimeRelationBinding(
                    mutation.relation,
                ));
            }
            relation_deltas.insert(mutation.relation, mutation.delta.clone());
        }
        pass652_diag_prepare_stage("mixed.collect_relation_deltas", stage_start);

        let stage_start = std::time::Instant::now();
        let certified_mixed_transition = if let Some(proof) = request.certified_transition {
            if !proof.certifies_relation_deltas(source_revision, target_revision, &relation_deltas)
            {
                return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
            }
            true
        } else {
            false
        };
        pass652_diag_prepare_stage("mixed.certified_transition_check", stage_start);

        let stage_start = std::time::Instant::now();
        let exact_model_delta =
            DurableModelDelta::between_nonrelation(
                self.revision.non_relation_view(),
                request.target_revision.non_relation_view(),
            );
        pass652_diag_prepare_stage("mixed.exact_model_delta", stage_start);
        if &exact_model_delta != request.model_delta {
            return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
        }
        let stage_start = std::time::Instant::now();
        let exact_model_complement =
            exact_model_delta.complement_from_nonrelation(self.revision.non_relation_view());
        pass652_diag_prepare_stage("mixed.model_complement", stage_start);

        let candidate_version = self
            .root_identity
            .version
            .0
            .checked_add(1)
            .ok_or(PhysicalExecutionError::RuntimeRootVersionExhausted)?;
        let mut certified_occurrences = schema_receipts
            .map(|receipts| receipts.transitions.clone())
            .unwrap_or_default();
        if let Some(receipts) = schema_receipts {
            if receipts.transitions.len() != request.mutations.len()
                || request.mutations.iter().any(|mutation| {
                    !receipts.transitions.contains_key(&mutation.relation)
                })
            {
                return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
            }
        }
        if let Some(proof) = request.certified_transition {
            for mutation in request.mutations {
                let Some(advance) = proof.source_advances().get(&mutation.relation) else {
                    continue;
                };
                let authority = self.physical.relation_roots().get(&mutation.relation).ok_or(
                    PhysicalExecutionError::MissingRuntimeRelationBinding(mutation.relation),
                )?;
                if self
                    .physical
                    .pin_relation_epoch307(mutation.relation)?
                    .certify_receipt(target_revision, mutation.delta, advance)
                    .is_err()
                {
                    return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
                }
                let removed_physical = advance.removed_handles().iter().map(|handle| {
                    authority.locations_map().get(handle).copied().ok_or(
                        PhysicalExecutionError::LogicalPhysicalStateMismatch(mutation.relation),
                    )
                }).collect::<Result<Vec<_>, _>>()?;
                certified_occurrences.insert(mutation.relation, SourceBoundOccurrenceIntent {
                    advance: advance.clone(), removed_physical,
                });
            }
            if proof.source_advances().len() != certified_occurrences.len() {
                return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
            }
        }
        let stage_start = std::time::Instant::now();
        // CONT164: one physical allocator and one source-bound B1/location
        // advancement for BOTH relation-only and mixed/object commits. An
        // accepted mixed proof supplies the exact carrier effect (no duplicate
        // synthesis), but never bypasses physical generation certification.
        let PreparedRelationTransitionEdge {
            physical_receipts196,
            p09_admission338,
            physical: mut candidate_store,
            resolved,
            carrier_effect: authoritative_carrier_effect,
            source_advances405,
            ..
        } = self.prepare_relation_transition_edge(
            request.mutations,
            target_revision,
            request.registry,
            (!certified_occurrences.is_empty()).then_some(&certified_occurrences),
            request.certified_transition.map(|proof| proof.carrier_effect()),
            true,
            true,
        )?;
        pass652_diag_prepare_stage("mixed.source_certified_physical_edge", stage_start);
        let stage_start = std::time::Instant::now();
        let p09_admission338 = p09_admission338
            .bind_semantic_target345(request.target_revision.schema_binding())?;
        if candidate_store.revision() != target_revision {
            return Err(PhysicalExecutionError::RevisionBindingMismatch);
        }
        if !certified_mixed_transition {
            self.validate_target_from_certified_successor409(
                request.target_revision,
                request.mutations,
                candidate_store.as_ref(),
                &source_advances405,
                true,
            )?;
        }
        pass652_diag_prepare_stage("mixed.rebind_physical_revision", stage_start);

        let stage_start = std::time::Instant::now();
        let (candidate_materializations, output_deltas) = self
            .candidate_materializations_for_revision_transition(
                &resolved,
                &authoritative_carrier_effect,
                request.target_revision,
                Some(request.target_revision),
                candidate_store.relation_roots(),
                &source_advances405,
                request.registry,
            )?;
        pass652_diag_prepare_stage("mixed.candidate_materializations", stage_start);

        // Non-relation model state changed, so the relation-only transported
        // violation measure is not authoritative. Rebuild the logical measure
        // from the already validated target Revision, while preserving the
        // incremental physical/materialization publication path.
        let stage_start = std::time::Instant::now();
        // Revision is constructed only by kernel-validating constructors. Its
        // successful validation certifies the same closed VMF=0 invariant;
        // reconstructing a second row-by-row violation measure here was an
        // O(N) duplicate of the target's exact validation.
        self.violation_state.require_zero()?;
        let violation_state = RuntimeViolationState::from_measure(
            request.target_revision,
            kernel_violation::ViolationMeasure::new(),
            request.target_revision.model_rule_witnesses().clone(),
        );
        pass652_diag_prepare_stage("mixed.violation_state", stage_start);

        let stage_start = std::time::Instant::now();
        let mut historical = self.historical.clone();
        Self::index_support_successors(
            &mut historical,
            target_revision,
            candidate_store.relation_roots(),
            request.mutations.iter().map(|mutation| mutation.relation),
        );
        pass652_diag_prepare_stage("mixed.index_support_successors", stage_start);
        let stage_start = std::time::Instant::now();

        let mut candidate_revision = request.target_revision.clone();
        candidate_revision
            .inherit_unchanged_relation_carriers_from_source(&self.revision, &seen_relations)
            .map_err(|_| PhysicalExecutionError::LogicalRevisionMutationMismatch)?;
        candidate_revision
            .inherit_touched_relation_carriers_from_source(
                &self.revision, &source_advances405.removed_logical_for_full_endpoint(), &authoritative_carrier_effect,
            )
            .map_err(|_| PhysicalExecutionError::LogicalRevisionMutationMismatch)?;
        let candidate = RuntimeRevisionBundle {
            gamma_build_policy: self.gamma_build_policy,
            root_identity: RuntimeRootIdentity {
                root_id: self.root_identity.root_id,
                version: RuntimeRootVersion(candidate_version),
            },
            revision: candidate_revision,
            violation_state,
            source_epoch_token403: SourceEpochRootToken403::issue(&(candidate_store)),
            physical: candidate_store,
            relation_layouts: self.relation_layouts.clone(),
            historical,
            materialization_specs: self.materialization_specs.clone(),
            materializations: candidate_materializations,
            materialization_dependencies: self.materialization_dependencies.clone(),
            materializations_by_relation: self.materializations_by_relation.clone(),
        };
        pass652_diag_prepare_stage("mixed.build_candidate_bundle", stage_start);
        let stage_start = std::time::Instant::now();
        let prepared = PreparedRuntimeRevisionTransition {
            descriptor: RevisionCommitDescriptor {
                source_revision,
                target: request.target_revision.semantic_head(),
                full_revision_wire_source: None,
                change: RevisionCommitChange::MixedRevision {
                    semantic_revision: self.revision.semantic_revision(),
                    relation_deltas,
                    model_delta: exact_model_delta,
                    model_complement: Box::new(exact_model_complement),
                },
                carrier_effect: Some(authoritative_carrier_effect),
                rewrite_intents: BTreeMap::new(),
                object_field_writes: request
                    .mutations
                    .iter()
                    .filter(|mutation| !mutation.object_field_writes.is_empty())
                    .map(|mutation| (mutation.relation, mutation.object_field_writes.to_vec()))
                    .collect(),
                relation_authorizations: request
                    .mutations
                    .iter()
                    .filter(|mutation| {
                        mutation.authorization
                            != kernel_durability::DurableRelationAuthorization::default()
                    })
                    .map(|mutation| (mutation.relation, mutation.authorization))
                    .collect(),
                causal_observations: Vec::new(),
                causal_observation_values: BTreeMap::new(),
                causal_observation_predicates: BTreeMap::new(),
                causal_observation_groups: Vec::new(),
                relational_causal_observations: Vec::new(),
            },
            source_identity: self.root_identity,
            source_context: self.revision.semantic_context().clone(),
            source_nonrelation: self.revision.state().clone_non_relation_state(),
            source_historical: self.historical.clone(),
            candidate: Box::new(candidate),
            output_deltas,
            physical_receipts196,
            p09_admission338: Some(p09_admission338),
        };
        pass652_diag_prepare_stage("mixed.build_descriptor_and_prepared", stage_start);
        pass652_diag_prepare_stage("mixed.total", total_start);
        Ok(prepared)
    }

    fn prepare_full_revision(
        &self,
        request: &FullRevisionTransitionRequest<'_>,
    ) -> Result<PreparedRuntimeRevisionTransition, PhysicalExecutionError> {
        let source_revision = self.revision.id();
        let target_revision = request.target_revision.id();
        if target_revision == source_revision {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        if self.physical.revision() != source_revision {
            return Err(PhysicalExecutionError::RevisionBindingMismatch);
        }

        let candidate_version = self
            .root_identity
            .version
            .0
            .checked_add(1)
            .ok_or(PhysicalExecutionError::RuntimeRootVersionExhausted)?;
        let specs = self
            .materialization_specs
            .iter()
            .map(|(&id, query)| RuntimeMaterializationSpec {
                id,
                query: query.clone(),
            })
            .collect::<Vec<_>>();
        let candidate = Self::build_from_direct_transition191(
            request.target_revision.clone(),
            &specs,
            request.registry,
            RuntimeRootIdentity {
                root_id: self.root_identity.root_id,
                version: RuntimeRootVersion(candidate_version),
            },
            self.gamma_build_policy,
        )?;

        Ok(PreparedRuntimeRevisionTransition {
            descriptor: RevisionCommitDescriptor {
                source_revision,
                target: request.target_revision.semantic_head(),
                full_revision_wire_source: Some(Box::new(request.target_revision.clone())),
                change: RevisionCommitChange::FullRevision,
                carrier_effect: None,
                rewrite_intents: BTreeMap::new(),
                object_field_writes: BTreeMap::new(),
                relation_authorizations: BTreeMap::new(),
                causal_observations: Vec::new(),
                causal_observation_values: BTreeMap::new(),
                causal_observation_predicates: BTreeMap::new(),
                causal_observation_groups: Vec::new(),
                relational_causal_observations: Vec::new(),
            },
            source_identity: self.root_identity,
            source_context: self.revision.semantic_context().clone(),
            source_nonrelation: self.revision.state().clone_non_relation_state(),
            source_historical: self.historical.clone(),
            candidate: Box::new(candidate),
            output_deltas: MaterializationOutputDeltaMap::new(),
            physical_receipts196: Vec::new(),
            p09_admission338: None,
        })
    }

    fn prepare_revision_and_materializations(
        &self,
        request: &RevisionAndMaterializationsTransitionRequest<'_>,
    ) -> Result<PreparedRuntimeRevisionTransition, PhysicalExecutionError> {
        let source_revision = self.revision.id();
        let target_revision = request.target_revision.id();
        if target_revision == source_revision {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        if self.physical.revision() != source_revision {
            return Err(PhysicalExecutionError::RevisionBindingMismatch);
        }

        let candidate_version = self
            .root_identity
            .version
            .0
            .checked_add(1)
            .ok_or(PhysicalExecutionError::RuntimeRootVersionExhausted)?;
        let candidate = Self::build_from_direct_transition191(
            request.target_revision.clone(),
            request.materializations,
            request.registry,
            RuntimeRootIdentity {
                root_id: self.root_identity.root_id,
                version: RuntimeRootVersion(candidate_version),
            },
            self.gamma_build_policy,
        )?;
        let materializations = candidate.durable_materialization_specs();

        Ok(PreparedRuntimeRevisionTransition {
            descriptor: RevisionCommitDescriptor {
                source_revision,
                target: request.target_revision.semantic_head(),
                full_revision_wire_source: Some(Box::new(request.target_revision.clone())),
                change: RevisionCommitChange::FullRevisionAndMaterializations { materializations },
                carrier_effect: None,
                rewrite_intents: BTreeMap::new(),
                object_field_writes: BTreeMap::new(),
                relation_authorizations: BTreeMap::new(),
                causal_observations: Vec::new(),
                causal_observation_values: BTreeMap::new(),
                causal_observation_predicates: BTreeMap::new(),
                causal_observation_groups: Vec::new(),
                relational_causal_observations: Vec::new(),
            },
            source_identity: self.root_identity,
            source_context: self.revision.semantic_context().clone(),
            source_nonrelation: self.revision.state().clone_non_relation_state(),
            source_historical: self.historical.clone(),
            candidate: Box::new(candidate),
            output_deltas: MaterializationOutputDeltaMap::new(),
            physical_receipts196: Vec::new(),
            p09_admission338: None,
        })
    }

    fn prepare_materialization_configuration(
        &self,
        specs: &[RuntimeMaterializationSpec],
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PreparedMaterializationConfiguration, PhysicalExecutionError> {
        let next_version = self
            .root_identity
            .version
            .0
            .checked_add(1)
            .ok_or(PhysicalExecutionError::RuntimeRootVersionExhausted)?;
        if self.physical.revision() != self.revision.id() {
            return Err(PhysicalExecutionError::RevisionBindingMismatch);
        }

        let (materialization_specs, materializations) = Self::compile_registered_materializations(
            &self.revision, self.physical.as_ref(), &self.physical.relation_roots(), specs, registry,
            self.gamma_build_policy, |relation| self.relation_layouts.get(&relation).copied(),
        )?;
        let (materialization_dependencies, materializations_by_relation) =
            Self::materialization_dependency_indexes(&materialization_specs);
        Ok(PreparedMaterializationConfiguration {
            source_identity: self.root_identity,
            candidate: Box::new(RuntimeRevisionBundle {
                gamma_build_policy: self.gamma_build_policy,
                root_identity: RuntimeRootIdentity {
                    root_id: self.root_identity.root_id,
                    version: RuntimeRootVersion(next_version),
                },
                revision: self.revision.clone(),
                violation_state: self.violation_state.clone(),
                source_epoch_token403: SourceEpochRootToken403::issue(&(self.physical.clone())),
                physical: self.physical.clone(),
                relation_layouts: self.relation_layouts.clone(),
                historical: self.historical.clone(),
                materialization_specs,
                materializations,
                materialization_dependencies,
                materializations_by_relation,
            }),
        })
    }

    #[cfg(test)]
    pub(crate) fn cont354_validate_target_from_pinned_source_for_test(
        &self,
        target: &kernel_revision::Revision,
        mutations: &[RevisionRelationMutation<'_>],
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        self.validate_target_logical_state(target, mutations, registry, false)
    }

    #[cfg(test)]
    fn validate_target_logical_state(
        &self,
        target_revision: &kernel_revision::Revision,
        mutations: &[RevisionRelationMutation<'_>],
        registry: &kernel_semantics::SemanticRegistry,
        allow_non_relation_changes: bool,
    ) -> Result<(), PhysicalExecutionError> {
        // The source-epoch root was independently admitted when this immutable
        // runtime bundle was built. Its Weak allocation token is not a row
        // owner, but prevents replacing the pinned root with a different
        // same-revision physical image, even if a forged target agrees with it.
        // Recovery reissues this token only after checkpoint/WAL admission.
        if !self.source_epoch_token403.certifies(&self.physical) {
            return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
        }
        let source_non_relation = self.revision.non_relation_view();
        let target_non_relation = target_revision.non_relation_view();
        let target = target_revision.state();

        let mutated_relations: BTreeSet<_> =
            mutations.iter().map(|mutation| mutation.relation).collect();

        if !target_revision.certifies_relation_only_from(&self.revision, &mutated_relations) {
            if !allow_non_relation_changes
                && (source_non_relation.lifecycle != target_non_relation.lifecycle
                    || source_non_relation.carriers != target_non_relation.carriers
                    || source_non_relation.fields != target_non_relation.fields)
            {
                return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
            }

            let pinned = crate::runtime_impl::PinnedDirectRelationRead::bind_with_expected_layouts(
                self.physical.as_ref(),
                &self.revision,
                self.revision.semantic_context().schema.relations().map(|def| def.id),
                |relation| self.relation_layouts.get(&relation).copied(),
            )?;
            for definition in self.revision.semantic_context().schema.relations() {
                let relation = definition.id;
                if mutated_relations.contains(&relation) {
                    continue;
                }
                let source_rows = self.revision.state().model.relations.get_shared(&relation);
                let target_rows = target.model.relations.get_shared(&relation);
                if source_rows.is_some() != target_rows.is_some() {
                    return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
                }
                let Some(target_rows) = target_rows else {
                    if kernel_query::RelationReadSource::row_count(&pinned, relation)? != 0 {
                        return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
                    }
                    continue;
                };
                // Source rows were independently compared to this exact
                // admitted immutable physical allocation at bundle genesis /
                // successor publication. Do not scan the retained full source
                // again: verify the target against the pinned B1/physical root.
                let mut position = 0usize;
                kernel_query::RelationReadSource::visit_rows(&pinned, relation, &mut |physical_row| {
                    if target_rows.get(position).map(Vec::as_slice) != Some(physical_row) {
                        return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta);
                    }
                    position = position.checked_add(1).ok_or(
                        kernel_query::RelQueryError::InconsistentIncrementalDelta,
                    )?;
                    Ok(())
                }).map_err(|_| PhysicalExecutionError::LogicalRevisionMutationMismatch)?;
                if position != target_rows.len() {
                    return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
                }
            }
        }

        let source_rows = crate::runtime_impl::PinnedDirectRelationRead::bind_with_expected_layouts(
            self.physical.as_ref(),
            &self.revision,
            mutated_relations.iter().copied(),
            |relation| self.relation_layouts.get(&relation).copied(),
        )?;
        let mut affected = BTreeMap::<SemanticId, RelationValue>::new();
        for mutation in mutations {
            let old = match affected.remove(&mutation.relation) {
                Some(value) => value,
                None => RelExpr::Scan(mutation.relation).evaluate(
                    &source_rows,
                    self.revision.semantic_context(),
                    registry,
                )?,
            };
            let next =
                mutation
                    .delta
                    .apply_to_value(old, self.revision.semantic_context(), registry)?;
            affected.insert(mutation.relation, next);
        }

        for relation in mutated_relations {
            let Some(actual) = affected.remove(&relation) else {
                return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
            };
            let Some(expected_rows) = target.model.relations.get(&relation) else {
                return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
            };
            if *expected_rows != actual.into_rows() {
                return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
            }
        }

        Ok(())
    }

    /// Certify an arbitrary full-Revision endpoint against the *same* source-
    /// admitted P08/P09 physical successor that will actually be published.
    /// No separate relation reconstruction, semantic Scan or B1 advancement.
    /// The carrier/birth proof and source root admission are issued upstream
    /// by prepare_relation_transition_edge; this comparison only checks the
    /// external Revision's exact claimed endpoint (including Bag/FIFO order).
    fn validate_target_from_certified_successor409(
        &self,
        target_revision: &kernel_revision::Revision,
        mutations: &[RevisionRelationMutation<'_>],
        successor: &crate::DirectRelationSetRoot,
        source_advances: &SourceAdvances1080<'_, '_>,
        allow_non_relation_changes: bool,
    ) -> Result<(), PhysicalExecutionError> {
        if !self.source_epoch_token403.certifies(&self.physical)
            || successor.revision() != target_revision.id()
            || successor.semantic_context() != target_revision.semantic_context()
            || source_advances.len() != mutations.len()
        {
            return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
        }
        let changed = mutations.iter().map(|mutation| mutation.relation)
            .collect::<BTreeSet<_>>();
        if changed.len() != mutations.len()
            || changed.iter().any(|relation| !source_advances.contains_key(relation))
        {
            return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
        }
        if !target_revision.certifies_relation_only_from(&self.revision, &changed) {
            if !allow_non_relation_changes {
                let source = self.revision.non_relation_view();
                let target = target_revision.non_relation_view();
                if source.lifecycle != target.lifecycle
                    || source.carriers != target.carriers
                    || source.fields != target.fields
                {
                    return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
                }
            }
            for relation in self.revision.semantic_context().schema.relations() {
                if changed.contains(&relation.id) {
                    continue;
                }
                let original = self.revision.state().model.relations.get_shared(&relation.id);
                let claimed = target_revision.state().model.relations.get_shared(&relation.id);
                if original.is_some() != claimed.is_some() {
                    return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
                }
                self.compare_certified_physical_endpoint409(
                    successor, relation.id, claimed,
                )?;
            }
        }
        for relation in changed {
            let claimed = target_revision.state().model.relations.get_shared(&relation)
                .ok_or(PhysicalExecutionError::LogicalRevisionMutationMismatch)?;
            self.compare_certified_physical_endpoint409(successor, relation, Some(claimed))?;
        }
        Ok(())
    }

    fn compare_certified_physical_endpoint409(
        &self,
        root: &crate::DirectRelationSetRoot,
        relation: SemanticId,
        claimed: Option<&kernel_model::SharedRelationRows>,
    ) -> Result<(), PhysicalExecutionError> {
        let layout = *self.relation_layouts.get(&relation).ok_or(
            PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
        )?;
        let physical = root.read_relation_epoch320(relation, layout)?;
        let mut position = 0usize;
        physical.visit_logical_rows(&mut |row| {
            if claimed.and_then(|rows| rows.get(position)).map(Vec::as_slice) != Some(row) {
                return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta);
            }
            position = position.checked_add(1).ok_or(
                kernel_query::RelQueryError::InconsistentIncrementalDelta,
            )?;
            Ok(())
        }).map_err(|_| PhysicalExecutionError::LogicalRevisionMutationMismatch)?;
        if position != claimed.map_or(0, kernel_model::SharedRelationRows::len) {
            return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
        }
        Ok(())
    }
}

#[cfg(test)]
pub(crate) struct Cont62BoundPhysicalSource {
    root: crate::rnd_cont62_chunk_authority::ChunkAuthority62,
    source_revision: RevisionId,
    physical_identity: Arc<crate::DirectRelationSetRoot>,
    relation: SemanticId,
    layout: LayoutBinding,
}

#[cfg(test)]
#[derive(Debug)]
pub(crate) struct Cont62PhysicalEffect {
    pub(crate) physical: crate::rnd_cont62_chunk_authority::ChunkAuthority62,
    pub(crate) delta: crate::physical_delta::PhysicalRelationDelta,
    pub(crate) carrier: kernel_semantics::CarrierCommitEffect,
    pub(crate) deferred: kernel_query::DeferredOccurrenceAuthority,
}

#[cfg(test)]
impl RuntimeRevisionBundle {
    pub(crate) fn cont62_bind_direct_physical_for_test(
        &self, relation: SemanticId,
    ) -> Result<Cont62BoundPhysicalSource, PhysicalExecutionError> {
        self.cont63_bind_direct_physical_with_codec_for_test(
            relation, crate::rnd_cont62_chunk_authority::ChunkCodec::TypedColumnsV3,
        )
    }

    pub(crate) fn cont63_bind_direct_physical_with_codec_for_test(
        &self, relation: SemanticId,
        codec: crate::rnd_cont62_chunk_authority::ChunkCodec,
    ) -> Result<Cont62BoundPhysicalSource, PhysicalExecutionError> {
        let layout = *self.relation_layouts.get(&relation).ok_or(
            PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
        )?;
        let ids = self.physical.logical_row_handles(relation, layout)?;
        for (index, id) in ids.into_iter().enumerate() {
            if id != (PhysicalRowId {slot:index, generation:0}) {
                return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
            }
        }
        let native_rows = self.physical.logical_rows_with_handles(relation, layout)?;
        let columns = self.physical.relation(relation).ok_or(
            PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
        )?.occurrence().result_type().columns.len();
        Ok(Cont62BoundPhysicalSource {
            root: crate::rnd_cont62_chunk_authority::ChunkAuthority62::install_rows(
                &vec![crate::rnd_cont62_chunk_authority::PhysicalShape63::Any; columns],
                native_rows.into_iter().map(|(_, row)| row),
                codec,
            )?,
            source_revision: self.revision.id(),
            physical_identity: Arc::clone(&self.physical),
            relation, layout,
        })
    }

    // CONT64: initialize the candidate physical owner from the immutable
    // semantic source and its typed contract, never from InstalledRelation.data.
    // The old physical identity is consulted ONLY to certify that the initial
    // slot assignment is the exact sequential one expected by this R&D cut.
    pub(crate) fn cont64_bind_semantic_direct_source_for_test(
        &self,
        relation: SemanticId,
        relation_type: &kernel_query::RelType,
    ) -> Result<Cont62BoundPhysicalSource, PhysicalExecutionError> {
        use crate::rnd_cont62_chunk_authority::{ChunkAuthority62, ChunkCodec, PhysicalShape63};
        use kernel_schema::{ScalarType, TypeExpr};
        let layout = *self.relation_layouts.get(&relation).ok_or(
            PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
        )?;
        let rows = self.revision.state().model.relations.get_shared(&relation).ok_or(
            PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
        )?;
        let ids = self.physical.logical_row_handles(relation, layout)?;
        if ids.len() != rows.len() || ids.iter().enumerate().any(|(slot, id)| {
            *id != (PhysicalRowId { slot, generation: 0 })
        }) {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        }
        let shape = relation_type.columns.iter().map(|column| match column {
            TypeExpr::Scalar(ScalarType::Unit) => PhysicalShape63::Unit,
            TypeExpr::Scalar(ScalarType::Bool) => PhysicalShape63::Bool,
            TypeExpr::Scalar(ScalarType::I64) => PhysicalShape63::I64,
            TypeExpr::Scalar(ScalarType::F64) => PhysicalShape63::F64,
            TypeExpr::Scalar(ScalarType::Text) => PhysicalShape63::Text,
            TypeExpr::Scalar(ScalarType::LiveEntityRef(ty)) => PhysicalShape63::LiveEntity(*ty),
            TypeExpr::Scalar(ScalarType::HistoricalEntityId(ty)) => PhysicalShape63::HistoricalEntity(*ty),
            _ => PhysicalShape63::Any,
        }).collect::<Vec<_>>();
        let root = ChunkAuthority62::install_rows(
            &shape, rows.iter().cloned(), ChunkCodec::TypedColumnsV3,
        )?;
        Ok(Cont62BoundPhysicalSource {
            root,
            source_revision: self.revision.id(),
            physical_identity: Arc::clone(&self.physical),
            relation,
            layout,
        })
    }

    fn cont83_apply_direct_physical(
        &self,
        source: &Cont62BoundPhysicalSource,
        removed: &[PhysicalRowId],
        delta: &RelationDelta,
    ) -> Result<(crate::rnd_cont62_chunk_authority::ChunkAuthority62, crate::physical_delta::PhysicalRelationDelta), PhysicalExecutionError> {
        let plan = source.root.plan(removed, &delta.inserted)?;
        let physical_delta = crate::physical_delta::PhysicalRelationDelta {
            removed: plan.removed().iter().map(|id| {
                Ok((*id, source.root.row(*id).ok_or(
                    PhysicalExecutionError::LogicalPhysicalStateMismatch(source.relation),
                )?))
            }).collect::<Result<Vec<_>, PhysicalExecutionError>>()?,
            inserted: plan.inserted().to_vec(),
        };
        let next = source.root.apply(plan)?;
        Ok((next, physical_delta))
    }

    pub(crate) fn cont62_prepare_physical_for_test(
        &self,
        source: &Cont62BoundPhysicalSource,
        relation: SemanticId,
        delta: &RelationDelta,
        target_revision: RevisionId,
    ) -> Result<Cont62PhysicalEffect, PhysicalExecutionError> {
        if source.relation != relation
            || source.source_revision != self.revision.id()
            || self.relation_layouts.get(&relation) != Some(&source.layout)
            || !Arc::ptr_eq(
                &source.physical_identity,
                &Arc::clone(&self.physical),
            )
        {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        let authority = self.physical.relation_roots().get(&relation).ok_or(
            PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
        )?;
        let effect = authority.occurrence().derive_exact_occurrence_effect(target_revision, delta)?;
        if !effect.certifies(&authority.occurrence(), target_revision, delta) {
            return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
        }
        let deferred = effect.to_deferred_authority();
        let removed = effect.removed_handles().iter().map(|handle| {
            authority.locations_map().get(handle).copied().ok_or(
                PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
            )
        }).collect::<Result<Vec<_>, _>>()?;
        let (next, physical_delta) = self.cont83_apply_direct_physical(source, &removed, delta)?;
        let mut mutations = Vec::new();
        Self::append_relation_carrier_mutations(
            self.revision.id(), target_revision, relation, &physical_delta,
            effect.removed_handles(), effect.inserted_handles(), &mut mutations,
        );
        Ok(Cont62PhysicalEffect {
            physical: next,
            delta: physical_delta,
            deferred,
            carrier: kernel_semantics::CarrierCommitEffect::new(
                self.revision.id(), target_revision, mutations,
            ),
        })
    }
}

#[cfg(test)]
pub(crate) struct Cont65BoundPhysicalSource {
    root: crate::rnd_cont62_chunk_authority::cont65_link_free::LinkFree65,
    dense_semantic_alignment: bool,
    source_revision: RevisionId,
    physical_identity: Arc<crate::DirectRelationSetRoot>,
    relation: SemanticId,
    layout: LayoutBinding,
}

#[cfg(test)]
#[derive(Debug)]
pub(crate) struct Cont65PhysicalEffect {
    pub(crate) physical: crate::rnd_cont62_chunk_authority::cont65_link_free::LinkFree65,
    pub(crate) dense_semantic_alignment: bool,
    pub(crate) source_dense_semantic_alignment: bool,
    pub(crate) source_physical_count: usize,
    pub(crate) delta: crate::physical_delta::PhysicalRelationDelta,
    pub(crate) carrier: kernel_semantics::CarrierCommitEffect,
    pub(crate) deferred: kernel_query::DeferredOccurrenceAuthority,
    pub(crate) inserted_handles: Vec<kernel_types::StableRowHandle>,
    pub(crate) cont68_source_stamp: Arc<()>,
}

#[cfg(test)]
impl RuntimeRevisionBundle {
    pub(crate) fn cont65_bind_linkfree_semantic_source_for_test(
        &self,
        relation: SemanticId,
        relation_type: &kernel_query::RelType,
    ) -> Result<Cont65BoundPhysicalSource, PhysicalExecutionError> {
        use crate::rnd_cont62_chunk_authority::{ChunkCodec, PhysicalShape63};
        use crate::rnd_cont62_chunk_authority::cont65_link_free::LinkFree65;
        use kernel_schema::{ScalarType, TypeExpr};
        let layout = *self.relation_layouts.get(&relation).ok_or(
            PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
        )?;
        let rows = self.revision.state().model.relations.get_shared(&relation).ok_or(
            PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
        )?;
        // Test fixture only: legacy physical state certifies initial ID parity,
        // but does not provide the new root's payload.
        let ids = self.physical.logical_row_handles(relation, layout)?;
        if ids.len() != rows.len() || ids.iter().enumerate().any(|(slot, id)| {
            *id != (PhysicalRowId { slot, generation: 0 })
        }) {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        }
        let shape = relation_type.columns.iter().map(|column| match column {
            TypeExpr::Scalar(ScalarType::Unit) => PhysicalShape63::Unit,
            TypeExpr::Scalar(ScalarType::Bool) => PhysicalShape63::Bool,
            TypeExpr::Scalar(ScalarType::I64) => PhysicalShape63::I64,
            TypeExpr::Scalar(ScalarType::F64) => PhysicalShape63::F64,
            TypeExpr::Scalar(ScalarType::Text) => PhysicalShape63::Text,
            TypeExpr::Scalar(ScalarType::LiveEntityRef(ty)) => PhysicalShape63::LiveEntity(*ty),
            TypeExpr::Scalar(ScalarType::HistoricalEntityId(ty)) => PhysicalShape63::HistoricalEntity(*ty),
            _ => PhysicalShape63::Any,
        }).collect::<Vec<_>>();
        // Two monotone authorities are traversed together at installation.
        // This is O(n) with O(1) cursor state and does not materialize handles.
        // The resulting certificate is maintained in O(k) on append-only B1.
        let base = self.physical.relation_roots().get(&relation).ok_or(
            PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
        )?;
        let dense_semantic_alignment = base.occurrence().occurrence_count() == base.locations_map().len()
            && base.occurrence().iter_occurrence_handles_in_logical_order()
                .zip(base.locations_map().iter()).enumerate().all(|(index, (handle, (mapped, id)))| {
                    handle == *mapped && *id == PhysicalRowId { slot: index, generation: 0 }
                });
        Ok(Cont65BoundPhysicalSource {
            root: LinkFree65::install(&shape, rows.iter().cloned(), ChunkCodec::TypedColumnsV3)?,
            dense_semantic_alignment,
            source_revision: self.revision.id(),
            physical_identity: Arc::clone(&self.physical),
            relation, layout,
        })
    }

    pub(crate) fn cont68_reencode_source_chunk_for_test(
        &self,
        source: &Cont65BoundPhysicalSource,
        chunk_index: usize,
        codec: crate::rnd_cont62_chunk_authority::ChunkCodec,
    ) -> Result<Cont65BoundPhysicalSource, PhysicalExecutionError> {
        if source.source_revision != self.revision.id()
            || !Arc::ptr_eq(&source.physical_identity,
                &Arc::clone(&self.physical))
        {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        Ok(Cont65BoundPhysicalSource {
            root: source.root.reencode(chunk_index, codec)
                .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?,
            dense_semantic_alignment: source.dense_semantic_alignment,
            source_revision: source.source_revision,
            physical_identity: Arc::clone(&source.physical_identity),
            relation: source.relation,
            layout: source.layout,
        })
    }

    pub(crate) fn cont65_read_semantic_order_for_test(
        &self,
        relation: SemanticId,
        effect: &Cont65PhysicalEffect,
    ) -> Result<Vec<(PhysicalRowId, kernel_query::Row)>, PhysicalExecutionError> {
        self.cont66_read_semantic_order_impl_for_test(relation, effect, false)
    }

    pub(crate) fn cont66_read_semantic_order_for_test(
        &self,
        relation: SemanticId,
        effect: &Cont65PhysicalEffect,
    ) -> Result<Vec<(PhysicalRowId, kernel_query::Row)>, PhysicalExecutionError> {
        self.cont66_read_semantic_order_impl_for_test(relation, effect, true)
    }

    fn cont66_read_semantic_order_impl_for_test(
        &self,
        relation: SemanticId,
        effect: &Cont65PhysicalEffect,
        compiled: bool,
    ) -> Result<Vec<(PhysicalRowId, kernel_query::Row)>, PhysicalExecutionError> {
        let authority = self.physical.relation_roots().get(&relation).ok_or(
            PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
        )?;
        if !effect.deferred.certifies_carrier_transition(&authority.occurrence(), relation, &effect.carrier) {
            return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
        }
        let inserted = effect.inserted_handles.iter().copied()
            .zip(effect.delta.inserted.iter().map(|(id, _)| *id))
            .collect::<BTreeMap<_, _>>();
        // Both the semantic order and authoritative locations are sorted by
        // StableRowHandle. Merge once, rather than n independent tree lookups.
        let mut locations = authority.locations_map().iter().peekable();
        let ids = effect.deferred.iter_handles_in_logical_order().map(|handle| {
            if let Some(id) = inserted.get(&handle) {
                return Ok(*id);
            }
            while matches!(locations.peek(), Some((key, _)) if **key < handle) {
                locations.next();
            }
            match locations.next() {
                Some((key, id)) if *key == handle => Ok(*id),
                _ => Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(relation)),
            }
        });
        // Resolve lazily: no sorted physical ID array, second ordering tree,
        // or physical predecessor/successor links are allocated.
        if compiled {
            effect.physical.ordered_from_result_ids_compiled(ids)
        } else {
            effect.physical.ordered_from_result_ids(ids)
        }
    }

    #[cfg(test)]
    pub(crate) fn cont67_visit_dense_certified_for_test(
        &self,
        relation: SemanticId,
        effect: &Cont65PhysicalEffect,
        consume: impl FnMut(
            crate::rnd_cont62_chunk_authority::cont65_link_free::BorrowedChunk67<'_>,
        ) -> Result<(), PhysicalExecutionError>,
    ) -> Result<(), PhysicalExecutionError> {
        if !effect.dense_semantic_alignment {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        }
        let authority = self.physical.relation_roots().get(&relation).ok_or(
            PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
        )?;
        if !effect.deferred.certifies_carrier_transition(
            &authority.occurrence(), relation, &effect.carrier,
        ) {
            return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
        }
        effect.physical.visit_dense_chunks_borrowed(consume)
    }

    pub(crate) fn cont66_read_dense_certified_for_test(
        &self,
        relation: SemanticId,
        effect: &Cont65PhysicalEffect,
    ) -> Result<Vec<(PhysicalRowId, kernel_query::Row)>, PhysicalExecutionError> {
        if !effect.dense_semantic_alignment && !effect.source_dense_semantic_alignment {
            return self.cont65_read_semantic_order_for_test(relation, effect);
        }
        let authority = self.physical.relation_roots().get(&relation).ok_or(
            PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
        )?;
        if !effect.deferred.certifies_carrier_transition(&authority.occurrence(), relation, &effect.carrier) {
            return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
        }
        if effect.dense_semantic_alignment {
            effect.physical.dense_rows_for_certified_order()
        } else {
            effect.physical.sparse_projected_rows_for_certified_source(
                effect.source_physical_count,
                effect.deferred.removed_source_positions(),
                &effect.delta.inserted,
            )
        }
    }

    pub(crate) fn cont65_prepare_physical_for_test(
        &self,
        source: &Cont65BoundPhysicalSource,
        relation: SemanticId,
        delta: &RelationDelta,
        target_revision: RevisionId,
    ) -> Result<Cont65PhysicalEffect, PhysicalExecutionError> {
        if source.relation != relation
            || source.source_revision != self.revision.id()
            || self.relation_layouts.get(&relation) != Some(&source.layout)
            || !Arc::ptr_eq(
                &source.physical_identity,
                &Arc::clone(&self.physical),
            )
        {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        let authority = self.physical.relation_roots().get(&relation).ok_or(
            PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
        )?;
        let effect = authority.occurrence().derive_exact_occurrence_effect(target_revision, delta)?;
        if !effect.certifies(&authority.occurrence(), target_revision, delta) {
            return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
        }
        let deferred = effect.to_deferred_authority();
        let removed = effect.removed_handles().iter().map(|handle| {
            authority.locations_map().get(handle).copied().ok_or(
                PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
            )
        }).collect::<Result<Vec<_>, _>>()?;
        let plan = source.root.plan(&removed, &delta.inserted)?;
        let source_dense_semantic_alignment = source.dense_semantic_alignment
            && effect.removed_positions().len() == plan.removed.len()
            && plan.removed.iter().all(|id| {
                id.generation == 0
                    && effect.removed_positions().binary_search(&id.slot).is_ok()
            });
        let dense_semantic_alignment = source_dense_semantic_alignment
            && plan.removed.is_empty()
            && plan.inserted.iter().enumerate().all(|(index, (id, _))| {
                id.slot == source.root.physical_allocated_count() + index && id.generation == 0
            });
        let physical_delta = crate::physical_delta::PhysicalRelationDelta {
            removed: plan.removed.iter().map(|id| {
                Ok((*id, source.root.row(*id).ok_or(
                    PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
                )?))
            }).collect::<Result<Vec<_>, PhysicalExecutionError>>()?,
            inserted: plan.inserted.clone(),
        };
        let successor = source.root.apply(&plan)?;
        let mut mutations = Vec::new();
        Self::append_relation_carrier_mutations(
            self.revision.id(), target_revision, relation, &physical_delta,
            effect.removed_handles(), effect.inserted_handles(), &mut mutations,
        );
        Ok(Cont65PhysicalEffect {
            physical: successor,
            cont68_source_stamp: source.root.cont68_source_stamp(),
            dense_semantic_alignment,
            source_dense_semantic_alignment,
            source_physical_count: source.root.physical_allocated_count(),
            delta: physical_delta,
            inserted_handles: effect.inserted_handles().to_vec(),
            deferred,
            carrier: kernel_semantics::CarrierCommitEffect::new(
                self.revision.id(), target_revision, mutations,
            ),
        })
    }
}

#[cfg(test)]
#[derive(Clone)]
pub(crate) struct Cont68GammaI64Count {
    left_multiplicity: kernel_persistent::PersistentOrdMap<i64, u64>,
    right_multiplicity: kernel_persistent::PersistentOrdMap<i64, u64>,
    count: u128,
    source_revision: RevisionId,
    right_relation: SemanticId,
    physical_source_stamp: Arc<()>,
}

#[cfg(test)]
impl Cont68GammaI64Count {
    pub(crate) fn count(&self) -> u128 { self.count }

    fn read_i64(
        root: &crate::rnd_cont62_chunk_authority::cont65_link_free::LinkFree65,
    ) -> Result<kernel_persistent::PersistentOrdMap<i64, u64>, PhysicalExecutionError> {
        use crate::rnd_cont62_chunk_authority::cont65_link_free::BorrowedCell67;
        let mut multiplicity = kernel_persistent::PersistentOrdMap::default();
        root.visit_dense_chunks_borrowed(|chunk| {
            if let Some(values) = chunk.i64_column(0) {
                for value in values {
                    let value = value.ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
                    let next = multiplicity.get(&value).copied().unwrap_or(0_u64)
                        .checked_add(1).ok_or(PhysicalExecutionError::TransitionEpochExhausted)?;
                    multiplicity.insert(value, next);
                }
            } else {
                for offset in 0..chunk.len() {
                    let row = chunk.row(offset).ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
                    let value = match row.cell(0)? {
                        BorrowedCell67::I64(value) => value,
                        BorrowedCell67::General(kernel_model::Value::I64(value)) => *value,
                        _ => return Err(PhysicalExecutionError::ColumnShapeMismatch),
                    };
                    let next = multiplicity.get(&value).copied().unwrap_or(0_u64)
                        .checked_add(1).ok_or(PhysicalExecutionError::TransitionEpochExhausted)?;
                    multiplicity.insert(value, next);
                }
            }
            Ok(())
        })?;
        Ok(multiplicity)
    }

    fn physical_i64(row: &kernel_query::Row) -> Result<i64, PhysicalExecutionError> {
        match row.as_slice() {
            [kernel_model::Value::I64(value)] => Ok(*value),
            _ => Err(PhysicalExecutionError::ColumnShapeMismatch),
        }
    }

    pub(crate) fn advance(
        &self, bundle: &RuntimeRevisionBundle, effect: &Cont65PhysicalEffect,
        source: &Cont65BoundPhysicalSource,
        target_revision: RevisionId,
    ) -> Result<Self, PhysicalExecutionError> {
        if self.source_revision != source.source_revision
            || self.right_relation != source.relation
            || !Arc::ptr_eq(&self.physical_source_stamp, &source.root.cont68_source_stamp())
            || !Arc::ptr_eq(&effect.cont68_source_stamp, &self.physical_source_stamp)
            || effect.carrier.source_revision() != self.source_revision
            || effect.carrier.target_revision() != target_revision
        {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        let authority = bundle.physical.relation_roots().get(&self.right_relation)
            .ok_or(PhysicalExecutionError::MissingRuntimeRelationBinding(self.right_relation))?;
        if bundle.revision.id() != self.source_revision
            || !effect.deferred.certifies_carrier_transition(
                &authority.occurrence(), self.right_relation, &effect.carrier,
            ) {
            return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
        }
        let mut next = self.clone();
        for (_, row) in &effect.delta.removed {
            let key = Self::physical_i64(row)?;
            let before = next.right_multiplicity.get(&key).copied().unwrap_or(0);
            let after = before.checked_sub(1).ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
            let subtract = u128::from(next.left_multiplicity.get(&key).copied().unwrap_or(0));
            next.count = next.count.checked_sub(subtract)
                .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
            if after == 0 { next.right_multiplicity.remove(&key); }
            else { next.right_multiplicity.insert(key, after); }
        }
        for (_, row) in &effect.delta.inserted {
            let key = Self::physical_i64(row)?;
            let before = next.right_multiplicity.get(&key).copied().unwrap_or(0);
            let after = before.checked_add(1).ok_or(PhysicalExecutionError::TransitionEpochExhausted)?;
            let add = u128::from(next.left_multiplicity.get(&key).copied().unwrap_or(0));
            next.count = next.count.checked_add(add)
                .ok_or(PhysicalExecutionError::TransitionEpochExhausted)?;
            next.right_multiplicity.insert(key, after);
        }
        next.source_revision = target_revision;
        next.physical_source_stamp = effect.physical.cont68_source_stamp();
        Ok(next)
    }
}

#[cfg(test)]
impl RuntimeRevisionBundle {
    pub(crate) fn cont68_bootstrap_exact_i64_gamma_for_test(
        &self,
        left: &Cont65BoundPhysicalSource,
        right: &Cont65BoundPhysicalSource,
        equivalence: SemanticId,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Cont68GammaI64Count, PhysicalExecutionError> {
        use kernel_semantics::EquivalenceModule;
        if left.relation == right.relation
            || self.revision.semantic_context().environment.module(equivalence)
                != Some(EquivalenceModule::I64Exact.digest())
        {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        }
        registry.validate_context(self.revision.semantic_context())?;
        for source in [left, right] {
            if source.source_revision != self.revision.id()
                || self.relation_layouts.get(&source.relation) != Some(&source.layout)
                || !Arc::ptr_eq(&source.physical_identity,
                    &Arc::clone(&self.physical))
                || !source.dense_semantic_alignment
            {
                return Err(PhysicalExecutionError::StalePreparedTransition);
            }
        }
        let left_multiplicity = Cont68GammaI64Count::read_i64(&left.root)?;
        let right_multiplicity = Cont68GammaI64Count::read_i64(&right.root)?;
        let mut count = 0_u128;
        for (key, multiplicity) in &left_multiplicity {
            let right_count = right_multiplicity.get(key).copied().unwrap_or(0);
            count = count.checked_add(u128::from(*multiplicity) * u128::from(right_count))
                .ok_or(PhysicalExecutionError::TransitionEpochExhausted)?;
        }
        Ok(Cont68GammaI64Count {
            left_multiplicity, right_multiplicity, count,
            source_revision: self.revision.id(), right_relation: right.relation,
            physical_source_stamp: right.root.cont68_source_stamp(),
        })
    }
}

#[cfg(test)]
impl RuntimeRevisionBundle {
    /// CONT69: one GammaPrimary owner is seeded by the borrowed physical
    /// column stream; no additional Γ count map is retained.
    pub(crate) fn cont69_bootstrap_gamma_primary_for_test(
        &self,
        sources: [&Cont65BoundPhysicalSource; 2],
        anti_id: kernel_types::MaterializationId,
        gamma_id: kernel_types::MaterializationId,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<std::sync::Arc<kernel_query::gamma_primary_cfmd::GammaPrimaryCarrierFrame>, PhysicalExecutionError> {
        self.cont71_bootstrap_gamma_primary_for_test(
            sources, anti_id, gamma_id, registry, false,
        )
    }

    pub(crate) fn cont71_bootstrap_gamma_primary_for_test(
        &self,
        sources: [&Cont65BoundPhysicalSource; 2],
        anti_id: kernel_types::MaterializationId,
        gamma_id: kernel_types::MaterializationId,
        registry: &kernel_semantics::SemanticRegistry,
        direct: bool,
    ) -> Result<std::sync::Arc<kernel_query::gamma_primary_cfmd::GammaPrimaryCarrierFrame>, PhysicalExecutionError> {
        use crate::rnd_cont62_chunk_authority::cont65_link_free::BorrowedCell67;
        use kernel_query::gamma_primary_cfmd::{GammaAuthoritativeRowView, GammaPrimaryCarrierFrame};
        let anti = self.materialization_specs.get(&anti_id).ok_or(
            PhysicalExecutionError::MaterializationDependencyIndexMismatch,
        )?;
        let gamma = self.materialization_specs.get(&gamma_id).ok_or(
            PhysicalExecutionError::MaterializationDependencyIndexMismatch,
        )?;
        let RelExpr::AntiJoin { left, right, left_column, right_column, .. } = anti else {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        };
        let (RelExpr::Scan(left_relation), RelExpr::Scan(right_relation)) =
            (left.as_ref(), right.as_ref()) else {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        };
        if sources[0].relation != *left_relation || sources[1].relation != *right_relation {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        let columns = [*left_column, *right_column];
        let context = self.revision.semantic_context();
        let frame = GammaPrimaryCarrierFrame::compile_pair(
            self.revision.id(), anti, gamma, context, registry,
        )?.ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
        let mut authoritative = Vec::with_capacity(2);
        for source in sources {
            let authority = self.physical.relation_roots().get(&source.relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(source.relation),
            )?;
            let rows = self.revision.state().model.relations.get_shared(&source.relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(source.relation),
            )?;
            authoritative.push(GammaAuthoritativeRowView::bind(&authority.occurrence(), rows)?);
        }
        let [left_view, right_view] = <[_; 2]>::try_from(authoritative)
            .map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?;
        let views = [left_view, right_view];
        let mut direct_builder = if direct {
            Some(frame.begin_source_bound_exact_i64_bootstrap(
                self.revision.id(), views.clone(), context, registry,
            )?)
        } else { None };
        let mut retained_builder = if direct { None } else {
            Some(frame.begin_exact_i64_bootstrap(context, registry)?)
        };
        for (side, source) in sources.into_iter().enumerate() {
            if source.source_revision != self.revision.id()
                || !source.dense_semantic_alignment
                || !std::sync::Arc::ptr_eq(
                    &source.physical_identity,
                    &Arc::clone(&self.physical),
                )
                || self.relation_layouts.get(&source.relation) != Some(&source.layout)
            {
                return Err(PhysicalExecutionError::StalePreparedTransition);
            }
            let rows = self.revision.state().model.relations.get_shared(&source.relation)
                .ok_or(PhysicalExecutionError::MissingRuntimeRelationBinding(source.relation))?;
            let mut ordinal = 0_usize;
            source.root.visit_dense_chunks_borrowed(|chunk| {
                if chunk.base_slot() != ordinal {
                    return Err(PhysicalExecutionError::ColumnShapeMismatch);
                }
                if let Some(values) = chunk.i64_column(columns[side]) {
                    for value in values {
                        let value = value.ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
                        let carrier = rows.carrier_at(ordinal).ok_or(
                            PhysicalExecutionError::ColumnShapeMismatch,
                        )?;
                        if let Some(builder) = direct_builder.as_mut() {
                            builder.push(side, carrier, value)?;
                        } else if let Some(builder) = retained_builder.as_mut() {
                            builder.push(side, carrier, value)?;
                        }
                        ordinal += 1;
                    }
                } else {
                    for offset in 0..chunk.len() {
                        let borrowed = chunk.row(offset).ok_or(
                            PhysicalExecutionError::ColumnShapeMismatch,
                        )?;
                        let value = match borrowed.cell(columns[side])? {
                            BorrowedCell67::I64(value) => value,
                            BorrowedCell67::General(kernel_model::Value::I64(value)) => *value,
                            _ => return Err(PhysicalExecutionError::ColumnShapeMismatch),
                        };
                        let carrier = rows.carrier_at(ordinal).ok_or(
                            PhysicalExecutionError::ColumnShapeMismatch,
                        )?;
                        if let Some(builder) = direct_builder.as_mut() {
                            builder.push(side, carrier, value)?;
                        } else if let Some(builder) = retained_builder.as_mut() {
                            builder.push(side, carrier, value)?;
                        }
                        ordinal += 1;
                    }
                }
                Ok(())
            })?;
            if ordinal != rows.len() {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(source.relation));
            }
        }
        if let Some(builder) = direct_builder {
            Ok(builder.finish()?)
        } else {
            Ok(retained_builder
                .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?
                .finish()
                .bind_authoritative_rows(views, context, registry)?)
        }
    }
}

#[cfg(test)]
impl RuntimeRevisionBundle {
    pub(crate) fn cont69_advance_primary_for_test(
        &self,
        frame: &std::sync::Arc<kernel_query::gamma_primary_cfmd::GammaPrimaryCarrierFrame>,
        relation: SemanticId,
        effect: &Cont65PhysicalEffect,
        target_revision: &kernel_revision::Revision,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(std::sync::Arc<kernel_query::gamma_primary_cfmd::GammaPrimaryCarrierFrame>, kernel_query::gamma_primary_cfmd::GammaPrimaryCarrierEffect), PhysicalExecutionError> {
        if frame.revision() != self.revision.id()
            || effect.carrier.source_revision() != self.revision.id()
            || effect.carrier.target_revision() != target_revision.id()
            || target_revision.semantic_context() != self.revision.semantic_context()
        {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        let source_views = frame.authoritative_views().ok_or(
            PhysicalExecutionError::MaterializationDependencyIndexMismatch,
        )?;
        let mut next_views = Vec::new();
        for (side, source_view) in source_views.iter().enumerate() {
            let owner_relation = frame.relations()[side];
            let authority = self.physical.relation_roots().get(&owner_relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(owner_relation),
            )?;
            let target_rows = target_revision.state().model.relations
                .get_shared(&owner_relation).ok_or(
                    PhysicalExecutionError::MissingRuntimeRelationBinding(owner_relation),
                )?;
            let next = if owner_relation == relation {
                source_view.successor_from_deferred_revision_rows(
                    owner_relation, &authority.occurrence(), &effect.deferred,
                    target_rows, &effect.carrier,
                )?
            } else {
                source_view.successor_from_revision_rows(
                    owner_relation, &authority.occurrence(), &authority.occurrence(),
                    target_rows, &effect.carrier,
                )?
            };
            next_views.push(next);
        }
        let [left, right] = <[_; 2]>::try_from(next_views)
            .map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?;
        Ok(frame.advance_on_authoritative_rows_sparse(
            &effect.carrier, [left, right],
            self.revision.semantic_context(), registry,
        )?)
    }
}

#[cfg(test)]
impl RuntimeRevisionBundle {
    pub(crate) fn cont69_gamma_source_views_for_test(
        &self, relations: [SemanticId; 2],
    ) -> Result<[kernel_query::gamma_primary_cfmd::GammaAuthoritativeRowView; 2], PhysicalExecutionError> {
        let mut views = Vec::new();
        for relation in relations {
            let authority = self.physical.relation_roots().get(&relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
            )?;
            let rows = self.revision.state().model.relations.get_shared(&relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
            )?;
            views.push(kernel_query::gamma_primary_cfmd::GammaAuthoritativeRowView::bind(
                &authority.occurrence(), rows,
            )?);
        }
        <[_; 2]>::try_from(views).map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)
    }
}


/// Source-issued old-Carrier identity for physical deletions. A full revision
/// exposes its existing Carrier without reconstructing its row; rowless
/// candidates certify birth separately from pinned checkpoint/WAL lineage.
trait SourceCarrierIssuer397 {
    fn deferred_birth_certificate397(&self) -> bool;
    fn issue_deleted_carrier397(
        &self,
        relation: SemanticId,
        handle: kernel_types::StableRowHandle,
        row: &[kernel_model::Value],
    ) -> Result<Option<Arc<kernel_model::Carrier>>, PhysicalExecutionError>;
}

impl SourceCarrierIssuer397 for kernel_revision::Revision {
    fn deferred_birth_certificate397(&self) -> bool {
        false
    }

    fn issue_deleted_carrier397(
        &self,
        relation: SemanticId,
        handle: kernel_types::StableRowHandle,
        row: &[kernel_model::Value],
    ) -> Result<Option<Arc<kernel_model::Carrier>>, PhysicalExecutionError> {
        let rows = self.state().model.relations.get_shared(&relation).ok_or(
            PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
        )?;
        if !rows.is_carrier_owned() {
            return Ok(None);
        }
        let rank = rows.carrier_rank_in_order(handle).ok_or(
            PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
        )?;
        let carrier =
            rows.carrier_at(rank)
                .ok_or(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    relation,
                ))?;
        if carrier.owner() != kernel_model::CarrierOwner::Relation(relation)
            || carrier.occurrence() != handle
            || carrier.source_revision() > self.id()
            || carrier.relation_row().map(|r| r.as_slice()) != Some(row)
        {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                relation,
            ));
        }
        Ok(Some(Arc::clone(carrier)))
    }
}

impl SourceCarrierIssuer397 for kernel_revision::RowlessRevisionCandidate {
    fn deferred_birth_certificate397(&self) -> bool {
        true
    }

    fn issue_deleted_carrier397(
        &self,
        _relation: SemanticId,
        _handle: kernel_types::StableRowHandle,
        _row: &[kernel_model::Value],
    ) -> Result<Option<Arc<kernel_model::Carrier>>, PhysicalExecutionError> {
        // The rowless publisher must apply certify_previous_births383 before WAL.
        Ok(None)
    }
}

// Exact B1 -> physical -> Carrier producer shared by full and rowless owners.
impl<R: kernel_revision::RevisionSemanticAuthority + SourceCarrierIssuer397> RuntimeRevisionBundle<R> {
    #[cfg(test)]
    pub(crate) fn cont368_source_physical_effect_for_test(
        &self,
        mutations: &[RevisionRelationMutation<'_>],
        target_revision: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(Arc<crate::DirectRelationSetRoot>, kernel_semantics::CarrierCommitEffect), PhysicalExecutionError> {
        let edge = self.prepare_relation_transition_edge(
            mutations, target_revision, registry, None, None, false, false,
        )?;
        Ok((edge.physical, edge.carrier_effect))
    }

    fn storage_resolved_relations_for_touched(
        &self,
        touched_relations: &BTreeSet<SemanticId>,
    ) -> BTreeSet<SemanticId> {
        let mut needed = BTreeSet::new();
        for (id, state) in &self.materializations {
            if !matches!(state, RuntimeMaterializationState::Maintained(_)) {
                continue;
            }
            if let Some(dependencies) = self.materialization_dependencies.get(id) {
                needed.extend(
                    dependencies
                        .iter()
                        .copied()
                        .filter(|relation| touched_relations.contains(relation)),
                );
            }
        }
        needed
    }

    fn prepare_source_physical_handoffs180<'delta, 'proof>(
        &self,
        mutations: &'delta [RevisionRelationMutation<'_>],
        target_revision: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
        certified_transitions: Option<&'proof BTreeMap<SemanticId, SourceBoundOccurrenceIntent>>,
    ) -> Result<Vec<SourcePhysicalHandoff<'delta, 'proof>, cfmd_allocator::NativeAllocation>, PhysicalExecutionError> {
        let mut handoffs = Vec::with_capacity_in(mutations.len(), cfmd_allocator::NativeAllocation);
        for mutation in mutations {
            let layout = self.relation_layouts[&mutation.relation];
            let pinned = self.physical.pin_relation_epoch307(mutation.relation)?;
            let authority = pinned.source();
            // CONT24 BLOCK-DECISION: repeated witness advance is an
            // implementation consequence, not a semantic obligation.
            // CONT23 20k edge witness median ~5.38 us (low-overhead).
            // Future design: consume ONE source-bound certified transition.
            // One logical witness advance is required, not one per layer.
            // Only a receipt tied to this exact immutable source is reusable;
            // arbitrary-target, replay and manually assembled test endpoints
            // retain independent source validation and witness formation.
            let receipt =
                certified_transitions.and_then(|receipts| receipts.get(&mutation.relation));
            if let Some(receipt) = receipt {
                if pinned.certify_receipt(
                    target_revision,
                    mutation.delta,
                    &receipt.advance,
                ).is_err() {
                    return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
                }
            }
            let local_advance = if receipt.is_none() {
                Some(pinned.derive_receipt320(
                    target_revision,
                    mutation.delta,
                    registry,
                ).map_err(|error| {
                    if pass653_profile_prepare_enabled() {
                        eprintln!("PASS653_EDGE_ERROR|stage=advance_witness|relation={:?}|error={error:?}", mutation.relation);
                    }
                    error
                })?)
            } else {
                None
            };
            let advance = match receipt {
                Some(receipt) => std::borrow::Cow::Borrowed(&receipt.advance),
                None => std::borrow::Cow::Owned(
                    local_advance.expect("uncertified transition computed locally")
                ),
            };
            // A source-bound receipt owns exact physical IDs. Uncertified callers
            // derive their ID mapping from the same authoritative source witness.
            let removed_physical = if let Some(receipt) = receipt {
                if receipt.removed_physical.len() != advance.removed_handles().len() {
                    return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                        mutation.relation,
                    ));
                }
                // CONT174: certify the *identity* of every source-bound
                // physical removal before mutating any relation. A valid B1
                // transition and correct row values are not sufficient:
                // two Bag occurrences can have identical payloads but
                // different physical generations/slots. This also prevents
                // future direct-owner producers accepting a foreign locator.
                for (&handle, &physical_id) in advance
                    .removed_handles()
                    .iter()
                    .zip(&receipt.removed_physical)
                {
                    if authority.locations_map().get(&handle).copied() != Some(physical_id) {
                        return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                            mutation.relation,
                        ));
                    }
                }
                std::borrow::Cow::Borrowed(receipt.removed_physical.as_slice())
            } else {
                let fallback_ids = advance
                    .removed_handles()
                    .iter()
                    .map(|handle| {
                        authority.locations_map().get(handle).copied().ok_or(
                            PhysicalExecutionError::LogicalPhysicalStateMismatch(mutation.relation),
                        )
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                std::borrow::Cow::Owned(fallback_ids)
            };
            handoffs.push(SourcePhysicalHandoff {
                relation: mutation.relation,
                layout,
                delta: mutation.delta,
                advance,
                removed_physical,
            });
        }
        Ok(handoffs)
    }

    fn prepare_relation_transition_edge<'delta, 'proof>(
        &self,
        mutations: &'delta [RevisionRelationMutation<'_>],
        target_revision: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
        certified_transitions: Option<&'proof BTreeMap<SemanticId, SourceBoundOccurrenceIntent>>,
        derived_carrier_effect: Option<&kernel_semantics::CarrierCommitEffect>,
        resolve_all_relations: bool,
        retain_mixed_durable_receipts: bool,
    ) -> Result<PreparedRelationTransitionEdge<'delta, 'proof>, PhysicalExecutionError> {
        self.certify_relation_layout_registry()?;
        let profile = pass653_profile_prepare_enabled();
        let total_started = profile.then(std::time::Instant::now);
        let mut physical_us = 0.0_f64;
        let touched_relations = mutations
            .iter()
            .map(|mutation| mutation.relation)
            .collect::<BTreeSet<_>>();
        // Mixed/object preparation previously resolved every changed relation.
        // Preserve that contract; relation-only preparation only needs the
        // subset consumed by maintained materializations.
        let resolved_relations = if resolve_all_relations {
            touched_relations.clone()
        } else {
            self.storage_resolved_relations_for_touched(&touched_relations)
        };
        let witness_started = profile.then(std::time::Instant::now);
        let phase1060 = cfmd_allocator::AllocationPhase::start("edge1060_handoffs");
        let handoffs = self.prepare_source_physical_handoffs180(
            mutations, target_revision, registry, certified_transitions,
        )?;
        drop(phase1060);
        let witness_us = witness_started.map_or(0.0, |start| start.elapsed().as_secs_f64() * 1e6);
        if self.physical.revision() != self.revision.id()
            || self.physical.semantic_context() != self.revision.semantic_context()
        {
            return Err(PhysicalExecutionError::RevisionBindingMismatch);
        }
        let receipts = handoffs.iter().map(|handoff| (
            handoff.relation, handoff.delta, handoff.advance.as_ref(),
        )).collect::<Vec<_>>();
        for handoff in &handoffs {
            let source = self.physical.read_relation_epoch320(handoff.relation, handoff.layout)?;
            if handoff.advance.removed_handles().iter()
                .zip(handoff.removed_physical.iter())
                .any(|(&handle, &id)| source.physical_id(handle) != Some(id))
            {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(handoff.relation));
            }
        }
        let stage_started = profile.then(std::time::Instant::now);
        let phase1060 = cfmd_allocator::AllocationPhase::start("edge1060_physical");
        let direct = self.physical.prepare_from_receipts(target_revision, &receipts, registry)?;
        let mut direct_effects = direct.physical_changes181(&receipts)?;
        drop(phase1060);
        physical_us += stage_started.map_or(0.0, |start| start.elapsed().as_secs_f64() * 1e6);
        let phase1060 = cfmd_allocator::AllocationPhase::start("edge1060_assemble");
        let mut physical_changes = Vec::with_capacity(handoffs.len());
        let mut physical_receipts196 = Vec::with_capacity(handoffs.len());
        for handoff in &handoffs {
            let effect = direct_effects.remove(&handoff.relation).ok_or(
                PhysicalExecutionError::LogicalPhysicalStateMismatch(handoff.relation),
            )?;
            if retain_mixed_durable_receipts {
                physical_receipts196.push(PhysicalTransitionReceipt196 {
                    relation: handoff.relation,
                    removed: handoff.advance.removed_handles().iter().copied()
                        .zip(effect.removed.iter().map(|(id, _)| *id)).collect(),
                    inserted: handoff.advance.inserted_handles().iter().copied()
                        .zip(effect.inserted.iter().map(|(id, _)| *id)).collect(),
                    removed_rows: effect.removed.iter().map(|(_, row)| row.clone()).collect(),
                    inserted_rows: effect.inserted.iter().map(|(_, row)| row.clone()).collect(),
                });
            }
            physical_changes.push((handoff.relation, handoff.layout, effect));
        }
        if !direct_effects.is_empty() {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let physical = Arc::clone(direct.successor());
        let (resolved, carrier_effect) =
            self.assemble_source_physical_effects181(
                &handoffs, &physical_changes, target_revision, registry,
                &direct, &resolved_relations, derived_carrier_effect,
            )?;
        // The unique sparse→stamped producer has already certified every
        // unchanged relation against the pinned source Arc, Γ content,
        // physical pages and locator authority. Repeating the full O(S)
        // scan here cannot strengthen that exact-source proof.
        let p09_admission338 = direct.issue_p16_admission338(
            &self.physical, target_revision, &self.relation_layouts,
            self.revision.schema_binding(),
        )?;

        drop(phase1060);
        let support_us = 0.0_f64;

        if profile {
            eprintln!(
                "PASS653_EDGE_PROFILE|relations={}|resolved_relations={}|witness_us={witness_us:.3}|physical_us={physical_us:.3}|support_us={support_us:.3}|total_us={:.3}",
                mutations.len(),
                resolved_relations.len(),
                total_started
                    .expect("profile timer enabled")
                    .elapsed()
                    .as_secs_f64()
                    * 1e6,
            );
        }

        let source_advances405 = SourceAdvances1080::from_handoffs(handoffs);
        Ok(PreparedRelationTransitionEdge {
            source_advances405,
            physical_receipts196,
            p09_admission338,
            physical,
            resolved,
            carrier_effect,
        })
    }

    fn assemble_source_physical_effects181(
        &self,
        handoffs: &[SourcePhysicalHandoff<'_, '_>],
        changes: &[(
            SemanticId,
            LayoutBinding,
            crate::physical_delta::PhysicalRelationDelta,
        )],
        target_revision: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
        direct: &crate::DirectRelationSetCandidate,
        resolved_relations: &BTreeSet<SemanticId>,
        derived_carrier_effect: Option<&kernel_semantics::CarrierCommitEffect>,
    ) -> Result<
        (
            BTreeMap<SemanticId, StorageResolvedRelationDelta>,
            kernel_semantics::CarrierCommitEffect,
        ),
        PhysicalExecutionError,
    > {
        if handoffs.len() != changes.len() {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let mut resolved = BTreeMap::new();
        let mut carrier_mutations = Vec::new();
        for (handoff, (relation, layout, effect)) in handoffs.iter().zip(changes) {
            if handoff.relation != *relation || handoff.layout != *layout {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    handoff.relation,
                ));
            }
            let advance = handoff.advance.as_ref();
            let authority = self.physical.relation_roots().get(relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(*relation),
            )?;
            if advance.removed_handles().len() != effect.removed.len()
                || advance.inserted_handles().len() != effect.inserted.len()
                || effect
                    .removed
                    .iter()
                    .map(|(id, _)| *id)
                    .ne(handoff.removed_physical.iter().copied())
            {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    *relation,
                ));
            }
            if resolved_relations.contains(relation) {
                let admitted_source = self
                    .physical
                    .pin_relation_epoch307(*relation)?
                    .admitted_b1_source330()?;
                resolved.insert(
                    *relation,
                    effect.resolved_with_source163(
                        *relation,
                        handoff.delta,
                        &admitted_source,
                        advance,
                        handoff.removed_physical.as_ref(),
                        self.revision.semantic_context(),
                        registry,
                        self.revision.schema_binding(),
                    )?,
                );
            }
            direct.certify_source_bound_locations302(&self.physical, *relation, advance, effect)?;
            if derived_carrier_effect.is_none() {
                self.append_relation_carrier_mutations397(
                    target_revision,
                    *relation,
                    effect,
                    advance.removed_handles(),
                    advance.inserted_handles(),
                    &mut carrier_mutations,
                )?;
            }
        }
        let carrier_effect = derived_carrier_effect.cloned().unwrap_or_else(|| {
            kernel_semantics::CarrierCommitEffect::new(
                self.revision.id(),
                target_revision,
                carrier_mutations,
            )
        });
        if derived_carrier_effect.is_some() {
            // A caller-supplied, otherwise source-bound effect cannot substitute
            // a newly minted birth for a source-owned previous Carrier.
            for (handoff, (_, _, physical_delta)) in handoffs.iter().zip(changes) {
                for ((_, row), &handle) in physical_delta
                    .removed
                    .iter()
                    .zip(handoff.advance.removed_handles())
                {
                    let prior = carrier_effect
                        .mutations()
                        .iter()
                        .find(|mutation| {
                            mutation.source().is_some_and(|source| {
                                source.owner
                                    == kernel_model::CarrierOwner::Relation(handoff.relation)
                                    && source.occurrence == handle
                            })
                        })
                        .and_then(kernel_semantics::CarrierMutation::previous)
                        .ok_or(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                            handoff.relation,
                        ))?;
                    match self
                        .revision
                        .issue_deleted_carrier397(handoff.relation, handle, row)?
                    {
                        Some(issued) if issued.as_ref() != prior.as_ref() => {
                            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                                handoff.relation,
                            ));
                        }
                        None if !self.revision.deferred_birth_certificate397()
                            && self.physical.relation(handoff.relation).is_none_or(|leaf| {
                                leaf.revision() != self.revision.id()
                                    || prior.source_revision() != self.revision.id()
                            }) =>
                        {
                            return Err(PhysicalExecutionError::InvalidRevisionTransition);
                        }
                        _ => {}
                    }
                }
            }
        }
        Ok((resolved, carrier_effect))
    }

    fn append_relation_carrier_mutations397(
        &self,
        target_revision: RevisionId,
        relation: SemanticId,
        physical_delta: &crate::physical_delta::PhysicalRelationDelta,
        removed_semantic: &[kernel_types::StableRowHandle],
        inserted_semantic: &[kernel_types::StableRowHandle],
        mutations: &mut Vec<kernel_semantics::CarrierMutation>,
    ) -> Result<(), PhysicalExecutionError> {
        let source_revision = self.revision.id();
        mutations.reserve(physical_delta.removed.len() + physical_delta.inserted.len());
        for ((_, row), handle) in physical_delta.removed.iter().zip(removed_semantic) {
            let old = match self
                .revision
                .issue_deleted_carrier397(relation, *handle, row)?
            {
                Some(carrier) => carrier,
                None => {
                    // A full materialized source cannot manufacture historical
                    // birth from its current head after an untouched relation
                    // has crossed a model-only epoch. Rowless supplies the
                    // independently checked birth before durable publication.
                    let leaf = self.physical.relation(relation).ok_or(
                        PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
                    )?;
                    if !self.revision.deferred_birth_certificate397()
                        && leaf.revision() != source_revision
                    {
                        return Err(PhysicalExecutionError::InvalidRevisionTransition);
                    }
                    Arc::new(kernel_model::Carrier::new_relation_occurrence(
                        relation,
                        Arc::new(row.clone()),
                        source_revision,
                        *handle,
                        Arc::from([]),
                    ))
                }
            };
            mutations.push(kernel_semantics::CarrierMutation::Delete {
                source: kernel_semantics::SourceOccurrenceHandle::new(
                    source_revision,
                    kernel_model::CarrierOwner::Relation(relation),
                    *handle,
                ),
                old,
            });
        }
        for ((_, row), handle) in physical_delta.inserted.iter().zip(inserted_semantic) {
            mutations.push(kernel_semantics::CarrierMutation::Create {
                new: Arc::new(kernel_model::Carrier::new_relation_occurrence(
                    relation,
                    Arc::new(row.clone()),
                    target_revision,
                    *handle,
                    Arc::from([]),
                )),
            });
        }
        Ok(())
    }

    #[cfg(test)]
    fn append_relation_carrier_mutations(
        source_revision: RevisionId,
        target_revision: RevisionId,
        relation: SemanticId,
        physical_delta: &crate::physical_delta::PhysicalRelationDelta,
        removed_semantic: &[kernel_types::StableRowHandle],
        inserted_semantic: &[kernel_types::StableRowHandle],
        mutations: &mut Vec<kernel_semantics::CarrierMutation>,
    ) {
        mutations.reserve(physical_delta.removed.len() + physical_delta.inserted.len());
        for ((_, row), handle) in physical_delta.removed.iter().zip(removed_semantic) {
            mutations.push(kernel_semantics::CarrierMutation::Delete {
                source: kernel_semantics::SourceOccurrenceHandle::new(
                    source_revision,
                    kernel_model::CarrierOwner::Relation(relation),
                    *handle,
                ),
                old: Arc::new(kernel_model::Carrier::new_relation_occurrence(
                    relation,
                    Arc::new(row.clone()),
                    source_revision,
                    *handle,
                    Arc::from([]),
                )),
            });
        }
        for ((_, row), handle) in physical_delta.inserted.iter().zip(inserted_semantic) {
            mutations.push(kernel_semantics::CarrierMutation::Create {
                new: Arc::new(kernel_model::Carrier::new_relation_occurrence(
                    relation,
                    Arc::new(row.clone()),
                    target_revision,
                    *handle,
                    Arc::from([]),
                )),
            });
        }
    }
}

impl RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate> {
    /// The same source-issued B1/physical/Carrier producer used by the full
    /// runtime, followed by a physical-row-backed Γ/M successor certificate.
    /// Not a durable COMMIT: history, maintained state and WAL still require
    /// one jointly admitted root/ACK before publication.
    pub(crate) fn prepare_rowless_relation_successor368(
        &self,
        mutations: &[RevisionRelationMutation<'_>],
        target_revision: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(kernel_revision::RowlessRevisionCandidate, Arc<crate::DirectRelationSetRoot>, kernel_semantics::CarrierCommitEffect), PhysicalExecutionError> {
        let edge = self.prepare_relation_transition_edge(
            mutations, target_revision, registry, None, None, false, false,
        )?;
        let target_reader = PinnedDirectRelationRead::bind(
            edge.physical.as_ref(), target_revision,
        ).map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
        let changes = mutations.iter().map(|mutation| {
            Ok(kernel_revision::RowlessRelationChange1052 {
                relation: mutation.relation,
                removed_positions: edge.source_advances405.get(&mutation.relation).ok_or(
                    PhysicalExecutionError::LogicalPhysicalStateMismatch(mutation.relation),
                )?.removed_positions(),
                inserted: mutation.delta.inserted.as_slice(),
                inserted_handles: edge.source_advances405.get(&mutation.relation).ok_or(PhysicalExecutionError::LogicalPhysicalStateMismatch(mutation.relation))?.inserted_handles(),
                replacements: &[],
                footprint: kernel_validation::RelationMutationFootprint::full(),
            })
        }).collect::<Result<Vec<_>, PhysicalExecutionError>>()?;
        let semantic = self.revision.derive_source_issued_relation_successor(
            target_revision, registry, &changes, &PinnedDirectRelationRead::bind(self.physical.as_ref(), self.revision.id())?, &target_reader,
        ).map_err(|_| PhysicalExecutionError::LogicalRevisionMutationMismatch)?;
        let _admission = edge.p09_admission338.bind_semantic_target345(
            semantic.schema_binding(),
        )?;
        Ok((semantic, edge.physical, edge.carrier_effect))
    }
}

impl<R: kernel_revision::RevisionSemanticAuthority> RuntimeRevisionBundle<R> {
    fn candidate_materializations_for_revision_transition(
        &self,
        resolved: &BTreeMap<SemanticId, StorageResolvedRelationDelta>,
        carrier_effect: &kernel_semantics::CarrierCommitEffect,
        target_revision: &impl kernel_revision::RevisionSemanticAuthority,
        _full_target_rows: Option<&kernel_revision::Revision>,
        target_authorities: &PersistentOrdMap<SemanticId, Arc<crate::DirectRelationRoot>>,
        advances405: &SourceAdvances1080<'_, '_>,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(CandidateMaterializationMap, MaterializationOutputDeltaMap), PhysicalExecutionError>
    {
        let target_revision_id = target_revision.id();
        let total_start = pass652_diag_prepare_enabled().then(std::time::Instant::now);
        let mut candidate_materializations = self.materializations.clone();
        let mut output_deltas = MaterializationOutputDeltaMap::new();
        let affected_relations = carrier_effect
            .mutations()
            .iter()
            .filter_map(|mutation| match mutation.owner() {
                kernel_model::CarrierOwner::Relation(relation) => Some(relation),
                _ => None,
            })
            .collect::<BTreeSet<_>>();
        let mut affected_materializations = PersistentOrdSet::default();
        for relation in affected_relations {
            if let Some(consumers) = self.materializations_by_relation.get(&relation) {
                affected_materializations.extend(consumers.iter().copied());
            }
        }
        if pass652_diag_prepare_enabled() {
            eprintln!(
                "CFMD_DIAG|layer=kernel_plan_prepare|stage=materializations.input|affected={}",
                affected_materializations.len()
            );
        }
        let mut already_advanced = BTreeSet::new();
        for &id in &affected_materializations {
            if !already_advanced.insert(id) {
                continue;
            }
            let dependencies = self
                .materialization_dependencies
                .get(&id)
                .ok_or(PhysicalExecutionError::MaterializationDependencyIndexMismatch)?;
            let source_state = self
                .materializations
                .get(&id)
                .ok_or(PhysicalExecutionError::MaterializationDependencyIndexMismatch)?;
            match source_state {
                RuntimeMaterializationState::GammaPrimary(view) => {
                    let peer = self
                        .materializations
                        .get(&view.peer)
                        .ok_or(PhysicalExecutionError::MaterializationDependencyIndexMismatch)?;
                    let RuntimeMaterializationState::GammaPrimary(peer_view) = peer else {
                        return Err(PhysicalExecutionError::MaterializationDependencyIndexMismatch);
                    };
                    if !Arc::ptr_eq(&view.frame, &peer_view.frame) || view.kind == peer_view.kind {
                        return Err(PhysicalExecutionError::MaterializationDependencyIndexMismatch);
                    }
                    // RND-STAGE: source binding and counterpart identity; measured below.
                    let rnd_mat_profile = pass653_profile_prepare_enabled();
                    let rnd_mat_started = rnd_mat_profile.then(std::time::Instant::now);
                    let source = if view.frame.revision() == self.revision.id() {
                        Arc::clone(&view.frame)
                    } else {
                        view.frame.rebind_revision(self.revision.id())
                    };
                    let anti_view = if view.kind == GammaPrimaryViewKind::AntiJoin { view } else { peer_view };
                    let RelExpr::AntiJoin { left, right, .. } = &anti_view.static_owner.query else {
                        return Err(PhysicalExecutionError::MaterializationDependencyIndexMismatch);
                    };
                    let (RelExpr::Scan(left_relation), RelExpr::Scan(right_relation)) =
                        (left.as_ref(), right.as_ref())
                    else {
                        return Err(PhysicalExecutionError::MaterializationDependencyIndexMismatch);
                    };
                    let source_views = source
                        .authoritative_views()
                        .ok_or(PhysicalExecutionError::MaterializationDependencyIndexMismatch)?;
                    let mut views = Vec::with_capacity(2);
                    for (side, relation) in
                        [*left_relation, *right_relation].into_iter().enumerate()
                    {
                        let authority = target_authorities.get(&relation).ok_or(
                            PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
                        )?;
                        // CONT404: source-issued Carrier lineage and the
                        // independently prepared physical successor are the
                        // complete Γ authority. Never retain target Revision
                        // SharedRelationRows inside a materialization frame.
                        let physical_reader = GammaPhysicalCarrierReader404::successor(
                            relation, Arc::clone(authority), &source_views[side], carrier_effect,
                        )?;
                        let current_source = self.physical.relation_roots().get(&relation).ok_or(
                            PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
                        )?;
                        // A prior Gamma frame may predate unrelated commits.
                        // Pinned roots must still be the same source allocation
                        // or a certified immutable identity lift of it.
                        let issued_source = source_views[side].physical_reader404()
                            .and_then(|reader| reader.as_any().downcast_ref::<GammaPhysicalCarrierReader404>())
                            .ok_or(PhysicalExecutionError::LogicalPhysicalStateMismatch(relation))?;
                        if !Arc::ptr_eq(current_source, &issued_source.physical)
                            && !current_source.certifies_unchanged_epoch_lift_from(
                                issued_source.physical.as_ref(), self.physical.revision(),
                                self.revision.semantic_context(),
                            )
                        {
                            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(relation));
                        }
                        let target_reader = Arc::new(physical_reader);
                        if let Some(advance) = advances405.get(&relation) {
                            let source_witness = self.physical.pin_relation_epoch307(relation)?
                                .admitted_b1_source330()?;
                            let target_witness = target_revision_id;
                            let target_witness = authority.occurrence().admitted_source_epoch(
                                target_witness, target_revision.semantic_context(),
                            )?;
                            views.push(source_views[side].successor_from_certified_physical405(
                                relation, &source_witness, &target_witness,
                                target_reader, advance, advance.exact_delta(), carrier_effect,
                            )?);
                        } else if resolved.contains_key(&relation) {
                            let source_witness = self.physical.pin_relation_epoch307(relation)?
                                .admitted_b1_source330()?;
                            let target_witness = authority.occurrence().admitted_source_epoch(
                                target_revision_id, target_revision.semantic_context(),
                            )?;
                            views.push(source_views[side].successor_from_physical404(
                                relation, &source_witness, &target_witness,
                                target_reader, carrier_effect,
                            )?);
                        } else {
                            if carrier_effect.mutations().iter().any(|mutation| mutation.owner()
                                == kernel_model::CarrierOwner::Relation(relation))
                                || !(Arc::ptr_eq(current_source, authority)
                                    || authority.certifies_unchanged_epoch_lift_from(
                                        current_source.as_ref(), target_revision_id,
                                        target_revision.semantic_context(),
                                    ))
                            {
                                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(relation));
                            }
                            views.push(source_views[side].successor_from_certified_identity405(
                                target_revision_id, target_reader,
                            )?);
                        }
                    }
                    let [left_view, right_view] = <[_; 2]>::try_from(views).map_err(|_| {
                        PhysicalExecutionError::MaterializationDependencyIndexMismatch
                    })?;
                    let rnd_bind_us =
                        rnd_mat_started.map_or(0.0, |t| t.elapsed().as_secs_f64() * 1e6);
                    // RND-STAGE: one source-bound Gamma-cell algebra transition.
                    let rnd_gamma_started = rnd_mat_profile.then(std::time::Instant::now);
                    let (next, effect) = source.advance_on_authoritative_rows(
                        carrier_effect,
                        [left_view, right_view],
                        self.revision.semantic_context(),
                        registry,
                    )?;
                    let rnd_gamma_us =
                        rnd_gamma_started.map_or(0.0, |t| t.elapsed().as_secs_f64() * 1e6);
                    let rnd_project_started = rnd_mat_profile.then(std::time::Instant::now);
                    let (anti_id, anti, gamma_id, gamma) =
                        if view.kind == GammaPrimaryViewKind::AntiJoin {
                            (id, view, view.peer, peer_view)
                        } else {
                            (view.peer, peer_view, id, view)
                        };
                    {
                        let _phase = cfmd_allocator::AllocationPhase::start("gamma1100_factorized_output");
                        let gamma_delta = effect.project_gamma_count_delta(gamma.static_owner.result_type.clone())?;
                        output_deltas.insert_gamma_anti(anti_id, effect, anti.static_owner.result_type.clone());
                        output_deltas.insert(gamma_id, gamma_delta);
                    }
                    let rnd_project_us =
                        rnd_project_started.map_or(0.0, |t| t.elapsed().as_secs_f64() * 1e6);
                    let rnd_views_started = rnd_mat_profile.then(std::time::Instant::now);
                    for (materialization_id, previous) in [(anti_id, anti), (gamma_id, gamma)] {
                        let successor = GammaPrimaryMaterializationView {
                            static_owner: Arc::clone(&previous.static_owner),
                            frame: Arc::clone(&next),
                            peer: previous.peer,
                            kind: previous.kind,
                            transition_epoch: previous
                                .transition_epoch
                                .checked_add(1)
                                .ok_or(kernel_query::RelQueryError::TransitionEpochExhausted)?,
                        };
                        candidate_materializations.insert(
                            materialization_id,
                            RuntimeMaterializationState::GammaPrimary(Arc::new(successor)),
                        );
                        already_advanced.insert(materialization_id);
                    }
                    if rnd_mat_profile {
                        eprintln!(
                            "RND_GAMMA_STAGE|bind_views_us={rnd_bind_us:.3}|advance_us={rnd_gamma_us:.3}|project_exact_deltas_us={rnd_project_us:.3}|install_views_us={:.3}",
                            rnd_views_started
                                .expect("profile enabled")
                                .elapsed()
                                .as_secs_f64()
                                * 1e6
                        );
                    }
                }
                RuntimeMaterializationState::DeferredPhysicalObservation(view) => {
                    if view.sources.len() != dependencies.len()
                        || !view.sources.keys().all(|relation| dependencies.contains(relation))
                    {
                        return Err(PhysicalExecutionError::MaterializationDependencyIndexMismatch);
                    }
                    for (relation, pinned) in &view.sources {
                        let admitted = self.physical.relation(*relation).ok_or(
                            PhysicalExecutionError::MissingRuntimeRelationBinding(*relation),
                        )?;
                        if !Arc::ptr_eq(pinned, admitted)
                            && !admitted.certifies_unchanged_epoch_lift_from(
                                pinned.as_ref(), self.physical.revision(),
                                self.revision.semantic_context(),
                            )
                        {
                            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(*relation));
                        }
                    }
                    let sources = view.sources.keys().map(|relation| {
                        target_authorities.get(relation).cloned()
                            .map(|leaf| (*relation, leaf))
                            .ok_or(PhysicalExecutionError::MissingRuntimeRelationBinding(*relation))
                    }).collect::<Result<BTreeMap<_, _>, _>>()?;
                    let (candidate_state, output_delta) = view.successor(
                        self.revision.id(), target_revision_id, sources,
                        carrier_effect, self.revision.semantic_context(), registry,
                    )?;
                    candidate_materializations.insert(id, candidate_state);
                    output_deltas.insert_effect(id, output_delta);
                }
                RuntimeMaterializationState::CarrierSelected(_) => {
                    let (candidate_state, output_delta) = source_state.advance_carrier_selected(
                        self.revision.id(),
                        target_revision_id,
                        carrier_effect,
                        self.revision.semantic_context(),
                        registry,
                    )?;
                    candidate_materializations.insert(id, candidate_state);
                    output_deltas.insert(id, output_delta);
                }
                RuntimeMaterializationState::Maintained(source_plan) => {
                    let relevant = resolved
                        .iter()
                        .filter(|(relation, _)| dependencies.contains(relation))
                        .map(|(relation, delta)| (*relation, delta.clone()))
                        .collect::<BTreeMap<_, _>>();
                    let (candidate_plan, output_delta) = source_plan
                        .candidate_from_storage_resolved_deltas_for_revision(
                            target_revision_id,
                            &relevant,
                            self.revision.semantic_context(),
                            registry,
                        )?;
                    candidate_materializations
                        .insert(id, RuntimeMaterializationState::Maintained(candidate_plan));
                    output_deltas.insert(id, output_delta);
                }
            }
        }
        pass652_diag_prepare_stage("materializations.total", total_start);
        Ok((candidate_materializations, output_deltas))
    }

}

impl SourceIssuedSchemaReceipts410 {
    /// A single exact source-handle ingress shared by local inverse and WAL
    /// replay. The current Physical/B1 root issues the transition; caller
    /// values cannot nominate a different occurrence with equal payload.
    fn exact_relation_effects643(
        source: &RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
        mutations: &[RevisionRelationMutation<'_>],
        removed: &BTreeMap<SemanticId, Vec<kernel_types::StableRowHandle>>,
        target: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, PhysicalExecutionError> {
        if target <= source.revision.id()
            || mutations.len() != removed.len()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let mut transitions = BTreeMap::new();
        for mutation in mutations {
            let handles = removed.get(&mutation.relation).ok_or(
                PhysicalExecutionError::InvalidRevisionTransition,
            )?;
            if handles.len() != mutation.delta.removed.len()
                || transitions.contains_key(&mutation.relation)
            {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
            let pinned = source.physical.pin_relation_epoch307(mutation.relation)?;
            for (&handle, row) in handles.iter().zip(&mutation.delta.removed) {
                if !pinned.source().matches_raw_row1060(handle, row) {
                    return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(mutation.relation));
                }
            }
            let advance = pinned.admitted_b1_source330()?
                .advance_exact_source_handles641(target, mutation.delta, handles, registry)?;
            pinned.certify_receipt(target, mutation.delta, &advance)?;
            let removed_physical = advance.removed_handles().iter().map(|handle| {
                pinned.source().locations_map().get(handle).copied().ok_or(
                    PhysicalExecutionError::LogicalPhysicalStateMismatch(mutation.relation),
                )
            }).collect::<Result<Vec<_>, _>>()?;
            transitions.insert(mutation.relation, SourceBoundOccurrenceIntent {
                advance, removed_physical,
            });
        }
        Ok(Self {
            source_root: Arc::clone(&source.physical),
            source_identity: source.root_identity,
            transitions,
        })
    }
}

/// Prepared source-pinned rowless publication. This is an in-process atomic
/// revision transition, not a durable WAL acknowledgement.
#[derive(Debug)]
pub struct PreparedRowlessVolatilePublication369 {
    source: Arc<RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>>,
    candidate: RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
    admission: crate::direct_relation_root::RootIssuedP16Admission338,
    output_deltas: MaterializationOutputDeltaMap,
}

impl RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate> {
    /// P16 has already admitted the exact B1/Physical successor. With unchanged
    /// nonrelation authority and zero source VMF, survivors cannot gain a new
    /// local violation and the B1 receipt enforces Set uniqueness. Check the
    /// actual live-ref tags and rule witnesses on the sparse transition. Mixed
    /// flat mixed transitions additionally certify retirement of every removed
    /// consumer; other mixed transitions require complete VMF.
    fn rowless_successor_measure1051(
        &self,
        semantic: &kernel_revision::RowlessRevisionCandidate,
        changes: &[kernel_revision::RowlessRelationChange1052<'_>],
        target_reader: &PinnedDirectRelationRead<'_>,
        registry: &kernel_semantics::SemanticRegistry,
        mixed: bool,
        flat_mixed: bool,
    ) -> Result<kernel_violation::ViolationMeasure<kernel_validation::DynamicViolationWitness>, PhysicalExecutionError> {
        self.violation_state.require_zero()?;
        let full = || kernel_validation::dynamic_violation_measure_from_source(
            semantic.semantic_context(), registry, semantic.non_relation_view().fields,
            semantic.dense_type_extents(), target_reader, semantic.model_rule_witnesses(),
        );
        if mixed && !flat_mixed { return Ok(full()?); }
        if self.violation_state.revision != self.revision.id()
            || self.violation_state.semantic_revision != semantic.semantic_context().revision()
            || self.revision.semantic_context() != semantic.semantic_context()
            || semantic.id() <= self.revision.id()
            || (!flat_mixed && (
                !self.revision.non_relation_view().carriers.shares_storage_with(semantic.non_relation_view().carriers)
                || !self.revision.non_relation_view().lifecycle.shares_storage_with(semantic.non_relation_view().lifecycle)
                || !self.revision.non_relation_view().fields.shares_storage_with(semantic.non_relation_view().fields)))
        {
            return Err(PhysicalExecutionError::RevisionBindingMismatch);
        }
        if !kernel_validation::relation_delta_preserves_zero_dynamic_measure1051(
            semantic.semantic_context(), semantic.dense_type_extents(),
            changes.iter().map(|change| (change.relation, change.inserted)),
            semantic.model_rule_witnesses(),
        )? {
            return Err(PhysicalExecutionError::CandidateViolationStateNonZero);
        }
        // Independent regression oracle, not a second publisher or a fallback.
        if std::env::var_os("CFMD_B1051_AUDIT_VMF").is_some() && !full()?.is_zero() {
            return Err(PhysicalExecutionError::CandidateViolationStateNonZero);
        }
        Ok(kernel_violation::ViolationMeasure::new())
    }

    fn prepare_rowless_volatile_publication369(
        &self,
        mutations: &[RevisionRelationMutation<'_>],
        target_revision: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
        model_transition: Option<(&DurableModelDelta, &DurableModelDelta)>,
        schema_receipts: Option<&SourceIssuedSchemaReceipts410>,
    ) -> Result<(
        RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
        crate::direct_relation_root::RootIssuedP16Admission338,
        MaterializationOutputDeltaMap,
    ), PhysicalExecutionError> {
        self.violation_state.require_zero()?;
        if let Some(issued) = schema_receipts {
            if !Arc::ptr_eq(&self.physical, &issued.source_root)
                || self.root_identity != issued.source_identity
                || !self.source_epoch_token403.certifies(&issued.source_root)
                || issued.transitions.len() != mutations.len()
                || mutations.iter().any(|mutation| !issued.transitions.contains_key(&mutation.relation))
            {
                return Err(PhysicalExecutionError::StalePreparedTransition);
            }
        }
        let next_version = self.root_identity.version.0.checked_add(1)
            .ok_or(PhysicalExecutionError::RuntimeRootVersionExhausted)?;
        let edge = self.prepare_relation_transition_edge(
            mutations, target_revision, registry,
            schema_receipts.map(|issued| &issued.transitions), None, false, false,
        )?;
        let target_reader = PinnedDirectRelationRead::bind(
            edge.physical.as_ref(), target_revision,
        ).map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
        let changes = mutations.iter().map(|mutation| {
            Ok(kernel_revision::RowlessRelationChange1052 {
                relation: mutation.relation,
                removed_positions: edge.source_advances405.get(&mutation.relation).ok_or(
                    PhysicalExecutionError::LogicalPhysicalStateMismatch(mutation.relation),
                )?.removed_positions(),
                inserted: mutation.delta.inserted.as_slice(),
                inserted_handles: edge.source_advances405.get(&mutation.relation).ok_or(PhysicalExecutionError::LogicalPhysicalStateMismatch(mutation.relation))?.inserted_handles(),
                replacements: &[],
                footprint: kernel_validation::RelationMutationFootprint::full(),
            })
        }).collect::<Result<Vec<_>, PhysicalExecutionError>>()?;
        let phase1060 = cfmd_allocator::AllocationPhase::start("prepare1060_ordinary_semantic");
        let semantic_started = pass653_profile_prepare_enabled().then(std::time::Instant::now);
        let mut flat_mixed = false;
        let semantic = if let Some((delta, inverse)) = model_transition {
            let source = self.revision.non_relation_view();
            let mut target = self.revision.clone_non_relation_state();
            if !delta.certifies_canonical_pair1063(inverse, source) {
                return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
            }
            delta.apply_to_nonrelation(target.non_relation_mut());
            if std::env::var_os("CFMD_B1051_AUDIT_VMF").is_some()
                && (DurableModelDelta::between_nonrelation(source, target.view()) != *delta
                    || delta.complement_from_nonrelation(source) != *inverse) {
                return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
            }
            // Exact canonical pairs change every source coordinate once, and the
            // checked complement swaps every membership / restores every preimage.
            // Their composition is the identity, including explicit empty sets.
            if std::env::var_os("CFMD_B1051_AUDIT_VMF").is_some() {
                let _phase = crate::allocation_phase1037::Phase::start("live1057_model_roundtrip");
                let mut scratch = kernel_durability::HistoricalModelRoundtripScratch1056::new_in(cfmd_allocator::MetadataAllocation);
                let accepted = inverse.certifies_reverse_roundtrip1056(delta, source, &mut scratch);
                let mut reversed = target.clone();
                inverse.apply_to_nonrelation(reversed.non_relation_mut());
                if !accepted || !DurableModelDelta::between_nonrelation(reversed.view(), source).is_empty() {
                    return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
                }
            }
            let membership_phase = crate::allocation_phase1037::Phase::start("live1057_flat_membership");
            let derived = self.revision.derive_flat_mixed_successor_from_source1118(
                target_revision, registry, &target, &changes, 
                &PinnedDirectRelationRead::bind(self.physical.as_ref(), self.revision.id())?, &target_reader,
            ).map_err(|_| PhysicalExecutionError::LogicalRevisionMutationMismatch)?;
            drop(membership_phase);
            flat_mixed = derived.is_some();
            let mut semantic = match derived {
                Some(semantic) => semantic,
                None => kernel_revision::RowlessRevisionCandidate::build_checkpoint_from_admitted_source(
                    target_revision, self.revision.semantic_context(), registry, target, &target_reader,
                ).map_err(|_| PhysicalExecutionError::LogicalRevisionMutationMismatch)?,
            };
            semantic.bind_existing_successor_schema_authority(self.revision.schema_binding())
                .map_err(|_| PhysicalExecutionError::RevisionBindingMismatch)?;
            semantic
        } else {
            self.revision.derive_source_issued_relation_successor(
                target_revision, registry, &changes, &PinnedDirectRelationRead::bind(self.physical.as_ref(), self.revision.id())?, &target_reader,
            ).map_err(|_| PhysicalExecutionError::LogicalRevisionMutationMismatch)?
        };
        let admission = edge.p09_admission338.bind_semantic_target345(
            semantic.schema_binding(),
        )?;
        admission.admit(
            &edge.physical, self.revision.id(), target_revision,
            &self.relation_layouts, semantic.schema_binding(),
        )?;
        if let Some(start) = semantic_started {
            eprintln!("CFMD_B1051|stage=semantic|mixed={}|flat={flat_mixed}|us={:.3}", model_transition.is_some(), start.elapsed().as_secs_f64()*1e6);
        }
        drop(phase1060);
        let vmf_started = pass653_profile_prepare_enabled().then(std::time::Instant::now);
        let phase1060 = cfmd_allocator::AllocationPhase::start("prepare1060_vmf");
        let measure = self.rowless_successor_measure1051(
            &semantic, &changes, &target_reader, registry, model_transition.is_some(), flat_mixed,
        )?;
        if let Some(start) = vmf_started {
            eprintln!("CFMD_B1051|stage=vmf|mixed={}|us={:.3}", model_transition.is_some(), start.elapsed().as_secs_f64()*1e6);
        }
        drop(phase1060);
        let violation_state = RuntimeViolationState {
            revision: target_revision,
            semantic_revision: semantic.semantic_context().revision(),
            measure,
            model_rule_witnesses: semantic.model_rule_witnesses().clone(),
        };
        violation_state.require_zero()?;
        let phase1060 = cfmd_allocator::AllocationPhase::start("prepare1060_materialize");
        let (materializations, output_deltas) = self
            .candidate_materializations_for_revision_transition(
                &edge.resolved, &edge.carrier_effect, &semantic, None,
                edge.physical.relation_roots(), &edge.source_advances405, registry,
            )?;
        drop(phase1060);
        let phase1060 = cfmd_allocator::AllocationPhase::start("prepare1060_index_history");
        let mut historical = self.historical.clone();
        Self::index_support_successors(
            &mut historical, target_revision, edge.physical.relation_roots(),
            mutations.iter().map(|mutation| mutation.relation),
        );
        historical.index_carrier_effect(edge.carrier_effect);
        let candidate = RuntimeRevisionBundle {
            gamma_build_policy: self.gamma_build_policy,
            root_identity: RuntimeRootIdentity {
                root_id: self.root_identity.root_id,
                version: RuntimeRootVersion(next_version),
            },
            revision: semantic,
            violation_state,
            source_epoch_token403: SourceEpochRootToken403::issue(&(edge.physical)),
            physical: edge.physical,
            relation_layouts: self.relation_layouts.clone(),
            historical,
            materialization_specs: self.materialization_specs.clone(),
            materializations,
            materialization_dependencies: self.materialization_dependencies.clone(),
            materializations_by_relation: self.materializations_by_relation.clone(),
        };
        drop(phase1060);
        Ok((candidate, admission, output_deltas))
    }
}

impl RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate> {
    /// Prepare a source-owned pure Update through the same runtime semantic,
    /// P16 and maintained-plan transition as ordinary relation mutations.
    /// No WAL is written and no second physical root is issued here.
    fn prepare_source_issued_update_volatile649(
        &self,
        births: &CheckpointCarrierOrigins382,
        effect: &kernel_semantics::CarrierCommitEffect,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(Self, crate::direct_relation_root::RootIssuedP16Admission338,
        MaterializationOutputDeltaMap), PhysicalExecutionError> {
        let receipt = births.issue_runtime_update_receipt649(self, effect, registry)?;
        self.prepare_source_issued_candidate_volatile653(
            receipt.candidate, receipt.resolved, receipt.admission,
            receipt.effect, registry, None,
        )
    }

    fn prepare_source_issued_mixed_volatile653(
        &self,
        births: &CheckpointCarrierOrigins382,
        target: RevisionId,
        edits: &[(SemanticId, crate::direct_relation_root::SourceIssuedRelationEdits647<'_>)],
        registry: &kernel_semantics::SemanticRegistry,
        model_transition: Option<(&DurableModelDelta, &DurableModelDelta)>,
    ) -> Result<(Self, crate::direct_relation_root::RootIssuedP16Admission338,
        MaterializationOutputDeltaMap), PhysicalExecutionError> {
        if !self.source_epoch_token403.certifies(&self.physical)
            || target <= self.revision.id()
        {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        let phase1060 = cfmd_allocator::AllocationPhase::start("prepare1060_finite_physical");
        let candidate = self.physical.prepare_source_issued_edits647(target, edits, registry)?;
        drop(phase1060);
        let phase1060 = cfmd_allocator::AllocationPhase::start("prepare1060_finite_effect");
        let effect = births.issue_canonical_mixed_effect823(
            &candidate.source_carrier_effect652()?,
        )?;
        let resolved = candidate.source_issued_storage_mixed653(
            registry, Some(self.revision.schema_binding()),
        )?;
        let admission = candidate.issue_p16_admission338(
            &self.physical, target, &self.relation_layouts,
            self.revision.schema_binding(),
        )?;
        drop(phase1060);
        self.prepare_source_issued_candidate_volatile653(
            candidate, resolved, admission, effect, registry, model_transition,
        )
    }

    fn prepare_source_issued_candidate_volatile653(
        &self,
        candidate: crate::DirectRelationSetCandidate,
        resolved: BTreeMap<SemanticId, StorageResolvedRelationDelta>,
        issued_admission: crate::direct_relation_root::RootIssuedP16Admission338,
        effect: kernel_semantics::CarrierCommitEffect,
        registry: &kernel_semantics::SemanticRegistry,
        model_transition: Option<(&DurableModelDelta, &DurableModelDelta)>,
    ) -> Result<(Self, crate::direct_relation_root::RootIssuedP16Admission338,
        MaterializationOutputDeltaMap), PhysicalExecutionError> {
        self.violation_state.require_zero()?;
        if !self.source_epoch_token403.certifies(&self.physical)
            || effect.source_revision() != self.revision.id()
            || effect.target_revision() != candidate.successor().revision()
        {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        let target = effect.target_revision();
        let target_reader = PinnedDirectRelationRead::bind(
            candidate.successor(), target,
        ).map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
        let mut changes_owned = Vec::new();
        for (&relation, delta) in &resolved {
            let source = self.physical.pin_relation_epoch307(relation)?;
            let b1 = source.admitted_b1_source330()?;
            let source_positions = delta.removed_handles().iter().map(|&handle| {
                Ok((handle, b1.logical_position_of_handle(handle).ok_or(
                    PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
                )?))
            }).collect::<Result<BTreeMap<_,_>, PhysicalExecutionError>>()?;
            if source_positions.len() != delta.removed_handles().len() {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(relation));
            }
            let mut positions = source_positions.values().copied().collect::<Vec<_>>();
            positions.sort_unstable();
            let replacements = delta.inserted_handles().iter().enumerate().filter_map(|(insertion,handle)| {
                source_positions.get(handle).map(|&position| (position, insertion))
            }).collect::<Vec<_>>();
            changes_owned.push((relation, positions, delta.delta().inserted.as_slice(), delta.inserted_handles(), replacements));
        }
        let changes = changes_owned.iter().map(|(relation, positions, inserted, inserted_handles, replacements)| kernel_revision::RowlessRelationChange1052 {
            relation: *relation, removed_positions: positions.as_slice(), inserted, inserted_handles,
            replacements: replacements.as_slice(), footprint: kernel_validation::RelationMutationFootprint::full(),
        }).collect::<Vec<_>>();
        let phase1060 = cfmd_allocator::AllocationPhase::start("prepare1060_finite_semantic");
        let mut flat_mixed = false;
        let semantic = if let Some((delta, inverse)) = model_transition {
            let source_nonrelation = self.revision.non_relation_view();
            let mut target_nonrelation = self.revision.clone_non_relation_state();
            if !delta.certifies_canonical_pair1063(inverse, source_nonrelation) {
                return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
            }
            delta.apply_to_nonrelation(target_nonrelation.non_relation_mut());
            if std::env::var_os("CFMD_B1051_AUDIT_VMF").is_some()
                && (DurableModelDelta::between_nonrelation(source_nonrelation, target_nonrelation.view()) != *delta
                    || delta.complement_from_nonrelation(source_nonrelation) != *inverse) {
                return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
            }
            // Exact canonical pairs change every source coordinate once, and the
            // checked complement swaps every membership / restores every preimage.
            // Their composition is the identity, including explicit empty sets.
            if std::env::var_os("CFMD_B1051_AUDIT_VMF").is_some() {
                let _phase = crate::allocation_phase1037::Phase::start("live1057_model_roundtrip");
                let mut scratch = kernel_durability::HistoricalModelRoundtripScratch1056::new_in(cfmd_allocator::MetadataAllocation);
                let accepted = inverse.certifies_reverse_roundtrip1056(delta, source_nonrelation, &mut scratch);
                let mut reversed = target_nonrelation.clone();
                inverse.apply_to_nonrelation(reversed.non_relation_mut());
                if !accepted || !DurableModelDelta::between_nonrelation(reversed.view(), source_nonrelation).is_empty() {
                    return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
                }
            }
            let membership_phase = crate::allocation_phase1037::Phase::start("live1057_flat_membership");
            let derived = self.revision.derive_flat_mixed_successor_from_source1118(
                target, registry, &target_nonrelation, &changes, 
                &PinnedDirectRelationRead::bind(self.physical.as_ref(), self.revision.id())?, &target_reader,
            ).map_err(|_| PhysicalExecutionError::LogicalRevisionMutationMismatch)?;
            drop(membership_phase);
            flat_mixed = derived.is_some();
            let mut semantic = match derived {
                Some(semantic) => semantic,
                None => kernel_revision::RowlessRevisionCandidate::build_checkpoint_from_admitted_source(
                    target, self.revision.semantic_context(), registry, target_nonrelation, &target_reader,
                ).map_err(|_| PhysicalExecutionError::LogicalRevisionMutationMismatch)?,
            };
            semantic.bind_existing_successor_schema_authority(self.revision.schema_binding())
                .map_err(|_| PhysicalExecutionError::RevisionBindingMismatch)?;
            semantic
        } else {
            self.revision.derive_source_issued_relation_successor(
                target, registry, &changes, &PinnedDirectRelationRead::bind(self.physical.as_ref(), self.revision.id())?, &target_reader,
            ).map_err(|_| PhysicalExecutionError::LogicalRevisionMutationMismatch)?
        };
        let admission = issued_admission.bind_semantic_target345(
            semantic.schema_binding(),
        )?;
        admission.admit(candidate.successor(), self.revision.id(),
            target, &self.relation_layouts, semantic.schema_binding())?;
        drop(phase1060);
        let phase1060 = cfmd_allocator::AllocationPhase::start("prepare1060_vmf");
        let measure = self.rowless_successor_measure1051(
            &semantic, &changes, &target_reader, registry, model_transition.is_some(), flat_mixed,
        )?;
        drop(phase1060);
        let violation_state = RuntimeViolationState {
            revision: target,
            semantic_revision: semantic.semantic_context().revision(),
            measure,
            model_rule_witnesses: semantic.model_rule_witnesses().clone(),
        };
        violation_state.require_zero()?;
        let phase1060 = cfmd_allocator::AllocationPhase::start("prepare1060_materialize");
        let (materializations, output_deltas) = self.candidate_materializations_for_revision_transition(
            &resolved, &effect, &semantic, None,
            candidate.successor().relation_roots(), &SourceAdvances1080::empty(), registry,
        )?;
        drop(phase1060);
        let phase1060 = cfmd_allocator::AllocationPhase::start("prepare1060_index_history");
        let mut historical = self.historical.clone();
        Self::index_support_successors(&mut historical, target,
            candidate.successor().relation_roots(),
            resolved.keys().copied());
        historical.index_carrier_effect(effect);
        let next_version = self.root_identity.version.0.checked_add(1)
            .ok_or(PhysicalExecutionError::RuntimeRootVersionExhausted)?;
        let physical = Arc::clone(candidate.successor());
        let candidate = Self {
            gamma_build_policy: self.gamma_build_policy,
            root_identity: RuntimeRootIdentity {
                root_id: self.root_identity.root_id,
                version: RuntimeRootVersion(next_version),
            },
            revision: semantic,
            violation_state,
            source_epoch_token403: SourceEpochRootToken403::issue(&physical),
            physical,
            relation_layouts: self.relation_layouts.clone(),
            historical,
            materialization_specs: self.materialization_specs.clone(),
            materializations,
            materialization_dependencies: self.materialization_dependencies.clone(),
            materializations_by_relation: self.materializations_by_relation.clone(),
        };
        drop(phase1060);
        Ok((candidate, admission, output_deltas))
    }
}

impl RuntimeRevisionCell<kernel_revision::RowlessRevisionCandidate> {
    /// Uses the existing exclusive volatile publication boundary. Durable
    /// callers must instead persist and replay this exact Update effect first.
    pub(crate) fn prepare_source_issued_mixed_volatile653(
        &self,
        births: &CheckpointCarrierOrigins382,
        target: RevisionId,
        edits: &[(SemanticId, crate::direct_relation_root::SourceIssuedRelationEdits647<'_>)],
        registry: &kernel_semantics::SemanticRegistry,
        model_transition: Option<(&DurableModelDelta, &DurableModelDelta)>,
    ) -> Result<PreparedRowlessVolatilePublication369, PhysicalExecutionError> {
        Self::prepare_source_issued_mixed_from_root1101(
            self.snapshot()?.root, births, target, edits, registry, model_transition,
        )
    }

    pub(crate) fn prepare_source_issued_mixed_from_root1101(
        source: Arc<RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>>,
        births: &CheckpointCarrierOrigins382,
        target: RevisionId,
        edits: &[(SemanticId, crate::direct_relation_root::SourceIssuedRelationEdits647<'_>)],
        registry: &kernel_semantics::SemanticRegistry,
        model_transition: Option<(&DurableModelDelta, &DurableModelDelta)>,
    ) -> Result<PreparedRowlessVolatilePublication369, PhysicalExecutionError> {
        let (candidate, admission, output_deltas) = source
            .prepare_source_issued_mixed_volatile653(births, target, edits, registry, model_transition)?;
        let mut prepared = PreparedRowlessVolatilePublication369 {
            source, candidate, admission, output_deltas,
        };
        prepared.certify_previous_births383(births)?;
        let effect = prepared.candidate.historical.carrier_effect_at(target)
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        births.validate_transition1084(&effect).map_err(|_| PhysicalExecutionError::StalePreparedTransition)?;
        Ok(prepared)
    }

    pub(crate) fn prepare_source_issued_update_volatile649(
        &self,
        births: &CheckpointCarrierOrigins382,
        effect: &kernel_semantics::CarrierCommitEffect,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PreparedRowlessVolatilePublication369, PhysicalExecutionError> {
        let source = self.snapshot()?.root;
        let (candidate, admission, output_deltas) = source
            .prepare_source_issued_update_volatile649(births, effect, registry)?;
        Ok(PreparedRowlessVolatilePublication369 {
            source, candidate, admission, output_deltas,
        })
    }
}

impl RuntimeRevisionCell<kernel_revision::RowlessRevisionCandidate> {
    /// Prepare the same production B1/physical/Carrier transition against an
    /// exact pinned Serving root, without reconstructing a full Revision.
    pub fn prepare_relation_volatile369(
        &self,
        mutations: &[RevisionRelationMutation<'_>],
        target_revision: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PreparedRowlessVolatilePublication369, PhysicalExecutionError> {
        self.prepare_combined_volatile387(mutations, target_revision, registry, None, None)
    }

    pub(crate) fn prepare_combined_volatile387(
        &self,
        mutations: &[RevisionRelationMutation<'_>],
        target_revision: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
        model_transition: Option<(&DurableModelDelta, &DurableModelDelta)>,
        schema_receipts: Option<&SourceIssuedSchemaReceipts410>,
    ) -> Result<PreparedRowlessVolatilePublication369, PhysicalExecutionError> {
        let source = self.snapshot()?.root;
        Self::prepare_combined_from_root1108(source, mutations, target_revision, registry, model_transition, schema_receipts)
    }

    fn prepare_combined_from_root1108(
        source: Arc<RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>>,
        mutations: &[RevisionRelationMutation<'_>],
        target_revision: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
        model_transition: Option<(&DurableModelDelta, &DurableModelDelta)>,
        schema_receipts: Option<&SourceIssuedSchemaReceipts410>,
    ) -> Result<PreparedRowlessVolatilePublication369, PhysicalExecutionError> {
        let (candidate, admission, output_deltas) = source
            .prepare_rowless_volatile_publication369(
                mutations, target_revision, registry, model_transition, schema_receipts,
            )?;
        Ok(PreparedRowlessVolatilePublication369 {
            source, candidate, admission, output_deltas,
        })
    }
}

/// Exclusive rowless root capability. Keeping the writer guard across the
/// durable commit barrier prevents a newer source from being overwritten.
struct SealedRowlessPublication370<'a> {
    live: RwLockWriteGuard<'a, RuntimeRevisionCellState<kernel_revision::RowlessRevisionCandidate>>,
    candidate: RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
    output_deltas: MaterializationOutputDeltaMap,
}

impl SealedRowlessPublication370<'_> {
    fn publish(mut self) -> (RuntimeRootVersion, MaterializationOutputDeltaMap) {
        let version = self.candidate.root_identity.version;
        *self.live = RuntimeRevisionCellState::Serving(Arc::new(self.candidate));
        (version, self.output_deltas)
    }

    fn require_recovery(mut self) {
        *self.live = RuntimeRevisionCellState::RecoveryRequired;
    }
}

impl PreparedRowlessVolatilePublication369 {
    fn seal(
        self,
        cell: &RuntimeRevisionCell<kernel_revision::RowlessRevisionCandidate>,
    ) -> Result<SealedRowlessPublication370<'_>, PhysicalExecutionError> {
        let live = cell.root.write()
            .map_err(|_| PhysicalExecutionError::RuntimePublicationPoisoned)?;
        let RuntimeRevisionCellState::Serving(current) = &*live else {
            return Err(PhysicalExecutionError::RuntimeRecoveryRequired);
        };
        if !Arc::ptr_eq(current, &self.source)
            || current.root_identity != self.source.root_identity
            || current.revision.id() != self.source.revision.id()
        {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        self.admission.admit(
            &self.candidate.physical, current.revision.id(),
            self.candidate.revision.id(), &current.relation_layouts,
            self.candidate.revision.schema_binding(),
        )?;
        self.candidate.violation_state.require_zero()?;
        Ok(SealedRowlessPublication370 {
            live,
            candidate: self.candidate,
            output_deltas: self.output_deltas,
        })
    }

    /// Cold replay owns the entire cell. Once the exact P16/source seal has
    /// succeeded, retire the old cell-owned root before building the derived
    /// history index. Pinned external history pages still use ordinary COW.
    /// A failing finalizer drops the unpublished cell and candidate. It has
    /// no mutable access to semantic/physical publication authority.
    fn publish_private_replay1085(
        self,
        cell: RuntimeRevisionCell<kernel_revision::RowlessRevisionCandidate>,
        finalize: impl FnOnce(&mut RuntimeHistoricalDerivedIndex, &kernel_schema::SemanticContext)
            -> Result<(), RuntimeRecoveryError>,
    ) -> Result<RuntimeRevisionCell<kernel_revision::RowlessRevisionCandidate>, RuntimeRecoveryError> {
        {
            let mut sealed = self.seal(&cell)?;
            *sealed.live = RuntimeRevisionCellState::RecoveryRequired;
            finalize(&mut sealed.candidate.historical, sealed.candidate.revision.semantic_context())?;
            let _phase = cfmd_allocator::AllocationPhase::start("replay1060_publish");
            sealed.publish();
        }
        Ok(cell)
    }

    /// Atomic in-process publication only. A durable store MUST NOT call this
    /// before WAL admission and cannot treat this as a durable COMMIT ACK.
    pub fn publish_volatile(
        self,
        cell: &RuntimeRevisionCell<kernel_revision::RowlessRevisionCandidate>,
    ) -> Result<(RuntimeRootVersion, MaterializationOutputDeltaMap), PhysicalExecutionError> {
        Ok(self.seal(cell)?.publish())
    }
}
