struct PreparedNativeDurablePublication1102 {
    prepared: PreparedRowlessVolatilePublication369,
    descriptor: DurableRevisionDescriptor,
    expected_intent: DurableTransactionIntent,
    expected_change: kernel_durability::DurableRevisionChange,
    source_births: Option<CheckpointCarrierOrigins382>,
    next_births: Option<CheckpointCarrierOrigins382>,
    relational_capsules: Vec<(u32, RelCausalCapsule)>,
    native_cohort_history_charge1162: AdmissionCost1098,
}

/// The durable certificate is issued by the same immutable source B1 as
/// the actual edit. No rank or order information comes from a client.
fn source_delete_order1110(
    physical: &crate::DirectRelationSetRoot,
    source: kernel_semantics::SourceOccurrenceHandle,
) -> Result<kernel_semantics::CarrierDeleteOrder1110, PhysicalExecutionError> {
    let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
    let kernel_model::CarrierOwner::Relation(relation) = source.owner else { return Err(invalid()); };
    if physical.revision() != source.revision { return Err(invalid()); }
    let leaf = physical.relation(relation).ok_or_else(invalid)?;
    let witness = leaf.occurrence();
    let rank = witness.logical_position_of_handle(source.occurrence).ok_or_else(invalid)?;
    let predecessor = match rank.checked_sub(1) {
        Some(rank) => Some(witness.occurrence_handle_at_position(rank).ok_or_else(invalid)?),
        None => None,
    };
    Ok(kernel_semantics::CarrierDeleteOrder1110 { source, predecessor, explicit: witness.has_explicit_occurrence_order1106() })
}

fn issue_delete_order1110(
    physical: &crate::DirectRelationSetRoot,
    effect: &kernel_semantics::CarrierCommitEffect,
) -> Result<kernel_semantics::CarrierCommitEffect, PhysicalExecutionError> {
    let _phase = cfmd_allocator::AllocationPhase::start("cont1110_issue_delete_order");
    let mut order = Vec::new_in(cfmd_allocator::MetadataAllocation);
    for mutation in effect.mutations() {
        if let kernel_semantics::CarrierMutation::Delete { source, .. } = mutation {
            order.push(source_delete_order1110(physical, *source)?);
        }
    }
    effect.clone().with_delete_order1110(order).ok_or(PhysicalExecutionError::InvalidRevisionTransition)
}

pub(crate) fn certify_delete_order1110(
    physical: &crate::DirectRelationSetRoot,
    effect: &kernel_semantics::CarrierCommitEffect,
) -> Result<(), PhysicalExecutionError> {
    for mutation in effect.mutations() {
        let kernel_semantics::CarrierMutation::Delete { source, .. } = mutation else { continue; };
        if !matches!(source.owner, kernel_model::CarrierOwner::Relation(_)) { continue; }
        let actual = source_delete_order1110(physical, *source)?;
        match effect.delete_order_for1110(*source) {
            Some(proof) if proof.predecessor == actual.predecessor && (proof.explicit || !actual.explicit) => {},
            // Older monotone-only records need no order witness. They cannot
            // authorize a deletion from a nonmonotone source.
            None if !actual.explicit => {},
            _ => return Err(PhysicalExecutionError::InvalidRevisionTransition),
        }
    }
    Ok(())
}

struct PreparedFiniteCommit1102 {
    publication: PreparedNativeDurablePublication1102,
    deltas: Vec<(SemanticId, RelationDelta)>,
}


#[derive(Default)]
struct SourceIssuedFiniteRows655 {
    removed: Vec<(kernel_types::StableRowHandle, Vec<Value>)>,
    updated: Vec<(kernel_types::StableRowHandle, Vec<Value>, Vec<Value>)>,
    created: Vec<Vec<Value>>,
}

/// Decode only touched Carrier payloads. This is not a row-level issuer:
/// exact B1 identities are certified against the pinned source and compared
/// again against the authored Carrier effect before publication or replay.
fn source_issued_finite_rows655(
    effect: &kernel_semantics::CarrierCommitEffect,
) -> Result<BTreeMap<SemanticId, SourceIssuedFiniteRows655>, PhysicalExecutionError> {
    use kernel_semantics::CarrierMutation;
    if effect.is_empty() || effect.target_revision() <= effect.source_revision()
    {
        return Err(PhysicalExecutionError::InvalidRevisionTransition);
    }
    let mut groups = BTreeMap::<SemanticId, SourceIssuedFiniteRows655>::new();
    let mut touched = BTreeSet::new();
    let mut births = BTreeSet::new();
    for mutation in effect.mutations() {
        let kernel_model::CarrierOwner::Relation(relation) = mutation.owner() else {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        };
        let group = groups.entry(relation).or_default();
        match mutation {
            CarrierMutation::Delete { source, old } => {
                if source.revision != effect.source_revision()
                    || old.owner() != source.owner || old.occurrence() != source.occurrence
                    || !touched.insert((relation, source.occurrence))
                { return Err(PhysicalExecutionError::InvalidRevisionTransition); }
                group.removed.push((source.occurrence, old.relation_row()
                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?.clone()));
            }
            CarrierMutation::Update { source, old, new } => {
                if source.revision != effect.source_revision()
                    || old.owner() != source.owner || new.owner() != source.owner
                    || old.occurrence() != source.occurrence
                    || new.occurrence() != source.occurrence
                    || new.source_revision() != effect.target_revision()
                    || !touched.insert((relation, source.occurrence))
                { return Err(PhysicalExecutionError::InvalidRevisionTransition); }
                group.updated.push((source.occurrence,
                    old.relation_row().ok_or(PhysicalExecutionError::InvalidRevisionTransition)?.clone(),
                    new.relation_row().ok_or(PhysicalExecutionError::InvalidRevisionTransition)?.clone()));
            }
            CarrierMutation::Create { new } => {
                if new.source_revision() != effect.target_revision()
                    || !births.insert((relation, new.occurrence()))
                { return Err(PhysicalExecutionError::InvalidRevisionTransition); }
                group.created.push(new.relation_row()
                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?.clone());
            }
        }
    }
    if births.iter().any(|handle| touched.contains(handle)) {
        return Err(PhysicalExecutionError::InvalidRevisionTransition);
    }
    Ok(groups)
}

fn source_finite_views655(
    groups: &BTreeMap<SemanticId, SourceIssuedFiniteRows655>,
) -> Vec<(SemanticId, crate::direct_relation_root::SourceIssuedRelationEdits647<'_>)> {
    groups.iter().map(|(&relation, group)| (relation,
        crate::direct_relation_root::SourceIssuedRelationEdits647::MixedExact {
            removed: &group.removed, updated: &group.updated, created: &group.created,
        }
    )).collect()
}

fn source_finite_deltas655(
    groups: &BTreeMap<SemanticId, SourceIssuedFiniteRows655>,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<Vec<(SemanticId, RelationDelta)>, PhysicalExecutionError> {
    groups.iter().map(|(&relation, group)| {
        let result_type = RelExpr::Scan(relation).typecheck(context, registry)
            .map_err(PhysicalExecutionError::from)?;
        Ok((relation, RelationDelta {
            removed: group.removed.iter().map(|(_, row)| row.clone())
                .chain(group.updated.iter().map(|(_, old, _)| old.clone())).collect(),
            inserted: group.created.iter().cloned()
                .chain(group.updated.iter().map(|(_, _, new)| new.clone())).collect(),
            result_type,
        }))
    }).collect()
}

impl PreparedRowlessVolatilePublication369 {
    /// A Carrier's immutable birth epoch is source-issued provenance, not the
    /// current revision of its retained occurrence.  The generic physical
    /// producer reissues the latter; repair only the metadata envelope using
    /// the checkpoint/B1 plus sparse WAL-tail certificate, never row values.
    pub(crate) fn certify_previous_births383(
        &mut self,
        births: &CheckpointCarrierOrigins382,
    ) -> Result<(), PhysicalExecutionError> {
        use kernel_semantics::CarrierMutation;
        let target = self.candidate.revision.id();
        let effect = self
            .candidate
            .historical
            .carrier_effect_at(target)
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        let mut certified = Vec::with_capacity(effect.mutations().len());
        for mutation in effect.mutations() {
            let rewritten = match mutation {
                CarrierMutation::Create { new } => {
                    if let kernel_model::CarrierOwner::Relation(relation) = new.owner() {
                        if births.origin(relation, new.occurrence()).is_some() {
                            return Err(PhysicalExecutionError::InvalidRevisionTransition);
                        }
                    }
                    mutation.clone()
                }
                CarrierMutation::Delete { source, old } => {
                    let kernel_model::CarrierOwner::Relation(relation) = source.owner else {
                        return Err(PhysicalExecutionError::InvalidRevisionTransition);
                    };
                    let birth = births
                        .origin(relation, source.occurrence)
                        .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                    let coordinates = births.coordinates458(relation, source.occurrence)
                        .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                    CarrierMutation::Delete {
                        source: *source,
                        old: Arc::new(old.with_certified_origin658(birth, Arc::from(coordinates))),
                    }
                }
                CarrierMutation::Update { source, old, new } => {
                    let kernel_model::CarrierOwner::Relation(relation) = source.owner else {
                        return Err(PhysicalExecutionError::InvalidRevisionTransition);
                    };
                    let birth = births
                        .origin(relation, source.occurrence)
                        .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                    let coordinates = births.coordinates458(relation, source.occurrence)
                        .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                    if !coordinates.is_empty() {
                        return Err(PhysicalExecutionError::InvalidRevisionTransition);
                    }
                    CarrierMutation::Update {
                        source: *source,
                        old: Arc::new(old.with_certified_origin658(birth, Arc::from(coordinates))),
                        new: Arc::clone(new),
                    }
                }
            };
            certified.push(rewritten);
        }
        self.candidate
            .historical
            .index_carrier_effect(kernel_semantics::CarrierCommitEffect::new(
                effect.source_revision(),
                effect.target_revision(),
                certified,
            ));
        Ok(())
    }
    pub(crate) fn durable_descriptor370(
        &self,
        transaction_id: ClientTransactionId,
        mutations: &[RevisionRelationMutation<'_>],
        registry: &kernel_semantics::SemanticRegistry,
        model_transition: Option<(&DurableModelDelta, &DurableModelDelta)>,
    ) -> Result<DurableRevisionDescriptor, DurableRuntimeCommitError> {
        if self.source.revision.id() >= self.candidate.revision.id()
            || self.candidate.physical.revision() != self.candidate.revision.id()
            || self.source.revision.semantic_context() != self.candidate.revision.semantic_context()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        self.admission.admit(
            &self.candidate.physical,
            self.source.revision.id(),
            self.candidate.revision.id(),
            &self.source.relation_layouts,
            self.candidate.revision.schema_binding(),
        )?;
        let mut durable_mutations = Vec::with_capacity(mutations.len());
        for mutation in mutations {
            durable_mutations.push(DurableRelationMutation {
                relation: mutation.relation,
                inserted: mutation.delta.inserted.clone(),
                removed: mutation.delta.removed.clone(),
                object_field_writes: mutation.object_field_writes.to_vec(),
                authorization: mutation.authorization,
            });
        }
        durable_mutations.sort_by_key(|mutation| mutation.relation);
        if let Some(pair) = durable_mutations
            .windows(2)
            .find(|pair| pair[0].relation == pair[1].relation)
        {
            return Err(PhysicalExecutionError::DuplicateRelationMutation(pair[0].relation).into());
        }
        let effect = self
            .candidate
            .historical
            .carrier_effect_at(self.candidate.revision.id())
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        if effect.source_revision() != self.source.revision.id()
            || effect.target_revision() != self.candidate.revision.id()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        let effect = issue_delete_order1110(&self.source.physical, effect)?;
        let mut descriptor = if let Some((model_delta, inverse)) = model_transition {
            DurableRevisionDescriptor::mixed_revision_with_carrier_authority(
                transaction_id,
                self.source.revision.id(),
                &self.candidate.revision,
                self.candidate.revision.semantic_context().revision(),
                durable_mutations,
                model_delta.clone(),
                inverse.clone(),
                Some(effect.clone()),
                registry,
            )
        } else {
            DurableRevisionDescriptor::relation_data_with_carrier_authority(
                transaction_id,
                self.source.revision.id(),
                &self.candidate.revision,
                self.candidate.revision.semantic_context().revision(),
                durable_mutations,
                Some(effect.clone()),
                registry,
            )
        }
        .map_err(DurabilityError::Encode)
        .map_err(DurableRuntimeCommitError::PrepareDurability)?;
        descriptor.physical_transition = Some(kernel_durability::DurablePhysicalTransitionImage {
            incremental: true,
            source_revision: self.source.revision.id(),
            target_revision: self.candidate.revision.id(),
            target_schema_revision: self.candidate.revision.semantic_context().schema.revision,
            relations: std::sync::Arc::new(Vec::new()),
            transition_receipt438: None,
            row_local_preimages718:Default::default(),
            source_issued_finite656: false,
            source_issued_query722: false,
            original_target_physical_digest819: None,
        });
        Ok(descriptor)
    }

    pub(crate) fn bind_durable_relation_history370(
        &mut self,
        receipt: Arc<DurableRevisionEffectRecord>,
        mutations: &[RevisionRelationMutation<'_>],
        registry: &kernel_semantics::SemanticRegistry,
        model_transition: Option<(&DurableModelDelta, &DurableModelDelta)>,
    ) -> Result<(), PhysicalExecutionError> {
        bind_durable_relation_history1085(
            &mut self.candidate.historical, self.source.revision.id(), self.candidate.revision.id(),
            self.candidate.revision.semantic_context(), receipt, mutations, registry, model_transition,
        )
    }
}

fn bind_durable_relation_history1085(
    historical: &mut RuntimeHistoricalDerivedIndex,
    source_revision: RevisionId,
    target_revision: RevisionId,
    context: &kernel_schema::SemanticContext,
    receipt: Arc<DurableRevisionEffectRecord>,
    mutations: &[RevisionRelationMutation<'_>],
    registry: &kernel_semantics::SemanticRegistry,
    model_transition: Option<(&DurableModelDelta, &DurableModelDelta)>,
) -> Result<(), PhysicalExecutionError> {
    receipt
        .validate_identity()
        .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
    if receipt.source_revision != source_revision
        || receipt.target_revision != target_revision
    {
        return Err(PhysicalExecutionError::InvalidRevisionTransition);
    }
    let phase1060 = cfmd_allocator::AllocationPhase::start("history1060_footprint");
    let capacity = mutations.iter().map(|mutation| relation_history_action_count1067(
        mutation.delta, mutation.object_field_writes.len(), mutation.authorization,
    )).sum::<usize>() + model_transition.map_or(0, |(delta, _)| model_history_action_count1067(delta));
    let mut footprint = RuntimeHistoryActionBatch1060::with_capacity(capacity);
    for mutation in mutations {
        historical.index_pinned_relation_delta(
            Arc::clone(&receipt),
            mutation.relation,
            mutation.delta.result_type.clone(),
        )?;
        append_relation_action_footprint370(
            &mut footprint,
            mutation.relation,
            mutation.delta,
            mutation.object_field_writes,
            mutation.authorization,
            context,
            registry,
        )?;
    }
    if let Some((delta, inverse)) = model_transition {
        add_model_delta_footprint(&mut footprint, delta, Some(inverse));
    }
    debug_assert_eq!(footprint.0.len(), capacity);
    let actions = footprint.finish();
    drop(phase1060);
    historical.index_exact_actions1060(
        target_revision,
        receipt.id.0,
        actions,
    )?;
    let target = receipt.target_revision;
    let effect_id = receipt.id.0;
    historical.index_causal_observations(
        target,
        effect_id,
        receipt
            .intent
            .causal_observations()
            .iter()
            .map(|observation| {
                (
                    runtime_causal_observation_coordinate(observation),
                    runtime_causal_observation_exact_value(observation),
                    runtime_causal_observation_predicate(observation),
                )
            }),
    );
    historical.index_causal_observation_groups(
        target,
        effect_id,
        receipt
            .intent
            .causal_observation_groups()
            .iter()
            .map(runtime_causal_observation_group),
    );
    Ok(())
}

impl RuntimeRevisionCell<kernel_revision::RowlessRevisionCandidate> {
    /// A rowless relation-only WAL transaction. The same physical/Carrier
    /// producer as the full runtime prepares the candidate; the exclusive
    /// source seal remains held through the COMMIT barrier.
    ///
    /// This does not change the default DurableRuntime (whose FullRevision,
    /// migration and recovery contracts still require a separate cut-over).
    pub fn commit_relation_data_rowless370<D: RevisionDurability>(
        &self,
        transaction_id: ClientTransactionId,
        mutations: &[RevisionRelationMutation<'_>],
        target_revision: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
        durability: &mut D,
        births: Option<&mut CheckpointCarrierOrigins382>,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        self.commit_combined_data_rowless408(
            transaction_id, mutations, target_revision, registry, None, durability, births,
        )
    }

    /// First-party retention-bearing RelationData. The lifetime is sealed into
    /// the original descriptor at the existing WAL PREPARE boundary.
    pub fn commit_relation_data_retained807<D: RevisionDurability>(
        &self,
        transaction_id: ClientTransactionId,
        mutations: &[RevisionRelationMutation<'_>],
        target_revision: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
        retention: kernel_durability::RelationDataRetention805,
        durability: &mut D,
        births: Option<&mut CheckpointCarrierOrigins382>,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        let mut canonical = mutations.iter().map(|mutation| RevisionRelationMutation {
            relation: mutation.relation,
            delta: mutation.delta,
            object_field_writes: mutation.object_field_writes,
            authorization: mutation.authorization,
        }).collect::<Vec<_>>();
        canonical.sort_by_key(|mutation| mutation.relation);
        if let Some(pair) = canonical.windows(2)
            .find(|pair| pair[0].relation == pair[1].relation)
        {
            return Err(PhysicalExecutionError::DuplicateRelationMutation(pair[0].relation).into());
        }
        let canonical = canonical.as_slice();
        let prepared = self.prepare_combined_volatile387(
            canonical, target_revision, registry, None, None,
        )?;
        self.commit_prepared_source_native650(
            prepared, transaction_id, canonical, target_revision, registry,
            None, durability, births, None, None, None, None, None, false, Some(retention),
        )
    }

    /// One crash-sealed source-native producer for relation-only and mixed
    /// relation/non-relation transitions. Both shapes share physical/B1/Carrier
    /// admission, provenance, causal receipts and the same locked WAL barrier.
    pub fn commit_combined_data_rowless408<D: RevisionDurability>(
        &self,
        transaction_id: ClientTransactionId,
        mutations: &[RevisionRelationMutation<'_>],
        target_revision: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
        model_transition: Option<(&DurableModelDelta, &DurableModelDelta)>,
        durability: &mut D,
        births: Option<&mut CheckpointCarrierOrigins382>,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        self.commit_combined_from_issued_source411(
            transaction_id, mutations, target_revision, registry, model_transition,
            durability, births, None, None, None, None,
        )
    }

    pub(crate) fn commit_combined_from_issued_source411<D: RevisionDurability>(
        &self,
        transaction_id: ClientTransactionId,
        mutations: &[RevisionRelationMutation<'_>],
        target_revision: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
        model_transition: Option<(&DurableModelDelta, &DurableModelDelta)>,
        durability: &mut D,
        births: Option<&mut CheckpointCarrierOrigins382>,
        issued: Option<&SourceIssuedSchemaReceipts410>,
        original_client_mutations: Option<&[RevisionRelationMutation<'_>]>,
        causal: Option<SourceIssuedCausalAuthority432<'_>>,
        cascade: Option<(&kernel_durability::DurableCascadeOrigin, &DurableModelDelta)>,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        self.commit_combined_from_issued_source_with_adoption569(
            transaction_id, mutations, target_revision, registry, model_transition,
            durability, births, issued, original_client_mutations, causal, cascade, None,
        )
    }

    pub(crate) fn commit_combined_from_issued_source_with_adoption569<D: RevisionDurability>(
        &self,
        transaction_id: ClientTransactionId,
        mutations: &[RevisionRelationMutation<'_>],
        target_revision: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
        model_transition: Option<(&DurableModelDelta, &DurableModelDelta)>,
        durability: &mut D,
        births: Option<&mut CheckpointCarrierOrigins382>,
        issued: Option<&SourceIssuedSchemaReceipts410>,
        original_client_mutations: Option<&[RevisionRelationMutation<'_>]>,
        causal: Option<SourceIssuedCausalAuthority432<'_>>,
        cascade: Option<(&kernel_durability::DurableCascadeOrigin, &DurableModelDelta)>,
        remote_adoption569: Option<kernel_durability::DurableRemoteAdoption566>,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        // A persisted Carrier sequence is compared element-wise on native
        // replay, which reconstructs relations in ascending SemanticId order.
        // Canonicalize at the COMMON rowless durable boundary (including
        // direct and guarded callers), not separately in each public API.
        // The borrowed deltas are not re-encoded; Bag/FIFO order within one
        // relation remains exactly as issued by B1/P08.
        let mut canonical = mutations.iter().map(|mutation| RevisionRelationMutation {
            relation: mutation.relation,
            delta: mutation.delta,
            object_field_writes: mutation.object_field_writes,
            authorization: mutation.authorization,
        }).collect::<Vec<_>>();
        canonical.sort_by_key(|mutation| mutation.relation);
        if let Some(pair) = canonical.windows(2)
            .find(|pair| pair[0].relation == pair[1].relation)
        {
            return Err(PhysicalExecutionError::DuplicateRelationMutation(
                pair[0].relation,
            ).into());
        }
        let mutations = canonical.as_slice();
        let prepared = self.prepare_combined_volatile387(
            mutations, target_revision, registry, model_transition, issued,
        )?;
        self.commit_prepared_source_native650(
            prepared, transaction_id, mutations, target_revision, registry,
            model_transition, durability, births, issued, original_client_mutations,
            causal, cascade, remote_adoption569, false, None,
        )
    }
    /// Commit an already source-certified same-handle relation edit through
    /// the common durable PREPARE/COMMIT publisher, not the value-delta issuer.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn commit_source_issued_update650<D: RevisionDurability>(
        &self,
        transaction_id: ClientTransactionId,
        effect: &kernel_semantics::CarrierCommitEffect,
        registry: &kernel_semantics::SemanticRegistry,
        durability: &mut D,
        births: &mut CheckpointCarrierOrigins382,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        if effect.mutations().is_empty() || effect.mutations().iter().any(|mutation| {
            !matches!(mutation, kernel_semantics::CarrierMutation::Update { .. })
        }) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        self.commit_source_issued_finite655(
            transaction_id, effect, registry, durability, births,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn commit_source_issued_mixed654<D: RevisionDurability>(
        &self,
        transaction_id: ClientTransactionId,
        effect: &kernel_semantics::CarrierCommitEffect,
        registry: &kernel_semantics::SemanticRegistry,
        durability: &mut D,
        births: &mut CheckpointCarrierOrigins382,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        let has_update = effect.mutations().iter().any(|mutation| {
            matches!(mutation, kernel_semantics::CarrierMutation::Update { .. })
        });
        let has_other = effect.mutations().iter().any(|mutation| {
            !matches!(mutation, kernel_semantics::CarrierMutation::Update { .. })
        });
        if !has_update || !has_other {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        self.commit_source_issued_finite655(
            transaction_id, effect, registry, durability, births,
        )
    }

    /// Durable finite source-issued Carrier edit. All operation classes share
    /// the exact P09 issuer and the existing WAL publication boundary.
    pub(crate) fn commit_source_issued_finite655<D: RevisionDurability>(
        &self,
        transaction_id: ClientTransactionId,
        effect: &kernel_semantics::CarrierCommitEffect,
        registry: &kernel_semantics::SemanticRegistry,
        durability: &mut D,
        births: &mut CheckpointCarrierOrigins382,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        self.commit_source_issued_finite_with_guard851(
            transaction_id, effect, registry, durability, births, None,
        )
    }

    pub(crate) fn commit_source_issued_finite_with_guard851<D: RevisionDurability>(
        &self,
        transaction_id: ClientTransactionId,
        effect: &kernel_semantics::CarrierCommitEffect,
        registry: &kernel_semantics::SemanticRegistry,
        durability: &mut D,
        births: &mut CheckpointCarrierOrigins382,
        inverse_of: Option<kernel_durability::ClientIntentGuardDigest>,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        let candidate = Self::prepare_finite_commit1102(
            self.snapshot()?.root, births, transaction_id, effect, registry, inverse_of,
        )?;
        self.publish_finite_commit1102(candidate, registry, durability, births)
    }

    fn prepare_finite_commit1102(
        source: Arc<RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>>,
        births: &CheckpointCarrierOrigins382,
        transaction_id: ClientTransactionId,
        effect: &kernel_semantics::CarrierCommitEffect,
        registry: &kernel_semantics::SemanticRegistry,
        inverse_of: Option<kernel_durability::ClientIntentGuardDigest>,
    ) -> Result<PreparedFiniteCommit1102, DurableRuntimeCommitError> {
        Self::prepare_finite_transition1118(source, births, transaction_id, effect, registry, inverse_of, None)
    }

    fn prepare_finite_transition1118(
        source: Arc<RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>>,
        births: &CheckpointCarrierOrigins382,
        transaction_id: ClientTransactionId,
        effect: &kernel_semantics::CarrierCommitEffect,
        registry: &kernel_semantics::SemanticRegistry,
        guard: Option<kernel_durability::ClientIntentGuardDigest>,
        model_transition: Option<(&DurableModelDelta, &DurableModelDelta)>,
    ) -> Result<PreparedFiniteCommit1102, DurableRuntimeCommitError> {
        let _phase = cfmd_allocator::AllocationPhase::start("finite1102_durable_candidate");
        if source.revision.id() != effect.source_revision()
            || !Arc::ptr_eq(&source.physical, &births.head) {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        let groups = source_issued_finite_rows655(effect)?;
        let edits = source_finite_views655(&groups);
        let deltas = source_finite_deltas655(&groups, source.revision.semantic_context(), registry)?;
        let mutations = deltas.iter().map(|(relation, delta)| RevisionRelationMutation {
            relation: *relation, delta,
            object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }).collect::<Vec<_>>();
        let prepared = Self::prepare_source_issued_mixed_from_root1101(
            source, births, effect.target_revision(), &edits, registry, model_transition,
        )?;
        let issued = prepared.candidate.historical.carrier_effect_at(effect.target_revision())
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        if issued != effect { return Err(PhysicalExecutionError::InvalidRevisionTransition.into()); }
        let guard_digest = guard.unwrap_or_else(|| kernel_durability::native_finite_ordinary_guard851(
            effect.source_revision(), effect.target_revision(),
        ));
        let causal = SourceIssuedCausalAuthority432 {
            guard_digest: Some(guard_digest), guard: None, relational: &[], formation: None, recovered_cohort1163: None,
        };
        let publication = Self::prepare_native_durable_publication1102(
            prepared, transaction_id, &mutations, effect.target_revision(), registry,
            model_transition, Some(births), None, None, Some(causal), None, None, true, None,
        )?;
        Ok(PreparedFiniteCommit1102 { publication, deltas })
    }

    fn publish_finite_commit1102<D: RevisionDurability>(
        &self, candidate: PreparedFiniteCommit1102, registry: &kernel_semantics::SemanticRegistry,
        durability: &mut D, births: &mut CheckpointCarrierOrigins382,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        self.publish_finite_transition1118(candidate, registry, None, durability, births)
    }

    fn publish_finite_transition1118<D: RevisionDurability>(
        &self, candidate: PreparedFiniteCommit1102, registry: &kernel_semantics::SemanticRegistry,
        model_transition: Option<(&DurableModelDelta, &DurableModelDelta)>,
        durability: &mut D, births: &mut CheckpointCarrierOrigins382,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        let PreparedFiniteCommit1102 { publication, deltas } = candidate;
        let mutations = deltas.iter().map(|(relation, delta)| RevisionRelationMutation {
            relation: *relation, delta,
            object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }).collect::<Vec<_>>();
        self.publish_native_durable1102(publication, &mutations, registry, model_transition, durability, Some(births))
    }

    /// One source-issued P09 Carrier successor and one model complement,
    /// sealed by the existing WAL publication boundary.
    pub(crate) fn commit_source_issued_finite_model672<D: RevisionDurability>(
        &self,
        transaction_id: ClientTransactionId,
        effect: &kernel_semantics::CarrierCommitEffect,
        model_delta: &DurableModelDelta,
        model_complement: &DurableModelDelta,
        source_guard: kernel_durability::ClientIntentGuardDigest,
        registry: &kernel_semantics::SemanticRegistry,
        durability: &mut D,
        births: &mut CheckpointCarrierOrigins382,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        if effect.is_empty() || model_delta.is_empty() || model_complement.is_empty() {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        let transition = Some((model_delta, model_complement));
        let candidate = Self::prepare_finite_transition1118(
            self.snapshot()?.root, births, transaction_id, effect, registry, Some(source_guard), transition,
        )?;
        self.publish_finite_transition1118(candidate, registry, transition, durability, births)
    }

    /// One durable WAL barrier for both source-validated row deltas and
    /// exact same-handle Carrier updates. The caller supplies the already
    /// certified single-root successor; no alternate publisher is introduced.
    #[allow(clippy::too_many_arguments)]
    fn commit_prepared_source_native650<D: RevisionDurability>(
        &self,
        prepared: PreparedRowlessVolatilePublication369,
        transaction_id: ClientTransactionId,
        mutations: &[RevisionRelationMutation<'_>],
        target_revision: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
        model_transition: Option<(&DurableModelDelta, &DurableModelDelta)>,
        durability: &mut D,
        births: Option<&mut CheckpointCarrierOrigins382>,
        issued: Option<&SourceIssuedSchemaReceipts410>,
        original_client_mutations: Option<&[RevisionRelationMutation<'_>]>,
        causal: Option<SourceIssuedCausalAuthority432<'_>>,
        cascade: Option<(&kernel_durability::DurableCascadeOrigin, &DurableModelDelta)>,
        remote_adoption569: Option<kernel_durability::DurableRemoteAdoption566>,
        source_issued_finite656: bool,
        retention807: Option<kernel_durability::RelationDataRetention805>,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        let publication = Self::prepare_native_durable_publication1102(
            prepared, transaction_id, mutations, target_revision, registry, model_transition,
            births.as_deref(), issued, original_client_mutations, causal, cascade,
            remote_adoption569, source_issued_finite656, retention807,
        )?;
        self.publish_native_durable1102(publication, mutations, registry, model_transition, durability, births)
    }

    #[allow(clippy::too_many_arguments)]
    fn prepare_native_durable_publication1102(
        mut prepared: PreparedRowlessVolatilePublication369,
        transaction_id: ClientTransactionId,
        mutations: &[RevisionRelationMutation<'_>],
        target_revision: RevisionId,
        registry: &kernel_semantics::SemanticRegistry,
        model_transition: Option<(&DurableModelDelta, &DurableModelDelta)>,
        births: Option<&CheckpointCarrierOrigins382>,
        issued: Option<&SourceIssuedSchemaReceipts410>,
        original_client_mutations: Option<&[RevisionRelationMutation<'_>]>,
        causal: Option<SourceIssuedCausalAuthority432<'_>>,
        cascade: Option<(&kernel_durability::DurableCascadeOrigin, &DurableModelDelta)>,
        remote_adoption569: Option<kernel_durability::DurableRemoteAdoption566>,
        source_issued_finite656: bool,
        retention807: Option<kernel_durability::RelationDataRetention805>,
    ) -> Result<PreparedNativeDurablePublication1102, DurableRuntimeCommitError> {
        if let Some(lineage) = births {
            prepared.certify_previous_births383(lineage)?;
        }
        let mut descriptor = prepared.durable_descriptor370(
            transaction_id, original_client_mutations.unwrap_or(mutations), registry, model_transition,
        )?;
        if let DurableRevisionChange::RelationData { carrier_effect: Some(effect), .. }
            | DurableRevisionChange::MixedRevision { carrier_effect: Some(effect), .. } = &descriptor.change {
            prepared.candidate.historical.index_carrier_effect(effect.clone());
        }
        if let Some(retention) = retention807 {
            if model_transition.is_some() || issued.is_some()
                || original_client_mutations.is_some() || causal.is_some()
                || cascade.is_some() || remote_adoption569.is_some()
                || !matches!(descriptor.intent, DurableTransactionIntent::RelationData { .. })
            {
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            }
            descriptor = descriptor.with_relation_retention805(retention);
            let original_physical = kernel_durability::DurablePhysicalCheckpointImage {
                revision: prepared.candidate.revision.id(),
                schema_revision: prepared.candidate.revision.semantic_context().schema.revision,
                relations: prepared.candidate.physical.durable_physical_images324()?,
            };
            let image = descriptor.physical_transition.as_mut()
                .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            image.original_target_physical_digest819 = Some(
                kernel_durability::DurableCausalCheckpoint416::physical_digest416(&original_physical),
            );
        }
        if source_issued_finite656 {
            let image = descriptor.physical_transition.as_mut()
                .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            if issued.is_some()
                || causal.is_some_and(|authority| authority.guard.is_some()
                    || !authority.relational.is_empty() || authority.formation.is_some())
                || cascade.is_some() || remote_adoption569.is_some()
                || !image.incremental || !image.relations.is_empty()
                || image.transition_receipt438.is_some()
            {
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            }
            image.source_issued_finite656 = true;
        }
        if let Some((origin, original_model)) = cascade {
            match &mut descriptor.intent {
                DurableTransactionIntent::MixedRevision { model_delta, .. } => {
                    *model_delta = original_model.clone();
                }
                _ => return Err(PhysicalExecutionError::InvalidRevisionTransition.into()),
            }
            if origin.source_revision != descriptor.source_revision
                || origin.semantic_revision != prepared.source.revision.semantic_context().revision()
            {
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            }
        }
        if let Some(causal) = causal {
            descriptor.intent = descriptor.intent
                .with_client_guard_digest(causal.guard_digest)
                .with_causal_observations(causal.guard.into_iter().flat_map(|guard| {
                    guard.coordinates().iter().map(|coordinate| {
                        durable_causal_observation(
                            coordinate,
                            guard.exact_value(coordinate),
                            guard.preservation_rule(coordinate),
                        )
                    })
                }))
                .with_causal_observation_groups(causal.guard.into_iter().flat_map(|guard| {
                    guard.joint_groups().iter().filter_map(durable_causal_observation_group)
                }))
                .with_relational_causal_observations(
                    causal.relational.iter().map(durable_relational_causal_observation),
                );
        }
        // CONT438: one certificate inside the *same* WAL PREPARE frame.
        // Fingerprints derive from the already-admitted B1/P08 issuer and
        // immutable source/target Physical leaves, never client metadata.
        if let Some(issued) = issued {
            let mut proofs = Vec::with_capacity(issued.transitions.len());
            for (&relation, transition) in &issued.transitions {
                let before = prepared.source.physical.relation(relation)
                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                let after = prepared.candidate.physical.relation(relation)
                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                let p08_digest = source_p08_handle_digest438(
                    relation, transition.advance.removed_handles(),
                    transition.advance.inserted_handles(),
                )?;
                proofs.push(kernel_durability::DurableRelationProof438 {
                    relation,
                    source_page_digest: before.physical_page_root_digest121(),
                    target_page_digest: after.physical_page_root_digest121(),
                    p08_handle_digest: p08_digest,
                    removed_count: u32::try_from(transition.advance.removed_handles().len())
                        .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?,
                    inserted_count: u32::try_from(transition.advance.inserted_handles().len())
                        .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?,
                });
            }
            let (field_patches, lifecycle_changes, ownership_changes) = model_transition
                .map_or((0usize, 0usize, 0usize), |(model, _)| {
                    (model.fields.len(),
                     model.lifecycle_entities_inserted.len() + model.lifecycle_entities_removed.len()
                       + model.lifecycle_roots_inserted.len() + model.lifecycle_roots_removed.len(),
                     model.lifecycle_keeps_alive.len())
                });
            let guard_observations = causal.as_ref().and_then(|c| c.guard)
                .map_or(0, |guard| guard.coordinates().len());
            let relational_observations = causal.as_ref().map_or(0, |c| c.relational.len());
            // Recompute the ownership fixed-point boundary from B1 and the
            // same normalized relation mutations that P08 admitted. There is
            // no retained second edge graph or client-provided ownership proof.
            let borrowed = mutations.iter()
                .map(|mutation| (mutation.relation, mutation.delta))
                .collect::<Vec<_>>();
            let ownership = source_ownership_receipt439(
                &prepared.source.revision.semantic_context().schema,
                &prepared.source.physical,
                &borrowed,
            )?;
            let lifecycle = source_lifecycle_receipt441(
                &prepared.source.revision.semantic_context().schema,
                prepared.source.revision.non_relation_view(),
                prepared.candidate.revision.non_relation_view(),
                model_transition.map(|(model, _)| model),
                &prepared.candidate.physical,
                prepared.source.revision.id(),
                ownership.digest,
            )?;
            let receipt = kernel_durability::DurableTransitionReceipt438 {
                cascade_origin453: cascade.map(|(origin, _)| origin.clone()),
                lifecycle_proof441: Some(kernel_durability::DurableLifecycleProof441 {
                    touched_entities: lifecycle.touched_entities,
                    removed_entities: lifecycle.removed_entities,
                    digest: lifecycle.digest,
                }),
                ownership_proof439: Some(kernel_durability::DurableOwnershipProof439 {
                    affected_targets: ownership.affected_targets,
                    orphan_deletions: ownership.orphan_deletions,
                    digest: ownership.digest,
                }),
                relations: proofs,
                field_patches: u32::try_from(field_patches)
                    .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?,
                lifecycle_changes: u32::try_from(lifecycle_changes)
                    .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?,
                ownership_changes: u32::try_from(ownership_changes)
                    .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?,
                causal_observations: u32::try_from(guard_observations)
                    .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?,
                relational_causal_observations: u32::try_from(relational_observations)
                    .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?,
            };
            receipt.validate_intent(&descriptor.intent)
                .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
            if let Some(origin) = &receipt.cascade_origin453 {
                origin.validate_against(descriptor.source_revision, &descriptor.intent, &descriptor.change)
                    .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
                receipt.validate_realized_cascade454(&descriptor.change)
                    .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
            }
            descriptor.physical_transition.as_mut()
                .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?
                .transition_receipt438 = Some(receipt);
        }
        let relational_intent = descriptor.intent.relational_causal_observations();
        let historical_formation = if relational_intent.iter().any(|observation| {
            observation.observed_revision != prepared.source.revision.id()
        }) {
            let formation = causal.as_ref().and_then(|authority| authority.formation)
                .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            if relational_intent.iter().any(|observation| {
                observation.observed_revision != formation.revision_id()
            }) || formation.root().revision.semantic_context()
                != prepared.source.revision.semantic_context()
            {
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            }
            if !prepared.source.historical.contains_revision(formation.revision_id()) {
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            }
            let observed_relations = relational_intent.iter()
                .flat_map(|observation| observation.query.scan_relations())
                .collect::<BTreeSet<_>>();
            for relation in observed_relations {
                let historical = prepared.source.historical
                    .support_at(formation.revision_id(), relation)
                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                let current = formation.root().physical.relation(relation)
                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                if historical != &current.occurrence().support_witness() {
                    return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
                }
            }
            Some(formation.root())
        } else {
            None
        };
        let relational_source = historical_formation.as_ref()
            .map_or(prepared.source.as_ref(), |formation| *formation);
        for observation in relational_intent {
            let Some(expected) = observation.plan_factor_count_commitment700 else { continue; };
            let issued = causal.and_then(|authority| authority.relational.iter().find(|issued| {
                issued.observation_id == observation.observation_id
                    && issued.plan_factor_count_proof700.is_some_and(|proof| proof.commitment == expected)
            })).ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            let proof = issued.plan_factor_count_proof700.ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            if observation.source_transition_epoch != Some(1)
                || !observation.intent_prefix.is_empty()
                || observation.observed_revision != relational_source.revision.id()
                || issued.capsule.query() != &observation.query
                || issued.capsule.revision() != observation.observed_revision
                || if proof.native_source1157.is_some() {
                    relational_intent.len() != 1 || !issued.is_native_count_origin1157(&relational_source.revision.semantic_context().schema)
                } else { !issued.capsule.is_plan_origin700() }
            {
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            }
            let mut images = Vec::new();
            for relation in observation.query.scan_relations() {
                let physical = relational_source.physical.relation(relation)
                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                let image = kernel_query::SourceGammaSupportImage662::issue(
                    &physical.occurrence().support_witness(),
                ).map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
                images.push((relation, image));
            }
            if source_plan_factor_count_digest700(
                &observation.query, observation.observed_revision, 1, &images,
            ).map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)? != expected {
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            }
            if let Some(seal) = proof.native_source1157 {
                let reader = relational_source.admitted_relation_reader409(observation.query.scan_relations())?;
                if native_count_source_seal1157(relational_source, &observation.query, &images)
                    .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)? != seal
                    || !issued.capsule.certifies_source_native_count1157(&reader,
                        relational_source.revision.schema_binding(), registry, observation.observed_revision)
                {
                    return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
                }
            }
        }
        verify_multi_root_source_receipts703(relational_intent, |revision, relations| {
            if revision != relational_source.revision.id() {
                return Err(DurabilityError::Protocol {
                    offset: 0, reason: "PFC2 source revision differs from pinned formation",
                });
            }
            relations.iter().map(|relation| {
                let physical = relational_source.physical.relation(*relation).ok_or(
                    DurabilityError::Protocol {
                        offset: 0, reason: "PFC2 lacks a pinned physical relation",
                    },
                )?;
                Ok((*relation, kernel_query::SourceGammaSupportImage662::issue(
                    &physical.occurrence().support_witness(),
                ).map_err(|_| DurabilityError::Protocol {
                    offset: 0, reason: "PFC2 source support cannot be issued",
                })?))
            }).collect()
        }).map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
        if relational_intent.iter().any(|observation| observation.multi_root_count_receipt703.is_some()) {
            verify_multi_root_source_replay704(
                relational_intent,
                |revision, relations| relations.iter().map(|relation| {
                    let support = prepared.source.historical.support_at(revision, *relation)
                        .ok_or(DurabilityError::Protocol {
                            offset: 0, reason: "PFC2 initial or intermediate support unavailable",
                        })?;
                    kernel_query::SourceGammaSupportImage662::issue(support).map_err(|_| {
                        DurabilityError::Protocol {
                            offset: 0, reason: "PFC2 intermediate support is invalid",
                        }
                    })
                }).collect(),
                |start, end, relations| prepared.source.historical
                    .relation_deltas_between511(start, end, relations)
                    .ok_or(DurabilityError::Protocol {
                        offset: 0, reason: "PFC2 historical delta transcript unavailable",
                    }),
                relational_source.revision.semantic_context(), registry,
            ).map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
        }
        let native_count_pair = causal.is_some_and(|authority| authority.relational.iter()
            .any(|issued| issued.multi_root_count_proof703.is_some_and(|proof| proof.native_source1158.is_some())));
        if native_count_pair {
            let pair = causal.ok_or(PhysicalExecutionError::InvalidRevisionTransition)?.relational;
            if !RuntimeRelationalCausalObservation::admits_native_count_pair1158(pair, &relational_source.revision.semantic_context().schema)
                || relational_intent.len() != 2 || pair[0].observed_revision != relational_source.revision.id() {
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            }
            let mut images = Vec::new();
            for relation in pair[0].capsule.query().scan_relations() {
                let physical = relational_source.physical.relation(relation).ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                images.push((relation, kernel_query::SourceGammaSupportImage662::issue(&physical.occurrence().support_witness())
                    .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?));
            }
            let seal = native_count_source_seal1157(relational_source, pair[0].capsule.query(), &images)
                .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
            if pair[0].multi_root_count_proof703.unwrap().native_source1158 != Some(seal) {
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            }
        }
        for observation in relational_intent {
            if let Some(expected) = observation.multi_root_count_receipt703 {
                if !causal.is_some_and(|authority| authority.relational.iter().any(|issued| {
                    issued.observation_id == observation.observation_id
                        && (issued.capsule.is_plan_origin700() || native_count_pair)
                        && issued.capsule.query() == &observation.query
                        && issued.capsule.revision() == observation.observed_revision
                        && issued.capsule.source_transition_epoch692()
                            == observation.source_transition_epoch.unwrap_or(0)
                        && issued.multi_root_count_proof703.is_some_and(|proof| {
                            proof.receipt == expected
                        })
                })) {
                    return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
                }
            }
        }
        verify_mixed_count_sum_receipts707(relational_intent, |revision, relations| {
            if revision != relational_source.revision.id() {
                return Err(DurabilityError::Protocol {
                    offset: 0, reason: "PFC3 source revision differs from pinned formation",
                });
            }
            relations.iter().map(|relation| {
                let physical = relational_source.physical.relation(*relation).ok_or(
                    DurabilityError::Protocol { offset: 0, reason: "PFC3 pinned B1 relation unavailable" },
                )?;
                Ok((*relation, kernel_query::SourceGammaSupportImage662::issue(
                    &physical.occurrence().support_witness(),
                ).map_err(|_| DurabilityError::Protocol {
                    offset: 0, reason: "PFC3 pinned B1 source invalid",
                })?))
            }).collect()
        }).map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
        if relational_intent.iter().any(|item| item.mixed_count_sum_receipt707.is_some()) {
            verify_mixed_count_sum_replay707(
                relational_intent,
                |revision, relations| relations.iter().map(|relation| {
                    let support = prepared.source.historical.support_at(revision, *relation)
                        .ok_or(DurabilityError::Protocol {
                            offset: 0, reason: "PFC3 source support unavailable",
                        })?;
                    kernel_query::SourceGammaSupportImage662::issue(support).map_err(|_| {
                        DurabilityError::Protocol { offset: 0, reason: "PFC3 source image invalid" }
                    })
                }).collect(),
                |start, end, relations| prepared.source.historical
                    .relation_deltas_between511(start, end, relations)
                    .ok_or(DurabilityError::Protocol {
                        offset: 0, reason: "PFC3 source delta history unavailable",
                    }),
                relational_source.revision.semantic_context(), registry,
            ).map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
        }
        let native_mixed = causal.is_some_and(|authority| authority.relational.iter()
            .any(|issued| issued.mixed_count_sum_proof707.is_some_and(|proof| proof.native_source1159.is_some())));
        if native_mixed {
            let pair = causal.ok_or(PhysicalExecutionError::InvalidRevisionTransition)?.relational;
            if !RuntimeRelationalCausalObservation::admits_native_mixed1159(pair,&relational_source.revision.semantic_context().schema)
                || relational_intent.len() != 2 || pair[0].observed_revision != relational_source.revision.id() {
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            }
            let mut images = Vec::new();
            for relation in pair[0].capsule.query().scan_relations() {
                let physical = relational_source.physical.relation(relation).ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                images.push((relation,kernel_query::SourceGammaSupportImage662::issue(&physical.occurrence().support_witness())
                    .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?));
            }
            let seal = native_count_source_seal1157(relational_source,pair[0].capsule.query(),&images)
                .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
            if pair[0].mixed_count_sum_proof707.unwrap().native_source1159 != Some(seal) {
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            }
        }
        for observation in relational_intent {
            if let Some(expected) = observation.mixed_count_sum_receipt707 {
                if !causal.is_some_and(|authority| authority.relational.iter().any(|issued| {
                    issued.observation_id == observation.observation_id
                        && (issued.capsule.is_plan_origin700() || native_mixed)
                        && issued.capsule.query() == &observation.query
                        && issued.capsule.revision() == observation.observed_revision
                        && issued.capsule.source_transition_epoch692()
                            == observation.source_transition_epoch.unwrap_or(0)
                        && issued.mixed_count_sum_proof707.is_some_and(|proof| proof.receipt == expected)
                })) {
                    return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
                }
            }
        }
        let native_cohort = relational_intent.iter().any(|item| item.forest_cohort_receipt732.is_some_and(|receipt| receipt.native_source1160.is_some()));
        if native_cohort && relational_intent.iter().any(|item|
            item.forest_cohort_receipt732.is_none_or(|receipt| receipt.native_source1160.is_none())) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        let relational_capsules = if let Some(proof) = causal.and_then(|authority| authority.recovered_cohort1163) {
            // The recovered owner was independently constructed from persisted
            // B1, not provided by the caller. Reuse it only for this exact
            // formation and ordered PREPARE receipt list.
            if !native_cohort || historical_formation.is_none()
                || !std::ptr::eq(proof.formation.root(), relational_source)
                || proof.observations != relational_intent
                || proof.capsules.len() != relational_intent.len()
            { return Err(PhysicalExecutionError::InvalidRevisionTransition.into()); }
            proof.capsules.to_vec()
        } else if descriptor.intent.client_guard_digest().is_some_and(kernel_durability::ClientIntentGuardDigest::is_atomic_group_guarded1219) {
            reconstruct_group_relational_capsules1226(relational_source, relational_intent, registry, None)
                .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?
        } else {
            reconstruct_certified_relational_capsules(relational_source, relational_intent, registry, None)
                .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?
        };
        if native_cohort && !certify_live_native_cohorts1160(
            causal.ok_or(PhysicalExecutionError::InvalidRevisionTransition)?.relational,relational_intent,
            &relational_capsules,&relational_source.revision.semantic_context().schema,registry,
        ) { return Err(PhysicalExecutionError::InvalidRevisionTransition.into()); }
        let native_cohort_history_charge1162 = if native_cohort && historical_formation.is_some() {
            let history = &prepared.source.historical;
            certify_native_cohort_suffix1162(&relational_capsules,relational_source.revision.id(),prepared.source.revision.id(),
                prepared.source.revision.semantic_context(),registry,
                |start,end,relations| history.relation_deltas_between511(start,end,relations),
                |revision| history.exact_effects.get(&revision).copied(),Some(&relational_source.physical))?
        } else { AdmissionCost1098::default() };
        if native_count_pair || native_mixed {
            let pair = causal.ok_or(PhysicalExecutionError::InvalidRevisionTransition)?.relational;
            if pair.iter().any(|issued| !relational_capsules.iter().any(|(id, rebuilt)|
                *id == issued.observation_id && issued.capsule.certifies_exact_shared_continuation691(rebuilt, registry))) {
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            }
        }
        let certified_effect = prepared
            .candidate
            .historical
            .carrier_effect_at(target_revision)
            .cloned();
        // Pre-admit both old origins and new occurrence uniqueness before WAL.
        // The exact origin overlay shares immutable pages; staging a private
        // successor never clones the accumulated WAL tail or checkpoint basis.
        let mut next_births = births.cloned();
        if let Some(next) = next_births.as_mut() {
            let target = Arc::clone(&prepared.candidate.physical);
            let result = match certified_effect.as_ref() {
                Some(effect) => next.verify_and_advance(effect, target),
                None => next.rebase_head458(target).map(|rebound| *next = rebound),
            };
            result.map_err(|_| {
                DurableRuntimeCommitError::Runtime(
                    PhysicalExecutionError::InvalidRevisionTransition,
                )
            })?;
        }
        descriptor.remote_adoption566 = remote_adoption569;
        Ok(PreparedNativeDurablePublication1102 {
            expected_intent: descriptor.intent.clone(), expected_change: descriptor.change.clone(),
            descriptor, prepared, source_births: births.cloned(), next_births, relational_capsules,
            native_cohort_history_charge1162,
        })
    }

    #[cfg(test)]
    fn mixed_commit_crash_boundary1118(point: &str, mixed: bool, transaction_id: ClientTransactionId) {
        if let Ok(target) = std::env::var("CFMD_CONT1154_CRASH_TX") {
            if target.parse::<u128>().ok() != Some(transaction_id.raw()) { return; }
        }
        if (!mixed && std::env::var_os("CFMD_CONT1152_RELATION_ONLY").is_none())
            || std::env::var("CFMD_CONT1118_MIXED_FAULT").ok().as_deref() != Some(point) { return; }
        let marker = std::env::var_os("CFMD_CONT1118_MIXED_MARKER").expect("mixed killpoint marker");
        std::fs::File::create(marker).expect("mixed killpoint").sync_all().unwrap();
        loop { std::thread::sleep(std::time::Duration::from_secs(60)); }
    }

    fn publish_native_durable1102<D: RevisionDurability>(
        &self, publication: PreparedNativeDurablePublication1102,
        mutations: &[RevisionRelationMutation<'_>], registry: &kernel_semantics::SemanticRegistry,
        model_transition: Option<(&DurableModelDelta, &DurableModelDelta)>,
        durability: &mut D, births: Option<&mut CheckpointCarrierOrigins382>,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        let PreparedNativeDurablePublication1102 { mut prepared, descriptor, expected_intent,
            expected_change, source_births, next_births, relational_capsules, .. } = publication;
        let current = self.snapshot()?.root;
        if !Arc::ptr_eq(&current, &prepared.source)
            || !match (source_births.as_ref(), births.as_deref()) {
                (Some(source), Some(live)) => source.same_authority1086(live),
                (None, None) => true,
                _ => false,
            } {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        let transaction_id = descriptor.transaction_id;
        let source_revision = descriptor.source_revision;
        let target_revision = descriptor.target_revision;
        let transaction_epoch = descriptor.idempotency_epoch;
        #[cfg(test)] Self::mixed_commit_crash_boundary1118("before_prepare", model_transition.is_some(), transaction_id);
        let durable_prepare = durability
            .prepare_deferred_owned(descriptor)
            .map_err(DurableRuntimeCommitError::PrepareDurability)?;
        #[cfg(test)] Self::mixed_commit_crash_boundary1118("after_prepare", model_transition.is_some(), transaction_id);
        let receipt = if let Some(receipt) = durability
            .prepared_causal_receipt(durable_prepare)
            .map_err(DurableRuntimeCommitError::PrepareDurability)?
        {
            if receipt.intent != expected_intent
                || receipt.change != expected_change
                || receipt.id != durable_prepare.revision_effect_id()
                || receipt.transaction_id != transaction_id
                || receipt.source_revision != source_revision
                || receipt.target_revision != target_revision
                || receipt.validate_identity().is_err()
            {
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            }
            receipt
        } else {
            Arc::new(DurableRevisionEffectRecord {
                atomic_group1213: None,
                id: durable_prepare.revision_effect_id(),
                prerequisites: BTreeSet::new(),
                transaction_epoch,
                transaction_id,
                intent: expected_intent,
                change: expected_change,
                source_revision,
                target_revision,
            })
        };
        if receipt.id != durable_prepare.revision_effect_id()
            || receipt.transaction_id != transaction_id
            || receipt.source_revision != prepared.source.revision.id()
            || receipt.target_revision != target_revision
            || receipt.validate_identity().is_err()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        let effect_id = receipt.id.0;
        prepared.bind_durable_relation_history370(receipt, mutations, registry, model_transition)?;
        for (observation_id, capsule) in &relational_capsules {
            prepared.candidate.historical.index_relational_causal_capsule(
                target_revision,
                effect_id,
                *observation_id,
                capsule,
            )?;
        }
        let sealed = prepared.seal(self)?;
        let durable = match durability.durably_commit(durable_prepare) {
            Ok(receipt) => receipt,
            Err(error) => {
                sealed.require_recovery();
                return Err(DurableRuntimeCommitError::CommitDurabilityUncertain(error));
            }
        };
        if let Err(error) = admit_committed_root_receipt400(
            durable_prepare,
            durable,
            sealed.candidate.revision.id(),
            sealed.candidate.physical.revision(),
        ) {
            sealed.require_recovery();
            return Err(DurableRuntimeCommitError::CommitDurabilityUncertain(error));
        }
        #[cfg(test)] Self::mixed_commit_crash_boundary1118("after_commit", model_transition.is_some(), transaction_id);
        #[cfg(test)]
        if let Some(marker_path) = std::env::var_os("CFMD_CONT561_PRE_ACK_MARKER") {
            use std::io::Write as _;
            let mut marker = std::fs::OpenOptions::new()
                .write(true).create_new(true).open(marker_path)
                .expect("pre-ACK crash probe marker must be new");
            marker.write_all(b"WAL_DURABLE_NO_ACK").unwrap();
            marker.sync_all().unwrap();
            loop { std::thread::sleep(std::time::Duration::from_secs(60)); }
        }
        let (_, output_deltas) = sealed.publish();
        if let (Some(lineage), Some(certified_next)) = (births, next_births) {
            // Infallible after the durable ACK: publish the pre-admitted sparse
            // birth successor, with no post-COMMIT validation failure window.
            *lineage = certified_next;
        }
        Ok(DurableRuntimeCommitReceipt {
            durable,
            publication: RuntimePublicationEffect::Incremental(output_deltas),
        })
    }

}

fn group_observation_identity1219(member: &RevisionGroupMember1214<'_>, source: RevisionId) -> Result<Option<kernel_durability::DurableGroupObservationIdentity1219>, DurableRuntimeCommitError> {
    let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
    if member.guard1219.is_none() && member.relational1219.is_empty() { return Ok(None); }
    if member.historical_inverse1217.is_some() { return Err(invalid().into()); }
    let mut scalar = Vec::new(); let mut joint = Vec::new();
    if let Some(guard) = member.guard1219 {
        if guard.source_revision() != source { return Err(invalid().into()); }
        for coordinate in guard.coordinates() {
            let exact = guard.exact_value(coordinate); let rule = guard.preservation_rule(coordinate);
            let persisted = durable_causal_observation(coordinate, exact, rule);
            if runtime_causal_observation_exact_value(&persisted).as_ref() != exact || runtime_causal_observation_predicate(&persisted).as_ref() != rule { return Err(invalid().into()); }
            scalar.push(persisted);
        }
        for group in guard.joint_groups() { joint.push(durable_causal_observation_group(group).ok_or_else(invalid)?); }
    }
    let relational = member.relational1219.iter().map(|observation| {
        if observation.observed_revision > source || observation.capsule.revision() != observation.observed_revision { return Err(invalid()); }
        if observation.observed_revision < source && (observation.plan_factor_count_proof700.is_some()
            || observation.multi_root_count_proof703.is_some() || observation.mixed_count_sum_proof707.is_some()
            || observation.forest_cohort_receipt732.is_some()) { return Err(invalid()); }
        Ok(durable_relational_causal_observation(observation))
    }).collect::<Result<Vec<_>, _>>()?;
    kernel_durability::DurableGroupObservationIdentity1219::new(source, scalar, joint, relational).map(Some).ok_or_else(|| invalid().into())
}

/// A virtual read prefix may use only literal ordered slices of this member's
/// own writes. Owned-edge prefixes additionally need source B1 admission and
/// the ownership fixed-point proof at every cumulative boundary.
fn certify_group_virtual_prefix1219(source: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>, mutations: &[kernel_durability::DurableRelationMutation], observations: &[kernel_durability::DurableRelationalCausalObservation], target: RevisionId, registry: &kernel_semantics::SemanticRegistry, complete_model: bool) -> Result<AdmissionCost1098, PhysicalExecutionError> {
    let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
    let schema = &source.source_semantic_context460().schema;
    let extents = source.rowless_revision().dense_type_extents();
    let mut charge = AdmissionCost1098::default();
    for observation in observations {
        let scans = observation.query.scan_relations();
        let segments = observation.intent_prefix.segments_oldest_first();
        // A complete atomic model-bearing boundary has exactly the member's
        // requested relation image. Its object, ownership and lifecycle proof
        // is the existing combined publication, checked before WAL and again
        // on replay. Never infer a partial model delta from a relation slice.
        if complete_model && observation.observed_revision == source.revision_id()
            && segments.len() == 1 && segments[0] == mutations
            && !mutations.is_empty() && mutations.iter().any(|edit|
                schema.object(edit.relation).is_some() || !edit.object_field_writes.is_empty()) {
            for edit in mutations {
                for row in edit.inserted.iter().chain(&edit.removed) {
                    charge.coordinates = charge.coordinates.saturating_add(1);
                    for value in row {
                        charge.bytes = charge.bytes.saturating_add(u64::try_from(kernel_durability::checkpoint_value_encoded_len(value).map_err(|_| invalid())?).unwrap_or(u64::MAX));
                        charge.work = charge.work.saturating_add(kernel_semantics::semantic_value_work_estimate(value).total_units());
                    }
                }
            }
            continue;
        }
        let mut offsets = BTreeMap::<SemanticId,(usize,usize)>::new();
        let mut owned_prefix = BTreeSet::new();
        for segment in observation.intent_prefix.segments_oldest_first() {
            let mut seen = BTreeSet::new();
            for edit in segment {
                if !seen.insert(edit.relation) || !scans.contains(&edit.relation)
                    || !edit.object_field_writes.is_empty() || schema.object(edit.relation).is_some()
                    || migration_relational_shape_i0012(&RelExpr::Scan(edit.relation), schema).is_none()
                    || (edit.inserted.is_empty() && edit.removed.is_empty()) { return Err(invalid()); }
                let requested = mutations.binary_search_by_key(&edit.relation, |m| m.relation).ok().and_then(|i| mutations.get(i)).ok_or_else(invalid)?;
                let offset = offsets.entry(edit.relation).or_default();
                let inserted_end = offset.0.checked_add(edit.inserted.len()).ok_or_else(invalid)?;
                let removed_end = offset.1.checked_add(edit.removed.len()).ok_or_else(invalid)?;
                if requested.authorization != edit.authorization || !requested.object_field_writes.is_empty()
                    || requested.inserted.get(offset.0..inserted_end) != Some(edit.inserted.as_slice())
                    || requested.removed.get(offset.1..removed_end) != Some(edit.removed.as_slice()) { return Err(invalid()); }
                for row in edit.inserted.iter().chain(&edit.removed) {
                    for value in row {
                        let mut valid = true;
                        value.visit_typed_live_refs_i0003(&mut |ty, id| {
                            valid &= extents.contains(id, ty);
                            charge.coordinates = charge.coordinates.saturating_add(1);
                            charge.work = charge.work.saturating_add(8);
                        });
                        if !valid { return Err(invalid()); }
                        charge.work = charge.work.saturating_add(kernel_semantics::semantic_value_work_estimate(value).total_units());
                    }
                }
                *offset = (inserted_end,removed_end);
                if schema.owned_relationship(edit.relation).is_some() {
                    if !edit.authorization.relation_write { return Err(invalid()); }
                    owned_prefix.insert(edit.relation);
                }
            }
            if !owned_prefix.is_empty() {
                // The cumulative signed prefix is relative to the same pinned
                // predecessor, not to an invented published virtual revision.
                let mut deltas = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
                let owned_count = schema.owned_relationships().count();
                for &relation in &owned_prefix {
                    let requested = mutations.binary_search_by_key(&relation, |m| m.relation).ok().and_then(|i| mutations.get(i)).ok_or_else(invalid)?;
                    let (inserted, removed) = offsets[&relation];
                    let delta = RelationDelta {
                        inserted: requested.inserted[..inserted].to_vec(),
                        removed: requested.removed[..removed].to_vec(),
                        result_type: RelExpr::Scan(relation).typecheck(source.source_semantic_context460(), registry)?,
                    };
                    let pinned = source.root().physical.pin_relation_epoch307(relation)?;
                    pinned.derive_receipt320(target, &delta, registry)?;
                    let rows = inserted.saturating_add(removed);
                    charge.coordinates = charge.coordinates.saturating_add(rows);
                    charge.work = charge.work.saturating_add(rows.saturating_mul(owned_count.saturating_add(1)).saturating_mul(8));
                    for row in delta.inserted.iter().chain(&delta.removed) {
                        for value in row {
                            let bytes = kernel_durability::checkpoint_value_encoded_len(value).map_err(|_| invalid())?;
                            charge.bytes = charge.bytes.saturating_add(u64::try_from(bytes).unwrap_or(u64::MAX));
                            charge.work = charge.work.saturating_add(kernel_semantics::semantic_value_work_estimate(value).total_units());
                        }
                    }
                    deltas.push((relation, delta));
                }
                let borrowed = deltas.iter().map(|(relation, delta)| (*relation, delta)).collect::<Vec<_>>();
                source_ownership_receipt439(schema, source.root().physical.as_ref(), &borrowed)?;
            }
        }
    }
    Ok(charge)
}

/// Reissue a stale literal read against the exact earlier B1 root, then
/// certify every intervening committed/private effect in live and WAL replay.
fn certify_stale_group_observations1227(
    formation: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    source: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    mutations: &[kernel_durability::DurableRelationMutation],
    persisted: &[kernel_durability::DurableRelationalCausalObservation],
    capsules: &[(u32, RelCausalCapsule)],
    target: RevisionId,
    history: &[Arc<DurableRevisionEffectRecord>],
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<AdmissionCost1098, DurableRuntimeCommitError> {
    let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
    if persisted.is_empty() || persisted.len() != capsules.len() || persisted.iter().any(|o|
        o.observed_revision != formation.revision_id() || o.plan_factor_count_commitment700.is_some()
        || o.multi_root_count_receipt703.is_some() || o.mixed_count_sum_receipt707.is_some()
        || o.forest_cohort_receipt732.is_some()) { return Err(invalid().into()); }
    let canonical = persisted.iter().map(|o| {
        let capsule = capsules.iter().find(|(id, _)| *id == o.observation_id).ok_or_else(invalid)?.1.clone();
        if capsule.query() != &o.query || capsule.revision().raw() != o.observed_revision.raw()
            .checked_add(u64::try_from(o.intent_prefix.segments_oldest_first().len()).map_err(|_| invalid())?).ok_or_else(invalid)? {
            return Err(invalid());
        }
        Ok(RuntimeRelationalCausalObservation { observation_id: o.observation_id, observed_revision: o.observed_revision,
            intent_prefix: o.intent_prefix.clone(), capsule, plan_factor_count_proof700: None,
            multi_root_count_proof703: None, mixed_count_sum_proof707: None, forest_cohort_receipt732: None })
    }).collect::<Result<Vec<_>, _>>()?;
    let mut charge = certify_group_virtual_prefix1219(formation, mutations, persisted, target, registry, false)?;
    let participants = certify_reference_prefix_history_i0017(formation, source, &canonical, history)?;
    let suffix = certify_relational_capsules_against_history_with_charge_i0015(&canonical,
        source.revision_id(), source.source_semantic_context460(), registry,
        |start, end, relations| source.root().historical.relation_deltas_between511(start, end, relations),
        |revision| source.root().historical.exact_effects.get(&revision).copied(), true)?;
    for cost in [participants, suffix] {
        charge.coordinates = charge.coordinates.saturating_add(cost.coordinates);
        charge.bytes = charge.bytes.saturating_add(cost.bytes);
        charge.work = charge.work.saturating_add(cost.work);
    }
    Ok(charge)
}

fn certify_group_scalar_observations1219(source: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>, scalar: &[kernel_durability::DurableCausalObservationCoordinate], joint: &[kernel_durability::DurableCausalObservationGroup]) -> Result<(), PhysicalExecutionError> {
    let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
    let view = source.rowless_revision().non_relation_view(); let schema = &source.source_semantic_context460().schema;
    for observation in scalar {
        let coordinate = runtime_causal_observation_coordinate(observation);
        let expected = runtime_causal_observation_exact_value(observation); let rule = runtime_causal_observation_predicate(observation);
        match coordinate {
            RuntimeHistoryCoordinate::Field {field, owner} | RuntimeHistoryCoordinate::ObjectField {field, owner, ..} => {
                if schema.field(field).is_none() { return Err(invalid()); }
                let actual = view.fields.get(&(field, owner));
                if expected.as_ref().is_some_and(|expected| actual != Some(expected)) || rule.as_ref().is_some_and(|rule| !actual.is_some_and(|value| matches!(kernel_validation::semantic_rule_matches(rule, value), Ok(true)))) { return Err(invalid()); }
            }
            RuntimeHistoryCoordinate::RelationClass {relation, ..} => { if schema.relation(relation).is_none() { return Err(invalid()); } }
            _ => {}
        }
    }
    for group in joint {
        if schema.relation(group.relation).is_none() { return Err(invalid()); }
        let observed = group.observed_fields.iter().map(|(field, value)| {
            let value = runtime_observed_scalar(value);
            if schema.field(*field).is_none() || view.fields.get(&(*field, group.owner)) != Some(&value) { return Err(invalid()); }
            Ok((*field, value))
        }).collect::<Result<BTreeMap<_, _>, _>>()?;
        if !matches!(kernel_validation::semantic_rule_matches_fields(&group.predicate, &observed), Ok(true)) { return Err(invalid()); }
    }
    Ok(())
}

fn group_guard_marker1219(member: &RevisionGroupMember1214<'_>, guarded: bool) -> Option<kernel_durability::ClientIntentGuardDigest> {
    use kernel_durability::ClientIntentGuardDigest as Guard;
    match (member.cascade, guarded) {
        (true, true) => Some(Guard::atomic_group_guarded_cascade1219()),
        (true, false) => Some(Guard::atomic_group_cascade1215()),
        (false, true) => Some(Guard::atomic_group_guarded1219()),
        (false, false) => None,
    }
}

impl DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    /// Relation-only convenience constructor for the one native revision group publisher.
    pub fn commit_relation_group1168(
        &self,
        formation: RevisionId,
        semantic_revision: kernel_types::SemanticRevision,
        members: &[(ClientTransactionId, RevisionId, &[RevisionRelationMutation<'_>])],
    ) -> Result<Vec<DurableRuntimeCommitOutcome>, DurableRuntimeCommitError> {
        let members = members.iter().map(|&(transaction_id, target_revision, mutations)| RevisionGroupMember1214 {
            transaction_id, target_revision, mutations, model_delta: None, cascade: false, historical_inverse1217: None, guard1219: None, relational1219: &[], observation_formation1227: None}).collect::<Vec<_>>();
        self.commit_revision_group1214(formation, semantic_revision, &members, RevisionGroupAdmission1215::Reject)
    }

    /// Atomically publish exact current-schema relation, field and mixed edits.
    /// Every model complement and B1 candidate is issued from its private predecessor.
    pub fn commit_revision_group1214(
        &self,
        formation: RevisionId,
        semantic_revision: kernel_types::SemanticRevision,
        members: &[RevisionGroupMember1214<'_>],
        admission: RevisionGroupAdmission1215,
    ) -> Result<Vec<DurableRuntimeCommitOutcome>, DurableRuntimeCommitError> {
        self.commit_revision_group_with_hook1237(formation, semantic_revision, members, admission, || {})
    }

    pub(crate) fn commit_revision_group_with_hook1237(
        &self,
        formation: RevisionId,
        semantic_revision: kernel_types::SemanticRevision,
        members: &[RevisionGroupMember1214<'_>],
        admission: RevisionGroupAdmission1215,
        after_candidate: impl FnOnce(),
    ) -> Result<Vec<DurableRuntimeCommitOutcome>, DurableRuntimeCommitError> {
        let invalid = || PhysicalExecutionError::InvalidRevisionTransition.into();
        let protocol = |reason| DurabilityError::Protocol { offset: 0, reason };
        if members.is_empty() || members.len() > MIGRATION_SUFFIX_RECORDS1090
            || self.strict_serving_authority1023.is_some() { return Err(invalid()); }
        let retry_ids=members.iter().map(|member|member.transaction_id).collect::<Vec<_>>();
        let mut requested_source = formation;
        let mut observations = Vec::with_capacity(members.len());
        let mut seen = BTreeSet::new();
        let mut canonical = Vec::with_capacity_in(members.len(), cfmd_allocator::MetadataAllocation);
        for member in members {
            if member.historical_inverse1217.is_some() && (!member.mutations.is_empty() || member.model_delta.is_some() || member.cascade) { return Err(invalid()); }
            if !seen.insert(member.transaction_id) || member.target_revision <= requested_source
                || (member.mutations.is_empty() && member.model_delta.is_none() && member.historical_inverse1217.is_none())
                || (!member.cascade && member.model_delta.is_some_and(DurableModelDelta::is_empty))
                || (member.cascade && (member.model_delta.is_none()
                    || !member.mutations.iter().any(|m| !m.delta.removed.is_empty())
                    || member.mutations.iter().any(|m| !m.authorization.relation_write || !m.object_field_writes.is_empty())))
                || (member.model_delta.is_none() && member.mutations.iter().any(|m| !m.object_field_writes.is_empty())) { return Err(invalid()); }
            observations.push(group_observation_identity1219(member, requested_source)?);
            requested_source = member.target_revision;
            canonical.push(canonical_client_relation_mutations1163(member.mutations)?);
        }
        let _unwind = PublicationUnwind1090(&self.cell);
        let mut store = self.durability.lock_supported1098().map_err(|_| {
            let _ = self.cell.force_recovery_required();
            DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
        })?;
        if store.requires_recovery() { return Err(PhysicalExecutionError::RuntimeRecoveryRequired.into()); }
        let mut epoch_transports = BTreeMap::new();
        if members.iter().any(|member| member.historical_inverse1217.is_some())
            && store.durable_head() == formation && store.transaction_intent(members[0].transaction_id).is_none() {
            let pin = store.pin_causal_history1239();
            drop(store);
            let history = pin.read1239();
            let mut epoch_origins = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
            for (index, member) in members.iter().enumerate() {
                let Some((id,target)) = member.historical_inverse1217 else { continue; };
                let Some(original) = history.revision_effect_record(kernel_change::RevisionEffectId(id)) else { continue; };
                let DurableRevisionChange::MixedRevision { semantic_revision: original_semantic, .. } = &original.change else { continue; };
                if *original_semantic == semantic_revision { continue; }
                let Some(cut) = target.raw().checked_add(1).map(RevisionId::new) else { continue; };
                if cut > formation { continue; }
                let Some(migration) = history.revision_effect_frontier(cut).filter(|f| f.len() == 1)
                    .and_then(|f| f.first()).and_then(|id| history.revision_effect_record(*id)) else { continue; };
                if original.certifies_identity_epoch_inverse_origin1224(migration, semantic_revision) {
                    epoch_origins.push((index, id, target, cut));
                }
            }
            // The archive reader and the later publication must independently
            // revalidate this discovery against their live authority.
            for (index, id, target, cut) in epoch_origins {
                if let Some((forward, reverse)) = self.derive_source_mixed_epoch_inverse_transport866(id, target, cut)? {
                    epoch_transports.insert(index, (cut, forward, reverse));
                }
            }
            drop(pin); // the detached origin roster is consumed; never retire it under a new turn
            store = self.durability.lock_supported1098().map_err(|_| DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned))?;
            if store.requires_recovery() { return Err(PhysicalExecutionError::RuntimeRecoveryRequired.into()); }
        }
        let group_member = |index: usize| kernel_durability::DurableAtomicGroup1213 {
            first_transaction: members[0].transaction_id, formation, final_target: requested_source,
            members: members.len() as u16, ordinal: index as u16,
        };
        let check_retry = |retry: &kernel_durability::PinnedGroupRetryAuthority1275| -> Result<Option<Vec<DurableRuntimeCommitOutcome>>, DurableRuntimeCommitError> {
            let mut committed = Vec::with_capacity(members.len());
            let mut source = formation;
            for (index, member) in members.iter().enumerate() {
                let tx = member.transaction_id;
                let target = member.target_revision;
                let existing=retry.identity1275(tx).map_err(|()|DurableRuntimeCommitError::PrepareDurability(protocol("native group retry history expired")))?;
                if let Some(existing) = existing {
                    use kernel_durability::DurableClientIntentView;
                    let same_intent = match (member.model_delta, existing.borrowed_client_intent()) {
                        (None, DurableClientIntentView::RelationData { semantic_revision: saved, guard: Some(guard), retention805: None, .. }) if member.historical_inverse1217.is_some() =>
                            saved == semantic_revision && guard.group_historical1217() == member.historical_inverse1217,
                        (None, DurableClientIntentView::MixedRevision { semantic_revision: saved, guard: Some(guard), .. }) if member.historical_inverse1217.is_some() =>
                            saved == semantic_revision && guard.group_historical1217() == member.historical_inverse1217,
                        (None, DurableClientIntentView::RelationData { semantic_revision: saved, mutations, guard, retention805: None }) =>
                            member.historical_inverse1217.is_none() && saved == semantic_revision && mutations == canonical[index].as_slice() && guard == group_guard_marker1219(member, observations[index].is_some()),
                        (Some(delta), DurableClientIntentView::MixedRevision { semantic_revision: saved, mutations, delta: original, guard }) =>
                            saved == semantic_revision && mutations == canonical[index].as_slice() && delta == original
                                && guard == group_guard_marker1219(member, observations[index].is_some()),
                        _ => false,
                    };
                    let exact = existing.target_revision() == target && same_intent
                        && existing.atomic_group_retry1213() == Some((group_member(index), source))
                        && existing.guarded_group_retry1219() == observations[index].as_ref();
                    if !exact { return Err(DurableRuntimeCommitError::TransactionIdConflict {
                        transaction_id: tx, committed_target: existing.target_revision(), requested_target: target }); }
                    committed.push(DurableRuntimeCommitOutcome::AlreadyCommitted { target_revision: target });

                }
                source = target;
            }
            if !committed.is_empty() {
                if committed.len() == members.len() { return Ok(Some(committed)); }
                return Err(DurableRuntimeCommitError::PrepareDurability(protocol("native group cannot commit an unapplied suffix")));
            }
            Ok(None)
        };
        if let Some(retry)=store.pin_native_group_retry_if_known1275(&retry_ids){
            drop(store);
            // The read-only decision linearizes at the exact pinned cut.
            // No still-held FIFO ticket is needed for payload/guard equality.
            return check_retry(&retry)?.ok_or_else(invalid);
        }
        let initial = self.cell.snapshot()?.root;
        if initial.revision.id() != formation || initial.revision.semantic_context().revision() != semantic_revision
            || store.durable_head() != formation { return Err(PhysicalExecutionError::StalePreparedTransition.into()); }
        let births = self.rowless_births.lock().map_err(|_| DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned))?;
        let lineage = births.as_ref().ok_or_else(invalid)?.clone();
        if !Arc::ptr_eq(&lineage.head, &initial.physical) { return Err(PhysicalExecutionError::StalePreparedTransition.into()); }
        let mut prefix = store.group_prefix1168();
        let lease_stamp = store.group_lease_stamp1237();
        let mut group_pin = store.pin_native_revision_group1237().map_err(DurableRuntimeCommitError::PrepareDurability)?;
        drop(births);
        drop(store);
        let history = group_pin.causal_history_read1237();
        enum HistoricalGroupPin1222 { Finite(HistoricalFinitePinI0005), Mixed(HistoricalMixedPinI0005) }
        let mut inverse_pins = Vec::with_capacity_in(members.len(), cfmd_allocator::HistoryScratchAllocation);
        for (index, member) in members.iter().enumerate() {
            let pin = if let Some((id,target)) = member.historical_inverse1217 {
                let original = history.revision_effect_record(kernel_change::RevisionEffectId(id)).ok_or_else(invalid)?;
                if !history.revision_effect_frontier(target).is_some_and(|f| f.len() == 1 && f.contains(&original.id)) { return Err(invalid()); }
                Some(match &original.change {
                    DurableRevisionChange::RelationData { carrier_effect: Some(effect), .. } =>
                        HistoricalGroupPin1222::Finite(pin_historical_finite_i0005(history,id,target,formation,effect.mutations().len()).ok_or_else(invalid)?),
                    DurableRevisionChange::MixedRevision { carrier_effect: Some(carrier), semantic_revision: original_semantic, .. } if *original_semantic != semantic_revision => {
                        let (cut, forward, reverse) = epoch_transports.remove(&index).ok_or_else(invalid)?;
                        let migration = history.revision_effect_frontier(cut).filter(|f| f.len() == 1)
                            .and_then(|f| f.first()).and_then(|id| history.revision_effect_record(*id)).ok_or_else(invalid)?;
                        if !original.certifies_identity_epoch_inverse_origin1224(migration, semantic_revision) { return Err(invalid()); }
                        let requirements = carrier.inverse_requirements640().map_err(|_| invalid())?;
                        let records = history.revision_transition_records_back_to_in1053(cut, formation, cfmd_allocator::HistoryScratchAllocation)
                            .map_err(DurableRuntimeCommitError::PrepareDurability)?.ok_or_else(invalid)?;
                        HistoricalGroupPin1222::Mixed(HistoricalMixedPinI0005 { semantic: semantic_revision, requirements, forward, reverse,
                            guard: kernel_durability::ClientIntentGuardDigest::atomic_group_historical1217(id,target), records })
                    }
                    DurableRevisionChange::MixedRevision { carrier_effect, model_delta, model_complement: Some(_), .. } if !model_delta.is_empty() =>
                        HistoricalGroupPin1222::Mixed(pin_historical_mixed_i0005(history,id,target,formation,carrier_effect.as_ref().map_or(0, |effect| effect.mutations().len())).ok_or_else(invalid)?),
                    _ => return Err(invalid()),
                })
            } else {None};
            inverse_pins.push(pin);
        }
        let mut observation_pins = Vec::with_capacity_in(members.len(), cfmd_allocator::HistoryScratchAllocation);
        let mut member_source = formation;
        for (index, member) in members.iter().enumerate() {
            let observed = observations[index].as_ref().and_then(|identity| identity.relational().first()).map(|o| o.observed_revision);
            let pin = if let Some(observed) = observed.filter(|observed| *observed < member_source) {
                let root = if observed == formation { RuntimeRevisionSnapshot { root: Arc::clone(&initial) } }
                    else { member.observation_formation1227.filter(|p| p.revision_id() == observed && observed < formation).cloned().ok_or_else(invalid)? };
                if root.root().root_identity.root_id != initial.root_identity.root_id
                    || root.source_semantic_context460() != initial.revision.semantic_context()
                    || group_pin.rowless_checkpoint_source_revision().is_none_or(|base| observed < base) {
                    return Err(invalid());
                }
                let records = history.revision_transition_records_back_to_in1053(observed, formation, cfmd_allocator::HistoryScratchAllocation)
                    .map_err(DurableRuntimeCommitError::PrepareDurability)?.ok_or_else(invalid)?;
                Some((root, records))
            } else { None };
            observation_pins.push(pin);
            member_source = member.target_revision;
        }
        let mut historical_prefix = Vec::with_capacity_in(members.len(), cfmd_allocator::HistoryScratchAllocation);
        let mut next_births = Some(lineage.clone());
        let mut private = Arc::clone(&initial);
        let mut pending: Option<(PreparedNativeDurablePublication1102, Option<DurableModelDelta>, Option<SourceIssuedCascadeTransition450>, Option<Vec<(SemanticId, RelationDelta)>>, Option<PreparedRelationalObservationChargeI0012>, Option<DurableModelDelta>)> = None;
        let mut published_relations = BTreeSet::new();
        let mut deltas = Vec::with_capacity(members.len());
        let mut failure = None;
        let result = group_pin.prepare(members.len(), requested_source, |index, prior| {
            let step = (|| -> Result<Option<DurableRevisionDescriptor>, DurableRuntimeCommitError> {
                if index != 0 {
                    let (mut publication, inverse, cascade, finite, read_charge, historical_model) = pending.take().ok_or_else(invalid)?;
                    let receipt = prior.ok_or_else(invalid)?;
                    let member = &members[index-1];
                    let (tx, target, mutations) = (member.transaction_id, member.target_revision, member.mutations);
                    let model = historical_model.as_ref().or(cascade.as_ref().map(|c| &c.model_delta)).or(member.model_delta);
                    let model_transition = model.zip(inverse.as_ref());
                    let expanded = cascade.as_ref().map(|c| group_cascade_edits1215(c, mutations));
                    let finite_edits = finite.as_ref().map(|deltas| deltas.iter().map(|(relation,delta)| RevisionRelationMutation { relation:*relation, delta, object_field_writes:&[], authorization:kernel_durability::DurableRelationAuthorization::default() }).collect::<Vec<_>>());
                    let mutations = finite_edits.as_deref().or(expanded.as_deref()).unwrap_or(mutations);
                    published_relations.extend(mutations.iter().map(|m| m.relation));
                    if receipt.transaction_id != tx || receipt.target_revision != target
                        || receipt.atomic_group1213 != Some(group_member(index-1))
                        || receipt.intent != publication.expected_intent || receipt.change != publication.expected_change
                        || !Arc::ptr_eq(&private, &publication.prepared.source) { return Err(invalid()); }
                    if let Some(prefix) = prefix.as_mut() {
                        prefix.admit(&receipt, &private.revision, &publication.prepared.candidate.revision,
                            cascade.as_ref().map(|c| &c.relations.deleted_objects), read_charge.as_ref())?;
                    }
                    historical_prefix.push(Arc::clone(&receipt));
                    let effect_id = receipt.id.0;
                    publication.prepared.bind_durable_relation_history370(receipt, mutations, &self.registry, model_transition)?;
                    for (id, capsule) in &publication.relational_capsules {
                        publication.prepared.candidate.historical.index_relational_causal_capsule(target, effect_id, *id, capsule)?;
                    }
                    let prepared = publication.prepared;
                    prepared.admission.admit(&prepared.candidate.physical, private.revision.id(), target,
                        &private.relation_layouts, prepared.candidate.revision.schema_binding())?;
                    prepared.candidate.violation_state.require_zero()?;
                    private = Arc::new(prepared.candidate);
                    next_births = publication.next_births;
                    deltas.push(prepared.output_deltas);
                } else if prior.is_some() { return Err(invalid()); }
                if index == members.len() { return Ok(None); }
                let member = &members[index];
                let (tx, target, mutations) = (member.transaction_id, member.target_revision, member.mutations);
                if let Some((id, original_target)) = member.historical_inverse1217 {
                    let pin = inverse_pins[index].take().ok_or_else(invalid)?;
                    let append_prefix = |records: &mut Vec<Arc<DurableRevisionEffectRecord>, cfmd_allocator::HistoryScratchAllocation>| {
                        let mut intervening = Vec::with_capacity_in(historical_prefix.len() + records.len(), cfmd_allocator::HistoryScratchAllocation);
                        intervening.extend(historical_prefix.iter().rev().cloned());
                        intervening.append(records);
                        *records = intervening;
                    };
                    let (exact, model, inverse) = match pin {
                        HistoricalGroupPin1222::Finite(mut pin) => {
                            if pin.semantic != semantic_revision { return Err(invalid()); }
                            append_prefix(&mut pin.intervening);
                            let requirements = certify_historical_finite_i0005(pin).ok_or_else(invalid)?;
                            (source_finite_inverse_edits669(&requirements)?, None, None)
                        }
                        HistoricalGroupPin1222::Mixed(mut pin) => {
                            if pin.semantic != semantic_revision { return Err(invalid()); }
                            append_prefix(&mut pin.records);
                            let (_, _, forward, reverse, _, edits) = certify_historical_mixed_i0005(pin).ok_or_else(invalid)?;
                            if !reverse.certifies_canonical_pair1063(&forward, private.revision.non_relation_view()) { return Err(invalid()); }
                            (edits, Some(reverse), Some(forward))
                        }
                    };
                    let model_transition = model.as_ref().zip(inverse.as_ref());
                    let lineage = next_births.as_ref().ok_or_else(invalid)?;
                    let authority = SourceIssuedCausalAuthority432 {guard_digest:Some(kernel_durability::ClientIntentGuardDigest::atomic_group_historical1217(id,original_target)),guard:None,relational:&[],formation:None,recovered_cohort1163:None};
                    let (publication, finite) = if exact.is_empty() {
                        let source = RuntimeRevisionSnapshot { root: Arc::clone(&private) };
                        let issued = issue_group_relation_receipts1215(&source, &[], target, &self.registry)?;
                        let prepared = RuntimeRevisionCell::prepare_combined_from_root1108(Arc::clone(&private), &[], target, &self.registry, model_transition, Some(&issued))?;
                        (RuntimeRevisionCell::prepare_native_durable_publication1102(prepared,tx,&[],target,&self.registry,model_transition,Some(lineage),Some(&issued),None,Some(authority),None,None,false,None)?, Vec::new())
                    } else {
                        let borrowed = exact.iter().map(|edit|(edit.relation,crate::direct_relation_root::SourceIssuedRelationEdits647::MixedExact {removed:&edit.removed,updated:&edit.updated,created:&edit.created})).collect::<Vec<_>>();
                        let prepared = RuntimeRevisionCell::prepare_source_issued_mixed_from_root1101(Arc::clone(&private),lineage,target,&borrowed,&self.registry,model_transition)?;
                        let effect = prepared.candidate.historical.carrier_effect_at(target).ok_or_else(invalid)?;
                        let groups = source_issued_finite_rows655(effect)?;
                        let finite = source_finite_deltas655(&groups,private.revision.semantic_context(),&self.registry)?;
                        let edits = finite.iter().map(|(relation,delta)|RevisionRelationMutation{relation:*relation,delta,object_field_writes:&[],authorization:kernel_durability::DurableRelationAuthorization::default()}).collect::<Vec<_>>();
                        (RuntimeRevisionCell::prepare_native_durable_publication1102(prepared,tx,&edits,target,&self.registry,model_transition,Some(lineage),None,None,Some(authority),None,None,true,None)?, finite)
                    };
                    let descriptor = publication.descriptor.clone();
                    pending = Some((publication,inverse,None,Some(finite),None,model));
                    return Ok(Some(descriptor));
                }
                let source = RuntimeRevisionSnapshot { root: Arc::clone(&private) };
                let mut prefix_charge = AdmissionCost1098::default();
                let observation_pin = observation_pins[index].take();
                let historical_formation = observation_pin.as_ref().map(|(root, _)| root);
                if let Some(identity) = &observations[index] {
                    certify_group_scalar_observations1219(&source, identity.scalar(), identity.joint())?;
                    prefix_charge = certify_group_virtual_prefix1219(&source, &canonical[index], identity.relational(), target, &self.registry, member.model_delta.is_some() && !member.cascade && historical_formation.is_none())?;
                    if !migration_relational_observations_supported_i0012(member.relational1219, &source.source_semantic_context460().schema, source.revision_id(), historical_formation.is_some()) { return Err(invalid()); }
                }
                let empty_model = DurableModelDelta::default();
                let original_model = member.model_delta.unwrap_or(&empty_model);
                let cascade = if member.cascade {
                    let requested = mutations.iter().map(|m| (m.relation, m.delta)).collect::<Vec<_>>();
                    Some(source_issued_cascade_transition450(source.source_semantic_context460(), source.root().physical.as_ref(),
                        &source.rowless_revision().clone_non_relation_state(), &requested, original_model, &self.registry)?)
                } else { None };
                let expanded = cascade.as_ref().map(|c| group_cascade_edits1215(c, mutations));
                let model = cascade.as_ref().map(|c| &c.model_delta).or(member.model_delta);
                if member.cascade && model.is_none_or(DurableModelDelta::is_empty) { return Err(invalid()); }
                let inverse = model.map(|delta| delta.complement_from_nonrelation(private.revision.non_relation_view()));
                let model_transition = model.zip(inverse.as_ref());
                let mut edits = expanded.as_deref().unwrap_or(mutations).iter().map(|m| RevisionRelationMutation { relation:m.relation,
                    delta:m.delta, object_field_writes:m.object_field_writes, authorization:m.authorization }).collect::<Vec<_>>();
                edits.sort_by_key(|m| m.relation);
                let model = model.unwrap_or(&empty_model);
                certify_object_annotations1215(&source, &edits, model)?;
                let issued = issue_group_relation_receipts1215(&source, &edits, target, &self.registry)?;
                certify_object_field_receipts1215(&source, &edits, &edits, model, &issued)?;
                let prepared = RuntimeRevisionCell::prepare_combined_from_root1108(Arc::clone(&private), &edits,
                    target, &self.registry, model_transition, Some(&issued))?;
                let publication = RuntimeRevisionCell::prepare_native_durable_publication1102(prepared, tx, &edits,
                    target, &self.registry, model_transition, next_births.as_ref(), Some(&issued), member.cascade.then_some(mutations),
                    group_guard_marker1219(member, observations[index].is_some()).map(|guard_digest| SourceIssuedCausalAuthority432 { guard_digest: Some(guard_digest), guard: member.guard1219, relational: member.relational1219, formation: historical_formation, recovered_cohort1163: None }),
                    cascade.as_ref().map(|c| (&c.provenance.0, original_model)), None, false, None)?;
                let descriptor = publication.descriptor.clone();
                if let Some(identity) = &observations[index] {
                    if publication.expected_intent.causal_observations() != identity.scalar() || publication.expected_intent.causal_observation_groups() != identity.joint() || publication.expected_intent.relational_causal_observations() != identity.relational() { return Err(invalid()); }
                    for observation in member.relational1219 {
                        if observation.plan_factor_count_proof700.is_none() && observation.multi_root_count_proof703.is_none() && observation.mixed_count_sum_proof707.is_none() && observation.forest_cohort_receipt732.is_none() {
                            let (_, rebuilt) = publication.relational_capsules.iter().find(|(id, _)| *id == observation.observation_id).ok_or_else(invalid)?;
                            let context = source.source_semantic_context460();
                            if rebuilt.observed_value683(context, &self.registry).map_err(PhysicalExecutionError::from)? != observation.capsule.observed_value683(context, &self.registry).map_err(PhysicalExecutionError::from)? { return Err(invalid()); }
                        }
                    }
                }
                if let Some((original, committed)) = observation_pin.as_ref() {
                    let mut history = Vec::with_capacity_in(historical_prefix.len() + committed.len(), cfmd_allocator::HistoryScratchAllocation);
                    history.extend(historical_prefix.iter().rev().cloned());
                    history.extend(committed.iter().cloned());
                    let cost = certify_stale_group_observations1227(original, &source, &canonical[index],
                        publication.expected_intent.relational_causal_observations(), &publication.relational_capsules,
                        target, &history, &self.registry)?;
                    prefix_charge.coordinates = prefix_charge.coordinates.saturating_add(cost.coordinates);
                    prefix_charge.bytes = prefix_charge.bytes.saturating_add(cost.bytes);
                    prefix_charge.work = prefix_charge.work.saturating_add(cost.work);
                }
                let read_charge = if prefix.is_some() && !member.relational1219.is_empty() {
                    Some(PreparedRelationalObservationChargeI0012::compute(&source, historical_formation, member.relational1219, &publication, &self.registry, prefix_charge, historical_formation.is_some())?)
                } else { None };
                pending = Some((publication, inverse, cascade, None, read_charge, None));
                Ok(Some(descriptor))
            })();
            step.map_err(|error| { failure = Some(error); protocol("native group private prefix rejected") })
        });
        // A rejected prefix is dropped before reacquiring FIFO. In particular
        // a parked head must not hold private roots or provisional lease debt.
        if result.is_err() {
            drop(pending.take()); drop(prefix.take());
            private = Arc::clone(&initial); next_births = None; deltas.clear();
        }
        after_candidate();
        // A competing winner is handled by the same exact retry grammar.
        // Otherwise no prepared receipt may escape from a stale source/lease cut.
        let mut store = self.durability.lock_supported1098().map_err(|_| DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned))?;
        if store.requires_recovery() { return Err(PhysicalExecutionError::RuntimeRecoveryRequired.into()); }
        if let Some(retry)=store.pin_native_group_retry_if_known1275(&retry_ids){
            drop(store);
            // The read-only decision linearizes at the exact pinned cut.
            // No still-held FIFO ticket is needed for payload/guard equality.
            return check_retry(&retry)?.ok_or_else(invalid);
        }
        if !store.matches_native_group_pin1237(&group_pin)
            || !store.matches_group_lease_stamp1237(lease_stamp.as_ref()) {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        let prepared = match result {
            Ok(prepared) => prepared,
            Err(error) => {
                let rejected = failure.unwrap_or(DurableRuntimeCommitError::PrepareDurability(error));
                if admission == RevisionGroupAdmission1215::Park && admission_exhausted1098(&rejected) {
                    // No credit or causal receipt has been published. The final
                    // FIFO ticket is retained by the existing parking protocol.
                    store.park1098();
                    return Err(PhysicalExecutionError::StalePreparedTransition.into());
                }
                return Err(rejected);
            }
        };
        let mut births = self.rowless_births.lock().map_err(|_| DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned))?;
        let mut held = self.cell.root.write().map_err(|_| PhysicalExecutionError::RuntimePublicationPoisoned)?;
        if !matches!(&*held, RuntimeRevisionCellState::Serving(current) if Arc::ptr_eq(current, &initial))
            || !births.as_ref().is_some_and(|live| live.same_authority1086(&lineage)) {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        store._turn.writer1114 = true;
        let receipts = match store.durably_commit_native_revision_group1237(prepared) {
            Ok(receipts) => receipts,
            Err(error) => {
                if store.requires_recovery() || store.durable_head() != formation {
                    *held = RuntimeRevisionCellState::RecoveryRequired;
                    return Err(DurableRuntimeCommitError::CommitDurabilityUncertain(error));
                }
                return Err(DurableRuntimeCommitError::PrepareDurability(error));
            }
        };
        if receipts.len() != members.len() || receipts.iter().zip(members).any(|(r,member)| r.target_revision() != member.target_revision)
            || receipts.iter().any(|r| r.prepare_lsn().checked_add(1) != Some(r.commit_lsn()))
            || receipts.windows(2).any(|w| w[0].commit_lsn().checked_add(1) != Some(w[1].prepare_lsn()))
            || private.revision.id() != requested_source || private.physical.revision() != requested_source {
            *held = RuntimeRevisionCellState::RecoveryRequired;
            return Err(DurableRuntimeCommitError::CommitDurabilityUncertain(protocol("native group ACK differs from sealed prefix")));
        }
        let retired_lease=store.publish_group_prefix1168(prefix);
        let retired_root=std::mem::replace(&mut *held,RuntimeRevisionCellState::Serving(private));
        let retired_births=std::mem::replace(&mut *births,next_births);
        drop(held);
        drop(births);
        drop(store);
        {
            let _retire=cfmd_allocator::AllocationPhase::start("migration1281_retired_group_owner");
            drop((retired_lease,retired_root,retired_births));
        }
        self.revision_publication.notify_relations_published(&published_relations.into_iter().collect::<Vec<_>>());
        Ok(receipts.into_iter().zip(deltas).map(|(durable,output)| DurableRuntimeCommitOutcome::Committed(
            DurableRuntimeCommitReceipt { durable, publication: RuntimePublicationEffect::Incremental(output) })).collect())
    }
}
