use std::time::Instant;

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct ShadowChainTimes {
    admission_ns: u128,
    witness_ns: u128,
    carrier_ns: u128,
    physical_ns: u128,
    observations_ns: u128,
    finalization_ns: u128,
}

impl ShadowChainTimes {
    pub(crate) fn derive_us(self) -> f64 {
        (self.admission_ns + self.witness_ns + self.carrier_ns) as f64 / 1000.0
    }

    pub(crate) fn prepare_us(self) -> f64 {
        (self.physical_ns + self.observations_ns + self.finalization_ns) as f64 / 1000.0
    }

    pub(crate) fn accumulate(&mut self, other: Self) {
        self.admission_ns += other.admission_ns;
        self.witness_ns += other.witness_ns;
        self.carrier_ns += other.carrier_ns;
        self.physical_ns += other.physical_ns;
        self.observations_ns += other.observations_ns;
        self.finalization_ns += other.finalization_ns;
    }

    pub(crate) fn averaged(mut self, count: usize) -> Self {
        let count = count as u128;
        self.admission_ns /= count;
        self.witness_ns /= count;
        self.carrier_ns /= count;
        self.physical_ns /= count;
        self.observations_ns /= count;
        self.finalization_ns /= count;
        self
    }

    pub(crate) fn report(self, family: &str, rows: usize) {
        eprintln!(
            "CONT44_CHAIN|family={family}|rows={rows}|admission_us={:.3}|witness_us={:.3}|carrier_us={:.3}|physical_us={:.3}|observations_us={:.3}|finalization_us={:.3}",
            self.admission_ns as f64 / 1000.0,
            self.witness_ns as f64 / 1000.0,
            self.carrier_ns as f64 / 1000.0,
            self.physical_ns as f64 / 1000.0,
            self.observations_ns as f64 / 1000.0,
            self.finalization_ns as f64 / 1000.0,
        );
    }
}

impl RuntimeRevisionSnapshot {
    fn shadow_chain_derive(
        &self,
        target_revision: RevisionId,
        mutations: &[RevisionRelationMutation<'_>],
        registry: &kernel_semantics::SemanticRegistry,
        times: &mut ShadowChainTimes,
    ) -> Result<DerivedRelationEndpoint, RuntimeRevisionDerivationError> {
        let started = Instant::now();
        let mut seen = BTreeSet::new();
        for mutation in mutations {
            if !seen.insert(mutation.relation) {
                return Err(
                    PhysicalExecutionError::DuplicateRelationMutation(mutation.relation).into(),
                );
            }
            if !self.root.relation_layouts.contains_key(&mutation.relation) {
                return Err(PhysicalExecutionError::MissingRuntimeRelationBinding(
                    mutation.relation,
                )
                .into());
            }
        }
        let rooted_cursor = self.root.admitted_relation_reader409(seen.iter().copied())?;
        let mut logical = self.revision().relation_update_candidate();
        let live = &self.revision().state().lifecycle.entities;
        times.admission_ns = started.elapsed().as_nanos();

        let started = Instant::now();
        let mut transitions = BTreeMap::new();
        for mutation in mutations {
            if mutation.delta.inserted.iter().any(|row| {
                row.iter()
                    .any(|value| value.first_dangling_live_ref(live).is_some())
            }) {
                return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch.into());
            }
            let base = self.relation_base(mutation.relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(mutation.relation),
            )?;
            let advance = logical.patch_relation_delta_from_source(
                mutation.relation,
                target_revision,
                mutation.delta,
                base,
                mutation.validation_footprint(),
                registry,
                &rooted_cursor,
            )?;
            let authority = self
                .root
                .physical
                .relation_roots()
                .get(&mutation.relation)
                .ok_or(PhysicalExecutionError::MissingRuntimeRelationBinding(
                    mutation.relation,
                ))?;
            let removed_physical = advance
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
                    removed_physical,
                },
            );
        }
        times.witness_ns = started.elapsed().as_nanos();

        let started = Instant::now();
        if !mutations.is_empty() {
            logical.certify_pending_rooted_rules_from_source(
                target_revision,
                registry,
                &rooted_cursor,
            )?;
        }
        let (revision, carrier_effect) = logical.build_with_carrier_effect_from_source(
            target_revision,
            registry,
            &rooted_cursor,
        )?;
        times.carrier_ns = started.elapsed().as_nanos();
        Ok(DerivedRelationEndpoint {
            revision,
            evidence: DerivedRelationEvidence::SourceCertified(
                SourceCertifiedRelationTransitionBatch {
                    source_root: self.root.root_identity,
                    transitions,
                    carrier_effect,
                },
            ),
        })
    }

    pub(crate) fn shadow_chain(
        &self,
        target_revision: RevisionId,
        mutations: &[RevisionRelationMutation<'_>],
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(PreparedRuntimeRevisionTransition, ShadowChainTimes), RuntimeRevisionDerivationError>
    {
        let mut times = ShadowChainTimes::default();
        let endpoint =
            self.shadow_chain_derive(target_revision, mutations, registry, &mut times)?;
        let prepared = self
            .root
            .shadow_chain_prepare(&endpoint, mutations, registry, &mut times)?;
        Ok((prepared, times))
    }
}

impl RuntimeRevisionBundle {
    fn shadow_chain_prepare(
        &self,
        endpoint: &DerivedRelationEndpoint,
        mutations: &[RevisionRelationMutation<'_>],
        registry: &kernel_semantics::SemanticRegistry,
        times: &mut ShadowChainTimes,
    ) -> Result<PreparedRuntimeRevisionTransition, PhysicalExecutionError> {
        let started = Instant::now();
        if endpoint.source_root() != Some(self.root_identity)
            || !endpoint.certifies_mutations(mutations)
        {
            return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
        }
        let touched = mutations
            .iter()
            .map(|mutation| mutation.relation)
            .collect::<BTreeSet<_>>();
        if !endpoint
            .revision()
            .certifies_relation_only_from(&self.revision, &touched)
        {
            return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch);
        }
        let source_revision = self.revision.id();
        let target_revision = endpoint.revision().id();
        if target_revision == source_revision {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        if endpoint.revision().semantic_context() != self.revision.semantic_context() {
            return Err(PhysicalExecutionError::SemanticContextTransitionRequiresRebuild);
        }
        let version = self
            .root_identity
            .version
            .0
            .checked_add(1)
            .ok_or(PhysicalExecutionError::RuntimeRootVersionExhausted)?;
        let mut relation_deltas = BTreeMap::new();
        for mutation in mutations {
            if relation_deltas
                .insert(mutation.relation, mutation.delta.clone())
                .is_some()
            {
                return Err(PhysicalExecutionError::DuplicateRelationMutation(
                    mutation.relation,
                ));
            }
            if !self.relation_layouts.contains_key(&mutation.relation) {
                return Err(PhysicalExecutionError::MissingRuntimeRelationBinding(
                    mutation.relation,
                ));
            }
        }
        if self.physical.revision() != source_revision {
            return Err(PhysicalExecutionError::RevisionBindingMismatch);
        }
        times.admission_ns += started.elapsed().as_nanos();

        let started = Instant::now();
        let PreparedRelationTransitionEdge {
            physical_receipts196: _,
            p09_admission338: _,
            physical: candidate_store,
            resolved,
            carrier_effect,
            source_advances405,
            ..
        } = self.prepare_relation_transition_edge(
            mutations,
            target_revision,
            registry,
            endpoint.transitions(),
            endpoint.carrier_effect(),
            false,
            false,
        )?;
        if candidate_store.revision() != target_revision {
            return Err(PhysicalExecutionError::RevisionBindingMismatch);
        }
        times.physical_ns = started.elapsed().as_nanos();

        let started = Instant::now();
        let (materializations, output_deltas) = self
            .candidate_materializations_for_revision_transition(
                &resolved,
                &carrier_effect,
                endpoint.revision(),
                Some(endpoint.revision()),
                candidate_store.relation_roots(),
                &source_advances405,
                registry,
            )?;
        times.observations_ns = started.elapsed().as_nanos();

        let started = Instant::now();
        let request = RevisionTransitionRequest {
            target_revision: endpoint.revision(),
            mutations,
            registry,
        };
        let violation_state =
            self.candidate_violation_state_for_relation_transition(&request, false)?;
        violation_state.require_zero()?;
        let mut historical = self.historical.clone();
        Self::index_support_successors(
            &mut historical,
            target_revision,
            candidate_store.relation_roots(),
            mutations.iter().map(|mutation| mutation.relation),
        );
        let mut revision = endpoint.revision().clone();
        revision.detach_relation_materialized_projections();
        let candidate = RuntimeRevisionBundle {
            gamma_build_policy: self.gamma_build_policy,
            root_identity: RuntimeRootIdentity {
                root_id: self.root_identity.root_id,
                version: RuntimeRootVersion(version),
            },
            revision,
            violation_state,
            source_epoch_token403: SourceEpochRootToken403::issue(&(candidate_store)),
            physical: candidate_store,
            relation_layouts: self.relation_layouts.clone(),
            historical,
            materialization_specs: self.materialization_specs.clone(),
            materializations,
            materialization_dependencies: self.materialization_dependencies.clone(),
            materializations_by_relation: self.materializations_by_relation.clone(),
        };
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
            object_field_writes: mutations
                .iter()
                .filter(|mutation| !mutation.object_field_writes.is_empty())
                .map(|mutation| (mutation.relation, mutation.object_field_writes.to_vec()))
                .collect(),
            relation_authorizations: mutations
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
            p09_admission338: None,
        };
        times.finalization_ns = started.elapsed().as_nanos();
        Ok(prepared)
    }
}

pub(crate) fn assert_shadow_parity(
    production: &PreparedRuntimeRevisionTransition,
    shadow: &PreparedRuntimeRevisionTransition,
) {
    assert_eq!(
        production.descriptor, shadow.descriptor,
        "descriptor parity"
    );
    assert_eq!(
        production.output_deltas, shadow.output_deltas,
        "observable delta parity"
    );
    assert_eq!(
        production.source_identity, shadow.source_identity,
        "source-root parity"
    );
    assert_eq!(
        production.source_context, shadow.source_context,
        "context parity"
    );
    assert_eq!(production.source_nonrelation, shadow.source_nonrelation, "model graph parity");
    assert_eq!(
        production.source_historical, shadow.source_historical,
        "source history parity"
    );
    let a = production.candidate.as_ref();
    let b = shadow.candidate.as_ref();
    assert_eq!(a.root_identity, b.root_identity, "candidate root parity");
    assert_eq!(a.revision, b.revision, "revision parity");
    assert_eq!(a.violation_state, b.violation_state, "invariants parity");
    assert_eq!(a.physical, b.physical, "physical snapshot parity");
    assert_eq!(a.relation_layouts, b.relation_layouts, "layout parity");
    assert_eq!(
        a.physical.relation_roots(),
        b.physical.relation_roots(),
        "occurrence and location parity"
    );
    assert_eq!(a.historical, b.historical, "history successor parity");
    assert_eq!(
        a.materializations, b.materializations,
        "materialization states parity"
    );
    assert_eq!(
        a.materialization_specs, b.materialization_specs,
        "specification parity"
    );
    assert_eq!(
        a.materialization_dependencies, b.materialization_dependencies,
        "dependency parity"
    );
    assert_eq!(
        a.materializations_by_relation, b.materializations_by_relation,
        "frontier parity"
    );
}
