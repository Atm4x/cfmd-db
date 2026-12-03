// CONT58: R&D-only coherent B1->physical->Gamma pair without target witness.
// This deliberately cannot publish a RuntimeRevisionBundle: retained history,
// arbitrary materializations and durable reopening still require parity gates.
#[derive(Debug)]
pub(crate) struct Cont58DeferredGammaPair {
    pub(crate) edge: Cont55EffectOnlyEdge,
    pub(crate) anti_id: kernel_types::MaterializationId,
    pub(crate) gamma_id: kernel_types::MaterializationId,
    pub(crate) anti_state: RuntimeMaterializationState,
    pub(crate) gamma_state: RuntimeMaterializationState,
    pub(crate) output_deltas: BTreeMap<kernel_types::MaterializationId, RelationDelta>,
}

#[derive(Debug)]
pub(crate) struct Cont63DirectGammaPair {
    pub(crate) physical: Cont62PhysicalEffect,
    pub(crate) anti_id: kernel_types::MaterializationId,
    pub(crate) gamma_id: kernel_types::MaterializationId,
    pub(crate) anti_state: RuntimeMaterializationState,
    pub(crate) gamma_state: RuntimeMaterializationState,
    pub(crate) output_deltas: BTreeMap<kernel_types::MaterializationId, RelationDelta>,
}

#[derive(Debug)]
pub(crate) struct Cont65DirectGammaPair {
    pub(crate) physical: Cont65PhysicalEffect,
    pub(crate) anti_id: kernel_types::MaterializationId,
    pub(crate) gamma_id: kernel_types::MaterializationId,
    pub(crate) anti_state: RuntimeMaterializationState,
    pub(crate) gamma_state: RuntimeMaterializationState,
    pub(crate) output_deltas: BTreeMap<kernel_types::MaterializationId, RelationDelta>,
}

#[derive(Debug)]
pub(crate) struct Cont83DirectPreparedPair {
    pub(crate) physical: crate::rnd_cont62_chunk_authority::ChunkAuthority62,
    pub(crate) physical_delta: crate::physical_delta::PhysicalRelationDelta,
    pub(crate) carrier: kernel_semantics::CarrierCommitEffect,
    pub(crate) successor: RelationBaseWitness,
    pub(crate) locations: crate::direct_relation_root::NativePhysicalLocations1655,
    pub(crate) anti_id: kernel_types::MaterializationId,
    pub(crate) gamma_id: kernel_types::MaterializationId,
    pub(crate) anti_state: RuntimeMaterializationState,
    pub(crate) gamma_state: RuntimeMaterializationState,
    pub(crate) output_deltas: BTreeMap<kernel_types::MaterializationId, RelationDelta>,
}

struct Cont63ComputedGamma {
    anti_id: kernel_types::MaterializationId,
    gamma_id: kernel_types::MaterializationId,
    anti_state: RuntimeMaterializationState,
    gamma_state: RuntimeMaterializationState,
    output_deltas: BTreeMap<kernel_types::MaterializationId, RelationDelta>,
}

impl RuntimeRevisionBundle {
    /// Produces the actual two Γ/AntiJoin candidate materializations from the
    /// exact physical Carrier effect. No `RelationBaseWitness::advance` or
    /// terminal materialization is executed on this candidate path.
    pub(crate) fn cont58_deferred_gamma_pair_for_test(
        &self,
        relation: SemanticId,
        delta: &RelationDelta,
        target_revision: &kernel_revision::Revision,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Cont58DeferredGammaPair, PhysicalExecutionError> {
        self.cont60_deferred_gamma_pair_inner::<false, false>(relation, delta, target_revision, registry)
            .map(|(pair, _)| pair)
    }

    pub(crate) fn cont60_profile_deferred_gamma_pair_for_test(
        &self,
        relation: SemanticId,
        delta: &RelationDelta,
        target_revision: &kernel_revision::Revision,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(Cont58DeferredGammaPair, [u128; 6]), PhysicalExecutionError> {
        self.cont60_deferred_gamma_pair_inner::<true, false>(relation, delta, target_revision, registry)
    }

    pub(crate) fn cont60_sparse_deferred_gamma_pair_for_test(
        &self,
        relation: SemanticId,
        delta: &RelationDelta,
        target_revision: &kernel_revision::Revision,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Cont58DeferredGammaPair, PhysicalExecutionError> {
        self.cont60_deferred_gamma_pair_inner::<false, true>(relation, delta, target_revision, registry)
            .map(|(pair, _)| pair)
    }

    pub(crate) fn cont60_profile_sparse_deferred_gamma_pair_for_test(
        &self,
        relation: SemanticId,
        delta: &RelationDelta,
        target_revision: &kernel_revision::Revision,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(Cont58DeferredGammaPair, [u128; 6]), PhysicalExecutionError> {
        self.cont60_deferred_gamma_pair_inner::<true, true>(relation, delta, target_revision, registry)
    }

    fn cont60_deferred_gamma_pair_inner<const PROFILE: bool, const SPARSE: bool>(
        &self,
        relation: SemanticId,
        delta: &RelationDelta,
        target_revision: &kernel_revision::Revision,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(Cont58DeferredGammaPair, [u128; 6]), PhysicalExecutionError> {
        let mut marker = if PROFILE { Some(std::time::Instant::now()) } else { None };
        let mut stages = [0u128; 6];
        macro_rules! stage {
            ($i:expr) => {
                if let Some(tick) = marker.as_mut() {
                    let now = std::time::Instant::now();
                    stages[$i] = now.duration_since(*tick).as_nanos();
                    *tick = now;
                }
            };
        }
        if target_revision.semantic_context() != self.revision.semantic_context()
            || target_revision.id() == self.revision.id()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let edge = self.cont55_prepare_effect_only_for_test(
            relation, delta, target_revision.id(), registry,
        )?;
        stage!(0);
        let (computed, gamma_stages) = self.cont63_compute_gamma_from_receipt::<SPARSE, PROFILE>(
            relation, target_revision, registry, &edge.carrier, Some(&edge.deferred), None,
        )?;
        stages[1..].copy_from_slice(&gamma_stages);
        let pair = Cont58DeferredGammaPair {
            edge,
            anti_id: computed.anti_id,
            gamma_id: computed.gamma_id,
            anti_state: computed.anti_state,
            gamma_state: computed.gamma_state,
            output_deltas: computed.output_deltas,
        };
        Ok((pair, stages))
    }

    // Test-only direct-physical execution. The chunk root is the sole physical
    // successor for this route; old PhysicalStore is not mutated in the timer.
    pub(crate) fn cont63_direct_gamma_pair_for_test(
        &self,
        source: &Cont62BoundPhysicalSource,
        relation: SemanticId,
        delta: &RelationDelta,
        target_revision: &kernel_revision::Revision,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Cont63DirectGammaPair, PhysicalExecutionError> {
        if target_revision.semantic_context() != self.revision.semantic_context()
            || target_revision.id() == self.revision.id()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let physical = self.cont62_prepare_physical_for_test(
            source, relation, delta, target_revision.id(),
        )?;
        let (computed, _) = self.cont63_compute_gamma_from_receipt::<true, false>(
            relation, target_revision, registry, &physical.carrier, Some(&physical.deferred), None,
        )?;
        Ok(Cont63DirectGammaPair {
            physical,
            anti_id: computed.anti_id,
            gamma_id: computed.gamma_id,
            anti_state: computed.anti_state,
            gamma_state: computed.gamma_state,
            output_deltas: computed.output_deltas,
        })
    }

    pub(crate) fn cont65_linkfree_gamma_pair_for_test(
        &self,
        source: &Cont65BoundPhysicalSource,
        relation: SemanticId,
        delta: &RelationDelta,
        target_revision: &kernel_revision::Revision,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Cont65DirectGammaPair, PhysicalExecutionError> {
        if target_revision.semantic_context() != self.revision.semantic_context()
            || target_revision.id() == self.revision.id()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let physical = self.cont65_prepare_physical_for_test(
            source, relation, delta, target_revision.id(),
        )?;
        let (computed, _) = self.cont63_compute_gamma_from_receipt::<true, false>(
            relation, target_revision, registry, &physical.carrier, Some(&physical.deferred), None,
        )?;
        Ok(Cont65DirectGammaPair {
            physical,
            anti_id: computed.anti_id,
            gamma_id: computed.gamma_id,
            anti_state: computed.anti_state,
            gamma_state: computed.gamma_state,
            output_deltas: computed.output_deltas,
        })
    }

    // B1 receipt -> sole Direct-ID physical candidate -> Carrier -> Gamma ->
    // already-certified B2 successor.  No second B1, no old PhysicalStore
    // mutation, and no reconstructed witness on this capability-specific path.
    pub(crate) fn cont83_direct_prepared_pair_for_test(
        &self,
        source: &Cont62BoundPhysicalSource,
        endpoint: &DerivedRelationEndpoint,
        relation: SemanticId,
        delta: &RelationDelta,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Cont83DirectPreparedPair, PhysicalExecutionError> {
        let target = endpoint.revision();
        if endpoint.source_root() != Some(self.root_identity)
            || target.id() == self.revision.id()
            || target.semantic_context() != self.revision.semantic_context()
            || !target.certifies_relation_only_from(&self.revision, &BTreeSet::from([relation]))
            || source.relation != relation
            || source.source_revision != self.revision.id()
            || self.relation_layouts.get(&relation) != Some(&source.layout)
            || !Arc::ptr_eq(
                &source.physical_identity,
                &self.physical,
            )
        {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        let transitions = endpoint.transitions().ok_or(
            PhysicalExecutionError::LogicalRevisionMutationMismatch,
        )?;
        if transitions.len() != 1 {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        }
        let advance = &transitions.get(&relation).ok_or(
            PhysicalExecutionError::LogicalRevisionMutationMismatch,
        )?.advance;
        let authority = self.physical.relation_roots().get(&relation).ok_or(
            PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
        )?;
        if !advance.certifies_transition(&authority.occurrence(), target.id(), delta) {
            return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
        }
        let removed_physical = advance.removed_handles().iter().map(|handle| {
            authority.locations_map().get(handle).copied().ok_or(
                PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
            )
        }).collect::<Result<Vec<_>, _>>()?;
        if removed_physical != transitions[&relation].removed_physical {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(relation));
        }
        let (physical, physical_delta) = self.cont83_apply_direct_physical(
            source, &removed_physical, delta,
        )?;
        if advance.inserted_handles().len() != physical_delta.inserted.len() {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(relation));
        }
        let mut locations = authority.locations_map().clone();
        for handle in advance.removed_handles() { locations.remove(handle); }
        for (&handle, (id, _)) in advance.inserted_handles().iter().zip(&physical_delta.inserted) {
            locations.insert(handle, *id);
        }
        let mut mutations = Vec::new();
        Self::append_relation_carrier_mutations(
            self.revision.id(), target.id(), relation, &physical_delta,
            advance.removed_handles(), advance.inserted_handles(), &mut mutations,
        );
        let carrier = kernel_semantics::CarrierCommitEffect::new(
            self.revision.id(), target.id(), mutations,
        );
        if endpoint.carrier_effect().is_some_and(|expected| expected != &carrier) {
            return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
        }
        let (computed, _) = self.cont63_compute_gamma_from_receipt::<true, false>(
            relation, target, registry, &carrier, None, Some(advance.successor()),
        )?;
        Ok(Cont83DirectPreparedPair {
            physical, physical_delta, carrier,
            successor: advance.successor().clone(), locations,
            anti_id: computed.anti_id, gamma_id: computed.gamma_id,
            anti_state: computed.anti_state, gamma_state: computed.gamma_state,
            output_deltas: computed.output_deltas,
        })
    }

    // One Gamma/AntiJoin consumer for both physical owners: it receives only
    // the certified semantic occurrence view and physical Carrier effect.
    fn cont63_compute_gamma_from_receipt<const SPARSE: bool, const PROFILE: bool>(
        &self,
        relation: SemanticId,
        target_revision: &kernel_revision::Revision,
        registry: &kernel_semantics::SemanticRegistry,
        carrier: &kernel_semantics::CarrierCommitEffect,
        deferred: Option<&kernel_query::DeferredOccurrenceAuthority>,
        successor: Option<&RelationBaseWitness>,
    ) -> Result<(Cont63ComputedGamma, [u128; 5]), PhysicalExecutionError> {
        let mut marker = if PROFILE { Some(std::time::Instant::now()) } else { None };
        let mut stages = [0u128; 5];
        macro_rules! stage {
            ($i:expr) => {
                if let Some(tick) = marker.as_mut() {
                    let now = std::time::Instant::now();
                    stages[$i] = now.duration_since(*tick).as_nanos();
                    *tick = now;
                }
            };
        }
        let mut matched = None;
        for (id, state) in &self.materializations {
            let RuntimeMaterializationState::GammaPrimary(view) = state else {
                continue;
            };
            if view.kind != GammaPrimaryViewKind::AntiJoin {
                continue;
            }
            let Some(RuntimeMaterializationState::GammaPrimary(gamma)) =
                self.materializations.get(&view.peer) else {
                return Err(PhysicalExecutionError::MaterializationDependencyIndexMismatch);
            };
            if !Arc::ptr_eq(&view.frame, &gamma.frame) {
                return Err(PhysicalExecutionError::MaterializationDependencyIndexMismatch);
            }
            let RelExpr::AntiJoin { left, right, .. } = &view.static_owner.query else {
                return Err(PhysicalExecutionError::MaterializationDependencyIndexMismatch);
            };
            let (RelExpr::Scan(left_id), RelExpr::Scan(right_id)) =
                (left.as_ref(), right.as_ref()) else {
                return Err(PhysicalExecutionError::MaterializationDependencyIndexMismatch);
            };
            if ![*left_id, *right_id].contains(&relation) {
                continue;
            }
            if matched.is_some() { // not a complete generic multiple-pair cut
                return Err(PhysicalExecutionError::MaterializationDependencyIndexMismatch);
            }
            matched = Some((*id, view, gamma, [*left_id, *right_id]));
        }
        let (anti_id, anti, gamma, relations) = matched.ok_or(
            PhysicalExecutionError::MaterializationDependencyIndexMismatch,
        )?;
        let frame = if anti.frame.revision() == self.revision.id() {
            Arc::clone(&anti.frame)
        } else {
            anti.frame.rebind_revision(self.revision.id())
        };
        let source_views = frame.authoritative_views().ok_or(
            PhysicalExecutionError::MaterializationDependencyIndexMismatch,
        )?;
        stage!(0);
        let mut next_views = Vec::with_capacity(2);
        for (side, relation_id) in relations.into_iter().enumerate() {
            let authority = self.physical.relation_roots().get(&relation_id).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(relation_id),
            )?;
            let rows = target_revision.state().model.relations.get_shared(&relation_id).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(relation_id),
            )?;
            if !rows.is_carrier_owned() {
                return Err(PhysicalExecutionError::MaterializationDependencyIndexMismatch);
            }
            let view = if relation_id == relation {
                if let Some(successor) = successor {
                    source_views[side].successor_from_revision_rows(
                        relation_id, &authority.occurrence(), successor, rows, carrier,
                    )?
                } else {
                    source_views[side].successor_from_deferred_revision_rows(
                        relation_id, &authority.occurrence(),
                        deferred.ok_or(PhysicalExecutionError::InvalidRevisionTransition)?,
                        rows, carrier,
                    )?
                }
            } else {
                // No semantic update: immutable shared source rows must be
                // retained, not independently reconstructed.
                source_views[side].successor_from_revision_rows(
                    relation_id, &authority.occurrence(), &authority.occurrence(), rows, carrier,
                )?
            };
            next_views.push(view);
        }
        let [left_view, right_view] = <[_; 2]>::try_from(next_views).map_err(|_| {
            PhysicalExecutionError::MaterializationDependencyIndexMismatch
        })?;
        stage!(1);
        let (next_frame, effect) = if SPARSE {
            frame.advance_on_authoritative_rows_sparse(
                carrier, [left_view, right_view],
                self.revision.semantic_context(), registry,
            )?
        } else {
            frame.advance_on_authoritative_rows(
                carrier, [left_view, right_view],
                self.revision.semantic_context(), registry,
            )?
        };
        stage!(2);
        let (anti_delta, gamma_delta) = effect.project_relation_deltas(
            anti.static_owner.result_type.clone(),
            gamma.static_owner.result_type.clone(),
        )?;
        stage!(3);
        let make_state = |view: &GammaPrimaryMaterializationView| {
            RuntimeMaterializationState::GammaPrimary(Arc::new(GammaPrimaryMaterializationView {
                static_owner: Arc::clone(&view.static_owner),
                frame: Arc::clone(&next_frame), peer: view.peer, kind: view.kind,
                transition_epoch: view.transition_epoch + 1,
            }))
        };
        let mut output_deltas = BTreeMap::new();
        output_deltas.insert(anti_id, anti_delta);
        output_deltas.insert(anti.peer, gamma_delta);
        let computed = Cont63ComputedGamma {
            anti_id, gamma_id: anti.peer,
            anti_state: make_state(anti), gamma_state: make_state(gamma),
            output_deltas,
        };
        stage!(4);
        Ok((computed, stages))
    }
}
