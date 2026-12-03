impl PreparedRuntimeRevisionTransition {
    pub(crate) fn durable_physical_transition187(
        &self,
    ) -> Result<kernel_durability::DurablePhysicalTransitionImage, PhysicalExecutionError> {
        let revision = self.candidate.revision();
        let physical = self.candidate.physical_direct_root();
        let incremental = self.source_context.schema.revision
            == revision.semantic_context().schema.revision
            && matches!(
                self.descriptor.change(),
                RevisionCommitChange::RelationData { .. }
                    | RevisionCommitChange::MixedRevision { .. }
            );
        if physical.revision() != revision.id()
            || self.target_revision() != revision.id()
            || self.source_revision() >= self.target_revision()
            || physical.semantic_context() != revision.semantic_context()
            || (!incremental
                && physical.relation_count()
                    != revision.semantic_context().schema.relations().count())
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        if incremental {
            if !self
                .descriptor
                .target()
                .schema_binding()
                .same_authority(revision.schema_binding())
            {
                return Err(PhysicalExecutionError::StalePreparedTransition);
            }
            // The only legal incremental producer is P09. Its weak, source-
            // issued admission binds this immutable physical successor without
            // repeating the all-relations P16 scan from CONT337.
            self.p09_admission338
                .as_ref()
                .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?
                .admit(
                    &self.candidate.physical,
                    self.source_revision(),
                    self.target_revision(),
                    &self.candidate.relation_layouts,
                    revision.schema_binding(),
                )?;
            let mut receipts = Vec::new();
            if matches!(
                self.descriptor.change(),
                RevisionCommitChange::MixedRevision { .. }
            ) {
                for receipt in &self.physical_receipts196 {
                    receipts.push(kernel_durability::DurablePhysicalRelationImage {
                        relation: receipt.relation,
                        next_occurrence_slot: u64::try_from(physical.relation(receipt.relation)
                            .ok_or(PhysicalExecutionError::MissingRuntimeRelationBinding(receipt.relation))?
                            .occurrence().next_occurrence_slot())
                            .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?,
                        bytes: receipt.encode()?.into(),
                    });
                }
                receipts.sort_by_key(|receipt| receipt.relation);
            }
            return Ok(kernel_durability::DurablePhysicalTransitionImage {
                incremental: true,
                source_revision: self.source_revision(),
                target_revision: self.target_revision(),
                target_schema_revision: revision.semantic_context().schema.revision,
                relations: std::sync::Arc::new(receipts),
                transition_receipt438: None,
                row_local_preimages718:Default::default(),
                source_issued_finite656: false,
                source_issued_query722: false,
                original_target_physical_digest819: None,
            });
        }
        // Full/schema-transition images already enumerate all relations.
        // They are not admitted by the sparse P09 proof.
        self.candidate.certify_relation_layout_registry()?;
        for definition in revision.semantic_context().schema.relations() {
            let pinned = physical.pin_relation_epoch307(definition.id)?;
            if self.candidate.relation_layouts.get(&definition.id)
                != Some(&pinned.source().layout())
            {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    definition.id,
                ));
            }
        }
        let relations = physical.durable_physical_images324()?;
        Ok(kernel_durability::DurablePhysicalTransitionImage {
            incremental: false,
            source_revision: self.source_revision(),
            target_revision: self.target_revision(),
            target_schema_revision: revision.semantic_context().schema.revision,
            relations: std::sync::Arc::new(relations),
            transition_receipt438: None,
            row_local_preimages718:Default::default(),
            source_issued_finite656: false,
            source_issued_query722: false,
            original_target_physical_digest819: None,
})
    }

    #[must_use]
    pub fn with_causal_observations(
        mut self,
        observation: Option<&RuntimeGuardObservationFootprint>,
    ) -> Self {
        self.descriptor.causal_observations = observation
            .map(|observation| observation.coordinates().to_vec())
            .unwrap_or_default();
        self.descriptor.causal_observation_values = observation
            .map(|observation| {
                observation
                    .coordinates()
                    .iter()
                    .filter_map(|coordinate| {
                        observation
                            .exact_value(coordinate)
                            .cloned()
                            .map(|value| (coordinate.clone(), value))
                    })
                    .collect()
            })
            .unwrap_or_default();
        self.descriptor.causal_observation_predicates = observation
            .map(|observation| {
                observation
                    .coordinates()
                    .iter()
                    .filter_map(|coordinate| {
                        observation
                            .preservation_rule(coordinate)
                            .cloned()
                            .map(|rule| (coordinate.clone(), rule))
                    })
                    .collect()
            })
            .unwrap_or_default();
        self.descriptor.causal_observation_groups = observation
            .map(|observation| observation.joint_groups().to_vec())
            .unwrap_or_default();
        self
    }

    #[must_use]
    pub fn with_relational_causal_observations(
        mut self,
        observations: impl IntoIterator<Item = RuntimeRelationalCausalObservation>,
    ) -> Self {
        let mut observations = observations.into_iter().collect::<Vec<_>>();
        observations.sort_by_key(|observation| observation.observation_id);
        observations.dedup_by_key(|observation| observation.observation_id);
        self.descriptor.relational_causal_observations = observations;
        self
    }

    /// The only full target is the prepared candidate. The descriptor owns
    /// independent, rowless semantic authority and must agree before encoding.
    pub(crate) fn durable_descriptor_from_candidate362(
        &self,
        transaction_id: kernel_types::ClientTransactionId,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<kernel_durability::DurableRevisionDescriptor, kernel_durability::DurabilityError>
    {
        let history = &self.source_historical;
        if self.descriptor.relational_causal_observations().iter().any(|observation| {
            history.lineage_floor != Some(observation.observed_revision)
                && !history.exact_effects.contains_key(&observation.observed_revision)
        }) {
            return Err(kernel_durability::DurabilityError::Protocol {
                offset: 0,
                reason: "relational observation lacks current source-issued historical lineage",
            });
        }
        self.descriptor
            .durable_descriptor(self.candidate.revision(), transaction_id, registry)
    }

    #[must_use]
    pub const fn descriptor(&self) -> &RevisionCommitDescriptor {
        &self.descriptor
    }

    #[must_use]
    pub const fn source_revision(&self) -> RevisionId {
        self.descriptor.source_revision
    }

    #[must_use]
    pub fn target_revision(&self) -> RevisionId {
        self.descriptor.target_revision()
    }

    /// Sparse maintained-output deltas. Relation-data transitions include only
    /// materializations whose base-relation dependency frontier intersects the
    /// changed relations; unaffected materializations are carried forward by the
    /// runtime bundle without rebinding or re-execution.
    #[must_use]
    pub const fn output_deltas(&self) -> &MaterializationOutputDeltaMap {
        &self.output_deltas
    }

    /// Advances one revision-bound ordered materialization artifact from the exact sparse
    /// maintained-output delta already certified by this prepared runtime transition.
    /// No query execution, full output canonicalization, or full sort occurs here.
    pub fn advance_ordered_view(
        &self,
        snapshot: &OrderedViewSnapshot,
        materialization: kernel_types::MaterializationId,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<OrderedViewSnapshot, OrderedViewError> {
        if snapshot.revision != self.source_revision()
            || snapshot.semantic_context.context() != self.candidate.revision().semantic_context()
        {
            return Err(OrderedViewError::SnapshotBindingMismatch);
        }
        let maintained = self
            .candidate
            .materialization(materialization)
            .ok_or(OrderedViewError::UnknownMaterialization(materialization))?;
        if maintained.query() != &snapshot.logical {
            return Err(OrderedViewError::MaterializationQueryMismatch);
        }
        snapshot.advance_with_publication(
            self.target_revision(),
            &self.output_deltas, materialization,
            registry,
        )
    }

    #[must_use]
    pub const fn rewrite_intents(&self) -> &BTreeMap<SemanticId, RuntimeRewriteIntent> {
        self.descriptor.rewrite_intents()
    }

    /// Binds residual/cube coherence and exact VMF closure to this concrete
    /// single-relation prepared Rewrite candidate.
    pub fn bind_coherent_resolution<I: Clone + PartialEq + Eq>(
        self,
        relation: SemanticId,
        cube: RewriteResidualCubeCertificate<RelationValue, I>,
        _registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PreparedCoherentResolutionTransition<I>, PhysicalExecutionError> {
        let invariant_closure =
            self.require_coherent_resolution_endpoint(relation, cube.common_endpoint())?;
        Ok(PreparedCoherentResolutionTransition {
            prepared: self,
            relation,
            cube,
            invariant_closure,
        })
    }

    fn require_coherent_resolution_endpoint(
        &self,
        relation: SemanticId,
        coherence_endpoint: &RelationValue,
    ) -> Result<RuntimeInvariantClosureCertificate, PhysicalExecutionError> {
        let relation_deltas = self
            .descriptor
            .relation_deltas()
            .ok_or(PhysicalExecutionError::ResolutionRequiresSingleRelationRewrite)?;
        if relation_deltas.len() != 1
            || !relation_deltas.contains_key(&relation)
            || self.descriptor.rewrite_intents().len() != 1
            || !self.descriptor.rewrite_intents().contains_key(&relation)
        {
            return Err(PhysicalExecutionError::ResolutionRequiresSingleRelationRewrite);
        }

        if !relation_value_matches_revision_relation(
            coherence_endpoint,
            &self.candidate.revision,
            relation,
        ) {
            return Err(PhysicalExecutionError::ResolutionCoherenceEndpointMismatch);
        }
        self.candidate.invariant_closure_certificate()
    }

    /// Performs the last fallible freshness check while acquiring the sole
    /// writer-publication guard. After this succeeds the live root cannot
    /// advance until `publish` or guard drop.
    pub fn seal(
        self,
        live: &RuntimeRevisionCell,
    ) -> Result<SealedRuntimeRevisionTransition<'_>, PhysicalExecutionError> {
        self.candidate
            .violation_state
            .require_bound_to(&self.candidate.revision)?;
        self.candidate.violation_state.require_zero()?;
        let guard = live
            .root
            .write()
            .map_err(|_| PhysicalExecutionError::RuntimePublicationPoisoned)?;
        let RuntimeRevisionCellState::Serving(current) = &*guard else {
            return Err(PhysicalExecutionError::RuntimeRecoveryRequired);
        };
        if current.root_identity != self.source_identity
            || current.revision.id() != self.descriptor.source_revision
        {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        Ok(SealedRuntimeRevisionTransition {
            live: guard,
            candidate: *self.candidate,
            descriptor: self.descriptor,
            output_deltas: self.output_deltas,
        })
    }
}

impl<I> PreparedCoherentResolutionTransition<I> {
    #[must_use]
    pub const fn relation(&self) -> SemanticId {
        self.relation
    }

    #[must_use]
    pub const fn cube(&self) -> &RewriteResidualCubeCertificate<RelationValue, I> {
        &self.cube
    }

    #[must_use]
    pub const fn invariant_closure(&self) -> RuntimeInvariantClosureCertificate {
        self.invariant_closure
    }

    #[must_use]
    pub fn target_revision(&self) -> RevisionId {
        self.prepared.target_revision()
    }

    pub fn seal(
        self,
        live: &RuntimeRevisionCell,
    ) -> Result<SealedRuntimeRevisionTransition<'_>, PhysicalExecutionError> {
        self.prepared.seal(live)
    }
}

impl SealedRuntimeRevisionTransition<'_> {
    #[must_use]
    pub const fn descriptor(&self) -> &RevisionCommitDescriptor {
        &self.descriptor
    }

    #[must_use]
    pub const fn source_revision(&self) -> RevisionId {
        self.descriptor.source_revision
    }

    #[must_use]
    pub fn target_revision(&self) -> RevisionId {
        self.descriptor.target_revision()
    }

    #[must_use]
    pub const fn output_deltas(&self) -> &MaterializationOutputDeltaMap {
        &self.output_deltas
    }

    #[must_use]
    pub const fn rewrite_intents(&self) -> &BTreeMap<SemanticId, RuntimeRewriteIntent> {
        self.descriptor.rewrite_intents()
    }

    /// Infallible reader-visible publication. No semantic validation, freshness
    /// check, row lookup or index planning occurs after the seal boundary.
    #[must_use]
    pub fn publish(mut self) -> MaterializationOutputDeltaMap {
        *self.live = RuntimeRevisionCellState::Serving(Arc::new(self.candidate));
        self.output_deltas
    }

    /// Fail-stops the runtime after an uncertain durable COMMIT outcome. The
    /// old root must not continue serving because recovery may discover that
    /// the target revision is already the durable head.
    fn require_recovery(mut self) {
        *self.live = RuntimeRevisionCellState::RecoveryRequired;
    }
}
