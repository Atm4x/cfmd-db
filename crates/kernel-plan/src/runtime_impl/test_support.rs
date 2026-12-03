// HOSTILE[P173][TEST-ONLY][CLEAN]: root hostile tests use owner actions/probes, never production fields.

impl RuntimeRevisionBundle {
    pub(crate) fn prepare_revision_derived_artifact_for_test(
        &self,
        endpoint: &DerivedRelationEndpoint,
        mutations: &[RevisionRelationMutation<'_>],
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PreparedRuntimeRevisionTransition, PhysicalExecutionError> {
        self.prepare_revision_derived(endpoint, mutations, registry)
    }

    pub(crate) fn cont593_bind_foreign_source_token_for_test(
        &mut self,
        foreign: &Arc<crate::DirectRelationSetRoot>,
    ) {
        self.source_epoch_token403 = SourceEpochRootToken403::issue(foreign);
    }

    pub(crate) fn clone_for_test(&self) -> Self {
        Self {
            root_identity: self.root_identity,
            gamma_build_policy: self.gamma_build_policy,
            revision: self.revision.clone(),
            violation_state: self.violation_state.clone(),
            source_epoch_token403: SourceEpochRootToken403::issue(&(self.physical.clone())),
            physical: self.physical.clone(),
            relation_layouts: self.relation_layouts.clone(),
            historical: self.historical.clone(),
            materialization_specs: self.materialization_specs.clone(),
            materializations: self.materializations.clone(),
            materialization_dependencies: self.materialization_dependencies.clone(),
            materializations_by_relation: self.materializations_by_relation.clone(),
        }
    }

    pub(crate) fn prepare_revision_for_test(
        &self,
        request: &RevisionTransitionRequest<'_>,
    ) -> Result<PreparedRuntimeRevisionTransition, PhysicalExecutionError> {
        self.prepare_revision(request)
    }

    pub(crate) fn prepare_revision_derived_for_test(
        &self,
        revision: kernel_revision::Revision,
        exact_deltas: BTreeMap<SemanticId, RelationDelta>,
        mutations: &[RevisionRelationMutation<'_>],
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PreparedRuntimeRevisionTransition, PhysicalExecutionError> {
        let endpoint = DerivedRelationEndpoint {
            revision,
            evidence: DerivedRelationEvidence::TestClaimedDeltas(exact_deltas),
        };
        self.prepare_revision_derived(&endpoint, mutations, registry)
    }

    pub(crate) fn prepare_rewrites_for_test<I>(
        &self,
        request: &RevisionRewriteTransitionRequest<'_, I>,
    ) -> Result<PreparedRuntimeRevisionTransition, PhysicalExecutionError> {
        self.prepare_rewrites(request)
    }

    pub(crate) fn prepare_rewrites_derived_for_test<I>(
        &self,
        revision: kernel_revision::Revision,
        exact_deltas: BTreeMap<SemanticId, RelationDelta>,
        rewrites: &[RevisionRelationRewrite<'_, I>],
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PreparedRuntimeRevisionTransition, PhysicalExecutionError> {
        let endpoint = DerivedRelationEndpoint {
            revision,
            evidence: DerivedRelationEvidence::TestClaimedDeltas(exact_deltas),
        };
        self.prepare_rewrites_derived(&endpoint, rewrites, registry)
    }
}

// Hostile receipt substitution: only an exact source+delta+target proof can
// cross the derived prepare boundary. This helper cannot exist in production.
impl DerivedRelationEndpoint {
    pub(crate) fn poison_source_root_for_test(&mut self) {
        let DerivedRelationEvidence::SourceCertified(batch) = &mut self.evidence else {
            panic!("source certificate required");
        };
        batch.source_root = RuntimeRootIdentity {
            root_id: u64::MAX,
            version: RuntimeRootVersion(u64::MAX),
        };
    }

    pub(crate) fn switch_removed_physical_for_test(
        &mut self,
        relation: SemanticId,
        substitute: PhysicalRowId,
    ) -> bool {
        let DerivedRelationEvidence::SourceCertified(batch) = &mut self.evidence else {
            panic!("source certificate required");
        };
        let receipt = batch.transitions.get_mut(&relation).expect("relation receipt");
        let slot = receipt.removed_physical.first_mut().expect("physical removal");
        if *slot == substitute {
            return false;
        }
        *slot = substitute;
        true
    }

    pub(crate) fn replace_advance_for_test(
        &mut self,
        relation: SemanticId,
        other: &Self,
    ) {
        let foreign = other.transitions().and_then(|transitions| transitions.get(&relation))
            .expect("foreign advance");
        let DerivedRelationEvidence::SourceCertified(batch) = &mut self.evidence else {
            panic!("source certificate required");
        };
        batch.transitions.insert(relation, SourceBoundOccurrenceIntent {
            advance: foreign.advance.clone(),
            removed_physical: foreign.removed_physical.clone(),
        });
    }
}

impl RuntimeRevisionSnapshot {
    pub(crate) fn derive_relation_transition_artifact_for_test(
        &self,
        target_revision: RevisionId,
        mutations: &[RevisionRelationMutation<'_>],
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<DerivedRelationEndpoint, RuntimeRevisionDerivationError> {
        self.derive_relation_transition_artifact(target_revision, mutations, registry)
    }

    pub(crate) fn historical_exact_effect_count_for_test(&self) -> usize {
        self.root.historical.exact_effects.len()
    }

    pub(crate) fn historical_lineage_floor_for_test(&self) -> Option<RevisionId> {
        self.root.historical.lineage_floor
    }

    pub(crate) fn historical_exact_effect_storage_probe_for_test(
        &self,
    ) -> kernel_persistent::PersistentOrdMapStorageProbe<RevisionId, u128> {
        self.root
            .historical
            .exact_effects
            .unique_storage_probe_against(&PersistentOrdMap::default())
    }

    pub(crate) fn retained_schema_epoch_count_for_test(&self) -> usize {
        self.root.historical.retained_schema_epochs.len()
    }

    /// H1: counts per-relation coordinates, unique pinned causal allocations,
    /// and legacy prepared row-payload coordinates across sealed schema epochs.
    pub(crate) fn retained_causal_payload_census_for_test(&self) -> (usize, usize, usize) {
        let mut pinned_allocations = BTreeSet::<usize>::new();
        let mut coordinates = 0;
        let legacy = 0;
        for (_, epoch) in &self.root.historical.retained_schema_epochs {
            for (_, timeline) in &epoch.index.relation_deltas {
                for (_, transition) in timeline {
                    coordinates += 1;
                    match transition {
                        RuntimeIndexedRelationTransition::Pinned { receipt, .. } => {
                            pinned_allocations.insert(Arc::as_ptr(receipt) as usize);
                        }
                    }
                }
            }
        }
        (coordinates, pinned_allocations.len(), legacy)
    }

    pub(crate) fn retained_relation_delta_count_for_test(&self) -> usize {
        self.root
            .historical
            .retained_schema_epochs
            .iter()
            .map(|(_, epoch)| {
                epoch
                    .index
                    .relation_deltas
                    .iter()
                    .map(|(_, timeline)| timeline.len())
                    .sum::<usize>()
            })
            .sum()
    }

    pub(crate) fn retained_schema_epoch_effect_ids_for_test(&self) -> Vec<u128> {
        self.root
            .historical
            .retained_schema_epochs
            .iter()
            .map(|(_, epoch)| epoch.effect_id)
            .collect()
    }
}
impl RuntimeRevisionBundle {
    pub(crate) fn occurrence_location_for_test(
        &self,
        relation: SemanticId,
        occurrence: kernel_types::StableRowHandle,
    ) -> Option<PhysicalRowId> {
        self.physical.relation_roots().get(&relation)?.physical_id(occurrence)
    }

    pub(crate) fn cont192_install_direct_observable_for_test(
        &mut self,
        binding: crate::SemanticIndexBinding,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        self.physical = self.physical.with_observable170(binding, registry)?;
        self.source_epoch_token403 = SourceEpochRootToken403::issue(&self.physical);
        Ok(())
    }

    pub(crate) fn cont192_install_direct_i64_for_test(
        &mut self,
        binding: crate::I64IndexBinding,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        self.physical = self.physical.with_i64_index(binding, registry)?;
        self.source_epoch_token403 = SourceEpochRootToken403::issue(&self.physical);
        Ok(())
    }

    pub(crate) fn cont192_install_direct_statistics_for_test(
        &mut self,
        binding: crate::SemanticIndexBinding,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        self.physical = self.physical.with_semantic_statistics167(binding, registry)?;
        self.source_epoch_token403 = SourceEpochRootToken403::issue(&self.physical);
        Ok(())
    }

    pub(crate) fn cont192_install_direct_quotient_for_test(
        &mut self,
        binding: crate::SemanticIndexBinding,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        self.physical = self.physical.with_quotient_factor(binding, registry)?;
        self.source_epoch_token403 = SourceEpochRootToken403::issue(&self.physical);
        Ok(())
    }

    pub(crate) fn cont192_mark_direct_advisor_for_test(
        &mut self,
        artifact: crate::UnifiedArtifactId,
    ) -> Result<(), PhysicalExecutionError> {
        let mut managed = self.physical.advisor_provenance168().clone();
        managed.insert(artifact);
        self.physical = self.physical.with_advisor_provenance168(managed)?;
        self.source_epoch_token403 = SourceEpochRootToken403::issue(&self.physical);
        Ok(())
    }

    pub(crate) fn cont159_forge_physical_locator_for_test(&mut self, relation: SemanticId) {
        // With one canonical owner, a hostile test corrupts that owner itself,
        // not an independent semantic mirror (which no longer exists).
        let existing = self.physical.relation(relation).unwrap();
        let handle = existing.occurrence().occurrence_handles_in_logical_order()[0];
        self.physical = self.physical.with_forged_locator_for_test216(
            relation, handle, PhysicalRowId { slot: 123456, generation: 0 },
        );
    }

    pub(crate) fn insert_relation_layout_for_test(
        &mut self,
        relation: SemanticId,
        binding: LayoutBinding,
    ) {
        self.relation_layouts.insert(relation, binding);
    }

    pub(crate) fn relation_layouts_share_root_with_for_test(&self, other: &Self) -> bool {
        self.relation_layouts
            .shares_root_with(&other.relation_layouts)
    }

    pub(crate) fn materialization_specs_share_root_with_for_test(&self, other: &Self) -> bool {
        self.materialization_specs
            .shares_root_with(&other.materialization_specs)
    }

    pub(crate) fn materializations_share_root_with_for_test(&self, other: &Self) -> bool {
        self.materializations
            .shares_root_with(&other.materializations)
    }

    pub(crate) fn materialization_observation_plan_for_test(
        &self,
        id: kernel_types::MaterializationId,
    ) -> Option<&kernel_query::WorkloadSelectedObservationPlan> {
        self.materializations
            .get(&id)
            .and_then(RuntimeMaterializationState::carrier_selected_observation_plan)
    }

    pub(crate) fn materialization_dependency_contains_for_test(
        &self,
        relation: SemanticId,
        id: kernel_types::MaterializationId,
    ) -> bool {
        self.materializations_by_relation
            .get(&relation)
            .is_some_and(|consumers| consumers.contains(&id))
    }
}

impl PreparedRuntimeRevisionTransition {
    pub(crate) fn cont345_replace_candidate_semantic_for_test(
        &mut self,
        revision: kernel_revision::Revision,
    ) {
        self.candidate.revision = revision;
    }

    pub(crate) fn cont345_replace_descriptor_semantic_for_test(
        &mut self,
        revision: kernel_revision::Revision,
    ) {
        self.descriptor.target = revision.semantic_head();
    }

    pub(crate) fn cont340_rebuild_candidate_layout_root_for_test(&mut self) {
        self.candidate.relation_layouts = self
            .candidate
            .relation_layouts
            .iter()
            .map(|(&relation, &layout)| (relation, layout))
            .collect();
    }

    pub(crate) fn cont340_replace_candidate_layout_for_test(
        &mut self,
        relation: SemanticId,
        layout: LayoutBinding,
    ) {
        self.candidate.relation_layouts.insert(relation, layout);
    }

    pub(crate) fn cont337_replace_candidate_physical_for_test(
        &mut self,
        physical: Arc<crate::DirectRelationSetRoot>,
    ) {
        self.candidate.physical = physical;
    }

    pub(crate) fn candidate_materialization_for_test(
        &self,
        id: kernel_types::MaterializationId,
    ) -> Option<&RuntimeMaterializationState> {
        self.candidate.materialization(id)
    }

    pub(crate) fn candidate_materialization_revision_for_test(
        &self,
        id: kernel_types::MaterializationId,
    ) -> Option<RevisionId> {
        self.candidate.materialization_revision(id)
    }

    pub(crate) fn candidate_materialization_observation_plan_for_test(
        &self,
        id: kernel_types::MaterializationId,
    ) -> Option<&kernel_query::WorkloadSelectedObservationPlan> {
        self.candidate.materialization_observation_plan_for_test(id)
    }

    pub(crate) fn candidate_directories_share_with_for_test(
        &self,
        source: &RuntimeRevisionBundle,
    ) -> (bool, bool, bool) {
        (
            source
                .relation_layouts
                .shares_root_with(&self.candidate.relation_layouts),
            source
                .materialization_specs
                .shares_root_with(&self.candidate.materialization_specs),
            source
                .materializations
                .shares_root_with(&self.candidate.materializations),
        )
    }

    pub(crate) fn candidate_invariant_closure_certificate_for_test(
        &self,
    ) -> Result<RuntimeInvariantClosureCertificate, PhysicalExecutionError> {
        self.candidate.invariant_closure_certificate()
    }

    pub(crate) fn inject_candidate_violation_for_test(
        &mut self,
        witness: kernel_validation::DynamicViolationWitness,
        mass: u64,
    ) {
        self.candidate
            .violation_state
            .measure_mut_for_test()
            .add(witness, mass)
            .expect("test violation injection must remain representable");
    }
}

impl RuntimeRevisionCell {
    pub(crate) fn prepare_revision_for_test(
        &self,
        request: &RevisionTransitionRequest<'_>,
    ) -> Result<PreparedRuntimeRevisionTransition, PhysicalExecutionError> {
        self.prepare_revision(request)
    }
}

impl DurableRuntime {
    pub(crate) fn schema_bridge_cache_stats_for_test(&self) -> (usize, usize, u64, u64, u64, u64) {
        let cache = self
            .schema_bridge_cache
            .lock()
            .expect("test schema bridge cache lock must not be poisoned");
        (
            cache.bridges.len(),
            cache.verified_epochs.len(),
            cache.chain_builds,
            cache.chain_cache_hits,
            cache.epoch_verification_builds,
            cache.epoch_cache_hits,
        )
    }

    pub(crate) fn retained_epoch_authority_for_test(&self) -> Arc<()> {
        let snapshot = self
            .snapshot()
            .expect("test runtime snapshot must remain available");
        Arc::clone(&snapshot.root().historical.retained_epoch_authority)
    }

    pub(crate) fn inject_cached_schema_bridge_for_authority_for_test(
        &self,
        source_schema_revision: kernel_types::SchemaRevisionId,
        target_context: &kernel_schema::SemanticContext,
        bridge: CurrentSchemaBridge,
        authority: &Arc<()>,
    ) {
        let mut cache = self
            .schema_bridge_cache
            .lock()
            .expect("test schema bridge cache lock must not be poisoned");
        cache.retarget(target_context);
        cache.bind_bridge_authority(authority);
        cache.bridges.insert(source_schema_revision, bridge);
    }

    pub(crate) fn with_durability_for_test<R>(
        &self,
        inspect: impl FnOnce(&DurableRevisionStore) -> R,
    ) -> R {
        let durability = self
            .durability
            .lock()
            .expect("test durability lock must not be poisoned");
        inspect(&durability)
    }
}

impl DurableRuntimeSupervisor {
    pub(crate) fn force_live_runtime_recovery_required_for_test(&self) {
        let slot = self
            .runtime
            .lock()
            .expect("test supervisor runtime lock must not be poisoned");
        slot.as_ref()
            .expect("test supervisor must own a live runtime")
            .cell
            .force_recovery_required()
            .expect("test recovery-required transition must succeed");
    }

    pub(crate) fn poison_runtime_slot_for_test(supervisor: Arc<Self>) {
        let _ = std::thread::spawn(move || {
            let _guard = supervisor.runtime.lock().expect("test lock starts healthy");
            panic!("intentional reconstructible runtime poison");
        })
        .join();
    }

    pub(crate) fn runtime_slot_is_poisoned_for_test(&self) -> bool {
        self.runtime.is_poisoned()
    }
}

pub(crate) fn benchmark_retained_epoch_first_conflict_for_test(
    depth: u64,
    iterations: u64,
) -> std::time::Duration {
    let coordinate = RuntimeHistoryCoordinate::Field {
        field: SemanticId::new(99_001),
        owner: kernel_types::EntityId::new(99_002),
    };
    let mut index = RuntimeRetainedEpochIndex {
        lineage_floor: Some(RevisionId::new(1)),
        ..RuntimeRetainedEpochIndex::default()
    };
    let mut timeline = RuntimeIndexedHistoryTimeline::default();
    for revision in 2..=depth + 1 {
        let key = RevisionId::new(revision);
        index.exact_effects.insert(key, u128::from(revision));
        timeline.insert(key, RewriteActionLaw::Opaque);
    }
    index.writes.insert(coordinate.clone(), timeline);

    let started = std::time::Instant::now();
    let mut checksum = 0_u128;
    for _ in 0..iterations {
        checksum ^= index
            .first_action_after(RevisionId::new(1), &coordinate)
            .expect("indexed conflict")
            .effect_id;
    }
    std::hint::black_box(checksum);
    started.elapsed()
}

pub(crate) fn benchmark_relational_formation_lineage_for_test(
    history_depth: u64,
    relevant_delta_count: u64,
    iterations: u64,
) -> (std::time::Duration, usize) {
    let relation = SemanticId::new(99_101);
    let equivalence = SemanticId::new(99_102);
    let mut index = RuntimeRetainedEpochIndex {
        lineage_floor: Some(RevisionId::new(1)),
        ..RuntimeRetainedEpochIndex::default()
    };
    let relevant_delta_count = relevant_delta_count.max(1).min(history_depth.max(1));
    let stride = history_depth.max(1).div_ceil(relevant_delta_count);
    let result_type = kernel_query::RelType {
        columns: vec![kernel_schema::TypeExpr::Scalar(
            kernel_schema::ScalarType::I64,
        )],
        semantics: kernel_schema::RelationSemantics::Bag {
            column_equivalences: vec![equivalence],
        },
    };
    for offset in 1..=history_depth {
        let revision = RevisionId::new(offset + 1);
        index.exact_effects.insert(revision, u128::from(offset));
        if offset % stride == 0 {
            // A test-only causal receipt replaces the deleted long-lived
            // Prepared(RelationDelta) owner and preserves the lineage oracle.
            let source = RevisionId::new(offset);
            let semantic_revision = kernel_types::SemanticRevision::new(
                kernel_types::SchemaRevisionId::new(1),
                kernel_types::SemanticEnvId::new(1),
            );
            let mutation = kernel_durability::DurableRelationMutation {
                relation,
                inserted: Vec::new(),
                removed: Vec::new(),
                object_field_writes: Vec::new(),
                authorization: kernel_durability::DurableRelationAuthorization::default(),
            };
            let receipt = Arc::new(kernel_durability::DurableRevisionEffectRecord {
                atomic_group1213: None,
                id: kernel_change::RevisionEffectId(u128::from(offset)),
                prerequisites: BTreeSet::new(),
                transaction_epoch: kernel_durability::IdempotencyEpoch::ZERO,
                transaction_id: kernel_types::ClientTransactionId::new(u128::from(offset)),
                intent: kernel_durability::DurableTransactionIntent::RelationData {
                    source_revision: source,
                    target_revision: revision,
                    semantic_revision,
                    relation_mutations: vec![mutation.clone()].into(),
                    client_guard_digest: None,
                    causal_observations: Vec::new(),
                    causal_observation_groups: Vec::new(),
                    relational_causal_observations: Vec::new(),
                    semantic_modules: Vec::new(),
                    retention805: None,
                },
                change: kernel_durability::DurableRevisionChange::RelationData {
                    semantic_revision,
                    relation_mutations: vec![mutation],
                    carrier_effect: None,
                },
                source_revision: source,
                target_revision: revision,
            });
            index.index_pinned_relation_delta(receipt, relation, result_type.clone())
                .expect("benchmark pinned history is source-bound");
        }
    }
    let sources = BTreeSet::from([relation]);
    let started = std::time::Instant::now();
    let mut checksum = 0usize;
    for _ in 0..iterations {
        checksum ^= index
            .relation_deltas_between(
                RevisionId::new(1),
                RevisionId::new(history_depth + 1),
                &sources,
            )
            .expect("retained lineage must cover the benchmark interval")
            .len();
    }
    std::hint::black_box(checksum);
    let selected = index
        .relation_deltas_between(
            RevisionId::new(1),
            RevisionId::new(history_depth + 1),
            &sources,
        )
        .expect("retained lineage must cover the benchmark interval")
        .len();
    (started.elapsed(), selected)
}

// CONT58 R&D parity hooks: no publication privilege is provided.
impl DerivedRelationEndpoint {
    pub(crate) fn target_revision_for_cont58_test(&self) -> &kernel_revision::Revision {
        self.revision()
    }
}
impl PreparedRuntimeRevisionTransition {
    pub(crate) fn candidate_relation_witness_for_cont83_test(
        &self, relation: SemanticId,
    ) -> Option<RelationBaseWitness> {
        self.candidate.physical.relation_roots().get(&relation).map(|x| x.occurrence().clone())
    }

    pub(crate) fn candidate_relation_locations_for_cont83_test(
        &self, relation: SemanticId,
    ) -> Option<crate::direct_relation_root::NativePhysicalLocations1655> {
        self.candidate.physical.relation_roots().get(&relation).map(|x| x.locations_map().clone())
    }

    pub(crate) fn physical_for_cont58_test(&self) -> &Arc<crate::DirectRelationSetRoot> {
        &self.candidate.physical
    }
}


impl RuntimeRevisionBundle {
    /// Test-only transition admission for the ACTIVE physical reader seams.
    /// No direct root is retained alongside native physical authority.
    pub(crate) fn cont178_certify_active_row_readers_on_direct(
        &self,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        let direct = self.prepare_exclusive_direct_cutover(registry)?;
        // Reconstruction from logical rows resets stable occurrence identity after
        // a published mutation. The retained runtime B1 is authoritative.
        let witnesses = self.relation_bases_snapshot();
        let reconstructed = direct.relation_roots();
        for (&relation, witness) in &witnesses {
            if reconstructed.get(&relation).is_none_or(|root| root.occurrence() != witness) {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(relation));
            }
        }
        if reconstructed != self.physical.relation_roots() {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let specs = self.materialization_specs.iter().map(|(&id, query)| {
            RuntimeMaterializationSpec { id, query: query.clone() }
        }).collect::<Vec<_>>();
        let (native_specs, native_materializations) = Self::compile_registered_materializations(
            &self.revision,
            self.physical.as_ref(),
            &self.physical.relation_roots(),
            &specs,
            registry,
            self.gamma_build_policy,
            |relation| self.relation_layouts.get(&relation).copied(),
        )?;
        let (direct_specs, direct_materializations) = Self::compile_registered_materializations(
            &self.revision,
            direct.as_ref(),
            &reconstructed,
            &specs,
            registry,
            self.gamma_build_policy,
            |relation| self.relation_layouts.get(&relation).copied(),
        )?;
        if native_specs != direct_specs || native_materializations != direct_materializations {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        Ok(())
    }}

// H2: verify referential identity, not just byte equality, with the causal
// ledger. The returned snapshot must continue to pin its own receipt after
// durable pruning releases the live ledger entry.
impl DurableRuntime {
    pub(crate) fn retained_causal_receipts_share_ledger_allocation_for_test(&self) -> bool {
        let Ok(snapshot) = self.snapshot() else { return false; };
        let Ok(durability) = self.durability.lock() else { return false; };
        let mut found = false;
        for (_, epoch) in &snapshot.root.historical.retained_schema_epochs {
            for (_, timeline) in &epoch.index.relation_deltas {
                for (_, entry) in timeline {
                    let RuntimeIndexedRelationTransition::Pinned {receipt, ..} = entry else {
                        return false;
                    };
                    let Some(ledger_receipt) = durability.revision_effect_record(receipt.id) else {
                        return false;
                    };
                    if !std::ptr::eq(Arc::as_ref(receipt), ledger_receipt) {
                        return false;
                    }
                    found = true;
                }
            }
        }
        found
    }
}

impl RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate> {
    pub(crate) fn cont593_clone_with_foreign_source_token_for_test(
        &self,
        foreign: &Arc<crate::DirectRelationSetRoot>,
    ) -> Self {
        Self {
            root_identity: self.root_identity,
            gamma_build_policy: self.gamma_build_policy,
            revision: self.revision.clone(),
            violation_state: self.violation_state.clone(),
            source_epoch_token403: SourceEpochRootToken403::issue(foreign),
            physical: Arc::clone(&self.physical),
            relation_layouts: self.relation_layouts.clone(),
            historical: self.historical.clone(),
            materialization_specs: self.materialization_specs.clone(),
            materializations: self.materializations.clone(),
            materialization_dependencies: self.materialization_dependencies.clone(),
            materializations_by_relation: self.materializations_by_relation.clone(),
        }
    }
}

impl RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate> {
    pub(crate) fn retained_schema_epoch_effect_ids_native_for_test(&self) -> Vec<u128> {
        self.root.historical.retained_schema_epochs.iter()
            .map(|(_, epoch)| epoch.effect_id).collect()
    }
}

impl DurableRuntime<kernel_revision::RowlessRevisionCandidate>{
    pub(crate) fn cont1322_relative_source_pin_for_test(&self)
        ->(kernel_durability::HistoricalEpochMaterial,
            impl FnOnce()->Result<kernel_durability::HistoricalEpochMaterial,DurabilityError>+use<>){
        let mut store=self.durability.lock().expect("test store");
        let anchor=*store.historical_epoch_anchors().values().last().expect("real migration anchor");
        assert!(store.early_source_transcript1034().unwrap().is_some(),"expect original early history frame");
        let expected=store.historical_epoch_material(anchor.effect_id).unwrap().unwrap();
        let pinned=store.pin_historical_epoch_material1280(anchor.effect_id).unwrap().unwrap();
        (expected,pinned)
    }
}
