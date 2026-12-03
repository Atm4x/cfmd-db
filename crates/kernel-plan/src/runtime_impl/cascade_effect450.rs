#[derive(Debug, Clone)]
pub(crate) struct SourceIssuedCascadeTransition450 {
    pub(crate) relations: SourceIssuedCascadePlan449,
    pub(crate) model_delta: DurableModelDelta,
    pub(crate) provenance: SourceCascadeProvenance452,
}

pub(crate) fn source_issued_cascade_transition450(
    context: &kernel_schema::SemanticContext,
    source: &crate::DirectRelationSetRoot,
    nonrelation: &kernel_model::ModelNonRelationState,
    requested: &[(SemanticId, &RelationDelta)],
    requested_model_delta: &DurableModelDelta,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<SourceIssuedCascadeTransition450, PhysicalExecutionError> {
    let _phase = cfmd_allocator::AllocationPhase::start("ingress_i0004_cascade_effect");
    let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
    let relations = source_issued_cascade_plan449(context, source, requested, registry)?;
    let mut target = nonrelation.clone();
    requested_model_delta.apply_to_nonrelation(target.non_relation_mut());
    if DurableModelDelta::between_nonrelation(nonrelation.view(), target.view())
        != *requested_model_delta
    {
        return Err(invalid());
    }

    let mut deleted = BTreeSet::<EntityId>::new();
    for &(relation, entity) in &relations.deleted_objects {
        let object = context.schema.object(relation).ok_or_else(invalid)?;
        if !deleted.insert(entity)
            || context
                .schema
                .objects()
                .any(|other| other.relation != relation && other.entity_type == object.entity_type)
            || requested_model_delta
                .lifecycle_entities_inserted
                .contains(&entity)
            || requested_model_delta
                .lifecycle_roots_inserted
                .contains(&entity)
            || requested_model_delta
                .carriers
                .iter()
                .any(|patch| patch.inserted.contains(&entity))
            || requested_model_delta
                .fields
                .iter()
                .any(|patch| patch.owner == entity && patch.value.is_some())
            || requested_model_delta
                .lifecycle_keeps_alive
                .iter()
                .any(|patch| {
                    (patch.parent == entity && !patch.inserted.is_empty())
                        || patch.inserted.contains(&entity)
                })
        {
            return Err(invalid());
        }
        if !nonrelation.view().lifecycle.entities.contains(&entity)
            || !nonrelation
                .view()
                .carriers
                .get(&object.entity_type)
                .is_some_and(|members| members.contains(&entity))
            || nonrelation
                .view()
                .carriers
                .iter()
                .any(|(&kind, members)| kind != object.entity_type && members.contains(&entity))
            || target
                .view()
                .carriers
                .iter()
                .any(|(&kind, members)| kind != object.entity_type && members.contains(&entity))
        {
            return Err(invalid());
        }
        let target_mut = target.non_relation_mut();
        target_mut
            .carriers
            .get_mut(&object.entity_type)
            .ok_or_else(invalid)?
            .remove(&entity);
        target_mut.lifecycle.entities.remove(&entity);
        target_mut.lifecycle.roots.remove(&entity);
        target_mut.lifecycle.keeps_alive.remove(&entity);
    }
    if !deleted.is_empty() {
        let target_mut = target.non_relation_mut();
        target_mut.fields.remove_owners(&deleted);
        if target_mut
            .lifecycle
            .keeps_alive
            .values()
            .any(|children| children.iter().any(|child| deleted.contains(child)))
            || deleted
                .iter()
                .any(|entity| target_mut.fields.contains_entity_reference(*entity))
        {
            return Err(invalid());
        }
    }
    let model_delta = DurableModelDelta::between_nonrelation(nonrelation.view(), target.view());
    let mut replay = nonrelation.clone();
    model_delta.apply_to_nonrelation(replay.non_relation_mut());
    let inverse = model_delta.complement_from_nonrelation(nonrelation.view());
    let mut restored = target.clone();
    inverse.apply_to_nonrelation(restored.non_relation_mut());
    if replay != target || restored != *nonrelation {
        return Err(invalid());
    }
    let provenance = SourceCascadeProvenance452::issue(
        source.revision(), context.revision(), &relations, &model_delta, requested, requested_model_delta,
    )?;
    Ok(SourceIssuedCascadeTransition450 {
        relations,
        model_delta,
        provenance,
    })
}

/// Both fixed points and every intervening Carrier edge must agree. Negative
/// incidence/reference dependencies cannot be certified by endpoint equality.
fn certify_stale_cascade_i0016(
    formation: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    head: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    lineage: &CheckpointCarrierOrigins382,
    requested: &[(SemanticId, &RelationDelta)],
    current: &SourceIssuedCascadeTransition450,
    requested_model_delta: &DurableModelDelta,
    history: &[Arc<DurableRevisionEffectRecord>],
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<AdmissionCost1098, DurableRuntimeCommitError> {
    let _phase = cfmd_allocator::AllocationPhase::start("ingress_i0016_cascade_history");
    let unavailable = || DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision: formation.revision_id() };
    let context = formation.source_semantic_context460();
    if formation.root().root_identity.root_id != head.root().root_identity.root_id
        || formation.revision_id() >= head.revision_id()
        || context != head.source_semantic_context460()
        || requested.is_empty()
        || !requested.iter().any(|(_, delta)| !delta.removed.is_empty())
        || current.relations.deleted_objects.is_empty()
    { return Err(unavailable()); }
    let original = source_issued_cascade_transition450(context, formation.root().physical.as_ref(),
        &formation.rowless_revision().clone_non_relation_state(), requested,
        requested_model_delta, registry)?;
    let view = formation.rowless_revision().non_relation_view();
    let original_complement = original.model_delta.complement_from_nonrelation(view);
    if original.relations.deleted_objects != current.relations.deleted_objects
        || original.relations.mutations != current.relations.mutations
        || original.model_delta != current.model_delta
        || original_complement != current.model_delta.complement_from_nonrelation(head.rowless_revision().non_relation_view())
    { return Err(unavailable()); }
    let edits = original.relations.mutations.iter().map(|(relation, delta)| RevisionRelationMutation {
        relation: *relation, delta, authorization: Default::default(), object_field_writes: &[],
    }).collect::<Vec<_>>();
    let mut cost = certify_stale_lifecycle_history_i0016(formation, head, lineage, &edits,
        &original.model_delta, history, registry)?;
    let columns = context.schema.relations().fold(0usize, |n, rel| n.saturating_add(rel.columns.len()).saturating_add(1));
    let catalog = view.carriers.len().saturating_add(view.fields.len())
        .saturating_add(view.lifecycle.entities.len()).saturating_add(view.lifecycle.roots.len())
        .saturating_add(view.lifecycle.keeps_alive.values().fold(0usize, |n, children| n.saturating_add(children.len()).saturating_add(1)));
    cost.work = cost.work.saturating_add(original.relations.deleted_objects.len().saturating_mul(columns.saturating_add(catalog)))
        .saturating_add(cost.coordinates.saturating_mul(8));
    Ok(cost)
}

fn visit_lifecycle_participants_i0016(delta: &DurableModelDelta, mut visit: impl FnMut(kernel_types::EntityId)) {
    for patch in &delta.carriers {
        patch.inserted.iter().chain(&patch.removed).copied().for_each(&mut visit);
    }
    delta.lifecycle_entities_inserted.iter().chain(&delta.lifecycle_entities_removed)
        .chain(&delta.lifecycle_roots_inserted).chain(&delta.lifecycle_roots_removed)
        .copied().for_each(&mut visit);
    for patch in &delta.lifecycle_keeps_alive {
        visit(patch.parent);
        patch.inserted.iter().chain(&patch.removed).copied().for_each(&mut visit);
    }
}

/// Compare the actual source and HEAD class streams once. The caller can
/// account for every support occurrence without materializing two handle lists.
#[allow(clippy::too_many_arguments)]
fn certify_relation_class_support_i0018(
    relation: SemanticId, row: &[Value],
    source_b1: &RelationBaseWitness, head_b1: &RelationBaseWitness,
    source_root: &crate::DirectRelationRoot, head_root: &crate::DirectRelationRoot,
    lineage: &CheckpointCarrierOrigins382, formation_revision: RevisionId,
    mut cost: Option<&mut AdmissionCost1098>,
) -> Result<bool, DurableRuntimeCommitError> {
    let _phase = cfmd_allocator::AllocationPhase::start("ingress_i0018_gamma_support");
    let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
    let mut source_handles = source_b1.live_gamma_class_handles(row).map_err(|_| invalid())?;
    let mut head_handles = head_b1.live_gamma_class_handles(row).map_err(|_| invalid())?;
    if let Some(cost) = cost.as_deref_mut() {
        let work = row.iter().fold(1usize, |units, value| units.saturating_add(
            kernel_semantics::semantic_value_work_estimate(value).total_units()));
        cost.work = cost.work.saturating_add(work.saturating_mul(2));
    }
    loop {
        let handle = match (source_handles.next(), head_handles.next()) {
            (None, None) => return Ok(true),
            (Some(source), Some(head)) if source == head => source,
            _ => return Ok(false),
        };
        let source_row = source_root.row(handle).ok_or_else(invalid)?;
        let Some(head_row) = head_root.row(handle) else { return Ok(false); };
        if source_row != head_row
            || !source_b1.certifies_physical_row_for_handle(handle, &source_row).map_err(|_| invalid())?
            || !head_b1.certifies_physical_row_for_handle(handle, &head_row).map_err(|_| invalid())?
            || !lineage.origin(relation, handle).is_some_and(|birth| birth <= formation_revision)
        { return Ok(false); }
        if let Some(cost) = cost.as_deref_mut() {
            cost.work = cost.work.saturating_add(5);
            for value in source_row.iter().chain(&head_row) {
                let bytes = kernel_durability::checkpoint_value_encoded_len(value)
                    .map_err(DurabilityError::Encode).map_err(DurableRuntimeCommitError::PrepareDurability)?;
                cost.bytes = cost.bytes.saturating_add(u64::try_from(bytes).unwrap_or(u64::MAX));
                cost.work = cost.work.saturating_add(kernel_semantics::semantic_value_work_estimate(value)
                    .total_units().saturating_mul(3)).saturating_add(bytes);
            }
        }
    }
}

/// One historical negative-dependency frame for explicit lifecycle effects and
/// source-normalized cascades. It owns only operation-local scratch and pins.
fn certify_stale_lifecycle_history_i0016(
    formation: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    head: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    lineage: &CheckpointCarrierOrigins382,
    edits: &[RevisionRelationMutation<'_>],
    model_delta: &DurableModelDelta,
    history: &[Arc<DurableRevisionEffectRecord>],
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<AdmissionCost1098, DurableRuntimeCommitError> {
    let _phase = cfmd_allocator::AllocationPhase::start("ingress_i0016_lifecycle_history");
    let unavailable = || DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision: formation.revision_id() };
    let context = formation.source_semantic_context460();
    if formation.root().root_identity.root_id != head.root().root_identity.root_id
        || formation.revision_id() >= head.revision_id()
        || context != head.source_semantic_context460()
    { return Err(unavailable()); }
    let formation_view = formation.rowless_revision().non_relation_view();
    let head_view = head.rowless_revision().non_relation_view();
    let complement = model_delta.complement_from_nonrelation(formation_view);
    if complement != model_delta.complement_from_nonrelation(head_view)
        || !model_delta.certifies_canonical_pair1063(&complement, formation_view)
        || !model_delta.certifies_canonical_pair1063(&complement, head_view)
    { return Err(unavailable()); }
    let mut participants = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
    let mut classes = BTreeSet::new();
    let mut cost = AdmissionCost1098::default();
    for edit in edits {
        let relation = edit.relation;
        let delta = edit.delta;
        for row in delta.removed.iter().chain(&delta.inserted) {
            for value in row {
                value.visit_typed_entity_references(&mut |ty, id| {
                    participants.push(id);
                    participants.push(kernel_types::canonical_object_lifecycle_id(ty, id));
                });
                let bytes = kernel_durability::checkpoint_value_encoded_len(value).map_err(|_| unavailable())?;
                cost.bytes = cost.bytes.saturating_add(u64::try_from(bytes).unwrap_or(u64::MAX));
                cost.work = cost.work.saturating_add(bytes).saturating_add(1);
            }
        }
        // Deduplicate using the *authoritative* Γ law, never an untrusted
        // result_type. Every requested/automatically appended row is still
        // visited above for participant and wire accounting.
        let actual_type = RelExpr::Scan(relation).typecheck(context, registry).map_err(PhysicalExecutionError::Query)?;
        if delta.result_type != actual_type { return Err(unavailable()); }
        let mut rows = delta.removed.iter().chain(&delta.inserted);
        let mut representatives = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
        RelationDelta::for_each_rewrite_class_action_bytes1064(
            &delta.removed, &delta.inserted, &actual_type, context, registry,
            |bytes, _| {
                let row = rows.next().expect("one canonical action per row");
                if classes.insert(RuntimeHistoryCoordinate::RelationClass {
                    relation, canonical_key: HistoryCanonicalKey1064::from_bytes(bytes),
                }) { representatives.push(row); }
                cost.bytes = cost.bytes.saturating_add(u64::try_from(bytes.len()).unwrap_or(u64::MAX));
                cost.work = cost.work.saturating_add(bytes.len());
            },
        ).map_err(PhysicalExecutionError::from)?;
        debug_assert!(rows.next().is_none());
        let source_b1 = formation.source_relation_b1_witness475(relation).ok_or_else(unavailable)?;
        let head_b1 = head.source_relation_b1_witness475(relation).ok_or_else(unavailable)?;
        let source_root = formation.root().physical.relation(relation).ok_or_else(unavailable)?;
        let head_root = head.root().physical.relation(relation).ok_or_else(unavailable)?;
        for row in representatives {
            if !certify_relation_class_support_i0018(relation, row, source_b1, head_b1,
                source_root, head_root, lineage, formation.revision_id(), Some(&mut cost))?
            { return Err(unavailable()); }
        }
    }
    for delta in [model_delta, &complement] {
        visit_lifecycle_participants_i0016(delta, |id| participants.push(id));
        for patch in &delta.fields {
            participants.push(patch.owner);
            if let Some(value) = &patch.value {
                value.visit_typed_entity_references(&mut |ty, id| {
                    participants.push(id);
                    participants.push(kernel_types::canonical_object_lifecycle_id(ty, id));
                });
                let bytes = kernel_durability::checkpoint_value_encoded_len(value).map_err(|_| unavailable())?;
                cost.bytes = cost.bytes.saturating_add(u64::try_from(bytes).unwrap_or(u64::MAX));
                cost.work = cost.work.saturating_add(bytes);
            }
        }
    }
    participants.sort_unstable();
    participants.dedup();
    cost.coordinates = classes.len().saturating_add(participants.len());
    if let Some(frame) = RuntimeGuardObservationFootprint::new(formation.revision_id(), classes) {
        match head.certify_read_dependencies_stable(&frame) {
            Ok(RuntimeTransitionRebaseOutcome::Certified(_)) => {},
            Ok(RuntimeTransitionRebaseOutcome::Conflict(conflict)) => return Err(DurableRuntimeCommitError::GuardDependencyConflict(conflict)),
            Err(_) => return Err(unavailable()),
        }
    }
    certify_lifecycle_participant_suffix_i0017(formation, head, &participants, history, cost)
}

/// Common exact suffix check for lifecycle intents and virtual prefix
/// participants. The input must be sorted/deduplicated by its caller.
fn certify_lifecycle_participant_suffix_i0017(
    formation: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    head: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    participants: &[EntityId], history: &[Arc<DurableRevisionEffectRecord>],
    mut cost: AdmissionCost1098,
) -> Result<AdmissionCost1098, DurableRuntimeCommitError> {
    let unavailable = || DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision: formation.revision_id() };
    let context = formation.source_semantic_context460();
    if formation.root().root_identity.root_id != head.root().root_identity.root_id
        || formation.revision_id() >= head.revision_id()
        || context != head.source_semantic_context460()
    { return Err(unavailable()); }
    let value_touches = |value: &Value| {
        let mut touches = false;
        value.visit_typed_entity_references(&mut |ty, id| {
            touches |= participants.binary_search(&id).is_ok()
                || participants.binary_search(&kernel_types::canonical_object_lifecycle_id(ty, id)).is_ok();
        });
        touches
    };
    let model_touches = |delta: &DurableModelDelta| {
        let mut touches = false;
        visit_lifecycle_participants_i0016(delta, |id| { touches |= participants.binary_search(&id).is_ok(); });
        touches || delta.fields.iter().any(|patch| participants.binary_search(&patch.owner).is_ok()
            || patch.value.as_ref().is_some_and(&value_touches))
    };
    let mut cursor = formation.revision_id();
    for record in history.iter().rev() {
        if record.source_revision != cursor
            || cursor.raw().checked_add(1) != Some(record.target_revision.raw())
            || record.validate_identity().is_err()
        { return Err(unavailable()); }
        let bytes = record.canonical_wire_len1090().map_err(|_| unavailable())?;
        cost.bytes = cost.bytes.saturating_add(bytes);
        cost.work = cost.work.saturating_add(usize::try_from(bytes).unwrap_or(usize::MAX).saturating_mul(4usize.saturating_add(participants.len().max(1).ilog2() as usize)));
        let conflict = || DurableRuntimeCommitError::GuardDependencyConflict(RuntimeTransitionRebaseConflict {
            source_revision: formation.revision_id(), current_revision: head.revision_id(),
            conflicting_effects: Vec::new(), coordination_effects: vec![record.id.0],
            coordinates: Vec::new(), opaque_effects: Vec::new(),
        });
        let carrier = match &record.change {
            DurableRevisionChange::RelationData { semantic_revision, carrier_effect: Some(effect), .. }
                if *semantic_revision == context.revision() => Some(effect),
            DurableRevisionChange::MixedRevision { semantic_revision, carrier_effect, relation_mutations,
                model_delta, model_complement, .. }
                if *semantic_revision == context.revision()
                    && (carrier_effect.is_some() || relation_mutations.is_empty())
                    && (model_delta.is_empty() || model_complement.is_some()) => {
                if model_touches(model_delta) || model_complement.as_deref().is_some_and(&model_touches) {
                    return Err(conflict());
                }
                carrier_effect.as_ref()
            }
            _ => return Err(unavailable()),
        };
        if let Some(carrier) = carrier {
            if carrier.source_revision() != cursor || carrier.target_revision() != record.target_revision {
                return Err(unavailable());
            }
            for mutation in carrier.mutations() {
                for endpoint in [mutation.previous(), mutation.replacement()].into_iter().flatten() {
                    let row = endpoint.relation_row().ok_or_else(unavailable)?;
                    if row.iter().any(&value_touches) { return Err(conflict()); }
                }
            }
        }
        cursor = record.target_revision;
    }
    if cursor != head.revision_id() { return Err(unavailable()); }
    cost.work = cost.work.saturating_add(cost.coordinates.saturating_mul(8));
    Ok(cost)
}

/// Certifies reference-bearing virtual prefixes against the same contiguous
/// source suffix used by stale lifecycle. A virtual prefix is not itself a
/// published lifecycle change: canonical capsule reconstruction and Γ-class
/// commutativity remain separate mandatory checks.
fn certify_reference_prefix_history_i0017(
    formation: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    head: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    observations: &[RuntimeRelationalCausalObservation],
    history: &[Arc<DurableRevisionEffectRecord>],
) -> Result<AdmissionCost1098, DurableRuntimeCommitError> {
    let _phase = cfmd_allocator::AllocationPhase::start("ingress_i0017_prefix_reference_history");
    let unavailable = || DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision: formation.revision_id() };
    let schema = &formation.source_semantic_context460().schema;
    let mut participants = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
    let mut cost = AdmissionCost1098::default();
    for observation in observations {
        if observation.intent_prefix.is_empty() || migration_stale_prefix_supported_i0015(observation, schema) { continue; }
        if observation.observed_revision != formation.revision_id()
            || !migration_reference_prefix_shape_i0017(observation, schema) { return Err(unavailable()); }
        for segment in observation.intent_prefix.segments_oldest_first() {
            for mutation in segment {
                cost.work = cost.work.saturating_add(1);
                for row in mutation.removed.iter().chain(&mutation.inserted) {
                    for value in row {
                        // Live references must already be admitted at both
                        // committed endpoints. Prefix-local births with live
                        // references require a virtual model certificate.
                        let mut valid = true;
                        value.visit_typed_live_refs_i0003(&mut |ty, id| {
                            valid &= formation.rowless_revision().dense_type_extents().contains(id, ty)
                                && head.rowless_revision().dense_type_extents().contains(id, ty);
                        });
                        if !valid { return Err(unavailable()); }
                        value.visit_typed_entity_references(&mut |ty, id| {
                            participants.push(id);
                            participants.push(kernel_types::canonical_object_lifecycle_id(ty, id));
                            cost.work = cost.work.saturating_add(4);
                        });
                        let bytes = kernel_durability::checkpoint_value_encoded_len(value).map_err(|_| unavailable())?;
                        cost.bytes = cost.bytes.saturating_add(u64::try_from(bytes).unwrap_or(u64::MAX));
                        cost.work = cost.work.saturating_add(bytes).saturating_add(1);
                    }
                }
            }
        }
    }
    cost.work = cost.work.saturating_add(participants.len().saturating_mul(participants.len().max(1).ilog2() as usize + 1));
    participants.sort_unstable();
    participants.dedup();
    cost.coordinates = participants.len();
    certify_lifecycle_participant_suffix_i0017(formation, head, &participants, history, cost)
}

/// The former exact-HEAD object API may reissue explicit birth/death only.
/// All requested object identities must have their corresponding lifecycle
/// edge in the canonical nonrelation delta; annotations retain their old guard.
fn certify_stale_explicit_object_i0016(
    formation: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    head: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    lineage: &CheckpointCarrierOrigins382,
    edits: &[RevisionRelationMutation<'_>],
    delta: &DurableModelDelta,
    history: &[Arc<DurableRevisionEffectRecord>],
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<AdmissionCost1098, DurableRuntimeCommitError> {
    let unavailable = || DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision: formation.revision_id() };
    let schema = &formation.source_semantic_context460().schema;
    if edits.is_empty()
        || (delta.lifecycle_entities_inserted.is_empty() && delta.lifecycle_entities_removed.is_empty())
    { return Err(unavailable()); }
    if !delta.lifecycle_entities_inserted.windows(2).all(|pair| pair[0] < pair[1])
        || !delta.lifecycle_entities_removed.windows(2).all(|pair| pair[0] < pair[1])
    { return Err(unavailable()); }
    let mut births = BTreeSet::new();
    let mut deaths = BTreeSet::new();
    let mut identity_work = 0usize;
    for edit in edits {
        let Some(object) = schema.object(edit.relation) else { continue; };
        let column = schema.relation_column_ordinal(edit.relation, object.identity_column).ok_or_else(unavailable)?;
        for (rows, entities, seen) in [(&edit.delta.inserted, &delta.lifecycle_entities_inserted, &mut births),
            (&edit.delta.removed, &delta.lifecycle_entities_removed, &mut deaths)] {
            for row in rows {
                let Some(Value::HistoricalEntityId { entity_type, id }) = row.get(column) else { return Err(unavailable()); };
                if *entity_type != object.entity_type { return Err(unavailable()); }
                let embedded = kernel_types::canonical_object_lifecycle_id(*entity_type, *id);
                let direct = entities.binary_search(id).is_ok();
                let mapped = embedded != *id && entities.binary_search(&embedded).is_ok();
                if direct == mapped || !seen.insert(if direct { *id } else { embedded }) { return Err(unavailable()); }
                identity_work = identity_work.saturating_add(4usize.saturating_mul(entities.len().max(1).ilog2() as usize + 1));
            }
        }
    }
    if births.len() != delta.lifecycle_entities_inserted.len() || deaths.len() != delta.lifecycle_entities_removed.len() {
        return Err(unavailable());
    }
    let mut cost = certify_stale_lifecycle_history_i0016(formation, head, lineage, edits, delta, history, registry)?;
    cost.work = cost.work.saturating_add(identity_work);
    Ok(cost)
}
